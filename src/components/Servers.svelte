<script>
  /**
   * Servers — Unified server discovery + management.
   *
   * Single scrollable list (no tabs). LOCAL section auto-detects MLX, Ollama, vLLM.
   * REMOTE section shows fleet servers + Lambda instances.
   * Everything auto-polls — no manual fetch buttons.
   */

  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '../lib/invoke.js';
  import { currentView } from '../lib/stores.js';
  import { ttSetServerUrl, ttProbe } from '../lib/torchTunerApi.js';
  import {
    deployListServers, deployLambdaInstances,
    deployGetLambdaKey, deploySetLambdaKey,
    deployAddServer, deployRemoveServer, deployVerify,
  } from '../lib/deployApi.js';
  import {
    normalizeMLX, normalizeOllama, normalizeVLLM,
    normalizeFleetServer, normalizeLambdaInstance,
  } from './servers/serverUtils.js';
  import ServerCard from './servers/ServerCard.svelte';

  // ── State ──

  /** @type {import('./servers/serverUtils.js').UnifiedServer[]} */
  let localServers = [];
  /** @type {import('./servers/serverUtils.js').UnifiedServer[]} */
  let remoteServers = [];

  let expandedId = null;
  let activeServerId = null; // which server is currently "Use"d

  // Lambda state
  let lambdaKey = '';
  let lambdaKeyLoaded = false;
  let lambdaError = null;
  let showKeyInput = false;

  // Add-server form
  let showAddForm = false;
  let newName = '';
  let newHost = '';
  let newGpu = 'GH200';

  // Refs for expanded cards (to push results)
  let cardRefs = {};

  // Timers
  let localPoll;
  let remotePoll;
  let lambdaPoll;

  // ── Polling ──

  onMount(async () => {
    await pollLocal();
    await pollRemote();
    await loadLambdaKey();

    // polling disabled
    // polling disabled
  });

  onDestroy(() => {
    if (localPoll) clearInterval(localPoll);
    if (remotePoll) clearInterval(remotePoll);
    if (lambdaPoll) clearInterval(lambdaPoll);
  });

  async function pollLocal() {
    const results = [];

    // MLX — always present (app-managed)
    try {
      const status = await invoke('get_inference_status');
      results.push(normalizeMLX(status));
    } catch {
      results.push(normalizeMLX(null));
    }

    // Ollama — auto-detect via HTTP
    try {
      const resp = await fetch('http://127.0.0.1:11434/api/tags', { signal: AbortSignal.timeout(2000) });
      if (resp.ok) {
        const data = await resp.json();
        results.push(normalizeOllama(data.models || []));
      }
    } catch { /* not running — don't show */ }

    // vLLM — auto-detect via HTTP
    try {
      const resp = await fetch('http://127.0.0.1:8000/v1/models', { signal: AbortSignal.timeout(2000) });
      if (resp.ok) {
        const data = await resp.json();
        results.push(normalizeVLLM(data.data || []));
      }
    } catch { /* not running */ }

    localServers = results;
  }

  async function pollRemote() {
    const results = [];

    // Fleet servers from config
    try {
      const fleet = await Promise.race([
        deployListServers(),
        new Promise((_, r) => setTimeout(() => r(new Error('timeout')), 5000)),
      ]);
      for (const s of (fleet || [])) {
        results.push(normalizeFleetServer(s));
      }
    } catch { /* backend not ready */ }

    // Lambda instances (merged, deduped by host)
    if (lambdaKey) {
      try {
        const instances = await deployLambdaInstances(lambdaKey);
        for (const inst of (instances || [])) {
          if (inst.status !== 'active' || !inst.ip) continue;
          // Skip if already in fleet
          if (results.some(r => r.host === inst.ip)) continue;
          results.push(normalizeLambdaInstance(inst));
        }
      } catch (e) {
        lambdaError = String(e);
      }
    }

    // Probe each remote for status
    for (const srv of results) {
      probeServer(srv);
    }

    remoteServers = results;
  }

  async function probeServer(srv) {
    const url = `http://${srv.host}:${srv.port}`;
    try {
      const result = await ttProbe(url);
      srv.status = result?.online ? 'online' : 'offline';
      if (result?.model) srv.model = result.model;
      // Trigger Svelte reactivity
      remoteServers = remoteServers;
    } catch {
      srv.status = 'offline';
      remoteServers = remoteServers;
    }
  }

  async function loadLambdaKey() {
    try {
      const saved = await deployGetLambdaKey();
      if (saved) {
        lambdaKey = saved;
        lambdaKeyLoaded = true;
        // Start lambda polling
        lambdaPoll = setInterval(pollRemote, 60000);
      }
    } catch { /* no key */ }
  }

  async function saveLambdaKey() {
    if (!lambdaKey) return;
    try {
      await deploySetLambdaKey(lambdaKey);
      lambdaKeyLoaded = true;
      showKeyInput = false;
      lambdaError = null;
      // Immediate fetch + start polling
      await pollRemote();
      if (!lambdaPoll) lambdaPoll = setInterval(pollRemote, 60000);
    } catch (e) {
      lambdaError = String(e);
    }
  }

  // ── Actions ──

  function handleToggle(e) {
    expandedId = e.detail.expanded ? e.detail.id : null;
  }

  async function handleUse(e) {
    const srv = e.detail.server;
    const url = `http://${srv.host}:${srv.port}`;
    try {
      await ttSetServerUrl(url);
      activeServerId = srv.id;
      // Auto-add Lambda/manual remotes to fleet for persistence
      if (srv.source === 'lambda' && srv.type === 'remote') {
        try { await deployAddServer(srv.name, srv.host, srv.gpu || 'GH200'); } catch {}
      }
      currentView.set('torch-tuner');
    } catch (err) {
      console.error('Failed to set server URL:', err);
    }
  }

  async function handleStartMlx() {
    try {
      await invoke('start_inference_server_with_options', {
        modelSize: '70B',
        backend: 'socratic',
        speculative: false,
      });
    } catch (e) {
      console.error('Failed to start MLX:', e);
    }
  }

  async function handleStopMlx() {
    try {
      await invoke('stop_inference_server');
    } catch (e) {
      console.error('Failed to stop MLX:', e);
    }
  }

  async function handleVerify(e) {
    const srv = e.detail.server;
    try {
      const result = await deployVerify(srv.host);
      if (cardRefs[srv.id]?.setVerifyResult) {
        cardRefs[srv.id].setVerifyResult(result);
      }
    } catch (err) {
      if (cardRefs[srv.id]?.setVerifyResult) {
        cardRefs[srv.id].setVerifyResult({ signal_count: 0, adapter_endpoints: false });
      }
    }
  }

  async function handleProbe(e) {
    const srv = e.detail.server;
    const url = `http://${srv.host}:${srv.port}`;
    try {
      const result = await ttProbe(url);
      if (cardRefs[srv.id]?.setProbeResult) {
        cardRefs[srv.id].setProbeResult({
          health: result?.online,
          chat: result?.endpoints?.chat,
          internals: result?.endpoints?.internals,
          adapters: result?.endpoints?.adapters,
        });
      }
    } catch {
      if (cardRefs[srv.id]?.setProbeResult) {
        cardRefs[srv.id].setProbeResult({ health: false, chat: false, internals: false, adapters: false });
      }
    }
  }

  async function handleRemove(e) {
    const srv = e.detail.server;
    try {
      await deployRemoveServer(srv.host);
      remoteServers = remoteServers.filter(s => s.id !== srv.id);
      if (activeServerId === srv.id) activeServerId = null;
    } catch (err) {
      console.error('Failed to remove server:', err);
    }
  }

  async function addServer() {
    if (!newHost) return;
    try {
      await deployAddServer(newName || newHost, newHost, newGpu || 'GH200');
      newName = ''; newHost = ''; newGpu = 'GH200';
      showAddForm = false;
      await pollRemote();
    } catch (e) {
      console.error('Failed to add server:', e);
    }
  }

  // ── Counts ──

  $: allServers = [...localServers, ...remoteServers];
  $: onlineCount = allServers.filter(s => s.status === 'online').length;
  $: totalCount = allServers.length;
