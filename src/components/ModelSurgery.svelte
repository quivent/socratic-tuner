<script>
  /**
   * ModelSurgery — consolidated Model Surgery suite.
   *
   * Replaces GemmaSurgery / VmMapExplorer / GemmaStudio with one cohesive
   * tool built around three concepts:
   *   - Plan:       process-independent 60-layer × {gate,up,down} multiplier
   *                 matrix + notes. Disk-persisted. "What should the model
   *                 become."
   *   - Attachment: live PID + scanned/tagged memory addresses. Ephemeral —
   *                 dies on process restart, never persisted as addresses.
   *   - Log:        durable, append-only record of every injection ever
   *                 made. Spans process/app restarts.
   *
   * Two top-level tabs:
   *   1. Conversation — chat-forward, full-stage layout.
   *   2. Surgery — dense 3-column: Chat (always visible) | Plan Matrix
   *      editor | Attachment tools (Discover / Log sub-tabs).
   *
   * Injection is baseline-aware and idempotent: new_value = baseline *
   * multiplier, not current_value * multiplier — re-applying a Plan always
   * converges instead of compounding.
   */
  import { onMount } from 'svelte';
  import { invoke } from '../lib/invoke.js';
  import { profileToMultiplierMap } from '../lib/surgery/applicationFunctions.js';
  import { quickActionByKey } from '../lib/surgery/layerSemantics.js';
  import FunctionProfiler from './surgery/FunctionProfiler.svelte';
  import TurnChangeLedger from './surgery/TurnChangeLedger.svelte';
  import LayerHeatmap from './surgery/LayerHeatmap.svelte';
  import QuickActionsBar from './surgery/QuickActionsBar.svelte';
  import LayerGroups from './surgery/LayerGroups.svelte';

  const DEFAULT_ENDPOINT = 'http://127.0.0.1:8000/v1/chat/completions';
  const TOTAL_LAYERS = 60;
  const FULL_ATTN_LAYERS = new Set([6, 12, 18, 24, 30, 36, 42, 48, 54, 60]);
  const COMPONENTS = ['gate', 'up', 'down'];

  const GEMMA_REF = `Gemma 4 31B — 60 Layers
10 Full Global Attention (every 6th)
50 Local/Sliding Window

Per-Layer MLP (GeGLU):
  gate_proj: 4608×36864 ≈ 324 MB
  up_proj:   4608×36864 ≈ 324 MB
  down_proj: 36864×4608 ≈ 324 MB

Per-Layer Attention:
  q/k/v/o:   4608×4608  ≈ 40 MB each

Expect: ~180 large blocks (gate+up+down × 60)
        ~240 medium blocks (q/k/v/o × 60)`;

  // ==================== Top-level view state ====================
  let topTab = 'surgery'; // 'conversation' | 'surgery'
  let surgeryPanel = 'scan'; // 'scan' | 'discover' | 'log'

  // ==================== Chat state (shared by both views) ====================
  let messages = [];
  let inputText = '';
  let streaming = false;
  let chatConnected = false;
  let endpoint = DEFAULT_ENDPOINT;
  let model = '';
  let systemPrompt = 'You are Gemma 4, a capable and thoughtful assistant.';
  let temperature = 0.7;
  let maxTokens = 4096;
  let chatError = '';

  // ==================== Attachment state ====================
  let pid = '';
  let attached = false;
  let priorInjectionCount = 0;
  let regions = [];
  let groups = [];
  let tags = {};
  let scanning = false;
  let filterLabel = 'IOAccelerator';
  let minSizeMb = 0;

  // ==================== Discover state ====================
  let suggestions = [];
  let analyzing = false;
  let acceptedCount = 0;

  // ==================== Plan state (matrix editor) ====================
  function blankMatrix() {
    const m = {};
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      m[`layer_${i}`] = { gate: 1.0, up: 1.0, down: 1.0 };
    }
    return m;
  }

  let planName = 'untitled';
  let matrix = blankMatrix();
  let notes = {};
  let planUndoStack = []; // Plan-editing undo (distinct from injection-history undo)
  let selectedLayer = 1;
  let selectedComp = 'gate';
  let activeTarget = 'all';
  let modifiedCount = 0;
  let savedPlans = [];
  let profiles = [];
  let noteInput = '';

  // Discourse turn tracking → per-turn change ledger
  let turns = [];       // [{ n, at (unix sec), prompt }]
  let turnCounter = 0;

  // Safety / validation
  let safetyBounds = null;
  let lastValidation = null;

  // ==================== Injection history (undo for current attachment) ====================
  let injectionHistory = [];

  // ==================== Log state ====================
  let logEntries = [];
  let logLimit = 100;

  // ==================== General ====================
  let error = '';

  onMount(async () => {
    await checkChatConnection();
    await findPid();
    await loadProfiles();
    await loadSafetyBounds();
    await loadPlansList();
    countModified();
  });

  // ==================== Chat ====================

  async function checkChatConnection() {
    const base = endpoint.replace('/v1/chat/completions', '');
    try {
      const res = await fetch(`${base}/v1/models`, { signal: AbortSignal.timeout(3000) });
      if (res.ok) {
        chatConnected = true;
        const data = await res.json();
        if (data.data?.[0]) {
          const gemma4 = data.data.find(m => m.id.includes('gemma-4'));
          model = gemma4 ? gemma4.id : data.data[0].id;
        }
      }
    } catch (e) {
      chatConnected = false;
      chatError = `Cannot reach server: ${e.message}`;
    }
  }

  async function sendMessage() {
    const text = inputText.trim();
    if (!text || streaming) return;

    inputText = '';
    messages = [...messages, { role: 'user', content: text }];
    messages = [...messages, { role: 'assistant', content: '' }];
    streaming = true;
    chatError = '';

    // Mark this discourse turn so subsequent injections are attributed to it.
    turnCounter += 1;
    turns = [...turns, { n: turnCounter, at: Math.floor(Date.now() / 1000), prompt: text }];

    const body = {
      model: model || 'default',
      messages: [
        { role: 'system', content: systemPrompt },
        ...messages.slice(0, -1)
      ],
      temperature,
      max_tokens: maxTokens,
      stream: true,
    };

    try {
      const res = await fetch(endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      });

      const reader = res.body.getReader();
      const decoder = new TextDecoder();
      let buffer = '';

      while (true) {
        const { done, value } = await reader.read();
        if (done) break;

        buffer += decoder.decode(value, { stream: true });
        const lines = buffer.split('\n');
        buffer = lines.pop() || '';

        for (const line of lines) {
          if (!line.startsWith('data: ')) continue;
          const data = line.slice(6);
          if (data === '[DONE]') continue;

          try {
            const json = JSON.parse(data);
            const delta = json.choices?.[0]?.delta?.content || '';
            messages[messages.length - 1].content += delta;
            messages = messages;
          } catch {}
        }
      }
    } catch (e) {
      chatError = `Chat error: ${e.message}`;
    }

    streaming = false;
  }

  // ==================== Attachment ====================

  async function findPid() {
    try {
      const found = await invoke('surgery_find_pid', { port: 8000 });
      if (found) {
        pid = String(found);
        attached = true;
        await checkPriorInjections();
        await scanRegions();
      }
    } catch {
      attached = false;
    }
  }

  async function checkPriorInjections() {
    if (!pid) return;
    try {
      priorInjectionCount = await invoke('surgery_check_prior_injections', { pid: parseInt(pid) });
    } catch {
      priorInjectionCount = 0;
    }
  }

  async function scanRegions() {
    if (!pid) return;
    scanning = true;
    error = '';
    try {
      const result = await invoke('surgery_scan', {
        pid: parseInt(pid),
        filterLabel,
        minSizeMb: parseFloat(minSizeMb) || 0,
      });
      regions = result.regions;
      groups = result.groups;
      await refreshTags();
    } catch (e) {
      error = String(e);
    }
    scanning = false;
  }

  async function refreshTags() {
    try {
      tags = await invoke('surgery_get_tags');
    } catch {
      tags = {};
    }
  }

  // ==================== Discover (real backend, not dead code) ====================

  async function analyzeRegions() {
    if (groups.length === 0) {
      error = 'Scan for regions first';
      return;
    }
    analyzing = true;
    error = '';
    try {
      suggestions = await invoke('surgery_get_suggestions', { groups });
    } catch (e) {
      error = String(e);
      suggestions = [];
    }
    analyzing = false;
  }

  async function acceptAllSuggestions() {
    if (suggestions.length === 0) return;
    try {
      acceptedCount = await invoke('surgery_accept_suggestions', { suggestions });
      await refreshTags();
      suggestions = [];
    } catch (e) {
      error = String(e);
    }
  }

  async function acceptSuggestion(sugg) {
    try {
      await invoke('surgery_accept_suggestions', { suggestions: [sugg] });
      suggestions = suggestions.filter(s => s.address !== sugg.address);
      await refreshTags();
    } catch (e) {
      error = String(e);
    }
  }

  // ==================== Plan editing (matrix) ====================

  function countModified() {
    let count = 0;
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      const l = matrix[`layer_${i}`];
      if (!l) continue;
      if (l.gate !== 1.0) count++;
      if (l.up !== 1.0) count++;
      if (l.down !== 1.0) count++;
    }
    modifiedCount = count;
  }

  function pushPlanUndo() {
    planUndoStack = [...planUndoStack.slice(-29), JSON.parse(JSON.stringify(matrix))];
  }

  function undoPlanEdit() {
    if (planUndoStack.length === 0) return;
    matrix = planUndoStack.pop();
    planUndoStack = planUndoStack;
    countModified();
  }

  function setValue(layer, comp, value) {
    pushPlanUndo();
    const key = `layer_${layer}`;
    matrix[key][comp] = Math.round(Math.max(-5, Math.min(5, value)) * 10000) / 10000;
    matrix = matrix;
    countModified();
    validateCurrentCell();
  }

  /**
   * Live drag handler — fires continuously on every slider `input` event.
   * Writes only to the local Plan matrix (client-side state), no undo push,
   * no backend call, no validation call. This is what keeps dragging
   * perceptually instant: the only cost is Svelte's fine-grained reactivity
   * on a single object field, not a network/IPC round trip. Injection to
   * the live Attachment never happens here — only via the explicit
   * "Apply to Attachment" button, which reads whatever the matrix holds at
   * click time.
   */
  function setValueLive(layer, comp, value) {
    const key = `layer_${layer}`;
    matrix[key][comp] = Math.round(Math.max(0.1, Math.min(3, value)) * 1000) / 1000;
    matrix = matrix;
  }

  /**
   * Commit handler — fires once on slider release (`change` event). This is
   * where the undo snapshot, modified-count recompute, and inline safety
   * validation happen, batched instead of on every drag tick.
   */
  function setValueCommit(layer, comp, value) {
    pushPlanUndo();
    const key = `layer_${layer}`;
    matrix[key][comp] = Math.round(Math.max(0.1, Math.min(3, value)) * 1000) / 1000;
    matrix = matrix;
    countModified();
    validateCurrentCell();
  }

  /** Fill percentage for the slider track gradient, mapped from the 0.1–3 range. */
  function sliderFillPct(val) {
    const min = 0.1, max = 3;
    return Math.max(0, Math.min(100, ((val - min) / (max - min)) * 100));
  }

  function nudge(layer, comp, delta) {
    const key = `layer_${layer}`;
    const current = matrix[key][comp];
    setValue(layer, comp, current + delta);
  }

  function resetCell(layer, comp) {
    setValue(layer, comp, 1.0);
  }

  function resetLayer(layer) {
    pushPlanUndo();
    matrix[`layer_${layer}`] = { gate: 1.0, up: 1.0, down: 1.0 };
    matrix = matrix;
    countModified();
  }

  function resetAllCells() {
    pushPlanUndo();
    matrix = blankMatrix();
    countModified();
  }

  // Apply a per-layer profile (from the FunctionProfiler) to the Plan matrix,
  // writing only the targeted components. Math lives in src/lib/surgery.
  function writeProfile(profile) {
    const comps = activeTarget === 'all' ? COMPONENTS : [activeTarget];
    const map = profileToMultiplierMap(profile, { target: activeTarget, components: COMPONENTS });
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      const key = `layer_${i}`;
      for (const c of comps) matrix[key][c] = map[key][c];
    }
    matrix = matrix;
    countModified();
  }

  function applyProfile(profile) {
    pushPlanUndo();
    writeProfile(profile);
  }

  // Quick Action → stamp its declarative writes onto the Plan matrix.
  function applyQuickAction(key) {
    const action = quickActionByKey(key);
    if (!action) return;
    pushPlanUndo();
    for (const w of action.writes(TOTAL_LAYERS)) {
      if (matrix[`layer_${w.layer}`]) matrix[`layer_${w.layer}`][w.comp] = w.value;
    }
    matrix = matrix;
    countModified();
  }

  // Component shown in the heatmap overview ('all' → gate as representative).
  $: heatmapComp = activeTarget === 'all' ? 'gate' : activeTarget;
  $: heatmapValues = Array.from({ length: TOTAL_LAYERS }, (_, i) =>
    matrix[`layer_${i + 1}`]?.[heatmapComp] ?? 1
  );

  // Grouped per-layer editor (host-owned matrix). Instant local edit, no IPC.
  let layerSearch = '';
  function setLayerValue(layer, comp, value) {
    const key = `layer_${layer}`;
    if (!matrix[key]) return;
    matrix[key][comp] = value;
    matrix = matrix;
    countModified();
  }

  function saveNote() {
    const key = `layer_${selectedLayer}`;
    if (noteInput.trim()) notes[key] = noteInput.trim();
    else delete notes[key];
    notes = notes;
  }

  function cellTextColor(val) {
    if (val === 1.0) return '#666';
    if (val > 1.0) return '#4CAF50';
    return '#f44';
  }

  // ==================== Safety / validation ====================

  async function loadSafetyBounds() {
    try {
      safetyBounds = await invoke('surgery_get_safety');
    } catch {
      safetyBounds = {
        min_multiplier: 0.1,
        max_multiplier: 10.0,
        require_confirmation: true,
      };
    }
  }

  async function validateCurrentCell() {
    if (!safetyBounds) return;
    const val = matrix[`layer_${selectedLayer}`]?.[selectedComp];
    if (val === undefined) return;
    // Use the real captured baseline for this slot if the region has been
    // tagged and read at least once; otherwise fall back to 1.0 as a
    // neutral placeholder (validation is then a rough guide only — the
    // predicted-value warning is meaningless until this slot is actually
    // attached and baselined).
    const slot = `layer_${selectedLayer}.${selectedComp}`;
    const tagged = tags[slot];
    const baseline = (tagged && typeof tagged.baseline_value === 'number') ? tagged.baseline_value : 1.0;
    try {
      lastValidation = await invoke('surgery_validate', {
        multiplier: val,
        currentValue: baseline,
        slot,
      });
    } catch {
      lastValidation = null;
    }
  }

  // ==================== Plan CRUD ====================

  async function loadPlansList() {
    try {
      savedPlans = await invoke('surgery_list_plans');
    } catch {
      savedPlans = [];
    }
  }

  async function loadProfiles() {
    try {
      profiles = await invoke('surgery_list_profiles');
    } catch {
      profiles = [];
    }
  }

  async function savePlan() {
    try {
      await invoke('surgery_save_plan', {
        plan: {
          name: planName,
          matrix,
          notes,
          source: 'manual',
          created_at: 0,
          modified_at: 0,
        },
      });
      await loadPlansList();
    } catch (e) {
      error = String(e);
    }
  }

  async function loadPlan(slug) {
    try {
      const plan = await invoke('surgery_load_plan', { slug });
      planName = plan.name;
      matrix = plan.matrix;
      notes = plan.notes || {};
      countModified();
    } catch (e) {
      error = String(e);
    }
  }

  async function deletePlan(slug) {
    try {
      await invoke('surgery_delete_plan', { slug });
      await loadPlansList();
    } catch (e) {
      error = String(e);
    }
  }

  async function newPlanFromPreset(presetName) {
    try {
      const plan = await invoke('surgery_new_plan_from_preset', { profileName: presetName });
      planName = plan.name;
      matrix = plan.matrix;
      notes = plan.notes || {};
      countModified();
    } catch (e) {
      error = String(e);
    }
  }

  async function exportPlan() {
    try {
      const plan = {
        name: planName,
        matrix,
        notes,
        source: 'manual',
        created_at: 0,
        modified_at: 0,
      };
      const blob = new Blob([JSON.stringify(plan, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${planName.replace(/\s+/g, '_')}_${new Date().toISOString().slice(0, 19).replace(/[:-]/g, '')}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      error = String(e);
    }
  }

  // ==================== Injection (baseline-aware, idempotent) ====================

  async function applyPlanToAttachment() {
    if (!pid) { error = 'No process attached'; return; }
    try {
      const result = await invoke('surgery_apply_plan', {
        pid: parseInt(pid),
        plan: { name: planName, matrix, notes, source: 'manual', created_at: 0, modified_at: 0 },
      });
      if (result.errors?.length > 0) error = result.errors.join('; ');
      await loadInjectionHistory();
      await loadLog();
    } catch (e) {
      error = String(e);
    }
  }

  async function applyProfileDirect(name) {
    if (!pid) return;
    try {
      const result = await invoke('surgery_apply_profile', { pid: parseInt(pid), profileName: name });
      if (result.errors?.length > 0) error = result.errors.join('; ');
      await loadInjectionHistory();
      await loadLog();
    } catch (e) {
      error = String(e);
    }
  }

  async function loadInjectionHistory() {
    try {
      injectionHistory = await invoke('surgery_get_history');
    } catch {
      injectionHistory = [];
    }
  }

  async function undoLastInjection() {
    if (!pid) return;
    try {
      await invoke('surgery_undo', { pid: parseInt(pid) });
      await loadInjectionHistory();
    } catch (e) {
      error = String(e);
    }
  }

  // ==================== Log ====================

  async function loadLog() {
    try {
      logEntries = await invoke('surgery_read_log', { limit: logLimit });
    } catch {
      logEntries = [];
    }
  }

  // ==================== Computed ====================

  $: currentNote = notes[`layer_${selectedLayer}`] || '';
  $: { noteInput = currentNote; }
  $: selectedData = matrix[`layer_${selectedLayer}`] || { gate: 1.0, up: 1.0, down: 1.0 };
  $: tagCount = Object.keys(tags).length;
  $: undoableInjections = injectionHistory.filter(h => !h.undone).length;
</script>

<div class="ms-root">
  <!-- Top-level tabs -->
  <div class="ms-toptabs">
    <button class:active={topTab === 'conversation'} on:click={() => topTab = 'conversation'}>
      💬 Conversation
    </button>
    <button class:active={topTab === 'surgery'} on:click={() => topTab = 'surgery'}>
      🔬 Surgery
    </button>
    <div class="ms-toptabs-status">
      <span class:connected={chatConnected} class:disconnected={!chatConnected}>
        {chatConnected ? '● Chat OK' : '○ Chat Offline'}
      </span>
      <span class:connected={attached} class:disconnected={!attached}>
        {attached ? `● PID ${pid}` : '○ Not Attached'}
      </span>
      {#if priorInjectionCount > 0}
        <span class="warn-badge" title="This process already has {priorInjectionCount} prior injection(s) logged — current memory may not be factory baseline.">
          ⚠ {priorInjectionCount} prior injections
        </span>
      {/if}
    </div>
  </div>

  {#if topTab === 'conversation'}
    <!-- ============ CONVERSATION VIEW: chat-forward, full stage ============ -->
    <div class="ms-conversation">
      <div class="ms-messages ms-messages-wide">
        {#each messages as msg}
          <div class="ms-message" class:user={msg.role === 'user'} class:assistant={msg.role === 'assistant'}>
            <div class="ms-msg-role">{msg.role}</div>
            <div class="ms-msg-content">{msg.content}</div>
          </div>
        {/each}
        {#if messages.length === 0}
          <div class="ms-empty-chat">Start a conversation with Gemma 4 31B.</div>
        {/if}
      </div>
      {#if turns.length > 0}
        <div class="ms-ledger-dock" style="padding: 0 12px 8px;">
          <TurnChangeLedger {injectionHistory} {turns} />
        </div>
      {/if}
      <div class="ms-input-area">
        {#if chatError}<div class="ms-error">{chatError}</div>{/if}
        <textarea
          bind:value={inputText}
          on:keydown|preventDefault={(e) => e.key === 'Enter' && !e.shiftKey && sendMessage()}
          placeholder="Message Gemma..."
          disabled={streaming}
        />
        <button class="ms-send" on:click={sendMessage} disabled={streaming || !inputText.trim()}>
          {streaming ? '...' : 'Send'}
        </button>
      </div>
    </div>
  {:else}
    <!-- ============ SURGERY VIEW: dense 3-column ============ -->
    <div class="ms-surgery-layout">
      <!-- Column 1: Chat (always visible) -->
      <div class="ms-col ms-col-chat">
        <div class="ms-col-header">Chat</div>
        <div class="ms-messages">
          {#each messages as msg}
            <div class="ms-message" class:user={msg.role === 'user'} class:assistant={msg.role === 'assistant'}>
              <div class="ms-msg-role">{msg.role}</div>
              <div class="ms-msg-content">{msg.content}</div>
            </div>
          {/each}
          {#if messages.length === 0}
            <div class="ms-empty-chat">No messages yet.</div>
          {/if}
        </div>
        <div class="ms-input-area">
          {#if chatError}<div class="ms-error">{chatError}</div>{/if}
          <textarea
            bind:value={inputText}
            on:keydown|preventDefault={(e) => e.key === 'Enter' && !e.shiftKey && sendMessage()}
            placeholder="Message Gemma..."
            disabled={streaming}
          />
          <button class="ms-send" on:click={sendMessage} disabled={streaming || !inputText.trim()}>
            {streaming ? '...' : 'Send'}
          </button>
        </div>
      </div>

      <!-- Column 2: Plan Matrix editor -->
      <div class="ms-col ms-col-plan">
        <div class="ms-col-header">
          <span>Plan: {planName}</span>
          <span class="ms-stat">{modifiedCount}/180 modified</span>
        </div>

        {#if !attached}
          <div class="ms-attach-banner ms-attach-banner-warn">
            ○ No process attached — Plan edits save fine, but "Apply to Attachment" is disabled until a target is found (see Attachment column →).
          </div>
        {:else if priorInjectionCount > 0}
          <div class="ms-attach-banner ms-attach-banner-caution">
            ⚠ PID {pid} already has {priorInjectionCount} prior injection(s) logged — current memory may not be factory baseline. Applying this Plan overwrites relative to captured baseline, not current live state.
          </div>
        {/if}

        <div class="ms-plan-toolbar">
          <input type="text" bind:value={planName} class="ms-plan-name-input" placeholder="Plan name" />
          <button on:click={undoPlanEdit} disabled={planUndoStack.length === 0} title="Undo Plan edit">↩ Undo</button>
          <button on:click={savePlan} class="ms-btn-green">💾 Save</button>
          <button on:click={exportPlan}>↓ Export JSON</button>
          <button
            on:click={applyPlanToAttachment}
            disabled={!attached}
            class="ms-btn-primary"
            title={attached ? 'Inject this Plan into the attached process (baseline-aware, idempotent)' : 'No process attached — find or scan a target in the Attachment column first'}
          >
            ⚡ Apply to Attachment
          </button>
          <button on:click={resetAllCells} class="ms-btn-red">Reset All</button>
        </div>

        <div class="ms-plan-body">
          <div class="ms-matrix">
            <div class="ms-matrix-header">
              <div class="ms-mh ms-mh-layer">Layer</div>
              <div class="ms-mh">Gate</div>
              <div class="ms-mh">Up</div>
              <div class="ms-mh">Down</div>
            </div>
            <div class="ms-matrix-body">
              {#each Array(TOTAL_LAYERS) as _, idx}
                {@const layer = idx + 1}
                {@const key = `layer_${layer}`}
                {@const data = matrix[key] || { gate: 1.0, up: 1.0, down: 1.0 }}
                {@const isFullAttn = FULL_ATTN_LAYERS.has(layer)}
                {@const isSelected = selectedLayer === layer}
                {@const hasNote = !!notes[key]}
                <div
                  class="ms-mrow"
                  class:ms-mrow-selected={isSelected}
                  class:ms-mrow-full-attn={isFullAttn}
                  on:click={() => { selectedLayer = layer; validateCurrentCell(); }}
                >
                  <div class="ms-mcell ms-mcell-layer">
                    <span class="ms-layer-num">L{String(layer).padStart(2, '0')}</span>
                    {#if isFullAttn}<span class="ms-attn-badge" title="Full global attention layer">◆</span>{/if}
                    {#if hasNote}<span class="ms-note-badge" title={notes[key]}>📝</span>{/if}
                  </div>
                  {#each COMPONENTS as comp}
                    {@const val = data[comp]}
                    <div
                      class="ms-mcell ms-mcell-value"
                      class:ms-mcell-active={isSelected && selectedComp === comp}
                      on:click|stopPropagation={() => { selectedLayer = layer; selectedComp = comp; validateCurrentCell(); }}
                    >
                      <input
                        type="range"
                        class="ms-cell-slider"
                        min="0.1" max="3" step="0.001"
                        value={val}
                        style="--fill-color: {cellTextColor(val)}; --fill-pct: {sliderFillPct(val)}%"
                        on:input={(e) => setValueLive(layer, comp, parseFloat(e.target.value))}
                        on:change={(e) => setValueCommit(layer, comp, parseFloat(e.target.value))}
                        on:click|stopPropagation
                      />
                      <span class="ms-cell-val" style="color: {cellTextColor(val)}">{val.toFixed(3)}</span>
                    </div>
                  {/each}
                </div>
              {/each}
            </div>
          </div>

          <div class="ms-plan-sidebar">
            <!-- Inspector + inline validation -->
            <div class="ms-panel ms-inspector">
              <h3>◆ Layer {selectedLayer} Inspector</h3>
              <div class="ms-inspector-type">
                {FULL_ATTN_LAYERS.has(selectedLayer) ? '🔵 Full Global Attention' : '⚪ Local/Sliding Window'}
              </div>
              {#each COMPONENTS as comp}
                {@const val = selectedData[comp]}
                <div class="ms-inspector-row">
                  <span class="ms-inspector-label">{comp}:</span>
                  <span class="ms-inspector-val" style="color: {cellTextColor(val)}">{val.toFixed(4)}</span>
                  <div class="ms-inspector-nudge">
                    <button on:click={() => nudge(selectedLayer, comp, -0.1)}>−.1</button>
                    <button on:click={() => nudge(selectedLayer, comp, -0.01)}>−.01</button>
                    <button on:click={() => nudge(selectedLayer, comp, 0.01)}>+.01</button>
                    <button on:click={() => nudge(selectedLayer, comp, 0.1)}>+.1</button>
                    <button on:click={() => resetCell(selectedLayer, comp)}>⟲</button>
                  </div>
                </div>
              {/each}
              {#if lastValidation}
                {#if !tags[`layer_${selectedLayer}.${selectedComp}`]}
                  <div class="ms-validation-note">ℹ Not tagged yet — predicted-value checks use a placeholder baseline of 1.0, not this slot's real memory value.</div>
                {/if}
                {#if lastValidation.errors.length > 0}
                  <div class="ms-validation ms-validation-error">
                    {#each lastValidation.errors as e}<div>✕ {e}</div>{/each}
                  </div>
                {/if}
                {#if lastValidation.warnings.length > 0}
                  <div class="ms-validation ms-validation-warn">
                    {#each lastValidation.warnings as w}<div>⚠ {w}</div>{/each}
                  </div>
                {/if}
              {/if}
              <button class="ms-btn-full" on:click={() => resetLayer(selectedLayer)}>Reset Layer {selectedLayer}</button>
            </div>

            <div class="ms-panel">
              <h3>📝 Layer Note</h3>
              <input type="text" bind:value={noteInput} placeholder="Note for L{selectedLayer}..." on:keydown={(e) => e.key === 'Enter' && saveNote()} />
              <button class="ms-btn-full" on:click={saveNote}>Save Note</button>
            </div>

            <div class="ms-panel">
              <h3>⚡ Quick Actions</h3>
              <QuickActionsBar on:apply={(e) => applyQuickAction(e.detail)} />
            </div>

            <div class="ms-panel">
              <h3>▦ Layer Overview</h3>
              <LayerHeatmap
                values={heatmapValues}
                activeComp={heatmapComp}
                selectedLayer={selectedLayer}
                on:selectLayer={(e) => selectedLayer = e.detail}
              />
            </div>

            <div class="ms-panel">
              <h3>⊕ Target Component</h3>
              <div class="ms-target-buttons">
                {#each ['all', 'gate', 'up', 'down'] as t}
                  <button class:ms-btn-active={activeTarget === t} on:click={() => activeTarget = t}>{t.toUpperCase()}</button>
                {/each}
              </div>
            </div>

            <div class="ms-panel">
              <h3>🎚 Per-Layer — {heatmapComp}</h3>
              <input
                type="text"
                bind:value={layerSearch}
                placeholder="Search layers (e.g. 'reasoning')…"
                style="width:100%; box-sizing:border-box; margin-bottom:8px;"
              />
              <LayerGroups
                values={heatmapValues}
                comp={heatmapComp}
                search={layerSearch}
                onSet={setLayerValue}
              />
            </div>

            <div class="ms-panel">
              <FunctionProfiler
                n={TOTAL_LAYERS}
                onApply={applyProfile}
                applyLabel={`Apply → ${activeTarget.toUpperCase()}`}
              />
            </div>

            <div class="ms-panel">
              <h3>📂 Saved Plans</h3>
              {#each savedPlans as p}
                <div class="ms-plan-row">
                  <span class="ms-plan-row-name" title={p.source}>{p.name}</span>
                  <button on:click={() => loadPlan(p.name.toLowerCase().replace(/[^a-z0-9_-]/g, '_'))}>Load</button>
                  <button class="ms-btn-red-sm" on:click={() => deletePlan(p.name.toLowerCase().replace(/[^a-z0-9_-]/g, '_'))}>✕</button>
                </div>
              {/each}
              {#if savedPlans.length === 0}<div class="ms-empty-note">No saved plans yet.</div>{/if}
            </div>

            <div class="ms-panel">
              <h3>✦ New Plan From Preset</h3>
              {#each profiles as profile}
                <button class="ms-preset-btn" on:click={() => newPlanFromPreset(profile.name)}>
                  <span class="ms-preset-name">{profile.name.replace(/_/g, ' ')}</span>
                  <span class="ms-preset-desc">{profile.description}</span>
                </button>
              {/each}
            </div>

            {#if undoableInjections > 0}
              <div class="ms-panel">
                <h3>↶ Injection Undo (current attachment)</h3>
                <button class="ms-btn-full ms-btn-red" on:click={undoLastInjection}>
                  Undo Last Injection ({undoableInjections})
                </button>
              </div>
            {/if}
          </div>
        </div>
      </div>

      <!-- Column 3: Attachment tools (Discover / Log) -->
      <div class="ms-col ms-col-attach">
        <div class="ms-col-header">
          <span>Attachment</span>
          <span class="ms-stat">{tagCount}/180 tagged</span>
        </div>

        <div class="ms-attach-tabs">
          <button class:active={surgeryPanel === 'scan'} on:click={() => surgeryPanel = 'scan'}>Scan</button>
          <button class:active={surgeryPanel === 'discover'} on:click={() => surgeryPanel = 'discover'}>Discover</button>
          <button class:active={surgeryPanel === 'log'} on:click={() => { surgeryPanel = 'log'; loadLog(); }}>Log</button>
        </div>

        {#if error}<div class="ms-error">{error}</div>{/if}

        {#if surgeryPanel === 'scan'}
          <div class="ms-attach-content">
            <div class="ms-scan-controls">
              <input type="text" bind:value={pid} placeholder="PID" class="ms-input-pid" />
              <button on:click={findPid}>Find :8000</button>
              <button on:click={scanRegions} disabled={scanning}>{scanning ? 'Scanning...' : 'Scan'}</button>
            </div>
            <div class="ms-scan-controls">
              <input type="text" bind:value={filterLabel} placeholder="Label filter" />
              <input type="number" bind:value={minSizeMb} placeholder="Min MB" class="ms-input-min" />
            </div>
            {#if regions.length > 0}
              <div class="ms-summary">{regions.length} regions | {groups.reduce((s, g) => s + g.count, 0)} grouped</div>
            {/if}
            <div class="ms-tags-list">
              {#each Object.entries(tags).sort() as [slot, info]}
                <div class="ms-tag-entry">
                  <span class="ms-tag-slot">{slot}</span>
                  <span class="ms-tag-addr">0x{info.address.slice(0, 10)}...</span>
                </div>
              {/each}
              {#if Object.keys(tags).length === 0}<div class="ms-empty-note">No tagged regions yet — use Discover.</div>{/if}
            </div>
          </div>
        {/if}

        {#if surgeryPanel === 'discover'}
          <div class="ms-attach-content">
            <button class="ms-btn-full ms-btn-primary" on:click={analyzeRegions} disabled={analyzing || groups.length === 0}>
              {analyzing ? 'Analyzing...' : '🔎 Analyze Regions'}
            </button>
            {#if acceptedCount > 0 && suggestions.length === 0}
              <div class="ms-accept-confirm">✓ Accepted {acceptedCount} region{acceptedCount === 1 ? '' : 's'} — tagged and ready for use in the Plan matrix.</div>
            {/if}
            {#if suggestions.length > 0}
              <button class="ms-btn-full ms-btn-green" on:click={acceptAllSuggestions}>
                ✓ Accept All ({suggestions.length})
              </button>
              <div class="ms-suggestions-list">
                {#each suggestions as s}
                  <div class="ms-suggestion-row">
                    <span class="ms-sugg-slot">L{s.layer}.{s.component}</span>
                    <span class="ms-sugg-conf" style="color: {s.confidence > 0.8 ? '#4CAF50' : s.confidence > 0.5 ? '#fa0' : '#f44'}">
                      {(s.confidence * 100).toFixed(0)}%
                    </span>
                    <button class="ms-btn-sm" on:click={() => acceptSuggestion(s)}>✓</button>
                  </div>
                {/each}
              </div>
            {:else}
              <div class="ms-empty-note">Scan first, then Analyze to get confidence-scored suggestions.</div>
            {/if}
            <div class="ms-ref-block">
              <h3>Architecture Reference</h3>
              <pre>{GEMMA_REF}</pre>
            </div>
          </div>
        {/if}

        {#if surgeryPanel === 'log'}
          <div class="ms-attach-content">
            <div class="ms-log-controls">
              <button on:click={loadLog}>↻ Refresh</button>
              <span class="ms-stat">{logEntries.length} entries</span>
            </div>
            <div class="ms-log-list">
              {#each logEntries as entry}
                <div class="ms-log-entry">
                  <div class="ms-log-row">
                    <span class="ms-log-slot">{entry.slot}</span>
                    <span class="ms-log-plan">{entry.plan_name || '(direct)'}</span>
                  </div>
                  <div class="ms-log-row">
                    <span class="ms-log-vals">{entry.baseline_value.toFixed(3)} → {entry.value_after.toFixed(3)}</span>
                    <span class="ms-log-mult">×{entry.multiplier.toFixed(2)}</span>
                    <span class="ms-log-pid">pid {entry.pid}</span>
                  </div>
                </div>
              {/each}
              {#if logEntries.length === 0}<div class="ms-empty-note">No injections logged yet.</div>{/if}
            </div>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .ms-root {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    font-size: 13px;
  }

  /* Top-level tabs */
  .ms-toptabs {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 8px 16px;
    background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .ms-toptabs button {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 6px;
    padding: 8px 16px;
    color: var(--text-secondary, #ccc);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }

  .ms-toptabs button.active {
    background: var(--accent-primary, #4a9);
    color: var(--bg-primary, #08080c);
    border-color: var(--accent-primary, #4a9);
  }

  .ms-toptabs-status {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 16px;
    font-size: 11px;
  }

  .connected { color: var(--accent-primary, #4a9); }
  .disconnected { color: var(--accent-error, #f44); }
  .warn-badge {
    background: rgba(255, 170, 0, 0.15);
    color: var(--accent-warning, #fa0);
    padding: 3px 8px;
    border-radius: 4px;
    font-weight: 600;
  }

  /* Conversation view */
  .ms-conversation {
    flex: 1;
    display: flex;
    flex-direction: column;
    max-width: 900px;
    margin: 0 auto;
    width: 100%;
    overflow: hidden;
  }

  .ms-messages-wide {
    padding: 24px;
  }

  .ms-empty-chat {
    color: var(--text-disabled, #666);
    text-align: center;
    margin-top: 60px;
    font-size: 14px;
  }

  /* Shared chat styles */
  .ms-messages {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .ms-message {
    max-width: 85%;
    padding: 10px 14px;
    border-radius: 8px;
  }

  .ms-message.user {
    background: rgba(var(--accent-primary-rgb, 68, 170, 153), 0.18);
    align-self: flex-end;
  }

  .ms-message.assistant {
    background: var(--bg-tertiary, #1a1a24);
    align-self: flex-start;
  }

  .ms-msg-role {
    font-size: 10px;
    color: var(--text-disabled, #666);
    margin-bottom: 4px;
    text-transform: uppercase;
  }

  .ms-msg-content {
    white-space: pre-wrap;
  }

  .ms-input-area {
    padding: 12px;
    background: var(--bg-secondary, #0d0d12);
    border-top: 1px solid var(--border-primary, #1a1a24);
    display: flex;
    gap: 8px;
  }

  .ms-error {
    background: rgba(244, 68, 68, 0.08);
    color: var(--accent-error, #f44);
    padding: 6px 10px;
    border-radius: 4px;
    font-size: 11px;
    margin-bottom: 8px;
  }

  textarea {
    flex: 1;
    background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 6px;
    padding: 10px;
    color: var(--text-primary, #fff);
    font-family: inherit;
    font-size: 13px;
    resize: none;
    height: 60px;
  }

  .ms-send {
    background: var(--accent-primary, #4a9);
    border: none;
    border-radius: 6px;
    padding: 8px 20px;
    color: var(--bg-primary, #08080c);
    font-weight: 600;
    cursor: pointer;
  }

  .ms-send:disabled { opacity: 0.4; cursor: default; }

  /* Surgery 3-column layout */
  .ms-surgery-layout {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .ms-col {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-right: 1px solid var(--border-primary, #1a1a24);
  }

  .ms-col-chat {
    width: 340px;
    flex: none;
    background: var(--bg-secondary, #0d0d12);
  }

  .ms-col-plan {
    flex: 1;
    min-width: 0;
  }

  .ms-col-attach {
    width: 340px;
    flex: none;
    background: var(--bg-secondary, #0d0d12);
    border-right: none;
  }

  .ms-col-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 10px 14px;
    background: var(--bg-tertiary, #1a1a24);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
    font-size: 12px;
    font-weight: 700;
    color: var(--accent-primary, #4a9);
  }

  .ms-stat {
    font-size: 10px;
    color: var(--text-disabled, #666);
    font-weight: 400;
  }

  /* Plan toolbar */
  .ms-attach-banner {
    padding: 8px 14px;
    font-size: 11px;
    line-height: 1.5;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .ms-attach-banner-warn {
    background: rgba(96, 165, 250, 0.08);
    color: #93c5fd;
  }

  .ms-attach-banner-caution {
    background: rgba(255, 170, 0, 0.1);
    color: var(--accent-warning, #fa0);
  }

  .ms-plan-toolbar {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 12px;
    background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
    flex-wrap: wrap;
  }

  .ms-plan-toolbar button, .ms-attach-tabs button, .ms-toptabs button, .ms-target-buttons button {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 5px;
    padding: 6px 10px;
    color: var(--text-secondary, #ccc);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }

  .ms-plan-toolbar button:disabled { opacity: 0.4; cursor: default; }
  .ms-plan-name-input {
    background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 5px;
    padding: 6px 10px;
    color: var(--text-primary, #fff);
    font-size: 12px;
    width: 160px;
  }

  .ms-btn-primary { background: var(--accent-primary, #4a9) !important; color: var(--bg-primary, #08080c) !important; }
  .ms-btn-green { background: rgba(76, 175, 80, 0.15) !important; color: var(--accent-success, #4CAF50) !important; }
  .ms-btn-red { background: rgba(244, 68, 68, 0.12) !important; color: var(--accent-error, #f44) !important; }
  .ms-btn-red-sm { background: rgba(244, 68, 68, 0.12) !important; color: var(--accent-error, #f44) !important; padding: 2px 6px !important; font-size: 10px !important; }
  .ms-btn-orange { background: rgba(255, 170, 0, 0.12) !important; color: var(--accent-warning, #fa0) !important; }
  .ms-btn-full { width: 100%; margin-top: 6px; display: block; }
  .ms-btn-active { background: var(--accent-primary, #4a9) !important; color: var(--bg-primary, #08080c) !important; }
  .ms-btn-sm { padding: 2px 8px !important; font-size: 10px !important; }

  /* Plan body: matrix + sidebar */
  .ms-plan-body {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .ms-matrix {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-right: 1px solid var(--border-primary, #1a1a24);
  }

  .ms-matrix-header {
    display: flex;
    background: var(--bg-tertiary, #1a1a24);
    border-bottom: 2px solid var(--border-primary, #1a1a24);
  }

  .ms-mh {
    flex: 1;
    padding: 8px 12px;
    font-size: 11px;
    font-weight: 700;
    color: var(--accent-primary, #4a9);
    text-transform: uppercase;
  }

  .ms-mh-layer { width: 90px; flex: none; }

  .ms-matrix-body {
    overflow-y: auto;
    flex: 1;
  }

  .ms-mrow {
    display: flex;
    border-bottom: 1px solid var(--bg-tertiary, #1a1a24);
    cursor: pointer;
  }

  .ms-mrow:nth-child(even) { background: var(--bg-tertiary, #1a1a24); }
  .ms-mrow:hover { background: var(--bg-hover, rgba(255,255,255,0.05)); }
  .ms-mrow-selected { background: var(--bg-hover, rgba(255,255,255,0.08)) !important; border-left: 3px solid var(--accent-primary, #4a9); }
  .ms-mrow-full-attn {
    border-left: 3px solid #60a5fa;
    background: rgba(96, 165, 250, 0.05);
  }
  .ms-mrow-full-attn:nth-child(even) { background: rgba(96, 165, 250, 0.08); }
  .ms-mrow-selected.ms-mrow-full-attn { border-left: 3px solid #facc15; }

  .ms-mcell {
    flex: 1;
    padding: 6px 12px;
    font-size: 13px;
    display: flex;
    align-items: center;
  }

  .ms-mcell-layer { width: 90px; flex: none; gap: 6px; }
  .ms-layer-num { font-weight: 600; color: var(--text-primary, #fff); }
  .ms-attn-badge { color: #60a5fa; font-size: 10px; }
  .ms-note-badge { font-size: 10px; }

  .ms-mcell-value {
    font-family: 'JetBrains Mono', monospace;
    border-radius: 3px;
    margin: 1px 2px;
    gap: 8px;
    justify-content: flex-start;
  }

  .ms-mcell-active { outline: 2px solid var(--accent-primary, #4a9); outline-offset: -1px; }

  .ms-cell-val {
    font-weight: 600;
    font-size: 11px;
    width: 42px;
    flex: none;
    text-align: right;
  }

  /* Custom range slider — gradient-filled track colored by current value,
     glassy thumb. Fill color/percentage are set inline per-cell via CSS
     custom properties (--fill-color, --fill-pct) so this single ruleset
     drives all 180 sliders without per-cell <style> duplication. */
  .ms-cell-slider {
    -webkit-appearance: none;
    appearance: none;
    flex: 1;
    height: 6px;
    border-radius: 999px;
    background: linear-gradient(
      to right,
      var(--fill-color, #4a9) 0%,
      var(--fill-color, #4a9) var(--fill-pct, 50%),
      var(--bg-tertiary, #1a1a24) var(--fill-pct, 50%),
      var(--bg-tertiary, #1a1a24) 100%
    );
    outline: none;
    cursor: pointer;
    transition: box-shadow 0.15s ease;
  }

  .ms-cell-slider:hover {
    box-shadow: 0 0 0 3px rgba(255, 255, 255, 0.04);
  }

  .ms-cell-slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--fill-color, #4a9);
    border: 2px solid var(--bg-primary, #08080c);
    box-shadow: 0 0 6px rgba(0, 0, 0, 0.4), 0 0 0 1px rgba(255, 255, 255, 0.15);
    cursor: grab;
    transition: transform 0.1s ease;
  }

  .ms-cell-slider::-webkit-slider-thumb:active {
    cursor: grabbing;
    transform: scale(1.25);
  }

  .ms-cell-slider::-moz-range-thumb {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--fill-color, #4a9);
    border: 2px solid var(--bg-primary, #08080c);
    box-shadow: 0 0 6px rgba(0, 0, 0, 0.4), 0 0 0 1px rgba(255, 255, 255, 0.15);
    cursor: grab;
    transition: transform 0.1s ease;
  }

  .ms-cell-slider::-moz-range-thumb:active {
    cursor: grabbing;
    transform: scale(1.25);
  }

  .ms-cell-slider::-moz-range-track {
    background: transparent;
    border: none;
  }

  /* Plan sidebar */
  .ms-plan-sidebar {
    width: 280px;
    overflow-y: auto;
    padding: 10px;
    background: var(--bg-tertiary, #1a1a24);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .ms-panel {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 10px;
  }

  .ms-panel h3 {
    margin: 0 0 8px 0;
    font-size: 11px;
    color: var(--text-muted, #888);
    font-weight: 600;
  }

  .ms-inspector { border-color: var(--accent-primary, #4a9); }
  .ms-inspector-type { font-size: 11px; color: var(--text-disabled, #666); margin-bottom: 8px; }

  .ms-inspector-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .ms-inspector-label { width: 36px; font-size: 11px; color: var(--text-disabled, #666); text-transform: uppercase; }
  .ms-inspector-val { width: 55px; font-size: 12px; font-weight: 600; font-family: monospace; }
  .ms-inspector-nudge { display: flex; gap: 2px; }
  .ms-inspector-nudge button {
    padding: 2px 5px;
    font-size: 9px;
    background: var(--bg-tertiary, #1a1a24);
    color: var(--text-secondary, #ccc);
    border: none;
    border-radius: 3px;
    cursor: pointer;
  }

  .ms-validation {
    margin-top: 6px;
    padding: 6px 8px;
    border-radius: 4px;
    font-size: 10px;
  }
  .ms-validation-error { background: rgba(244, 68, 68, 0.1); color: var(--accent-error, #f44); }
  .ms-validation-warn { background: rgba(255, 170, 0, 0.1); color: var(--accent-warning, #fa0); }
  .ms-validation-note {
    margin-top: 6px;
    padding: 6px 8px;
    border-radius: 4px;
    font-size: 10px;
    background: rgba(96, 165, 250, 0.08);
    color: #93c5fd;
  }

  .ms-target-buttons { display: flex; gap: 4px; }
  .ms-macro-inputs { display: flex; gap: 8px; margin-bottom: 6px; }
  .ms-macro-inputs label, .ms-panel > label {
    font-size: 10px;
    color: var(--text-disabled, #666);
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
  }

  input[type="number"], input[type="text"] {
    background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 4px;
    padding: 6px 8px;
    color: var(--text-primary, #fff);
    font-size: 12px;
    font-family: inherit;
    width: 100%;
    box-sizing: border-box;
  }

  input:focus { outline: none; border-color: var(--accent-primary, #4a9); }

  .ms-plan-row {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    padding: 4px 0;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  .ms-plan-row-name { flex: 1; color: var(--accent-primary, #4a9); overflow: hidden; text-overflow: ellipsis; }
  .ms-plan-row button { font-size: 10px; padding: 2px 8px; }

  .ms-preset-btn {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 8px;
    text-align: left;
    width: 100%;
    margin-bottom: 6px;
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 6px;
    cursor: pointer;
  }
  .ms-preset-name { font-weight: 600; color: var(--accent-primary, #4a9); font-size: 11px; }
  .ms-preset-desc { font-size: 10px; color: var(--text-disabled, #666); margin-top: 2px; }

  .ms-empty-note { font-size: 11px; color: var(--text-disabled, #666); padding: 8px 0; }

  /* Attachment column */
  .ms-attach-tabs {
    display: flex;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .ms-attach-tabs button {
    flex: 1;
    border-radius: 0;
    border: none;
    border-bottom: 2px solid transparent;
    padding: 8px 4px;
    font-size: 10px;
  }

  .ms-attach-tabs button.active {
    border-bottom-color: var(--accent-primary, #4a9);
    color: var(--accent-primary, #4a9);
  }

  .ms-attach-content {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
  }

  .ms-scan-controls {
    display: flex;
    gap: 6px;
    margin-bottom: 8px;
  }

  .ms-input-pid { width: 70px; flex: none; }
  .ms-input-min { width: 70px; flex: none; }

  .ms-summary { font-size: 11px; color: var(--accent-primary, #4a9); margin-bottom: 8px; }

  .ms-accept-confirm {
    background: rgba(76, 175, 80, 0.1);
    color: var(--accent-success, #4CAF50);
    font-size: 11px;
    padding: 8px 10px;
    border-radius: 5px;
    margin-top: 8px;
  }

  .ms-tags-list, .ms-suggestions-list, .ms-log-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 8px;
  }

  .ms-tag-entry, .ms-suggestion-row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 10px;
    padding: 4px 6px;
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 4px;
  }

  .ms-tag-slot, .ms-sugg-slot { color: var(--accent-primary, #4a9); flex: 1; }
  .ms-tag-addr { color: var(--text-disabled, #666); font-family: monospace; }
  .ms-sugg-conf { font-weight: 600; width: 40px; text-align: right; }

  .ms-ref-block {
    margin-top: 16px;
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 6px;
    padding: 10px;
  }
  .ms-ref-block h3 { margin: 0 0 6px; font-size: 11px; color: var(--text-muted, #888); }
  .ms-ref-block pre {
    margin: 0;
    font-size: 10px;
    color: var(--text-disabled, #666);
    line-height: 1.4;
    white-space: pre-wrap;
    font-family: monospace;
  }

  .ms-log-controls {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  .ms-log-entry {
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 4px;
    padding: 6px 8px;
    font-size: 10px;
  }

  .ms-log-row { display: flex; justify-content: space-between; gap: 8px; }
  .ms-log-slot { color: var(--accent-primary, #4a9); font-weight: 600; }
  .ms-log-plan { color: var(--text-disabled, #666); }
  .ms-log-vals { color: var(--text-secondary, #ccc); font-family: monospace; }
  .ms-log-mult { color: var(--text-primary, #fff); }
  .ms-log-pid { color: var(--text-disabled, #666); }
</style>
