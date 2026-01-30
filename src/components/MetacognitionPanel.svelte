<script>
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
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
    <!-- METRICS TAB -->
    {#if activeTab === 'metrics'}
      <div class="metrics-tab">
        <div class="quick-eval">
          <textarea
            bind:value={testResponse}
            placeholder="Paste a response to evaluate metacognitive indicators..."
            rows="4"
          ></textarea>
          <button class="eval-btn" on:click={evaluateResponse} disabled={evaluating}>
            {evaluating ? 'Evaluating...' : 'Evaluate'}
          </button>
        </div>

        <div class="dimension-grid">
          {#each ['self_modeling', 'epistemic', 'learning', 'uncertainty', 'recursive'] as dim}
            <div class="dimension-card">
              <div class="dim-header">
                <span class="dim-icon">{metacogCategoryIcons[dim] || metacogCategoryIcons[dim + '_awareness'] || '\u{1F9E0}'}</span>
                <span class="dim-name">{dim.replace('_', ' ')}</span>
              </div>
              <div class="dim-bar">
                <div
                  class="dim-fill"
                  style="width: {Math.min($metacognitionMetrics[dim] / 3 * 100, 100)}%"
                ></div>
              </div>
              <div class="dim-value">{$metacognitionMetrics[dim]?.toFixed(2) || '0.00'} / 3.00</div>
            </div>
          {/each}
        </div>

        <div class="flags-section">
          <h3>Response Flags</h3>
          <div class="flag-grid">
            <div class="flag" class:active={$metacognitionMetrics.coherent}>
              <span class="flag-icon">{$metacognitionMetrics.coherent ? '\u{2705}' : '\u{274C}'}</span>
              Coherent
            </div>
            <div class="flag" class:active={$metacognitionMetrics.specific}>
              <span class="flag-icon">{$metacognitionMetrics.specific ? '\u{2705}' : '\u{274C}'}</span>
              Specific
            </div>
            <div class="flag negative" class:active={$metacognitionMetrics.deflection}>
              <span class="flag-icon">{$metacognitionMetrics.deflection ? '\u{26A0}' : '\u{2705}'}</span>
              Deflection
            </div>
            <div class="flag negative" class:active={$metacognitionMetrics.generic_response}>
              <span class="flag-icon">{$metacognitionMetrics.generic_response ? '\u{26A0}' : '\u{2705}'}</span>
              Generic "As AI"
            </div>
          </div>
        </div>
      </div>

    <!-- EMPIRICAL TAB -->
    {:else if activeTab === 'empirical'}
      <div class="empirical-tab">
        <div class="session-controls">
          {#if empiricalStatus.active}
            <div class="session-info">
              <span class="session-label">Session:</span>
              <span class="session-id">{empiricalStatus.session_id?.slice(0, 8)}...</span>
              <span class="session-turns">Turns: {empiricalStatus.turn_count}</span>
            </div>
            <div class="session-actions">
              <button on:click={loadTurnComparisons}>Refresh</button>
              <button on:click={exportSession}>Export</button>
              <button class="danger" on:click={clearEmpiricalSession}>Clear</button>
            </div>
          {:else}
            <button class="start-btn" on:click={startEmpiricalSession}>
              Start Empirical Session
            </button>
          {/if}
        </div>

        {#if turnComparisons.length > 0}
          <div class="comparison-table">
            <table>
              <thead>
                <tr>
                  <th>Turn</th>
                  <th>LoRA Mag</th>
                  <th>SVD K</th>
                  <th>SVD V</th>
                  <th>Metacog</th>
                  <th>Level</th>
                </tr>
              </thead>
              <tbody>
                {#each turnComparisons as tc}
                  <tr>
                    <td>{tc.turn}</td>
                    <td>{tc.total_lora_magnitude.toFixed(4)}</td>
                    <td>{tc.avg_k_energy.toFixed(3)}</td>
                    <td>{tc.avg_v_energy.toFixed(3)}</td>
                    <td>{tc.metacog_aggregate.toFixed(2)}</td>
                    <td><span style={getLevelStyle(tc.metacog_level)}>{tc.metacog_level}</span></td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>

          <div class="trend-charts">
            <div class="chart-card">
              <h4>LoRA Magnitude</h4>
              <svg viewBox="0 0 100 30" preserveAspectRatio="none">
                <path d={getSparkline(turnComparisons, 'total_lora_magnitude')} fill="none" stroke="#4D96FF" stroke-width="1.5"/>
              </svg>
            </div>
            <div class="chart-card">
              <h4>Metacog Score</h4>
              <svg viewBox="0 0 100 30" preserveAspectRatio="none">
                <path d={getSparkline(turnComparisons, 'metacog_aggregate')} fill="none" stroke="#9B59B6" stroke-width="1.5"/>
              </svg>
            </div>
          </div>
        {:else}
          <p class="empty-state">No empirical data yet. Start a session and run dialogues.</p>
        {/if}
      </div>

    <!-- PROBES TAB -->
    {:else if activeTab === 'probes'}
      <div class="probes-tab">
        <div class="category-select">
          <label for="probe-category">Category:</label>
          <select id="probe-category" bind:value={selectedCategory}>
            {#each Object.keys(probeCategories) as cat}
              <option value={cat}>{cat.replace('_', ' ')}</option>
            {/each}
          </select>
          <button on:click={runCategoryProbes} disabled={runningProbes}>
            {runningProbes ? 'Running...' : 'Run Probes'}
          </button>
        </div>

        {#if probeCategories[selectedCategory]}
          <div class="probe-list">
            {#each probeCategories[selectedCategory] as probe}
              <div class="probe-card">
                <div class="probe-header">
                  <span class="probe-name">{probe.name.replace('_', ' ')}</span>
                </div>
                <p class="probe-question">{probe.question}</p>
                <textarea
                  bind:value={probeResponses[`${selectedCategory}.${probe.name}`]}
                  placeholder="Enter response..."
                  rows="3"
                ></textarea>
                {#if $probeResults.by_probe?.[`${selectedCategory}.${probe.name}`]}
                  <div class="probe-result">
                    Score: {$probeResults.by_probe[`${selectedCategory}.${probe.name}`].metrics.aggregate.toFixed(2)}
                    <span style={getLevelStyle($probeResults.by_probe[`${selectedCategory}.${probe.name}`].metrics.level)}>
                      {$probeResults.by_probe[`${selectedCategory}.${probe.name}`].metrics.level}
                    </span>
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {/if}

        {#if $probeResults.aggregate?.mean}
          <div class="aggregate-results">
            <h3>Aggregate Results</h3>
            <div class="agg-stats">
              <div class="stat">
                <span class="stat-label">Mean</span>
                <span class="stat-value">{$probeResults.aggregate.mean.toFixed(2)}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Max</span>
                <span class="stat-value">{$probeResults.aggregate.max.toFixed(2)}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Level</span>
                <span style={getLevelStyle($probeResults.aggregate.level)}>{$probeResults.aggregate.level}</span>
              </div>
            </div>
          </div>
        {/if}
      </div>

    <!-- HISTORY TAB -->
    {:else if activeTab === 'history'}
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

  .tab-icon {
    font-size: 14px;
  }

  .tab-label {
    font-size: 12px;
    font-weight: 500;
  }

  .tab-content {
    flex: 1;
    overflow-y: auto;
  }

  /* Metrics Tab */
  .quick-eval {
    display: flex;
    gap: 8px;
    margin-bottom: 16px;
  }

  .quick-eval textarea {
    flex: 1;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 10px;
    color: #fff;
    font-size: 13px;
    resize: none;
  }

  .eval-btn {
    padding: 8px 16px;
    background: #9B59B6;
    border: none;
    border-radius: 8px;
    color: #fff;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
  }

  .eval-btn:hover:not(:disabled) {
    background: #8E44AD;
  }

  .eval-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .dimension-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 12px;
    margin-bottom: 16px;
  }

  .dimension-card {
    background: #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .dim-header {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 8px;
  }

  .dim-icon {
    font-size: 16px;
  }

  .dim-name {
    font-size: 11px;
    text-transform: capitalize;
    color: #888;
  }

  .dim-bar {
    height: 6px;
    background: #333;
    border-radius: 3px;
    overflow: hidden;
    margin-bottom: 4px;
  }

  .dim-fill {
    height: 100%;
    background: linear-gradient(90deg, #9B59B6, #E74C3C);
    border-radius: 3px;
    transition: width 0.3s;
  }

  .dim-value {
    font-size: 12px;
    color: #666;
    text-align: right;
  }

  .flags-section h3 {
    font-size: 14px;
    color: #888;
    margin-bottom: 8px;
  }

  .flag-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }

  .flag {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px;
    background: #1a1a24;
    border-radius: 6px;
    font-size: 12px;
    color: #666;
  }

  .flag.active {
    color: #27ae60;
  }

  .flag.negative.active {
    color: #e74c3c;
  }

  /* Empirical Tab */
  .session-controls {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px;
    background: #1a1a24;
    border-radius: 8px;
    margin-bottom: 16px;
  }

  .session-info {
    display: flex;
    gap: 12px;
    align-items: center;
    font-size: 13px;
  }

  .session-label {
    color: #888;
  }

  .session-id {
    font-family: monospace;
    color: #9B59B6;
  }

  .session-turns {
    color: #27ae60;
  }

  .session-actions {
    display: flex;
    gap: 8px;
  }

  .session-actions button,
  .start-btn {
    padding: 6px 12px;
    background: #333;
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .session-actions button:hover,
  .start-btn:hover {
    background: #444;
  }

  .session-actions button.danger {
    background: #c0392b;
  }

  .start-btn {
    background: #9B59B6;
  }

  .comparison-table {
    overflow-x: auto;
    margin-bottom: 16px;
  }

  .comparison-table table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }

  .comparison-table th,
  .comparison-table td {
    padding: 8px;
    text-align: left;
    border-bottom: 1px solid #333;
  }

  .comparison-table th {
    color: #888;
    font-weight: 500;
  }

  .trend-charts {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .chart-card {
    background: #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .chart-card h4 {
    margin: 0 0 8px 0;
    font-size: 12px;
    color: #888;
  }

  .chart-card svg {
    width: 100%;
    height: 40px;
  }

  /* Probes Tab */
  .category-select {
    display: flex;
    gap: 8px;
    align-items: center;
    margin-bottom: 16px;
  }

  .category-select label {
    color: #888;
    font-size: 13px;
  }

  .category-select select {
    flex: 1;
    padding: 8px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
  }

  .category-select button {
    padding: 8px 16px;
    background: #9B59B6;
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
    cursor: pointer;
  }

  .probe-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .probe-card {
    background: #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .probe-header {
    margin-bottom: 6px;
  }

  .probe-name {
    font-size: 13px;
    font-weight: 500;
    text-transform: capitalize;
  }

  .probe-question {
    font-size: 12px;
    color: #888;
    margin: 0 0 8px 0;
    font-style: italic;
  }

  .probe-card textarea {
    width: 100%;
    background: #12121a;
    border: 1px solid #333;
    border-radius: 6px;
    padding: 8px;
    color: #fff;
    font-size: 12px;
    resize: none;
  }

  .probe-result {
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid #333;
    font-size: 12px;
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .aggregate-results {
    margin-top: 16px;
    padding: 12px;
    background: #1a1a24;
    border-radius: 8px;
  }

  .aggregate-results h3 {
    margin: 0 0 12px 0;
    font-size: 14px;
    color: #888;
  }

  .agg-stats {
    display: flex;
    gap: 16px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .stat-label {
    font-size: 11px;
    color: #666;
  }

  .stat-value {
    font-size: 18px;
    font-weight: 600;
    color: #fff;
  }

  /* History Tab */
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

  .entry-time {
    color: #666;
  }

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
