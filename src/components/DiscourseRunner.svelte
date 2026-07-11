<script>
  /**
   * DiscourseRunner - Socratic dialogue interface
   *
   * Features:
   * - Chat-style interface for Socratic finetuning
   * - Real-time signal display during generation
   * - Turn-by-turn signal history
   * - Layer distribution visualization per turn
   */

  import { createEventDispatcher, onMount, onDestroy } from 'svelte';
  import {
    activeDiscourse, discourseTurns, currentSignals,
    isGenerating, generationProgress, layerDistribution,
    streamingTokens, currentGenerationSignals, streamingActive,
    retrievedMemories, addNotification
  } from '../lib/stores.js';
  import { sendPrompt, sendPromptStreaming, createDiscourse, storeTurnMemory, retrieveMemories, getInferenceStatus } from '../lib/api.js';
  import { MINDS, getMindById } from '../lib/minds/index.js';
  import { getStatusColor } from '../lib/statusColors.js';
  import MindSelector from './discourse-runner/MindSelector.svelte';
  import ChatMessages from './discourse-runner/ChatMessages.svelte';
  import InputArea from './discourse-runner/InputArea.svelte';
  // EXPERIMENTAL: MemoryPanel moved to experimental/ - backend not fully implemented
  // import MemoryPanel from './MemoryPanel.svelte';

  export let height = null;  // null = fill container
  export let preselectedMind = null;  // Mind pre-selected from TrainingGuide

  const dispatch = createEventDispatcher();

  let inputText = '';
  let messagesContainer;
  let showSignalDetails = false;
  let showMemories = true;

  // Smart auto-scroll ("follow-on-append"): only pin to bottom when the user is
  // already near the bottom, so scrolling up to read history is not interrupted.
  let autoFollow = true;
  const FOLLOW_BUFFER_PX = 80;

  // Live generation metrics
  let genStart = 0;
  let genElapsed = 0;
  let genTimer = null;
  $: genTokens = $currentGenerationSignals.length;
  $: genRate = genElapsed > 0.15 ? (genTokens / genElapsed) : 0;

  function onMessagesScroll() {
    if (!messagesContainer) return;
    const { scrollTop, scrollHeight, clientHeight } = messagesContainer;
    autoFollow = (scrollHeight - scrollTop - clientHeight) <= FOLLOW_BUFFER_PX;
  }

  function jumpToLatest() {
    autoFollow = true;
    scrollToBottom(true);
  }

  // Server status polling
  let serverStatus = null;
  let statusPoll = null;

  async function refreshServerStatus() {
    try {
      serverStatus = await getInferenceStatus();
    } catch {
      serverStatus = null;
    }
  }

  onMount(() => {
    refreshServerStatus();
    // polling disabled
  });

  onDestroy(() => {
    if (statusPoll) clearInterval(statusPoll);
    if (genTimer) clearInterval(genTimer);
  });

  $: serverRunning = serverStatus?.server_status === 'running';
  $: serverModel = serverStatus?.loaded_model || null;
  $: statusColor = getStatusColor(serverStatus?.server_status || 'stopped', 'css');

  // Apply preselected mind when it changes
  $: if (preselectedMind && preselectedMind.id !== activeMindId) {
    activeMindId = preselectedMind.id;
  }

  // Breakthrough marking
  function toggleBreakthrough(turnId) {
    discourseTurns.update(turns => turns.map(t =>
      t.id === turnId ? { ...t, breakthrough: !t.breakthrough } : t
    ));
  }

  // Export session as JSON
  function exportSession() {
    const data = {
      exported: new Date().toISOString(),
      discourse: $activeDiscourse,
      turns: $discourseTurns.map(t => ({
        turn_idx: t.turn_idx,
        user_prompt: t.user_prompt,
        model_response: t.model_response,
        signals: t.signals,
        layer_distribution: t.layer_distribution,
        delta: t.delta,
        breakthrough: t.breakthrough || false,
        mind_id: t.mind_id,
        mind_name: t.mind_name
      }))
    };
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `discourse-${Date.now()}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }

  // Mind selection state — start with a random mind
  let activeMindId = MINDS[Math.floor(Math.random() * MINDS.length)].id;
  let showMindDropdown = false;

  // Get the active mind object (or null for base model)
  $: activeMind = activeMindId ? getMindById(activeMindId) : null;

  // Create new discourse if none active
  async function ensureDiscourse() {
    if (!$activeDiscourse) {
      const name = `Discourse ${new Date().toLocaleString()}`;
      const discourse = await createDiscourse(name);
      activeDiscourse.set(discourse);
    }
    return $activeDiscourse;
  }

  async function checkServerReady() {
    try {
      const status = await getInferenceStatus();
      if (!status || status.status === 'stopped' || status.status === 'error') {
        addNotification('MLX server is not running. Start it from the Server tab.', 'warning');
        return false;
      }
      return true;
    } catch {
      addNotification('Cannot reach MLX server. Start it from the Server tab.', 'warning');
      return false;
    }
  }

  function createPendingTurn(turnIdx, prompt) {
    return {
      id: `pending-${turnIdx}`,
      turn_idx: turnIdx,
      user_prompt: prompt,
      model_response: null,
      signals: null,
      layer_distribution: null,
      delta: 0,
      pending: true,
      streaming: true,
      mind_id: activeMindId,
      mind_name: activeMind?.name || null
    };
  }

  async function handleSubmit() {
    if (!inputText.trim() || $isGenerating) return;
    if (!await checkServerReady()) return;

    const prompt = inputText.trim();
    inputText = '';

    isGenerating.set(true);
    streamingActive.set(true);
    streamingTokens.set('');
    currentGenerationSignals.set([]);
    generationProgress.set(0);

    // A user submit is an explicit action → resume following + start metrics.
    autoFollow = true;
    genStart = performance.now();
    genElapsed = 0;
    if (genTimer) clearInterval(genTimer);
    genTimer = setInterval(() => { genElapsed = (performance.now() - genStart) / 1000; }, 200);

    try {
      const discourse = await ensureDiscourse();
      const turnIdx = $discourseTurns.length;
      const userTurn = createPendingTurn(turnIdx, prompt);

      discourseTurns.update(turns => [...turns, userTurn]);
      scrollToBottom(true);

      // Handle token-by-token streaming
      const onToken = (token, signals) => {
        // Accumulate tokens
        streamingTokens.update(current => current + token);

        // Add signal to real-time signals array
        if (signals) {
          currentGenerationSignals.update(sigs => [...sigs, signals]);

          // Update current signal display
          currentSignals.set({
            dopamine: signals.dopamine,
            gaba: signals.gaba,
            ne: signals.ne,
            ach: signals.ach,
            serotonin: signals.serotonin,
            glutamate: signals.glutamate
          });
        }

        scrollToBottom();
      };

      const onComplete = (response) => {
        // Update turn with complete response (preserve mind info from userTurn)
        discourseTurns.update(turns => turns.map(t =>
          t.id === userTurn.id
            ? {
                ...t,
                id: response.turn_idx.toString(),
                model_response: response.response,
                signals: response.signals,
                layer_distribution: response.layer_distribution,
                delta: response.delta,
                pending: false,
                streaming: false,
                mind_id: userTurn.mind_id,
                mind_name: userTurn.mind_name
              }
            : t
        ));

        // Update final aggregated signals
        currentSignals.set({
          dopamine: response.signals.dopamine_peak,
          gaba: response.signals.gaba_mean,
          ne: response.signals.ne_mean,
          ach: response.signals.ach_peak,
          serotonin: response.signals.serotonin_score,
          glutamate: response.signals.glutamate_mean
        });

        // Update layer distribution
        layerDistribution.set(response.layer_distribution);

        // Optionally store turn in memory
        // await storeTurnMemory(response.turn_idx);

        dispatch('turnComplete', response);
      };

      const onError = (error) => {
        console.error('Generation failed:', error);
        // Remove pending turn
        discourseTurns.update(turns => turns.filter(t => !t.pending));
      };

      // Use streaming API with mind tracking
      await sendPromptStreaming(
        discourse.id,
        prompt,
        turnIdx,
        onToken,
        onComplete,
        onError,
        activeMindId,        // mind_id (null for base model)
        activeMind?.name     // mind_name (undefined for base model)
      );

    } catch (error) {
      console.error('Generation setup failed:', error);
      discourseTurns.update(turns => turns.filter(t => !t.pending));
    } finally {
      isGenerating.set(false);
      streamingActive.set(false);
      if (genTimer) { clearInterval(genTimer); genTimer = null; }
      scrollToBottom();
    }
  }

  function scrollToBottom(force = false) {
    if (!force && !autoFollow) return;
    requestAnimationFrame(() => {
      if (messagesContainer) {
        messagesContainer.scrollTop = messagesContainer.scrollHeight;
      }
    });
  }

  // Mind selection functions
  function selectMind(mindId) {
    activeMindId = mindId;
    showMindDropdown = false;
  }

  function toggleMindDropdown() {
    showMindDropdown = !showMindDropdown;
  }

  function handleClickOutside(event) {
    if (showMindDropdown && !event.target.closest('.mind-selector')) {
      showMindDropdown = false;
    }
  }

  // Get mind info for a turn (for display in turn header)
  function getTurnMindDisplay(turn) {
    if (turn.mind_id && turn.mind_name) {
      const mind = getMindById(turn.mind_id);
      return { name: turn.mind_name, color: mind?.color || '#666' };
    }
    return { name: 'Base Model', color: '#666' };
  }
</script>

<svelte:window on:click={handleClickOutside} />

<div class="discourse-runner" style={height ? `height: ${height}px` : ''}>
  <div class="header">
    <div class="header-left">
      <h3>Discourse Runner</h3>
      <MindSelector
        {activeMindId}
        {activeMind}
        {showMindDropdown}
        onSelectMind={selectMind}
        onToggleDropdown={toggleMindDropdown}
      />
    </div>
    <div class="stats">
      <div class="server-status" class:offline={!serverRunning}>
        <span class="status-dot" style="background: {statusColor}"></span>
        {#if serverRunning}
          <span class="model-name">Gemma</span>
        {:else if serverStatus?.server_status === 'starting'}
          <span class="status-text">Starting...</span>
        {:else}
          <span class="status-text">Offline</span>
        {/if}
      </div>
      <span>Turns: {$discourseTurns.length}</span>
      <span>Delta: {$discourseTurns.reduce((s, t) => s + t.delta, 0).toFixed(6)}</span>
      {#if $streamingActive}
        <span class="gen-metrics" title="Live generation throughput">
          {genTokens} tok · {genRate.toFixed(1)} tok/s · {genElapsed.toFixed(1)}s
        </span>
      {/if}
      <button class="export-btn" on:click={exportSession} disabled={$discourseTurns.length === 0}>
        Export
      </button>
    </div>
    <!-- EXPERIMENTAL: Memory toggle disabled - see src/components/experimental/TODO.md
    <button class="toggle-memory-btn" on:click={() => showMemories = !showMemories}>
      {showMemories ? '\uD83D\uDC41\uFE0F' : '\uD83D\uDC41\uFE0F\u200D\uD83D\uDDE8\uFE0F'} Memories
    </button>
    -->
  </div>

  <div class="main-layout">
    <div class="messages-column">
      <ChatMessages
        bind:messagesContainer
        onToggleBreakthrough={toggleBreakthrough}
        {getTurnMindDisplay}
        onScroll={onMessagesScroll}
      />

      {#if !autoFollow}
        <button class="jump-latest" on:click={jumpToLatest} title="Jump to latest">
          ↓ Jump to latest
        </button>
      {/if}

      <InputArea
        bind:inputText
        onSubmit={handleSubmit}
      />
    </div>
  </div>

  <!-- EXPERIMENTAL: MemoryPanel disabled - backend not fully implemented
       See src/components/experimental/TODO.md for details
  {#if showMemories}
    <div class="memory-sidebar">
      <MemoryPanel currentPrompt={inputText} autoSearch={true} />
    </div>
  {/if}
  -->

</div>

<style>
  .discourse-runner {
    display: flex;
    flex-direction: column;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    height: 100%;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .main-layout {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .messages-column {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    position: relative;
  }

  .jump-latest {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
    bottom: 96px;
    z-index: 5;
    padding: 6px 14px;
    background: #4a9;
    color: #06110d;
    border: none;
    border-radius: 16px;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    box-shadow: 0 4px 12px rgba(0,0,0,0.4);
    opacity: 0.95;
  }

  .jump-latest:hover { opacity: 1; }

  .gen-metrics {
    font-family: monospace;
    font-size: 11px;
    color: #4a9;
    background: rgba(68,170,153,0.1);
    padding: 2px 8px;
    border-radius: 4px;
  }

  h3 {
    margin: 0;
    font-size: 14px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .stats {
    display: flex;
    align-items: center;
    gap: 16px;
    font-size: 12px;
    color: #666;
  }

  .server-status {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    background: rgba(76, 175, 80, 0.08);
    border: 1px solid rgba(76, 175, 80, 0.2);
    border-radius: 4px;
  }

  .server-status.offline {
    background: rgba(102, 102, 102, 0.08);
    border-color: rgba(102, 102, 102, 0.2);
  }

  .status-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .model-name {
    font-size: 11px;
    color: #ccc;
    font-weight: 600;
    max-width: 200px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status-text {
    font-size: 11px;
    color: #888;
  }

  .export-btn {
    padding: 4px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .export-btn:hover:not(:disabled) {
    border-color: #4a9;
    color: #4a9;
  }

  .export-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

</style>
