<script>
  import { createEventDispatcher } from 'svelte';

  export let isRunning = false;
  export let isLoading = false;
  export let host = '127.0.0.1';
  export let port = 8080;

  const dispatch = createEventDispatcher();
</script>

<div class="status-block" class:running={isRunning}>
  <div class="status-indicator">
    {#if isLoading}
      <div class="loading-ring"></div>
    {:else if isRunning}
      <div class="pulse-ring"></div>
    {:else}
      <div class="idle-ring"></div>
    {/if}
  </div>
  <div class="status-text">
    <span class="status-label">{isRunning ? 'Running' : 'Stopped'}</span>
    <span class="status-detail">{host}:{port}</span>
  </div>
  <button
    class="power-btn"
    class:on={isRunning}
    class:loading={isLoading}
    on:click={() => dispatch('toggle')}
    disabled={isLoading}
  >
    {#if isLoading}
      <span class="spinner"></span>
    {:else}
      <span class="power-icon">{isRunning ? '◼' : '▶'}</span>
    {/if}
  </button>
</div>

<style>
  .status-block {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1rem 1.5rem;
    background: var(--bg-input);
    border: 2px solid var(--border-secondary);
    border-radius: 12px;
    min-width: 260px;
  }

  .status-block.running { border-color: var(--status-running); background: rgba(var(--accent-success-rgb), 0.08); }

  .status-indicator { width: 40px; height: 40px; display: flex; align-items: center; justify-content: center; }

  .pulse-ring { width: 20px; height: 20px; background: var(--status-running); border-radius: 50%; animation: pulse 2s infinite; }
  .idle-ring { width: 20px; height: 20px; background: #444; border-radius: 50%; }
  .loading-ring { width: 20px; height: 20px; border: 3px solid var(--border-secondary); border-top-color: var(--status-running); border-radius: 50%; animation: spin 1s linear infinite; }

  @keyframes pulse { 0%, 100% { box-shadow: 0 0 0 0 rgba(var(--accent-success-rgb), 0.4); } 50% { box-shadow: 0 0 0 10px rgba(var(--accent-success-rgb), 0); } }
  @keyframes spin { to { transform: rotate(360deg); } }

  .status-text { flex: 1; }
  .status-label { display: block; font-size: 1.1rem; font-weight: 700; }
  .status-detail { font-size: 0.75rem; color: var(--text-disabled); }

  .power-btn {
    width: 44px; height: 44px; border-radius: 50%; border: none;
    background: var(--border-secondary); color: var(--text-muted); font-size: 1.1rem; cursor: pointer;
    display: flex; align-items: center; justify-content: center; transition: all 0.2s;
  }
  .power-btn:hover:not(:disabled) { background: #444; color: var(--text-primary); }
  .power-btn.on { background: var(--accent-danger); color: white; }
  .power-btn.loading { background: var(--status-running); }
  .power-btn:disabled { cursor: wait; }

  .spinner { width: 18px; height: 18px; border: 2px solid rgba(255,255,255,0.3); border-top-color: white; border-radius: 50%; animation: spin 1s linear infinite; }
</style>
