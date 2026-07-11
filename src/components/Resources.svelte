<script>
  /**
   * Resources — Comprehensive real-time resource monitor.
   *
   * Shows: process tree (CPU/RSS/threads/FDs), GPU stats, per-subsystem
   * memory with accurate totals, frontend stores, ML processes.
   * All non-zero. All with visible sums.
   */

  import { onMount, onDestroy } from 'svelte';
  import { get } from 'svelte/store';
  import {
    torchTunerTurns, discourseTurns, signalHistory,
    currentGenerationSignals, empiricalSessionData, metacogHistory
  } from '../lib/stores.js';
  import { getResourceSnapshot, getMemoryStats, getWatchdogStatus, terminateProcess } from '../lib/resourceApi.js';

  let snap = null;          // ResourceSnapshot from Rust
  let sysMem = null;        // System memory from macos-memory-monitor
  let mlProcs = [];         // ML processes from watchdog
  let frontendStores = {};  // Store sizes
  let error = null;
  let pollInterval = null;
  let killing = {};
  let lastRefresh = null;

  function measureStores() {
    const stores = [
      { key: 'torchTunerTurns', store: torchTunerTurns, label: 'Torch Tuner turns' },
      { key: 'discourseTurns', store: discourseTurns, label: 'Discourse turns' },
      { key: 'signalHistory', store: signalHistory, label: 'Signal history' },
      { key: 'currentGenerationSignals', store: currentGenerationSignals, label: 'Generation signals' },
      { key: 'empiricalSessionData', store: empiricalSessionData, label: 'Empirical data' },
      { key: 'metacogHistory', store: metacogHistory, label: 'Metacog history' },
    ];
    const result = {};
    for (const s of stores) {
      const arr = get(s.store);
      let bytes = 0;
      try { bytes = JSON.stringify(arr).length; } catch { bytes = 0; }
      result[s.key] = { count: arr.length, bytes, label: s.label, store: s.store };
    }
    frontendStores = result;
  }

  async function refresh() {
    error = null;
    measureStores();

    const results = await Promise.allSettled([
      getResourceSnapshot(),
      getMemoryStats(),
      getWatchdogStatus(),
    ]);

    if (results[0].status === 'fulfilled') snap = results[0].value;
    else error = 'snapshot: ' + results[0].reason;

    if (results[1].status === 'fulfilled') sysMem = results[1].value;

    if (results[2].status === 'fulfilled') {
      const w = results[2].value;
      mlProcs = w.ml_processes || w.processes || [];
    }

    lastRefresh = new Date();
  }

  function clearStore(store) { store.set([]); measureStores(); }

  async function killProc(pid) {
    killing[pid] = true;
    try { await terminateProcess(pid); } catch (e) { console.error(e); }
    setTimeout(() => { killing[pid] = false; refresh(); }, 1500);
  }

  function fmt(bytes) {
    if (bytes == null) return '—';
    if (bytes === 0) return '0 B';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + ' MB';
    return (bytes / (1024 * 1024 * 1024)).toFixed(2) + ' GB';
  }

  function pct(used, total) {
    if (!total) return '0%';
    return ((used / total) * 100).toFixed(0) + '%';
  }

  function cpuFmt(v) { return v != null ? v.toFixed(1) + '%' : '—'; }

  // Frontend store total
  $: totalFrontendBytes = Object.values(frontendStores).reduce((s, v) => s + (v?.bytes ?? 0), 0);

  // Grand total (backend managed + frontend)
  $: grandTotal = (snap?.managed_data_bytes ?? 0) + totalFrontendBytes;

  onMount(() => { refresh(); pollInterval = setInterval(refresh, 2000); });
  onDestroy(() => { if (pollInterval) clearInterval(pollInterval); });
</script>

