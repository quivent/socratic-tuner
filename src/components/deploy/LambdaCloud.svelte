<script>
  import { onMount } from 'svelte';
  import { createEventDispatcher } from 'svelte';
  import { deployLambdaInstances, deployGetLambdaKey, deploySetLambdaKey } from '../../lib/deployApi.js';

  const dispatch = createEventDispatcher();

  let apiKey = '';
  let instances = [];
  let loading = false;
  let error = null;
  let keySaved = false;

  onMount(async () => {
    try {
      const saved = await deployGetLambdaKey();
      if (saved) apiKey = saved;
    } catch (e) {
      // Ignore — key just won't be pre-filled
    }
  });

  async function fetchInstances() {
    if (!apiKey) return;
    loading = true;
    error = null;
    try {
      instances = await deployLambdaInstances(apiKey);
      // Save key on successful fetch
      await saveKey();
    } catch (e) {
      error = String(e);
      instances = [];
    }
    loading = false;
  }

  async function saveKey() {
    if (!apiKey) return;
    try {
      await deploySetLambdaKey(apiKey);
      keySaved = true;
      setTimeout(() => { keySaved = false; }, 2000);
    } catch (e) {
      console.error('Failed to save Lambda key:', e);
    }
  }

  function useInstance(inst) {
    dispatch('useInstance', { host: inst.ip, name: inst.name || inst.id });
  }

  $: activeInstances = instances.filter(i => i.status === 'active' && i.ip);
</script>

<div class="lambda">
  <div class="lambda-header">
    <h3>Lambda Cloud</h3>
  </div>

  <div class="key-row">
    <input
      type="password"
      bind:value={apiKey}
      placeholder="Lambda API Key"
      class="key-input"
    />
    <button class="fetch-btn" on:click={fetchInstances} disabled={!apiKey || loading}>
      {loading ? 'Loading...' : 'Fetch'}
    </button>
  </div>
  <p class="key-hint">
    {#if keySaved}
      Key saved to config.
    {:else}
      Key saved to ~/.config/anime/config.yaml on successful fetch.
    {/if}
  </p>

  {#if error}
    <div class="error-msg">{error}</div>
  {/if}

  {#if instances.length > 0}
    <div class="instance-list">
      {#each instances as inst}
        <div class="instance-card" class:active={inst.status === 'active'}>
          <div class="inst-header">
            <span class="inst-status" class:running={inst.status === 'active'}>{inst.status}</span>
            <span class="inst-type">{inst.instance_type.description}</span>
          </div>
          <div class="inst-details">
            {#if inst.ip}
              <span class="inst-ip">{inst.ip}</span>
            {/if}
            <span class="inst-region">{inst.region.description}</span>
            {#if inst.name}
              <span class="inst-name">{inst.name}</span>
            {/if}
          </div>
          {#if inst.status === 'active' && inst.ip}
            <button class="use-btn" on:click={() => useInstance(inst)}>
              Add to Fleet
            </button>
          {/if}
        </div>
      {/each}
    </div>

    {#if activeInstances.length > 0}
      <div class="summary">{activeInstances.length} active instance{activeInstances.length !== 1 ? 's' : ''}</div>
    {/if}
  {:else if !loading && apiKey}
    <div class="no-instances">No instances found</div>
  {/if}
</div>

<style>
  .lambda { display: flex; flex-direction: column; gap: 10px; }
  .lambda-header h3 { margin: 0; font-size: 14px; color: var(--text-primary); }

  .key-row { display: flex; gap: 8px; }
  .key-input {
    flex: 1; padding: 8px 10px; background: var(--bg-input);
    border: 1px solid var(--border-secondary); border-radius: 6px;
    color: var(--text-primary); font-size: 12px; font-family: monospace;
  }
  .fetch-btn {
    padding: 8px 16px; background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary); border-radius: 6px;
    color: var(--text-secondary); cursor: pointer; font-size: 12px;
  }
  .fetch-btn:hover:not(:disabled) { background: var(--bg-elevated); }
  .fetch-btn:disabled { opacity: 0.5; cursor: not-allowed; }

  .key-hint { margin: 0; font-size: 10px; color: var(--text-disabled); }

  .error-msg {
    padding: 8px 12px; background: rgba(244,68,68,0.1);
    border: 1px solid rgba(244,68,68,0.3); border-radius: 6px;
    color: #f87171; font-size: 12px;
  }

  .instance-list { display: flex; flex-direction: column; gap: 6px; }

  .instance-card {
    padding: 10px 12px; background: var(--bg-tertiary);
    border: 1px solid var(--border-muted); border-radius: 8px;
  }
  .instance-card.active { border-color: rgba(76, 175, 80, 0.3); }

  .inst-header { display: flex; align-items: center; gap: 8px; margin-bottom: 4px; }
  .inst-status {
    font-size: 10px; padding: 2px 6px; border-radius: 3px;
    background: rgba(255,255,255,0.05); color: var(--text-disabled); text-transform: uppercase;
  }
  .inst-status.running { background: rgba(76,175,80,0.15); color: #4CAF50; }
  .inst-type { font-size: 12px; color: var(--text-primary); font-weight: 500; }

  .inst-details { display: flex; gap: 12px; font-size: 11px; font-family: monospace; color: var(--text-muted); }
  .inst-ip { color: var(--accent-primary); }

  .use-btn {
    margin-top: 8px; padding: 6px 12px; background: rgba(76,175,80,0.15);
    border: 1px solid rgba(76,175,80,0.4); border-radius: 4px;
    color: #4CAF50; cursor: pointer; font-size: 11px; width: 100%;
  }
  .use-btn:hover { background: rgba(76,175,80,0.25); }

  .summary { font-size: 11px; color: var(--text-muted); text-align: center; padding: 4px; }
  .no-instances { text-align: center; color: var(--text-disabled); font-size: 12px; padding: 16px; }
</style>
