<script>
  import { createEventDispatcher, onMount } from 'svelte';
  import {
    ttTrain, ttSteer, ttLoadAdapter, ttSaveSession, ttSetThreshold,
    ttGetTrainingConfig, ttSetTrainingConfig, ttSetAutoTrain, ttGetAutoTrain,
    ttGetDaConfig, ttSetDaConfig
  } from '../../lib/torchTunerApi.js';

  export let connected = false;
  export let turns = [];
  export let threshold = 0.10;
  export let kFactor = 1.5;

  const dispatch = createEventDispatcher();

  let training = false;
  let steering = false;
  let saving = false;
  let loadingAdapter = false;
  let adapterPath = '';
  let showLoadInput = false;
  let showConfig = false;
  let steerScale = 1.0;
  let resultMessage = null;
  let resultType = 'info'; // 'success' | 'error' | 'info'

  // Auto-train
  let autoTrain = false;
  let autoTrainThreshold = 5;
  let lastAutoTrainCount = 0;

  // Training config
  let config = {
    learning_rate: 1e-4, iterations: 100, batch_size: 4,
    lora_rank: 16, lora_alpha: 32.0, lora_dropout: 0.0,
    lora_layers: 16, max_seq_length: 2048, weight_decay: 0.9
  };

  onMount(async () => {
    try {
      config = await ttGetTrainingConfig();
      const [enabled, thresh] = await ttGetAutoTrain();
      autoTrain = enabled;
      autoTrainThreshold = thresh;
    } catch {}
  });

  function showResult(msg, type = 'info') {
    resultMessage = msg;
    resultType = type;
    setTimeout(() => { resultMessage = null; }, 8000);
  }

  $: highCount = turns.filter(t => (t.da_z ?? 0) > kFactor).length;
  $: bestZ = turns.length > 0 ? Math.max(...turns.map(t => t.da_z ?? 0)) : 0;
  $: trainBlocker = !connected
    ? 'Not connected to server'
    : turns.length === 0
    ? 'No turns yet — ask some questions first'
    : turns.length < 3
    ? `Need at least 3 turns for baseline (have ${turns.length})`
    : highCount === 0
    ? `0 turns above ${kFactor.toFixed(1)}σ. Best z-score: ${bestZ.toFixed(1)}σ. Try lowering sensitivity or asking deeper questions.`
    : null;

  async function handleTrain() {
    training = true;
    try {
      const result = await ttTrain();
      if (result.success) {
        showResult(
          `Training complete! Adapter: ${result.adapter_path || 'unknown'}, ` +
          `Perplexity: ${(result.before_perplexity || 0).toFixed(2)} -> ${(result.after_perplexity || 0).toFixed(2)}, ` +
          `Loss: ${(result.final_train_loss || 0).toFixed(4)}, Time: ${(result.training_time_seconds || 0).toFixed(1)}s`,
          'success'
        );
        dispatch('trained', result);
      } else {
        showResult(result.error || 'Training failed', 'error');
      }
    } catch (e) {
      showResult(e.toString(), 'error');
    } finally {
      training = false;
    }
  }

  async function handleSteer() {
    steering = true;
    try {
      const result = await ttSteer(true, steerScale);
      if (result.success) {
        const msg = result.applied
          ? `Steering active at scale ${result.scale}. Vector: ${result.vector_path}`
          : `Vector extracted: ${result.vector_path}`;
        showResult(msg, 'success');
      } else {
        showResult(result.error || 'Steering failed', 'error');
      }
    } catch (e) {
      showResult(e.toString(), 'error');
    } finally {
      steering = false;
    }
  }

  async function handleLoad() {
    if (!adapterPath.trim()) return;
    loadingAdapter = true;
    try {
      const result = await ttLoadAdapter(adapterPath.trim());
      if (result.success) {
        showResult(`Adapter loaded: rank=${result.rank}, layers=${result.num_layers}`, 'success');
      } else {
        showResult(result.error || 'Load failed', 'error');
      }
    } catch (e) {
      showResult(e.toString(), 'error');
    } finally {
      loadingAdapter = false;
      showLoadInput = false;
      adapterPath = '';
    }
  }

  async function handleSave() {
    saving = true;
    try {
      const filename = await ttSaveSession();
      showResult(`Saved to ${filename}`, 'success');
    } catch (e) {
      showResult(e.toString(), 'error');
    } finally {
      saving = false;
    }
  }

  async function handleThresholdChange(e) {
    const val = parseFloat(e.target.value);
    threshold = val;
    try {
      await ttSetThreshold(val);
      dispatch('thresholdChanged', val);
    } catch (err) {
      console.warn('Failed to set threshold:', err);
    }
  }

  async function handleKFactorChange(e) {
    const val = parseFloat(e.target.value);
    kFactor = val;
    try {
      await ttSetDaConfig({ k_factor: val, min_turns: 3 });
      dispatch('kFactorChanged', val);
    } catch (err) {
      console.warn('Failed to set k-factor:', err);
    }
  }

  async function toggleAutoTrain() {
    autoTrain = !autoTrain;
    try {
      await ttSetAutoTrain(autoTrain, autoTrainThreshold);
    } catch (e) {
      console.warn('Failed to set auto-train:', e);
    }
  }

  async function updateAutoTrainThreshold(e) {
    autoTrainThreshold = parseInt(e.target.value) || 5;
    if (autoTrain) {
      try { await ttSetAutoTrain(autoTrain, autoTrainThreshold); } catch {}
    }
  }

  async function saveConfig() {
    try {
      await ttSetTrainingConfig(config);
      showResult('Training config saved', 'success');
    } catch (e) {
      showResult(e.toString(), 'error');
    }
  }

  // Auto-train: trigger when highCount reaches threshold
  $: if (autoTrain && connected && !training && highCount >= autoTrainThreshold && highCount > lastAutoTrainCount) {
    lastAutoTrainCount = highCount;
    handleTrain();
  }
