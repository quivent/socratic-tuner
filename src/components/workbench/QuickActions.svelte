<script>
  import { createEventDispatcher, onMount } from 'svelte';
  import {
    ttTrain, ttSteer, ttSetThreshold, ttSetAutoTrain, ttGetAutoTrain, ttSaveSession
  } from '../../lib/torchTunerApi.js';

  export let connected = false;
  export let turns = [];
  export let threshold = 0.6;
  export let status = null;

  const dispatch = createEventDispatcher();

  let training = false;
  let steering = false;
  let steerScale = 1.0;
  let autoTrain = false;
  let autoTrainThreshold = 5;
  let lastAutoTrainCount = 0;
  let resultMessage = null;
  let resultType = 'info';

  onMount(async () => {
    try {
      const [enabled, thresh] = await ttGetAutoTrain();
      autoTrain = enabled;
      autoTrainThreshold = thresh;
    } catch {}
  });

  function showResult(msg, type = 'info') {
    resultMessage = msg;
    resultType = type;
    setTimeout(() => { resultMessage = null; }, 6000);
  }

  // Use server-side counts (survives reconnect), fall back to local turns
  $: highCount = status?.high_count ?? turns.filter(t => t.da >= threshold).length;
  $: turnCount = status?.turn_count ?? turns.length;
  $: readyToTrain = connected && !training && highCount > 0;
  $: readyToSteer = connected && !steering && highCount > 0;
  $: trainBlocker = !connected
    ? 'Not connected'
    : turnCount === 0
    ? 'No turns yet'
    : highCount === 0
    ? `0/${turnCount} turns above ${threshold.toFixed(2)}`
    : null;

  async function handleTrain() {
    training = true;
    try {
      const result = await ttTrain();
      if (result.success) {
        const improv = result.improvement ? ` (${result.improvement > 0 ? '+' : ''}${result.improvement.toFixed(1)}%)` : '';
        showResult(
          `Trained! Loss: ${(result.final_train_loss || 0).toFixed(4)}, ` +
          `PPL: ${(result.before_perplexity || 0).toFixed(2)} -> ${(result.after_perplexity || 0).toFixed(2)}${improv}`,
          'success'
        );
        dispatch('trained', result);
      } else {
        showResult(result.error || 'Training failed', 'error');
      }
    } catch (e) { showResult(e.toString(), 'error'); }
    finally { training = false; }
  }

  async function handleSteer() {
    steering = true;
    try {
      const result = await ttSteer(true, steerScale);
      if (result.success) {
        showResult(result.applied
          ? `Steering active — scale ${result.scale}, ${result.num_layers || '?'} layers`
          : `Vector extracted to ${result.vector_path}`, 'success');
      } else {
        showResult(result.error || 'Steering failed', 'error');
      }
    } catch (e) { showResult(e.toString(), 'error'); }
    finally { steering = false; }
  }

  async function handleThresholdChange(e) {
    threshold = parseFloat(e.target.value);
    try { await ttSetThreshold(threshold); } catch {}
    dispatch('thresholdChanged', threshold);
  }

  async function toggleAutoTrain() {
    autoTrain = !autoTrain;
    try { await ttSetAutoTrain(autoTrain, autoTrainThreshold); } catch {}
  }

  async function updateAutoTrainThreshold(e) {
    autoTrainThreshold = parseInt(e.target.value) || 5;
    if (autoTrain) {
      try { await ttSetAutoTrain(autoTrain, autoTrainThreshold); } catch {}
    }
  }

  // Auto-train trigger
  $: if (autoTrain && connected && !training && highCount >= autoTrainThreshold && highCount > lastAutoTrainCount) {
    lastAutoTrainCount = highCount;
    handleTrain();
  }
</script>

