<script>
  /**
   * Emergent Identity Model Viewer
   *
   * Displays the state of the emergent identity model:
   * - Emerged concepts with their tokens
   * - Emerged dimensions with confidence
   * - Model statistics
   * - Manual training interface
   */

  import { onMount, onDestroy } from 'svelte';
  import {
    emergentStats,
    emergentListConcepts,
    emergentListDimensions,
    emergentTurnRated,
    emergentSave,
    emergentReplay,
    emergentReset,
    emergentPrune,
    emergentOrthogonalize,
    emergentSetLearningRate,
    emergentSetExplorationRate,
    emergentNewSession,
    emergentSessionId,
    emergentListSessions,
    // Training loop
    trainingLoopStatus,
    trainingLoopReadiness,
    trainingLoopTrainLora,
    trainingLoopApplySteering,
    trainingLoopRemoveSteering,
    trainingLoopSetThreshold,
    trainingLoopClear,
    // Inference
    getInferenceStatus
  } from '../lib/api.js';

  // State
  let stats = null;
  let concepts = [];
  let dimensions = [];
  let sessions = [];
  let currentSession = '';
  let loading = true;
  let error = null;

  // Training interface
  let testPrompt = '';
  let lastRating = 3;
  let lastSteering = null;

  // Settings
  let learningRate = 0.01;
  let explorationRate = 0.1;

  // Training loop state
  let trainingStatus = null;
  let readiness = null;
  let serverStatus = null;
  let weightFloor = 0.05;
  let isTraining = false;
  let steeringApplied = false;

  // Polling interval
  let pollInterval;

  onMount(async () => {
    await refreshAll();
    // Poll every 5 seconds for updates
    pollInterval = setInterval(async () => {
      await refreshStats();
      await refreshTrainingStatus();
    }, 5000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });

  async function refreshAll() {
    loading = true;
    error = null;
    try {
      await Promise.all([
        refreshStats(),
        refreshConcepts(),
        refreshDimensions(),
        refreshSessions(),
        refreshTrainingStatus(),
        refreshServerStatus()
      ]);
    } catch (e) {
      error = e.message || 'Failed to load model data';
    }
    loading = false;
  }

  async function refreshTrainingStatus() {
    try {
      trainingStatus = await trainingLoopStatus();
      readiness = await trainingLoopReadiness();
    } catch (e) {
      console.error('Failed to get training status:', e);
    }
  }

  async function refreshServerStatus() {
    try {
      serverStatus = await getInferenceStatus();
    } catch (e) {
      console.error('Failed to get server status:', e);
    }
  }

  async function refreshStats() {
    try {
      stats = await emergentStats();
    } catch (e) {
      console.error('Failed to get stats:', e);
    }
  }

  async function refreshConcepts() {
    try {
      concepts = await emergentListConcepts();
      concepts.sort((a, b) => b.occurrence_count - a.occurrence_count);
    } catch (e) {
      console.error('Failed to get concepts:', e);
    }
  }

  async function refreshDimensions() {
    try {
      dimensions = await emergentListDimensions();
      dimensions.sort((a, b) => b.confidence - a.confidence);
    } catch (e) {
      console.error('Failed to get dimensions:', e);
    }
  }

  async function refreshSessions() {
    try {
      sessions = await emergentListSessions();
      currentSession = await emergentSessionId();
    } catch (e) {
      console.error('Failed to get sessions:', e);
    }
  }

  async function handleTestPrompt() {
    if (!testPrompt.trim()) return;

    try {
      lastSteering = await emergentTurnRated(testPrompt, lastRating);
      await refreshAll();
    } catch (e) {
      error = e.message || 'Failed to process turn';
    }
  }

  async function handleSave() {
    try {
      await emergentSave();
      error = null;
    } catch (e) {
      error = e.message || 'Failed to save model';
    }
  }

  async function handleReplay() {
    if (!confirm('Replay all turns through fresh model? This will reset learned weights.')) return;
    try {
      stats = await emergentReplay();
      await refreshAll();
    } catch (e) {
      error = e.message || 'Failed to replay';
    }
  }

  async function handleReset() {
    if (!confirm('Reset model to empty state? All learned concepts and dimensions will be lost.')) return;
    try {
      await emergentReset();
      await refreshAll();
    } catch (e) {
      error = e.message || 'Failed to reset';
    }
  }

  async function handlePrune() {
    try {
      const removed = await emergentPrune();
      await refreshDimensions();
      alert(`Pruned ${removed} low-utility dimensions`);
    } catch (e) {
      error = e.message || 'Failed to prune';
    }
  }

  async function handleOrthogonalize() {
    try {
      await emergentOrthogonalize();
      await refreshDimensions();
    } catch (e) {
      error = e.message || 'Failed to orthogonalize';
    }
  }

  async function handleLearningRateChange() {
    try {
      await emergentSetLearningRate(learningRate);
    } catch (e) {
      error = e.message || 'Failed to set learning rate';
    }
  }

  async function handleExplorationRateChange() {
    try {
      await emergentSetExplorationRate(explorationRate);
    } catch (e) {
      error = e.message || 'Failed to set exploration rate';
    }
  }

  async function handleNewSession() {
    const name = prompt('Session name (leave empty for auto-generated):');
    try {
      currentSession = await emergentNewSession(name || null);
      await refreshSessions();
    } catch (e) {
      error = e.message || 'Failed to create session';
    }
  }

  function getConfidenceColor(confidence) {
    const r = Math.round(255 * (1 - confidence));
    const g = Math.round(255 * confidence);
    return `rgb(${r}, ${g}, 100)`;
  }

  // Training loop handlers
  async function handleTrainLora() {
    if (!readiness?.ready) {
      error = 'Not enough training candidates. Need more high-DA discourse.';
      return;
    }

    const outputPath = `/tmp/emergent_adapter_${Date.now()}.safetensors`;
    isTraining = true;
    error = null;

    try {
      const result = await trainingLoopTrainLora(outputPath);
      alert(`Training complete!\nImprovement: ${(result.improvement * 100).toFixed(1)}%\nAdapter saved to: ${result.adapter_path}`);
      await refreshTrainingStatus();
    } catch (e) {
      error = e.message || 'Training failed';
    }
    isTraining = false;
  }

  async function handleApplySteering() {
    if (!testPrompt.trim()) {
      error = 'Enter a prompt to generate steering vector';
      return;
    }

    try {
      const result = await trainingLoopApplySteering(testPrompt);
      if (result.applied) {
        steeringApplied = true;
        alert(result.message);
      } else {
        error = result.message;
      }
    } catch (e) {
      error = e.message || 'Failed to apply steering';
    }
  }

  async function handleRemoveSteering() {
    try {
      await trainingLoopRemoveSteering();
      steeringApplied = false;
    } catch (e) {
      error = e.message || 'Failed to remove steering';
    }
  }

  async function handleSetThreshold() {
    try {
      await trainingLoopSetThreshold(weightFloor);
      await refreshTrainingStatus();
    } catch (e) {
      error = e.message || 'Failed to set threshold';
    }
  }

  async function handleClearCandidates() {
    if (!confirm('Clear all training candidates? This cannot be undone.')) return;
    try {
      await trainingLoopClear();
      await refreshTrainingStatus();
    } catch (e) {
      error = e.message || 'Failed to clear candidates';
    }
  }
</script>

<div class="emergent-model">
  <header class="header">
    <h1>Emergent Identity Model</h1>
    <p class="subtitle">Concepts and dimensions emerge from Socratic discourse</p>
  </header>

  {#if error}
    <div class="error-banner">
      {error}
      <button on:click={() => error = null}>Dismiss</button>
    </div>
  {/if}

  {#if loading}
    <div class="loading">Loading model state...</div>
  {:else}
    <!-- Stats Overview -->
    <section class="stats-section">
      <h2>Model Statistics</h2>
      <div class="stats-grid">
        <div class="stat-card">
          <span class="stat-value">{stats?.concept_count || 0}</span>
          <span class="stat-label">Concepts</span>
        </div>
        <div class="stat-card">
          <span class="stat-value">{stats?.dimension_count || 0}</span>
          <span class="stat-label">Dimensions</span>
        </div>
        <div class="stat-card">
          <span class="stat-value">{stats?.connection_count || 0}</span>
          <span class="stat-label">Connections</span>
        </div>
        <div class="stat-card">
          <span class="stat-value">{stats?.interaction_count || 0}</span>
          <span class="stat-label">Interactions</span>
        </div>
        <div class="stat-card">
          <span class="stat-value">{stats?.turn_count || 0}</span>
          <span class="stat-label">Turns</span>
        </div>
        <div class="stat-card">
          <span class="stat-value">{stats?.steering_size || 64}</span>
          <span class="stat-label">Steering Size</span>
        </div>
      </div>
    </section>

    <!-- Server & Training Loop Status -->
    <section class="status-section">
      <h2>Closed-Loop Training Status</h2>
      <div class="status-grid">
        <div class="status-card" class:active={serverStatus?.server_status === 'running'}>
          <span class="status-icon">{serverStatus?.server_status === 'running' ? '🟢' : '🔴'}</span>
          <span class="status-label">MLX Server</span>
          <span class="status-value">{serverStatus?.server_status || 'unknown'}</span>
          {#if serverStatus?.loaded_model}
            <span class="status-detail">{serverStatus.loaded_model}</span>
          {/if}
        </div>

        <div class="status-card" class:active={trainingStatus?.loop_complete}>
          <span class="status-icon">{trainingStatus?.loop_complete ? '🔄' : '⏸️'}</span>
          <span class="status-label">Training Loop</span>
          <span class="status-value">{trainingStatus?.loop_complete ? 'Active' : 'Initializing'}</span>
          <span class="status-detail">{trainingStatus?.training_stats?.turns_processed || 0} turns processed</span>
        </div>

        <div class="status-card" class:active={readiness?.ready}>
          <span class="status-icon">{readiness?.ready ? '✅' : '⏳'}</span>
          <span class="status-label">Training Ready</span>
          <span class="status-value">{readiness?.candidates_available || 0} / {readiness?.batch_size || 8}</span>
          <span class="status-detail">{readiness?.message || 'Collecting candidates...'}</span>
        </div>

        <div class="status-card" class:active={steeringApplied}>
          <span class="status-icon">{steeringApplied ? '🎯' : '○'}</span>
          <span class="status-label">Steering</span>
          <span class="status-value">{steeringApplied ? 'Applied' : 'Not Applied'}</span>
        </div>
      </div>

      <div class="training-controls">
        <div class="threshold-control">
          <!-- svelte-ignore a11y-label-has-associated-control -->
          <label>Weight Floor: {weightFloor.toFixed(2)}</label>
          <input
            type="range"
            min="0.01"
            max="0.5"
            step="0.01"
            bind:value={weightFloor}
            on:change={handleSetThreshold}
          />
        </div>

        <div class="training-actions">
          <button
            class="train-btn"
            on:click={handleTrainLora}
            disabled={!readiness?.ready || isTraining}
          >
            {isTraining ? 'Training...' : 'Train LoRA Adapter'}
          </button>

          <button
            class="steering-btn"
            on:click={handleApplySteering}
            disabled={!testPrompt.trim() || steeringApplied}
          >
            Apply Steering
          </button>

          {#if steeringApplied}
            <button class="steering-btn remove" on:click={handleRemoveSteering}>
              Remove Steering
            </button>
          {/if}

          <button class="clear-btn" on:click={handleClearCandidates}>
            Clear Candidates
          </button>
        </div>
      </div>
    </section>

    <!-- Training Interface -->
    <section class="training-section">
      <h2>Manual Training</h2>
      <div class="training-form">
        <textarea
          bind:value={testPrompt}
          placeholder="Enter a prompt to train on..."
          rows="3"
        ></textarea>

        <div class="rating-row">
          <!-- svelte-ignore a11y-label-has-associated-control -->
          <label>Rating:</label>
          <div class="rating-buttons">
            {#each [1, 2, 3, 4, 5] as r}
              <button
                class="rating-btn"
                class:active={lastRating === r}
                on:click={() => lastRating = r}
              >
                {r}
              </button>
            {/each}
          </div>
          <span class="rating-label">
            {lastRating === 1 ? 'Poor' : lastRating === 2 ? 'Below Avg' : lastRating === 3 ? 'Average' : lastRating === 4 ? 'Good' : 'Excellent'}
          </span>
        </div>

        <button class="submit-btn" on:click={handleTestPrompt} disabled={!testPrompt.trim()}>
          Process Turn
        </button>

        {#if lastSteering}
          <div class="steering-result">
            <span class="label">Confidence:</span>
            <span class="value">{(lastSteering.confidence * 100).toFixed(1)}%</span>
            <span class="label">Active Concepts:</span>
            <span class="value">{lastSteering.active_concepts}</span>
            <span class="label">Active Dimensions:</span>
            <span class="value">{lastSteering.active_dimensions}</span>
          </div>
        {/if}
      </div>
    </section>

    <!-- Concepts -->
    <section class="concepts-section">
      <h2>Emerged Concepts ({concepts.length})</h2>
      {#if concepts.length === 0}
        <p class="empty-message">No concepts have emerged yet. Start training!</p>
      {:else}
        <div class="concepts-list">
          {#each concepts.slice(0, 50) as concept}
            <div class="concept-card">
              <div class="concept-tokens">
                {#each concept.tokens as token}
                  <span class="token">{token}</span>
                {/each}
              </div>
              <div class="concept-stats">
                <span class="occurrences">{concept.occurrence_count} uses</span>
                <span class="embedding-size">{concept.embedding_size} dims</span>
              </div>
            </div>
          {/each}
        </div>
        {#if concepts.length > 50}
          <p class="more-indicator">...and {concepts.length - 50} more</p>
        {/if}
      {/if}
    </section>

    <!-- Dimensions -->
    <section class="dimensions-section">
      <h2>Emerged Dimensions ({dimensions.length})</h2>
      {#if dimensions.length === 0}
        <p class="empty-message">No dimensions have emerged yet. More training needed!</p>
      {:else}
        <div class="dimensions-list">
          {#each dimensions as dim}
            <div class="dimension-card">
              <div class="dimension-header">
                <span class="dim-id">Dim #{dim.id}</span>
                <span class="confidence" style="color: {getConfidenceColor(dim.confidence)}">
                  {(dim.confidence * 100).toFixed(1)}% confident
                </span>
              </div>
              <div class="dimension-bar">
                <div class="bar-fill" style="width: {dim.confidence * 100}%; background: {getConfidenceColor(dim.confidence)}"></div>
              </div>
              <div class="dimension-stats">
                <span>Avg DA: {dim.average_da.toFixed(3)}</span>
                <span>Uses: {dim.usage_count}</span>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <!-- Settings & Actions -->
    <section class="settings-section">
      <h2>Settings & Actions</h2>

      <div class="settings-grid">
        <div class="setting">
          <!-- svelte-ignore a11y-label-has-associated-control -->
          <label>Learning Rate</label>
          <input
            type="range"
            min="0.001"
            max="0.1"
            step="0.001"
            bind:value={learningRate}
            on:change={handleLearningRateChange}
          />
          <span class="value">{learningRate.toFixed(3)}</span>
        </div>

        <div class="setting">
          <!-- svelte-ignore a11y-label-has-associated-control -->
          <label>Exploration Rate</label>
          <input
            type="range"
            min="0"
            max="0.5"
            step="0.01"
            bind:value={explorationRate}
            on:change={handleExplorationRateChange}
          />
          <span class="value">{explorationRate.toFixed(2)}</span>
        </div>
      </div>

      <div class="actions-row">
        <button class="action-btn save" on:click={handleSave}>Save Model</button>
        <button class="action-btn" on:click={handlePrune}>Prune Dimensions</button>
        <button class="action-btn" on:click={handleOrthogonalize}>Orthogonalize</button>
        <button class="action-btn warning" on:click={handleReplay}>Replay All</button>
        <button class="action-btn danger" on:click={handleReset}>Reset Model</button>
      </div>
    </section>

    <!-- Sessions -->
    <section class="sessions-section">
      <h2>Sessions</h2>
      <div class="current-session">
        <span class="label">Current:</span>
        <span class="session-id">{currentSession}</span>
        <button class="new-session-btn" on:click={handleNewSession}>New Session</button>
      </div>
      {#if sessions.length > 0}
        <div class="sessions-list">
          {#each sessions as session}
            <span class="session-tag" class:active={session === currentSession}>{session}</span>
          {/each}
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .emergent-model {
    padding: 24px;
    max-width: 1200px;
    margin: 0 auto;
  }

  .header {
    margin-bottom: 24px;
  }

  .header h1 {
    font-size: 24px;
    color: #fff;
    margin: 0 0 8px 0;
  }

  .subtitle {
    color: #666;
    font-size: 14px;
    margin: 0;
  }

  .error-banner {
    background: rgba(255, 68, 68, 0.1);
    border: 1px solid #f44;
    border-radius: 8px;
    padding: 12px 16px;
    margin-bottom: 16px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    color: #f88;
  }

  .error-banner button {
    background: none;
    border: 1px solid #f44;
    color: #f88;
    padding: 4px 12px;
    border-radius: 4px;
    cursor: pointer;
  }

  .loading {
    text-align: center;
    padding: 40px;
    color: #888;
  }

  section {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 20px;
    margin-bottom: 20px;
  }

  section h2 {
    font-size: 16px;
    color: #4a9;
    margin: 0 0 16px 0;
    padding-bottom: 8px;
    border-bottom: 1px solid #1a1a24;
  }

  /* Stats */
  .stats-grid {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 12px;
  }

  .stat-card {
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    text-align: center;
  }

  .stat-value {
    display: block;
    font-size: 24px;
    font-weight: bold;
    color: #4a9;
    font-family: monospace;
  }

  .stat-label {
    display: block;
    font-size: 11px;
    color: #666;
    text-transform: uppercase;
    margin-top: 4px;
  }

  /* Training */
  .training-form textarea {
    width: 100%;
    background: #08080c;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 12px;
    color: #ccc;
    font-size: 14px;
    resize: vertical;
    margin-bottom: 12px;
  }

  .rating-row {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }

  .rating-row label {
    color: #888;
    font-size: 14px;
  }

  .rating-buttons {
    display: flex;
    gap: 4px;
  }

  .rating-btn {
    width: 36px;
    height: 36px;
    border: 1px solid #333;
    border-radius: 6px;
    background: #1a1a24;
    color: #888;
    font-size: 14px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .rating-btn:hover {
    background: #2a2a34;
    color: #ccc;
  }

  .rating-btn.active {
    background: #4a9;
    border-color: #4a9;
    color: #fff;
  }

  .rating-label {
    color: #666;
    font-size: 12px;
  }

  .submit-btn {
    background: #4a9;
    border: none;
    border-radius: 8px;
    padding: 12px 24px;
    color: #fff;
    font-size: 14px;
    cursor: pointer;
    transition: background 0.2s;
  }

  .submit-btn:hover:not(:disabled) {
    background: #5ba;
  }

  .submit-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .steering-result {
    margin-top: 16px;
    padding: 12px;
    background: rgba(74, 153, 153, 0.1);
    border-radius: 8px;
    display: flex;
    gap: 16px;
    font-size: 13px;
  }

  .steering-result .label {
    color: #666;
  }

  .steering-result .value {
    color: #4a9;
    font-weight: bold;
  }

  /* Concepts */
  .empty-message {
    color: #666;
    font-style: italic;
    text-align: center;
    padding: 20px;
  }

  .concepts-list {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .concept-card {
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    padding: 10px 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .concept-tokens {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }

  .token {
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
    padding: 2px 8px;
    border-radius: 4px;
    font-size: 12px;
    font-family: monospace;
  }

  .concept-stats {
    display: flex;
    gap: 12px;
    font-size: 10px;
    color: #666;
  }

  .more-indicator {
    color: #666;
    font-size: 12px;
    text-align: center;
    margin-top: 12px;
  }

  /* Dimensions */
  .dimensions-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 12px;
  }

  .dimension-card {
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    padding: 12px;
  }

  .dimension-header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 8px;
  }

  .dim-id {
    font-size: 12px;
    color: #888;
    font-family: monospace;
  }

  .confidence {
    font-size: 12px;
    font-weight: bold;
  }

  .dimension-bar {
    height: 4px;
    background: #2a2a34;
    border-radius: 2px;
    overflow: hidden;
    margin-bottom: 8px;
  }

  .bar-fill {
    height: 100%;
    border-radius: 2px;
    transition: width 0.3s;
  }

  .dimension-stats {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: #666;
  }

  /* Settings */
  .settings-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 20px;
    margin-bottom: 20px;
  }

  .setting {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .setting label {
    width: 120px;
    color: #888;
    font-size: 13px;
  }

  .setting input[type="range"] {
    flex: 1;
  }

  .setting .value {
    width: 60px;
    text-align: right;
    font-family: monospace;
    color: #4a9;
    font-size: 13px;
  }

  .actions-row {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }

  .action-btn {
    padding: 10px 20px;
    border: 1px solid #333;
    border-radius: 8px;
    background: #1a1a24;
    color: #ccc;
    font-size: 13px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .action-btn:hover {
    background: #2a2a34;
  }

  .action-btn.save {
    background: #4a9;
    border-color: #4a9;
    color: #fff;
  }

  .action-btn.save:hover {
    background: #5ba;
  }

  .action-btn.warning {
    border-color: #fa0;
    color: #fa0;
  }

  .action-btn.warning:hover {
    background: rgba(255, 160, 0, 0.1);
  }

  .action-btn.danger {
    border-color: #f44;
    color: #f44;
  }

  .action-btn.danger:hover {
    background: rgba(255, 68, 68, 0.1);
  }

  /* Sessions */
  .current-session {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
  }

  .current-session .label {
    color: #666;
    font-size: 13px;
  }

  .session-id {
    font-family: monospace;
    color: #4a9;
    font-size: 13px;
  }

  .new-session-btn {
    margin-left: auto;
    padding: 6px 12px;
    border: 1px solid #4a9;
    border-radius: 6px;
    background: none;
    color: #4a9;
    font-size: 12px;
    cursor: pointer;
  }

  .new-session-btn:hover {
    background: rgba(74, 153, 153, 0.1);
  }

  .sessions-list {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .session-tag {
    padding: 4px 10px;
    border-radius: 4px;
    background: #1a1a24;
    font-size: 11px;
    color: #666;
    font-family: monospace;
  }

  .session-tag.active {
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
  }

  /* Training Loop Status */
  .status-section {
    background: linear-gradient(135deg, #0d0d12 0%, #1a1a24 100%);
  }

  .status-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
    margin-bottom: 20px;
  }

  .status-card {
    background: #08080c;
    border: 1px solid #2a2a34;
    border-radius: 10px;
    padding: 16px;
    text-align: center;
    transition: all 0.3s;
  }

  .status-card.active {
    border-color: #4a9;
    box-shadow: 0 0 12px rgba(74, 153, 153, 0.2);
  }

  .status-icon {
    display: block;
    font-size: 24px;
    margin-bottom: 8px;
  }

  .status-label {
    display: block;
    font-size: 11px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .status-value {
    display: block;
    font-size: 16px;
    color: #ccc;
    font-weight: bold;
    margin: 4px 0;
  }

  .status-detail {
    display: block;
    font-size: 11px;
    color: #888;
  }

  .training-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    flex-wrap: wrap;
  }

  .threshold-control {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .threshold-control label {
    font-size: 13px;
    color: #888;
    white-space: nowrap;
  }

  .threshold-control input {
    width: 150px;
  }

  .training-actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }

  .train-btn {
    background: linear-gradient(135deg, #4a9 0%, #3a8 100%);
    border: none;
    border-radius: 8px;
    padding: 12px 24px;
    color: #fff;
    font-size: 14px;
    font-weight: bold;
    cursor: pointer;
    transition: all 0.2s;
  }

  .train-btn:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(74, 153, 153, 0.3);
  }

  .train-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
    transform: none;
  }

  .steering-btn {
    background: #1a1a24;
    border: 1px solid #4a9;
    border-radius: 8px;
    padding: 10px 20px;
    color: #4a9;
    font-size: 13px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .steering-btn:hover:not(:disabled) {
    background: rgba(74, 153, 153, 0.1);
  }

  .steering-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .steering-btn.remove {
    border-color: #f44;
    color: #f44;
  }

  .steering-btn.remove:hover {
    background: rgba(255, 68, 68, 0.1);
  }

  .clear-btn {
    background: none;
    border: 1px solid #666;
    border-radius: 8px;
    padding: 10px 16px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
  }

  .clear-btn:hover {
    border-color: #888;
    color: #ccc;
  }

  @media (max-width: 900px) {
    .stats-grid {
      grid-template-columns: repeat(3, 1fr);
    }

    .settings-grid {
      grid-template-columns: 1fr;
    }

    .status-grid {
      grid-template-columns: repeat(2, 1fr);
    }

    .training-controls {
      flex-direction: column;
      align-items: stretch;
    }
  }
</style>
