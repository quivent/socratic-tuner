<script>
  /**
   * ControlPanel - Central configuration and control interface
   * Now composed of sub-components for maintainability.
   *
   * Error Handling Convention:
   * - onMount initialization: try/catch with console.error (graceful degradation)
   * - Background refreshes: try/catch with console.error (non-blocking)
   * - User-facing failures would use addNotification from stores.js
   */

  import { createEventDispatcher, onMount } from 'svelte';
  import { FALSIFICATION_EXPERIMENTS, getExperimentsForModel } from '../lib/experiments.js';
  import { pythonStatus } from '../lib/stores.js';
  import { getTrainingConfig, listAdapters } from '../lib/api.js';

  // Sub-components
  import ServerLinkPanel from './control-panels/ServerLinkPanel.svelte';
  import NeurotransmitterPanel from './control-panels/NeurotransmitterPanel.svelte';
  import LearningPhasePanel from './control-panels/LearningPhasePanel.svelte';
  import ConsolidationPanel from './control-panels/ConsolidationPanel.svelte';
  import AdapterPanel from './control-panels/AdapterPanel.svelte';
  import ExperimentsPanel from './control-panels/ExperimentsPanel.svelte';
  import ProjectionConfigPanel from './control-panels/ProjectionConfigPanel.svelte';

  const dispatch = createEventDispatcher();

  // State
  let selectedModel = '31B';
  let ntWeights = {
    dopamine: 1.0, gaba: 0.8, ne: 0.6,
    ach: 0.5, serotonin: 0.4, glutamate: 0.3
  };
  let activePhase = 'encoding';
  let autoPhaseTransition = true;
  let consolidationMode = 'signal_modulated';
  let consolidationThreshold = 0.5;
  let gabaGateEnabled = true;
  let activeAdapter = null;
  let adapters = [{ id: 'base', name: 'Base (No Adapter)', path: null }];

  $: priorityExperiments = Object.values(FALSIFICATION_EXPERIMENTS)
    .filter(e => e.models.includes(selectedModel))
    .sort((a, b) => a.priority - b.priority)
    .slice(0, 3);

  onMount(async () => {
    try {
      const config = await getTrainingConfig();
      ntWeights = config.nt_weights;
      consolidationMode = config.consolidation_mode;
      consolidationThreshold = config.consolidation_threshold;
      gabaGateEnabled = config.gaba_gate_enabled;
      activePhase = config.learning_phase;
      autoPhaseTransition = config.auto_phase_transition;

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
      // Initialization error - log but allow UI to render with defaults
      console.error('Could not load training config:', e);
    }
  });

  function handleWeightsChange(e) {
    ntWeights = e.detail.weights;
    dispatch('weightsChange', { weights: ntWeights });
  }

  function handlePhaseChange(e) {
    activePhase = e.detail.phase;
    autoPhaseTransition = e.detail.autoPhaseTransition;
    dispatch('phaseChange', { phase: activePhase });
  }

  function handleAdapterChange(e) {
    activeAdapter = e.detail.adapter;
    dispatch('adapterChange', { adapter: activeAdapter });
  }

  function handleExperimentLaunch(e) {
    dispatch('launchExperiment', { experiment: e.detail.experiment });
  }

  async function handleConsolidationComplete(e) {
    // Refresh adapters list after consolidation
    try {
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
      // Background refresh - log error but don't disrupt user flow
      console.error('Failed to refresh adapters list:', e);
    }
  }
</script>

<div class="control-panel">
  <header class="header">
    <h2>Control Panel</h2>
    <div class="status">
      <span class="status-dot" class:active={$pythonStatus === 'ready'}></span>
      <span class="status-text">{$pythonStatus}</span>
    </div>
  </header>

  <div class="panels-grid">
    <ServerLinkPanel on:goToServer={() => dispatch('goToServer')} />

    <NeurotransmitterPanel
      bind:weights={ntWeights}
      on:change={handleWeightsChange}
    />

    <LearningPhasePanel
      bind:activePhase
      bind:autoPhaseTransition
      on:change={handlePhaseChange}
    />

    <ConsolidationPanel
      bind:mode={consolidationMode}
      bind:threshold={consolidationThreshold}
      bind:gabaGateEnabled
      on:consolidationComplete={handleConsolidationComplete}
      on:testAdapter={() => dispatch('testAdapter')}
    />

    <AdapterPanel
      {adapters}
      bind:activeAdapter
      on:change={handleAdapterChange}
      on:openAdapters={() => dispatch('openAdapters')}
    />

    <ExperimentsPanel
      experiments={priorityExperiments}
      on:launch={handleExperimentLaunch}
      on:openExperiments={() => dispatch('openExperiments')}
    />

    <!-- Training Safety (Jeff Dean's parameters) -->
    <ProjectionConfigPanel />

    <!-- Experimental placeholders -->
    <section class="panel experimental">
      <h3>🎯 Steering Vector <span class="badge">EXPERIMENTAL</span></h3>
      <p>Steering vector extraction not yet functional. Requires Socratic backend.</p>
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

  .panel.experimental {
    border: 1px dashed #444;
    background: rgba(100, 100, 100, 0.05);
    text-align: center;
    padding: 24px 16px;
  }

  .panel.experimental h3 {
    margin: 0 0 12px;
    font-size: 14px;
    color: #888;
  }

  .panel.experimental p {
    margin: 0;
    font-size: 12px;
    color: #555;
  }

  .badge {
    font-size: 9px;
    padding: 2px 6px;
    background: #f90;
    color: #000;
    border-radius: 3px;
    font-weight: bold;
    margin-left: 8px;
  }

  @media (max-width: 1400px) {
    .panels-grid { grid-template-columns: repeat(2, 1fr); }
  }

  @media (max-width: 900px) {
    .panels-grid { grid-template-columns: 1fr; }
  }
</style>
