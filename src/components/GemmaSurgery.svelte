<script>
  /**
   * GemmaSurgery - Unified chat + model surgery interface
   * 
   * Features:
   * - Live chat with Gemma 4 31B
   * - Layer multiplier sliders with history/undo
   * - Real-time value monitoring
   * - Preset surgery profiles
   * - Safety bounds with confirmation
   */
  import { onMount, tick } from 'svelte';
  import { invoke } from '../lib/invoke.js';

  const DEFAULT_ENDPOINT = 'http://127.0.0.1:8000/v1/chat/completions';

  // Chat state
  let messages = [];
  let inputText = '';
  let streaming = false;
  let chatConnected = false;
  let endpoint = DEFAULT_ENDPOINT;
  let model = '';
  let systemPrompt = 'You are Gemma 4, a capable and thoughtful assistant.';
  let temperature = 0.7;
  let maxTokens = 4096;

  // Surgery state
  let pid = '';
  let surgeryConnected = false;
  let regions = [];
  let groups = [];
  let tags = {};
  let history = [];
  let monitoringState = null;
  let safetyBounds = null;
  let profiles = [];

  // UI state
  let surgeryPanel = 'multipliers'; // 'multipliers' | 'history' | 'monitor' | 'profiles'
  let showSafetySettings = false;
  let scanning = false;
  let error = '';
  let success = ''; // for operation completion feedback
  let applying = false; // loading state during injection
  let layerSearch = ''; // filter for 60 layers
  let layerGroup = 'all'; // 'all' | 'early' | 'middle' | 'late' for grouping
  let expandedGroups = new Set(['middle']); // which groups are expanded by default
  let activeMultiplierType = 'gate'; // 'gate' | 'up' | 'down' - which MLP projection is active
  let experimentNote = ''; // annotation for current changes

  // Layer multipliers (1-60 for each component) — initialized synchronously
  // so the template never sees an empty object during first render.
  function createDefaultMultipliers() {
    const m = {};
    for (let layer = 1; layer <= 60; layer++) {
      m[layer] = { gate: 1.0, up: 1.0, down: 1.0 };
    }
    return m;
  }
  let multipliers = createDefaultMultipliers();
  let defaultMultiplier = 1.0;

  // Quick action presets for common operations
  const quickActions = [
    { 
      name: 'Boost Reasoning', 
      desc: 'Enhance layers 31-40 (multi-hop, logic)',
      apply: () => {
        for (let l = 31; l <= 40; l++) {
          multipliers[l] = { ...multipliers[l], gate: 1.3, up: 1.2, down: 1.2 };
        }
        multipliers = multipliers;
      }
    },
    { 
      name: 'Dampen Attention', 
      desc: 'Reduce all local attention layers',
      apply: () => {
        for (let l = 1; l <= 60; l++) {
          if (l % 2 === 0) { // local attention
            multipliers[l] = { ...multipliers[l], gate: 0.7 };
          }
        }
        multipliers = multipliers;
      }
    },
    { 
      name: 'Enhance Coherence', 
      desc: 'Strengthen late layers for planning',
      apply: () => {
        for (let l = 41; l <= 50; l++) {
          multipliers[l] = { ...multipliers[l], gate: 1.4, up: 1.3, down: 1.3 };
        }
        multipliers = multipliers;
      }
    },
    { 
      name: 'Reset All', 
      desc: 'Return all multipliers to 1.0',
      apply: () => {
        multipliers = createDefaultMultipliers();
      }
    }
  ];

  function applyQuickAction(action) {
    action.apply();
    experimentNote = `${action.name}: ${action.desc}`;
  }

  // Layer semantics for Gemma 4 31B
  // Gemma alternates between local (sliding window) and global attention
  // MLP uses GeGLU with gate/up/down projections
  function getLayerInfo(layer) {
    const isLocalAttention = layer % 2 === 0; // even layers are local
    const attentionType = isLocalAttention ? 'local' : 'global';
    const windowSize = isLocalAttention ? '4K window' : 'full context';
    
    // Semantic descriptions based on position
    let functionDesc = '';
    if (layer <= 10) {
      functionDesc = 'Surface patterns, token embeddings';
    } else if (layer <= 20) {
      functionDesc = 'Syntax, early composition';
    } else if (layer <= 30) {
      functionDesc = 'Semantics, entity relations';
    } else if (layer <= 40) {
      functionDesc = 'Reasoning, multi-hop';
    } else if (layer <= 50) {
      functionDesc = 'Planning, coherence';
    } else {
      functionDesc = 'Output refinement, style';
    }
    
    return {
      attentionType,
      windowSize,
      functionDesc,
      icon: isLocalAttention ? '⟐' : '⟡' // local vs global symbol
    };
  }

  onMount(async () => {
    await checkChatConnection();
    await findPid();
    await loadProfiles();
    await loadSafetyBounds();
  });

  // ==================== Chat Functions ====================

  async function checkChatConnection() {
    const base = endpoint.replace('/v1/chat/completions', '');
    try {
      const res = await fetch(`${base}/v1/models`, { signal: AbortSignal.timeout(3000) });
      if (res.ok) {
        chatConnected = true;
        const data = await res.json();
        if (data.data?.[0]) {
          // Pick the gemma-4 model if available, otherwise first
          const gemma4 = data.data.find(m => m.id.includes('gemma-4'));
          model = gemma4 ? gemma4.id : data.data[0].id;
        }
      }
    } catch (e) {
      chatConnected = false;
      error = `Cannot reach server: ${e.message}`;
    }
  }

  async function sendMessage() {
    const text = inputText.trim();
    if (!text || streaming) return;

    inputText = '';
    messages = [...messages, { role: 'user', content: text }];
    messages = [...messages, { role: 'assistant', content: '' }];
    streaming = true;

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
      error = `Chat error: ${e.message}`;
    }

    streaming = false;
  }

  // ==================== Surgery Functions ====================

  async function findPid() {
    try {
      const found = await invoke('surgery_find_pid', { port: 8000 });
      if (found) {
        pid = String(found);
        surgeryConnected = true;
        await scanRegions();
      }
    } catch {
      surgeryConnected = false;
    }
  }

  async function scanRegions() {
    if (!pid) return;
    scanning = true;
    error = '';

    try {
      const result = await invoke('surgery_scan', {
        pid: parseInt(pid),
        filterLabel: 'IOAccelerator',
        minSizeMb: 0,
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

  async function loadProfiles() {
    try {
      profiles = await invoke('surgery_list_profiles');
    } catch {
      profiles = [];
    }
  }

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

  async function applyProfile(name) {
    if (!pid) return;

    try {
      const result = await invoke('surgery_apply_profile', {
        pid: parseInt(pid),
        profileName: name,
      });

      if (result.success > 0) {
        await loadHistory();
        await readValues();
      }

      if (result.errors.length > 0) {
        error = result.errors.join('; ');
      }
    } catch (e) {
      error = String(e);
    }
  }

  async function applyMultipliers() {
    if (!pid) return;

    // Preview: show what will change
    const changes = Object.entries(multipliers)
      .filter(([layer, comps]) => comps.gate !== 1.0 || comps.up !== 1.0 || comps.down !== 1.0)
      .length;

    if (changes === 0) {
      error = 'No multiplier changes to apply';
      return;
    }

    // Safety confirmation for large changes
    const maxMult = Math.max(...Object.values(multipliers).flatMap(c => [c.gate, c.up, c.down]));
    const minMult = Math.min(...Object.values(multipliers).flatMap(c => [c.gate, c.up, c.down]));
    
    if (safetyBounds?.require_confirmation && (maxMult > 2.0 || minMult < 0.5)) {
      if (!confirm(`Apply multipliers to ${changes} layers?\n\nRange: ${minMult.toFixed(2)}x — ${maxMult.toFixed(2)}x`)) {
        return;
      }
    }

    applying = true;
    error = '';
    success = '';

    // Convert UI multipliers to API format
    const multMap = {};
    for (const [layer, comps] of Object.entries(multipliers)) {
      const layerKey = `layer_${layer}`;
      multMap[layerKey] = comps;
    }

    try {
      const result = await invoke('surgery_inject', {
        pid: parseInt(pid),
        multipliers: multMap,
        profileName: null,
      });

      if (result.success > 0) {
        success = `✓ Applied to ${result.success} layers`;
        await loadHistory();
        await readValues();
      }

      if (result.errors.length > 0) {
        error = result.errors.join('; ');
      }
    } catch (e) {
      error = String(e);
    }

    applying = false;
  }

  async function loadHistory() {
    try {
      history = await invoke('surgery_get_history');
    } catch {
      history = [];
    }
  }

  async function undoLast() {
    if (!pid) return;

    try {
      await invoke('surgery_undo', { pid: parseInt(pid) });
      await loadHistory();
      await readValues();
    } catch (e) {
      error = String(e);
    }
  }

  async function readValues() {
    if (!pid) return;

    try {
      monitoringState = await invoke('surgery_get_monitoring');
    } catch {
      monitoringState = null;
    }
  }

  // ==================== Computed ====================

  $: tagCount = Object.keys(tags).length;
  $: hasHistory = history.length > 0;
  $: undoableCount = history.filter(h => !h.undone).length;

  // Filter and group layers for better navigation
  $: filteredLayers = (() => {
    let layers = Array.from({length: 60}, (_, i) => i + 1);
    
    // Search filter (applies across all groups)
    if (layerSearch) {
      const search = layerSearch.toLowerCase();
      layers = layers.filter(l => {
        const tag = tags[`layer_${l}`];
        return String(l).includes(search) || (tag && tag.toLowerCase().includes(search));
      });
    }
    
    return layers;
  })();

  // Group layers for progressive disclosure
  $: layerGroups = [
    { 
      name: 'early', 
      label: 'Early Layers (1-20)', 
      desc: 'Input embedding, initial feature extraction',
      layers: filteredLayers.filter(l => l <= 20),
      color: '#60a5fa'
    },
    { 
      name: 'middle', 
      label: 'Middle Layers (21-40)', 
      desc: 'Deep feature processing, attention patterns',
      layers: filteredLayers.filter(l => l > 20 && l <= 40),
      color: '#facc15'
    },
    { 
      name: 'late', 
      label: 'Late Layers (41-60)', 
      desc: 'Output projection, final representations',
      layers: filteredLayers.filter(l => l > 40),
      color: '#f87171'
    }
  ];

  // Count how many layers have modifications
  $: modifiedCount = Object.values(multipliers).filter(
    comps => comps.gate !== 1.0 || comps.up !== 1.0 || comps.down !== 1.0
  ).length;

  function toggleGroup(groupName) {
    if (expandedGroups.has(groupName)) {
      expandedGroups.delete(groupName);
    } else {
      expandedGroups.add(groupName);
    }
    expandedGroups = expandedGroups;
  }

  function expandAllGroups() {
    expandedGroups = new Set(['early', 'middle', 'late']);
  }

  function collapseAllGroups() {
    expandedGroups = new Set();
  }

  // ==================== Styles ====================
</script>

<div class="gs-container">
  <!-- Main Chat Area -->
  <div class="gs-chat">
    <div class="gs-chat-header">
      <h2>Gemma 4 31B</h2>
      <div class="gs-status">
        <span class:connected={chatConnected} class:disconnected={!chatConnected}>
          {chatConnected ? '● Chat OK' : '○ Chat Offline'}
        </span>
        <span class:connected={surgeryConnected} class:disconnected={!surgeryConnected}>
          {surgeryConnected ? `● PID ${pid}` : '○ Surgery Offline'}
        </span>
      </div>
    </div>

    <!-- Messages -->
    <div class="gs-messages">
      {#each messages as msg}
        <div class="gs-message" class:user={msg.role === 'user'} class:assistant={msg.role === 'assistant'}>
          <div class="gs-msg-role">{msg.role}</div>
          <div class="gs-msg-content">{msg.content}</div>
        </div>
      {/each}
    </div>

    <!-- Input -->
    <div class="gs-input-area">
      {#if error}
        <div class="gs-error">{error}</div>
      {/if}
      {#if success}
        <div class="gs-success">{success}</div>
      {/if}
      <textarea
        bind:value={inputText}
        on:keydown|preventDefault={(e) => e.key === 'Enter' && !e.shiftKey && sendMessage()}
        placeholder="Message Gemma..."
        disabled={streaming}
      />
      <button on:click={sendMessage} disabled={streaming || !inputText.trim()}>
        {streaming ? '...' : 'Send'}
      </button>
    </div>
  </div>

  <!-- Surgery Sidebar -->
  <div class="gs-surgery">
    <div class="gs-surgery-header">
      <h3>Model Surgery</h3>
      <span class="gs-tag-count">{tagCount}/180 tagged</span>
    </div>

    <!-- Panel Tabs -->
    <div class="gs-surgery-tabs">
      <button class:active={surgeryPanel === 'multipliers'} on:click={() => surgeryPanel = 'multipliers'}>
        Multipliers
      </button>
      <button class:active={surgeryPanel === 'profiles'} on:click={() => surgeryPanel = 'profiles'}>
        Profiles
      </button>
      <button class:active={surgeryPanel === 'history'} on:click={() => surgeryPanel = 'history'}>
        History ({undoableCount})
      </button>
      <button class:active={surgeryPanel === 'monitor'} on:click={() => surgeryPanel = 'monitor'}>
        Monitor
      </button>
    </div>

    <div class="gs-surgery-content">
      <!-- Multipliers Panel -->
      {#if surgeryPanel === 'multipliers'}
        <div class="gs-multipliers">
          <!-- Quick Actions -->
          <div class="gs-quick-actions">
            {#each quickActions as action}
              <button 
                class="gs-quick-btn" 
                on:click={() => applyQuickAction(action)}
                title={action.desc}
              >
                {action.name}
              </button>
            {/each}
          </div>

          <!-- MLP Projection Selector -->
          <div class="gs-projection-select">
            <span class="gs-proj-label">MLP Projection:</span>
            <button 
              class="gs-proj-btn" 
              class:active={activeMultiplierType === 'gate'}
              on:click={() => activeMultiplierType = 'gate'}
            >
              Gate
            </button>
            <button 
              class="gs-proj-btn" 
              class:active={activeMultiplierType === 'up'}
              on:click={() => activeMultiplierType = 'up'}
            >
              Up
            </button>
            <button 
              class="gs-proj-btn" 
              class:active={activeMultiplierType === 'down'}
              on:click={() => activeMultiplierType = 'down'}
            >
              Down
            </button>
          </div>

          <div class="gs-mult-controls">
            <input 
              type="text" 
              bind:value={layerSearch} 
              placeholder="Search layers... (try 'reasoning')"
              class="gs-search"
            >
            <button class="gs-expand-btn" on:click={expandAllGroups}>Expand</button>
            <button class="gs-expand-btn" on:click={collapseAllGroups}>Collapse</button>
          </div>

          <!-- Layer Heatmap Overview -->
          <div class="gs-heatmap">
            <div class="gs-heatmap-label">Overview:</div>
            <div class="gs-heatmap-grid">
              {#each Array.from({length: 60}, (_, i) => i + 1) as layer}
                {@const info = getLayerInfo(layer)}
                {@const mult = multipliers[layer][activeMultiplierType]}
                {@const delta = mult - 1.0}
                <div 
                  class="gs-heatmap-cell"
                  class:local={info.attentionType === 'local'}
                  class:global-att={info.attentionType === 'global'}
                  class:boosted={delta > 0.1}
                  class:dampened={delta < -0.1}
                  style="background: {delta === 0 ? 'var(--bg-tertiary, #1a1a24)' : delta > 0 ? `rgba(68, 170, 153, ${Math.min(delta * 0.5, 0.6)})` : `rgba(244, 68, 68, ${Math.min(Math.abs(delta) * 0.5, 0.6)})`}"
                  title="L{layer}: {mult.toFixed(2)}x ({info.functionDesc})"
                >
                  {layer}
                </div>
              {/each}
            </div>
            <div class="gs-heatmap-legend">
              <span class="gs-leg-item"><span class="gs-leg-box local"></span> Local</span>
              <span class="gs-leg-item"><span class="gs-leg-box global"></span> Global</span>
              <span class="gs-leg-item"><span class="gs-leg-box boosted"></span> Boosted</span>
              <span class="gs-leg-item"><span class="gs-leg-box dampened"></span> Dampened</span>
            </div>
          </div>

          <div class="gs-mult-actions">
            <span class="gs-mod-count">{modifiedCount} layer{modifiedCount !== 1 ? 's' : ''} modified</span>
            <button on:click={applyMultipliers} disabled={applying || !pid || modifiedCount === 0}>
              {applying ? 'Applying...' : 'Apply Changes'}
            </button>
          </div>

          <!-- Experiment Note -->
          <div class="gs-experiment-note">
            <input 
              type="text" 
              bind:value={experimentNote}
              placeholder="Add experiment note (what does this change do?)..."
              class="gs-note-input"
            >
          </div>

          <!-- Progressive disclosure: grouped layers -->
          <div class="gs-layer-groups">
            {#each layerGroups as group}
              <div class="gs-layer-group">
                <div 
                  class="gs-group-header" 
                  on:click={() => toggleGroup(group.name)}
                  style="border-left-color: {group.color}"
                >
                  <span class="gs-group-toggle">{expandedGroups.has(group.name) ? '▼' : '▶'}</span>
                  <span class="gs-group-label">{group.label}</span>
                  <span class="gs-group-count">{group.layers.length}</span>
                </div>
                
                {#if expandedGroups.has(group.name)}
                  <div class="gs-group-desc">{group.desc}</div>
                  <div class="gs-mult-layers">
                    {#each group.layers as layer}
                      {@const info = getLayerInfo(layer)}
                      {@const mult = multipliers[layer][activeMultiplierType]}
                      <div class="gs-layer-row" class:modified={mult !== 1.0}>
                        <span 
                          class="gs-layer-num" 
                          class:local={info.attentionType === 'local'}
                          class:global-att={info.attentionType === 'global'}
                          title={`${info.functionDesc}\nAttention: ${info.attentionType} (${info.windowSize})`}
                        >
                          <span class="gs-layer-icon">{info.icon}</span>
                          L{layer}
                        </span>
                        <input 
                          type="range" 
                          bind:value={multipliers[layer][activeMultiplierType]} 
                          min="0.1" 
                          max="3" 
                          step="0.1" 
                          class="gate"
                        >
                        <span class="gs-mult-val">{mult?.toFixed(1) || '1.0'}</span>
                        {#if mult !== 1.0}
                          <span class="gs-mult-delta" class:positive={mult > 1} class:negative={mult < 1}>
                            {mult > 1 ? '+' : ''}{((mult - 1) * 100).toFixed(0)}%
                          </span>
                        {/if}
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            {/each}
          </div>

          {#if filteredLayers.length === 0 && layerSearch}
            <div class="gs-empty">No layers match "{layerSearch}"</div>
          {/if}
        </div>
      {/if}

      <!-- Profiles Panel -->
      {#if surgeryPanel === 'profiles'}
        <div class="gs-profiles">
          {#each profiles as profile}
            <button class="gs-profile-btn" on:click={() => applyProfile(profile.name)}>
              <span class="gs-profile-name">{profile.name.replace(/_/g, ' ')}</span>
              <span class="gs-profile-desc">{profile.description}</span>
            </button>
          {/each}
        </div>
      {/if}

      <!-- History Panel -->
      {#if surgeryPanel === 'history'}
        <div class="gs-history">
          {#if undoableCount > 0}
            <button class="gs-undo-btn" on:click={undoLast}>
              ↶ Undo Last ({undoableCount})
            </button>
          {/if}

          <div class="gs-history-list">
            {#each history.slice().reverse() as record}
              <div class="gs-history-item" class:undone={record.undone}>
                <span class="gs-h-slot">{record.slot}</span>
                <span class="gs-h-val">{record.value_before.toFixed(2)} → {record.value_after.toFixed(2)}</span>
                <span class="gs-h-mult">×{record.multiplier.toFixed(2)}</span>
              </div>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Monitor Panel -->
      {#if surgeryPanel === 'monitor'}
        <div class="gs-monitor">
          <button on:click={readValues}>Refresh Values</button>

          {#if monitoringState}
            <div class="gs-monitor-stats">
              <div>Polls: {monitoringState.poll_count}</div>
              <div>Alerts: {monitoringState.alerts_count}</div>
            </div>

            <div class="gs-monitor-regions">
              {#each Object.entries(monitoringState.regions) as [slot, region]}
                <div class="gs-mon-region">
                  <span class="gs-mon-slot">{slot}</span>
                  <span class="gs-mon-value">
                    {region.history[region.history.length - 1]?.value.toFixed(4) || 'N/A'}
                  </span>
                  {#if region.last_drift}
                    <span class="gs-mon-drift" class:drift-high={region.last_drift > 10}>
                      {region.last_drift.toFixed(1)}% drift
                    </span>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .gs-container {
    height: 100%;
    display: flex;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    font-size: 13px;
  }

  /* Chat Area */
  .gs-chat {
    flex: 1;
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--border-primary, #1a1a24);
  }

  .gs-chat-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .gs-chat-header h2 {
    margin: 0;
    font-size: 14px;
    color: var(--accent-primary, #4a9);
  }

  .gs-status {
    display: flex;
    gap: 16px;
    font-size: 11px;
  }

  .connected { color: var(--accent-primary, #4a9); }
  .disconnected { color: var(--accent-error, #f44); }

  .gs-messages {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .gs-message {
    max-width: 80%;
    padding: 10px 14px;
    border-radius: 8px;
  }

  .gs-message.user {
    background: rgba(var(--accent-primary-rgb, 68, 170, 153), 0.18);
    align-self: flex-end;
  }

  .gs-message.assistant {
    background: var(--bg-tertiary, #1a1a24);
    align-self: flex-start;
  }

  .gs-msg-role {
    font-size: 10px;
    color: var(--text-disabled, #666);
    margin-bottom: 4px;
    text-transform: uppercase;
  }

  .gs-msg-content {
    white-space: pre-wrap;
  }

  .gs-input-area {
    padding: 12px;
    background: var(--bg-secondary, #0d0d12);
    border-top: 1px solid var(--border-primary, #1a1a24);
    display: flex;
    gap: 8px;
  }

  .gs-error {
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

  button {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 6px;
    padding: 8px 16px;
    color: var(--text-secondary, #ccc);
    font-family: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  button:hover:not(:disabled) {
    background: var(--bg-hover, rgba(255,255,255,0.05));
  }

  button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  /* Surgery Sidebar */
  .gs-surgery {
    width: 320px;
    display: flex;
    flex-direction: column;
    background: var(--bg-secondary, #0d0d12);
  }

  .gs-surgery-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .gs-surgery-header h3 {
    margin: 0;
    font-size: 13px;
    color: var(--accent-primary, #4a9);
  }

  .gs-tag-count {
    font-size: 10px;
    color: var(--text-disabled, #666);
  }

  .gs-surgery-tabs {
    display: flex;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .gs-surgery-tabs button {
    flex: 1;
    border: none;
    border-radius: 0;
    border-bottom: 2px solid transparent;
    padding: 8px 4px;
    font-size: 10px;
  }

  .gs-surgery-tabs button.active {
    border-bottom-color: var(--accent-primary, #4a9);
    color: var(--accent-primary, #4a9);
  }

  .gs-surgery-content {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
  }

  /* Multipliers */
  .gs-quick-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 12px;
  }

  .gs-quick-btn {
    padding: 6px 10px;
    font-size: 10px;
    background: rgba(68, 170, 153, 0.1);
    border-color: rgba(68, 170, 153, 0.3);
    color: var(--accent-primary, #4a9);
  }

  .gs-quick-btn:hover:not(:disabled) {
    background: rgba(68, 170, 153, 0.2);
  }

  .gs-projection-select {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 12px;
    padding: 8px;
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 4px;
  }

  .gs-proj-label {
    font-size: 10px;
    color: var(--text-disabled, #666);
  }

  .gs-proj-btn {
    padding: 4px 8px;
    font-size: 9px;
    border-radius: 3px;
  }

  .gs-proj-btn.active {
    background: var(--accent-primary, #4a9);
    color: var(--bg-primary, #08080c);
    border-color: var(--accent-primary, #4a9);
  }

  .gs-heatmap {
    margin-bottom: 12px;
    padding: 8px;
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 4px;
  }

  .gs-heatmap-label {
    font-size: 10px;
    color: var(--text-disabled, #666);
    margin-bottom: 6px;
  }

  .gs-heatmap-grid {
    display: grid;
    grid-template-columns: repeat(20, 1fr);
    gap: 2px;
    margin-bottom: 8px;
  }

  .gs-heatmap-cell {
    width: 100%;
    aspect-ratio: 1;
    border-radius: 2px;
    font-size: 7px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-primary, #fff);
    cursor: pointer;
    transition: transform 0.1s;
  }

  .gs-heatmap-cell:hover {
    transform: scale(1.3);
    z-index: 10;
  }

  .gs-heatmap-cell.local {
    border: 1px solid rgba(250, 204, 21, 0.3);
  }

  .gs-heatmap-cell.global-att {
    border: 1px solid rgba(68, 170, 153, 0.3);
  }

  .gs-heatmap-legend {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    font-size: 9px;
    color: var(--text-disabled, #666);
  }

  .gs-leg-item {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .gs-leg-box {
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }

  .gs-leg-box.local {
    background: var(--accent-warning, #facc15);
  }

  .gs-leg-box.global {
    background: var(--accent-primary, #4a9);
  }

  .gs-leg-box.boosted {
    background: rgba(68, 170, 153, 0.6);
  }

  .gs-leg-box.dampened {
    background: rgba(244, 68, 68, 0.6);
  }

  .gs-experiment-note {
    margin-bottom: 12px;
  }

  .gs-note-input {
    width: 100%;
    background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 4px;
    padding: 8px;
    color: var(--text-secondary, #ccc);
    font-size: 11px;
  }

  .gs-note-input::placeholder {
    color: var(--text-disabled, #666);
  }

  .gs-mult-controls {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .gs-search {
    flex: 1;
    background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 4px;
    padding: 6px 8px;
    color: var(--text-secondary, #ccc);
    font-size: 11px;
  }

  .gs-expand-btn {
    padding: 6px 10px;
    font-size: 10px;
  }

  .gs-mult-actions {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
    padding: 8px;
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 4px;
  }

  .gs-mod-count {
    font-size: 11px;
    color: var(--accent-primary, #4a9);
  }

  /* Layer groups - progressive disclosure */
  .gs-layer-groups {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .gs-layer-group {
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    overflow: hidden;
  }

  .gs-group-header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    background: var(--bg-tertiary, #1a1a24);
    cursor: pointer;
    border-left: 3px solid var(--accent-primary, #4a9);
    transition: background 0.15s;
  }

  .gs-group-header:hover {
    background: rgba(255, 255, 255, 0.03);
  }

  .gs-group-toggle {
    font-size: 10px;
    color: var(--text-disabled, #666);
    width: 12px;
  }

  .gs-group-label {
    flex: 1;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary, #fff);
  }

  .gs-group-count {
    font-size: 10px;
    color: var(--text-disabled, #666);
    background: var(--bg-primary, #08080c);
    padding: 2px 8px;
    border-radius: 10px;
  }

  .gs-group-desc {
    padding: 8px 12px;
    font-size: 10px;
    color: var(--text-disabled, #666);
    background: rgba(0, 0, 0, 0.2);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .gs-layer-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 12px;
    font-size: 10px;
    transition: background 0.1s;
  }

  .gs-layer-row.modified {
    background: rgba(68, 170, 153, 0.08);
  }

  .gs-layer-num {
    width: 50px;
    color: var(--text-disabled, #666);
    cursor: help;
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .gs-layer-num.local .gs-layer-icon {
    color: var(--accent-warning, #facc15);
  }

  .gs-layer-num.global-att .gs-layer-icon {
    color: var(--accent-primary, #4a9);
  }

  .gs-layer-icon {
    font-size: 9px;
  }

  .gs-mult-val {
    width: 30px;
    text-align: right;
    color: var(--accent-primary, #4a9);
    font-family: monospace;
  }

  .gs-mult-delta {
    font-size: 8px;
    padding: 2px 4px;
    border-radius: 3px;
    font-weight: 600;
  }

  .gs-mult-delta.positive {
    background: rgba(68, 170, 153, 0.2);
    color: var(--accent-primary, #4a9);
  }

  .gs-mult-delta.negative {
    background: rgba(244, 68, 68, 0.2);
    color: var(--accent-error, #f44);
  }

  .gs-empty {
    text-align: center;
    color: var(--text-disabled, #666);
    padding: 20px;
    font-size: 12px;
  }

  input[type="range"] {
    flex: 1;
    height: 4px;
    accent-color: var(--accent-primary, #4a9);
  }

  .gs-success {
    background: rgba(68, 170, 153, 0.12);
    color: var(--accent-primary, #4a9);
    padding: 6px 10px;
    border-radius: 4px;
    font-size: 11px;
    margin-bottom: 8px;
  }

  /* Profiles */
  .gs-profiles {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .gs-profile-btn {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 10px;
    text-align: left;
  }

  .gs-profile-name {
    font-weight: 600;
    color: var(--accent-primary, #4a9);
  }

  .gs-profile-desc {
    font-size: 10px;
    color: var(--text-disabled, #666);
    margin-top: 4px;
  }

  /* History */
  .gs-undo-btn {
    width: 100%;
    margin-bottom: 12px;
    background: rgba(244, 68, 68, 0.1);
    border-color: var(--accent-error, #f44);
    color: var(--accent-error, #f44);
  }

  .gs-history-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .gs-history-item {
    display: flex;
    gap: 8px;
    font-size: 10px;
    padding: 4px 8px;
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 4px;
  }

  .gs-history-item.undone {
    opacity: 0.4;
    text-decoration: line-through;
  }

  .gs-h-slot { flex: 1; color: var(--accent-primary, #4a9); }
  .gs-h-val { color: var(--text-secondary, #ccc); }
  .gs-h-mult { color: var(--text-primary, #fff); }

  /* Monitor */
  .gs-monitor-stats {
    display: flex;
    gap: 16px;
    margin-bottom: 12px;
    font-size: 11px;
    color: var(--text-disabled, #666);
  }

  .gs-mon-region {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
    font-size: 11px;
  }

  .gs-mon-slot { flex: 1; color: var(--accent-primary, #4a9); }
  .gs-mon-value { color: var(--text-secondary, #ccc); font-family: monospace; }
  .gs-mon-drift { color: var(--accent-primary, #4a9); font-size: 10px; }
  .gs-mon-drift.drift-high { color: var(--accent-error, #f44); }
</style>
