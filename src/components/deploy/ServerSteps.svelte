<script>
  import { createEventDispatcher } from 'svelte';
  import {
    deployStatus, deployRun, deployInit, deployVerify,
    deployStop, deployRestart, deployRemoveServer
  } from '../../lib/deployApi.js';
  import { ttSetServerUrl } from '../../lib/torchTunerApi.js';

  const dispatch = createEventDispatcher();

  export let host;
  export let port = 8000;

  // Step states: 'idle' | 'running' | 'done' | 'error'
  let statusStep  = { state: 'idle', info: null, error: null };
  let verifyStep   = { state: 'idle', info: null, error: null };
  let activateStep = { state: 'idle', info: null, error: null };

  let showControls = false;
  let controlRunning = '';

  // Reset when host changes
  $: if (host) {
    statusStep  = { state: 'idle', info: null, error: null };
    verifyStep   = { state: 'idle', info: null, error: null };
    activateStep = { state: 'idle', info: null, error: null };
    showControls = false;
    controlRunning = '';
  }

  // --- Parsing (from DeployActions) ---

  function parseStatusOutput(raw) {
    if (!raw) return null;
    const info = { hostname: null, arch: null, gpu: null, gpuMem: null, gpuTemp: null, serverRunning: false, pid: null, model: null };
    for (const line of raw.split('\n')) {
      const t = line.trim();
      if (t.startsWith('Host:'))  info.hostname = t.replace('Host:', '').trim();
      if (t.startsWith('Arch:'))  info.arch = t.replace('Arch:', '').trim();
      if (t.startsWith('RUNNING')) {
        info.serverRunning = true;
        const m = t.match(/PID\s+(\d+)/);
        if (m) info.pid = m[1];
      }
      if (t.startsWith('NOT RUNNING')) info.serverRunning = false;
      if (t.match(/NVIDIA|Tesla|A100|H100|GH200|RTX/i) && t.includes(',')) {
        const parts = t.split(',').map(s => s.trim());
        info.gpu = parts[0] || null;
        if (parts[1] && parts[2]) info.gpuMem = `${parts[1]} / ${parts[2]}`;
        if (parts[3]) { const temp = parseInt(parts[3], 10); info.gpuTemp = isNaN(temp) ? null : `${temp}\u00B0C`; }
      }
      if (t.match(/\.gguf/i)) {
        const m = t.match(/(\S+\.gguf)/i);
        info.model = m ? m[1].split('/').pop() : t;
      }
    }
    return info;
  }

  // --- Step runners ---

  async function runStatus() {
    statusStep = { state: 'running', info: null, error: null };
    // Reset downstream
    verifyStep  = { state: 'idle', info: null, error: null };
    activateStep = { state: 'idle', info: null, error: null };
    try {
      const result = await deployStatus(host);
      if (result.raw_output?.includes('Cannot connect')) {
        statusStep = { state: 'error', info: null, error: 'Cannot connect — check SSH key and network' };
        dispatch('healthCheck', { host, healthy: false });
        return;
      }
      const info = parseStatusOutput(result.raw_output);
      if (info) {
        info.healthy = result.status === 'healthy';
        info.endpoint = result.endpoint;
      }
      statusStep = { state: 'done', info, error: null };
      dispatch('healthCheck', { host, healthy: !!(info?.healthy || info?.serverRunning) });
    } catch (e) {
      statusStep = { state: 'error', info: null, error: String(e) };
      dispatch('healthCheck', { host, healthy: false });
    }
  }

  async function runVerify() {
    verifyStep = { state: 'running', info: null, error: null };
    activateStep = { state: 'idle', info: null, error: null };
    try {
      const result = await deployVerify(host);
      if (result.raw_output?.includes('Cannot connect')) {
        verifyStep = { state: 'error', info: null, error: 'Cannot connect' };
        return;
      }
      verifyStep = { state: 'done', info: { signalCount: result.signal_count, adapterEndpoints: result.adapter_endpoints, message: result.message }, error: null };
    } catch (e) {
      verifyStep = { state: 'error', info: null, error: String(e) };
    }
  }

  async function runActivate() {
    activateStep = { state: 'running', info: null, error: null };
    const url = `http://${host}:${port}`;
    try {
      await ttSetServerUrl(url);
      activateStep = { state: 'done', info: { url }, error: null };
      dispatch('serverSet', { host, url, port });
    } catch (e) {
      activateStep = { state: 'error', info: null, error: String(e) };
    }
  }

  async function runAll() {
    await runStatus();
    if (statusStep.state !== 'done') return;
    await runVerify();
    if (verifyStep.state !== 'done') return;
    await runActivate();
  }

  // --- Server control actions ---

  async function runControl(name, fn) {
    controlRunning = name;
    try { await fn(host); } catch (e) { console.error(`${name} failed:`, e); }
    controlRunning = '';
    // Re-check status after control action
    runStatus();
  }

  function dotClass(state) {
    if (state === 'done') return 'done';
    if (state === 'error') return 'err';
    if (state === 'running') return 'run';
    return '';
  }

  $: anyRunning = statusStep.state === 'running' || verifyStep.state === 'running' || activateStep.state === 'running' || !!controlRunning;
