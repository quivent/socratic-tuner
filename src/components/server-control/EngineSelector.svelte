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
    gap: 0.5rem;
  }

  .engine-btn {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem 1.25rem;
    background: var(--bg-input);
    border: 2px solid var(--border-secondary);
    border-radius: 8px;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.2s;
  }

  .engine-btn:hover:not(:disabled) { border-color: #555; color: var(--text-secondary); }
  .engine-btn.selected {
    border-color: var(--engine-color);
    color: var(--engine-color);
    background: color-mix(in srgb, var(--engine-color) 10%, var(--bg-input));
  }
  .engine-btn:disabled { opacity: 0.5; cursor: not-allowed; }
  .engine-icon { font-size: 1.25rem; }
  .engine-name { font-weight: 600; }

  .backend-toggle {
    display: flex;
    gap: 0.25rem;
    margin-top: 0.75rem;
    background: #151515;
    padding: 0.25rem;
    border-radius: 8px;
  }

  .backend-toggle-btn {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.6rem 1.25rem;
    background: transparent;
    border: none;
    border-radius: 6px;
    color: var(--text-disabled);
    cursor: pointer;
    transition: all 0.2s;
    font-size: 0.9rem;
  }

  .backend-toggle-btn:hover:not(:disabled) { background: var(--bg-elevated); color: #aaa; }

  .backend-toggle-btn.selected.eigen {
    background: linear-gradient(135deg, var(--engine-eigen) 0%, #FF9500 100%);
    color: var(--text-primary);
    box-shadow: 0 2px 8px rgba(255, 107, 0, 0.3);
  }

  .backend-toggle-btn.selected.socratic {
    background: linear-gradient(135deg, var(--engine-socratic) 0%, #66BB6A 100%);
    color: var(--text-primary);
    box-shadow: 0 2px 8px rgba(var(--accent-success-rgb), 0.3);
  }

  .backend-toggle-btn:disabled { opacity: 0.5; cursor: not-allowed; }
  .backend-toggle-btn .backend-icon { font-size: 1rem; }
  .backend-toggle-btn .backend-name { font-weight: 600; }

  .engine-features {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.75rem;
    flex-wrap: wrap;
  }

  .feature-tag {
    padding: 0.25rem 0.6rem;
    background: var(--bg-elevated);
    border-radius: 4px;
    font-size: 0.7rem;
    color: var(--text-muted);
  }
</style>