</script>

<div class="action-bar">
  <!-- Primary row: Train is the main action, everything else is secondary -->
  <div class="primary-row">
    <button
      class="train-btn"
      on:click={handleTrain}
      disabled={!connected || training || highCount === 0}
      title={trainBlocker || `Train from ${highCount} high-quality turns`}
    >
      {training ? 'Training...' : `Train (${highCount})`}
    </button>

    <div class="threshold-group">
      <!-- svelte-ignore a11y-label-has-associated-control -->
      <label>Sensitivity: {kFactor.toFixed(1)}σ</label>
      <input type="range" min="0.5" max="3.0" step="0.1" value={kFactor} on:change={handleKFactorChange} />
      {#if bestZ > 0}
        <span class="best-da">best: {bestZ.toFixed(1)}σ</span>
      {/if}
    </div>

    <div class="secondary-actions">
      <button class="sec-btn" on:click={handleSteer} disabled={!connected || steering || highCount === 0} title="Extract steering vector">
        {steering ? '...' : 'Steer'}
      </button>
      <button class="sec-btn" on:click={handleSave} disabled={!connected || saving || turns.length === 0}>
        {saving ? '...' : 'Save'}
      </button>
      <button class="sec-btn sessions" on:click={() => dispatch('openSessions')}>Sessions</button>
      {#if showLoadInput}
        <input
          type="text"
          class="adapter-input"
          bind:value={adapterPath}
          placeholder="adapters/socratic_..."
          on:keydown={(e) => e.key === 'Enter' && handleLoad()}
        />
        <button class="sec-btn" on:click={handleLoad} disabled={loadingAdapter || !adapterPath.trim()}>Go</button>
        <button class="sec-btn" on:click={() => { showLoadInput = false; adapterPath = ''; }}>X</button>
      {:else}
        <button class="sec-btn" on:click={() => showLoadInput = true} disabled={!connected}>Load</button>
      {/if}
      <button class="sec-btn config" on:click={() => showConfig = !showConfig}>{showConfig ? 'Hide' : 'Config'}</button>
    </div>
  </div>

  {#if showConfig}
    <div class="config-panel">
      <div class="config-grid">
        <label>LR<input type="number" bind:value={config.learning_rate} step="0.00001" min="0" /></label>
        <label>Iters<input type="number" bind:value={config.iterations} step="10" min="1" /></label>
        <label>Batch<input type="number" bind:value={config.batch_size} step="1" min="1" /></label>
        <label>Rank<input type="number" bind:value={config.lora_rank} step="4" min="4" /></label>
        <label>Alpha<input type="number" bind:value={config.lora_alpha} step="1" min="1" /></label>
        <label>Dropout<input type="number" bind:value={config.lora_dropout} step="0.01" min="0" max="1" /></label>
        <label>Layers<input type="number" bind:value={config.lora_layers} step="1" min="1" /></label>
        <label>Seq Len<input type="number" bind:value={config.max_seq_length} step="256" min="256" /></label>
        <label>W Decay<input type="number" bind:value={config.weight_decay} step="0.01" min="0" /></label>
      </div>
      <div class="config-footer">
        <label class="auto-toggle">
          <input type="checkbox" checked={autoTrain} on:change={toggleAutoTrain} />
          Auto-train after
        </label>
        <input type="number" class="auto-input" value={autoTrainThreshold} on:change={updateAutoTrainThreshold} min="1" max="50" />
        <span class="auto-label">turns</span>
        <button class="sec-btn save-config" on:click={saveConfig}>Save Config</button>
      </div>
    </div>
  {/if}

  {#if resultMessage}
    <div class="result {resultType}">{resultMessage}</div>
  {/if}
</div>

<style>
  .action-bar {
    padding: 8px 16px;
    border-top: 1px solid var(--border-primary);
    background: var(--bg-secondary);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  /* ── Primary row: Train + threshold + secondary actions ── */
  .primary-row {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .train-btn {
    padding: 7px 18px;
    border: 1px solid #4ade80;
    border-radius: 5px;
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
    background: rgba(74, 222, 128, 0.1);
    color: #4ade80;
    transition: all 0.15s;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .train-btn:hover:not(:disabled) {
    background: rgba(74, 222, 128, 0.2);
  }

  .train-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
    border-color: var(--border-secondary);
    color: var(--text-disabled);
    background: none;
  }

  .threshold-group {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-muted);
    flex: 1;
    min-width: 0;
  }

  .threshold-group label {
    font-family: monospace;
    white-space: nowrap;
    font-size: 10px;
  }

  .threshold-group input[type="range"] {
    flex: 1;
    max-width: 120px;
    accent-color: var(--accent-primary);
  }

  .best-da {
    font-family: monospace;
    font-size: 9px;
    color: var(--text-disabled);
    white-space: nowrap;
  }

  .secondary-actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .sec-btn {
    padding: 4px 10px;
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    font-size: 10px;
    font-weight: 600;
    cursor: pointer;
    background: var(--bg-tertiary);
    color: var(--text-muted);
    transition: all 0.15s;
  }

  .sec-btn:hover:not(:disabled) {
    background: var(--bg-elevated);
    color: var(--text-secondary);
  }

  .sec-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .sec-btn.sessions { color: #60a5fa; border-color: rgba(96, 165, 250, 0.3); }
  .sec-btn.config { color: #fbbf24; border-color: rgba(251, 191, 36, 0.3); }
  .sec-btn.save-config { color: #4ade80; border-color: rgba(74, 222, 128, 0.3); margin-left: auto; }

  .adapter-input {
    width: 160px;
    background: var(--bg-input);
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    color: var(--text-secondary);
    font-size: 10px;
    padding: 4px 8px;
  }

  /* ── Config panel ── */
  .config-panel {
    padding: 10px;
    border: 1px solid var(--border-secondary);
    border-radius: 6px;
    background: var(--bg-tertiary);
    animation: fadeIn 0.15s;
  }

  .config-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }

  .config-grid label {
    display: flex;
    flex-direction: column;
    font-size: 10px;
    color: var(--text-muted);
    font-weight: bold;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .config-grid input {
    margin-top: 2px;
    background: var(--bg-input);
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    color: var(--text-secondary);
    font-size: 11px;
    padding: 4px 6px;
    font-family: monospace;
  }

  .config-footer {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid var(--border-primary);
    font-size: 11px;
  }

  .auto-toggle {
    display: flex;
    align-items: center;
    gap: 4px;
    cursor: pointer;
    color: #fbbf24;
    font-weight: bold;
    font-size: 10px;
    white-space: nowrap;
  }

  .auto-toggle input[type="checkbox"] {
    accent-color: #fbbf24;
  }

  .auto-label {
    color: var(--text-disabled);
    font-size: 10px;
  }

  .auto-input {
    width: 36px;
    background: var(--bg-input);
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    color: var(--text-secondary);
    font-size: 10px;
    padding: 2px 4px;
    text-align: center;
  }

  /* ── Result feedback ── */
  .result {
    font-size: 11px;
    padding: 5px 10px;
    border-radius: 4px;
    border: 1px solid;
    animation: fadeIn 0.2s;
  }

  .result.success { border-color: #4ade80; color: #4ade80; background: rgba(74, 222, 128, 0.08); }
  .result.error { border-color: #f87171; color: #f87171; background: rgba(248, 113, 113, 0.08); }
  .result.info { border-color: var(--text-muted); color: var(--text-muted); background: rgba(255,255,255,0.03); }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(4px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>
