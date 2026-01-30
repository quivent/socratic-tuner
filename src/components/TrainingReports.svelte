<script>
  /**
   * TrainingReports - Training progress and results display
   *
   * Features:
   * - Real-time training metrics
   * - Historical training runs
   * - Loss curves and signal charts
   * - Adapter comparison
   * - Export capabilities
   */

  import { onMount, onDestroy } from 'svelte';
  import { NEUROTRANSMITTERS } from '../lib/neurotransmitters.js';
  import { lastTrainingResult, activeDiscourse } from '../lib/stores.js';

  // Training runs data - will be populated from API
  let trainingRuns = [
    {
      id: 'run_001',
      name: 'Discourse 2 - Full Session',
      model: '3B',
      status: 'completed',
      startedAt: '2024-01-15T10:30:00Z',
      completedAt: '2024-01-15T11:45:00Z',
      metrics: {
        turns: 22,
        totalDelta: 0.00234,
        avgDaPerTurn: 0.156,
        peakDa: 0.892,
        finalGaba: 0.734,
        consolidationRate: 0.87
      },
      signals: generateMockSignals(22)
    },
    {
      id: 'run_002',
      name: 'Experiment F2 - Trial 1',
      model: '70B',
      status: 'completed',
      startedAt: '2024-01-14T14:00:00Z',
      completedAt: '2024-01-14T16:30:00Z',
      metrics: {
        turns: 15,
        totalDelta: 0.00189,
        avgDaPerTurn: 0.142,
        peakDa: 0.756,
        finalGaba: 0.812,
        consolidationRate: 0.92
      },
      signals: generateMockSignals(15)
    },
    {
      id: 'run_003',
      name: 'Learning Test - Metacognition',
      model: '1B',
      status: 'running',
      startedAt: '2024-01-15T12:00:00Z',
      completedAt: null,
      metrics: {
        turns: 8,
        totalDelta: 0.00098,
        avgDaPerTurn: 0.122,
        peakDa: 0.534,
        finalGaba: 0.456,
        consolidationRate: 0.65
      },
      signals: generateMockSignals(8)
    }
  ];

  let selectedRun = trainingRuns[0];
  let view = 'overview'; // 'overview', 'signals', 'compare'
  let compareRuns = [];

  // Subscribe to real training results
  $: if ($lastTrainingResult) {
    // Add new training result to the list
    const newRun = {
      id: `run_${Date.now()}`,
      name: `Discourse ${$activeDiscourse?.id || 'Unknown'}`,
      model: '3B', // Get from actual model info
      status: 'completed',
      startedAt: new Date().toISOString(),
      completedAt: new Date().toISOString(),
      metrics: {
        turns: $lastTrainingResult.turns_used,
        totalDelta: 0, // Not in result yet
        avgDaPerTurn: 0,
        peakDa: 0,
        finalGaba: 0,
        consolidationRate: 0,
        beforePerplexity: $lastTrainingResult.before_perplexity,
        afterPerplexity: $lastTrainingResult.after_perplexity,
        improvement: $lastTrainingResult.improvement
      },
      signals: [] // Will be empty for now
    };

    trainingRuns = [newRun, ...trainingRuns];
    selectedRun = newRun;
  }

  // Generate mock signal data
  function generateMockSignals(turns) {
    const signals = [];
    for (let i = 0; i < turns; i++) {
      signals.push({
        turn: i + 1,
        dopamine: Math.random() * 0.8 + 0.1,
        gaba: Math.random() * 0.6 + 0.2,
        ne: Math.random() * 0.5 + 0.2,
        ach: Math.random() * 0.5 + 0.3,
        serotonin: Math.random() * 0.4 + 0.3,
        glutamate: Math.random() * 0.6 + 0.2
      });
    }
    return signals;
  }

  function selectRun(run) {
    selectedRun = run;
    view = 'overview';
  }

  function toggleCompare(run) {
    const idx = compareRuns.findIndex(r => r.id === run.id);
    if (idx >= 0) {
      compareRuns = compareRuns.filter(r => r.id !== run.id);
    } else if (compareRuns.length < 3) {
      compareRuns = [...compareRuns, run];
    }
  }

  function formatDuration(start, end) {
    if (!end) return 'In progress...';
    const ms = new Date(end) - new Date(start);
    const mins = Math.floor(ms / 60000);
    const hrs = Math.floor(mins / 60);
    if (hrs > 0) return `${hrs}h ${mins % 60}m`;
    return `${mins}m`;
  }

  function formatDate(dateStr) {
    return new Date(dateStr).toLocaleString();
  }

  function getStatusColor(status) {
    switch (status) {
      case 'completed': return '#4a9';
      case 'running': return '#fa0';
      case 'failed': return '#f44';
      default: return '#888';
    }
  }

  function getModelColor(model) {
    switch (model) {
      case '1B': return '#4a9';
      case '3B': return '#a5f';
      case '70B': return '#f80';
      default: return '#888';
    }
  }

  // Simple sparkline as SVG path
  function getSparklinePath(signals, key, width = 80, height = 24) {
    if (!signals || signals.length === 0) return '';

    const values = signals.map(s => s[key]);
    const max = Math.max(...values);
    const min = Math.min(...values);
    const range = max - min || 1;

    const points = values.map((v, i) => {
      const x = (i / (values.length - 1)) * width;
      const y = height - ((v - min) / range) * height;
      return `${x},${y}`;
    });

    return `M ${points.join(' L ')}`;
  }
