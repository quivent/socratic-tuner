<script>
  /**
   * Calibrated Benchmark Panel
   *
   * Ferrucci/Shannon honest measurement system.
   * Shows calibration status, records outcomes, displays metrics.
   */

  import { onMount, onDestroy } from 'svelte';
  import {
    calContractRecord,
    calContractStatus,
    calContractPredict,
    calContractRocAuc,
    calContractEce,
    calLearningStatus,
    calLearningCorrelation,
    calAllSummaries,
    calReadinessReport,
    calExport
  } from '../lib/api.js';

  // State
  let contractStatus = null;
  let learningStatus = null;
  let readinessReport = null;
  let contractRocAuc = null;
  let contractEce = null;
  let learningCorrelation = null;

  // Contract recording form
  let contractPrediction = 0.7;
  let contractWon = true;
  let contractContext = '';
  let recordingContract = false;

  // Prediction form
  let predictionScore = 0.5;
  let predictionResult = null;

  // Refresh interval
  let refreshInterval;

  onMount(async () => {
    await refresh();
    refreshInterval = setInterval(refresh, 10000); // Refresh every 10s
  });

  onDestroy(() => {
    if (refreshInterval) clearInterval(refreshInterval);
  });

  async function refresh() {
    try {
      [contractStatus, learningStatus, readinessReport] = await Promise.all([
        calContractStatus(),
        calLearningStatus(),
        calReadinessReport()
      ]);

      // Get additional metrics if calibrated
      if (contractStatus?.is_usable) {
        contractRocAuc = await calContractRocAuc();
        contractEce = await calContractEce();
      }

      if (learningStatus?.is_usable) {
        learningCorrelation = await calLearningCorrelation();
      }
    } catch (e) {
      console.error('Failed to refresh benchmark status:', e);
    }
  }

  async function recordContract() {
    if (recordingContract) return;
    recordingContract = true;

    try {
      await calContractRecord(contractPrediction, contractWon, contractContext);
      contractContext = '';
      await refresh();
    } catch (e) {
      console.error('Failed to record contract:', e);
    } finally {
      recordingContract = false;
    }
  }

  async function getPrediction() {
    try {
      predictionResult = await calContractPredict(predictionScore);
    } catch (e) {
      console.error('Failed to get prediction:', e);
    }
  }

  async function exportData() {
    try {
      const data = await calExport();
      // Create download
      const blob = new Blob([data], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'calibrated_benchmarks.json';
      a.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      console.error('Failed to export:', e);
    }
  }

  function getStatusColor(status) {
    if (!status) return '#666';
    if (status.is_usable) return '#4a9';
    if (status.status?.WeakSignal) return '#fa0';
    return '#f44';
  }

  function getStatusLabel(status) {
    if (!status) return 'Loading...';
    if (status.status?.Calibrated) return 'Calibrated';
    if (status.status?.WeakSignal) return 'Weak Signal';
    if (status.status?.Uncalibrated) {
      const { samples, samples_needed } = status.status.Uncalibrated;
      return `Uncalibrated (${samples}/${samples_needed})`;
    }
    return 'Unknown';
  }

  function formatNumber(n, decimals = 3) {
    if (n === null || n === undefined) return '—';
    return n.toFixed(decimals);
  }
</script>

<div class="benchmark-panel">
  <header>
    <h2>Calibrated Benchmarks</h2>
    <p class="subtitle">Ferrucci/Shannon honest measurement</p>
  </header>

  <!-- Readiness Report -->
  {#if readinessReport}
    <section class="readiness">
      <h3>Readiness</h3>
      <div class="status-row">
        <span class="indicator" style="background: {readinessReport.overall_usable ? '#4a9' : '#f44'}"></span>
        <span>{readinessReport.overall_usable ? 'At least one benchmark usable' : 'No benchmarks calibrated yet'}</span>
      </div>
      {#each readinessReport.messages as msg}
        <p class="message">{msg}</p>
      {/each}
    </section>
  {/if}

  <!-- Contract Benchmark (Binary) -->
  <section class="benchmark-card">
    <div class="card-header">
      <h3>Contracts</h3>
      <span class="status-badge" style="background: {getStatusColor(contractStatus)}">
        {getStatusLabel(contractStatus)}
      </span>
    </div>

    {#if contractStatus}
      <div class="metrics-grid">
        <div class="metric">
          <span class="label">Samples</span>
          <span class="value">{contractStatus.total_samples}</span>
        </div>
        <div class="metric">
          <span class="label">Mutual Info</span>
          <span class="value">{formatNumber(contractStatus.mutual_information)}</span>
        </div>
        <div class="metric">
          <span class="label">Brier Score</span>
          <span class="value">{formatNumber(contractStatus.brier_score)}</span>
        </div>
        <div class="metric">
          <span class="label">ECE</span>
          <span class="value">{formatNumber(contractStatus.expected_calibration_error)}</span>
        </div>
        {#if contractRocAuc !== null}
          <div class="metric">
            <span class="label">ROC-AUC</span>
            <span class="value">{formatNumber(contractRocAuc)}</span>
          </div>
        {/if}
      </div>

      <!-- Record Contract Form -->
      <div class="record-form">
        <h4>Record Outcome</h4>
        <div class="form-row">
          <label>
            Prediction
            <input type="range" min="0" max="1" step="0.05" bind:value={contractPrediction} />
            <span class="range-value">{(contractPrediction * 100).toFixed(0)}%</span>
          </label>
        </div>
        <div class="form-row">
          <label class="checkbox-label">
            <input type="checkbox" bind:checked={contractWon} />
            Won
          </label>
        </div>
        <div class="form-row">
          <input type="text" placeholder="Context (optional)" bind:value={contractContext} />
        </div>
        <button on:click={recordContract} disabled={recordingContract}>
          {recordingContract ? 'Recording...' : 'Record Outcome'}
        </button>
      </div>

      <!-- Get Prediction -->
      {#if contractStatus.is_usable}
        <div class="predict-form">
          <h4>Get Calibrated Prediction</h4>
          <div class="form-row">
            <label>
              Raw Score
              <input type="range" min="0" max="1" step="0.05" bind:value={predictionScore} />
              <span class="range-value">{(predictionScore * 100).toFixed(0)}%</span>
            </label>
          </div>
          <button on:click={getPrediction}>Predict</button>

          {#if predictionResult}
            <div class="prediction-result">
              {#if predictionResult.Prediction}
                <div class="result-value">
                  <span class="big">{(predictionResult.Prediction.calibrated_probability * 100).toFixed(1)}%</span>
                  <span class="label">Calibrated Probability</span>
                </div>
                <div class="result-details">
                  <span>Uncertainty: ±{(predictionResult.Prediction.uncertainty * 100).toFixed(1)}%</span>
                  <span>Samples at level: {predictionResult.Prediction.samples_at_level}</span>
                </div>
              {:else if predictionResult.CannotPredict}
                <div class="cannot-predict">
                  <span>{predictionResult.CannotPredict.reason}</span>
                </div>
              {/if}
            </div>
          {/if}
        </div>
      {/if}
    {/if}
  </section>

  <!-- Learning Benchmark (Delta) -->
  <section class="benchmark-card">
    <div class="card-header">
      <h3>Learning</h3>
      <span class="status-badge" style="background: {getStatusColor(learningStatus)}">
        {getStatusLabel(learningStatus)}
      </span>
    </div>

    {#if learningStatus}
      <div class="metrics-grid">
        <div class="metric">
          <span class="label">Samples</span>
          <span class="value">{learningStatus.total_samples}</span>
        </div>
        <div class="metric">
          <span class="label">Mutual Info</span>
          <span class="value">{formatNumber(learningStatus.mutual_information)}</span>
        </div>
        <div class="metric">
          <span class="label">Brier Score</span>
          <span class="value">{formatNumber(learningStatus.brier_score)}</span>
        </div>
        {#if learningCorrelation !== null}
          <div class="metric">
            <span class="label">Correlation</span>
            <span class="value">{formatNumber(learningCorrelation)}</span>
          </div>
        {/if}
      </div>

      <p class="help-text">
        Learning benchmark is populated automatically when training runs complete.
        DA signal aggregate is the prediction; perplexity improvement is the outcome.
      </p>
    {/if}
  </section>

  <!-- Actions -->
  <section class="actions">
    <button on:click={refresh}>Refresh</button>
    <button on:click={exportData}>Export Data</button>
  </section>
</div>

<style>
  .benchmark-panel {
    padding: 1rem;
    max-width: 800px;
  }

  header {
    margin-bottom: 1.5rem;
  }

  header h2 {
    margin: 0;
    font-size: 1.5rem;
  }

  .subtitle {
    color: #888;
    margin: 0.25rem 0 0 0;
    font-size: 0.9rem;
  }

  section {
    margin-bottom: 1.5rem;
  }

  h3 {
    margin: 0 0 0.5rem 0;
    font-size: 1.1rem;
  }

  h4 {
    margin: 1rem 0 0.5rem 0;
    font-size: 0.95rem;
    color: #aaa;
  }

  .readiness {
    background: #1a1a2e;
    padding: 1rem;
    border-radius: 8px;
    border-left: 3px solid #4a9;
  }

  .status-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .indicator {
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }

  .message {
    margin: 0.5rem 0 0 0;
    color: #888;
    font-size: 0.85rem;
  }

  .benchmark-card {
    background: #1a1a2e;
    padding: 1rem;
    border-radius: 8px;
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 1rem;
  }

  .status-badge {
    padding: 0.25rem 0.5rem;
    border-radius: 4px;
    font-size: 0.75rem;
    color: white;
  }

  .metrics-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
    gap: 1rem;
  }

  .metric {
    display: flex;
    flex-direction: column;
  }

  .metric .label {
    font-size: 0.75rem;
    color: #888;
    text-transform: uppercase;
  }

  .metric .value {
    font-size: 1.25rem;
    font-weight: 600;
    font-family: monospace;
  }

  .record-form, .predict-form {
    margin-top: 1rem;
    padding-top: 1rem;
    border-top: 1px solid #333;
  }

  .form-row {
    margin-bottom: 0.75rem;
  }

  .form-row label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .range-value {
    font-family: monospace;
    min-width: 3rem;
  }

  input[type="range"] {
    flex: 1;
  }

  input[type="text"] {
    width: 100%;
    padding: 0.5rem;
    background: #252540;
    border: 1px solid #333;
    border-radius: 4px;
    color: white;
  }

  .checkbox-label {
    cursor: pointer;
  }

  button {
    padding: 0.5rem 1rem;
    background: #4a9;
    border: none;
    border-radius: 4px;
    color: white;
    cursor: pointer;
    margin-right: 0.5rem;
  }

  button:hover {
    background: #5ba;
  }

  button:disabled {
    background: #333;
    cursor: not-allowed;
  }

  .prediction-result {
    margin-top: 1rem;
    padding: 1rem;
    background: #252540;
    border-radius: 4px;
  }

  .result-value {
    text-align: center;
  }

  .result-value .big {
    display: block;
    font-size: 2rem;
    font-weight: bold;
    color: #4a9;
  }

  .result-value .label {
    font-size: 0.85rem;
    color: #888;
  }

  .result-details {
    display: flex;
    justify-content: space-around;
    margin-top: 0.5rem;
    font-size: 0.85rem;
    color: #aaa;
  }

  .cannot-predict {
    color: #fa0;
    text-align: center;
  }

  .help-text {
    margin-top: 1rem;
    padding: 0.75rem;
    background: #252540;
    border-radius: 4px;
    font-size: 0.85rem;
    color: #888;
  }

  .actions {
    display: flex;
    gap: 0.5rem;
  }
</style>
