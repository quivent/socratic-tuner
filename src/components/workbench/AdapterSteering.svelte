<script>
  import { onMount } from 'svelte';
  import {
    ttGetAdapter, ttLoadAdapter, ttUnloadAdapter, ttMergeAdapter,
    ttSteeringStatus, ttSteer, ttRemoveSteering
  } from '../../lib/torchTunerApi.js';

  export let connected = false;
  export let turns = [];
  export let threshold = 0.6;
  export let status = null;

  // ── Adapter state ──────────────────────────────────────────
  let adapterInfo = null;
  let adapterPath = '';
  let loadingAdapter = false;
  let merging = false;

  // ── Steering state ─────────────────────────────────────────
  let steeringInfo = null;
  let steerScale = 1.0;
  let steerTargetLayers = '';
  let extracting = false;
  let appliedTimestamp = null;

  // ── Event log ──────────────────────────────────────────────
  let eventLog = [];
  let logIdCounter = 0;

  function ts() {
    const d = new Date();
    return [d.getHours(), d.getMinutes(), d.getSeconds()]
      .map(n => String(n).padStart(2, '0')).join(':');
  }

  function log(msg, severity = 'INFO') {
    eventLog = [
      { id: ++logIdCounter, time: ts(), severity, msg },
      ...eventLog
    ].slice(0, 50);
  }

  function fp(v, d = 4) {
    return v == null || isNaN(v) ? '\u2014' : Number(v).toFixed(d);
  }

  function fmtBytes(bytes) {
    if (bytes == null) return '\u2014';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1048576) return (bytes / 1024).toFixed(1) + ' KB';
    return (bytes / 1048576).toFixed(1) + ' MB';
  }

  function fmtDate(iso) {
    if (!iso) return '\u2014';
    try {
      const d = new Date(iso);
      return d.toLocaleDateString('en-US', { month: 'short', day: 'numeric' })
        + ' ' + d.toLocaleTimeString('en-US', { hour12: false, hour: '2-digit', minute: '2-digit' });
    } catch { return '\u2014'; }
  }

  // ── Derived ────────────────────────────────────────────────
  $: highCount = status?.high_count ?? turns.filter(t => t.da >= threshold).length;
  $: adapterLoaded = adapterInfo?.status === 'loaded';
  $: steeringActive = steeringInfo?.active === true;
  $: adapterName = adapterInfo?.adapter?.adapter_path
    ? adapterInfo.adapter.adapter_path.split('/').pop()
    : null;

  // Vector diagnostics (computed from steeringInfo when available)
  $: vectorData = steeringInfo?.vector ?? steeringInfo?.vector_data ?? null;
  $: vectorDims = vectorData ? (Array.isArray(vectorData) ? vectorData.length : (vectorData.dimensions ?? 0)) : 0;
  $: vectorValues = vectorData && Array.isArray(vectorData) ? vectorData : [];
  $: vectorL2 = vectorValues.length > 0
    ? Math.sqrt(vectorValues.reduce((s, v) => s + v * v, 0))
    : 0;
  $: vectorSparsity = vectorValues.length > 0
    ? (vectorValues.filter(v => Math.abs(v) < 1e-4).length / vectorValues.length) * 100
    : 0;
  $: dominantDims = vectorValues.length > 0
    ? vectorValues
        .map((v, i) => ({ idx: i, val: v, abs: Math.abs(v) }))
        .sort((a, b) => b.abs - a.abs)
        .slice(0, 3)
    : [];

  // Scale interpretation
  $: effectiveWeight = steerScale * 0.0127; // approximate base norm factor

  // ── Tick marks for slider ──────────────────────────────────
  const scaleTicks = [0, 0.5, 1.0, 2.0, 3.0, 5.0];

  // ── Init ───────────────────────────────────────────────────
  onMount(async () => {
    try {
      adapterInfo = await ttGetAdapter();
      if (adapterLoaded) log('Adapter state recovered', 'INFO');
    } catch { /* no adapter service */ }
    try {
      steeringInfo = await ttSteeringStatus();
      if (steeringActive) log('Steering state recovered', 'INFO');
    } catch { /* no steering service */ }
  });

  // ── Handlers ───────────────────────────────────────────────
  async function handleLoadAdapter() {
    if (!adapterPath.trim()) return;
    loadingAdapter = true;
    log(`Loading adapter: ${adapterPath.trim()}`, 'INFO');
    try {
      const result = await ttLoadAdapter(adapterPath.trim());
      if (result.success) {
        log(`Adapter loaded \u2014 rank ${result.rank}, ${result.num_layers} layers`, 'INFO');
        adapterInfo = await ttGetAdapter();
      } else {
        log(result.error || 'Adapter load failed', 'ERROR');
      }
    } catch (e) { log(e.toString(), 'ERROR'); }
    finally { loadingAdapter = false; adapterPath = ''; }
  }

  async function handleUnload() {
    try {
      await ttUnloadAdapter();
      log('Adapter unloaded', 'INFO');
      adapterInfo = await ttGetAdapter();
    } catch (e) { log(e.toString(), 'ERROR'); }
  }

  async function handleMerge() {
    merging = true;
    log('Merging adapter into base weights...', 'WARN');
    try {
      await ttMergeAdapter();
      log('Adapter merged into base weights', 'INFO');
      adapterInfo = await ttGetAdapter();
    } catch (e) { log(e.toString(), 'ERROR'); }
    finally { merging = false; }
  }

  async function handleExtractApply() {
    extracting = true;
    log(`Extracting steering vector (\u03b1=${fp(steerScale, 2)}, ${highCount} turns)`, 'INFO');
    try {
      const result = await ttSteer(true, steerScale);
      if (result.success) {
        appliedTimestamp = ts();
        if (result.applied) {
          log(`Steering active \u2014 \u03b1=${result.scale}, ${result.num_layers || '?'} layers`, 'INFO');
        } else {
          log(`Vector extracted to ${result.vector_path}`, 'INFO');
        }
        steeringInfo = await ttSteeringStatus();
      } else {
        log(result.error || 'Steering extraction failed', 'ERROR');
      }
    } catch (e) { log(e.toString(), 'ERROR'); }
    finally { extracting = false; }
  }

  async function handleRemoveSteering() {
    try {
      await ttRemoveSteering();
      log('Steering removed', 'INFO');
      appliedTimestamp = null;
      steeringInfo = await ttSteeringStatus();
    } catch (e) { log(e.toString(), 'ERROR'); }
  }
