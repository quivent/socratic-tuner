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
  import MemoryPanel from './MemoryPanel.svelte';

  export let height = 600;

  const dispatch = createEventDispatcher();

  let inputText = '';
  let messagesContainer;
  let showSignalDetails = false;
  let selectedTurn = null;
  let showMemories = true;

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
        streaming: true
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
        // Update turn with complete response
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
                streaming: false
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

      // Use streaming API
      await sendPromptStreaming(
        discourse.id,
        prompt,
        turnIdx,
        onToken,
        onComplete,
        onError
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
</script>

<div class="discourse-runner" style="height: {height}px;">
  <div class="header">
    <h3>Discourse Runner</h3>
    <div class="stats">
      <span>Turns: {$discourseTurns.length}</span>
      <span>Delta: {$discourseTurns.reduce((s, t) => s + t.delta, 0).toFixed(6)}</span>
    </div>
    <button class="toggle-memory-btn" on:click={() => showMemories = !showMemories}>
      {showMemories ? '👁️' : '👁️‍🗨️'} Memories
    </button>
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
          <span class="turn-number">Turn {turn.turn_idx + 1}</span>
          {#if turn.delta}
            <span class="delta">delta={turn.delta.toFixed(6)}</span>
          {/if}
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

  {#if showMemories}
    <div class="memory-sidebar">
      <MemoryPanel currentPrompt={inputText} autoSearch={true} />
    </div>
  {/if}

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
    gap: 16px;
    font-size: 12px;
    color: #666;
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

  .turn-number {
    color: #666;
    text-transform: uppercase;
  }

  .delta {
    color: #4a9;
    font-family: monospace;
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
