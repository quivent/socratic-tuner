<script>
  import { onMount } from 'svelte';
  import { createEventDispatcher } from 'svelte';
  import { deployListServers, deployRemoveServer, deployClearFleet, deployAddServer } from '../../lib/deployApi.js';
  import ServerSteps from './ServerSteps.svelte';

  const dispatch = createEventDispatcher();

  export let selectedHost = null;
  export let healthMap = {};

  let servers = [];
  let loading = true;
  let showAddForm = false;
  let newServer = { name: '', host: '', gpu: 'GH200' };
  let removing = {};
  let clearing = false;       // in-progress clear
  let confirmClear = false;   // two-click: first click sets true, second executes

  // Manual servers stored in-memory (session lifetime)
  let manualServers = [];

  let loadError = null;

  async function loadServers() {
    loading = true;
    loadError = null;
    try {
      // 5s timeout — if backend isn't ready, don't spin forever
      const result = await Promise.race([
        deployListServers(),
        new Promise((_, reject) => setTimeout(() => reject(new Error('timeout')), 5000))
      ]);
      servers = [...(result || []), ...manualServers];
    } catch (e) {
      console.error('[ServerFleet] loadServers failed:', e);
      loadError = e.message === 'timeout' ? 'Backend not ready — click refresh' : String(e);
      servers = [...manualServers];
    }
    loading = false;
  }

  onMount(() => { loadServers(); });

  // Public API for parent
  export function reload() { loadServers(); }
  export async function addExternal(server) {
    if (!server.host) return;
    // Avoid duplicates
    if (servers.some(s => s.host === server.host)) {
      selectedHost = server.host;
      dispatch('select', server);
      return;
    }
    // Persist to anime config so it survives refresh
    try {
      await deployAddServer(server.name || server.host, server.host, server.gpu || 'GH200');
    } catch (e) {
      console.error('Failed to persist server:', e);
    }
    servers = [...servers, server];
    selectedHost = server.host;
    dispatch('select', server);
  }

  function selectServer(server) {
    selectedHost = server.host;
    dispatch('select', server);
  }

  function addServer() {
    if (!newServer.host) return;
    const server = {
      name: newServer.name || newServer.host,
      host: newServer.host,
      port: 8000,
      gpu: newServer.gpu || 'GH200',
      source: 'manual',
      cost_per_hour: null,
    };
    manualServers = [...manualServers, server];
    servers = [...servers, server];
    newServer = { name: '', host: '', gpu: 'GH200' };
    showAddForm = false;
  }

  async function removeServer(server, e) {
    e.stopPropagation();
    removing[server.host] = true;
    try {
      if (server.source === 'manual') {
        manualServers = manualServers.filter(s => s.host !== server.host);
      } else {
        await deployRemoveServer(server.host);
      }
      servers = servers.filter(s => s.host !== server.host);
      if (selectedHost === server.host) {
        selectedHost = null;
        dispatch('serverRemoved', { host: server.host });
      }
    } catch (err) {
      console.error('Failed to remove server:', err);
    }
    removing[server.host] = false;
  }

  function handleClearClick() {
    if (!confirmClear) {
      confirmClear = true;
      // Auto-cancel after 3s if user doesn't confirm
      setTimeout(() => { confirmClear = false; }, 3000);
      return;
    }
    executeClear();
  }

  function cancelClear() {
    confirmClear = false;
  }

  async function executeClear() {
    confirmClear = false;
    clearing = true;
    try {
      await deployClearFleet([]);
      manualServers = [];
      servers = [];
      selectedHost = null;
    } catch (err) {
      console.error('Failed to clear fleet:', err);
    }
    clearing = false;
  }

  function dotColor(server) {
    if (healthMap[server.host] === true) return '#4CAF50';   // confirmed healthy = green
    if (healthMap[server.host] === false) return '#f44';      // confirmed down = red
    if (selectedHost === server.host) return '#4a9';          // selected but unchecked = teal
    return '#666';                                            // unknown
  }
</script>

