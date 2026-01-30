<script>
  import { createEventDispatcher } from 'svelte';

  export let adapters = [{ id: 'base', name: 'Base (No Adapter)', path: null }];
  export let activeAdapter = null;

  const dispatch = createEventDispatcher();

  function selectAdapter(adapter) {
    activeAdapter = adapter;
    dispatch('change', { adapter });
  }
</script>

<section class="panel">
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

  <button class="manage-btn" on:click={() => dispatch('openAdapters')}>
    Manage Adapters →
  </button>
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

  .adapter-btn:hover { border-color: #333; }

  .adapter-btn.active {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .adapter-name {
    display: block;
    font-size: 12px;
    color: #ccc;
    font-weight: bold;
    margin-bottom: 2px;
  }

  .adapter-path,
  .adapter-none {
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .manage-btn {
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

  .manage-btn:hover { background: #222; }
</style>