<div class="resources-page">
  <header class="page-header">
    <h1>Resources</h1>
    <div class="hdr-right">
      {#if snap}<span class="pid">PID {snap.pid}</span>{/if}
      {#if lastRefresh}<span class="ts">{lastRefresh.toLocaleTimeString()}</span>{/if}
      <button class="refresh-btn" on:click={refresh}>Refresh</button>
    </div>
  </header>

  {#if error}
    <div class="error-strip">{error}</div>
  {/if}

  <!-- ═══ Top Summary ═══ -->
  <div class="summary">
    <div class="summary-cell">
      <span class="s-label">Total App</span>
      <span class="s-value">{snap ? fmt(snap.total_rss_bytes) : '...'}</span>
      {#if snap}<span class="s-sub">{snap.process_count} proc, {snap.rust_threads} threads, {snap.rust_fds} FDs</span>{/if}
    </div>
    <div class="summary-cell">
      <span class="s-label">CPU</span>
      <span class="s-value">{snap ? cpuFmt(snap.total_cpu_pct) : '...'}</span>
      {#if snap}<span class="s-sub">Rust {cpuFmt(snap.rust_cpu_pct)} | WK {cpuFmt(snap.webkit_cpu_pct)}</span>{/if}
    </div>
    <div class="summary-cell">
      <span class="s-label">GPU</span>
      <span class="s-value">{snap ? snap.gpu.utilization_pct + '%' : '...'}</span>
      {#if snap}<span class="s-sub">{fmt(snap.gpu.in_use_bytes)} in use</span>{/if}
    </div>
    <div class="summary-cell">
      <span class="s-label">System RAM</span>
      <span class="s-value">{sysMem ? fmt(sysMem.system_used) : '...'}</span>
      {#if sysMem}<span class="s-sub">{pct(sysMem.system_used, sysMem.system_total)} of {fmt(sysMem.system_total)}</span>{/if}
    </div>
    <div class="summary-cell">
      <span class="s-label">Managed Data</span>
      <span class="s-value">{fmt(grandTotal)}</span>
      <span class="s-sub">{snap ? pct(grandTotal, snap.rust_rss_bytes) + ' of Rust RSS' : '—'}</span>
    </div>
  </div>

  <!-- ═══ Memory Breakdown ═══ -->
  {#if sysMem}
  <div class="mem-bar-container">
    <div class="mem-bar">
      <div class="mem-seg wired" style="width: {pct(sysMem.wired, sysMem.system_total)}" title="Wired: {fmt(sysMem.wired)}"></div>
      <div class="mem-seg active" style="width: {pct(sysMem.active, sysMem.system_total)}" title="Active: {fmt(sysMem.active)}"></div>
      <div class="mem-seg inactive" style="width: {pct(sysMem.inactive, sysMem.system_total)}" title="Inactive: {fmt(sysMem.inactive)}"></div>
      <div class="mem-seg compressed" style="width: {pct(sysMem.compressed, sysMem.system_total)}" title="Compressed: {fmt(sysMem.compressed)}"></div>
    </div>
    <div class="mem-legend">
      <span class="leg"><span class="dot wired"></span>Wired {fmt(sysMem.wired)}</span>
      <span class="leg"><span class="dot active"></span>Active {fmt(sysMem.active)}</span>
      <span class="leg"><span class="dot inactive"></span>Inactive {fmt(sysMem.inactive)}</span>
      <span class="leg"><span class="dot compressed"></span>Compressed {fmt(sysMem.compressed)}</span>
      <span class="leg"><span class="dot free"></span>Free {fmt(sysMem.system_free)}</span>
    </div>
  </div>
  {/if}

  <!-- ═══ Process Tree ═══ -->
  {#if snap && snap.processes.length > 0}
  <div class="card wide">
    <div class="card-hdr">
      <span class="card-title">Process Tree</span>
      <span class="card-sub">{snap.processes.length} processes | {fmt(snap.total_rss_bytes)} RSS | {cpuFmt(snap.total_cpu_pct)} CPU</span>
    </div>
    <div class="proc-table">
      <div class="proc-row proc-header">
        <span class="pc-cat">Type</span>
        <span class="pc-name">Name</span>
        <span class="pc-pid">PID</span>
        <span class="pc-rss">RSS</span>
        <span class="pc-cpu">CPU</span>
      </div>
      {#each snap.processes as proc}
      <div class="proc-row" class:proc-rust={proc.category === 'rust'}>
        <span class="pc-cat"><span class="cat-badge {proc.category}">{proc.category}</span></span>
        <span class="pc-name">{proc.name}</span>
        <span class="pc-pid">{proc.pid}</span>
        <span class="pc-rss">{fmt(proc.rss_bytes)}</span>
        <span class="pc-cpu">{cpuFmt(proc.cpu_pct)}</span>
      </div>
      {/each}
    </div>
    <div class="card-foot">
      <span class="k">Threads: {snap.rust_threads} | FDs: {snap.rust_fds}</span>
      <span class="v foot-total">Total: {fmt(snap.total_rss_bytes)}</span>
    </div>
  </div>
  {/if}

  <!-- ═══ GPU ═══ -->
  {#if snap}
  <div class="card wide">
    <div class="card-hdr">
      <span class="card-title">GPU (Apple Silicon)</span>
      <span class="card-sub">{snap.gpu.utilization_pct}% device</span>
    </div>
    <div class="card-body gpu-row">
      <div class="gpu-stat">
        <span class="gpu-label">In Use</span>
        <span class="gpu-value">{fmt(snap.gpu.in_use_bytes)}</span>
      </div>
      <div class="gpu-stat">
        <span class="gpu-label">Allocated</span>
        <span class="gpu-value">{fmt(snap.gpu.alloc_bytes)}</span>
      </div>
      <div class="gpu-stat">
        <span class="gpu-label">Device</span>
        <span class="gpu-value">{snap.gpu.utilization_pct}%</span>
      </div>
      <div class="gpu-stat">
        <span class="gpu-label">Renderer</span>
        <span class="gpu-value">{snap.gpu.renderer_pct}%</span>
      </div>
      <div class="gpu-stat">
        <span class="gpu-label">Tiler</span>
        <span class="gpu-value">{snap.gpu.tiler_pct}%</span>
      </div>
    </div>
  </div>
  {/if}

  <div class="grid">
    <!-- ═══ Torch Tuner ═══ -->
    <div class="card">
      <div class="card-hdr">
        <span class="card-title">Torch Tuner</span>
        {#if snap?.tt_connected}<span class="badge green">connected</span>{:else}<span class="badge gray">disconnected</span>{/if}
      </div>
      <div class="card-body">
        <div class="stat"><span class="k">Turns</span><span class="v">{snap?.tt_turns ?? 0}</span></div>
        <div class="stat"><span class="k">Messages</span><span class="v">{snap?.tt_messages ?? 0}</span></div>
        <div class="stat"><span class="k">Prompts</span><span class="v">{fmt(snap?.tt_turn_prompt_bytes ?? 0)}</span></div>
        <div class="stat"><span class="k">Responses</span><span class="v">{fmt(snap?.tt_turn_response_bytes ?? 0)}</span></div>
        <div class="stat"><span class="k">Messages content</span><span class="v">{fmt(snap?.tt_message_bytes ?? 0)}</span></div>
        <div class="stat"><span class="k">Layer stats</span><span class="v">{snap?.tt_layer_stats_count ?? 0}</span></div>
        <div class="stat"><span class="k">Server</span><span class="v mono">{snap?.tt_server_url ?? '—'}</span></div>
        <div class="stat"><span class="k">Frontend store</span>
          <span class="v">{frontendStores.torchTunerTurns?.count ?? 0} ({fmt(frontendStores.torchTunerTurns?.bytes ?? 0)})</span>
        </div>
      </div>
      <div class="card-foot">
        <span class="k">Section total</span>
        <span class="v foot-total">{fmt((snap?.tt_total_bytes ?? 0) + (frontendStores.torchTunerTurns?.bytes ?? 0))}</span>
      </div>
    </div>

    <!-- ═══ KV Cache ═══ -->
    <div class="card">
      <div class="card-hdr"><span class="card-title">KV Cache</span></div>
      <div class="card-body">
        <div class="stat"><span class="k">Hot minds</span><span class="v">{snap?.kv_hot_minds ?? 0} / 25</span></div>
        <div class="stat"><span class="k">Warm minds</span><span class="v">{snap?.kv_warm_minds ?? 0}</span></div>
        <div class="stat"><span class="k">Used</span><span class="v">{fmt(snap?.kv_used_bytes ?? 0)}</span></div>
        <div class="stat"><span class="k">Budget</span><span class="v accent">{fmt(snap?.kv_budget_bytes ?? 0)}</span></div>
        <div class="stat"><span class="k">Utilization</span><span class="v">{snap ? pct(snap.kv_used_bytes, snap.kv_budget_bytes) : '0%'}</span></div>
        <div class="stat"><span class="k">Router cache</span><span class="v">{fmt(snap?.kv_router_bytes ?? 0)}</span></div>
      </div>
      <div class="card-foot">
        <span class="k">Section total</span>
        <span class="v foot-total">{fmt(snap?.kv_total_bytes ?? 0)} / {fmt(snap?.kv_budget_bytes ?? 0)}</span>
      </div>
    </div>

    <!-- ═══ Training Loop ═══ -->
    <div class="card">
      <div class="card-hdr"><span class="card-title">Training Loop</span></div>
      <div class="card-body">
        <div class="stat"><span class="k">Candidates</span><span class="v">{snap?.tl_candidates ?? 0}</span></div>
        <div class="stat"><span class="k">Turns processed</span><span class="v">{snap?.tl_turns_processed ?? 0}</span></div>
        <div class="stat"><span class="k">Batches trained</span><span class="v">{snap?.tl_batches_trained ?? 0}</span></div>
      </div>
      <div class="card-foot">
        <span class="k">Section total</span>
        <span class="v foot-total">{fmt(snap?.tl_total_bytes ?? 0)}</span>
      </div>
    </div>

    <!-- ═══ Inference & Analysis ═══ -->
    <div class="card">
      <div class="card-hdr">
        <span class="card-title">Inference & Analysis</span>
        {#if snap?.ie_model_loaded}<span class="badge green">model loaded</span>{:else}<span class="badge gray">no model</span>{/if}
      </div>
      <div class="card-body">
        <div class="stat"><span class="k">Signal tracker</span><span class="v">{snap?.st_discourses ?? 0} discourses</span></div>
        <div class="stat"><span class="k">Competition predictors</span><span class="v">{snap?.comp_predictors ?? 0}</span></div>
        <div class="stat"><span class="k">Competition outcomes</span><span class="v">{snap?.comp_outcomes ?? 0}</span></div>
      </div>
      <div class="card-foot">
        <span class="k">Section total</span>
        <span class="v foot-total">{fmt((snap?.st_total_bytes ?? 0) + (snap?.comp_total_bytes ?? 0))}</span>
      </div>
    </div>

    <!-- ═══ Frontend Stores ═══ -->
    <div class="card wide">
      <div class="card-hdr">
        <span class="card-title">Frontend Stores</span>
        <span class="card-sub">{fmt(totalFrontendBytes)}</span>
      </div>
      <div class="card-body">
        {#each Object.entries(frontendStores) as [key, info]}
          <div class="stat">
            <span class="k">{info.label}</span>
            <span class="v">{info.count} items</span>
            <span class="v-sub">{fmt(info.bytes)}</span>
            {#if info.count > 0}
              <button class="clear-btn" on:click={() => clearStore(info.store)}>Clear</button>
            {/if}
          </div>
        {/each}
      </div>
      <div class="card-foot">
        <span class="k">Section total</span>
        <span class="v foot-total">{fmt(totalFrontendBytes)}</span>
      </div>
    </div>

    <!-- ═══ ML Processes ═══ -->
    {#if mlProcs.length > 0}
    <div class="card wide">
      <div class="card-hdr"><span class="card-title">ML Processes</span><span class="badge red">{mlProcs.length}</span></div>
      <div class="card-body">
        {#each mlProcs as proc}
          <div class="stat">
            <span class="k">{proc.name || 'unknown'}</span>
            <span class="v">PID {proc.pid}</span>
            <span class="v-sub">{fmt(proc.memory_bytes ?? proc.memory ?? 0)}</span>
            <button class="kill-btn" disabled={killing[proc.pid]} on:click={() => killProc(proc.pid)}>
              {killing[proc.pid] ? '...' : 'Kill'}
            </button>
          </div>
        {/each}
      </div>
    </div>
    {/if}
  </div>
</div>

<style>
  .resources-page {
    padding: 1.5rem; max-width: 1100px; margin: 0 auto;
    height: 100%; overflow-y: auto;
    display: flex; flex-direction: column; gap: 10px;
  }

  .page-header {
    display: flex; align-items: center; justify-content: space-between;
    padding-bottom: 8px; border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  h1 { margin: 0; font-size: 18px; color: var(--text-primary, #fff); }
  .hdr-right { display: flex; align-items: center; gap: 10px; }
  .pid { font-size: 10px; font-family: monospace; color: var(--text-disabled, #666); }
  .ts { font-size: 10px; color: var(--text-disabled, #666); }
  .refresh-btn {
    font-size: 11px; padding: 4px 12px;
    border: 1px solid var(--border-secondary, #333); border-radius: 4px;
    background: var(--bg-tertiary, #1a1a24); color: var(--text-muted, #888); cursor: pointer;
  }
  .refresh-btn:hover { background: var(--bg-hover, rgba(255,255,255,0.05)); color: var(--text-secondary, #ccc); }

  .error-strip {
    padding: 6px 12px; background: rgba(244, 68, 68, 0.08);
    border: 1px solid rgba(244, 68, 68, 0.25); border-radius: 6px;
    color: #f87171; font-size: 11px;
  }

  /* ─── Summary strip ─── */
  .summary {
    display: flex; gap: 1px; background: var(--border-primary, #1a1a24);
    border-radius: 8px; overflow: hidden;
  }
  .summary-cell {
    flex: 1; padding: 10px 10px; background: var(--bg-secondary, #0d0d12);
    display: flex; flex-direction: column; align-items: center; gap: 2px;
  }
  .s-label { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.5px; }
  .s-value { font-size: 15px; font-weight: 700; font-family: monospace; color: var(--text-primary, #fff); }
  .s-sub { font-size: 8px; color: var(--text-disabled, #555); font-family: monospace; text-align: center; }

  /* ─── Memory bar ─── */
  .mem-bar-container {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px; padding: 8px 14px;
  }
  .mem-bar {
    display: flex; height: 12px; border-radius: 3px; overflow: hidden;
    background: rgba(255,255,255,0.03);
  }
  .mem-seg { height: 100%; transition: width 0.3s; }
  .mem-seg.wired { background: #e74c3c; }
  .mem-seg.active { background: #f39c12; }
  .mem-seg.inactive { background: #3498db; }
  .mem-seg.compressed { background: #9b59b6; }
  .mem-legend { display: flex; gap: 12px; margin-top: 5px; flex-wrap: wrap; }
  .leg { font-size: 10px; color: var(--text-muted, #888); display: flex; align-items: center; gap: 4px; font-family: monospace; }
  .dot { width: 8px; height: 8px; border-radius: 2px; }
  .dot.wired { background: #e74c3c; }
  .dot.active { background: #f39c12; }
  .dot.inactive { background: #3498db; }
  .dot.compressed { background: #9b59b6; }
  .dot.free { background: rgba(255,255,255,0.08); }

  /* ─── Process table ─── */
  .proc-table { padding: 0 14px 8px; }
  .proc-row {
    display: flex; align-items: center; gap: 6px;
    font-size: 11px; padding: 3px 0;
    border-bottom: 1px solid rgba(255,255,255,0.03);
  }
  .proc-row.proc-header {
    color: var(--text-disabled, #666); font-weight: 600;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
    padding-bottom: 4px; margin-bottom: 2px;
  }
  .proc-row.proc-rust { color: #60a5fa; }
  .pc-cat { width: 100px; }
  .pc-name { flex: 1; font-family: monospace; font-size: 10px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pc-pid { width: 55px; font-family: monospace; text-align: right; color: var(--text-disabled, #666); }
  .pc-rss { width: 70px; font-family: monospace; text-align: right; }
  .pc-cpu { width: 50px; font-family: monospace; text-align: right; }
  .cat-badge {
    font-size: 9px; padding: 1px 5px; border-radius: 3px;
    display: inline-block;
  }
  .cat-badge.rust { background: rgba(96, 165, 250, 0.15); color: #60a5fa; }
  .cat-badge.webkit-content { background: rgba(250, 204, 21, 0.12); color: #facc15; }
  .cat-badge.webkit-gpu { background: rgba(192, 132, 252, 0.12); color: #c084fc; }
  .cat-badge.webkit-network { background: rgba(74, 222, 128, 0.12); color: #4ade80; }
  .cat-badge.webkit-other { background: rgba(255,255,255,0.05); color: var(--text-muted, #888); }
  .cat-badge.child { background: rgba(255,255,255,0.05); color: var(--text-muted, #888); }

  /* ─── GPU row ─── */
  .gpu-row {
    display: flex !important; gap: 0; flex-wrap: wrap;
  }
  .gpu-stat {
    flex: 1; min-width: 100px; padding: 6px 12px;
    display: flex; flex-direction: column; align-items: center; gap: 2px;
    border-right: 1px solid var(--border-primary, #1a1a24);
  }
  .gpu-stat:last-child { border-right: none; }
  .gpu-label { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; }
  .gpu-value { font-size: 14px; font-weight: 600; font-family: monospace; color: var(--text-primary, #fff); }

  /* ─── Card grid ─── */
  .grid {
    display: grid; grid-template-columns: 1fr 1fr; gap: 10px;
  }
  .card {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px; overflow: hidden;
    display: flex; flex-direction: column;
  }
  .card.wide { grid-column: span 2; }

  .card-hdr {
    display: flex; align-items: center; gap: 8px;
    padding: 8px 14px; background: var(--bg-tertiary, #1a1a24);
  }
  .card-title { font-size: 13px; font-weight: 600; color: var(--text-primary, #fff); }
  .card-sub { margin-left: auto; font-size: 11px; font-family: monospace; color: var(--text-muted, #888); }
  .badge {
    font-size: 9px; padding: 1px 6px; border-radius: 3px;
    text-transform: uppercase; letter-spacing: 0.3px;
  }
  .badge.green { background: rgba(76, 175, 80, 0.15); color: #4CAF50; }
  .badge.gray { background: rgba(255,255,255,0.05); color: var(--text-disabled, #666); }
  .badge.red { background: rgba(244, 68, 68, 0.12); color: #f87171; font-family: monospace; font-weight: 600; }

  .card-body { padding: 6px 14px 10px; flex: 1; }

  .card-foot {
    display: flex; align-items: center; gap: 10px;
    padding: 6px 14px; border-top: 1px solid var(--border-primary, #1a1a24);
    background: rgba(255,255,255,0.015);
  }

  .stat {
    display: flex; align-items: center; gap: 10px;
    font-size: 12px; padding: 3px 0;
  }
  .k { color: var(--text-muted, #888); flex: 1; }
  .v { font-family: monospace; color: var(--text-primary, #fff); min-width: 50px; text-align: right; }
  .v.accent { color: #60a5fa; }
  .v.mono { font-size: 11px; text-align: right; max-width: 200px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .v.foot-total { font-weight: 700; font-size: 12px; color: var(--text-primary, #fff); }
  .v-sub { font-family: monospace; color: var(--text-disabled, #555); font-size: 10px; min-width: 60px; text-align: right; }

  .clear-btn {
    font-size: 9px; padding: 1px 6px;
    border: 1px solid var(--accent-warning, #fa0); border-radius: 3px;
    background: transparent; color: var(--accent-warning, #fa0); cursor: pointer;
  }
  .clear-btn:hover { background: rgba(255, 170, 0, 0.12); }
  .kill-btn {
    font-size: 9px; padding: 2px 8px;
    border: 1px solid var(--accent-error, #f44); border-radius: 3px;
    background: transparent; color: var(--accent-error, #f44); cursor: pointer;
  }
  .kill-btn:hover:not(:disabled) { background: rgba(244, 68, 68, 0.15); }
  .kill-btn:disabled { opacity: 0.4; cursor: default; }

  @media (max-width: 700px) {
    .grid { grid-template-columns: 1fr; }
    .card.wide { grid-column: span 1; }
    .summary { flex-wrap: wrap; }
    .summary-cell { min-width: 100px; }
  }
</style>
