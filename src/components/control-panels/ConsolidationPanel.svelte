<script>
  /**
   * ConsolidationPanel - Memory consolidation controls
   *
   * Error Handling Convention:
   * - Background sync operations: try/catch with console.error (non-blocking)
   * - User actions (consolidation): try/catch with result.error for UI feedback
   */
  import { createEventDispatcher } from 'svelte';
  import { activeDiscourse, lastTrainingResult, trainingInProgress, activeAdapter } from '../../lib/stores.js';
  import { setConsolidationMode, triggerConsolidation, loadAdapter } from '../../lib/api.js';

  export let mode = 'signal_modulated';
  export let threshold = 0.5;
  export let gabaGateEnabled = true;

  const dispatch = createEventDispatcher();

  let isConsolidating = false;
  let result = null;
  let showTestPrompt = false;

  async function updateMode() {
    try {
      await setConsolidationMode(mode, threshold, gabaGateEnabled);
    } catch (e) {
      console.error('Failed to sync consolidation mode:', e);
    }
  }

  async function runConsolidation() {
    if (!$activeDiscourse?.id) {
      alert('No active discourse to consolidate');
      return;
    }

    isConsolidating = true;
    trainingInProgress.set(true);
    result = null;
    showTestPrompt = false;

    try {
      const adapterName = `discourse_${$activeDiscourse.id}_${Date.now()}`;
      result = await triggerConsolidation($activeDiscourse.id, adapterName);
      lastTrainingResult.set(result);

      // Auto-load the trained adapter on the MLX server
      if (result.adapter_path && !result.error) {
        try {
          const metadata = await loadAdapter(result.adapter_path);
          activeAdapter.set({
            path: result.adapter_path,
            name: adapterName,
            metadata,
          });
          showTestPrompt = true;
        } catch (e) {
          console.error('Adapter trained but failed to auto-load:', e);
        }
      }

      dispatch('consolidationComplete', { result });
    } catch (e) {
      result = { success: false, error: e.toString() };
    } finally {
      isConsolidating = false;
      trainingInProgress.set(false);
    }
  }

  function testInDiscourse() {
    dispatch('testAdapter');
  }
</script>

