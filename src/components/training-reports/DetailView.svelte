<script>
  import { NEUROTRANSMITTERS } from '../../lib/neurotransmitters.js';

  export let selectedRun;
  export let view;
  export let getStatusColor;
  export let getModelColor;
  export const formatDuration = undefined;
  export let formatDate;
  export let getSparklinePath;
</script>

<div class="overview-view">
  <div class="view-header">
    <div>
      <h3>{selectedRun.name}</h3>
      <div class="view-meta">
        <span class="model-badge" style="background: {getModelColor(selectedRun.model)}">{selectedRun.model}</span>
        <span class="status-badge" style="color: {getStatusColor(selectedRun.status)}">{selectedRun.status}</span>
        <span class="date">{formatDate(selectedRun.startedAt)}</span>
      </div>
    </div>
    <div class="view-actions">
      <button class="tab-btn" class:active={view === 'overview'} on:click={() => view = 'overview'}>
        Overview
      </button>
      <button class="tab-btn" class:active={view === 'signals'} on:click={() => view = 'signals'}>
        Signals
      </button>
    </div>
  </div>

  {#if view === 'overview'}
    <div class="metrics-grid">
      <div class="metric-card">
        <span class="metric-label">Total Turns</span>
        <span class="metric-value">{selectedRun.metrics.turns}</span>
      </div>
      <div class="metric-card">
        <span class="metric-label">Total Delta</span>
        <span class="metric-value">{selectedRun.metrics.totalDelta.toFixed(5)}</span>
      </div>
      <div class="metric-card highlight">
        <span class="metric-label">Avg DA/Turn</span>
        <span class="metric-value" style="color: #FFD700">{selectedRun.metrics.avgDaPerTurn.toFixed(3)}</span>
      </div>
      <div class="metric-card highlight">
        <span class="metric-label">Peak DA</span>
        <span class="metric-value" style="color: #FFD700">{selectedRun.metrics.peakDa.toFixed(3)}</span>
      </div>
      <div class="metric-card">
        <span class="metric-label">Final GABA</span>
        <span class="metric-value" style="color: #4169E1">{selectedRun.metrics.finalGaba.toFixed(3)}</span>
      </div>
      <div class="metric-card">
        <span class="metric-label">Consolidation</span>
        <span class="metric-value">{(selectedRun.metrics.consolidationRate * 100).toFixed(0)}%</span>
      </div>
    </div>

    <div class="signal-overview">
      <h4>Signal Trajectory</h4>
      <div class="main-chart">
        <svg width="100%" height="200" viewBox="0 0 400 200" preserveAspectRatio="none">
          <line x1="0" y1="50" x2="400" y2="50" stroke="#1a1a24" />
          <line x1="0" y1="100" x2="400" y2="100" stroke="#1a1a24" />
          <line x1="0" y1="150" x2="400" y2="150" stroke="#1a1a24" />

          {#each Object.entries(NEUROTRANSMITTERS).slice(0, 4) as [key, nt]}
            <path
              d={getSparklinePath(selectedRun.signals, key, 400, 180)}
              stroke={nt.color}
              stroke-width="2"
              fill="none"
              opacity="0.8"
            />
          {/each}
        </svg>
        <div class="chart-legend">
          {#each Object.entries(NEUROTRANSMITTERS).slice(0, 4) as [key, nt]}
            <div class="legend-item">
              <span class="legend-color" style="background: {nt.color}"></span>
              <span class="legend-name">{nt.shortName}</span>
            </div>
          {/each}
        </div>
      </div>
    </div>

    <div class="run-timeline">
      <h4>Timeline</h4>
      <div class="timeline">
        <div class="timeline-item">
          <span class="time">{formatDate(selectedRun.startedAt)}</span>
          <span class="event">Training started</span>
        </div>
        {#if selectedRun.completedAt}
          <div class="timeline-item">
            <span class="time">{formatDate(selectedRun.completedAt)}</span>
            <span class="event">Training completed</span>
          </div>
        {/if}
      </div>
    </div>

  {:else if view === 'signals'}
    <div class="signals-detail">
      {#each Object.entries(NEUROTRANSMITTERS) as [key, nt]}
        <div class="signal-row">
          <div class="signal-info">
            <span class="icon">{nt.icon}</span>
            <span class="name" style="color: {nt.color}">{nt.name}</span>
            <span class="desc">{nt.description}</span>
          </div>
          <div class="signal-chart">
            <svg width="300" height="40">
              <path
                d={getSparklinePath(selectedRun.signals, key, 300, 36)}
                stroke={nt.color}
                stroke-width="2"
                fill="none"
              />
            </svg>
          </div>
          <div class="signal-stats">
            <div class="stat">
              <span class="label">Mean</span>
              <span class="value">
                {(selectedRun.signals.reduce((s, t) => s + t[key], 0) / selectedRun.signals.length).toFixed(3)}
              </span>
            </div>
            <div class="stat">
              <span class="label">Peak</span>
              <span class="value">
                {Math.max(...selectedRun.signals.map(t => t[key])).toFixed(3)}
              </span>
            </div>
          </div>
        </div>
      {/each}
    </div>
  {/if}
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

  .view-meta {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .model-badge {
    padding: 3px 8px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: bold;
    color: #000;
  }

  .status-badge {
    font-size: 11px;
    text-transform: uppercase;
  }

  .date {
    font-size: 11px;
    color: #666;
  }

  .view-actions {
    display: flex;
    gap: 8px;
  }

  .tab-btn {
    padding: 8px 14px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
  }

  .tab-btn.active {
    background: rgba(74, 153, 153, 0.2);
    border-color: #4a9;
    color: #4a9;
  }

  .metrics-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
    margin-bottom: 24px;
  }

  .metric-card {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    text-align: center;
  }

  .metric-card.highlight {
    background: rgba(255, 215, 0, 0.05);
    border-color: rgba(255, 215, 0, 0.2);
  }

  .metric-label {
    display: block;
    font-size: 11px;
    color: #666;
    text-transform: uppercase;
    margin-bottom: 8px;
  }

  .metric-value {
    font-size: 24px;
    font-weight: bold;
    color: #fff;
    font-family: monospace;
  }

  .signal-overview {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    margin-bottom: 24px;
  }

  .signal-overview h4 {
    margin: 0 0 16px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .main-chart svg {
    background: #0a0a0f;
    border-radius: 4px;
  }

  .chart-legend {
    display: flex;
    justify-content: center;
    gap: 16px;
    margin-top: 12px;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .legend-color {
    width: 12px;
    height: 3px;
    border-radius: 2px;
  }

  .legend-name {
    font-size: 11px;
    color: #888;
  }

  .run-timeline {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
  }

  .run-timeline h4 {
    margin: 0 0 16px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .timeline {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .timeline-item {
    display: flex;
    gap: 16px;
    font-size: 12px;
  }

  .timeline-item .time {
    color: #666;
    min-width: 180px;
  }

  .timeline-item .event { color: #ccc; }

  .signals-detail {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .signal-row {
    display: flex;
    align-items: center;
    gap: 16px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px 16px;
  }

  .signal-info {
    min-width: 200px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .signal-info .icon { font-size: 16px; }

  .signal-info .name {
    font-size: 13px;
    font-weight: bold;
  }

  .signal-info .desc {
    font-size: 10px;
    color: #666;
  }

  .signal-chart { flex: 1; }

  .signal-stats {
    display: flex;
    gap: 24px;
  }

  .signal-stats .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: right;
  }

  .signal-stats .label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .signal-stats .value {
    font-size: 14px;
    color: #4a9;
    font-family: monospace;
  }
</style>
