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
  import { getStatusColor } from '../lib/statusColors.js';
  import RunsList from './training-reports/RunsList.svelte';
  import CompareView from './training-reports/CompareView.svelte';
  import DetailView from './training-reports/DetailView.svelte';

  // Training runs data - will be populated from API
  let trainingRuns = [
    {
      id: 'run_001',
      name: 'Discourse 2 - Full Session',
      model: '31B',
      status: 'completed',
      startedAt: '2024-01-15T10:30:00Z',
      completedAt: '2024-01-15T11:45:00Z',
      metrics: {
        turns: 22, totalDelta: 0.00234, avgDaPerTurn: 0.156,
        peakDa: 0.892, finalGaba: 0.734, consolidationRate: 0.87
      },
      signals: generateMockSignals(22)
    },
    {
      id: 'run_002',
      name: 'Experiment F2 - Trial 1',
      model: '31B',
      status: 'completed',
      startedAt: '2024-01-14T14:00:00Z',
      completedAt: '2024-01-14T16:30:00Z',
      metrics: {
        turns: 15, totalDelta: 0.00189, avgDaPerTurn: 0.142,
        peakDa: 0.756, finalGaba: 0.812, consolidationRate: 0.92
      },
      signals: generateMockSignals(15)
    },
    {
      id: 'run_003',
      name: 'Learning Test - Metacognition',
      model: '31B',
      status: 'running',
      startedAt: '2024-01-15T12:00:00Z',
      completedAt: null,
      metrics: {
        turns: 8, totalDelta: 0.00098, avgDaPerTurn: 0.122,
        peakDa: 0.534, finalGaba: 0.456, consolidationRate: 0.65
      },
      signals: generateMockSignals(8)
    }
  ];

  let selectedRun = trainingRuns[0];
  let view = 'overview';
  let compareRuns = [];

  // Subscribe to real training results
  $: if ($lastTrainingResult) {
    const newRun = {
      id: `run_${Date.now()}`,
      name: `Discourse ${$activeDiscourse?.id || 'Unknown'}`,
      model: '31B',
      status: 'completed',
      startedAt: new Date().toISOString(),
      completedAt: new Date().toISOString(),
      metrics: {
        turns: $lastTrainingResult.turns_used,
        totalDelta: 0, avgDaPerTurn: 0, peakDa: 0,
        finalGaba: 0, consolidationRate: 0,
        beforePerplexity: $lastTrainingResult.before_perplexity,
        afterPerplexity: $lastTrainingResult.after_perplexity,
        improvement: $lastTrainingResult.improvement
      },
      signals: []
    };

    trainingRuns = [newRun, ...trainingRuns];
    selectedRun = newRun;
  }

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

  function getModelColor(model) {
    switch (model) {
      case '31B': return '#4a9';
      case '31B-alt': return '#a5f';
      case '31B-full': return '#f80';
      default: return '#888';
    }
  }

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
    <RunsList
      {trainingRuns}
      {selectedRun}
      {compareRuns}
      onSelectRun={selectRun}
      onToggleCompare={toggleCompare}
      {getStatusColor}
      {getModelColor}
      {formatDuration}
      {getSparklinePath}
    />

    <main class="detail-view">
      {#if view === 'compare' && compareRuns.length > 0}
        <CompareView
          {compareRuns}
          {getModelColor}
          {formatDuration}
          {getSparklinePath}
          onClose={() => { view = 'overview'; compareRuns = []; }}
        />
      {:else if selectedRun}
        <DetailView
          {selectedRun}
          bind:view
          {getStatusColor}
          {getModelColor}
          {formatDuration}
          {formatDate}
          {getSparklinePath}
        />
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

  .detail-view {
    flex: 1;
    padding: 20px;
    overflow-y: auto;
  }
</style>
