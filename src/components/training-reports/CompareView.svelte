<script>
  import { NEUROTRANSMITTERS } from '../../lib/neurotransmitters.js';

  export let compareRuns;
  export let getModelColor;
  export let formatDuration;
  export let getSparklinePath;
  export let onClose;
</script>

<div class="compare-view">
  <div class="view-header">
    <h3>Comparison</h3>
    <button class="close-btn" on:click={onClose}>&times;</button>
  </div>

  <table class="compare-table">
    <thead>
      <tr>
        <th>Metric</th>
        {#each compareRuns as run}
          <th style="color: {getModelColor(run.model)}">{run.name.slice(0, 20)}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      <tr>
        <td>Model</td>
        {#each compareRuns as run}
          <td style="color: {getModelColor(run.model)}">{run.model}</td>
        {/each}
      </tr>
      <tr>
        <td>Turns</td>
        {#each compareRuns as run}
          <td>{run.metrics.turns}</td>
        {/each}
      </tr>
      <tr>
        <td>Total Delta</td>
        {#each compareRuns as run}
          <td>{run.metrics.totalDelta.toFixed(5)}</td>
        {/each}
      </tr>
      <tr>
        <td>Avg DA/Turn</td>
        {#each compareRuns as run}
          <td>{run.metrics.avgDaPerTurn.toFixed(3)}</td>
        {/each}
      </tr>
      <tr>
        <td>Peak DA</td>
        {#each compareRuns as run}
          <td>{run.metrics.peakDa.toFixed(3)}</td>
        {/each}
      </tr>
      <tr>
        <td>Final GABA</td>
        {#each compareRuns as run}
          <td>{run.metrics.finalGaba.toFixed(3)}</td>
        {/each}
      </tr>
      <tr>
        <td>Consolidation Rate</td>
        {#each compareRuns as run}
          <td>{(run.metrics.consolidationRate * 100).toFixed(0)}%</td>
        {/each}
      </tr>
      <tr>
        <td>Duration</td>
        {#each compareRuns as run}
          <td>{formatDuration(run.startedAt, run.completedAt)}</td>
        {/each}
      </tr>
    </tbody>
  </table>

  <div class="compare-charts">
    <h4>Signal Comparison</h4>
    <div class="chart-grid">
      {#each ['dopamine', 'gaba', 'ne'] as signal}
        <div class="mini-chart">
          <div class="chart-header">
            <span class="chart-icon">{NEUROTRANSMITTERS[signal].icon}</span>
            <span class="chart-name" style="color: {NEUROTRANSMITTERS[signal].color}">
              {NEUROTRANSMITTERS[signal].shortName}
            </span>
          </div>
          <svg width="200" height="60" class="chart-svg">
            {#each compareRuns as run, i}
              <path
                d={getSparklinePath(run.signals, signal, 200, 60)}
                stroke={getModelColor(run.model)}
                stroke-width="2"
                fill="none"
                opacity={0.8 - i * 0.2}
              />
            {/each}
          </svg>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .view-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 24px;
  }

  .view-header h3 {
    margin: 0 0 8px;
    color: #fff;
  }

  .close-btn {
    width: 30px;
    height: 30px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    font-size: 18px;
    cursor: pointer;
  }

  .compare-table {
    width: 100%;
    border-collapse: collapse;
    margin-bottom: 24px;
  }

  .compare-table th,
  .compare-table td {
    padding: 10px 12px;
    border: 1px solid #1a1a24;
    text-align: center;
    font-size: 12px;
  }

  .compare-table th {
    background: rgba(255, 255, 255, 0.02);
    color: #ccc;
    font-weight: bold;
  }

  .compare-table td:first-child {
    text-align: left;
    color: #888;
  }

  .compare-table td {
    color: #4a9;
    font-family: monospace;
  }

  .compare-charts h4 {
    margin: 0 0 16px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .chart-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 16px;
  }

  .mini-chart {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .chart-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .chart-icon { font-size: 14px; }

  .chart-name {
    font-size: 12px;
    font-weight: bold;
  }

  .chart-svg {
    background: #0a0a0f;
    border-radius: 4px;
  }
</style>
