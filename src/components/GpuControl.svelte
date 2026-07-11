<script>
  import { onMount, onDestroy } from 'svelte';
  import { currentView } from '../lib/stores.js';
  import { gpuReadManifest, gpuQueryHardware, gpuProbeModels } from '../lib/gpuApi.js';
  import { ttSetServerUrl } from '../lib/torchTunerApi.js';
  import HardwareCard from './gpu-control/HardwareCard.svelte';
  import MemoryBar from './gpu-control/MemoryBar.svelte';
  import ModelCard from './gpu-control/ModelCard.svelte';
  import CapabilitiesCard from './gpu-control/CapabilitiesCard.svelte';

  let manifest = null;
  let hwStats = null;
  let modelStatuses = [];
  let loading = true;
  let hwError = null;
  let lastRefresh = null;

  let healthPoll = null;
  let hwPoll = null;

  $: host = manifest?.host || '';
  $: modelEntries = manifest ? Object.entries(manifest.models) : [];
  $: ports = modelEntries.map(([, cfg]) => cfg.port);

  async function loadManifest() {
    try {
      manifest = await gpuReadManifest();
    } catch (e) {
      console.warn('Failed to read GPU manifest:', e);
      manifest = null;
    }
    loading = false;
  }

  async function probeHealth() {
    if (!host || ports.length === 0) return;
    try {
      modelStatuses = await gpuProbeModels(host, ports);
      lastRefresh = new Date();
    } catch (e) {
      console.warn('Model probe failed:', e);
    }
  }

  async function queryHardware() {
    if (!host) return;
    hwError = null;
    try {
      hwStats = await gpuQueryHardware(host);
    } catch (e) {
      hwError = e.toString();
      hwStats = null;
    }
  }

  async function refresh() {
    loading = true;
    await loadManifest();
    if (host) {
      await Promise.all([probeHealth(), queryHardware()]);
    }
    loading = false;
  }

  function getStatusForPort(port) {
    return modelStatuses.find(s => s.port === port) || { port, online: false, latency_ms: null, adapter_loaded: null };
  }

  async function handleUseModel(event) {
    const { host: h, port } = event.detail;
    const url = `http://${h}:${port}`;
    await ttSetServerUrl(url);
    currentView.set('torch-tuner');
  }

  onMount(async () => {
    await loadManifest();
    if (host) {
      probeHealth();
      queryHardware();
    }
    healthPoll = setInterval(probeHealth, 10000);
    hwPoll = setInterval(queryHardware, 30000);
  });

  onDestroy(() => {
    if (healthPoll) clearInterval(healthPoll);
    if (hwPoll) clearInterval(hwPoll);
  });
</script>

<div class="gpu-control">
  <header class="header">
    <div class="header-left">
      <h2>GPU Control Panel</h2>
      {#if host}
        <span class="host-label">{host}</span>
      {/if}
    </div>
    <div class="header-right">
      {#if lastRefresh}
        <span class="last-refresh">Updated {lastRefresh.toLocaleTimeString()}</span>
      {/if}
      <button class="refresh-btn" on:click={refresh} disabled={loading}>
        {loading ? 'Loading...' : 'Refresh'}
      </button>
    </div>
  </header>

  {#if !manifest && !loading}
    <div class="empty-state">
      <p>No deployment manifest found.</p>
      <p class="hint">Deploy a GPU server with the <code>gpu</code> CLI to create a manifest at <code>~/.conduct/deployments/active.json</code></p>
    </div>
  {:else if manifest}
    <div class="grid">
      <HardwareCard {hwStats} {manifest} error={hwError} />

      <div class="full-width">
        <MemoryBar {manifest} />
      </div>

      {#each modelEntries as [key, config] (key)}
        <ModelCard
          modelKey={key}
          {config}
          status={getStatusForPort(config.port)}
          host={manifest.host}
          on:use={handleUseModel}
        />
      {/each}

      <CapabilitiesCard {manifest} />
    </div>
  {/if}
</div>

<style>
  .gpu-control {
    padding: 20px;
    height: 100%;
    overflow-y: auto;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 20px;
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  h2 {
    margin: 0;
    font-size: 18px;
    color: var(--text-primary);
  }

  .host-label {
    font-size: 12px;
    font-family: monospace;
    color: var(--text-muted);
    background: var(--bg-tertiary);
    padding: 3px 8px;
    border-radius: 4px;
  }

  .header-right {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .last-refresh {
    font-size: 11px;
    color: var(--text-disabled);
  }

  .refresh-btn {
    padding: 6px 14px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 12px;
  }

  .refresh-btn:hover:not(:disabled) {
    background: var(--bg-hover);
    border-color: var(--text-muted);
  }

  .refresh-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .empty-state {
    text-align: center;
    padding: 60px 20px;
    color: var(--text-muted);
  }

  .empty-state p {
    margin: 8px 0;
  }

  .hint {
    font-size: 12px;
    color: var(--text-disabled);
  }

  .hint code {
    background: var(--bg-tertiary);
    padding: 2px 5px;
    border-radius: 3px;
    font-size: 11px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: 16px;
  }

  .full-width {
    grid-column: 1 / -1;
  }
</style>