</script>

<div class="steps">
  <!-- Run All -->
  <button class="run-all" on:click={runAll} disabled={anyRunning}>
    {anyRunning ? 'Running...' : 'Run All Steps'}
  </button>

  <!-- Step 1: Status -->
  <div class="step">
    <div class="step-rail">
      <span class="dot {dotClass(statusStep.state)}"></span>
      <span class="rail-line"></span>
    </div>
    <div class="step-body">
      <div class="step-header">
        <span class="step-num">1</span>
        <span class="step-label">Health Check</span>
        <button class="step-btn" on:click={runStatus} disabled={anyRunning}>
          {statusStep.state === 'running' ? '...' : statusStep.state === 'done' ? 'Recheck' : 'Run'}
        </button>
      </div>
      {#if statusStep.state === 'running'}
        <div class="step-detail muted">Checking SSH, GPU, model...</div>
      {/if}
      {#if statusStep.state === 'error'}
        <div class="step-detail err-text">{statusStep.error}</div>
      {/if}
      {#if statusStep.state === 'done' && statusStep.info}
        {@const si = statusStep.info}
        <div class="step-result">
          <div class="res-row">
            <span class="res-dot" class:green={si.serverRunning || si.healthy}></span>
            <span>{si.serverRunning || si.healthy ? 'Running' : 'Not Running'}</span>
            {#if si.pid}<span class="res-muted">PID {si.pid}</span>{/if}
          </div>
          {#if si.gpu}<div class="res-row"><span class="res-key">GPU</span>{si.gpu}{#if si.gpuTemp} · {si.gpuTemp}{/if}</div>{/if}
          {#if si.gpuMem}<div class="res-row"><span class="res-key">VRAM</span>{si.gpuMem}</div>{/if}
          {#if si.model}<div class="res-row"><span class="res-key">Model</span><span class="truncate">{si.model}</span></div>{/if}
        </div>
      {/if}
    </div>
  </div>

  <!-- Step 2: Verify -->
  <div class="step" class:locked={statusStep.state !== 'done'}>
    <div class="step-rail">
      <span class="dot {dotClass(verifyStep.state)}"></span>
      <span class="rail-line"></span>
    </div>
    <div class="step-body">
      <div class="step-header">
        <span class="step-num">2</span>
        <span class="step-label">Verify Signals</span>
        <button class="step-btn" on:click={runVerify} disabled={anyRunning || statusStep.state !== 'done'}>
          {verifyStep.state === 'running' ? '...' : verifyStep.state === 'done' ? 'Recheck' : 'Run'}
        </button>
      </div>
      {#if verifyStep.state === 'running'}
        <div class="step-detail muted">Testing 9 signal types + adapters...</div>
      {/if}
      {#if verifyStep.state === 'error'}
        <div class="step-detail err-text">{verifyStep.error}</div>
      {/if}
      {#if verifyStep.state === 'done' && verifyStep.info}
        {@const vi = verifyStep.info}
        <div class="step-result">
          <div class="res-row">
            <span class="res-key">Signals</span>
            <span class="sig-count" class:good={vi.signalCount >= 5} class:warn={vi.signalCount > 0 && vi.signalCount < 5} class:bad={vi.signalCount === 0}>{vi.signalCount}/9</span>
            <span class="res-key" style="margin-left:8px">Adapters</span>
            <span class:good={vi.adapterEndpoints} class:bad={!vi.adapterEndpoints}>{vi.adapterEndpoints ? 'OK' : 'Missing'}</span>
          </div>
        </div>
      {/if}
    </div>
  </div>

  <!-- Step 3: Activate -->
  <div class="step" class:locked={verifyStep.state !== 'done'}>
    <div class="step-rail">
      <span class="dot {dotClass(activateStep.state)}"></span>
      <span class="rail-line last"></span>
    </div>
    <div class="step-body">
      <div class="step-header">
        <span class="step-num">3</span>
        <span class="step-label">Activate</span>
        <button class="step-btn accent" on:click={runActivate} disabled={anyRunning || verifyStep.state !== 'done'}>
          {activateStep.state === 'running' ? '...' : activateStep.state === 'done' ? 'Done' : 'Use'}
        </button>
      </div>
      {#if activateStep.state === 'running'}
        <div class="step-detail muted">Setting Torch Tuner URL...</div>
      {/if}
      {#if activateStep.state === 'error'}
        <div class="step-detail err-text">{activateStep.error}</div>
      {/if}
      {#if activateStep.state === 'done' && activateStep.info}
        <div class="step-detail ok-text">{activateStep.info.url}</div>
      {/if}
    </div>
  </div>

  <!-- Server Controls (collapsible) -->
  <button class="controls-toggle" on:click={() => showControls = !showControls}>
    {showControls ? 'Hide' : 'Server'} Controls
    <span class="chevron" class:open={showControls}>&#9662;</span>
  </button>

  {#if showControls}
    <div class="controls">
      <button class="ctrl-btn" on:click={() => runControl('Deploy', deployRun)} disabled={anyRunning}>
        {controlRunning === 'Deploy' ? '...' : 'Deploy'}
      </button>
      <button class="ctrl-btn" on:click={() => runControl('Init', deployInit)} disabled={anyRunning}>
        {controlRunning === 'Init' ? '...' : 'Init'}
      </button>
      <button class="ctrl-btn" on:click={() => runControl('Restart', deployRestart)} disabled={anyRunning}>
        {controlRunning === 'Restart' ? '...' : 'Restart'}
      </button>
      <button class="ctrl-btn warn" on:click={() => runControl('Stop', deployStop)} disabled={anyRunning}>
        {controlRunning === 'Stop' ? '...' : 'Stop'}
      </button>
    </div>
  {/if}
</div>

<style>
  .steps {
    display: flex; flex-direction: column; gap: 0;
    padding: 8px 0 4px 6px;
  }

  .run-all {
    padding: 7px 10px; margin-bottom: 10px;
    background: rgba(var(--accent-primary-rgb), 0.12);
    border: 1px solid var(--accent-primary); border-radius: 6px;
    color: var(--accent-primary); cursor: pointer;
    font-size: 11px; font-weight: 600;
  }
  .run-all:hover:not(:disabled) { background: rgba(var(--accent-primary-rgb), 0.22); }
  .run-all:disabled { opacity: 0.5; cursor: not-allowed; }

  /* Step layout: rail on left, body on right */
  .step {
    display: flex; gap: 10px; min-height: 36px;
    transition: opacity 0.15s;
  }
  .step.locked { opacity: 0.45; }

  /* Vertical rail */
  .step-rail {
    display: flex; flex-direction: column; align-items: center;
    width: 14px; flex-shrink: 0; padding-top: 2px;
  }
  .dot {
    width: 10px; height: 10px; border-radius: 50%;
    background: #444; flex-shrink: 0;
    border: 2px solid #555;
    transition: all 0.2s;
  }
  .dot.done { background: #4ade80; border-color: #4ade80; box-shadow: 0 0 6px rgba(74,222,128,0.4); }
  .dot.err  { background: #f87171; border-color: #f87171; box-shadow: 0 0 6px rgba(248,113,113,0.4); }
  .dot.run  { background: #818cf8; border-color: #818cf8; animation: pulse 1s infinite; }

  .rail-line {
    flex: 1; width: 2px; background: #333; min-height: 12px;
  }
  .rail-line.last { background: transparent; }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.4; }
  }

  /* Step body */
  .step-body {
    flex: 1; padding-bottom: 10px; min-width: 0;
  }
  .step-header {
    display: flex; align-items: center; gap: 6px;
  }
  .step-num {
    font-size: 9px; font-weight: 700; color: var(--text-disabled);
    width: 14px; height: 14px; display: flex; align-items: center; justify-content: center;
    border: 1px solid var(--border-muted); border-radius: 3px;
  }
  .step-label {
    font-size: 12px; font-weight: 600; color: var(--text-primary);
    flex: 1;
  }
  .step-btn {
    padding: 3px 10px; border-radius: 4px; cursor: pointer;
    font-size: 10px; font-weight: 500;
    border: 1px solid var(--border-secondary);
    background: var(--bg-tertiary); color: var(--text-muted);
    transition: all 0.15s;
  }
  .step-btn:hover:not(:disabled) { color: var(--text-primary); background: var(--bg-elevated); }
  .step-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .step-btn.accent {
    border-color: var(--accent-primary);
    color: var(--accent-primary);
    background: rgba(var(--accent-primary-rgb), 0.08);
  }
  .step-btn.accent:hover:not(:disabled) { background: rgba(var(--accent-primary-rgb), 0.18); }

  .step-detail {
    font-size: 11px; margin-top: 4px; padding-left: 20px;
  }
  .muted { color: var(--text-disabled); }
  .err-text { color: #f87171; }
  .ok-text { color: #4ade80; font-family: monospace; font-size: 10px; }

  .step-result {
    margin-top: 4px; padding-left: 20px;
    display: flex; flex-direction: column; gap: 2px;
  }
  .res-row {
    display: flex; align-items: center; gap: 6px;
    font-size: 11px; color: var(--text-secondary);
  }
  .res-key {
    color: var(--text-disabled); font-size: 9px;
    text-transform: uppercase; letter-spacing: 0.3px;
    min-width: 36px;
  }
  .res-muted { color: var(--text-disabled); font-family: monospace; font-size: 10px; margin-left: auto; }
  .res-dot {
    width: 7px; height: 7px; border-radius: 50%; background: #f44; flex-shrink: 0;
  }
  .res-dot.green { background: #4ade80; }
  .truncate { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 180px; font-size: 10px; }

  .sig-count { font-family: monospace; font-weight: 600; }
  .good { color: #4ade80; }
  .warn { color: #facc15; }
  .bad  { color: #f87171; }

  /* Controls toggle */
  .controls-toggle {
    display: flex; align-items: center; gap: 4px;
    padding: 5px 0; margin-top: 4px;
    background: none; border: none; cursor: pointer;
    font-size: 10px; color: var(--text-disabled);
    border-top: 1px solid var(--border-muted);
  }
  .controls-toggle:hover { color: var(--text-muted); }
  .chevron {
    font-size: 8px; transition: transform 0.15s;
  }
  .chevron.open { transform: rotate(180deg); }

  .controls {
    display: flex; gap: 6px; padding-top: 6px; flex-wrap: wrap;
  }
  .ctrl-btn {
    flex: 1; min-width: 50px; padding: 5px 6px;
    border-radius: 4px; cursor: pointer; font-size: 10px; font-weight: 500;
    border: 1px solid var(--border-secondary);
    background: var(--bg-tertiary); color: var(--text-muted);
    transition: all 0.15s;
  }
  .ctrl-btn:hover:not(:disabled) { background: var(--bg-elevated); color: var(--text-primary); }
  .ctrl-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .ctrl-btn.warn:hover:not(:disabled) { color: #f87171; border-color: #f87171; }
</style>
