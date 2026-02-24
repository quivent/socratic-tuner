<script>
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '../lib/invoke.js';
  import {
    metacognitionMetrics,
    metacogHistory,
    empiricalSessionData,
    empiricalSessionActive,
    empiricalSessionId,
    probeResults,
    metacogLevelColors,
    metacogCategoryIcons,
    addMetacogToHistory
  } from '../lib/stores';
  import MetricsTab from './metacognition-panel/MetricsTab.svelte';
  import EmpiricalTab from './metacognition-panel/EmpiricalTab.svelte';
  import ProbesTab from './metacognition-panel/ProbesTab.svelte';
  import HistoryTab from './metacognition-panel/HistoryTab.svelte';

  // Tab state
  let activeTab = 'metrics';
  const tabs = [
    { id: 'metrics', label: 'Metrics', icon: '\u{1F4CA}' },
    { id: 'empirical', label: 'Empirical', icon: '\u{1F52C}' },
    { id: 'probes', label: 'Probes', icon: '\u{2753}' },
    { id: 'history', label: 'History', icon: '\u{1F4C8}' }
  ];

  // Probes state
  let probeCategories = {};
  let selectedCategory = 'self_modeling';
  let probeResponses = {};
  let runningProbes = false;

  // Empirical state
  let empiricalStatus = { active: false };
  let turnComparisons = [];

  // Test response for quick evaluation
  let testResponse = '';
  let evaluating = false;

  // Load probes on mount
  onMount(async () => {
    try {
      probeCategories = await invoke('metacog_get_probes', {});
    } catch (e) {
      console.error('Failed to load probes:', e);
    }

    // Check empirical session status
    try {
      empiricalStatus = await invoke('empirical_get_status');
      $empiricalSessionActive = empiricalStatus.active;
      if (empiricalStatus.active) {
        $empiricalSessionId = empiricalStatus.session_id;
        await loadTurnComparisons();
      }
    } catch (e) {
      console.error('Failed to get empirical status:', e);
    }
  });

  // Evaluate a response
  async function evaluateResponse() {
    if (!testResponse.trim()) return;
    evaluating = true;

    try {
      const metrics = await invoke('metacog_evaluate', { response: testResponse });
      $metacognitionMetrics = metrics;
      addMetacogToHistory(metrics);
    } catch (e) {
      console.error('Evaluation failed:', e);
    }

    evaluating = false;
  }

  // Run all probes in a category
  async function runCategoryProbes() {
    if (!probeCategories[selectedCategory]) return;
    runningProbes = true;

    try {
      const responses = {};
      for (const probe of probeCategories[selectedCategory]) {
        const key = `${selectedCategory}.${probe.name}`;
        responses[key] = probeResponses[key] || '';
      }

      const results = await invoke('metacog_run_probes', { responses });
      $probeResults = results;
    } catch (e) {
      console.error('Probe run failed:', e);
    }

    runningProbes = false;
  }

  // Empirical session controls
  async function startEmpiricalSession() {
    try {
      const sessionId = await invoke('empirical_init_session');
      $empiricalSessionActive = true;
      $empiricalSessionId = sessionId;
      empiricalStatus = await invoke('empirical_get_status');
    } catch (e) {
      console.error('Failed to start session:', e);
    }
  }

  async function clearEmpiricalSession() {
    try {
      await invoke('empirical_clear_session');
      $empiricalSessionActive = false;
      $empiricalSessionId = null;
      empiricalStatus = { active: false };
      turnComparisons = [];
    } catch (e) {
      console.error('Failed to clear session:', e);
    }
  }

  async function loadTurnComparisons() {
    try {
      turnComparisons = await invoke('empirical_compare_turns');
    } catch (e) {
      console.error('Failed to load comparisons:', e);
    }
  }

  async function exportSession() {
    try {
      const data = await invoke('empirical_export_session');
      const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `empirical_session_${$empiricalSessionId}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      console.error('Export failed:', e);
    }
  }

  // Get sparkline SVG path
  function getSparkline(data, key, width = 100, height = 30) {
    if (!data || data.length < 2) return '';
    const values = data.map(d => d[key] || 0);
    const min = Math.min(...values);
    const max = Math.max(...values);
    const range = max - min || 1;

    const points = values.map((v, i) => ({
      x: (i / (values.length - 1)) * width,
      y: height - ((v - min) / range) * height
    }));

    return 'M ' + points.map(p => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' L ');
  }

  // Format level with color
  function getLevelStyle(level) {
    return `background: ${metacogLevelColors[level] || '#666'}; color: white; padding: 2px 8px; border-radius: 4px;`;
  }
</script>

<div class="metacognition-panel">
  <header class="panel-header">
    <h2>Metacognition</h2>
    <div class="header-badges">
      <span class="level-badge" style={getLevelStyle($metacognitionMetrics.level)}>
        {$metacognitionMetrics.level}
      </span>
      <span class="aggregate-badge">
        {$metacognitionMetrics.aggregate.toFixed(2)}
      </span>
    </div>
  </header>

  <nav class="tab-nav">
    {#each tabs as tab}
      <button
        class="tab-btn"
        class:active={activeTab === tab.id}
        on:click={() => activeTab = tab.id}
      >
        <span class="tab-icon">{tab.icon}</span>
        <span class="tab-label">{tab.label}</span>
      </button>
    {/each}
  </nav>

  <div class="tab-content">
    {#if activeTab === 'metrics'}
      <MetricsTab
        bind:testResponse
        {evaluating}
        onEvaluate={evaluateResponse}
        {getLevelStyle}
      />
    {:else if activeTab === 'empirical'}
      <EmpiricalTab
        {empiricalStatus}
        {turnComparisons}
        {getLevelStyle}
        {getSparkline}
        onStartSession={startEmpiricalSession}
        onLoadComparisons={loadTurnComparisons}
        onExportSession={exportSession}
        onClearSession={clearEmpiricalSession}
      />
    {:else if activeTab === 'probes'}
      <ProbesTab
        {probeCategories}
        bind:selectedCategory
        bind:probeResponses
        {runningProbes}
        {getLevelStyle}
        onRunProbes={runCategoryProbes}
      />
    {:else if activeTab === 'history'}
      <HistoryTab
        {getSparkline}
        {getLevelStyle}
      />
    {/if}
  </div>
</div>

<style>
  .metacognition-panel {
    background: #12121a;
    border-radius: 12px;
    padding: 16px;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .panel-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
  }

  .panel-header h2 {
    margin: 0;
    font-size: 18px;
    color: #fff;
  }

  .header-badges {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .level-badge {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
  }

  .aggregate-badge {
    background: #1a1a24;
    padding: 4px 10px;
    border-radius: 12px;
    font-size: 14px;
    font-weight: 600;
    color: #9B59B6;
  }

  .tab-nav {
    display: flex;
    gap: 4px;
    margin-bottom: 16px;
    background: #1a1a24;
    padding: 4px;
    border-radius: 8px;
  }

  .tab-btn {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 8px;
    background: transparent;
    border: none;
    border-radius: 6px;
    color: #888;
    cursor: pointer;
    transition: all 0.2s;
  }

  .tab-btn:hover {
    color: #fff;
    background: rgba(255, 255, 255, 0.05);
  }

  .tab-btn.active {
    background: #9B59B6;
    color: #fff;
  }

  .tab-icon { font-size: 14px; }
  .tab-label { font-size: 12px; font-weight: 500; }

  .tab-content {
    flex: 1;
    overflow-y: auto;
  }
</style>
