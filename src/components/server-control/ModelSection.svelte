<script>
  import { createEventDispatcher } from 'svelte';
  const dispatch = createEventDispatcher();

  export let selectedEngine = 'mlx';
  export let models = {};
  export let ollamaModels = [];
  export let targetModel = '3B';
  export let ollamaModel = 'llama3.2:3b';
  export let useSpeculative = false;
  export let draftModel = '1B';
  export let isRunning = false;
  export let isLoading = false;
  export let loadedModels = [];

  function getModelSizeGB(id) {
    if (id.includes('1B') || id.includes('1b')) return 0.7;
    if (id.includes('3B') || id.includes('3b')) return 2.0;
    if (id.includes('7B') || id.includes('7b')) return 4.0;
    if (id.includes('13B') || id.includes('13b')) return 7.0;
    if (id.includes('70B') || id.includes('70b')) return 38.0;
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
          <div class="model-bar" style="--model-color: {model.color}"></div>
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
      <input id="model-name-input" type="text" bind:value={ollamaModel} placeholder="meta-llama/Llama-3.2-3B-Instruct" disabled={isLoading || isRunning} />
      <span class="hint">HuggingFace model ID or local path</span>
    </div>
  {/if}
</section>

<style>
  .model-section { background: #1e1e1e; border-radius: 10px; padding: 1.25rem; }
  h2 { margin: 0 0 1rem; font-size: 0.85rem; font-weight: 600; color: #888; text-transform: uppercase; letter-spacing: 0.05em; }

  .model-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.75rem; margin-bottom: 1rem; }

  .model-card {
    padding: 1rem; background: #252525; border: 2px solid #333; border-radius: 10px;
    cursor: pointer; transition: all 0.2s; text-align: left; position: relative; overflow: hidden;
  }
  .model-card:hover:not(:disabled) { border-color: #555; background: #2a2a2a; }
  .model-card.selected { border-color: #4CAF50; background: rgba(76, 175, 80, 0.08); }
  .model-card.active { background: rgba(76, 175, 80, 0.15); border-color: #4CAF50; }
  .model-card:disabled { opacity: 0.6; cursor: not-allowed; }

  .model-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
  .model-name { font-weight: 700; font-size: 1.1rem; color: #fff; }
  .active-badge { font-size: 0.65rem; padding: 0.2rem 0.5rem; background: #4CAF50; color: white; border-radius: 4px; font-weight: 600; }
  .model-meta { display: flex; gap: 0.75rem; font-size: 0.85rem; color: #aaa; }
  .model-bar { position: absolute; bottom: 0; left: 0; right: 0; height: 3px; background: var(--model-color); opacity: 0; transition: opacity 0.2s; }
  .model-card.selected .model-bar, .model-card.active .model-bar { opacity: 1; }

  .model-list { display: flex; flex-direction: column; gap: 0.5rem; max-height: 250px; overflow-y: auto; }
  .model-row {
    display: flex; align-items: center; gap: 1rem; padding: 1rem;
    background: #252525; border: 2px solid #333; border-radius: 8px; cursor: pointer; transition: all 0.2s;
  }
  .model-row:hover:not(:disabled) { border-color: #555; }
  .model-row.selected { border-color: #2196F3; background: rgba(33, 150, 243, 0.1); }
  .model-row .model-name { flex: 1; font-weight: 700; font-size: 1rem; color: #fff; }
  .model-row .model-params { font-size: 0.9rem; color: #4a9; font-weight: 600; }
  .model-row .model-size { font-size: 0.85rem; color: #888; }

  .model-input label { display: block; font-size: 0.8rem; color: #888; margin-bottom: 0.5rem; }
  .model-input input { width: 100%; padding: 0.75rem; background: #252525; border: 1px solid #444; border-radius: 6px; color: #e0e0e0; font-size: 0.85rem; }
  .model-input .hint { font-size: 0.7rem; color: #555; margin-top: 0.5rem; display: block; }

  .speculative-row { display: flex; align-items: center; gap: 1rem; padding: 1rem; background: #1a1a1a; border-radius: 8px; }
  .toggle-container { display: flex; align-items: center; gap: 0.75rem; cursor: pointer; }
  .toggle-container input { display: none; }
  .toggle-track { width: 40px; height: 22px; background: #333; border-radius: 11px; position: relative; transition: background 0.2s; }
  .toggle-track::after { content: ''; position: absolute; width: 16px; height: 16px; background: #888; border-radius: 50%; top: 3px; left: 3px; transition: transform 0.2s, background 0.2s; }
  .toggle-container input:checked + .toggle-track { background: #9C27B0; }
  .toggle-container input:checked + .toggle-track::after { transform: translateX(18px); background: white; }
  .toggle-container input:disabled + .toggle-track { opacity: 0.5; }
  .toggle-label { font-size: 0.95rem; color: #ccc; }
  .spec-config { display: flex; align-items: center; gap: 0.75rem; padding: 0.5rem 1rem; background: rgba(156, 39, 176, 0.15); border-radius: 6px; font-size: 1rem; }
  .spec-draft { color: #ce93d8; font-weight: 700; }
  .spec-arrow { color: #888; font-size: 1.1rem; }
  .spec-target { color: #81c784; font-weight: 700; }

  @media (max-width: 800px) {
    .model-grid { grid-template-columns: 1fr; }
  }
</style>