<div class="quick-actions">
  <div class="action-row">
    <button
      class="action-btn train"
      on:click={handleTrain}
      disabled={!readyToTrain}
      title={trainBlocker || `Train from ${highCount} high-quality turns`}
    >
      {training ? 'Training...' : `Train (${highCount})`}
    </button>

    <div class="steer-group">
      <button
        class="action-btn steer"
        on:click={handleSteer}
        disabled={!readyToSteer}
      >
        {steering ? 'Steering...' : 'Steer'}
      </button>
      <input
        type="number"
        class="scale-input"
        bind:value={steerScale}
        min="0.1" max="5" step="0.1"
        title="Steering scale"
      />
    </div>
  </div>

  <div class="threshold-row">
    <!-- svelte-ignore a11y-label-has-associated-control -->
    <label>Threshold: <strong>{threshold.toFixed(2)}</strong></label>
    <input type="range" min="0" max="1" step="0.05" value={threshold} on:change={handleThresholdChange} />
  </div>

  <div class="auto-row">
    <label class="auto-toggle">
      <input type="checkbox" checked={autoTrain} on:change={toggleAutoTrain} />
      Auto-train
    </label>
    {#if autoTrain}
      <span class="auto-detail">
        after
        <input type="number" class="inline-num" value={autoTrainThreshold}
          on:change={updateAutoTrainThreshold} min="1" max="50" />
        high-DA turns
      </span>
    {/if}
  </div>

  {#if trainBlocker && !training}
    <div class="blocker">{trainBlocker}</div>
  {/if}

  {#if resultMessage}
    <div class="result {resultType}">{resultMessage}</div>
  {/if}
</div>

<style>
  .quick-actions {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .action-row {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .action-btn {
    padding: 6px 14px; border: 1px solid; border-radius: 5px;
    font-size: 12px; font-weight: bold; cursor: pointer;
    background: transparent; transition: all 0.15s;
  }
  .action-btn:hover:not(:disabled) { filter: brightness(1.2); }
  .action-btn:disabled { opacity: 0.35; cursor: not-allowed; }
  .action-btn.train { border-color: #f87171; color: #f87171; }
  .action-btn.steer { border-color: #c084fc; color: #c084fc; }

  .steer-group { display: flex; align-items: center; gap: 4px; }
  .scale-input {
    width: 48px; background: var(--bg-input);
    border: 1px solid var(--border-secondary); border-radius: 4px;
    color: var(--text-secondary); font-size: 11px;
    padding: 5px 4px; text-align: center;
  }

  .threshold-row {
    display: flex; align-items: center; gap: 8px;
  }
  .threshold-row label {
    font-size: 11px; color: var(--text-muted); white-space: nowrap;
    font-family: monospace;
  }
  .threshold-row label strong { color: var(--text-primary); }
  .threshold-row input[type="range"] {
    flex: 1; accent-color: var(--accent-primary);
  }

  .auto-row {
    display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
  }
  .auto-toggle {
    display: flex; align-items: center; gap: 4px; cursor: pointer;
    font-size: 11px; font-weight: bold; color: #fbbf24;
  }
  .auto-toggle input { accent-color: #fbbf24; }
  .auto-detail {
    font-size: 11px; color: var(--text-disabled);
    display: flex; align-items: center; gap: 4px;
  }
  .inline-num {
    width: 40px; padding: 2px 4px;
    border: 1px solid var(--border-secondary); border-radius: 4px;
    background: var(--bg-input); color: var(--text-primary);
    font-size: 11px; text-align: center; font-family: monospace;
  }

  .blocker {
    font-size: 10px; color: #fbbf24; padding: 4px 8px;
    background: rgba(251, 191, 36, 0.06);
    border: 1px solid rgba(251, 191, 36, 0.2);
    border-radius: 4px; font-family: monospace;
  }

  .result {
    font-size: 10px; padding: 4px 8px; border-radius: 4px;
    border: 1px solid; animation: fadeIn 0.2s;
  }
  .result.success { border-color: #4ade80; color: #4ade80; background: rgba(74,222,128,0.08); }
  .result.error { border-color: #f87171; color: #f87171; background: rgba(248,113,113,0.08); }
  .result.info { border-color: var(--text-muted); color: var(--text-muted); }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(4px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>
