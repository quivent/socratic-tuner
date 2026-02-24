<script>
  /**
   * ExplorePanel -- Scientific instrument panel for session exploration,
   * embedding inspection, zone signal analysis, and raw signal verification.
   *
   * Register-table layout throughout. Monospace numerics, 4dp precision.
   * All data from TorchTuner Tauri commands via torchTunerApi.
   */

  import { onMount } from 'svelte';
  import {
    ttListSessions, ttClearSession, ttEmbeddings,
    ttGenerationInternals, ttGetStatus
  } from '../../lib/torchTunerApi.js';

  export let connected = false;
  export let serverUrl = '';

  // ── Zone metadata ───────────────────────────────────────────────
  const ZONE_META = {
    GLU:  { color: '#4ade80', role: 'Excitatory',  layers: 'L0-L9',   desc: 'Foundational activation: token-level pattern matching and feature extraction' },
    GABA: { color: '#60a5fa', role: 'Inhibitory',  layers: 'L10-L19', desc: 'Competitive suppression: filters weak signals, sharpens representations' },
    ACh:  { color: '#facc15', role: 'Modulatory',  layers: 'L20-L49', desc: 'Coherence binding: contextual integration across attention heads' },
    NE:   { color: '#c084fc', role: 'Arousal',     layers: 'L50-L69', desc: 'Salience detection: gates novel or high-information content' },
    DA:   { color: '#f87171', role: 'Reward',      layers: 'L70-L79', desc: 'Learning signal: consolidation weight for training candidates' },
  };

  // ── Session browser state ───────────────────────────────────────
  let sessions = [];
  let sortCol = 'idle_secs';
  let sortAsc = true;

  // ── Embedding inspector state ───────────────────────────────────
  let embeddingText = '';
  let embeddingLayer = 40;
  let embeddingResult = null;
  let embeddingLoading = false;

  // ── Generation internals state ──────────────────────────────────
  let internalsData = null;
  let internalsLoading = false;
  let rawExpanded = false;

  // ── Server info state ───────────────────────────────────────────
  let serverStatus = null;

  // ── Formatting helpers ──────────────────────────────────────────

  function fp(v, d = 4) {
    return v == null || isNaN(v) ? '\u2014' : v.toFixed(d);
  }

  function shortId(id) {
    return id ? id.slice(0, 12) : '\u2014';
  }

  function isoDate(ts) {
    if (!ts) return '\u2014';
    try {
      return new Date(ts * 1000).toISOString().slice(0, 19).replace('T', ' ');
    } catch {
      return '\u2014';
    }
  }

  function formatBytes(bytes) {
    if (bytes == null) return '\u2014';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1048576) return (bytes / 1024).toFixed(1) + ' KB';
    return (bytes / 1048576).toFixed(1) + ' MB';
  }

  // ── Session browser ─────────────────────────────────────────────

  onMount(() => {
    if (connected) {
      refreshSessions();
      refreshServerInfo();
    }
  });

  async function refreshSessions() {
    try {
      const result = await ttListSessions();
      sessions = result?.sessions || [];
    } catch { sessions = []; }
  }

  async function handleClear(sid) {
    try {
      await ttClearSession(sid);
      await refreshSessions();
    } catch {}
  }

  function toggleSort(col) {
    if (sortCol === col) {
      sortAsc = !sortAsc;
    } else {
      sortCol = col;
      sortAsc = col === 'session_id'; // alpha ascending, numeric descending by default
    }
  }

  $: sortedSessions = (() => {
    const arr = [...sessions];
    arr.sort((a, b) => {
      let va = a[sortCol], vb = b[sortCol];
      if (typeof va === 'string') {
        return sortAsc ? va.localeCompare(vb) : vb.localeCompare(va);
      }
      va = va ?? 0; vb = vb ?? 0;
      return sortAsc ? va - vb : vb - va;
    });
    return arr;
  })();

  function sortIndicator(col) {
    if (sortCol !== col) return '';
    return sortAsc ? ' \u25B2' : ' \u25BC';
  }

  // ── Embedding inspector ─────────────────────────────────────────

  async function handleEmbeddings() {
    if (!embeddingText.trim()) return;
    embeddingLoading = true;
    try {
      embeddingResult = await ttEmbeddings(embeddingText.trim(), embeddingLayer);
    } catch (e) {
      console.error('Embeddings failed:', e);
      embeddingResult = null;
    } finally {
      embeddingLoading = false;
    }
  }

  // Embedding statistics (reactive)
  $: embedding = embeddingResult?.embedding || [];
  $: embDim = embedding.length;
  $: embL2 = embDim > 0 ? Math.sqrt(embedding.reduce((s, v) => s + v * v, 0)) : 0;
  $: embMean = embDim > 0 ? embedding.reduce((s, v) => s + v, 0) / embDim : 0;
  $: embStd = embDim > 1 ? Math.sqrt(embedding.reduce((s, v) => s + (v - embMean) ** 2, 0) / (embDim - 1)) : 0;
  $: embMin = embDim > 0 ? Math.min(...embedding) : 0;
  $: embMax = embDim > 0 ? Math.max(...embedding) : 0;
  $: embMinIdx = embDim > 0 ? embedding.indexOf(embMin) : -1;
  $: embMaxIdx = embDim > 0 ? embedding.indexOf(embMax) : -1;
  $: embSparsity = embDim > 0 ? (embedding.filter(v => Math.abs(v) < 0.001).length / embDim * 100) : 0;
  $: embAbsMax = embDim > 0 ? Math.max(Math.abs(embMin), Math.abs(embMax)) : 1;

  // Embedding grid: 4 values per row
  $: embGrid = (() => {
    const rows = [];
    for (let i = 0; i < embedding.length; i += 4) {
      rows.push(embedding.slice(i, i + 4).map((v, j) => ({ idx: i + j, val: v })));
    }
    return rows;
  })();

  // ── Generation internals ────────────────────────────────────────

  async function handleGetInternals() {
    internalsLoading = true;
    try {
      internalsData = await ttGenerationInternals();
    } catch (e) {
      console.error('Internals failed:', e);
      internalsData = null;
    } finally {
      internalsLoading = false;
    }
  }

  $: zoneEntries = (() => {
    if (!internalsData?.zone_summary) return [];
    return Object.entries(internalsData.zone_summary).map(([zone, val]) => {
      const key = zone.toUpperCase();
      const meta = ZONE_META[key] || { color: '#888', role: 'Unknown', layers: '\u2014', desc: '\u2014' };
      let interpretation = '\u2014';
      if (typeof val === 'number') {
        if (val > 0.08) interpretation = 'Strong activation \u2014 high signal contribution';
        else if (val > 0.04) interpretation = 'Moderate activation \u2014 normal operating range';
        else if (val > 0.01) interpretation = 'Weak activation \u2014 below baseline';
        else interpretation = 'Near-zero \u2014 effectively silent';
      }
      return { zone: key, val, meta, interpretation };
    });
  })();

  // ── Server info ─────────────────────────────────────────────────

  async function refreshServerInfo() {
    try {
      serverStatus = await ttGetStatus();
    } catch { serverStatus = null; }
  }