</script>

<div class="adapter-steering">

  <!-- ═══ ADAPTER REGISTER ═══ -->
  <div class="section-header">ADAPTER</div>
  <table class="reg-table">
    <thead>
      <tr>
        <th>Name</th>
        <th>Size</th>
        <th>Created</th>
        <th>Status</th>
      </tr>
    </thead>
    <tbody>
      {#if adapterLoaded}
        <tr>
          <td class="val mono">{adapterName ?? '\u2014'}</td>
          <td class="val num">{fmtBytes(adapterInfo?.adapter?.file_size)}</td>
          <td class="val num dim">{fmtDate(adapterInfo?.adapter?.created)}</td>
          <td class="val">
            <span class="badge loaded">LOADED</span>
          </td>
        </tr>
        <tr>
          <td class="lbl">Rank</td>
          <td class="val num">{adapterInfo?.adapter?.rank ?? '\u2014'}</td>
          <td class="lbl">Alpha</td>
          <td class="val num">{adapterInfo?.adapter?.alpha ?? '\u2014'}</td>
        </tr>
        <tr>
          <td class="lbl">Layers</td>
          <td class="val num">{adapterInfo?.adapter?.num_layers ?? '\u2014'}</td>
          <td></td>
          <td></td>
        </tr>
      {:else}
        <tr>
          <td class="val dim" colspan="3">(no adapter loaded)</td>
          <td class="val"><span class="badge available">AVAILABLE</span></td>
        </tr>
      {/if}
    </tbody>
  </table>

  <div class="load-row">
    <input type="text" class="text-input" bind:value={adapterPath}
      placeholder="adapters/socratic_..."
      on:keydown={e => e.key === 'Enter' && handleLoadAdapter()} />
    <button class="inst-btn primary" on:click={handleLoadAdapter}
      disabled={loadingAdapter || !adapterPath.trim()}>
      {loadingAdapter ? '...' : 'Load'}
    </button>
    {#if adapterLoaded}
      <button class="inst-btn warn" on:click={handleUnload}>Unload</button>
      <button class="inst-btn danger" on:click={handleMerge} disabled={merging}>
        {merging ? '...' : 'Merge'}
      </button>
    {/if}
  </div>

  <!-- ═══ STEERING SCALE ═══ -->
  <div class="section-header">STEERING SCALE</div>

  <div class="scale-control">
    <div class="slider-row">
      <input type="range" min="0" max="5" step="0.01" bind:value={steerScale}
        class="scale-slider" />
      <input type="number" min="0" max="5" step="0.01" bind:value={steerScale}
        class="scale-numeric" />
    </div>
    <div class="tick-row">
      {#each scaleTicks as tick}
        <span class="tick" style="left: {(tick / 5) * 100}%">{tick}</span>
      {/each}
    </div>
    <div class="scale-interp">
      <span class="interp-line">
        &alpha; = {fp(steerScale, 2)} &mdash; Effective weight modification: &plusmn;{fp(effectiveWeight, 4)}
      </span>
      <span class="interp-ref">&alpha;=1.0 applies adapter at trained scale</span>
    </div>
    <div class="layer-field">
      <span class="lbl">TARGET LAYERS</span>
      <input type="text" class="text-input" bind:value={steerTargetLayers}
        placeholder="60,61,...,79 \u2014 blank=auto" />
    </div>
  </div>

  <!-- ═══ VECTOR DIAGNOSTICS ═══ -->
  {#if steeringActive && vectorValues.length > 0}
    <div class="section-header">VECTOR DIAGNOSTICS</div>
    <table class="reg-table compact">
      <tr>
        <td class="lbl">Dimensions</td>
        <td class="val num">{vectorDims}</td>
        <td class="lbl">L2 Norm</td>
        <td class="val num">{fp(vectorL2, 4)}</td>
      </tr>
      <tr>
        <td class="lbl">Sparsity</td>
        <td class="val num">{fp(vectorSparsity, 1)}%</td>
        <td></td>
        <td></td>
      </tr>
    </table>
    {#if dominantDims.length > 0}
      <div class="section-sub">DOMINANT DIMENSIONS (TOP 3)</div>
      <table class="reg-table compact">
        <thead>
          <tr>
            <th>Idx</th>
            <th>Value</th>
            <th>|Value|</th>
          </tr>
        </thead>
        <tbody>
          {#each dominantDims as dim}
            <tr>
              <td class="val num dim">[{dim.idx}]</td>
              <td class="val num" style="color: {dim.val >= 0 ? '#4ade80' : '#f87171'}">{fp(dim.val, 4)}</td>
              <td class="val num dim">{fp(dim.abs, 4)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {/if}

  <!-- ═══ APPLICATION STATUS ═══ -->
  <div class="section-header">APPLICATION STATUS</div>
  <table class="reg-table">
    <tr>
      <td class="lbl">Adapter</td>
      <td class="val mono">{adapterName ?? 'none'}</td>
    </tr>
    <tr>
      <td class="lbl">Scale</td>
      <td class="val num">{fp(steeringActive ? (steeringInfo?.scale ?? steerScale) : steerScale, 4)}</td>
    </tr>
    <tr>
      <td class="lbl">Applied</td>
      <td class="val">
        {#if steeringActive}
          <span class="badge yes">YES</span>
          <span class="val dim ts">{appliedTimestamp ?? '\u2014'}</span>
        {:else}
          <span class="badge no">NO</span>
        {/if}
      </td>
    </tr>
    <tr>
      <td class="lbl">Source Turns</td>
      <td class="val num">{highCount}</td>
    </tr>
  </table>

  <!-- ═══ ACTIONS ═══ -->
  <div class="section-header">ACTIONS</div>
  <div class="action-row">
    <button class="inst-btn apply" on:click={handleExtractApply}
      disabled={!connected || extracting || highCount === 0}>
      <span class="led" class:on={steeringActive}></span>
      {extracting ? 'Extracting...' : `Extract & Apply (${highCount})`}
    </button>
    <button class="inst-btn remove" on:click={handleRemoveSteering}
      disabled={!steeringActive}>
      <span class="led" class:on={!steeringActive && appliedTimestamp != null}></span>
      Remove
    </button>
  </div>

  <!-- ═══ EVENT LOG ═══ -->
  {#if eventLog.length > 0}
    <div class="section-header">EVENT LOG</div>
    <div class="event-log">
      {#each eventLog.slice(0, 5) as entry (entry.id)}
        <div class="log-entry">
          <span class="log-ts">{entry.time}</span>
          <span class="log-sev sev-{entry.severity.toLowerCase()}">{entry.severity}</span>
          <span class="log-msg">{entry.msg}</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .adapter-steering {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-family: 'SF Mono', 'Menlo', 'Consolas', monospace;
    font-size: 10px;
    line-height: 1.3;
    color: var(--text-secondary);
    user-select: text;
  }

  /* ── Section headers ──────────────────────────────────────── */
  .section-header {
    font-size: 8px;
    font-weight: 800;
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: var(--text-disabled);
    padding: 3px 4px 1px;
    margin-top: 1px;
    border-top: 1px solid var(--border-primary);
  }

  .section-header:first-child {
    border-top: none;
    margin-top: 0;
  }

  .section-sub {
    font-size: 7px;
    font-weight: 700;
    letter-spacing: 0.8px;
    text-transform: uppercase;
    color: var(--text-disabled);
    padding: 2px 4px 0;
    opacity: 0.7;
  }

  /* ── Register table ───────────────────────────────────────── */
  .reg-table {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
  }

  .reg-table th {
    font-size: 8px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--text-disabled);
    text-align: left;
    padding: 1px 4px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.04);
  }

  .reg-table td {
    padding: 1px 4px;
    vertical-align: middle;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .reg-table tr:hover {
    background: rgba(255, 255, 255, 0.02);
  }

  .reg-table.compact td {
    padding: 0px 4px;
  }

  /* ── Cell types ───────────────────────────────────────────── */
  .lbl {
    font-size: 9px;
    color: var(--text-disabled);
    font-weight: 600;
    letter-spacing: 0.3px;
    width: 28%;
    text-transform: uppercase;
  }

  .val {
    font-size: 10px;
    color: var(--text-primary);
  }

  .val.num {
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.2px;
  }

  .val.mono {
    font-size: 10px;
    font-family: 'SF Mono', 'Menlo', 'Consolas', monospace;
  }

  .val.dim {
    color: var(--text-muted);
  }

  .val.dim.ts {
    font-size: 9px;
    margin-left: 4px;
  }

  /* ── Badges ───────────────────────────────────────────────── */
  .badge {
    font-size: 8px;
    font-weight: 700;
    letter-spacing: 0.6px;
    padding: 1px 4px;
    border-radius: 2px;
  }

  .badge.loaded {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.1);
    border: 1px solid rgba(74, 222, 128, 0.2);
  }

  .badge.available {
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }

  .badge.yes {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.1);
    border: 1px solid rgba(74, 222, 128, 0.2);
  }

  .badge.no {
    color: var(--text-disabled);
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
  }

  /* ── Load row ─────────────────────────────────────────────── */
  .load-row {
    display: flex;
    gap: 4px;
    align-items: center;
    padding: 2px 4px;
  }

  .text-input {
    flex: 1;
    padding: 3px 6px;
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
    background: var(--bg-input, rgba(0, 0, 0, 0.3));
    color: var(--text-primary);
    font-size: 10px;
    font-family: 'SF Mono', 'Menlo', 'Consolas', monospace;
    box-sizing: border-box;
  }

  .text-input:focus {
    border-color: var(--accent-primary);
    outline: none;
  }

  /* ── Instrument buttons ───────────────────────────────────── */
  .inst-btn {
    padding: 3px 8px;
    border: 1px solid;
    border-radius: 2px;
    background: transparent;
    font-size: 9px;
    font-weight: 600;
    font-family: 'SF Mono', 'Menlo', 'Consolas', monospace;
    text-transform: uppercase;
    letter-spacing: 0.3px;
    cursor: pointer;
    transition: background 0.12s, border-color 0.12s;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .inst-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .inst-btn:hover:not(:disabled) {
    filter: brightness(1.2);
  }

  .inst-btn.primary {
    border-color: var(--accent-primary);
    color: var(--accent-primary);
  }

  .inst-btn.warn {
    border-color: #fb923c;
    color: #fb923c;
  }

  .inst-btn.danger {
    border-color: #f87171;
    color: #f87171;
  }

  .inst-btn.apply {
    border-color: #c084fc;
    color: #c084fc;
    flex: 1;
  }

  .inst-btn.remove {
    border-color: #fb923c;
    color: #fb923c;
  }

  /* ── LED indicators ───────────────────────────────────────── */
  .led {
    display: inline-block;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--text-disabled);
    flex-shrink: 0;
  }

  .led.on {
    background: #4ade80;
    box-shadow: 0 0 4px #4ade80;
  }

  /* ── Scale control ────────────────────────────────────────── */
  .scale-control {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 2px 4px;
  }

  .slider-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .scale-slider {
    flex: 1;
    accent-color: #c084fc;
    height: 14px;
  }

  .scale-numeric {
    width: 52px;
    padding: 2px 4px;
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
    background: var(--bg-input, rgba(0, 0, 0, 0.3));
    color: var(--text-primary);
    font-size: 11px;
    font-weight: 600;
    font-family: 'SF Mono', 'Menlo', 'Consolas', monospace;
    font-variant-numeric: tabular-nums;
    text-align: right;
    box-sizing: border-box;
  }

  .scale-numeric:focus {
    border-color: #c084fc;
    outline: none;
  }

  .tick-row {
    position: relative;
    height: 10px;
    margin-left: 0;
    margin-right: 58px; /* account for numeric input width + gap */
  }

  .tick {
    position: absolute;
    font-size: 7px;
    color: var(--text-disabled);
    transform: translateX(-50%);
    font-variant-numeric: tabular-nums;
  }

  .scale-interp {
    display: flex;
    flex-direction: column;
    gap: 0;
    padding: 2px 0 0;
  }

  .interp-line {
    font-size: 9px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .interp-ref {
    font-size: 8px;
    color: var(--text-disabled);
    font-style: italic;
  }

  .layer-field {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 2px;
  }

  .layer-field .lbl {
    width: auto;
    flex-shrink: 0;
  }

  /* ── Action row ───────────────────────────────────────────── */
  .action-row {
    display: flex;
    gap: 4px;
    padding: 2px 4px;
  }

  /* ── Event log ────────────────────────────────────────────── */
  .event-log {
    display: flex;
    flex-direction: column;
    gap: 0;
    max-height: 70px;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.1) transparent;
  }

  .log-entry {
    display: flex;
    align-items: baseline;
    gap: 4px;
    padding: 1px 4px;
    font-size: 9px;
    line-height: 1.4;
  }

  .log-entry:hover {
    background: rgba(255, 255, 255, 0.02);
  }

  .log-ts {
    font-size: 8px;
    color: var(--text-disabled);
    font-variant-numeric: tabular-nums;
    flex-shrink: 0;
    width: 42px;
  }

  .log-sev {
    font-size: 7px;
    font-weight: 700;
    letter-spacing: 0.5px;
    padding: 0 3px;
    border-radius: 1px;
    flex-shrink: 0;
    min-width: 28px;
    text-align: center;
  }

  .log-sev.sev-info {
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.04);
  }

  .log-sev.sev-warn {
    color: #facc15;
    background: rgba(250, 204, 21, 0.08);
  }

  .log-sev.sev-error {
    color: #f87171;
    background: rgba(248, 113, 113, 0.08);
  }

  .log-msg {
    font-size: 9px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }
</style>
