<script>
  /**
   * ControlPanel - Central configuration and control interface
   *
   * Features:
   * - Neurotransmitter focus controls
   * - Speculative decoding configuration
   * - Active adapter selection
   * - Quick experiment launch
   * - Global settings
   */

  import { createEventDispatcher, onMount } from 'svelte';
  import { NEUROTRANSMITTERS, LEARNING_PHASES } from '../lib/neurotransmitters.js';
  import { MODELS, getZoneForLayer } from '../lib/models.js';
  import { FALSIFICATION_EXPERIMENTS, V7_EXPERIMENTS, getExperimentsForModel } from '../lib/experiments.js';
  import { activeExperiment, pythonStatus, activeDiscourse, lastTrainingResult, trainingInProgress } from '../lib/stores.js';
  import {
    getTrainingConfig, setNtWeights, setConsolidationMode, setLearningPhase,
    triggerConsolidation, isConsolidationRunning, listAdapters
  } from '../lib/api.js';
  import SteeringControls from './SteeringControls.svelte';
  import MemoryPanel from './MemoryPanel.svelte';

  const dispatch = createEventDispatcher();

  // State
  let selectedModel = '3B';

  // Neurotransmitter weights (0-1)
  let ntWeights = {
    dopamine: 1.0,
    gaba: 0.8,
    ne: 0.6,
    ach: 0.5,
    serotonin: 0.4,
    glutamate: 0.3
  };

  // Phase settings
  let activePhase = 'encoding';
  let autoPhaseTransition = true;

  // Consolidation settings
  let consolidationMode = 'da_weighted';
  let consolidationThreshold = 0.5;
  let gabaGateEnabled = true;

  // Adapter settings
  let activeAdapter = null;
  let adapters = [
    { id: 'base', name: 'Base (No Adapter)', path: null }
  ];

  // Consolidation state
  let isConsolidating = false;
  let consolidationResult = null;

  // Quick experiment access
  $: availableExperiments = getExperimentsForModel(selectedModel);
  $: priorityExperiments = Object.values(FALSIFICATION_EXPERIMENTS)
    .filter(e => e.models.includes(selectedModel))
    .sort((a, b) => a.priority - b.priority)
    .slice(0, 3);

  // Load initial config from backend
  onMount(async () => {
    try {
      const config = await getTrainingConfig();
      ntWeights = config.nt_weights;
      consolidationMode = config.consolidation_mode;
      consolidationThreshold = config.consolidation_threshold;
      gabaGateEnabled = config.gaba_gate_enabled;
      activePhase = config.learning_phase;
      autoPhaseTransition = config.auto_phase_transition;

      // Load saved adapters
      const savedAdapters = await listAdapters();
      adapters = [
        { id: 'base', name: 'Base (No Adapter)', path: null },
        ...savedAdapters.map(a => ({
          id: a.id,
          name: `${a.name} - ${a.turn_count} turns`,
          path: a.path
        }))
      ];
    } catch (e) {
      console.warn('Could not load training config:', e);
    }
  });

  async function updateNtWeight(nt, value) {
    ntWeights[nt] = value;
    dispatch('weightsChange', { weights: ntWeights });

    // Sync to backend
    try {
      await setNtWeights(ntWeights);
    } catch (e) {
      console.warn('Failed to sync NT weights:', e);
    }
  }

  async function setPhase(phase) {
    activePhase = phase;
    dispatch('phaseChange', { phase });

    // Sync to backend
    try {
      await setLearningPhase(phase, autoPhaseTransition);
    } catch (e) {
      console.warn('Failed to sync learning phase:', e);
    }
  }

  function selectAdapter(adapter) {
    activeAdapter = adapter;
    dispatch('adapterChange', { adapter });
  }

  function launchExperiment(experiment) {
    activeExperiment.set(experiment);
    dispatch('launchExperiment', { experiment });
  }

  async function applyPreset(preset) {
    switch (preset) {
      case 'insight_focus':
        ntWeights = { dopamine: 1.0, gaba: 0.3, ne: 0.7, ach: 0.5, serotonin: 0.2, glutamate: 0.4 };
        break;
      case 'consolidation_focus':
        ntWeights = { dopamine: 0.3, gaba: 1.0, ne: 0.4, serotonin: 0.8, ach: 0.3, glutamate: 0.2 };
        break;
      case 'learning_focus':
        ntWeights = { dopamine: 0.6, gaba: 0.5, ne: 0.5, ach: 1.0, serotonin: 0.5, glutamate: 0.7 };
        break;
      case 'balanced':
        ntWeights = { dopamine: 0.6, gaba: 0.6, ne: 0.6, ach: 0.6, serotonin: 0.6, glutamate: 0.6 };
        break;
    }
    dispatch('weightsChange', { weights: ntWeights });

    // Sync to backend
    try {
      await setNtWeights(ntWeights);
    } catch (e) {
      console.warn('Failed to sync NT weights:', e);
    }
  }

  async function updateConsolidationMode() {
    try {
      await setConsolidationMode(consolidationMode, consolidationThreshold, gabaGateEnabled);
    } catch (e) {
      console.warn('Failed to sync consolidation mode:', e);
    }
  }

  async function runConsolidation() {
    if (!$activeDiscourse?.id) {
      alert('No active discourse to consolidate');
      return;
    }

    isConsolidating = true;
    trainingInProgress.set(true);
    consolidationResult = null;

    try {
      const adapterName = `discourse_${$activeDiscourse.id}_${Date.now()}`;
      const result = await triggerConsolidation($activeDiscourse.id, adapterName);

      consolidationResult = result;
      lastTrainingResult.set(result);

      // Refresh adapters list
      const savedAdapters = await listAdapters();
      adapters = [
        { id: 'base', name: 'Base (No Adapter)', path: null },
        ...savedAdapters.map(a => ({
          id: a.id,
          name: `${a.name} - ${a.turn_count} turns`,
          path: a.path
        }))
      ];

    } catch (e) {
      consolidationResult = { success: false, error: e.toString() };
    } finally {
      isConsolidating = false;
      trainingInProgress.set(false);
    }
  }