</script>

<div class="explore">
  <!-- ============================================================ -->
  <!-- SECTION 1: Server Info Register                               -->
  <!-- ============================================================ -->
  <div class="section-header">
    <span>SERVER</span>
    <button class="hdr-btn" on:click={refreshServerInfo}>Refresh</button>
  </div>
  <table class="reg-table">
    <tr>
      <td class="lbl">URL</td>
      <td class="val mono" colspan="3">{serverUrl || '\u2014'}</td>
    </tr>
    <tr>
      <td class="lbl">Status</td>
      <td class="val">
        <span class="dot" class:on={connected}></span>
        <span style="color: {connected ? '#4ade80' : '#f87171'}">{connected ? 'ONLINE' : 'OFFLINE'}</span>
      </td>
      <td class="lbl">Model</td>
      <td class="val mono">{serverStatus?.model_name ?? '\u2014'}</td>
    </tr>
    <tr>
      <td class="lbl">Session</td>
      <td class="val mono">{serverStatus?.session_id ? shortId(serverStatus.session_id) : '\u2014'}</td>
      <td class="lbl">Turns</td>
      <td class="val num">{serverStatus?.turn_count ?? '\u2014'}</td>
    </tr>
    <tr>
      <td class="lbl">Avg DA</td>
      <td class="val num">{fp(serverStatus?.avg_da)}</td>
      <td class="lbl">Avg tok/s</td>
      <td class="val num">{fp(serverStatus?.avg_tps, 1)}</td>
    </tr>
  </table>

  <!-- ============================================================ -->
  <!-- SECTION 2: Session Browser                                    -->
  <!-- ============================================================ -->
  <div class="section-header">
    <span>SESSIONS</span>
    <button class="hdr-btn" on:click={refreshSessions}>Refresh</button>
  </div>
  {#if sortedSessions.length > 0}
    <table class="reg-table sortable">
      <thead>
        <tr>
          <th class="clickable" on:click={() => toggleSort('session_id')}>Session ID{sortIndicator('session_id')}</th>
          <th class="clickable r" on:click={() => toggleSort('token_count')}>Tokens{sortIndicator('token_count')}</th>
          <th class="clickable r" on:click={() => toggleSort('idle_secs')}>Idle{sortIndicator('idle_secs')}</th>
          <th class="act"></th>
        </tr>
      </thead>
      <tbody>
        {#each sortedSessions as s}
          <tr>
            <td class="val mono">{shortId(s.session_id)}</td>
            <td class="val num r">{s.token_count ?? '\u2014'}</td>
            <td class="val num r">{s.idle_secs != null ? Math.round(s.idle_secs) + 's' : '\u2014'}</td>
            <td class="act">
              <button class="text-btn" on:click={() => handleClear(s.session_id)}>Clear</button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <span class="empty">No active sessions</span>
  {/if}

  <!-- ============================================================ -->
  <!-- SECTION 3: Embedding Inspector                                -->
  <!-- ============================================================ -->
  <div class="section-header"><span>EMBEDDING INSPECTOR</span></div>
  <div class="embed-controls">
    <input type="text" class="text-input" bind:value={embeddingText} placeholder="Text to embed..." on:keydown={(e) => e.key === 'Enter' && handleEmbeddings()} />
    <div class="layer-ctl">
      <span class="lbl">Layer</span>
      <input type="number" class="num-input" bind:value={embeddingLayer} min="0" max="79" />
    </div>
    <button class="hdr-btn primary" on:click={handleEmbeddings} disabled={!embeddingText.trim() || embeddingLoading}>
      {embeddingLoading ? '...' : 'Extract'}
    </button>
  </div>

  {#if embeddingResult && embDim > 0}
    <!-- Summary statistics -->
    <table class="reg-table compact">
      <tr>
        <td class="lbl">Dim</td>
        <td class="val num">{embDim}</td>
        <td class="lbl">L2 Norm</td>
        <td class="val num">{fp(embL2)}</td>
      </tr>
      <tr>
        <td class="lbl">Mean</td>
        <td class="val num">{fp(embMean)}</td>
        <td class="lbl">Std Dev</td>
        <td class="val num">{fp(embStd)}</td>
      </tr>
      <tr>
        <td class="lbl">Min</td>
        <td class="val num"><span class="dim">[{embMinIdx}]</span> {fp(embMin)}</td>
        <td class="lbl">Max</td>
        <td class="val num"><span class="dim">[{embMaxIdx}]</span> {fp(embMax)}</td>
      </tr>
      <tr>
        <td class="lbl">Sparsity</td>
        <td class="val num" colspan="3">{embSparsity.toFixed(1)}% near-zero (&lt;0.001)</td>
      </tr>
    </table>

    <!-- SVG bar chart of embedding values -->
    <div class="embed-chart">
      <svg viewBox="0 0 {embDim} 40" preserveAspectRatio="none">
        {#each embedding as v, i}
          {@const h = embAbsMax > 0 ? (Math.abs(v) / embAbsMax) * 18 : 0}
          {@const y = v >= 0 ? 20 - h : 20}
          <rect
            x={i}
            {y}
            width="0.8"
            height={Math.max(h, 0.2)}
            fill={v >= 0 ? '#60a5fa' : '#f87171'}
            opacity="0.85"
          />
        {/each}
        <!-- zero line -->
        <line x1="0" y1="20" x2={embDim} y2="20" stroke="rgba(255,255,255,0.15)" stroke-width="0.3" />
        <!-- axis labels -->
        <text x="1" y="38" class="chart-label">0</text>
        <text x={embDim / 2} y="38" class="chart-label" text-anchor="middle">{Math.floor(embDim / 2)}</text>
        <text x={embDim - 1} y="38" class="chart-label" text-anchor="end">{embDim - 1}</text>
      </svg>
      <div class="chart-legend">
        <span class="legend-item" style="color: #60a5fa">+ positive</span>
        <span class="legend-item" style="color: #f87171">- negative</span>
      </div>
    </div>

    <!-- Compact embedding grid (4 per row) -->
    <details class="raw-section">
      <summary>Embedding vector ({embDim}d)</summary>
      <div class="embed-grid">
        {#each embGrid as row}
          <div class="embed-row">
            {#each row as cell}
              <span class="embed-cell">
                <span class="dim">[{cell.idx.toString().padStart(3, ' ')}]</span>
                <span class:neg={cell.val < 0}>{cell.val >= 0 ? '+' : ''}{cell.val.toFixed(4)}</span>
              </span>
            {/each}
          </div>
        {/each}
      </div>
    </details>
  {/if}

  <!-- ============================================================ -->
  <!-- SECTION 4: Zone Signal Detail                                 -->
  <!-- ============================================================ -->
  <div class="section-header">
    <span>ZONE SIGNALS</span>
    <button class="hdr-btn" on:click={handleGetInternals} disabled={internalsLoading}>
      {internalsLoading ? '...' : 'Sample'}
    </button>
  </div>

  {#if zoneEntries.length > 0}
    <table class="reg-table zone-table">
      <thead>
        <tr>
          <th>Zone</th>
          <th>Layers</th>
          <th>Role</th>
          <th class="r">Value</th>
        </tr>
      </thead>
      <tbody>
        {#each zoneEntries as z}
          <tr>
            <td class="val">
              <span class="zone-dot" style="background: {z.meta.color}"></span>
              <span style="color: {z.meta.color}; font-weight: 700">{z.zone}</span>
            </td>
            <td class="val mono dim">{z.meta.layers}</td>
            <td class="val dim">{z.meta.role}</td>
            <td class="val num r" style="color: {z.meta.color}">{fp(z.val)}</td>
          </tr>
          <tr class="interp-row">
            <td colspan="4" class="interp">{z.interpretation}</td>
          </tr>
        {/each}
      </tbody>
    </table>

    {#if internalsData?.num_tokens}
      <div class="internals-meta">
        <span class="lbl">Tokens sampled:</span>
        <span class="val num">{internalsData.num_tokens}</span>
      </div>
    {/if}
  {:else}
    <span class="empty">No zone data. Click Sample to fetch generation internals.</span>
  {/if}

  <!-- ============================================================ -->
  <!-- SECTION 5: Raw Signal Dump                                    -->
  <!-- ============================================================ -->
  {#if internalsData}
    <details class="raw-section" bind:open={rawExpanded}>
      <summary>Raw signal dump</summary>
      <pre class="raw-dump">{JSON.stringify(internalsData, null, 2)}</pre>
    </details>
  {/if}
</div>

<style>
  .explore {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-family: 'SF Mono', 'Menlo', 'Consolas', monospace;
    font-size: 10px;
    line-height: 1.3;
    color: var(--text-secondary);
    user-select: text;
  }

  /* ── Section headers ──────────────────────────────────────────── */
  .section-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 8px;
    font-weight: 800;
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: var(--text-disabled);
    padding: 3px 4px 1px;
    margin-top: 2px;
    border-top: 1px solid var(--border-primary);
  }

  .section-header:first-child {
    border-top: none;
    margin-top: 0;
  }

  .hdr-btn {
    padding: 1px 6px;
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
    background: var(--bg-tertiary);
    color: var(--text-muted);
    font-size: 8px;
    font-weight: 600;
    font-family: inherit;
    letter-spacing: 0.5px;
    text-transform: uppercase;
    cursor: pointer;
    transition: all 0.15s;
  }
  .hdr-btn:hover:not(:disabled) { color: var(--text-primary); background: var(--bg-elevated, var(--bg-tertiary)); }
  .hdr-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .hdr-btn.primary { border-color: var(--accent-primary); color: var(--accent-primary); }

  /* ── Register table ───────────────────────────────────────────── */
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
    border-bottom: 1px solid rgba(255,255,255,0.04);
  }

  .reg-table th.clickable {
    cursor: pointer;
    user-select: none;
  }
  .reg-table th.clickable:hover {
    color: var(--text-muted);
  }

  .reg-table th.r,
  .reg-table td.r { text-align: right; }

  .reg-table td {
    padding: 1px 4px;
    vertical-align: middle;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .reg-table tr:hover {
    background: rgba(255,255,255,0.02);
  }

  .reg-table.compact td { padding: 0px 4px; }

  .reg-table th.act,
  .reg-table td.act { width: 36px; text-align: right; }

  /* ── Cell types ───────────────────────────────────────────────── */
  .lbl {
    font-size: 9px;
    color: var(--text-disabled);
    font-weight: 600;
    letter-spacing: 0.3px;
    width: 22%;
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
  }

  .dim { color: var(--text-disabled); font-size: 9px; }
  .neg { color: #f87171; }

  .empty {
    font-size: 9px;
    color: var(--text-disabled);
    padding: 2px 4px;
  }

  /* ── Status dot ───────────────────────────────────────────────── */
  .dot {
    display: inline-block;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: #f87171;
    margin-right: 3px;
    vertical-align: middle;
  }
  .dot.on {
    background: #4ade80;
    box-shadow: 0 0 4px #4ade80;
  }

  /* ── Zone dot ─────────────────────────────────────────────────── */
  .zone-dot {
    display: inline-block;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    margin-right: 4px;
    vertical-align: middle;
  }

  /* ── Zone table ───────────────────────────────────────────────── */
  .zone-table tbody tr:hover {
    background: rgba(255,255,255,0.02);
  }

  .interp-row td {
    padding: 0 4px 3px 18px;
  }

  .interp {
    font-size: 9px;
    color: var(--text-disabled);
    font-style: italic;
    white-space: normal;
    line-height: 1.2;
  }

  .interp-row:hover {
    background: transparent !important;
  }

  .internals-meta {
    display: flex;
    gap: 4px;
    padding: 2px 4px;
    align-items: baseline;
  }

  /* ── Text btn ─────────────────────────────────────────────────── */
  .text-btn {
    background: none;
    border: none;
    color: #fb923c;
    font-size: 9px;
    font-family: inherit;
    cursor: pointer;
    padding: 0 2px;
  }
  .text-btn:hover { text-decoration: underline; }

  /* ── Embedding controls ───────────────────────────────────────── */
  .embed-controls {
    display: flex;
    gap: 4px;
    align-items: flex-end;
    padding: 2px 0;
  }

  .text-input {
    flex: 1;
    padding: 3px 6px;
    min-width: 0;
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
    background: var(--bg-input, var(--bg-tertiary));
    color: var(--text-primary);
    font-size: 10px;
    font-family: inherit;
    box-sizing: border-box;
  }
  .text-input:focus { border-color: var(--accent-primary); outline: none; }

  .layer-ctl {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .layer-ctl .lbl { font-size: 8px; }

  .num-input {
    width: 38px;
    padding: 3px 2px;
    text-align: center;
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
    background: var(--bg-input, var(--bg-tertiary));
    color: var(--text-primary);
    font-size: 10px;
    font-family: inherit;
  }

  /* ── Embedding chart ──────────────────────────────────────────── */
  .embed-chart {
    padding: 2px 0;
  }

  .embed-chart svg {
    width: 100%;
    height: 40px;
    background: rgba(0,0,0,0.15);
    border-radius: 2px;
  }

  .embed-chart .chart-label {
    font-size: 3px;
    fill: var(--text-disabled);
    font-family: inherit;
  }

  .chart-legend {
    display: flex;
    gap: 8px;
    padding: 1px 2px;
  }

  .legend-item {
    font-size: 8px;
    font-weight: 600;
  }

  /* ── Embedding grid ───────────────────────────────────────────── */
  .embed-grid {
    max-height: 160px;
    overflow-y: auto;
    padding: 2px 0;
  }

  .embed-row {
    display: flex;
    gap: 0;
  }

  .embed-cell {
    flex: 1;
    font-size: 9px;
    padding: 0 2px;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.3px;
  }

  /* ── Raw signal dump ──────────────────────────────────────────── */
  .raw-section {
    margin-top: 2px;
  }

  .raw-section summary {
    font-size: 9px;
    font-weight: 600;
    color: var(--text-muted);
    cursor: pointer;
    padding: 2px 4px;
    user-select: none;
    letter-spacing: 0.3px;
  }

  .raw-section summary:hover {
    color: var(--text-primary);
  }

  .raw-dump {
    font-size: 9px;
    color: var(--text-disabled);
    background: rgba(0,0,0,0.2);
    border-radius: 2px;
    padding: 4px 6px;
    margin: 2px 0 0;
    max-height: 200px;
    overflow: auto;
    white-space: pre;
    font-family: inherit;
    line-height: 1.4;
    border: 1px solid rgba(255,255,255,0.04);
  }
</style>
