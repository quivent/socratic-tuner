<script>
  /**
   * Emergent Mind - Unified training interface
   *
   * Tabs:
   * 1. Guide - Visual walkthrough of the training process
   * 2. Minds - Select masterminds for Socratic discourse
   * 3. Model - View emerged concepts, dimensions, stats
   * 4. Train - Training controls and LoRA generation
   */

  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import {
    listAvailableMinds,
    emergentStats,
    emergentListConcepts,
    emergentListDimensions,
    emergentReset,
    emergentSave,
    emergentPrune,
    emergentSetLearningRate,
    emergentSetExplorationRate,
    trainingLoopStatus,
    trainingLoopReadiness,
    trainingLoopTrainLora,
    trainingLoopSetThreshold,
    trainingLoopClear,
    getInferenceStatus
  } from '../lib/api.js';

  const dispatch = createEventDispatcher();

  // Current tab
  let activeTab = 'guide';

  // State
  let minds = [];
  let mindsIndex = null;
  let selectedMind = null;
  let modelStats = null;
  let concepts = [];
  let dimensions = [];
  let trainingStatus = null;
  let readiness = null;
  let serverStatus = null;
  let loading = true;

  // Training settings
  let daThreshold = 0.6;
  let learningRate = 0.01;
  let explorationRate = 0.1;
  let isTraining = false;

  // Polling
  let pollInterval;

  onMount(async () => {
    await loadAllData();
    pollInterval = setInterval(refreshStatus, 5000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });

  async function loadAllData() {
    loading = true;
    try {
      minds = await listAvailableMinds();

      // Try to load extended mind data
      try {
        const response = await fetch('/minds/index.json');
        if (response.ok) {
          mindsIndex = await response.json();
        }
      } catch (e) { /* ignore */ }

      await refreshStatus();
      await refreshModel();
    } catch (e) {
      console.error('Failed to load:', e);
    }
    loading = false;
  }

  async function refreshStatus() {
    try {
      modelStats = await emergentStats();
      trainingStatus = await trainingLoopStatus();
      readiness = await trainingLoopReadiness();
      serverStatus = await getInferenceStatus();
    } catch (e) {
      console.error('Status refresh failed:', e);
    }
  }

  async function refreshModel() {
    try {
      concepts = await emergentListConcepts();
      concepts.sort((a, b) => b.occurrence_count - a.occurrence_count);
      dimensions = await emergentListDimensions();
      dimensions.sort((a, b) => b.confidence - a.confidence);
    } catch (e) {
      console.error('Model refresh failed:', e);
    }
  }

  function getMindDetails(mindId) {
    if (!mindsIndex?.minds) return null;
    return mindsIndex.minds.find(m => m.id === mindId);
  }

  // Group minds by category
  function groupMinds(minds) {
    const groups = {
      'AI & Deep Learning': [],
      'Computer Science': [],
      'Physics & Mathematics': [],
      'Neuroscience & Cognition': [],
      'Philosophy & Theory': [],
      'Systems & Engineering': [],
      'Other': []
    };

    for (const mind of minds) {
      const details = getMindDetails(mind.id);
      const domain = details?.domain?.[0] || '';

      if (domain.match(/AI|ML|Neural|Deep|Learning/i)) {
        groups['AI & Deep Learning'].push(mind);
      } else if (domain.match(/Computer|Programming|Algorithm/i)) {
        groups['Computer Science'].push(mind);
      } else if (domain.match(/Physics|Math|Theory/i)) {
        groups['Physics & Mathematics'].push(mind);
      } else if (domain.match(/Neuro|Cognit|Brain|Memory/i)) {
        groups['Neuroscience & Cognition'].push(mind);
      } else if (domain.match(/Philos|Logic|Epist/i)) {
        groups['Philosophy & Theory'].push(mind);
      } else if (domain.match(/System|Engineer|Hardware/i)) {
        groups['Systems & Engineering'].push(mind);
      } else {
        groups['Other'].push(mind);
      }
    }

    return Object.fromEntries(
      Object.entries(groups).filter(([_, v]) => v.length > 0)
    );
  }

  $: groupedMinds = groupMinds(minds);

  // Actions
  async function handleReset() {
    if (!confirm('Reset to blank model? All learned concepts and dimensions will be lost.')) return;
    await emergentReset();
    await refreshStatus();
    await refreshModel();
  }

  async function handleSave() {
    await emergentSave();
    alert('Model saved!');
  }

  async function handlePrune() {
    const removed = await emergentPrune();
    await refreshModel();
    alert(`Pruned ${removed} low-utility dimensions`);
  }

  async function handleTrain() {
    if (!readiness?.ready) return;
    isTraining = true;
    try {
      const outputPath = `/tmp/emergent_adapter_${Date.now()}.safetensors`;
      const result = await trainingLoopTrainLora(outputPath);
      alert(`Training complete! Adapter saved to: ${result.adapter_path}`);
      await refreshStatus();
    } catch (e) {
      alert('Training failed: ' + e);
    }
    isTraining = false;
  }

  async function handleSetThreshold() {
    await trainingLoopSetThreshold(daThreshold);
  }

  async function handleClearCandidates() {
    if (!confirm('Clear all training candidates?')) return;
    await trainingLoopClear();
    await refreshStatus();
  }

  function handleSelectMind(mind) {
    selectedMind = mind;
  }

  function handleStartDiscourse() {
    dispatch('startDiscourse', { mind: selectedMind });
  }

  function handleGoToServer() {
    dispatch('navigate', { view: 'server' });
  }

  function getConfidenceColor(conf) {
    const r = Math.round(255 * (1 - conf));
    const g = Math.round(255 * conf);
    return `rgb(${r}, ${g}, 100)`;
  }
</script>

<div class="emergent-mind">
  <header class="header">
    <h1>Emergent Mind</h1>
    <p class="subtitle">Train an identity from nothing through Socratic discourse</p>
  </header>

  <!-- Tabs -->
  <nav class="tabs">
    <button class="tab" class:active={activeTab === 'guide'} on:click={() => activeTab = 'guide'}>
      <span class="tab-icon">📋</span> Guide
    </button>
    <button class="tab" class:active={activeTab === 'minds'} on:click={() => activeTab = 'minds'}>
      <span class="tab-icon">🧠</span> Minds ({minds.length})
    </button>
    <button class="tab" class:active={activeTab === 'model'} on:click={() => activeTab = 'model'}>
      <span class="tab-icon">🌱</span> Model
    </button>
    <button class="tab" class:active={activeTab === 'train'} on:click={() => activeTab = 'train'}>
      <span class="tab-icon">🎯</span> Train
    </button>
  </nav>

  {#if loading}
    <div class="loading">Loading...</div>
  {:else}
    <div class="tab-content">
      <!-- GUIDE TAB -->
      {#if activeTab === 'guide'}
        <div class="guide-tab">
          <section class="process-section">
            <h2>Training Process</h2>
            <div class="process-steps">
              <div class="step" class:done={serverStatus?.server_status === 'running'}>
                <div class="step-num">1</div>
                <div class="step-content">
                  <h3>Start Server</h3>
                  <p>Load a base model (Llama)</p>
                  {#if serverStatus?.server_status === 'running'}
                    <span class="step-status done">✓ Running</span>
                  {:else}
                    <button class="step-btn" on:click={handleGoToServer}>Go to Server →</button>
                  {/if}
                </div>
              </div>

              <div class="step" class:done={modelStats?.turn_count === 0 && modelStats?.concept_count === 0}>
                <div class="step-num">2</div>
                <div class="step-content">
                  <h3>Reset Identity</h3>
                  <p>Start with blank model (0 concepts)</p>
                  {#if modelStats?.concept_count === 0}
                    <span class="step-status done">✓ Blank</span>
                  {:else}
                    <button class="step-btn danger" on:click={handleReset}>Reset Model</button>
                  {/if}
                </div>
              </div>

              <div class="step" class:done={selectedMind !== null}>
                <div class="step-num">3</div>
                <div class="step-content">
                  <h3>Select Mind</h3>
                  <p>Choose a mastermind for discourse</p>
                  {#if selectedMind}
                    <span class="step-status done">✓ {selectedMind.name}</span>
                  {:else}
                    <button class="step-btn" on:click={() => activeTab = 'minds'}>Select Mind →</button>
                  {/if}
                </div>
              </div>

              <div class="step" class:done={modelStats?.turn_count > 0}>
                <div class="step-num">4</div>
                <div class="step-content">
                  <h3>Socratic Discourse</h3>
                  <p>Concepts emerge from dialogue</p>
                  {#if modelStats?.turn_count > 0}
                    <span class="step-status done">✓ {modelStats.turn_count} turns</span>
                  {:else if selectedMind}
                    <button class="step-btn primary" on:click={handleStartDiscourse}>Start Discourse →</button>
                  {:else}
                    <span class="step-status pending">Select mind first</span>
                  {/if}
                </div>
              </div>

              <div class="step" class:done={trainingStatus?.training_stats?.batches_trained > 0}>
                <div class="step-num">5</div>
                <div class="step-content">
                  <h3>Train LoRA</h3>
                  <p>Create adapter from high-DA turns</p>
                  {#if trainingStatus?.training_stats?.batches_trained > 0}
                    <span class="step-status done">✓ Trained</span>
                  {:else}
                    <button class="step-btn" on:click={() => activeTab = 'train'}>Go to Train →</button>
                  {/if}
                </div>
              </div>
            </div>
          </section>

          <section class="flow-section">
            <h2>How It Works</h2>
            <div class="flow-diagram">
              <div class="flow-box">
                <span class="flow-icon">📝</span>
                <span class="flow-label">Prompt</span>
              </div>
              <span class="flow-arrow">→</span>
              <div class="flow-box">
                <span class="flow-icon">🧠</span>
                <span class="flow-label">Mind</span>
              </div>
              <span class="flow-arrow">→</span>
              <div class="flow-box">
                <span class="flow-icon">💬</span>
                <span class="flow-label">Response</span>
              </div>
              <span class="flow-arrow">→</span>
              <div class="flow-box">
                <span class="flow-icon">📊</span>
                <span class="flow-label">DA Signal</span>
              </div>
              <span class="flow-arrow">→</span>
              <div class="flow-box highlight">
                <span class="flow-icon">🌱</span>
                <span class="flow-label">Emergence</span>
              </div>
            </div>

            <div class="emergence-comparison">
              <div class="before">
                <h4>Turn 0 (Blank)</h4>
                <code>concepts: 0</code>
                <code>dimensions: 0</code>
              </div>
              <div class="arrow">→→→</div>
              <div class="after">
                <h4>Turn 100+</h4>
                <code>concepts: 50+</code>
                <code>dimensions: 10+</code>
              </div>
            </div>
          </section>
        </div>

      <!-- MINDS TAB -->
      {:else if activeTab === 'minds'}
        <div class="minds-tab">
          {#if selectedMind}
            <div class="selected-banner">
              <span class="selected-icon">✓</span>
              <span class="selected-name">{selectedMind.name}</span>
              <button class="clear-btn" on:click={() => selectedMind = null}>Change</button>
              <button class="start-btn" on:click={handleStartDiscourse}>Start Discourse →</button>
            </div>
          {/if}

          {#each Object.entries(groupedMinds) as [group, groupMinds]}
            <div class="mind-group">
              <h3>{group}</h3>
              <div class="minds-grid">
                {#each groupMinds as mind}
                  {@const details = getMindDetails(mind.id)}
                  <button
                    class="mind-card"
                    class:selected={selectedMind?.id === mind.id}
                    on:click={() => handleSelectMind(mind)}
                  >
                    <div class="mind-avatar">
                      {mind.name.split(' ').map(w => w[0]).join('').slice(0, 2)}
                    </div>
                    <div class="mind-info">
                      <span class="mind-name">{mind.name}</span>
                      {#if details?.era}
                        <span class="mind-era">{details.era}</span>
                      {/if}
                      {#if details?.teaching_style}
                        <span class="mind-style">{details.teaching_style.replace(/_/g, ' ')}</span>
                      {/if}
                    </div>
                    {#if mind.has_identity}
                      <span class="badge">ID</span>
                    {/if}
                  </button>
                {/each}
              </div>
            </div>
          {/each}
        </div>

      <!-- MODEL TAB -->
      {:else if activeTab === 'model'}
        <div class="model-tab">
          <section class="stats-section">
            <h2>Model Statistics</h2>
            <div class="stats-grid">
              <div class="stat">
                <span class="stat-value">{modelStats?.concept_count || 0}</span>
                <span class="stat-label">Concepts</span>
              </div>
              <div class="stat">
                <span class="stat-value">{modelStats?.dimension_count || 0}</span>
                <span class="stat-label">Dimensions</span>
              </div>
              <div class="stat">
                <span class="stat-value">{modelStats?.connection_count || 0}</span>
                <span class="stat-label">Connections</span>
              </div>
              <div class="stat">
                <span class="stat-value">{modelStats?.turn_count || 0}</span>
                <span class="stat-label">Turns</span>
              </div>
            </div>
          </section>

          <section class="concepts-section">
            <h2>Emerged Concepts ({concepts.length})</h2>
            {#if concepts.length === 0}
              <p class="empty">No concepts yet. Start Socratic discourse to see emergence.</p>
            {:else}
              <div class="concepts-grid">
                {#each concepts.slice(0, 30) as concept}
                  <div class="concept-card">
                    <div class="concept-tokens">
                      {#each concept.tokens as token}
                        <span class="token">{token}</span>
                      {/each}
                    </div>
                    <span class="concept-count">{concept.occurrence_count}×</span>
                  </div>
                {/each}
              </div>
              {#if concepts.length > 30}
                <p class="more">...and {concepts.length - 30} more</p>
              {/if}
            {/if}
          </section>

          <section class="dimensions-section">
            <h2>Emerged Dimensions ({dimensions.length})</h2>
            {#if dimensions.length === 0}
              <p class="empty">No dimensions yet. Need more high-DA discourse.</p>
            {:else}
              <div class="dimensions-list">
                {#each dimensions as dim}
                  <div class="dimension-row">
                    <span class="dim-id">#{dim.id}</span>
                    <div class="dim-bar">
                      <div class="dim-fill" style="width: {dim.confidence * 100}%; background: {getConfidenceColor(dim.confidence)}"></div>
                    </div>
                    <span class="dim-conf">{(dim.confidence * 100).toFixed(0)}%</span>
                    <span class="dim-da">DA: {dim.average_da.toFixed(2)}</span>
                  </div>
                {/each}
              </div>
            {/if}
          </section>

          <div class="model-actions">
            <button on:click={handleSave}>Save Model</button>
            <button on:click={handlePrune}>Prune Dimensions</button>
            <button on:click={() => refreshModel()}>Refresh</button>
            <button class="danger" on:click={handleReset}>Reset Model</button>
          </div>
        </div>

      <!-- TRAIN TAB -->
      {:else if activeTab === 'train'}
        <div class="train-tab">
          <section class="status-section">
            <h2>Training Status</h2>
            <div class="status-grid">
              <div class="status-card" class:active={serverStatus?.server_status === 'running'}>
                <span class="status-icon">{serverStatus?.server_status === 'running' ? '🟢' : '🔴'}</span>
                <span class="status-label">Server</span>
                <span class="status-value">{serverStatus?.server_status || 'unknown'}</span>
              </div>
              <div class="status-card" class:active={trainingStatus?.loop_complete}>
                <span class="status-icon">{trainingStatus?.loop_complete ? '🔄' : '⏸️'}</span>
                <span class="status-label">Loop</span>
                <span class="status-value">{trainingStatus?.training_stats?.turns_processed || 0} turns</span>
              </div>
              <div class="status-card" class:active={readiness?.ready}>
                <span class="status-icon">{readiness?.ready ? '✅' : '⏳'}</span>
                <span class="status-label">Ready</span>
                <span class="status-value">{readiness?.candidates_available || 0} / {readiness?.batch_size || 8}</span>
              </div>
              <div class="status-card">
                <span class="status-icon">📊</span>
                <span class="status-label">Batches</span>
                <span class="status-value">{trainingStatus?.training_stats?.batches_trained || 0}</span>
              </div>
            </div>
          </section>

          <section class="controls-section">
            <h2>Training Controls</h2>

            <div class="control-row">
              <label>DA Threshold: {daThreshold.toFixed(2)}</label>
              <input type="range" min="0.3" max="0.9" step="0.05" bind:value={daThreshold} on:change={handleSetThreshold} />
              <span class="hint">Only train on turns above this quality</span>
            </div>

            <div class="control-row">
              <label>Learning Rate: {learningRate.toFixed(3)}</label>
              <input type="range" min="0.001" max="0.1" step="0.001" bind:value={learningRate} on:change={() => emergentSetLearningRate(learningRate)} />
            </div>

            <div class="control-row">
              <label>Exploration: {explorationRate.toFixed(2)}</label>
              <input type="range" min="0" max="0.5" step="0.01" bind:value={explorationRate} on:change={() => emergentSetExplorationRate(explorationRate)} />
            </div>
          </section>

          <section class="actions-section">
            <h2>Actions</h2>
            <div class="action-buttons">
              <button
                class="train-btn"
                on:click={handleTrain}
                disabled={!readiness?.ready || isTraining}
              >
                {isTraining ? 'Training...' : 'Train LoRA Adapter'}
              </button>
              <button on:click={handleClearCandidates}>Clear Candidates</button>
              <button on:click={refreshStatus}>Refresh Status</button>
            </div>

            {#if !readiness?.ready}
              <p class="hint">Need {readiness?.batch_size || 8} candidates to train. Currently have {readiness?.candidates_available || 0}.</p>
            {/if}
          </section>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .emergent-mind {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: #08080c;
  }

  .header {
    padding: 20px 24px 0;
    text-align: center;
  }

  .header h1 {
    margin: 0;
    font-size: 24px;
    color: #fff;
  }

  .subtitle {
    margin: 4px 0 0;
    color: #666;
    font-size: 14px;
  }

  /* Tabs */
  .tabs {
    display: flex;
    gap: 4px;
    padding: 16px 24px;
    border-bottom: 1px solid #1a1a24;
  }

  .tab {
    flex: 1;
    padding: 12px 16px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    color: #888;
    font-size: 13px;
    cursor: pointer;
    transition: all 0.2s;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .tab:hover {
    background: #1a1a24;
    color: #ccc;
  }

  .tab.active {
    background: rgba(74, 153, 153, 0.15);
    border-color: #4a9;
    color: #4a9;
  }

  .tab-icon {
    font-size: 16px;
  }

  .loading {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #666;
  }

  .tab-content {
    flex: 1;
    overflow-y: auto;
    padding: 24px;
  }

  section {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 20px;
    margin-bottom: 20px;
  }

  section h2 {
    margin: 0 0 16px;
    font-size: 16px;
    color: #4a9;
  }

  /* Guide Tab */
  .process-steps {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .step {
    display: flex;
    gap: 16px;
    padding: 16px;
    background: #1a1a24;
    border-radius: 8px;
    border-left: 3px solid #333;
  }

  .step.done {
    border-left-color: #4a9;
  }

  .step-num {
    width: 32px;
    height: 32px;
    background: #333;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: bold;
    color: #888;
    flex-shrink: 0;
  }

  .step.done .step-num {
    background: #4a9;
    color: #fff;
  }

  .step-content h3 {
    margin: 0 0 4px;
    font-size: 14px;
    color: #fff;
  }

  .step-content p {
    margin: 0;
    font-size: 12px;
    color: #666;
  }

  .step-status {
    display: inline-block;
    margin-top: 8px;
    font-size: 12px;
    color: #888;
  }

  .step-status.done {
    color: #4a9;
  }

  .step-status.pending {
    color: #666;
  }

  .step-btn {
    margin-top: 8px;
    padding: 6px 12px;
    background: transparent;
    border: 1px solid #4a9;
    border-radius: 4px;
    color: #4a9;
    font-size: 12px;
    cursor: pointer;
  }

  .step-btn:hover {
    background: rgba(74, 153, 153, 0.1);
  }

  .step-btn.primary {
    background: #4a9;
    color: #fff;
  }

  .step-btn.danger {
    border-color: #f44;
    color: #f44;
  }

  /* Flow Diagram */
  .flow-diagram {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    flex-wrap: wrap;
    padding: 16px;
  }

  .flow-box {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 12px 16px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
  }

  .flow-box.highlight {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .flow-icon {
    font-size: 20px;
  }

  .flow-label {
    font-size: 11px;
    color: #888;
  }

  .flow-arrow {
    color: #4a9;
    font-size: 18px;
  }

  .emergence-comparison {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 32px;
    margin-top: 20px;
    padding-top: 20px;
    border-top: 1px solid #1a1a24;
  }

  .before, .after {
    text-align: center;
  }

  .before h4, .after h4 {
    margin: 0 0 8px;
    font-size: 12px;
    color: #888;
  }

  .before code, .after code {
    display: block;
    font-size: 11px;
    padding: 4px 8px;
    margin: 2px 0;
    border-radius: 4px;
  }

  .before code {
    background: rgba(255, 68, 68, 0.1);
    color: #f88;
  }

  .after code {
    background: rgba(74, 153, 153, 0.1);
    color: #4a9;
  }

  .arrow {
    color: #4a9;
    font-size: 20px;
  }

  /* Minds Tab */
  .selected-banner {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    background: rgba(74, 153, 153, 0.15);
    border: 1px solid #4a9;
    border-radius: 8px;
    margin-bottom: 20px;
  }

  .selected-icon {
    color: #4a9;
    font-size: 18px;
  }

  .selected-name {
    flex: 1;
    font-weight: bold;
    color: #fff;
  }

  .clear-btn {
    padding: 6px 12px;
    background: transparent;
    border: 1px solid #666;
    border-radius: 4px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
  }

  .start-btn {
    padding: 6px 16px;
    background: #4a9;
    border: none;
    border-radius: 4px;
    color: #fff;
    font-size: 12px;
    cursor: pointer;
  }

  .mind-group {
    margin-bottom: 24px;
  }

  .mind-group h3 {
    margin: 0 0 12px;
    font-size: 13px;
    color: #888;
    padding-bottom: 8px;
    border-bottom: 1px solid #1a1a24;
  }

  .minds-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 10px;
  }

  .mind-card {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.2s;
    text-align: left;
  }

  .mind-card:hover {
    border-color: #4a9;
  }

  .mind-card.selected {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.15);
  }

  .mind-avatar {
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: linear-gradient(135deg, #4a9, #3a8);
    display: flex;
    align-items: center;
    justify-content: center;
    color: #fff;
    font-weight: bold;
    font-size: 12px;
    flex-shrink: 0;
  }

  .mind-info {
    flex: 1;
    min-width: 0;
  }

  .mind-name {
    display: block;
    font-size: 12px;
    color: #fff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mind-era {
    display: block;
    font-size: 10px;
    color: #666;
  }

  .mind-style {
    display: block;
    font-size: 9px;
    color: #4a9;
    text-transform: capitalize;
  }

  .badge {
    font-size: 8px;
    padding: 2px 4px;
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
    border-radius: 3px;
  }

  /* Model Tab */
  .stats-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
  }

  .stat {
    background: rgba(74, 153, 153, 0.1);
    padding: 16px;
    border-radius: 8px;
    text-align: center;
  }

  .stat-value {
    display: block;
    font-size: 28px;
    font-weight: bold;
    color: #4a9;
    font-family: monospace;
  }

  .stat-label {
    display: block;
    font-size: 11px;
    color: #888;
    margin-top: 4px;
  }

  .empty {
    color: #666;
    font-style: italic;
    text-align: center;
    padding: 20px;
  }

  .concepts-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .concept-card {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 6px;
  }

  .concept-tokens {
    display: flex;
    gap: 4px;
  }

  .token {
    font-size: 11px;
    padding: 2px 6px;
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
    border-radius: 3px;
    font-family: monospace;
  }

  .concept-count {
    font-size: 10px;
    color: #666;
  }

  .more {
    text-align: center;
    color: #666;
    font-size: 12px;
    margin-top: 12px;
  }

  .dimensions-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .dimension-row {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .dim-id {
    width: 40px;
    font-size: 11px;
    color: #888;
    font-family: monospace;
  }

  .dim-bar {
    flex: 1;
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
  }

  .dim-fill {
    height: 100%;
    border-radius: 4px;
  }

  .dim-conf {
    width: 40px;
    font-size: 11px;
    color: #ccc;
    text-align: right;
  }

  .dim-da {
    width: 60px;
    font-size: 10px;
    color: #666;
  }

  .model-actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }

  .model-actions button {
    padding: 8px 16px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #ccc;
    font-size: 12px;
    cursor: pointer;
  }

  .model-actions button:hover {
    background: #2a2a34;
  }

  .model-actions button.danger {
    border-color: #f44;
    color: #f44;
  }

  /* Train Tab */
  .status-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
  }

  .status-card {
    background: #1a1a24;
    padding: 16px;
    border-radius: 8px;
    text-align: center;
    border: 1px solid #2a2a34;
  }

  .status-card.active {
    border-color: #4a9;
  }

  .status-icon {
    display: block;
    font-size: 20px;
    margin-bottom: 8px;
  }

  .status-label {
    display: block;
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .status-value {
    display: block;
    font-size: 14px;
    color: #ccc;
    margin-top: 4px;
  }

  .control-row {
    margin-bottom: 16px;
  }

  .control-row label {
    display: block;
    font-size: 13px;
    color: #ccc;
    margin-bottom: 8px;
  }

  .control-row input[type="range"] {
    width: 100%;
  }

  .hint {
    font-size: 11px;
    color: #666;
    margin-top: 4px;
  }

  .action-buttons {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }

  .action-buttons button {
    padding: 10px 20px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #ccc;
    font-size: 13px;
    cursor: pointer;
  }

  .train-btn {
    background: linear-gradient(135deg, #4a9, #3a8) !important;
    border: none !important;
    color: #fff !important;
    font-weight: bold;
  }

  .train-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  @media (max-width: 768px) {
    .stats-grid, .status-grid {
      grid-template-columns: repeat(2, 1fr);
    }

    .tabs {
      flex-wrap: wrap;
    }

    .tab {
      flex: 1 1 45%;
    }
  }
</style>
