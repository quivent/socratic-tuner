<script>
  import { discourseTurns, streamingTokens, isGenerating } from '../../lib/stores.js';
  import { NEUROTRANSMITTERS, getSignalValue } from '../../lib/neurotransmitters.js';
  import SignalBar from '../inference/SignalBar.svelte';
  import ZoneSummary from '../inference/ZoneSummary.svelte';

  export let messagesContainer;
  export let selectedTurn;
  export let onSelectTurn;
  export let onToggleBreakthrough;
  export let getTurnMindDisplay;
</script>

<div class="messages" bind:this={messagesContainer}>
  {#each $discourseTurns as turn (turn.id)}
    <div
      class="turn"
      class:selected={selectedTurn?.id === turn.id}
      role="button"
      tabindex="0"
      on:click={() => onSelectTurn(turn)}
      on:keydown={(e) => e.key === 'Enter' && onSelectTurn(turn)}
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
            on:click|stopPropagation={() => onToggleBreakthrough(turn.id)}
            title={turn.breakthrough ? 'Unmark breakthrough' : 'Mark as breakthrough'}
          >
            {turn.breakthrough ? '\u2605' : '\u2606'}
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
              <span class="cursor">\u2588</span>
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
          {#if turn.signals.zone_stats}
            <div class="turn-zones">
              <ZoneSummary stats={turn.signals.zone_stats} />
            </div>
          {:else}
            <div class="turn-signals">
              {#each Object.entries(NEUROTRANSMITTERS) as [key, nt]}
                <div class="signal-item">
                  <SignalBar
                    value={getSignalValue(turn.signals, key)}
                    color={nt.color}
                    label={nt.shortName}
                  />
                </div>
              {/each}
            </div>
          {/if}
        {/if}
      {/if}
    </div>
  {/each}

  {#if $discourseTurns.length === 0}
    <div class="empty-state">
      <div class="icon">&#x1F9E0;</div>
      <h4>Begin Socratic Dialogue</h4>
      <p>Ask questions to explore concepts with the model.<br/>
      Each turn will update the neural substrate.</p>
    </div>
  {/if}
</div>

<style>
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

  .turn:hover { background: rgba(255, 255, 255, 0.04); }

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

  .turn-header-left {
    display: flex;
    align-items: center;
    gap: 8px;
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

  .breakthrough-btn:hover { color: #f90; }
  .breakthrough-btn.marked { color: #f90; }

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

  .user .avatar { background: #2a2a3a; color: #888; }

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

  .user .content { color: #888; }
  .pending .content { color: #666; }

  .typing { animation: blink 1s infinite; }
  .streaming-text { color: #ccc; }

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
    flex: 1;
    min-width: 200px;
  }

  .turn-zones {
    margin-top: 12px;
    padding-top: 12px;
    border-top: 1px solid rgba(255, 255, 255, 0.05);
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
</style>