</script>

<div class="training-reports">
  <header class="header">
    <h2>Training Reports</h2>
    <div class="header-actions">
      {#if compareRuns.length > 0}
        <button class="compare-btn active" on:click={() => view = 'compare'}>
          Compare ({compareRuns.length})
        </button>
      {/if}
      <button class="export-btn">Export All</button>
    </div>
  </header>

  <div class="content-layout">
    <!-- Runs list -->
    <aside class="runs-list">
      <h3>Training Runs</h3>
      {#each trainingRuns as run}
        <button
          class="run-card"
          class:selected={selectedRun?.id === run.id}
          class:comparing={compareRuns.some(r => r.id === run.id)}
          on:click={() => selectRun(run)}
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
            on:click|stopPropagation={() => toggleCompare(run)}
          >
            {compareRuns.some(r => r.id === run.id) ? '−' : '+'}
          </button>
        </button>
      {/each}
    </aside>

    <!-- Detail view -->
    <main class="detail-view">
      {#if view === 'compare' && compareRuns.length > 0}
        <div class="compare-view">
          <div class="view-header">
            <h3>Comparison</h3>
            <button class="close-btn" on:click={() => { view = 'overview'; compareRuns = []; }}>×</button>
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

      {:else if selectedRun}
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
                  <!-- Grid lines -->
                  <line x1="0" y1="50" x2="400" y2="50" stroke="#1a1a24" />
                  <line x1="0" y1="100" x2="400" y2="100" stroke="#1a1a24" />
                  <line x1="0" y1="150" x2="400" y2="150" stroke="#1a1a24" />

                  <!-- Signal lines -->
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
      {/if}
    </main>
  </div>
</div>

<style>
  .training-reports {
    height: 100%;
    display: flex;
    flex-direction: column;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px 20px;
    border-bottom: 1px solid #1a1a24;
    background: #0a0a0f;
  }

  .header h2 {
    margin: 0;
    color: #fff;
  }

  .header-actions {
    display: flex;
    gap: 8px;
  }

  .compare-btn,
  .export-btn {
    padding: 8px 14px;
    border-radius: 6px;
    font-size: 12px;
    cursor: pointer;
  }

  .compare-btn {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
  }

  .compare-btn.active {
    background: rgba(255, 160, 0, 0.2);
    border-color: #fa0;
    color: #fa0;
  }

  .export-btn {
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    color: #fff;
    font-weight: bold;
  }

  .content-layout {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  /* Runs list */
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

  .run-card:hover {
    border-color: #333;
  }

  .run-card.selected {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .run-card.comparing {
    border-color: #fa0;
  }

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

  .run-sparkline {
    margin-bottom: 4px;
  }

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

  /* Detail view */
  .detail-view {
    flex: 1;
    padding: 20px;
    overflow-y: auto;
  }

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

  /* Metrics grid */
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

  /* Signal overview */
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

  .main-chart {
    position: relative;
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

  /* Timeline */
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

  .timeline-item .event {
    color: #ccc;
  }

  /* Signals detail */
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

  .signal-info .icon {
    font-size: 16px;
  }

  .signal-info .name {
    font-size: 13px;
    font-weight: bold;
  }

  .signal-info .desc {
    font-size: 10px;
    color: #666;
  }

  .signal-chart {
    flex: 1;
  }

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

  /* Compare view */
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

  .chart-icon {
    font-size: 14px;
  }

  .chart-name {
    font-size: 12px;
    font-weight: bold;
  }

  .chart-svg {
    background: #0a0a0f;
    border-radius: 4px;
  }
</style>