</script>

<div class="page">
  <!-- Header -->
  <div class="header">
    <h2 class="title">Servers</h2>
    <span class="count">{onlineCount}/{totalCount} online</span>

    {#if lambdaKeyLoaded && !showKeyInput}
      <button class="lambda-badge" on:click={() => showKeyInput = true} title="Lambda Cloud connected">
        Lambda &#10003;
      </button>
    {:else}
      <button class="lambda-btn" on:click={() => showKeyInput = !showKeyInput}>
        {showKeyInput ? 'Cancel' : 'Lambda'}
      </button>
    {/if}

    <button class="add-btn" on:click={() => showAddForm = !showAddForm}>
      {showAddForm ? 'Cancel' : '+ Add'}
    </button>
  </div>

  <!-- Lambda key inline -->
  {#if showKeyInput}
    <div class="key-strip">
      <input
        type="password"
        bind:value={lambdaKey}
        placeholder="Lambda API Key"
        class="key-input"
        on:keydown={(e) => e.key === 'Enter' && saveLambdaKey()}
      />
      <button class="key-save" on:click={saveLambdaKey} disabled={!lambdaKey}>Save</button>
      {#if lambdaError}
        <span class="key-err">{lambdaError}</span>
      {/if}
    </div>
  {/if}

  <!-- Add server form -->
  {#if showAddForm}
    <div class="add-strip">
      <input type="text" bind:value={newName} placeholder="Name" class="add-input" />
      <input type="text" bind:value={newHost} placeholder="Host IP (required)" class="add-input host" />
      <input type="text" bind:value={newGpu} placeholder="GPU" class="add-input gpu" />
      <button class="add-save" on:click={addServer} disabled={!newHost}>Add</button>
    </div>
  {/if}

  <!-- Server list -->
  <div class="list">
    {#if localServers.length > 0}
      <div class="section-label">LOCAL</div>
      {#each localServers as srv (srv.id)}
        <ServerCard
          bind:this={cardRefs[srv.id]}
          server={srv}
          expanded={expandedId === srv.id}
          activeId={activeServerId}
          on:toggle={handleToggle}
          on:use={handleUse}
          on:startMlx={handleStartMlx}
          on:stopMlx={handleStopMlx}
          on:probe={handleProbe}
        />
      {/each}
    {/if}

    {#if remoteServers.length > 0}
      <div class="section-label" style="margin-top: 12px">REMOTE</div>
      {#each remoteServers as srv (srv.id)}
        <ServerCard
          bind:this={cardRefs[srv.id]}
          server={srv}
          expanded={expandedId === srv.id}
          activeId={activeServerId}
          on:toggle={handleToggle}
          on:use={handleUse}
          on:verify={handleVerify}
          on:probe={handleProbe}
          on:remove={handleRemove}
        />
      {/each}
    {/if}

    {#if localServers.length === 0 && remoteServers.length === 0}
      <div class="empty">No servers detected. Start MLX or add a remote server.</div>
    {/if}
  </div>
</div>

<style>
  .page {
    height: 100%; display: flex; flex-direction: column;
    padding: 16px 20px; overflow: hidden;
  }

  /* ── Header ── */
  .header {
    display: flex; align-items: center; gap: 10px;
    margin-bottom: 12px; flex-shrink: 0;
  }
  .title { margin: 0; font-size: 16px; color: var(--text-primary); }
  .count { font-size: 11px; color: var(--text-muted); font-family: monospace; }

  .lambda-badge {
    margin-left: auto;
    padding: 3px 10px; border-radius: 4px;
    background: rgba(76,175,80,0.12); border: 1px solid rgba(76,175,80,0.3);
    color: #4CAF50; font-size: 10px; cursor: pointer;
  }
  .lambda-btn {
    margin-left: auto;
    padding: 3px 10px; border-radius: 4px;
    background: var(--bg-tertiary); border: 1px solid var(--border-secondary);
    color: var(--text-muted); font-size: 10px; cursor: pointer;
  }
  .lambda-btn:hover { color: var(--text-secondary); }

  .add-btn {
    padding: 3px 10px; border-radius: 4px;
    background: var(--bg-tertiary); border: 1px solid var(--border-secondary);
    color: var(--text-muted); font-size: 10px; cursor: pointer;
  }
  .add-btn:hover { color: var(--text-secondary); }

  /* ── Inline strips ── */
  .key-strip, .add-strip {
    display: flex; align-items: center; gap: 8px;
    margin-bottom: 10px; flex-shrink: 0;
  }
  .key-input, .add-input {
    padding: 5px 10px; background: var(--bg-input);
    border: 1px solid var(--border-secondary); border-radius: 4px;
    color: var(--text-primary); font-size: 11px; font-family: monospace;
  }
  .key-input { flex: 1; }
  .add-input { flex: 1; }
  .add-input.host { flex: 2; }
  .add-input.gpu { flex: 0.6; }

  .key-save, .add-save {
    padding: 5px 12px; border-radius: 4px; cursor: pointer;
    font-size: 10px; font-weight: 500;
    border: 1px solid var(--accent-primary);
    background: rgba(var(--accent-primary-rgb), 0.08);
    color: var(--accent-primary);
  }
  .key-save:disabled, .add-save:disabled { opacity: 0.4; cursor: not-allowed; }
  .key-err { font-size: 10px; color: #f87171; }

  /* ── List ── */
  .list {
    flex: 1; overflow-y: auto;
    display: flex; flex-direction: column; gap: 4px;
  }
  .section-label {
    font-size: 10px; color: var(--text-disabled);
    text-transform: uppercase; letter-spacing: 0.5px;
    padding: 4px 2px; margin-bottom: 2px;
  }
  .empty {
    text-align: center; padding: 40px 20px;
    color: var(--text-disabled); font-size: 12px;
  }
</style>
