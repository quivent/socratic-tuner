<script>
  /**
   * SystemHealth — Comprehensive health dashboard for the entire app.
   *
   * Sections:
   * 1. Overall health summary bar
   * 2. Local Server + Remote Server (Loki) — parity cards
   * 3. Process Tree — Rust core, WebKit, threads, FDs, managed data
   * 4. Memory & GPU — system memory, GPU utilization, progress bars
   * 5. Subsystems — TT, training, KV cache, signals, competition, candle (clickable)
   * 6. Server Fleet — known servers with probe/probe-all
   * 7. Lambda Cloud — API key, instances
   */

  import { onMount, onDestroy } from 'svelte';
  import { currentView } from '../lib/stores.js';
  import { getInferenceStatus } from '../lib/api.js';
  import { getResourceSnapshot, getMemoryStats } from '../lib/resourceApi.js';
  import { deployListServers, deployGetLambdaKey, deployLambdaInstances, deploySyncFleet } from '../lib/deployApi.js';
  import { ttProbe } from '../lib/torchTunerApi.js';

  // ── State ──
  let inferenceStatus = null;
  let inferenceError = null;
  let snap = null;
  let memoryStats = null;
  let snapError = null;

  // Remote server (detected from deploy manifest)
  let remoteServer = null;   // { host, port, name, gpu, source }
  let remoteProbe = null;    // { ok, latency_ms, model, error }
  let remoteProbingNow = false;

  let servers = [];
  let serverProbeResults = {};
  let serversLoading = false;
  let probingHost = null;
  let probingAll = false;

  let syncing = false;
  let syncResult = null;

  let lambdaKey = null;
  let lambdaKeyLoading = true;
  let lambdaInstances = null;
  let lambdaInstancesLoading = false;
  let lambdaError = null;

  let pollTimer;
  let lastRefresh = null;
  let refreshing = false;

  // Remote server URL derived from detected server
  $: remoteUrl = remoteServer ? `http://${remoteServer.host}:${remoteServer.port}` : null;

  // Fleet = all servers EXCEPT the one shown in the Remote card (avoid duplication)
  $: fleetServers = servers.filter(s => s !== remoteServer);

  // ── Lifecycle ──
  onMount(async () => {
    await refreshAll();
    pollTimer = setInterval(() => refreshCore(), 5000);
  });

  onDestroy(() => {
    if (pollTimer) clearInterval(pollTimer);
  });

  // ── Refresh ──
  async function refreshAll() {
    refreshing = true;
    // Load servers first so we detect the remote server
    await Promise.all([loadServers(), loadLambdaKey()]);
    await Promise.all([refreshInference(), refreshSnapshot(), probeRemote()]);
    lastRefresh = new Date();
    refreshing = false;
  }

  async function refreshCore() {
    await Promise.all([refreshInference(), refreshSnapshot()]);
    lastRefresh = new Date();
  }

  async function refreshInference() {
    try {
      inferenceStatus = await getInferenceStatus();
      inferenceError = null;
    } catch (e) {
      inferenceError = e?.toString() || 'Unreachable';
      inferenceStatus = null;
    }
  }

  async function refreshSnapshot() {
    try { snap = await getResourceSnapshot(); snapError = null; }
    catch (e) { snapError = e?.toString(); }
    try { memoryStats = await getMemoryStats(); } catch {}
  }

  async function probeRemote() {
    if (!remoteUrl) { remoteProbe = null; return; }
    remoteProbingNow = true;
    try {
      const start = performance.now();
      const result = await ttProbe(remoteUrl);
      const latency = Math.round(performance.now() - start);
      remoteProbe = { ok: true, latency_ms: latency, model: result?.model };
    } catch (e) {
      remoteProbe = { ok: false, error: e?.toString() };
    }
    remoteProbingNow = false;
  }

  async function loadServers() {
    serversLoading = true;
    try { servers = await deployListServers(); } catch { servers = []; }
    // Detect remote server from conduct manifest
    remoteServer = servers.find(s => s.source === 'conduct') || null;
    serversLoading = false;
  }

  async function probeServer(server) {
    const host = server.host || server;
    const port = server.port || 8080;
    probingHost = host;
    const url = `http://${host}:${port}`;
    try {
      const start = performance.now();
      const result = await ttProbe(url);
      const latency = Math.round(performance.now() - start);
      serverProbeResults = { ...serverProbeResults, [host]: { ok: true, latency_ms: latency, model: result?.model } };
    } catch (e) {
      serverProbeResults = { ...serverProbeResults, [host]: { ok: false, error: e?.toString() } };
    }
    probingHost = null;
  }

  async function probeAll() {
    probingAll = true;
    for (const s of fleetServers) await probeServer(s);
    probingAll = false;
  }

  async function syncFleet() {
    syncing = true; syncResult = null;
    try {
      const removed = await deploySyncFleet();
      syncResult = removed.length > 0 ? `Removed ${removed.length} stale: ${removed.join(', ')}` : 'Fleet is in sync';
      await loadServers();
    } catch (e) { syncResult = `Sync failed: ${e}`; }
    syncing = false;
  }

  async function loadLambdaKey() {
    lambdaKeyLoading = true;
    try { lambdaKey = (await deployGetLambdaKey()) || null; } catch { lambdaKey = null; }
    lambdaKeyLoading = false;
  }

  async function fetchLambdaInstances() {
    if (!lambdaKey) return;
    lambdaInstancesLoading = true; lambdaError = null;
    try { lambdaInstances = await deployLambdaInstances(lambdaKey); }
    catch (e) { lambdaError = e?.toString(); lambdaInstances = null; }
    lambdaInstancesLoading = false;
  }

  // ── Derived: local inference ──
  $: localRunning = inferenceStatus?.server_status === 'running';
  $: localStarting = inferenceStatus?.server_status === 'starting';
  $: localModel = inferenceStatus?.loaded_model || null;
  $: localModelShort = localModel ? localModel.replace(/^.*\//, '').replace(/\.gguf$/, '').replace(/-Q\d.*/, '') : null;

  // ── Derived: remote (Loki) ──
  $: remoteRunning = remoteProbe?.ok || false;
  $: remoteModel = remoteProbe?.model || null;
  $: remoteModelShort = remoteModel ? remoteModel.replace(/^.*\//, '').replace(/\.gguf$/, '').replace(/-Q\d.*/, '') : null;

  // ── Derived: subsystems from flat snapshot fields ──
  $: ttConnected = snap?.tt_connected || false;
  $: ttTurns = snap?.tt_turns || 0;
  $: ttServerUrl = snap?.tt_server_url || '';
  $: ttBytes = snap?.tt_total_bytes || 0;

  $: tlCandidates = snap?.tl_candidates || 0;
  $: tlTurnsProcessed = snap?.tl_turns_processed || 0;
  $: tlBatchesTrained = snap?.tl_batches_trained || 0;
  $: tlBytes = snap?.tl_total_bytes || 0;

  $: kvHot = snap?.kv_hot_minds || 0;
  $: kvWarm = snap?.kv_warm_minds || 0;
  $: kvUsed = snap?.kv_used_bytes || 0;
  $: kvBudget = snap?.kv_budget_bytes || 0;
  $: kvBytes = snap?.kv_total_bytes || 0;

  $: stDiscourses = snap?.st_discourses || 0;
  $: stBytes = snap?.st_total_bytes || 0;

  $: compPredictors = snap?.comp_predictors || 0;
  $: compOutcomes = snap?.comp_outcomes || 0;
  $: compBytes = snap?.comp_total_bytes || 0;

  $: ieLoaded = snap?.ie_model_loaded || false;

  $: managedBytes = snap?.managed_data_bytes || 0;
  $: processCount = snap?.process_count || 0;
  $: rustRss = snap?.rust_rss_bytes || 0;
  $: rustCpu = snap?.rust_cpu_pct || 0;
  $: rustThreads = snap?.rust_threads || 0;
  $: rustFds = snap?.rust_fds || 0;
  $: webkitRss = snap?.webkit_rss_bytes || 0;
  $: webkitCpu = snap?.webkit_cpu_pct || 0;
  $: totalRss = snap?.total_rss_bytes || 0;
  $: totalCpu = snap?.total_cpu_pct || 0;
  $: gpu = snap?.gpu || null;

  // ── Overall health ──
  $: subsystemList = [
    { name: 'Local Server', status: localRunning ? 'ok' : localStarting ? 'warn' : inferenceError ? 'error' : 'off' },
    { name: remoteServer?.name || 'Remote', status: !remoteServer ? 'off' : remoteRunning ? 'ok' : remoteProbe?.error ? 'error' : 'off' },
    { name: 'Torch Tuner', status: ttConnected ? 'ok' : 'off' },
    { name: 'Training', status: tlBatchesTrained > 0 ? 'ok' : tlCandidates > 0 ? 'warn' : 'off' },
    { name: 'KV Cache', status: kvHot > 0 ? 'ok' : 'off' },
    { name: 'Signals', status: stDiscourses > 0 ? 'ok' : 'off' },
    { name: 'Competition', status: compPredictors > 0 ? 'ok' : 'off' },
    { name: 'Candle', status: ieLoaded ? 'ok' : 'off' },
  ];

  $: healthCounts = {
    ok: subsystemList.filter(s => s.status === 'ok').length,
    warn: subsystemList.filter(s => s.status === 'warn').length,
    error: subsystemList.filter(s => s.status === 'error').length,
    off: subsystemList.filter(s => s.status === 'off').length,
  };

  $: overallStatus = healthCounts.error > 0 ? 'error' : healthCounts.warn > 0 ? 'warn' : healthCounts.ok > 0 ? 'ok' : 'off';

  // ── Helpers ──
  function fmt(bytes) {
    if (!bytes) return '0 B';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let i = 0, v = bytes;
    while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
    return `${v.toFixed(1)} ${units[i]}`;
  }

  function fmtTime(d) {
    if (!d) return '';
    return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
  }

  function nav(view) {
    if (view) currentView.set(view);
  }
</script>

<div class="health-page">
  <!-- Header -->
  <header class="health-header">
    <div class="header-left">
      <h1>System Health</h1>
      {#if lastRefresh}<span class="last-refresh">Updated {fmtTime(lastRefresh)}</span>{/if}
    </div>
    <button class="refresh-all-btn" on:click={refreshAll} disabled={refreshing}>
      {refreshing ? 'Refreshing...' : 'Refresh All'}
    </button>
  </header>

  <!-- Overall health bar -->
  <div class="overall-bar" class:bar-ok={overallStatus === 'ok'} class:bar-warn={overallStatus === 'warn'} class:bar-error={overallStatus === 'error'}>
    <div class="overall-left">
      <span class="overall-dot dot" class:dot-ok={overallStatus === 'ok'} class:dot-warn={overallStatus === 'warn'} class:dot-error={overallStatus === 'error'} class:dot-off={overallStatus === 'off'}></span>
      <span class="overall-label">
        {overallStatus === 'ok' ? 'All systems operational' : overallStatus === 'warn' ? 'Some systems starting' : overallStatus === 'error' ? 'Systems need attention' : 'Systems offline'}
      </span>
    </div>
    <div class="overall-counts">
      {#if healthCounts.ok}<span class="count count-ok">{healthCounts.ok} ok</span>{/if}
      {#if healthCounts.warn}<span class="count count-warn">{healthCounts.warn} warn</span>{/if}
      {#if healthCounts.error}<span class="count count-error">{healthCounts.error} err</span>{/if}
      {#if healthCounts.off}<span class="count count-off">{healthCounts.off} off</span>{/if}
    </div>
  </div>

  <div class="cards-grid">
    <!-- 1. Local Server -->
    <div class="card" class:card-ok={localRunning} class:card-warn={localStarting} class:card-error={!!inferenceError}>
      <div class="card-header">
        <span class="dot" class:dot-ok={localRunning} class:dot-warn={localStarting} class:dot-error={!!inferenceError} class:dot-off={!inferenceStatus && !inferenceError}></span>
        <h2>Local</h2>
        <button class="icon-btn" on:click={refreshInference} title="Refresh">&#x21bb;</button>
      </div>
      <div class="card-body">
        {#if inferenceError}
          <div class="row"><span class="lbl">Status</span><span class="val error">Unreachable</span></div>
          <div class="row"><span class="lbl">Error</span><span class="val muted sm">{inferenceError}</span></div>
        {:else if inferenceStatus}
          <div class="row"><span class="lbl">Status</span><span class="val" class:ok={localRunning} class:warn={localStarting}>{inferenceStatus.server_status}</span></div>
          {#if localModelShort}<div class="row"><span class="lbl">Model</span><span class="val">{localModelShort}</span></div>{/if}
          {#if inferenceStatus.backend}<div class="row"><span class="lbl">Backend</span><span class="val">{inferenceStatus.backend}</span></div>{/if}
          {#if inferenceStatus.port}<div class="row"><span class="lbl">Port</span><span class="val mono">{inferenceStatus.port}</span></div>{/if}
          {#if inferenceStatus.tokens_per_second}<div class="row"><span class="lbl">Throughput</span><span class="val mono">{inferenceStatus.tokens_per_second.toFixed(1)} tok/s</span></div>{/if}
          {#if inferenceStatus.avg_latency_ms}<div class="row"><span class="lbl">Latency</span><span class="val mono">{inferenceStatus.avg_latency_ms.toFixed(0)} ms</span></div>{/if}
          {#if inferenceStatus.uptime_secs}<div class="row"><span class="lbl">Uptime</span><span class="val mono">{Math.floor(inferenceStatus.uptime_secs / 3600)}h {Math.floor((inferenceStatus.uptime_secs % 3600) / 60)}m</span></div>{/if}
        {:else}
          <div class="row"><span class="lbl">Status</span><span class="val muted">Polling...</span></div>
        {/if}
      </div>
    </div>

    <!-- 2. Remote Server (detected from deploy manifest) — parity with Local -->
    <div class="card" class:card-ok={remoteRunning} class:card-error={remoteProbe && !remoteProbe.ok}>
      <div class="card-header">
        <span class="dot" class:dot-ok={remoteRunning} class:dot-error={remoteProbe && !remoteProbe.ok} class:dot-off={!remoteProbe}></span>
        <h2>{remoteServer?.name || 'Remote'}</h2>
        {#if remoteServer}<span class="host-tag mono">{remoteServer.host}:{remoteServer.port}</span>{/if}
        <button class="icon-btn" on:click={probeRemote} disabled={remoteProbingNow || !remoteServer} title="Probe">
          {remoteProbingNow ? '...' : '&#x21bb;'}
        </button>
      </div>
      <div class="card-body">
        {#if !remoteServer}
          <div class="row"><span class="lbl">Status</span><span class="val muted">No deployment detected</span></div>
          <div class="empty-state"><button class="link-btn" on:click={() => nav('deploy')}>Deploy a server</button></div>
        {:else if !remoteProbe}
          <div class="row"><span class="lbl">Status</span><span class="val muted">Probing...</span></div>
        {:else if remoteProbe.ok}
          <div class="row"><span class="lbl">Status</span><span class="val ok">running</span></div>
          {#if remoteModelShort}<div class="row"><span class="lbl">Model</span><span class="val">{remoteModelShort}</span></div>{/if}
          <div class="row"><span class="lbl">Backend</span><span class="val">gemma.cpp</span></div>
          <div class="row"><span class="lbl">Port</span><span class="val mono">{remoteServer.port}</span></div>
          <div class="row"><span class="lbl">Latency</span><span class="val mono">{remoteProbe.latency_ms} ms</span></div>
          {#if remoteServer.gpu}<div class="row"><span class="lbl">GPU</span><span class="val">{remoteServer.gpu}</span></div>{/if}
        {:else}
          <div class="row"><span class="lbl">Status</span><span class="val error">Unreachable</span></div>
          <div class="row"><span class="lbl">Error</span><span class="val muted sm">{remoteProbe.error}</span></div>
        {/if}
      </div>
    </div>

    <!-- 3. Process Tree -->
    <div class="card">
      <div class="card-header">
        <h2>Process Tree</h2>
        <span class="badge badge-info">{processCount} proc{processCount !== 1 ? 's' : ''}</span>
      </div>
      <div class="card-body">
        {#if snap}
          <div class="row"><span class="lbl">PID</span><span class="val mono">{snap.pid}</span></div>
          <div class="row"><span class="lbl">Rust Core</span><span class="val mono">{fmt(rustRss)} / {rustCpu.toFixed(1)}% CPU</span></div>
          <div class="row"><span class="lbl">Threads</span><span class="val mono">{rustThreads}</span></div>
          <div class="row"><span class="lbl">File Descriptors</span><span class="val mono">{rustFds}</span></div>
          <div class="row"><span class="lbl">WebKit</span><span class="val mono">{fmt(webkitRss)} / {webkitCpu.toFixed(1)}% CPU</span></div>
          <div class="row total-row"><span class="lbl">Total App</span><span class="val mono">{fmt(totalRss)} / {totalCpu.toFixed(1)}% CPU</span></div>
          <div class="row total-row"><span class="lbl">Managed Data</span><span class="val mono">{fmt(managedBytes)}</span></div>
        {:else if snapError}
          <div class="row"><span class="lbl">Error</span><span class="val error">{snapError}</span></div>
        {:else}
          <div class="row"><span class="lbl">Status</span><span class="val muted">Loading...</span></div>
        {/if}
      </div>
    </div>

    <!-- 4. Memory & GPU -->
    <div class="card">
      <div class="card-header">
        <h2>Memory & GPU</h2>
      </div>
      <div class="card-body">
        {#if memoryStats}
          <div class="row"><span class="lbl">System Memory</span><span class="val mono">{fmt(memoryStats.used)} / {fmt(memoryStats.total)}</span></div>
          {#if memoryStats.total}
            {@const memPct = memoryStats.used / memoryStats.total}
            <div class="progress-bar">
              <div class="progress-fill" style="width: {(memPct * 100).toFixed(0)}%; background: {memPct > 0.85 ? 'var(--accent-error)' : memPct > 0.7 ? 'var(--accent-warning)' : 'var(--accent-success)'}"></div>
            </div>
            <div class="row"><span class="lbl"></span><span class="val muted sm">{(memPct * 100).toFixed(1)}% used</span></div>
          {/if}
        {:else}
          <div class="row"><span class="lbl">Memory</span><span class="val muted">Unavailable</span></div>
        {/if}
        {#if gpu}
          <div class="sep"></div>
          <div class="row"><span class="lbl">GPU Memory</span><span class="val mono">{fmt(gpu.in_use_bytes)} / {fmt(gpu.alloc_bytes)}</span></div>
          {#if gpu.alloc_bytes}
            {@const gpuPct = gpu.in_use_bytes / gpu.alloc_bytes}
            <div class="progress-bar">
              <div class="progress-fill" style="width: {(gpuPct * 100).toFixed(0)}%; background: {gpuPct > 0.9 ? 'var(--accent-error)' : 'var(--accent-primary)'}"></div>
            </div>
          {/if}
          <div class="row"><span class="lbl">GPU Utilization</span><span class="val mono">{gpu.utilization_pct}%</span></div>
          <div class="row"><span class="lbl">Renderer</span><span class="val mono">{gpu.renderer_pct}%</span></div>
          <div class="row"><span class="lbl">Tiler</span><span class="val mono">{gpu.tiler_pct}%</span></div>
        {:else}
          <div class="sep"></div>
          <div class="row"><span class="lbl">GPU</span><span class="val muted">No data</span></div>
        {/if}
      </div>
    </div>

    <!-- 5. Subsystems (full width, clickable) -->
    <div class="card card-wide">
      <div class="card-header">
        <h2>Subsystems</h2>
        <span class="badge badge-info">{healthCounts.ok}/{subsystemList.length} active</span>
      </div>
      <div class="card-body subsystem-grid">
        <button class="subsystem" class:sub-ok={ttConnected} on:click={() => nav('torch-tuner')}>
          <span class="dot" class:dot-ok={ttConnected} class:dot-off={!ttConnected}></span>
          <div class="sub-info">
            <span class="sub-name">Torch Tuner</span>
            <span class="sub-detail">{ttConnected ? `Connected · ${ttTurns} turns · ${fmt(ttBytes)}` : 'Disconnected'}</span>
            {#if ttServerUrl}<span class="sub-url">{ttServerUrl}</span>{/if}
          </div>
          <span class="sub-arrow">›</span>
        </button>

        <button class="subsystem" class:sub-ok={tlBatchesTrained > 0} class:sub-warn={tlCandidates > 0 && tlBatchesTrained === 0} on:click={() => nav('workbench')}>
          <span class="dot" class:dot-ok={tlBatchesTrained > 0} class:dot-warn={tlCandidates > 0 && tlBatchesTrained === 0} class:dot-off={tlCandidates === 0}></span>
          <div class="sub-info">
            <span class="sub-name">Training Loop</span>
            <span class="sub-detail">{tlCandidates} candidates · {tlTurnsProcessed} processed · {tlBatchesTrained} batches</span>
            <span class="sub-url">{fmt(tlBytes)} managed</span>
          </div>
          <span class="sub-arrow">›</span>
        </button>

        <button class="subsystem" class:sub-ok={kvHot > 0} on:click={() => nav('kv-cache')}>
          <span class="dot" class:dot-ok={kvHot > 0} class:dot-off={kvHot === 0}></span>
          <div class="sub-info">
            <span class="sub-name">KV Cache</span>
            <span class="sub-detail">{kvHot} hot + {kvWarm} warm minds · {fmt(kvUsed)} / {fmt(kvBudget)}</span>
            <span class="sub-url">{fmt(kvBytes)} total (incl. router)</span>
          </div>
          <span class="sub-arrow">›</span>
        </button>

        <button class="subsystem" class:sub-ok={stDiscourses > 0} on:click={() => nav('signal-atlas')}>
          <span class="dot" class:dot-ok={stDiscourses > 0} class:dot-off={stDiscourses === 0}></span>
          <div class="sub-info">
            <span class="sub-name">Signal Tracker</span>
            <span class="sub-detail">{stDiscourses} discourses tracked · {fmt(stBytes)}</span>
          </div>
          <span class="sub-arrow">›</span>
        </button>

        <button class="subsystem" class:sub-ok={compPredictors > 0}>
          <span class="dot" class:dot-ok={compPredictors > 0} class:dot-off={compPredictors === 0}></span>
          <div class="sub-info">
            <span class="sub-name">Competition</span>
            <span class="sub-detail">{compPredictors} predictors · {compOutcomes} outcomes · {fmt(compBytes)}</span>
          </div>
        </button>

        <button class="subsystem" class:sub-ok={ieLoaded}>
          <span class="dot" class:dot-ok={ieLoaded} class:dot-off={!ieLoaded}></span>
          <div class="sub-info">
            <span class="sub-name">Candle Engine</span>
            <span class="sub-detail">{ieLoaded ? 'Model loaded' : 'Not loaded'}</span>
          </div>
        </button>
      </div>
    </div>

    <!-- 6. Server Fleet -->
    <div class="card">
      <div class="card-header">
        <h2>Server Fleet</h2>
        <div class="header-actions">
          <button class="icon-btn" on:click={probeAll} disabled={probingAll || fleetServers.length === 0} title="Probe All">
            {probingAll ? '...' : 'Probe All'}
          </button>
          <button class="icon-btn" on:click={syncFleet} disabled={syncing} title="Sync with Lambda">
            {syncing ? '...' : 'Sync'}
          </button>
          <button class="icon-btn" on:click={loadServers} disabled={serversLoading} title="Refresh">&#x21bb;</button>
        </div>
      </div>
      <div class="card-body">
        {#if syncResult}<div class="sync-result">{syncResult}</div>{/if}
        {#if fleetServers.length === 0}
          <div class="empty-state">
            {#if remoteServer}
              Remote server shown above. <button class="link-btn" on:click={() => nav('deploy')}>Add more in Deploy</button>
            {:else}
              No servers configured. <button class="link-btn" on:click={() => nav('deploy')}>Add in Deploy</button>
            {/if}
          </div>
        {:else}
          {#each fleetServers as server}
            {@const host = server.host || server}
            {@const probe = serverProbeResults[host]}
            <div class="server-row">
              <div class="srv-info">
                <span class="srv-name">{server.name || host}</span>
                <span class="srv-host mono">{host}</span>
                {#if server.gpu}<span class="srv-gpu">{server.gpu}</span>{/if}
              </div>
              <div class="srv-actions">
                {#if probe}
                  {#if probe.ok}
                    <span class="badge badge-ok">{probe.latency_ms}ms{#if probe.model} · {probe.model}{/if}</span>
                  {:else}
                    <span class="badge badge-error" title={probe.error}>Down</span>
                  {/if}
                {/if}
                <button class="icon-btn" on:click={() => probeServer(server)} disabled={probingHost === host}>
                  {probingHost === host ? '...' : 'Probe'}
                </button>
              </div>
            </div>
          {/each}
        {/if}
      </div>
    </div>

    <!-- 7. Lambda Cloud -->
    <div class="card">
      <div class="card-header">
        <span class="dot" class:dot-ok={!!lambdaKey} class:dot-warn={!lambdaKey && !lambdaKeyLoading} class:dot-off={lambdaKeyLoading}></span>
        <h2>Lambda Cloud</h2>
      </div>
      <div class="card-body">
        {#if lambdaKeyLoading}
          <div class="row"><span class="lbl">API Key</span><span class="val muted">Checking...</span></div>
        {:else if lambdaKey}
          <div class="row"><span class="lbl">API Key</span><span class="val ok">Configured</span></div>
          <button class="action-btn" on:click={fetchLambdaInstances} disabled={lambdaInstancesLoading}>
            {lambdaInstancesLoading ? 'Fetching...' : 'Fetch Instances'}
          </button>
          {#if lambdaError}<div class="row"><span class="lbl">Error</span><span class="val error">{lambdaError}</span></div>{/if}
          {#if lambdaInstances}
            {#if Array.isArray(lambdaInstances) && lambdaInstances.length > 0}
              {#each lambdaInstances as inst}
                <div class="server-row">
                  <div class="srv-info">
                    <span class="srv-name">{inst.name || inst.id}</span>
                    <span class="srv-host mono">{inst.ip || 'No IP'}</span>
                    {#if inst.instance_type}<span class="srv-gpu">{inst.instance_type}</span>{/if}
                  </div>
                  <span class="badge" class:badge-ok={inst.status === 'active'} class:badge-warn={inst.status !== 'active'}>{inst.status}</span>
                </div>
              {/each}
            {:else}
              <div class="empty-state">No instances found.</div>
            {/if}
          {/if}
        {:else}
          <div class="row"><span class="lbl">API Key</span><span class="val warn">Not configured</span></div>
          <div class="empty-state"><button class="link-btn" on:click={() => nav('deploy')}>Set key in Deploy</button></div>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .health-page { padding: 24px; max-width: 1200px; margin: 0 auto; height: 100%; overflow-y: auto; }

  /* Header */
  .health-header { display: flex; justify-content: space-between; align-items: flex-start; margin-bottom: 16px; }
  .header-left h1 { font-size: 22px; color: var(--text-primary); margin: 0 0 2px 0; }
  .last-refresh { font-size: 11px; color: var(--text-disabled); }
  .refresh-all-btn { font-size: 12px; padding: 6px 16px; background: var(--accent-primary); border: none; border-radius: 6px; color: #fff; cursor: pointer; font-weight: 600; }
  .refresh-all-btn:hover { opacity: 0.85; }
  .refresh-all-btn:disabled { opacity: 0.5; cursor: default; }

  /* Overall bar */
  .overall-bar { display: flex; justify-content: space-between; align-items: center; padding: 12px 16px; background: var(--bg-secondary); border: 1px solid var(--border-primary); border-radius: 10px; margin-bottom: 16px; }
  .bar-ok { border-color: rgba(76, 175, 80, 0.3); }
  .bar-warn { border-color: rgba(255, 170, 0, 0.3); }
  .bar-error { border-color: rgba(244, 68, 68, 0.3); }
  .overall-left { display: flex; align-items: center; gap: 10px; }
  .overall-dot { width: 10px; height: 10px; }
  .overall-label { font-size: 14px; font-weight: 600; color: var(--text-primary); }
  .overall-counts { display: flex; gap: 12px; }
  .count { font-size: 12px; font-weight: 600; }
  .count-ok { color: var(--accent-success); }
  .count-warn { color: var(--accent-warning); }
  .count-error { color: var(--accent-error); }
  .count-off { color: var(--text-disabled); }

  /* Grid */
  .cards-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
  .card { background: var(--bg-secondary); border: 1px solid var(--border-primary); border-radius: 10px; overflow: hidden; }
  .card-wide { grid-column: 1 / -1; }
  .card-ok { border-color: rgba(76, 175, 80, 0.3); }
  .card-warn { border-color: rgba(255, 170, 0, 0.3); }
  .card-error { border-color: rgba(244, 68, 68, 0.2); }

  .card-header { display: flex; align-items: center; gap: 8px; padding: 12px 16px; border-bottom: 1px solid var(--border-primary); }
  .card-header h2 { font-size: 14px; font-weight: 600; color: var(--text-primary); margin: 0; flex: 1; }
  .header-actions { display: flex; gap: 6px; }
  .host-tag { font-size: 10px; color: var(--text-disabled); padding: 2px 6px; background: var(--bg-tertiary); border-radius: 3px; }

  .card-body { padding: 14px 16px; }

  /* Rows */
  .row { display: flex; justify-content: space-between; align-items: center; padding: 3px 0; font-size: 13px; }
  .total-row { border-top: 1px solid var(--border-primary); padding-top: 6px; margin-top: 4px; }
  .lbl { color: var(--text-muted); }
  .val { color: var(--text-primary); font-weight: 500; }
  .val.ok { color: var(--accent-success); }
  .val.error { color: var(--accent-error); }
  .val.warn { color: var(--accent-warning); }
  .val.muted { color: var(--text-muted); font-weight: 400; }
  .val.sm { font-size: 11px; }
  .mono { font-family: 'SF Mono', 'Fira Code', monospace; font-size: 12px; }

  .sep { height: 1px; background: var(--border-primary); margin: 8px 0; }

  /* Dots */
  .dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; background: var(--text-disabled); flex-shrink: 0; }
  .dot-ok { background: var(--accent-success); box-shadow: 0 0 6px rgba(76, 175, 80, 0.5); }
  .dot-error { background: var(--accent-error); box-shadow: 0 0 6px rgba(244, 68, 68, 0.5); }
  .dot-warn { background: var(--accent-warning); box-shadow: 0 0 6px rgba(255, 170, 0, 0.5); }
  .dot-off { background: var(--text-disabled); }

  /* Progress bar */
  .progress-bar { height: 4px; background: var(--bg-tertiary); border-radius: 2px; margin: 6px 0 2px; overflow: hidden; }
  .progress-fill { height: 100%; border-radius: 2px; transition: width 0.5s ease; }

  /* Subsystem grid */
  .subsystem-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 10px; }
  .subsystem { display: flex; align-items: flex-start; gap: 10px; padding: 12px; background: var(--bg-tertiary); border: 1px solid transparent; border-radius: 8px; cursor: pointer; transition: all 0.15s; text-align: left; width: 100%; color: inherit; }
  .subsystem:hover { border-color: var(--border-secondary); background: var(--bg-hover); }
  .sub-ok { border-color: rgba(76, 175, 80, 0.15); }
  .sub-warn { border-color: rgba(255, 170, 0, 0.15); }
  .subsystem .dot { margin-top: 4px; }
  .sub-info { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  .sub-name { font-size: 13px; color: var(--text-primary); font-weight: 500; }
  .sub-detail { font-size: 11px; color: var(--text-muted); }
  .sub-url { font-size: 10px; color: var(--text-disabled); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub-arrow { color: var(--text-disabled); font-size: 18px; margin-top: 2px; }

  /* Server rows */
  .server-row { display: flex; justify-content: space-between; align-items: center; padding: 8px 0; border-bottom: 1px solid var(--border-primary); }
  .server-row:last-child { border-bottom: none; }
  .srv-info { display: flex; flex-direction: column; gap: 2px; }
  .srv-name { font-size: 13px; color: var(--text-primary); font-weight: 500; }
  .srv-host { font-size: 11px; color: var(--text-muted); }
  .srv-gpu { font-size: 10px; color: var(--text-disabled); }
  .srv-actions { display: flex; align-items: center; gap: 8px; }

  /* Badges */
  .badge { font-size: 10px; padding: 2px 8px; border-radius: 4px; font-weight: 600; text-transform: uppercase; }
  .badge-ok { background: rgba(76, 175, 80, 0.15); color: var(--accent-success); }
  .badge-error { background: rgba(244, 68, 68, 0.15); color: var(--accent-error); }
  .badge-warn { background: rgba(255, 170, 0, 0.15); color: var(--accent-warning); }
  .badge-info { background: rgba(68, 170, 153, 0.15); color: var(--accent-primary); }

  /* Buttons */
  .icon-btn { font-size: 11px; padding: 4px 10px; background: var(--bg-tertiary); border: 1px solid var(--border-secondary); border-radius: 4px; color: var(--text-muted); cursor: pointer; transition: all 0.15s; }
  .icon-btn:hover { background: var(--bg-hover); color: var(--text-primary); }
  .icon-btn:disabled { opacity: 0.5; cursor: default; }
  .action-btn { font-size: 11px; padding: 6px 12px; margin-top: 8px; width: 100%; text-align: center; background: var(--bg-tertiary); border: 1px solid var(--border-secondary); border-radius: 4px; color: var(--text-muted); cursor: pointer; }
  .action-btn:hover { background: var(--bg-hover); color: var(--text-primary); }
  .action-btn:disabled { opacity: 0.5; cursor: default; }
  .link-btn { background: none; border: none; color: var(--accent-primary); cursor: pointer; font-size: inherit; text-decoration: underline; padding: 0; }
  .empty-state { font-size: 12px; color: var(--text-disabled); padding: 12px 0; text-align: center; }
  .sync-result { font-size: 11px; color: var(--text-muted); padding: 6px 8px; margin-bottom: 8px; background: var(--bg-tertiary); border-radius: 4px; }
</style>
