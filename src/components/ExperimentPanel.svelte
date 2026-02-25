<script>
  /**
   * ExperimentPanel - Experiment management interface
   *
   * Features:
   * - Browse V7 experiment definitions (1-28)
   * - Create and run experiments
   * - Track experiment progress and results
   * - View experiment history
   *
   * Error Handling Convention:
   * - onMount initialization: try/catch with console.error (graceful degradation)
   * - User actions (create experiment): try/catch with alert for user feedback
   */

  import { onMount } from 'svelte';
  import { activeExperiment } from '../lib/stores.js';
  import { getExperimentDefinitions, listExperiments, createExperiment, updateExperiment } from '../lib/api.js';
  import { NEUROTRANSMITTERS, LEARNING_PHASES, V8_ZONES } from '../lib/neurotransmitters.js';
  import { getTaskStatusColor } from '../lib/statusColors.js';
  import ActivationVisualizer from './ActivationVisualizer.svelte';

  let experimentDefinitions = [];
  let savedExperiments = [];
  let selectedDefinition = null;
  let view = 'definitions'; // 'definitions', 'history', 'details'

  onMount(async () => {
    try {
      experimentDefinitions = await getExperimentDefinitions();
      savedExperiments = await listExperiments();
    } catch (e) {
      // Initialization error - log but allow UI to render with empty lists
      console.error('Failed to load experiments:', e);
    }
  });

  function selectDefinition(def) {
    selectedDefinition = def;
    view = 'details';
  }

  async function startExperiment() {
    if (!selectedDefinition) return;

    const config = {
      type: selectedDefinition.id,
      signals: selectedDefinition.signals,
      category: selectedDefinition.category
    };

    try {
      const experiment = await createExperiment(
        selectedDefinition.name,
        selectedDefinition.description,
        selectedDefinition.id,
        config
      );

      activeExperiment.set(experiment);
      savedExperiments = [experiment, ...savedExperiments];
      view = 'history';
    } catch (e) {
      // User action failed - provide feedback via alert
      alert(`Failed to create experiment: ${e}`);
    }
  }

  function getCategoryColor(category) {
    switch (category) {
      case 'v8-concept': return '#9370DB';
      case 'neurotransmitter': return '#4a9';
      case 'thermal': return '#f80';
      case 'phase-separated': return '#a5f';
      default: return '#888';
    }
  }

  function getCategoryIcon(category) {
    switch (category) {
      case 'v8-concept': return '🧬';
      case 'neurotransmitter': return '🧪';
      case 'thermal': return '🔥';
      case 'phase-separated': return '📊';
      default: return '📋';
    }
  }

  // getTaskStatusColor imported from lib/statusColors.js
</script>

