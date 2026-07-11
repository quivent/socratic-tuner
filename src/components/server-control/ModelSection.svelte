<script>
  import { createEventDispatcher } from 'svelte';

  export let selectedEngine = 'mlx';
  export let models = {};
  export let ollamaModels = [];
  export let targetModel = '31B';
  export let ollamaModel = 'gemma2:2b';
  export let useSpeculative = false;
  export let draftModel = '31B';
  export let isRunning = false;
  export let isLoading = false;
  export let loadedModels = [];

  const dispatch = createEventDispatcher();

  function getModelSizeGB(id) {
    if (id.includes('70B') || id.includes('70b')) return 38.0;
    if (id.includes('31B') || id.includes('31b')) return 18.0;
    if (id.includes('27B') || id.includes('27b')) return 16.0;
    if (id.includes('13B') || id.includes('13b')) return 7.0;
    if (id.includes('9B') || id.includes('9b')) return 5.4;
    if (id.includes('7B') || id.includes('7b')) return 4.0;
    if (id.includes('2B') || id.includes('2b')) return 1.6;
    return 0;
  }

  function handleModelClick(id) {
    if (isRunning) {
      dispatch('switchModel', { modelId: id });
    } else {
      targetModel = id;
    }
  }
</script>

<section class="model-section">
  <h2>Model</h2>

  {#if selectedEngine === 'mlx'}
    <div class="model-grid">
      {#each Object.entries(models) as [id, model]}
        <button
          class="model-card"
          class:selected={targetModel === id}
          class:active={isRunning && loadedModels.some(m => m.name.includes(id))}
          on:click={() => handleModelClick(id)}
          disabled={isLoading}
        >
          <div class="model-header">
            <span class="model-name">{model.name}</span>
            {#if isRunning && loadedModels.some(m => m.name.includes(id))}
              <span class="active-badge">LOADED</span>
            {/if}
          </div>
          <div class="model-meta">
            <span>{model.architecture.layers}L</span>
            <span>~{getModelSizeGB(id)}GB</span>
          </div>
        </button>
      {/each}
    </div>

    <div class="speculative-row">
      <label class="toggle-container">
        <input type="checkbox" bind:checked={useSpeculative} disabled={isLoading || isRunning} />
        <span class="toggle-track"></span>
        <span class="toggle-label">Speculative Decoding</span>
      </label>
      {#if useSpeculative}
        <div class="spec-config">
          <span class="spec-draft">{models[draftModel]?.name}</span>
          <span class="spec-arrow">→</span>
          <span class="spec-target">{models[targetModel]?.name}</span>
        </div>
      {/if}
    </div>

  {:else if selectedEngine === 'ollama'}
    <div class="model-list">
      {#each ollamaModels as model}
        <button
          class="model-row"
          class:selected={ollamaModel === model.id}
          on:click={() => ollamaModel = model.id}
          disabled={isLoading}
        >
          <span class="model-name">{model.name}</span>
          <span class="model-params">{model.params}</span>
          <span class="model-size">{model.size}</span>
        </button>
      {/each}
    </div>

  {:else}
    <div class="model-input">
      <label for="model-name-input">Model Name</label>
      <input id="model-name-input" type="text" bind:value={ollamaModel} placeholder="mlx-community/gemma-4-31B-it-4bit" disabled={isLoading || isRunning} />
      <span class="hint">HuggingFace model ID or local path</span>
    </div>
  {/if}
</section>

<style>
  .model-section { background: #1e1e1e; border-radius: 8px; padding: 10px; }
  h2 { margin: 0 0 8px; font-size: 10px; font-weight: 600; color: #666; text-transform: uppercase; letter-spacing: 0.05em; }

  .model-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-bottom: 8px; }

  .model-card {
    padding: 8px; background: #252525; border: 1px solid #333; border-radius: 6px;
    cursor: pointer; transition: all 0.15s; text-align: left; position: relative; overflow: hidden;
  }
  .model-card:hover:not(:disabled) { border-color: #555; background: #2a2a2a; }
  .model-card.selected { border-color: #4a9; background: rgba(74, 153, 153, 0.08); }
  .model-card.active { background: rgba(74, 153, 153, 0.15); border-color: #4a9; }
  .model-card:disabled { opacity: 0.6; cursor: not-allowed; }

  .model-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 2px; }
  .model-name { font-weight: 700; font-size: 12px; color: #fff; }
  .active-badge { font-size: 9px; padding: 1px 5px; background: #4a9; color: white; border-radius: 3px; font-weight: 600; }
  .model-meta { display: flex; gap: 8px; font-size: 10px; color: #aaa; }

  .model-list { display: flex; flex-direction: column; gap: 4px; max-height: 180px; overflow-y: auto; }
  .model-row {
    display: flex; align-items: center; gap: 8px; padding: 6px 8px;
    background: #252525; border: 1px solid #333; border-radius: 5px; cursor: pointer; transition: all 0.15s;
  }
  .model-row:hover:not(:disabled) { border-color: #555; }
  .model-row.selected { border-color: #2196F3; background: rgba(33, 150, 243, 0.1); }
  .model-row .model-name { flex: 1; font-weight: 600; font-size: 12px; color: #fff; }
  .model-row .model-params { font-size: 11px; color: #4a9; font-weight: 600; }
  .model-row .model-size { font-size: 10px; color: #888; }

  .model-input label { display: block; font-size: 10px; color: #888; margin-bottom: 4px; }
  .model-input input { width: 100%; padding: 6px 8px; background: #252525; border: 1px solid #444; border-radius: 4px; color: #e0e0e0; font-size: 11px; }
  .model-input .hint { font-size: 10px; color: #555; margin-top: 4px; display: block; }

  .speculative-row { display: flex; align-items: center; gap: 8px; padding: 6px 8px; background: #1a1a1a; border-radius: 5px; }
  .toggle-container { display: flex; align-items: center; gap: 6px; cursor: pointer; }
  .toggle-container input { display: none; }
  .toggle-track { width: 30px; height: 16px; background: #333; border-radius: 8px; position: relative; transition: background 0.2s; }
  .toggle-track::after { content: ''; position: absolute; width: 12px; height: 12px; background: #888; border-radius: 50%; top: 2px; left: 2px; transition: transform 0.2s, background 0.2s; }
  .toggle-container input:checked + .toggle-track { background: #4a9; }
  .toggle-container input:checked + .toggle-track::after { transform: translateX(14px); background: white; }
  .toggle-container input:disabled + .toggle-track { opacity: 0.5; }
  .toggle-label { font-size: 11px; color: #ccc; }
  .spec-config { display: flex; align-items: center; gap: 6px; padding: 4px 8px; background: rgba(74, 153, 153, 0.15); border-radius: 4px; font-size: 11px; }
  .spec-draft { color: #6cb; font-weight: 700; }
  .spec-arrow { color: #888; font-size: 11px; }
  .spec-target { color: #4a9; font-weight: 700; }

  @media (max-width: 800px) {
    .model-grid { grid-template-columns: 1fr; }
  }
</style>
