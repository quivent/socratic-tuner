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

  import { createEventDispatcher } from 'svelte';
  import {
    activeDiscourse, discourseTurns, currentSignals,
    isGenerating, generationProgress, layerDistribution,
    streamingTokens, currentGenerationSignals, streamingActive,
    retrievedMemories
  } from '../lib/stores.js';
  import { sendPrompt, sendPromptStreaming, createDiscourse, storeTurnMemory, retrieveMemories } from '../lib/api.js';
  import { NEUROTRANSMITTERS, formatSignalValue } from '../lib/neurotransmitters.js';
  import { MINDS, getMindById, getMindsByDomain } from '../lib/minds/index.js';
  // EXPERIMENTAL: MemoryPanel moved to experimental/ - backend not fully implemented
  // import MemoryPanel from './MemoryPanel.svelte';

  export let height = 600;
  export let preselectedMind = null;  // Mind pre-selected from TrainingGuide

  const dispatch = createEventDispatcher();

  let inputText = '';
  let messagesContainer;
  let showSignalDetails = false;
  let selectedTurn = null;
  let showMemories = true;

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

  // Mind selection state
  // null = Base Model (control condition), string = mind_id
  let activeMindId = null;
  let showMindDropdown = false;

  // Get the active mind object (or null for base model)
  $: activeMind = activeMindId ? getMindById(activeMindId) : null;
  $: mindsByDomain = getMindsByDomain();

  // Create new discourse if none active
  async function ensureDiscourse() {
    if (!$activeDiscourse) {
      const name = `Discourse ${new Date().toLocaleString()}`;
      const discourse = await createDiscourse(name);
      activeDiscourse.set(discourse);
    }
    return $activeDiscourse;
  }

  async function handleSubmit() {
    if (!inputText.trim() || $isGenerating) return;

    const prompt = inputText.trim();
    inputText = '';

    isGenerating.set(true);
    streamingActive.set(true);
    streamingTokens.set('');
    currentGenerationSignals.set([]);
    generationProgress.set(0);

    try {
      const discourse = await ensureDiscourse();
      const turnIdx = $discourseTurns.length;

      // Add user message immediately
      const userTurn = {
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

      discourseTurns.update(turns => [...turns, userTurn]);
      scrollToBottom();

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
      scrollToBottom();
    }
  }

  function scrollToBottom() {
    setTimeout(() => {
      if (messagesContainer) {
        messagesContainer.scrollTop = messagesContainer.scrollHeight;
      }
    }, 100);
  }

  function handleKeyDown(event) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      handleSubmit();
    }
  }

  function selectTurn(turn) {
    selectedTurn = selectedTurn?.id === turn.id ? null : turn;
  }

  function getSignalBar(value, color) {
    const width = Math.min(100, value * 100);
    return `width: ${width}%; background: ${color};`;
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

<div class="discourse-runner" style="height: {height}px;">
  <div class="header">
    <div class="header-left">
      <h3>Discourse Runner</h3>
      <!-- Mind Selector -->
      <div class="mind-selector">
        <button
          class="mind-selector-btn"
          class:active={activeMindId}
          style="--mind-color: {activeMind?.color || '#666'}"
          on:click|stopPropagation={toggleMindDropdown}
        >
          <span class="mind-indicator" style="background: {activeMind?.color || '#666'}"></span>
          <span class="mind-label">{activeMind?.shortName || 'Base Model'}</span>
          <span class="mind-chevron">{showMindDropdown ? '\u25B2' : '\u25BC'}</span>
        </button>

        {#if showMindDropdown}
          <div class="mind-dropdown" on:click|stopPropagation>
            <button
              class="mind-option"
              class:selected={!activeMindId}
              on:click={() => selectMind(null)}
            >
              <span class="mind-indicator" style="background: #666"></span>
              <span class="mind-option-name">Base Model</span>
              <span class="mind-option-desc">Control condition (no mind)</span>
            </button>

            {#each Object.entries(mindsByDomain) as [domain, minds]}
              <div class="mind-domain-header">{domain}</div>
              {#each minds as mind}
                <button
                  class="mind-option"
                  class:selected={activeMindId === mind.id}
                  on:click={() => selectMind(mind.id)}
                >
                  <span class="mind-indicator" style="background: {mind.color}"></span>
                  <span class="mind-option-name">{mind.name}</span>
                  <span class="mind-option-desc">{mind.description}</span>
                </button>
              {/each}
            {/each}
          </div>
        {/if}
      </div>
    </div>
    <div class="stats">
      <span>Turns: {$discourseTurns.length}</span>
      <span>Delta: {$discourseTurns.reduce((s, t) => s + t.delta, 0).toFixed(6)}</span>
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

    <div class="messages" bind:this={messagesContainer}>
    {#each $discourseTurns as turn (turn.id)}
      <div
        class="turn"
        class:selected={selectedTurn?.id === turn.id}
        on:click={() => selectTurn(turn)}
      >
        <div class="turn-header">
          <div class="turn-header-left">
            <span class="turn-number">Turn {turn.turn_idx + 1}</span>
            {#if turn.mind_id || turn.mind_name}
              {@const mindDisplay = getTurnMindDisplay(turn)}
              <span class="turn-mind-badge" style="--badge-color: {mindDisplay.color}">
                {mindDisplay.name}
              </span>
            {:else}
              <span class="turn-mind-badge turn-mind-badge-base">Base</span>
            {/if}
          </div>
          <div class="turn-header-right">
            {#if turn.delta}
              <span class="delta">delta={turn.delta.toFixed(6)}</span>
            {/if}
            <button
              class="breakthrough-btn"
              class:marked={turn.breakthrough}
              on:click|stopPropagation={() => toggleBreakthrough(turn.id)}
              title={turn.breakthrough ? 'Unmark breakthrough' : 'Mark as breakthrough'}
            >
              {turn.breakthrough ? '★' : '☆'}
            </button>
          </div>
        </div>

        <div class="message user">
          <div class="avatar">Q</div>
          <div class="content">{turn.user_prompt}</div>
        </div>

        {#if turn.pending}
          <div class="message model pending">
            <div class="avatar">A</div>
            <div class="content">
              {#if turn.streaming && $streamingTokens}
                <span class="streaming-text">{$streamingTokens}</span>
                <span class="cursor">▊</span>
              {:else}
                <span class="typing">Generating...</span>
              {/if}
            </div>
          </div>
        {:else if turn.model_response}
          <div class="message model">
            <div class="avatar">A</div>
            <div class="content">{turn.model_response}</div>
          </div>

          {#if turn.signals}
            <div class="turn-signals">
              {#each Object.entries(NEUROTRANSMITTERS) as [key, nt]}
                <div class="signal-item">
                  <span class="signal-name" style="color: {nt.color}">{nt.shortName}</span>
                  <div class="signal-bar-container">
                    <div
                      class="signal-bar"
                      style={getSignalBar(
                        key === 'dopamine' ? turn.signals.dopamine_peak :
                        key === 'gaba' ? turn.signals.gaba_mean :
                        key === 'ne' ? turn.signals.ne_mean :
                        key === 'ach' ? turn.signals.ach_peak :
                        key === 'serotonin' ? turn.signals.serotonin_score :
                        turn.signals.glutamate_mean,
                        nt.color
                      )}
                    ></div>
                  </div>
                  <span class="signal-value">
                    {formatSignalValue(
                      key === 'dopamine' ? turn.signals.dopamine_peak :
                      key === 'gaba' ? turn.signals.gaba_mean :
                      key === 'ne' ? turn.signals.ne_mean :
                      key === 'ach' ? turn.signals.ach_peak :
                      key === 'serotonin' ? turn.signals.serotonin_score :
                      turn.signals.glutamate_mean,
                      2
                    )}
                  </span>
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      </div>
    {/each}

    {#if $discourseTurns.length === 0}
      <div class="empty-state">
        <div class="icon">🧠</div>
        <h4>Begin Socratic Dialogue</h4>
        <p>Ask questions to explore concepts with the model.<br/>
        Each turn will update the neural substrate.</p>
      </div>
    {/if}
    </div>

    <div class="input-area">
      <textarea
        bind:value={inputText}
        on:keydown={handleKeyDown}
        placeholder={$isGenerating ? 'Generating...' : 'Ask a question... (Enter to send)'}
        disabled={$isGenerating}
        rows="3"
      ></textarea>
      <button
        class="send-btn"
        on:click={handleSubmit}
        disabled={$isGenerating || !inputText.trim()}
      >
        {$isGenerating ? '...' : 'Send'}
      </button>
    </div>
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

  {#if selectedTurn && selectedTurn.layer_distribution}
    <div class="layer-detail-panel">
      <h4>Layer Distribution - Turn {selectedTurn.turn_idx + 1}</h4>
      <div class="layer-grid">
        {#each selectedTurn.layer_distribution.percentages as pct, idx}
          <div
            class="layer-cell"
            style="background: rgba(255, 255, 255, {pct / 100 * 3})"
            title="Layer {idx + 1}: {pct.toFixed(2)}%"
          ></div>
        {/each}
      </div>
      <div class="top-layers">
        <span>Top layers:</span>
        {#each selectedTurn.layer_distribution.top_10_layers.slice(0, 5) as [layer, pct]}
          <span class="top-layer">L{layer + 1}: {pct.toFixed(1)}%</span>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .discourse-runner {
    display: flex;
    flex-direction: column;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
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

  /* Mind Selector Styles */
  .mind-selector {
    position: relative;
  }

  .mind-selector-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.2s;
    min-width: 140px;
  }

  .mind-selector-btn:hover {
    border-color: var(--mind-color, #666);
    color: #ccc;
  }

  .mind-selector-btn.active {
    border-color: var(--mind-color, #666);
    color: #ccc;
  }

  .mind-indicator {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .mind-label {
    flex: 1;
    text-align: left;
  }

  .mind-chevron {
    font-size: 8px;
    color: #666;
  }

  .mind-dropdown {
    position: absolute;
    top: 100%;
    left: 0;
    margin-top: 4px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    min-width: 280px;
    max-height: 400px;
    overflow-y: auto;
    z-index: 100;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
  }

  .mind-domain-header {
    padding: 8px 12px 4px;
    font-size: 10px;
    font-weight: bold;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    background: rgba(255, 255, 255, 0.02);
    border-top: 1px solid rgba(255, 255, 255, 0.05);
  }

  .mind-domain-header:first-child {
    border-top: none;
  }

  .mind-option {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    width: 100%;
    padding: 8px 12px;
    background: none;
    border: none;
    color: #ccc;
    text-align: left;
    cursor: pointer;
    transition: background 0.15s;
  }

  .mind-option:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .mind-option.selected {
    background: rgba(255, 255, 255, 0.08);
  }

  .mind-option .mind-indicator {
    margin-top: 4px;
  }

  .mind-option-name {
    font-size: 12px;
    font-weight: 500;
  }

  .mind-option-desc {
    font-size: 10px;
    color: #666;
    display: block;
    margin-top: 2px;
  }

  /* Turn Mind Badge */
  .turn-header-left {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .turn-mind-badge {
    padding: 2px 6px;
    font-size: 9px;
    font-weight: 500;
    border-radius: 3px;
    background: rgba(255, 255, 255, 0.1);
    color: var(--badge-color, #666);
    border: 1px solid var(--badge-color, #333);
  }

  .turn-mind-badge-base {
    --badge-color: #666;
    opacity: 0.6;
  }

  .toggle-memory-btn {
    padding: 6px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .toggle-memory-btn:hover {
    border-color: #9370DB;
    color: #9370DB;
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

  .messages {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .turn {
    margin-bottom: 20px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 8px;
    cursor: pointer;
    transition: background 0.2s;
  }

  .turn:hover {
    background: rgba(255, 255, 255, 0.04);
  }

  .turn.selected {
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid #333;
  }

  .turn-header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 8px;
    font-size: 11px;
  }

  .turn-header-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .turn-number {
    color: #666;
    text-transform: uppercase;
  }

  .delta {
    color: #4a9;
    font-family: monospace;
  }

  .breakthrough-btn {
    background: none;
    border: none;
    font-size: 16px;
    cursor: pointer;
    color: #444;
    padding: 0 4px;
    transition: all 0.15s;
  }

  .breakthrough-btn:hover {
    color: #f90;
  }

  .breakthrough-btn.marked {
    color: #f90;
  }

  .message {
    display: flex;
    gap: 12px;
    margin: 8px 0;
  }

  .avatar {
    width: 28px;
    height: 28px;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 12px;
    font-weight: bold;
    flex-shrink: 0;
  }

  .user .avatar {
    background: #2a2a3a;
    color: #888;
  }

  .model .avatar {
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    color: #fff;
  }

  .content {
    flex: 1;
    color: #ccc;
    font-size: 14px;
    line-height: 1.5;
  }

  .user .content {
    color: #888;
  }

  .pending .content {
    color: #666;
  }

  .typing {
    animation: blink 1s infinite;
  }

  .streaming-text {
    color: #ccc;
  }

  .cursor {
    color: #4a9;
    animation: cursorBlink 0.8s infinite;
    margin-left: 2px;
  }

  @keyframes blink {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
  }

  @keyframes cursorBlink {
    0%, 49% { opacity: 1; }
    50%, 100% { opacity: 0; }
  }

  .turn-signals {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 12px;
    padding-top: 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.05);
  }

  .signal-item {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 10px;
  }

  .signal-name {
    width: 32px;
    font-weight: bold;
  }

  .signal-bar-container {
    width: 50px;
    height: 6px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 3px;
    overflow: hidden;
  }

  .signal-bar {
    height: 100%;
    border-radius: 3px;
    transition: width 0.3s ease;
  }

  .signal-value {
    color: #666;
    font-family: monospace;
    width: 32px;
  }

  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: #666;
    text-align: center;
  }

  .empty-state .icon {
    font-size: 48px;
    margin-bottom: 16px;
  }

  .empty-state h4 {
    margin: 0 0 8px;
    color: #888;
  }

  .empty-state p {
    margin: 0;
    font-size: 13px;
  }

  .input-area {
    display: flex;
    gap: 12px;
    padding: 16px;
    border-top: 1px solid #1a1a24;
  }

  textarea {
    flex: 1;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 12px;
    color: #fff;
    font-size: 14px;
    resize: none;
  }

  textarea:focus {
    outline: none;
    border-color: #4a9;
  }

  textarea:disabled {
    opacity: 0.5;
  }

  .send-btn {
    padding: 12px 24px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 8px;
    color: #fff;
    font-weight: bold;
    cursor: pointer;
    transition: transform 0.1s;
  }

  .send-btn:hover:not(:disabled) {
    transform: scale(1.02);
  }

  .send-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .layer-detail-panel {
    padding: 12px 16px;
    border-top: 1px solid #1a1a24;
    background: rgba(255, 255, 255, 0.02);
  }

  .layer-detail-panel h4 {
    margin: 0 0 12px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .layer-grid {
    display: grid;
    grid-template-columns: repeat(20, 1fr);
    gap: 2px;
    margin-bottom: 8px;
  }

  .layer-cell {
    aspect-ratio: 1;
    border-radius: 2px;
    min-height: 8px;
  }

  .top-layers {
    display: flex;
    gap: 8px;
    font-size: 11px;
    color: #666;
  }

  .top-layer {
    color: #4a9;
    font-family: monospace;
  }

  .memory-sidebar {
    width: 320px;
    border-left: 1px solid #1a1a24;
    overflow: hidden;
  }

  .memory-sidebar :global(.memory-panel) {
    max-height: none;
    height: 100%;
    border: none;
    border-radius: 0;
  }
</style>
