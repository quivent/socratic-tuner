<script>
  /**
   * NeurotransmitterPanel - Neurotransmitter weight controls
   *
   * Error Handling Convention:
   * - Background sync operations: try/catch with console.error (non-blocking, UI already updated)
   * - User-facing failures would use addNotification from stores.js
   */
  import { createEventDispatcher } from 'svelte';
  import { NEUROTRANSMITTERS } from '../../lib/neurotransmitters.js';
  import { setNtWeights } from '../../lib/api.js';

  export let weights = {
    dopamine: 1.0,
    gaba: 0.8,
    ne: 0.6,
    ach: 0.5,
    serotonin: 0.4,
    glutamate: 0.3
  };

  const dispatch = createEventDispatcher();

  async function updateWeight(nt, value) {
    weights[nt] = value;
    weights = weights; // trigger reactivity
    dispatch('change', { weights });

    try {
      await setNtWeights(weights);
    } catch (e) {
      // Background sync - log error but don't block UI (weights already updated locally)
      console.error('Failed to sync NT weights:', e);
    }
  }

  async function applyPreset(preset) {
    switch (preset) {
      case 'insight':
        weights = { dopamine: 1.0, gaba: 0.3, ne: 0.7, ach: 0.5, serotonin: 0.2, glutamate: 0.4 };
        break;
      case 'consolidation':
        weights = { dopamine: 0.3, gaba: 1.0, ne: 0.4, serotonin: 0.8, ach: 0.3, glutamate: 0.2 };
        break;
      case 'learning':
        weights = { dopamine: 0.6, gaba: 0.5, ne: 0.5, ach: 1.0, serotonin: 0.5, glutamate: 0.7 };
        break;
      case 'balanced':
        weights = { dopamine: 0.6, gaba: 0.6, ne: 0.6, ach: 0.6, serotonin: 0.6, glutamate: 0.6 };
        break;
    }
    dispatch('change', { weights });

    try {
      await setNtWeights(weights);
    } catch (e) {
      // Background sync - log error but don't block UI (preset already applied locally)
      console.error('Failed to sync NT weights:', e);
    }
  }
</script>

<section class="panel">
  <h3>
    <span class="icon">🧬</span>
    Neurotransmitter Focus
  </h3>

  <div class="preset-buttons">
    <button class="preset-btn" on:click={() => applyPreset('insight')}>⚡ Insight</button>
    <button class="preset-btn" on:click={() => applyPreset('consolidation')}>🌊 Consolidate</button>
    <button class="preset-btn" on:click={() => applyPreset('learning')}>🧠 Learning</button>
    <button class="preset-btn" on:click={() => applyPreset('balanced')}>☯️ Balanced</button>
  </div>

  <div class="sliders">
    {#each Object.entries(NEUROTRANSMITTERS) as [key, nt]}
      <div class="slider">
        <div class="header">
          <span class="nt-icon">{nt.icon}</span>
          <span class="nt-name" style="color: {nt.color}">{nt.name}</span>
          <span class="nt-value">{(weights[key] * 100).toFixed(0)}%</span>
        </div>
        <input
          type="range"
          min="0"
          max="1"
          step="0.05"
          value={weights[key]}
          on:input={(e) => updateWeight(key, parseFloat(e.target.value))}
          style="--nt-color: {nt.color}"
        />
        <div class="nt-desc">{nt.description}</div>
      </div>
    {/each}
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

  .sliders {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .slider {
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    padding: 10px;
  }

  .header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .nt-icon { font-size: 14px; }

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

  .slider input[type="range"] {
    width: 100%;
    height: 4px;
    -webkit-appearance: none;
    appearance: none;
    background: #1a1a24;
    border-radius: 2px;
    outline: none;
  }

  .slider input[type="range"]::-webkit-slider-thumb {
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
</style>
