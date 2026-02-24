<script>
  export let trainingRuns;
  export let selectedRun;
  export let compareRuns;
  export let onSelectRun;
  export let onToggleCompare;
  export let getStatusColor;
  export let getModelColor;
  export let formatDuration;
  export let getSparklinePath;
</script>

<aside class="runs-list">
  <h3>Training Runs</h3>
  {#each trainingRuns as run}
    <button
      class="run-card"
      class:selected={selectedRun?.id === run.id}
      class:comparing={compareRuns.some(r => r.id === run.id)}
      on:click={() => onSelectRun(run)}
    >
      <div class="run-header">
        <span class="run-status" style="background: {getStatusColor(run.status)}"></span>
        <span class="run-model" style="color: {getModelColor(run.model)}">{run.model}</span>
      </div>
      <div class="run-name">{run.name}</div>
      <div class="run-meta">
        <span>{run.metrics.turns} turns</span>
        <span>{formatDuration(run.startedAt, run.completedAt)}</span>
      </div>
      <div class="run-sparkline">
        <svg width="80" height="24">
          <path
            d={getSparklinePath(run.signals, 'dopamine')}
            stroke="#FFD700"
            stroke-width="1.5"
            fill="none"
          />
        </svg>
      </div>
      <button
        class="compare-toggle"
        class:active={compareRuns.some(r => r.id === run.id)}
        on:click|stopPropagation={() => onToggleCompare(run)}
      >
        {compareRuns.some(r => r.id === run.id) ? '\u2212' : '+'}
      </button>
    </button>
  {/each}
</aside>

<style>
  .runs-list {
    width: 280px;
    border-right: 1px solid #1a1a24;
    padding: 16px;
    overflow-y: auto;
    background: #0a0a0f;
  }

  .runs-list h3 {
    margin: 0 0 16px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .run-card {
    position: relative;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
    margin-bottom: 10px;
    cursor: pointer;
    transition: all 0.2s;
    width: 100%;
    text-align: left;
    font-family: inherit;
    font-size: inherit;
    color: inherit;
  }

  .run-card:hover { border-color: #333; }

  .run-card.selected {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .run-card.comparing { border-color: #fa0; }

  .run-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .run-status {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .run-model {
    font-size: 11px;
    font-weight: bold;
  }

  .run-name {
    font-size: 13px;
    color: #ccc;
    margin-bottom: 6px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .run-meta {
    display: flex;
    gap: 12px;
    font-size: 11px;
    color: #666;
    margin-bottom: 8px;
  }

  .run-sparkline { margin-bottom: 4px; }

  .compare-toggle {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 20px;
    height: 20px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    cursor: pointer;
    font-size: 14px;
    line-height: 1;
  }

  .compare-toggle.active {
    background: #fa0;
    border-color: #fa0;
    color: #000;
  }
</style>