<div class="experiment-panel">
  <div class="header">
    <h3>Experiments</h3>
    <div class="tabs">
      <button
        class:active={view === 'definitions'}
        on:click={() => view = 'definitions'}
      >
        V7 Experiments
      </button>
      <button
        class:active={view === 'history'}
        on:click={() => view = 'history'}
      >
        History ({savedExperiments.length})
      </button>
    </div>
  </div>

  {#if view === 'definitions'}
    <div class="definitions-list">
      {#each ['v8-concept', 'neurotransmitter', 'thermal', 'phase-separated'] as category}
        <div class="category-group">
          <div class="category-header">
            <span class="icon">{getCategoryIcon(category)}</span>
            <span class="name" style="color: {getCategoryColor(category)}">
              {category === 'v8-concept' ? 'V8: Concept-Boundary Learning (1-4)' :
               category === 'neurotransmitter' ? 'V7: Neurotransmitter Experiments (1-10)' :
               category === 'thermal' ? 'V7: Thermal Experiments (11-20)' :
               'V7: Phase-Separated Experiments (21-28)'}
            </span>
          </div>

          <div class="experiments">
            {#each experimentDefinitions.filter(d => d.category === category) as def}
              <div
                class="experiment-card"
                class:selected={selectedDefinition?.id === def.id}
                role="button"
                tabindex="0"
                on:click={() => selectDefinition(def)}
                on:keydown={e => e.key === 'Enter' && selectDefinition(def)}
              >
                <div class="card-header">
                  <span class="exp-id">{def.id.replace('V7_EXP_', 'EXP ')}</span>
                  <span class="exp-name">{def.name}</span>
                </div>
                <p class="exp-desc">{def.description}</p>
                <div class="signals">
                  {#each def.signals as signal}
                    <span
                      class="signal-tag"
                      style="background: {NEUROTRANSMITTERS[signal]?.bgColor || 'rgba(255,255,255,0.1)'}; color: {NEUROTRANSMITTERS[signal]?.color || '#888'}"
                    >
                      {NEUROTRANSMITTERS[signal]?.shortName || signal}
                    </span>
                  {/each}
                </div>
              </div>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  {:else if view === 'history'}
    <div class="history-list">
      {#if savedExperiments.length === 0}
        <div class="empty-state">
          <span class="icon">📊</span>
          <p>No experiments yet. Select an experiment from the definitions to begin.</p>
        </div>
      {:else}
        {#each savedExperiments as exp}
          <div class="history-item">
            <div class="item-header">
              <span class="exp-type">{exp.experiment_type}</span>
              <span class="status" style="color: {getTaskStatusColor(exp.status)}">{exp.status}</span>
            </div>
            <div class="item-name">{exp.name}</div>
            <div class="item-date">{new Date(exp.created_at).toLocaleString()}</div>
          </div>
        {/each}
      {/if}
    </div>
  {:else if view === 'details' && selectedDefinition}
    <div class="details-view">
      <button class="back-btn" on:click={() => view = 'definitions'}>
        Back to Experiments
      </button>

      {#if selectedDefinition.category === 'v8-concept'}
        <ActivationVisualizer mode="heads" definition={selectedDefinition} on:start={startExperiment} />
      {:else}
        <div class="detail-header">
          <span class="exp-id">{selectedDefinition.id}</span>
          <h2>{selectedDefinition.name}</h2>
          <span
            class="category-badge"
            style="background: {getCategoryColor(selectedDefinition.category)}"
          >
            {selectedDefinition.category}
          </span>
        </div>

        <p class="description">{selectedDefinition.description}</p>

        <div class="signals-section">
          <h4>Neurotransmitters Involved</h4>
          <div class="signal-list">
            {#each selectedDefinition.signals as signal}
              <div class="signal-detail">
                <span class="icon">{NEUROTRANSMITTERS[signal]?.icon}</span>
                <span class="name" style="color: {NEUROTRANSMITTERS[signal]?.color}">
                  {NEUROTRANSMITTERS[signal]?.name}
                </span>
                <span class="desc">{NEUROTRANSMITTERS[signal]?.description}</span>
              </div>
            {/each}
          </div>
        </div>

        <div class="phase-section">
          <h4>Learning Phases</h4>
          <div class="phases">
            {#each Object.entries(LEARNING_PHASES) as [key, phase]}
              <div class="phase-card" style="border-color: {phase.color}">
                <span class="phase-name" style="color: {phase.color}">{phase.name}</span>
                <p class="phase-desc">{phase.description}</p>
                <div class="phase-signals">
                  <span class="label">Dominant:</span>
                  {#each phase.dominant as sig}
                    <span style="color: {NEUROTRANSMITTERS[sig]?.color}">{NEUROTRANSMITTERS[sig]?.shortName}</span>
                  {/each}
                </div>
              </div>
            {/each}
          </div>
        </div>

        <button class="start-btn" on:click={startExperiment}>
          Start Experiment
        </button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .experiment-panel {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .header {
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
  }

  h3 {
    margin: 0 0 12px;
    font-size: 14px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .tabs {
    display: flex;
    gap: 8px;
  }

  .tabs button {
    background: #1a1a24;
    border: 1px solid #333;
    color: #666;
    padding: 6px 12px;
    border-radius: 4px;
    font-size: 12px;
    cursor: pointer;
  }

  .tabs button.active {
    background: #2a2a3a;
    color: #fff;
    border-color: #4a9;
  }

  .definitions-list, .history-list, .details-view {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .category-group {
    margin-bottom: 24px;
  }

  .category-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    font-size: 13px;
    font-weight: bold;
  }

  .experiments {
    display: grid;
    gap: 12px;
  }

  .experiment-card {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .experiment-card:hover {
    background: rgba(255, 255, 255, 0.04);
    border-color: #333;
  }

  .experiment-card.selected {
    background: rgba(74, 153, 153, 0.1);
    border-color: #4a9;
  }

  .card-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .exp-id {
    font-size: 10px;
    color: #666;
    background: rgba(255, 255, 255, 0.05);
    padding: 2px 6px;
    border-radius: 3px;
    font-family: monospace;
  }

  .exp-name {
    font-size: 13px;
    font-weight: bold;
    color: #ccc;
  }

  .exp-desc {
    margin: 0 0 8px;
    font-size: 12px;
    color: #666;
  }

  .signals {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .signal-tag {
    font-size: 10px;
    padding: 2px 6px;
    border-radius: 3px;
    font-weight: bold;
  }

  .history-item {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
    margin-bottom: 12px;
  }

  .item-header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 6px;
  }

  .exp-type {
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .status {
    font-size: 11px;
    font-weight: bold;
    text-transform: uppercase;
  }

  .item-name {
    font-size: 14px;
    color: #ccc;
    margin-bottom: 4px;
  }

  .item-date {
    font-size: 11px;
    color: #666;
  }

  .empty-state {
    text-align: center;
    padding: 40px;
    color: #666;
  }

  .empty-state .icon {
    font-size: 48px;
    display: block;
    margin-bottom: 16px;
  }

  .back-btn {
    background: none;
    border: none;
    color: #4a9;
    cursor: pointer;
    font-size: 13px;
    padding: 0;
    margin-bottom: 16px;
  }

  .back-btn:hover {
    text-decoration: underline;
  }

  .detail-header {
    margin-bottom: 16px;
  }

  .detail-header h2 {
    margin: 8px 0;
    font-size: 20px;
    color: #fff;
  }

  .category-badge {
    font-size: 11px;
    padding: 4px 10px;
    border-radius: 4px;
    color: #000;
    font-weight: bold;
    text-transform: uppercase;
  }

  .description {
    color: #888;
    font-size: 14px;
    line-height: 1.6;
    margin-bottom: 24px;
  }

  .signals-section, .phase-section {
    margin-bottom: 24px;
  }

  h4 {
    color: #888;
    font-size: 12px;
    text-transform: uppercase;
    margin: 0 0 12px;
    letter-spacing: 1px;
  }

  .signal-list {
    display: grid;
    gap: 12px;
  }

  .signal-detail {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
  }

  .signal-detail .icon {
    font-size: 18px;
  }

  .signal-detail .name {
    font-weight: bold;
    font-size: 13px;
    min-width: 120px;
  }

  .signal-detail .desc {
    color: #666;
    font-size: 12px;
  }

  .phases {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }

  .phase-card {
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    border-left: 3px solid;
  }

  .phase-name {
    font-weight: bold;
    font-size: 13px;
    display: block;
    margin-bottom: 6px;
  }

  .phase-desc {
    color: #666;
    font-size: 11px;
    margin: 0 0 8px;
  }

  .phase-signals {
    font-size: 11px;
    color: #888;
  }

  .phase-signals .label {
    color: #666;
  }

  .start-btn {
    width: 100%;
    padding: 14px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 8px;
    color: #fff;
    font-weight: bold;
    font-size: 14px;
    cursor: pointer;
    transition: transform 0.1s;
  }

  .start-btn:hover {
    transform: scale(1.01);
  }
</style>
