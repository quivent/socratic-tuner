<script>
  export let engines = {};
  export let mlxBackends = {};
  export let selectedEngine = 'mlx';
  export let selectedMlxBackend = 'socratic';
  export let isLoading = false;
  export let isRunning = false;

  $: currentMlxBackend = mlxBackends[selectedMlxBackend];
</script>

<div class="hero-left">
  <div class="engine-selector">
    {#each Object.entries(engines) as [id, engine]}
      <button
        class="engine-btn"
        class:selected={selectedEngine === id}
        style="--engine-color: {engine.color}"
        on:click={() => { if (!isRunning) selectedEngine = id; }}
        disabled={isLoading || isRunning}
      >
        <span class="engine-icon">{engine.icon}</span>
        <span class="engine-name">{engine.name}</span>
      </button>
    {/each}
  </div>

  {#if selectedEngine === 'mlx'}
    <div class="backend-toggle">
      {#each Object.entries(mlxBackends) as [id, backend]}
        <button
          class="backend-toggle-btn"
          class:selected={selectedMlxBackend === id}
          class:eigen={id === 'eigen'}
          class:socratic={id === 'socratic'}
          on:click={() => { if (!isRunning) selectedMlxBackend = id; }}
          disabled={isLoading || isRunning}
        >
          <span class="backend-icon">{id === 'eigen' ? '⚡' : '🧠'}</span>
          <span class="backend-name">{backend.name}</span>
        </button>
      {/each}
    </div>
  {/if}

  <div class="engine-features">
    {#if selectedEngine === 'mlx'}
      {#each currentMlxBackend.features as feature}
        <span class="feature-tag">{feature}</span>
      {/each}
    {:else}
      {#each engines[selectedEngine].features as feature}
        <span class="feature-tag">{feature}</span>
      {/each}
    {/if}
  </div>
</div>

<style>
  .engine-selector {
    display: flex;
    gap: 4px;
  }

  .engine-btn {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px 10px;
    background: var(--bg-input);
    border: 1px solid var(--border-secondary);
    border-radius: 5px;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s;
    font-size: 12px;
  }

  .engine-btn:hover:not(:disabled) { border-color: #555; color: var(--text-secondary); }
  .engine-btn.selected {
    border-color: var(--engine-color);
    color: var(--engine-color);
    background: color-mix(in srgb, var(--engine-color) 10%, var(--bg-input));
  }
  .engine-btn:disabled { opacity: 0.5; cursor: not-allowed; }
  .engine-icon { font-size: 14px; }
  .engine-name { font-weight: 600; }

  .backend-toggle {
    display: flex;
    gap: 2px;
    margin-top: 6px;
    background: #151515;
    padding: 2px;
    border-radius: 5px;
  }

  .backend-toggle-btn {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 10px;
    background: transparent;
    border: none;
    border-radius: 4px;
    color: var(--text-disabled);
    cursor: pointer;
    transition: all 0.15s;
    font-size: 11px;
  }

  .backend-toggle-btn:hover:not(:disabled) { background: var(--bg-elevated); color: #aaa; }

  .backend-toggle-btn.selected.eigen {
    background: linear-gradient(135deg, var(--engine-eigen) 0%, #FF9500 100%);
    color: var(--text-primary);
    box-shadow: 0 1px 4px rgba(255, 107, 0, 0.3);
  }

  .backend-toggle-btn.selected.socratic {
    background: linear-gradient(135deg, var(--engine-socratic) 0%, #66BB6A 100%);
    color: var(--text-primary);
    box-shadow: 0 1px 4px rgba(var(--accent-success-rgb), 0.3);
  }

  .backend-toggle-btn:disabled { opacity: 0.5; cursor: not-allowed; }
  .backend-toggle-btn .backend-icon { font-size: 12px; }
  .backend-toggle-btn .backend-name { font-weight: 600; }

  .engine-features {
    display: flex;
    gap: 4px;
    margin-top: 6px;
    flex-wrap: wrap;
  }

  .feature-tag {
    padding: 2px 6px;
    background: var(--bg-elevated);
    border-radius: 3px;
    font-size: 10px;
    color: var(--text-muted);
  }
</style>
