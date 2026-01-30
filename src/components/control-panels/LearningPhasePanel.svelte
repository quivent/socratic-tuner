<script>
  /**
   * LearningPhasePanel - Learning phase controls
   *
   * Error Handling Convention:
   * - Background sync operations: try/catch with console.error (non-blocking, UI already updated)
   */
  import { createEventDispatcher } from 'svelte';
  import { NEUROTRANSMITTERS, LEARNING_PHASES } from '../../lib/neurotransmitters.js';
  import { setLearningPhase } from '../../lib/api.js';

  export let activePhase = 'encoding';
  export let autoPhaseTransition = true;

  const dispatch = createEventDispatcher();

  async function setPhase(phase) {
    activePhase = phase;
    dispatch('change', { phase, autoPhaseTransition });

    try {
      await setLearningPhase(phase, autoPhaseTransition);
    } catch (e) {
      // Background sync - log error but don't block UI (phase already updated locally)
      console.error('Failed to sync learning phase:', e);
    }
  }
</script>

<section class="panel">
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
    <div class="signals-detail">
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

  .phase-btn:hover { border-color: #333; }

  .phase-btn.active {
    border-color: var(--phase-color);
    background: rgba(74, 153, 153, 0.05);
  }

  .phase-name {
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

  .signals-detail {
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

  .auto-transition input { accent-color: #4a9; }
</style>