</script>

<div class="control-panel">
  <!-- Header -->
  <header class="header">
    <h2>Control Panel</h2>
    <div class="status">
      <span class="status-dot" class:active={$pythonStatus === 'ready'}></span>
      <span class="status-text">{$pythonStatus}</span>
    </div>
  </header>

  <div class="panels-grid">
    <!-- Server Status Link -->
    <section class="panel server-link-panel">
      <h3>
        <span class="icon">🖥️</span>
        Server Status
      </h3>

      <div class="server-link-content">
        <div class="server-status-mini" class:active={$pythonStatus === 'ready'}>
          <span class="status-dot"></span>
          <span class="status-text">{$pythonStatus === 'ready' ? 'Server Running' : 'Server Offline'}</span>
        </div>
        <p class="server-link-desc">
          Model loading, memory management, and speculative decoding configuration are managed in the Server tab.
        </p>
        <button class="server-link-btn" on:click={() => dispatch('goToServer')}>
          Go to Server →
        </button>
      </div>
    </section>

    <!-- Neurotransmitter Focus -->
    <section class="panel nt-panel">
      <h3>
        <span class="icon">🧬</span>
        Neurotransmitter Focus
      </h3>

      <div class="preset-buttons">
        <button class="preset-btn" on:click={() => applyPreset('insight_focus')}>
          ⚡ Insight
        </button>
        <button class="preset-btn" on:click={() => applyPreset('consolidation_focus')}>
          🌊 Consolidate
        </button>
        <button class="preset-btn" on:click={() => applyPreset('learning_focus')}>
          🧠 Learning
        </button>
        <button class="preset-btn" on:click={() => applyPreset('balanced')}>
          ☯️ Balanced
        </button>
      </div>

      <div class="nt-sliders">
        {#each Object.entries(NEUROTRANSMITTERS) as [key, nt]}
          <div class="nt-slider">
            <div class="nt-header">
              <span class="nt-icon">{nt.icon}</span>
              <span class="nt-name" style="color: {nt.color}">{nt.name}</span>
              <span class="nt-value">{(ntWeights[key] * 100).toFixed(0)}%</span>
            </div>
            <input
              type="range"
              min="0"
              max="1"
              step="0.05"
              value={ntWeights[key]}
              on:input={(e) => updateNtWeight(key, parseFloat(e.target.value))}
              style="--nt-color: {nt.color}"
            />
            <div class="nt-desc">{nt.description}</div>
          </div>
        {/each}
      </div>
    </section>

    <!-- Learning Phase -->
    <section class="panel phase-panel">
      <h3>
        <span class="icon">📊</span>
        Learning Phase
      </h3>

      <div class="phase-selector">
        {#each Object.entries(LEARNING_PHASES) as [key, phase]}
          <button
            class="phase-btn"
            class:active={activePhase === key}
            style="--phase-color: {phase.color}"
            on:click={() => setPhase(key)}
          >
            <span class="phase-name">{phase.name}</span>
            <div class="phase-signals">
              {#each phase.dominant as sig}
                <span
                  class="signal-dot"
                  style="background: {NEUROTRANSMITTERS[sig]?.color}"
                  title={NEUROTRANSMITTERS[sig]?.name}
                ></span>
              {/each}
            </div>
          </button>
        {/each}
      </div>

      <div class="phase-detail" style="border-color: {LEARNING_PHASES[activePhase]?.color}">
        <h4 style="color: {LEARNING_PHASES[activePhase]?.color}">
          {LEARNING_PHASES[activePhase]?.name}
        </h4>
        <p>{LEARNING_PHASES[activePhase]?.description}</p>
        <div class="phase-signals-detail">
          <div class="signal-group">
            <span class="label">Dominant:</span>
            {#each LEARNING_PHASES[activePhase]?.dominant || [] as sig}
              <span class="signal-tag" style="background: {NEUROTRANSMITTERS[sig]?.bgColor}; color: {NEUROTRANSMITTERS[sig]?.color}">
                {NEUROTRANSMITTERS[sig]?.shortName}
              </span>
            {/each}
          </div>
          <div class="signal-group">
            <span class="label">Active:</span>
            {#each LEARNING_PHASES[activePhase]?.active || [] as sig}
              <span class="signal-tag" style="background: {NEUROTRANSMITTERS[sig]?.bgColor}; color: {NEUROTRANSMITTERS[sig]?.color}">
                {NEUROTRANSMITTERS[sig]?.shortName}
              </span>
            {/each}
          </div>
        </div>

        <label class="auto-transition">
          <input type="checkbox" bind:checked={autoPhaseTransition} />
          <span>Auto phase transition</span>
        </label>
      </div>
    </section>

    <!-- Consolidation Settings -->
    <section class="panel consolidation-panel">
      <h3>
        <span class="icon">💾</span>
        Consolidation
      </h3>

      <div class="consolidation-mode">
        <label>Mode</label>
        <select bind:value={consolidationMode} on:change={updateConsolidationMode}>
          <option value="da_weighted">DA-Weighted (Recommended)</option>
          <option value="uniform">Uniform</option>
          <option value="gaba_gated">GABA-Gated</option>
          <option value="zone_specific">Zone-Specific</option>
          <option value="three_phase">Three-Phase</option>
        </select>
      </div>

      <div class="threshold-control">
        <label>DA Threshold: {consolidationThreshold.toFixed(2)}</label>
        <input
          type="range"
          min="0"
          max="1"
          step="0.05"
          bind:value={consolidationThreshold}
          on:change={updateConsolidationMode}
        />
      </div>

      <label class="gaba-gate">
        <input type="checkbox" bind:checked={gabaGateEnabled} on:change={updateConsolidationMode} />
        <span>GABA Gate (only consolidate during clarity)</span>
      </label>

      <div class="consolidation-info">
        <p>
          {#if consolidationMode === 'da_weighted'}
            Weights consolidation by dopamine signal (insight strength)
          {:else if consolidationMode === 'uniform'}
            All turns weighted equally
          {:else if consolidationMode === 'gaba_gated'}
            Only consolidates when GABA exceeds threshold
          {:else if consolidationMode === 'zone_specific'}
            Different weights for different layer zones
          {:else}
            Encoding → Evaluation → Consolidation cycle
          {/if}
        </p>
      </div>

      <!-- Consolidation trigger button -->
      <button
        class="consolidate-btn"
        on:click={runConsolidation}
        disabled={isConsolidating || !$activeDiscourse}
      >
        {#if isConsolidating}
          <span class="spinner"></span> Consolidating...
        {:else}
          <span class="btn-icon">⚡</span> Run Consolidation
        {/if}
      </button>

      {#if consolidationResult}
        <div class="consolidation-result" class:success={!consolidationResult.error} class:error={consolidationResult.error}>
          {#if consolidationResult.error}
            <span class="result-icon">✗</span>
            <span class="result-title">{consolidationResult.error || 'Consolidation failed'}</span>
          {:else}
            <span class="result-icon">✓</span>
            <div class="result-info">
              <div class="metrics-display">
                <div class="metric-row">
                  <span class="metric-label">Turns Used:</span>
                  <span class="metric-value">{consolidationResult.turns_used}</span>
                </div>
                <div class="metric-row">
                  <span class="metric-label">Before Perplexity:</span>
                  <span class="metric-value">{consolidationResult.before_perplexity?.toFixed(2)}</span>
                </div>
                <div class="metric-row">
                  <span class="metric-label">After Perplexity:</span>
                  <span class="metric-value">{consolidationResult.after_perplexity?.toFixed(2)}</span>
                </div>
                <div class="metric-row improvement" class:positive={consolidationResult.improvement > 0}>
                  <span class="metric-label">Improvement:</span>
                  <span class="metric-value">{(consolidationResult.improvement * 100).toFixed(1)}%</span>
                </div>
              </div>
              {#if consolidationResult.parent_adapter}
                <div class="parent-info">
                  <small>Parent: {consolidationResult.parent_adapter}</small>
                </div>
              {/if}
            </div>
          {/if}
        </div>
      {/if}
    </section>

    <!-- Adapter Selection -->
    <section class="panel adapter-panel">
      <h3>
        <span class="icon">🔌</span>
        Active Adapter
      </h3>

      <div class="adapter-list">
        {#each adapters as adapter}
          <button
            class="adapter-btn"
            class:active={activeAdapter?.id === adapter.id}
            on:click={() => selectAdapter(adapter)}
          >
            <span class="adapter-name">{adapter.name}</span>
            {#if adapter.path}
              <span class="adapter-path">{adapter.path}</span>
            {:else}
              <span class="adapter-none">No LoRA</span>
            {/if}
          </button>
        {/each}
      </div>

      <button class="manage-adapters-btn" on:click={() => dispatch('openAdapters')}>
        Manage Adapters →
      </button>
    </section>

    <!-- Quick Experiments -->
    <section class="panel experiments-panel">
      <h3>
        <span class="icon">🧪</span>
        Priority Experiments
      </h3>

      <div class="quick-experiments">
        {#each priorityExperiments as exp}
          <div class="quick-exp">
            <div class="exp-header">
              <span class="exp-id">{exp.id}</span>
              <span class="exp-priority">P{exp.priority}</span>
            </div>
            <div class="exp-name">{exp.name}</div>
            <div class="exp-desc">{exp.description}</div>
            <button class="launch-btn" on:click={() => launchExperiment(exp)}>
              Launch
            </button>
          </div>
        {/each}
      </div>

      <button class="all-experiments-btn" on:click={() => dispatch('openExperiments')}>
        View All Experiments →
      </button>
    </section>

    <!-- Steering Controls -->
    <section class="panel steering-panel">
      <SteeringControls discourseId={$activeDiscourse?.id} />
    </section>

    <!-- Memory Panel -->
    <section class="panel memory-panel-container">
      <MemoryPanel currentPrompt="" />
    </section>
  </div>
</div>

<style>
  .control-panel {
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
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
    font-size: 18px;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .status-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #666;
  }

  .status-dot.active {
    background: #4a9;
    box-shadow: 0 0 8px #4a9;
  }

  .status-text {
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .panels-grid {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 16px;
    padding: 16px;
    overflow-y: auto;
  }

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

  .panel h3 .icon {
    font-size: 16px;
  }

  /* Server Link Panel */
  .server-link-content {
    text-align: center;
    padding: 16px;
  }

  .server-status-mini {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 8px 16px;
    background: rgba(102, 102, 102, 0.1);
    border-radius: 20px;
    margin-bottom: 12px;
  }

  .server-status-mini .status-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #666;
  }

  .server-status-mini.active .status-dot {
    background: #4a9;
    box-shadow: 0 0 8px #4a9;
  }

  .server-status-mini .status-text {
    font-size: 13px;
    font-weight: bold;
    color: #888;
  }

  .server-status-mini.active .status-text {
    color: #4a9;
  }

  .server-link-desc {
    font-size: 12px;
    color: #666;
    margin: 0 0 16px;
    line-height: 1.5;
  }

  .server-link-btn {
    padding: 10px 20px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
    font-weight: bold;
    cursor: pointer;
    transition: all 0.2s;
  }

  .server-link-btn:hover {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(74, 153, 153, 0.3);
  }

  /* Model Panel */
  .model-select label {
    display: block;
    font-size: 11px;
    color: #666;
    text-transform: uppercase;
    margin-bottom: 8px;
  }

  .model-buttons {
    display: flex;
    gap: 8px;
  }

  .model-btn {
    flex: 1;
    padding: 10px 8px;
    background: rgba(255, 255, 255, 0.02);
    border: 2px solid #1a1a24;
    border-radius: 6px;
    cursor: pointer;
    text-align: center;
    transition: all 0.2s;
  }

  .model-btn:hover {
    border-color: #333;
  }

  .model-btn.active {
    border-color: var(--model-color);
    background: rgba(74, 153, 153, 0.1);
  }

  .model-btn .model-name {
    display: block;
    font-size: 11px;
    color: #ccc;
    font-weight: bold;
  }

  .model-btn .model-layers {
    display: block;
    font-size: 10px;
    color: #666;
    margin-top: 2px;
  }

  .speculative-section {
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .section-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .section-header h4 {
    margin: 0;
    font-size: 12px;
    color: #888;
  }

  .toggle-btn {
    padding: 4px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #666;
    font-size: 11px;
    cursor: pointer;
  }

  .toggle-btn.active {
    background: rgba(74, 153, 153, 0.2);
    border-color: #4a9;
    color: #4a9;
  }

  .speculative-config {
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .spec-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .spec-label {
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .spec-buttons {
    display: flex;
    gap: 8px;
  }

  .spec-buttons .model-btn {
    flex: 1;
  }

  .spec-arrow-large {
    color: #4a9;
    font-size: 24px;
    font-weight: bold;
    text-align: center;
    padding: 4px 0;
  }

  .spec-desc {
    margin: 0;
    font-size: 11px;
    color: #666;
    text-align: center;
    padding-top: 8px;
    border-top: 1px solid #1a1a24;
  }

  /* Neurotransmitter Panel */
  .preset-buttons {
    display: flex;
    gap: 6px;
    margin-bottom: 16px;
    flex-wrap: wrap;
  }

  .preset-btn {
    padding: 6px 10px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    font-size: 11px;
    cursor: pointer;
  }

  .preset-btn:hover {
    background: #222;
    color: #ccc;
  }

  .nt-sliders {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .nt-slider {
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    padding: 10px;
  }

  .nt-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .nt-icon {
    font-size: 14px;
  }

  .nt-name {
    font-size: 12px;
    font-weight: bold;
    min-width: 110px;
  }

  .nt-value {
    margin-left: auto;
    font-size: 11px;
    color: #888;
    font-family: monospace;
  }

  .nt-slider input[type="range"] {
    width: 100%;
    height: 4px;
    -webkit-appearance: none;
    background: #1a1a24;
    border-radius: 2px;
    outline: none;
  }

  .nt-slider input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 14px;
    height: 14px;
    background: var(--nt-color);
    border-radius: 50%;
    cursor: pointer;
  }

  .nt-desc {
    font-size: 10px;
    color: #555;
    margin-top: 4px;
  }

  /* Phase Panel */
  .phase-selector {
    display: flex;
    gap: 8px;
    margin-bottom: 16px;
  }

  .phase-btn {
    flex: 1;
    padding: 12px 8px;
    background: rgba(255, 255, 255, 0.02);
    border: 2px solid #1a1a24;
    border-radius: 6px;
    cursor: pointer;
    text-align: center;
    transition: all 0.2s;
  }

  .phase-btn:hover {
    border-color: #333;
  }

  .phase-btn.active {
    border-color: var(--phase-color);
    background: rgba(74, 153, 153, 0.05);
  }

  .phase-btn .phase-name {
    display: block;
    font-size: 11px;
    color: #ccc;
    font-weight: bold;
    margin-bottom: 6px;
  }

  .phase-signals {
    display: flex;
    justify-content: center;
    gap: 4px;
  }

  .signal-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .phase-detail {
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    padding: 12px;
    border-left: 3px solid;
  }

  .phase-detail h4 {
    margin: 0 0 8px;
    font-size: 13px;
  }

  .phase-detail p {
    margin: 0 0 12px;
    font-size: 12px;
    color: #888;
  }

  .phase-signals-detail {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 12px;
  }

  .signal-group {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .signal-group .label {
    font-size: 10px;
    color: #666;
    min-width: 60px;
  }

  .signal-tag {
    font-size: 10px;
    padding: 2px 6px;
    border-radius: 3px;
    font-weight: bold;
  }

  .auto-transition {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    color: #888;
    cursor: pointer;
  }

  .auto-transition input {
    accent-color: #4a9;
  }

  /* Consolidation Panel */
  .consolidation-mode {
    margin-bottom: 12px;
  }

  .consolidation-mode label {
    display: block;
    font-size: 11px;
    color: #666;
    margin-bottom: 6px;
  }

  .consolidation-mode select {
    width: 100%;
    padding: 8px 10px;
    background: #0a0a0f;
    border: 1px solid #333;
    border-radius: 4px;
    color: #ccc;
    font-size: 12px;
  }

  .threshold-control {
    margin-bottom: 12px;
  }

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

  .gaba-gate input {
    accent-color: #4169E1;
  }

  .consolidation-info {
    background: rgba(255, 255, 255, 0.02);
    border-radius: 4px;
    padding: 10px;
  }

  .consolidation-info p {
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
    transform: none;
  }

  .consolidate-btn .spinner {
    width: 14px;
    height: 14px;
    border: 2px solid rgba(255, 255, 255, 0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  .consolidate-btn .btn-icon {
    font-size: 14px;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .consolidation-result {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 10px;
    padding: 10px;
    border-radius: 6px;
    font-size: 12px;
  }

  .consolidation-result.success {
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid #4a9;
    color: #4a9;
  }

  .consolidation-result.error {
    background: rgba(244, 68, 68, 0.1);
    border: 1px solid #f44;
    color: #f44;
  }

  .consolidation-result .result-icon {
    font-size: 16px;
    font-weight: bold;
  }

  .consolidation-result .result-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .consolidation-result .result-title {
    font-weight: bold;
  }

  .consolidation-result .result-detail {
    font-size: 10px;
    opacity: 0.8;
  }

  .metrics-display {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
  }

  .metric-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 11px;
  }

  .metric-row.improvement {
    margin-top: 4px;
    padding-top: 4px;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
  }

  .metric-row.improvement.positive {
    color: #32CD32;
  }

  .metric-label {
    color: #888;
  }

  .metric-value {
    font-family: monospace;
    font-weight: bold;
  }

  .parent-info {
    margin-top: 6px;
    padding-top: 6px;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
    font-size: 10px;
    color: #666;
  }

  /* Adapter Panel */
  .adapter-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 12px;
  }

  .adapter-btn {
    padding: 10px 12px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
    transition: all 0.2s;
  }

  .adapter-btn:hover {
    border-color: #333;
  }

  .adapter-btn.active {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .adapter-btn .adapter-name {
    display: block;
    font-size: 12px;
    color: #ccc;
    font-weight: bold;
    margin-bottom: 2px;
  }

  .adapter-btn .adapter-path,
  .adapter-btn .adapter-none {
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .manage-adapters-btn,
  .all-experiments-btn {
    width: 100%;
    padding: 8px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #4a9;
    font-size: 12px;
    cursor: pointer;
    text-align: center;
  }

  .manage-adapters-btn:hover,
  .all-experiments-btn:hover {
    background: #222;
  }

  /* Experiments Panel */
  .quick-experiments {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 12px;
  }

  .quick-exp {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 10px;
  }

  .quick-exp .exp-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 4px;
  }

  .quick-exp .exp-id {
    font-size: 10px;
    color: #888;
    background: #1a1a24;
    padding: 2px 6px;
    border-radius: 3px;
    font-family: monospace;
  }

  .quick-exp .exp-priority {
    font-size: 9px;
    color: #DC143C;
    font-weight: bold;
  }

  .quick-exp .exp-name {
    font-size: 12px;
    color: #ccc;
    font-weight: bold;
    margin-bottom: 4px;
  }

  .quick-exp .exp-desc {
    font-size: 11px;
    color: #666;
    margin-bottom: 8px;
  }

  .quick-exp .launch-btn {
    width: 100%;
    padding: 6px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 4px;
    color: #fff;
    font-size: 11px;
    font-weight: bold;
    cursor: pointer;
  }

  .quick-exp .launch-btn:hover {
    opacity: 0.9;
  }

  /* Steering and Memory panels */
  .steering-panel,
  .memory-panel-container {
    padding: 0;
  }

  .steering-panel :global(.steering-controls),
  .memory-panel-container :global(.memory-panel) {
    border: none;
    border-radius: 0;
    height: 100%;
  }

  /* Responsive */
  @media (max-width: 1400px) {
    .panels-grid {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  @media (max-width: 900px) {
    .panels-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
