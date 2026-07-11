<script>
  /**
   * Torch Tuner — GUI equivalent of `torch-tuner session` REPL.
   *
   * Two-column layout: chat (left) + signal sidebar (right).
   * Status bar top, action bar bottom.
   */

  import { onMount, onDestroy } from 'svelte';
  import { ttProbe, ttConnect, ttGetStatus, ttSetServerUrl, ttGetServerUrl, ttReset, ttGetDaConfig, ttGetSignalConfig, ttSetSignalConfig, ttSetSignalLevel, ttSetExtractionDepth, ttGetExtractionDepth } from '../lib/torchTunerApi.js';
  import { deployListServers } from '../lib/deployApi.js';
  import { ZONE_COLORS } from '../lib/zoneConstants.js';
  import { currentView, torchTunerTurns, torchTunerConnected } from '../lib/stores.js';

  import ChatPanel from './torch-tuner/ChatPanel.svelte';
  import SignalHistory from './torch-tuner/SignalHistory.svelte';
  import LayerReport from './torch-tuner/LayerReport.svelte';
  import SignalExplorer from './torch-tuner/SignalExplorer.svelte';
  import ActionBar from './torch-tuner/ActionBar.svelte';
  import SessionBrowser from './torch-tuner/SessionBrowser.svelte';
  import SignalLevelBar from './torch-tuner/SignalLevelBar.svelte';


  let connected = false;
  let connecting = false;
  let connectError = null;
  let sessionId = '';
  let modelName = null;
  let turns = [];
  let threshold = 0.10;
  let kFactor = 1.5;
  let asking = false;
  let serverUrl = '';
  let editingUrl = false;
  let urlInput = '';
  let resetting = false;
  let sessionBrowserOpen = false;

  async function handleSessionLoaded(e) {
    const { sessionId: sid, model } = e.detail;
    sessionId = sid;
    modelName = model;
    sessionBrowserOpen = false;
    // Fetch all turns from backend (already loaded by tt_load_saved_session)
    try {
      const { ttGetAllTurns } = await import('../lib/torchTunerApi.js');
      turns = await ttGetAllTurns();
      torchTunerTurns.set(turns);
      await refreshStatus();
    } catch (e) {
      console.error('Failed to fetch loaded turns:', e);
    }
  }

  // Granular signal extraction config
  let sigConfig = {
    kv_cache: true,
    signal_mode: 'zones',
    logprobs: true,
    top_logprobs: 5,
    layer_step: 1,
    tensor_cap: 0,
    attention: true,
    residual: true,
    gate: false,
    rmsnorm: false,
    q_proj: false,
    logit_lens: false,
    entropy_lens: false,
    spectral: false,
  };
  let sigPreset = 'standard'; // which preset matches current config (or 'custom')
  let sigDepth = 'summary';  // extraction depth (how much data per signal)
  let sigPanelOpen = false;

  const SIGNAL_PRESETS = [
    { key: 'minimal',  label: 'Min' },
    { key: 'light',    label: 'Light' },
    { key: 'standard', label: 'Std' },
    { key: 'full',     label: 'Full' },
    { key: 'research', label: 'Research' },
  ];

  async function applyPreset(level) {
    try {
      sigConfig = await ttSetSignalLevel(level);
      sigPreset = level;
    } catch (e) { console.warn('Failed to set signal level:', e); }
  }

  async function updateConfig() {
    try {
      sigPreset = await ttSetSignalConfig(sigConfig);
    } catch (e) { console.warn('Failed to set signal config:', e); }
  }

  async function applyDepth(depth) {
    try {
      await ttSetExtractionDepth(depth);
      sigDepth = depth;
    } catch (e) { console.warn('Failed to set extraction depth:', e); }
  }

  // Dynamic server list — discovered from deploy manifest + local MLX detection.
  // Servers are probed on load; only live servers are shown (dead ones are filtered out).
  let servers = [];
  let probeResults = {}; // url → TtProbeResult
  let probing = false;

  async function loadServers() {
    const candidates = [];
    // Always check local MLX
    candidates.push({ label: 'Local MLX', url: 'http://127.0.0.1:8741', source: 'builtin' });
    // Add fleet/conduct servers
    try {
      const fleet = await deployListServers();
      for (const s of fleet) {
        const url = `http://${s.host}:${s.port}`;
        if (!candidates.some(c => c.url === url)) {
          candidates.push({
            label: `${s.name} (${s.gpu || 'GPU'})`,
            url,
            source: s.source,
          });
        }
      }
    } catch {}
    // Probe all candidates in parallel
    probing = true;
    const results = {};
    await Promise.all(candidates.map(async (s) => {
      try {
        results[s.url] = await ttProbe(s.url);
      } catch (e) {
        results[s.url] = { url: s.url, online: false, has_health: false, error: e.toString() };
      }
    }));
    probeResults = results;
    probing = false;
    // Only show servers that are actually alive (or the currently selected one)
    servers = candidates.filter(s => {
      const p = results[s.url];
      return (p && (p.online || p.has_health)) || s.url === serverUrl;
    });
  }

  async function probeAllServers() {
    await loadServers();
  }

  function probeStatus(url) {
    const p = probeResults[url];
    if (!p) return 'unknown';
    if (p.has_health) return 'healthy';
    if (p.online) return 'partial';
    return 'offline';
  }

  function probeSummary(url) {
    const p = probeResults[url];
    if (!p) return '';
    if (p.has_health) return p.model_name ? `Model: ${p.model_name}` : 'Healthy';
    if (p.online) {
      const missing = (p.endpoints || []).filter(e => !e.available).map(e => e.path);
      if (missing.length > 0) return `Online — missing: ${missing.join(', ')}`;
      return `Online (HTTP ${p.http_status || '?'}) — no /health endpoint`;
    }
    return p.error || 'Unreachable';
  }

  function presetLabel(url) {
    const s = servers.find(s => s.url === url);
    return s ? s.label : 'Custom';
  }

  // Sidebar tab
  let sidebarTab = 'layers'; // 'layers' | 'signals' | 'status'

  // Status data (refreshed periodically)
  let status = null;

  function shortModelName(name) {
    if (!name) return 'Unknown';
    const base = name.split('/').pop() || name;
    return base
      .replace(/-Instruct/i, '')
      .replace(/-(\d+)bit/i, '')
      .replace(/[-_]?(bf16|fp16|4bit|8bit|awq|gptq|gguf|mlx)/gi, '')
      .replace(/-/g, ' ')
      .replace(/\s+/g, ' ')
      .trim();
  }

  async function connect() {
    connecting = true;
    connectError = null;
    try {
      const result = await ttConnect();
      connected = true;
      torchTunerConnected.set(true);
      sessionId = result.session_id;
      modelName = result.model_name;
      // Update probe result for this server to healthy
      probeResults = { ...probeResults, [serverUrl]: { url: serverUrl, online: true, has_health: true, model_name: result.model_name, endpoints: [] } };
      try {
        const cfg = await ttGetDaConfig();
        kFactor = cfg.k_factor;
      } catch {}
    } catch (e) {
      connectError = e.toString();
      // Probe to get detailed status (what's online, what's missing)
      try {
        const probe = await ttProbe(serverUrl);
        probeResults = { ...probeResults, [serverUrl]: probe };
      } catch {}
    } finally {
      connecting = false;
    }
  }

  async function resetSession() {
    resetting = true;
    try {
      const newId = await ttReset();
      turns = [];
      torchTunerTurns.set([]);
      sessionId = newId;
      status = null;
      connectError = null;
    } catch (e) {
      console.error('Reset failed:', e);
    } finally {
      resetting = false;
    }
  }

  function startEditUrl() {
    urlInput = serverUrl;
    editingUrl = true;
  }

  async function saveUrl() {
    const newUrl = urlInput.trim();
    if (!newUrl) return;
    try {
      await ttSetServerUrl(newUrl);
      serverUrl = newUrl;
      editingUrl = false;
      connected = false;
      connectError = null;
      await connect();
    } catch (e) {
      connectError = e.toString();
    }
  }

  function cancelEditUrl() {
    editingUrl = false;
  }

  function handleUrlKeydown(e) {
    if (e.key === 'Enter') saveUrl();
    if (e.key === 'Escape') cancelEditUrl();
  }

  function handleTurn(e) {
    turns = [...turns, e.detail];
    if (turns.length > 1000) turns = turns.slice(-1000);
    torchTunerTurns.set(turns);
    refreshStatus();
  }

  function handleError(e) {
    console.error('[Torch Tuner]', e.detail);
  }

  async function refreshStatus() {
    try {
      status = await ttGetStatus();
    } catch {
      // ignore
    }
  }

  async function refreshAll() {
    // Full reconnect: auto-saves + clears backend session, resets frontend
    turns = [];
    torchTunerTurns.set([]);
    torchTunerConnected.set(false);
    status = null;
    connectError = null;
    connected = false;
    await connect();
  }

  function handleThresholdChanged(e) {
    threshold = e.detail;
  }

  // Cmd+R — data refresh (prevent webview page reload)
  function handleKeydown(e) {
    if ((e.metaKey || e.ctrlKey) && e.key === 'r') {
      e.preventDefault();
      refreshAll();
    }
  }

  $: avgDa = turns.length > 0
    ? turns.reduce((sum, t) => sum + t.da, 0) / turns.length
    : 0;
  $: highCount = turns.filter(t => (t.da_z ?? 0) > kFactor).length;

  function fmtSig(v) {
    if (v == null) return '—';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.01) return v.toFixed(5);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(6);
    return v.toExponential(2);
  }

  // DA is always red — it's the dopamine zone color
  function avgDaColor(_da) {
    return '#f87171';
  }

  function handleGlobalRefresh() {
    if (connected) refreshAll();
  }

  // Defer heavy init (HTTP connect, config fetches) until view is visible.
  // TorchTuner is always mounted (keep-alive) — without this, it blocks startup.
  let ttInitDone = false;
  async function initIfNeeded() {
    if (ttInitDone) return;
    ttInitDone = true;
    try { serverUrl = await ttGetServerUrl(); } catch {}
    try {
      sigConfig = await ttGetSignalConfig();
      sigPreset = sigConfig ? (
        !sigConfig.kv_cache && !sigConfig.logprobs ? 'minimal' :
        sigConfig.kv_cache && !sigConfig.logprobs && sigConfig.signal_mode === 'zones' ? 'light' :
        sigConfig.kv_cache && sigConfig.logprobs && sigConfig.top_logprobs === 5 && sigConfig.signal_mode === 'zones' && sigConfig.attention && sigConfig.residual && !sigConfig.gate ? 'standard' :
        sigConfig.kv_cache && sigConfig.logprobs && sigConfig.top_logprobs === 10 && sigConfig.signal_mode === 'heads' && !sigConfig.logit_lens && sigConfig.q_proj ? 'full' :
        sigConfig.kv_cache && sigConfig.logprobs && sigConfig.logit_lens ? 'research' :
        'custom'
      ) : 'standard';
    } catch {}
    try { sigDepth = await ttGetExtractionDepth(); } catch {}
    // Discover + probe servers, then connect
    await loadServers();
    connect();
  }

  // Re-sync server URL every time we navigate to this view.
  // The Deploy page can change the backend URL while we're not visible.
  async function syncServerUrl() {
    try {
      const url = await ttGetServerUrl();
      if (url !== serverUrl) {
        serverUrl = url;
        connected = false;
        torchTunerConnected.set(false);
        connectError = null;
        connect();
      }
    } catch {}
  }

  const unsubTtView = currentView.subscribe(v => {
    if (v === 'torch-tuner') {
      if (!ttInitDone) {
        initIfNeeded();
      } else {
        syncServerUrl();
      }
    }
  });

  onMount(() => {
    window.addEventListener('keydown', handleKeydown);
    window.addEventListener('socratic-refresh', handleGlobalRefresh);
  });

  onDestroy(() => {
    unsubTtView();
    window.removeEventListener('keydown', handleKeydown);
    window.removeEventListener('socratic-refresh', handleGlobalRefresh);
  });
