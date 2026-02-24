<script>
  import { metacogHistory } from '../../lib/stores';

  export let getSparkline;
  export let getLevelStyle;
</script>

<div class="history-tab">
  {#if $metacogHistory.length > 0}
    <div class="history-chart">
      <svg viewBox="0 0 400 100" preserveAspectRatio="none">
        <!-- Grid lines -->
        <line x1="0" y1="33" x2="400" y2="33" stroke="#333" stroke-width="0.5"/>
        <line x1="0" y1="66" x2="400" y2="66" stroke="#333" stroke-width="0.5"/>

        <!-- Aggregate line -->
        <path
          d={getSparkline($metacogHistory, 'aggregate', 400, 100)}
          fill="none"
          stroke="#9B59B6"
          stroke-width="2"
        />

        <!-- Dimension lines -->
        <path d={getSparkline($metacogHistory, 'self_modeling', 400, 100)} fill="none" stroke="#FF1493" stroke-width="1" opacity="0.5"/>
        <path d={getSparkline($metacogHistory, 'epistemic', 400, 100)} fill="none" stroke="#FFD700" stroke-width="1" opacity="0.5"/>
        <path d={getSparkline($metacogHistory, 'recursive', 400, 100)} fill="none" stroke="#00CED1" stroke-width="1" opacity="0.5"/>
      </svg>
    </div>

    <div class="history-legend">
      <span class="legend-item"><span style="background: #9B59B6"></span> Aggregate</span>
      <span class="legend-item"><span style="background: #FF1493"></span> Self-Modeling</span>
      <span class="legend-item"><span style="background: #FFD700"></span> Epistemic</span>
      <span class="legend-item"><span style="background: #00CED1"></span> Recursive</span>
    </div>

    <div class="history-list">
      {#each $metacogHistory.slice(-10).reverse() as entry}
        <div class="history-entry">
          <span class="entry-time">{new Date(entry.timestamp).toLocaleTimeString()}</span>
          <span class="entry-score">{entry.aggregate.toFixed(2)}</span>
          <span style={getLevelStyle(entry.level)}>{entry.level}</span>
        </div>
      {/each}
    </div>
  {:else}
    <p class="empty-state">No history yet. Evaluate some responses to build history.</p>
  {/if}
</div>

<style>
  .history-chart {
    background: #1a1a24;
    border-radius: 8px;
    padding: 12px;
    margin-bottom: 12px;
  }

  .history-chart svg {
    width: 100%;
    height: 100px;
  }

  .history-legend {
    display: flex;
    gap: 16px;
    justify-content: center;
    margin-bottom: 16px;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: #888;
  }

  .legend-item span:first-child {
    width: 12px;
    height: 3px;
    border-radius: 2px;
  }

  .history-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .history-entry {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 8px;
    background: #1a1a24;
    border-radius: 6px;
    font-size: 12px;
  }

  .entry-time { color: #666; }

  .entry-score {
    font-weight: 600;
    color: #fff;
  }

  .empty-state {
    text-align: center;
    color: #666;
    padding: 32px;
  }
</style>