<section class="panel">
  <h3>
    <span class="icon">💾</span>
    Consolidation
  </h3>

  <div class="mode-select">
    <label for="consolidation-mode">Mode</label>
    <select id="consolidation-mode" bind:value={mode} on:change={updateMode}>
      <option value="signal_modulated">Signal-Modulated (Recommended)</option>
      <option value="da_weighted">DA-Weighted</option>
      <option value="uniform">Uniform</option>
      <option value="gaba_gated">GABA-Gated</option>
      <option value="zone_specific">Zone-Specific</option>
      <option value="three_phase">Three-Phase</option>
    </select>
  </div>

  <div class="threshold-control">
    <label for="da-threshold-consolidation">Weight Floor: {threshold.toFixed(2)}</label>
    <input id="da-threshold-consolidation" type="range" min="0" max="0.5" step="0.01" bind:value={threshold} on:change={updateMode} />
  </div>

  <label class="gaba-gate">
    <input type="checkbox" bind:checked={gabaGateEnabled} on:change={updateMode} />
    <span>GABA Gate (only consolidate during clarity)</span>
  </label>

  <div class="info">
    <p>
      {#if mode === 'signal_modulated'}
        Every turn contributes — DA, GABA, and NE modulate learning intensity
      {:else if mode === 'da_weighted'}
        Weights consolidation by dopamine signal (insight strength)
      {:else if mode === 'uniform'}
        All turns weighted equally
      {:else if mode === 'gaba_gated'}
        GABA softly inhibits consolidation (no hard gate)
      {:else if mode === 'zone_specific'}
        Different weights for different layer zones
      {:else}
        Encoding → Evaluation → Consolidation cycle
      {/if}
    </p>
  </div>

  <button class="consolidate-btn" on:click={runConsolidation} disabled={isConsolidating || !$activeDiscourse}>
    {#if isConsolidating}
      <span class="spinner"></span> Consolidating...
    {:else}
      <span class="btn-icon">⚡</span> Run Consolidation
    {/if}
  </button>

  {#if result}
    <div class="result" class:success={!result.error} class:error={result.error}>
      {#if result.error}
        <span class="result-icon">✗</span>
        <span>{result.error}</span>
      {:else}
        <span class="result-icon">✓</span>
        <div class="metrics">
          <div class="metric"><span class="label">Turns:</span> <span class="value">{result.turns_used}</span></div>
          <div class="metric"><span class="label">Before:</span> <span class="value">{result.before_perplexity?.toFixed(2)}</span></div>
          <div class="metric"><span class="label">After:</span> <span class="value">{result.after_perplexity?.toFixed(2)}</span></div>
          <div class="metric improvement" class:positive={result.improvement > 0}>
            <span class="label">Improvement:</span>
            <span class="value">{(result.improvement * 100).toFixed(1)}%</span>
          </div>
        </div>
      {/if}
    </div>
  {/if}

  {#if showTestPrompt}
    <div class="test-prompt">
      <p>Adapter loaded. The model has changed.</p>
      <button class="test-btn" on:click={testInDiscourse}>
        Test in Discourse
      </button>
    </div>
  {/if}
</section>

<style>
  .panel {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
  }

  .panel h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 16px;
    font-size: 14px;
    color: #fff;
  }

  .icon { font-size: 16px; }

  .mode-select { margin-bottom: 12px; }

  .mode-select label {
    display: block;
    font-size: 11px;
    color: #666;
    margin-bottom: 6px;
  }

  .mode-select select {
    width: 100%;
    padding: 8px 10px;
    background: #0a0a0f;
    border: 1px solid #333;
    border-radius: 4px;
    color: #ccc;
    font-size: 12px;
  }

  .threshold-control { margin-bottom: 12px; }

  .threshold-control label {
    display: block;
    font-size: 11px;
    color: #666;
    margin-bottom: 6px;
  }

  .threshold-control input[type="range"] {
    width: 100%;
    height: 4px;
    -webkit-appearance: none;
    appearance: none;
    background: #1a1a24;
    border-radius: 2px;
  }

  .threshold-control input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 14px;
    height: 14px;
    background: #4a9;
    border-radius: 50%;
    cursor: pointer;
  }

  .gaba-gate {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    color: #888;
    cursor: pointer;
    margin-bottom: 12px;
  }

  .gaba-gate input { accent-color: #4169E1; }

  .info {
    background: rgba(255, 255, 255, 0.02);
    border-radius: 4px;
    padding: 10px;
  }

  .info p {
    margin: 0;
    font-size: 11px;
    color: #666;
  }

  .consolidate-btn {
    width: 100%;
    padding: 10px;
    margin-top: 12px;
    background: linear-gradient(135deg, #9C27B0 0%, #7B1FA2 100%);
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
    font-weight: bold;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    transition: all 0.2s;
  }

  .consolidate-btn:hover:not(:disabled) {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(156, 39, 176, 0.3);
  }

  .consolidate-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .spinner {
    width: 14px;
    height: 14px;
    border: 2px solid rgba(255, 255, 255, 0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin { to { transform: rotate(360deg); } }

  .btn-icon { font-size: 14px; }

  .result {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 10px;
    padding: 10px;
    border-radius: 6px;
    font-size: 12px;
  }

  .result.success {
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid #4a9;
    color: #4a9;
  }

  .result.error {
    background: rgba(244, 68, 68, 0.1);
    border: 1px solid #f44;
    color: #f44;
  }

  .result-icon {
    font-size: 16px;
    font-weight: bold;
  }

  .metrics {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
  }

  .metric {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
  }

  .metric.improvement {
    margin-top: 4px;
    padding-top: 4px;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
  }

  .metric.improvement.positive { color: #32CD32; }

  .metric .label { color: #888; }

  .metric .value {
    font-family: monospace;
    font-weight: bold;
  }

  .test-prompt {
    margin-top: 12px;
    padding: 12px;
    background: rgba(74, 153, 153, 0.08);
    border: 1px solid rgba(74, 153, 153, 0.3);
    border-radius: 6px;
    text-align: center;
  }

  .test-prompt p {
    margin: 0 0 10px;
    font-size: 12px;
    color: #4a9;
  }

  .test-btn {
    width: 100%;
    padding: 10px;
    background: linear-gradient(135deg, #4a9 0%, #3a8 100%);
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
    font-weight: bold;
    cursor: pointer;
    transition: all 0.2s;
  }

  .test-btn:hover {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(74, 153, 153, 0.3);
  }
</style>