</script>

<div class="torch-tuner">
  <!-- Status Bar -->
  <div class="status-bar">
    <div class="status-left">
      {#if editingUrl}
        <!-- svelte-ignore a11y-autofocus -->
        <input
          class="url-input"
          type="text"
          bind:value={urlInput}
          on:keydown={handleUrlKeydown}
          placeholder="http://host:port"
          autofocus
        />
        <button class="url-btn save" on:click={saveUrl}>Go</button>
        <button class="url-btn cancel" on:click={cancelEditUrl}>Cancel</button>
      {:else}
        <div class="server-presets">
          {#if servers.length === 0 && !probing}
            <span class="no-servers">No servers detected</span>
          {/if}
          {#each servers as srv}
            {@const status = probeStatus(srv.url)}
            <button
              class="preset-btn"
              class:active={serverUrl === srv.url}
              class:srv-offline={status === 'offline'}
              on:click={() => { urlInput = srv.url; saveUrl(); }}
              title={probeSummary(srv.url) || srv.url}
            ><span class="probe-dot {status}"></span>{srv.label}</button>
          {/each}
          <button
            class="preset-btn"
            class:active={!servers.some(s => s.url === serverUrl)}
            on:click={startEditUrl}
          >Custom</button>
          <button
            class="preset-btn discover"
            on:click={loadServers}
            disabled={probing}
            title="Discover and probe servers"
          >{probing ? '...' : 'Probe'}</button>
        </div>
        <span class="bar-sep"></span>
        <SignalLevelBar preset={sigPreset} depth={sigDepth} expanded={sigPanelOpen}
          on:presetChange={(e) => applyPreset(e.detail)}
          on:depthChange={(e) => applyDepth(e.detail)}
          on:expandToggle={() => sigPanelOpen = !sigPanelOpen} />
        {#if connected}
          <span class="dot connected"></span>
          <span class="model">{shortModelName(modelName)}</span>
          <span class="sep">|</span>
          <span class="session">{sessionId}</span>
        {:else if connecting}
          <span class="dot connecting"></span>
          <span>Connecting...</span>
        {:else}
          <span class="dot disconnected"></span>
          {#if connectError}
            {@const probe = probeResults[serverUrl]}
            {#if probe && probe.online && !probe.has_health}
              <span class="error-text warn">Server online — missing /health</span>
              {#if probe.endpoints?.length}
                <span class="endpoint-list">
                  {#each probe.endpoints as ep}
                    <span class="ep" class:ok={ep.available} class:miss={!ep.available}>{ep.path}</span>
                  {/each}
                </span>
              {/if}
            {:else}
              <span class="error-text">{connectError}</span>
            {/if}
          {/if}
          <button class="retry-btn" on:click={connect}>Connect</button>
        {/if}
      {/if}
    </div>
    <div class="status-right">
      {#if turns.length > 0}
        <span class="stat">DA: <strong style="color: {avgDaColor(avgDa)}">{fmtSig(avgDa)}</strong></span>
        <span class="sep">|</span>
        <span class="stat">Turns: <strong>{turns.length}</strong></span>
        <span class="sep">|</span>
        <span class="stat">&gt;{kFactor.toFixed(1)}σ: <strong style="color: #f87171">{highCount}/{turns.length}</strong></span>
        <span class="sep">|</span>
      {/if}
      <button class="icon-btn" on:click={refreshAll} title="Refresh (Cmd+R)">&#x21bb;</button>
      <button class="icon-btn reset" on:click={resetSession} disabled={resetting} title="Reset session">
        {resetting ? '...' : 'Reset'}
      </button>
    </div>
  </div>

  <!-- Signal config panel (expandable) -->
  {#if sigPanelOpen}
    <div class="sig-panel">
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.kv_cache} on:change={updateConfig} />
        <span>KV cache</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.logprobs} on:change={updateConfig} />
        <span>Logprobs</span>
      </label>
      <label class="sig-select">
        <span>Mode</span>
        <select bind:value={sigConfig.signal_mode} on:change={updateConfig} disabled={!sigConfig.kv_cache}>
          <option value="zones">Zones</option>
          <option value="heads">Heads</option>
        </select>
      </label>
      <label class="sig-range">
        <span>Top-K</span>
        <input type="range" min="1" max="20" bind:value={sigConfig.top_logprobs} on:change={updateConfig} disabled={!sigConfig.logprobs} />
        <span class="sig-val">{sigConfig.top_logprobs}</span>
      </label>
      <label class="sig-range">
        <span>Layer step</span>
        <input type="range" min="1" max="8" bind:value={sigConfig.layer_step} on:change={updateConfig} disabled={!sigConfig.kv_cache} />
        <span class="sig-val">{sigConfig.layer_step === 1 ? 'all' : `1/${sigConfig.layer_step}`}</span>
      </label>
      <label class="sig-range">
        <span>Tensor cap</span>
        <select bind:value={sigConfig.tensor_cap} on:change={updateConfig} disabled={!sigConfig.kv_cache}>
          <option value={0}>Default</option>
          <option value={131072}>128K</option>
          <option value={262144}>256K</option>
          <option value={524288}>512K</option>
          <option value={1048576}>1M</option>
        </select>
      </label>
      <span class="sig-divider"></span>
      <span class="sig-group-label">Forward Pass</span>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.attention} on:change={updateConfig} />
        <span>Attention</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.residual} on:change={updateConfig} />
        <span>Residual</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.gate} on:change={updateConfig} />
        <span>MLP Gates</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.rmsnorm} on:change={updateConfig} />
        <span>RMSNorm</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.q_proj} on:change={updateConfig} />
        <span>Q Proj</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.logit_lens} on:change={updateConfig} title="High cost — projects hidden states through unembedding matrix" />
        <span>Logit Lens</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.entropy_lens} on:change={updateConfig} title="Entropy lens — Shannon entropy of per-layer logit distributions" />
        <span>Entropy Lens</span>
      </label>
      <label class="sig-toggle">
        <input type="checkbox" bind:checked={sigConfig.spectral} on:change={updateConfig} title="Spectral — FFT analysis of residual vectors" />
        <span>Spectral</span>
      </label>
      {#if sigPreset === 'custom'}
        <span class="sig-custom-badge">Custom</span>
      {/if}
    </div>
  {/if}

  <!-- Main content: two columns -->
  <div class="main-content">
    <!-- Chat panel (left, 60%) -->
    <div class="chat-column">
      <ChatPanel
        {turns}
        {connected}
        {kFactor}
        {sigConfig}
        bind:asking
        on:turn={handleTurn}
        on:error={handleError}
      />
    </div>

    <!-- Sidebar (right, 40%) -->
    <div class="sidebar-column">
      <div class="sidebar-tabs">
        <button class:active={sidebarTab === 'layers'} on:click={() => sidebarTab = 'layers'}>Layers</button>
        <button class:active={sidebarTab === 'signals'} on:click={() => sidebarTab = 'signals'}>Signals</button>
        <button class:active={sidebarTab === 'explorer'} on:click={() => sidebarTab = 'explorer'}>Explorer</button>
        <button class:active={sidebarTab === 'status'} on:click={() => sidebarTab = 'status'}>Status</button>
      </div>

      <div class="sidebar-content">
        {#if sidebarTab === 'signals'}
          <SignalHistory {turns} {threshold} />
        {:else if sidebarTab === 'layers'}
          <LayerReport {turns} />
        {:else if sidebarTab === 'explorer'}
          <SignalExplorer {turns} />
        {:else if sidebarTab === 'status'}
          <div class="status-panel">
            {#if status}
              <div class="status-grid">
                <div class="status-item">
                  <span class="label">Session</span>
                  <span class="value">{status.session_id}</span>
                </div>
                <div class="status-item">
                  <span class="label">Model</span>
                  <span class="value">{status.model_name || 'unknown'}</span>
                </div>
                <div class="status-item">
                  <span class="label">Turns</span>
                  <span class="value">{status.turn_count}</span>
                </div>
                <div class="status-item">
                  <span class="label">DA Baseline</span>
                  <span class="value" style="color: {avgDaColor(status.avg_da)}; font-weight: bold">{fmtSig(status.da_mean)} ± {fmtSig(status.da_stddev)}</span>
                </div>
                <div class="status-item">
                  <span class="label">&gt;{(status.k_factor || kFactor).toFixed(1)}σ Turns</span>
                  <span class="value">{status.high_count}/{status.turn_count}</span>
                </div>
                <div class="status-item">
                  <span class="label">Sensitivity</span>
                  <span class="value">{(status.k_factor || kFactor).toFixed(1)}σ</span>
                </div>
                <div class="status-item">
                  <span class="label">Avg Speed</span>
                  <span class="value">{status.avg_tps.toFixed(1)} tok/s</span>
                </div>
                <div class="status-item">
                  <span class="label">Total Time</span>
                  <span class="value">{status.total_time.toFixed(1)}s</span>
                </div>
                <div class="status-item">
                  <span class="label">Trained</span>
                  <span class="value">{status.trained ? 'Yes' : 'No'}</span>
                </div>
                {#if status.trend}
                  <div class="status-item">
                    <span class="label">DA Trend</span>
                    <span class="value trend"
                      class:up={status.trend === 'up'}
                      class:down={status.trend === 'down'}
                    >
                      {status.trend} ({status.trend_delta > 0 ? '+' : ''}{status.trend_delta.toFixed(3)})
                    </span>
                  </div>
                {/if}
              </div>

              {#if status.zone_trends.length > 0}
                <h4>Zone Evolution</h4>
                <div class="zone-trends">
                  {#each status.zone_trends as zt}
                    <div class="zone-trend" style="border-left-color: {ZONE_COLORS[zt.name]}">
                      <span class="zt-name" style="color: {ZONE_COLORS[zt.name]}">{zt.name}</span>
                      <span class="zt-delta" class:positive={zt.delta_pct > 0} class:negative={zt.delta_pct < 0}>
                        {zt.delta_pct > 0 ? '+' : ''}{zt.delta_pct.toFixed(1)}%
                      </span>
                    </div>
                  {/each}
                </div>
              {/if}
            {:else}
              <div class="empty">Ask some questions to see status.</div>
            {/if}
          </div>
        {/if}
      </div>
    </div>
  </div>

  <!-- Session browser (expandable above action bar) -->
  <SessionBrowser
    bind:open={sessionBrowserOpen}
    on:sessionLoaded={handleSessionLoaded}
  />

  <!-- Action bar -->
  <ActionBar
    {connected}
    {turns}
    {threshold}
    {kFactor}
    on:thresholdChanged={handleThresholdChanged}
    on:kFactorChanged={(e) => kFactor = e.detail}
    on:trained
    on:openSessions={() => sessionBrowserOpen = !sessionBrowserOpen}
  />
</div>

<style>
  .torch-tuner {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary);
  }

  /* Status bar */
  .status-bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 16px;
    border-bottom: 1px solid var(--border-primary);
    background: var(--bg-secondary);
    font-size: 12px;
  }

  .status-left, .status-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .dot.connected { background: #4ade80; box-shadow: 0 0 6px #4ade80; }
  .dot.connecting { background: #facc15; animation: pulse 1s infinite; }
  .dot.disconnected { background: #666; }

  @keyframes pulse {
    0%, 100% { opacity: 0.4; }
    50% { opacity: 1; }
  }

  .model {
    font-weight: bold;
    color: var(--text-primary);
  }

  .session {
    color: var(--text-disabled);
    font-family: monospace;
    font-size: 11px;
  }

  .sep {
    color: var(--text-disabled);
  }

  .error-text {
    color: var(--accent-error);
    font-size: 10px;
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .retry-btn {
    padding: 3px 10px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--accent-primary);
    font-size: 11px;
    cursor: pointer;
  }

  .icon-btn {
    padding: 3px 8px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--text-muted);
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .icon-btn:hover {
    background: var(--bg-elevated);
    color: var(--text-primary);
  }

  .icon-btn.reset {
    color: #f87171;
    border-color: rgba(248, 113, 113, 0.3);
    font-size: 10px;
    font-weight: bold;
  }

  .icon-btn.reset:hover {
    background: rgba(248, 113, 113, 0.1);
  }

  .icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .server-presets {
    display: flex;
    border-radius: 3px;
    overflow: hidden;
    border: 1px solid var(--border-secondary);
    margin-right: 8px;
  }

  .preset-btn {
    font-size: 9px;
    padding: 2px 8px;
    border: none;
    border-right: 1px solid var(--border-secondary);
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
    transition: all 0.15s;
  }

  .preset-btn:last-child { border-right: none; }
  .preset-btn:hover { color: var(--text-primary); background: var(--bg-hover); }

  .preset-btn.active {
    background: rgba(74, 222, 128, 0.12);
    color: #4ade80;
  }

  .preset-btn .probe-dot {
    display: inline-block;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    margin-right: 4px;
    vertical-align: middle;
    background: #555;
  }
  .probe-dot.healthy { background: #4ade80; }
  .probe-dot.partial { background: #facc15; }
  .probe-dot.offline { background: #f87171; }
  .probe-dot.unknown { background: #555; }

  .preset-btn.srv-offline {
    opacity: 0.4;
    text-decoration: line-through;
  }

  .no-servers {
    font-size: 10px;
    color: var(--text-disabled);
    padding: 0 4px;
    font-style: italic;
  }

  .preset-btn.discover {
    color: #818cf8;
    border-left: 1px solid var(--border-secondary);
    margin-left: 2px;
  }
  .preset-btn.discover:hover {
    color: #a5b4fc;
    background: rgba(129, 140, 248, 0.12);
  }

  .error-text.warn {
    color: #facc15;
  }

  .endpoint-list {
    display: inline-flex;
    gap: 3px;
    margin-left: 4px;
    font-size: 8px;
    font-family: monospace;
  }
  .endpoint-list .ep {
    padding: 0 3px;
    border-radius: 2px;
  }
  .endpoint-list .ep.ok {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.1);
  }
  .endpoint-list .ep.miss {
    color: #f87171;
    background: rgba(248, 113, 113, 0.1);
    text-decoration: line-through;
  }

  .bar-sep {
    width: 1px;
    height: 14px;
    background: var(--border-secondary);
    margin: 0 4px;
    flex-shrink: 0;
  }

  .sig-panel {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 4px 12px;
    background: var(--bg-tertiary);
    border-bottom: 1px solid var(--border-primary);
    font-family: monospace;
    font-size: 9px;
    flex-wrap: wrap;
  }

  .sig-toggle {
    display: flex;
    align-items: center;
    gap: 3px;
    cursor: pointer;
    color: var(--text-secondary);
  }

  .sig-toggle input[type="checkbox"] {
    width: 12px;
    height: 12px;
    accent-color: #60a5fa;
    cursor: pointer;
  }

  .sig-select, .sig-range {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--text-muted);
  }

  .sig-select select, .sig-range select {
    font-size: 9px;
    font-family: monospace;
    background: var(--bg-input);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--text-primary);
    padding: 1px 4px;
  }

  .sig-range input[type="range"] {
    width: 60px;
    height: 10px;
    accent-color: #60a5fa;
    cursor: pointer;
  }

  .sig-range input:disabled, .sig-select select:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .sig-val {
    font-variant-numeric: tabular-nums;
    color: #60a5fa;
    min-width: 20px;
    text-align: right;
  }

  .sig-divider {
    width: 1px;
    height: 12px;
    background: var(--border-secondary);
    flex-shrink: 0;
  }

  .sig-group-label {
    font-size: 8px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--text-disabled);
    font-weight: 600;
  }

  .sig-custom-badge {
    font-size: 8px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    padding: 1px 5px;
    border-radius: 3px;
    background: rgba(250, 204, 21, 0.12);
    color: #facc15;
    margin-left: auto;
  }

  .url-input {
    background: var(--bg-input);
    border: 1px solid var(--accent-primary);
    border-radius: 3px;
    padding: 2px 8px;
    color: var(--text-primary);
    font-family: monospace;
    font-size: 11px;
    width: 260px;
    outline: none;
  }

  .url-btn {
    padding: 2px 8px;
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    font-size: 10px;
    cursor: pointer;
  }

  .url-btn.save {
    background: var(--accent-primary);
    color: var(--bg-primary);
    border-color: var(--accent-primary);
  }

  .url-btn.cancel {
    background: var(--bg-tertiary);
    color: var(--text-muted);
  }

  .stat {
    color: var(--text-muted);
    font-family: monospace;
    font-size: 11px;
  }

  .stat strong {
    color: var(--text-primary);
  }

  /* Main content */
  .main-content {
    flex: 1;
    display: flex;
    gap: 1px;
    min-height: 0;
    background: var(--border-primary);
  }

  .chat-column {
    flex: 6;
    min-width: 0;
  }

  .sidebar-column {
    flex: 4;
    display: flex;
    flex-direction: column;
    background: var(--bg-secondary);
    min-width: 0;
  }

  .sidebar-tabs {
    display: flex;
    border-bottom: 1px solid var(--border-primary);
  }

  .sidebar-tabs button {
    flex: 1;
    padding: 8px;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    color: var(--text-muted);
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .sidebar-tabs button:hover {
    color: var(--text-secondary);
    background: var(--bg-hover);
  }

  .sidebar-tabs button.active {
    color: var(--accent-primary);
    border-bottom-color: var(--accent-primary);
  }

  .sidebar-content {
    flex: 1;
    overflow: auto;
    padding: 12px;
  }

  /* Status panel */
  .status-panel h4 {
    margin: 16px 0 8px 0;
    font-size: 12px;
    color: var(--text-primary);
  }

  .status-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .status-item {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px 8px;
    background: var(--bg-tertiary);
    border-radius: 4px;
  }

  .status-item .label {
    font-size: 9px;
    color: var(--text-disabled);
    text-transform: uppercase;
  }

  .status-item .value {
    font-size: 12px;
    color: var(--text-secondary);
    font-family: monospace;
  }

  .trend.up { color: #4ade80; }
  .trend.down { color: #f87171; }

  .zone-trends {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .zone-trend {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 4px 8px;
    border-left: 3px solid;
    background: var(--bg-tertiary);
    border-radius: 3px;
    font-size: 11px;
    font-family: monospace;
  }

  .zt-name { font-weight: bold; }
  .zt-delta.positive { color: #4ade80; }
  .zt-delta.negative { color: #f87171; }

  .empty {
    color: var(--text-disabled);
    font-size: 12px;
    text-align: center;
    padding: 30px;
  }
</style>