<div class="fleet">
  <div class="fleet-header">
    <h3>Server Fleet</h3>
    <div class="fleet-actions">
      <button class="btn-sm" on:click={loadServers} title="Refresh">&#8635;</button>
      <button class="btn-sm" on:click={() => showAddForm = !showAddForm}>
        {showAddForm ? 'Cancel' : '+ Add'}
      </button>
    </div>
  </div>

  {#if showAddForm}
    <div class="add-form">
      <input type="text" bind:value={newServer.name} placeholder="Name (optional)" />
      <input type="text" bind:value={newServer.host} placeholder="Host IP (required)" />
      <input type="text" bind:value={newServer.gpu} placeholder="GPU type" />
      <button class="btn-primary" on:click={addServer} disabled={!newServer.host}>Add Server</button>
    </div>
  {/if}

  {#if loading}
    <div class="loading">Loading servers...</div>
  {:else if loadError && servers.length === 0}
    <div class="empty">
      <p class="error-text">{loadError}</p>
      <button class="btn-sm" on:click={loadServers}>Retry</button>
    </div>
  {:else if servers.length === 0}
    <div class="empty">
      <p>No servers found.</p>
      <p class="hint">Add a server manually or configure <code>~/.config/anime/config.yaml</code></p>
    </div>
  {:else}
    <div class="server-list">
      {#each servers as server}
        <button
          class="server-card"
          class:active={selectedHost === server.host}
          on:click={() => selectServer(server)}
        >
          <div class="card-header">
            <span class="status-dot" style="background: {dotColor(server)}"></span>
            <span class="server-name">{server.name}</span>
            <span class="source-badge">{server.source}</span>
            <button
              class="remove-btn"
              title="Remove server"
              disabled={removing[server.host]}
              on:click={(e) => removeServer(server, e)}
            >&times;</button>
          </div>
          <div class="card-details">
            <span class="host">{server.host}:{server.port}</span>
            {#if server.gpu}
              <span class="gpu">{server.gpu}</span>
            {/if}
            {#if server.cost_per_hour}
              <span class="cost">${server.cost_per_hour}/hr</span>
            {/if}
          </div>
        </button>
        {#if selectedHost === server.host}
          <div class="steps-expand">
            <ServerSteps
              host={server.host}
              port={server.port}
              on:healthCheck
              on:serverSet
            />
          </div>
        {/if}
      {/each}
    </div>

    <div class="fleet-footer">
      <span class="server-count">{servers.length} server{servers.length !== 1 ? 's' : ''}</span>
      {#if confirmClear}
        <div class="confirm-strip">
          <span class="confirm-text">Remove all?</span>
          <button class="btn-confirm-yes" on:click={executeClear} disabled={clearing}>
            {clearing ? 'Clearing...' : 'Yes, clear'}
          </button>
          <button class="btn-confirm-no" on:click={cancelClear}>No</button>
        </div>
      {:else}
        <button class="btn-clear" on:click={handleClearClick} disabled={clearing}>
          {clearing ? 'Clearing...' : 'Clear fleet'}
        </button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .fleet { display: flex; flex-direction: column; gap: 12px; }
  .fleet-header { display: flex; justify-content: space-between; align-items: center; }
  .fleet-header h3 { margin: 0; font-size: 14px; color: var(--text-primary); }
  .fleet-actions { display: flex; gap: 6px; }

  .btn-sm {
    padding: 4px 10px; background: var(--bg-tertiary); border: 1px solid var(--border-secondary);
    border-radius: 4px; color: var(--text-muted); cursor: pointer; font-size: 11px;
  }
  .btn-sm:hover { background: var(--bg-elevated); color: var(--text-secondary); }

  .btn-primary {
    padding: 6px 12px; background: rgba(var(--accent-primary-rgb), 0.2);
    border: 1px solid var(--accent-primary); border-radius: 4px;
    color: var(--accent-primary); cursor: pointer; font-size: 11px;
  }
  .btn-primary:disabled { opacity: 0.4; cursor: not-allowed; }

  .add-form {
    display: flex; flex-direction: column; gap: 8px;
    padding: 12px; background: var(--bg-tertiary); border-radius: 8px;
  }
  .add-form input {
    padding: 6px 10px; background: var(--bg-input); border: 1px solid var(--border-secondary);
    border-radius: 4px; color: var(--text-primary); font-size: 12px;
  }

  .loading, .empty { padding: 20px; text-align: center; color: var(--text-muted); font-size: 12px; display: flex; flex-direction: column; align-items: center; gap: 8px; }
  .error-text { color: var(--accent-error, #f44); font-size: 11px; }
  .hint { font-size: 11px; color: var(--text-disabled); margin-top: 4px; }
  .hint code { color: var(--accent-primary); }

  .server-list { display: flex; flex-direction: column; gap: 6px; }

  .server-card {
    display: flex; flex-direction: column; gap: 6px;
    padding: 10px 12px; background: var(--bg-tertiary);
    border: 1px solid var(--border-muted); border-radius: 8px;
    cursor: pointer; text-align: left; width: 100%;
    transition: all 0.15s;
  }
  .server-card:hover { border-color: var(--border-secondary); background: var(--bg-elevated); }
  .server-card.active { border-color: var(--accent-primary); background: rgba(var(--accent-primary-rgb), 0.08); }

  .remove-btn {
    margin-left: auto; padding: 0 5px; background: none; border: none;
    color: var(--text-disabled); cursor: pointer; font-size: 16px; line-height: 1;
    border-radius: 3px; flex-shrink: 0; opacity: 0;
    transition: opacity 0.15s;
  }
  .server-card:hover .remove-btn { opacity: 1; }
  .remove-btn:hover { color: var(--accent-error, #f44); background: rgba(244, 68, 68, 0.1); }
  .remove-btn:disabled { opacity: 0.3; cursor: default; }

  .card-header { display: flex; align-items: center; gap: 8px; }
  .status-dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
  .server-name { font-size: 13px; font-weight: 600; color: var(--text-primary); flex: 1; }
  .source-badge {
    font-size: 9px; padding: 2px 6px; border-radius: 3px;
    background: rgba(255,255,255,0.05); color: var(--text-disabled); text-transform: uppercase;
  }

  .card-details { display: flex; gap: 12px; font-size: 11px; color: var(--text-muted); font-family: monospace; }

  .steps-expand {
    margin: -2px 0 8px 0;
    padding: 8px 10px 4px;
    background: rgba(var(--accent-primary-rgb), 0.03);
    border: 1px solid var(--border-muted);
    border-top: none;
    border-radius: 0 0 8px 8px;
  }
  .gpu { color: var(--accent-primary); }
  .cost { color: var(--accent-warning); }

  /* Footer with clear action */
  .fleet-footer {
    display: flex; align-items: center; justify-content: space-between;
    padding-top: 8px; border-top: 1px solid var(--border-muted);
    margin-top: 4px;
  }

  .server-count {
    font-size: 11px; color: var(--text-disabled);
  }

  .btn-clear {
    padding: 3px 10px; background: none; border: 1px solid var(--border-muted);
    border-radius: 4px; color: var(--text-disabled); cursor: pointer; font-size: 10px;
    transition: all 0.15s;
  }
  .btn-clear:hover { color: var(--accent-error, #f44); border-color: var(--accent-error, #f44); }
  .btn-clear:disabled { opacity: 0.4; cursor: default; }

  .confirm-strip {
    display: flex; align-items: center; gap: 6px;
    animation: fadeIn 0.15s ease;
  }
  .confirm-text {
    font-size: 11px; color: var(--accent-error, #f44); font-weight: 500;
  }
  .btn-confirm-yes {
    padding: 3px 10px; background: rgba(244, 68, 68, 0.15);
    border: 1px solid var(--accent-error, #f44); border-radius: 4px;
    color: var(--accent-error, #f44); cursor: pointer; font-size: 10px; font-weight: 600;
  }
  .btn-confirm-yes:hover { background: rgba(244, 68, 68, 0.25); }
  .btn-confirm-yes:disabled { opacity: 0.5; cursor: default; }
  .btn-confirm-no {
    padding: 3px 8px; background: none; border: 1px solid var(--border-secondary);
    border-radius: 4px; color: var(--text-muted); cursor: pointer; font-size: 10px;
  }
  .btn-confirm-no:hover { background: var(--bg-elevated); }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateX(8px); }
    to { opacity: 1; transform: translateX(0); }
  }
</style>
