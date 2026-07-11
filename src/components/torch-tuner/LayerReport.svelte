<script>
  import { ttGetLayers } from '../../lib/torchTunerApi.js';
  import { ZONE_COLORS, ZONE_ORDER } from '../../lib/zoneConstants.js';

  export let turns = [];
  export let selectedTurnIdx = null;

  let report = null;
  let error = null;
  let sortCol = 'layer_idx';
  let sortAsc = true;
  let zoneFilter = { GLU: true, GABA: true, ACh: true, NE: true, DA: true };
  let showDelta = false;

  const BASE_COLUMNS = [
    { key: 'layer_idx', label: 'Layer', align: 'right', width: '36px' },
    { key: 'zone',      label: 'Zone',  align: 'left',  width: '48px' },
    { key: 'mean',      label: 'Mean',  align: 'right', width: '72px' },
    { key: 'max',       label: 'Max',   align: 'right', width: '72px' },
    { key: 'std_dev',   label: 'StdDev',align: 'right', width: '72px' },
    { key: 'delta_pct', label: 'Delta',  align: 'right', width: '56px' },
    { key: 'pctile',    label: 'Pctile', align: 'right', width: '36px' },
    { key: 'bar',       label: '',       align: 'left',  width: '54px' },
  ];

  // Forward pass columns — only shown when data is present
  const FWD_COLUMNS = [
    { key: 'attn_entropy',      label: 'AtnEnt',  align: 'right', width: '56px' },
    { key: 'residual_norm',     label: 'ResNrm',  align: 'right', width: '56px' },
    { key: 'residual_cosine',   label: 'ResCos',  align: 'right', width: '56px' },
    { key: 'gate_sparsity',     label: 'GateSp',  align: 'right', width: '56px' },
    { key: 'rms_scale',         label: 'RMS',     align: 'right', width: '56px' },
    { key: 'sparsity',          label: 'KVSpar',  align: 'right', width: '56px' },
    { key: 'q_proj_norm',       label: 'QNorm',   align: 'right', width: '56px' },
    { key: 'q_k_cosine',        label: 'QKCos',   align: 'right', width: '56px' },
    { key: 'logit_confidence',  label: 'LLConf',  align: 'right', width: '56px' },
    { key: 'logit_top_token',   label: 'LLTok',   align: 'right', width: '44px' },
    { key: 'entropy_lens',      label: 'EntL',    align: 'right', width: '56px' },
    { key: 'entropy_lens_deriv',label: 'EntLD',   align: 'right', width: '56px' },
    { key: 'spectral_centroid', label: 'SpCen',   align: 'right', width: '56px' },
    { key: 'spectral_bandwidth',label: 'SpBW',    align: 'right', width: '56px' },
    { key: 'spectral_rolloff',  label: 'SpRol',   align: 'right', width: '56px' },
  ];

  // Check if any layer has forward pass data
  $: hasFwdData = enrichedLayers.some(l =>
    l.attn_entropy != null || l.residual_norm != null || l.residual_cosine != null ||
    l.gate_sparsity != null || l.rms_scale != null || l.sparsity != null ||
    l.q_proj_norm != null || l.q_k_cosine != null || l.logit_confidence != null ||
    l.entropy_lens != null || l.spectral_centroid != null
  );

  $: COLUMNS = hasFwdData
    ? [...BASE_COLUMNS.slice(0, -1), ...FWD_COLUMNS, BASE_COLUMNS[BASE_COLUMNS.length - 1]]
    : BASE_COLUMNS;

  // ── Data loading ──────────────────────────────────────────────────────

  async function loadReport(idx) {
    try {
      error = null;
      report = await ttGetLayers(idx);
    } catch (e) {
      error = e.toString();
      report = null;
    }
  }

  $: if (turns.length > 0) {
    loadReport(selectedTurnIdx);
  }

  function selectTurn(idx) {
    selectedTurnIdx = idx;
    loadReport(idx);
  }

  // ── Derived computations ──────────────────────────────────────────────

  // Enrich layers with std_dev from turn data and compute percentile ranks
  $: enrichedLayers = (() => {
    if (!report) return [];

    const turnIdx = report.turn_idx;
    const turnData = turns[turnIdx];
    const prevTurnData = turnIdx > 0 ? turns[turnIdx - 1] : null;

    // Compute std dev per layer from raw turn data if available
    const layers = report.layers.map(layer => {
      const stat = turnData?.layer_stats?.[layer.layer_idx];
      const stdDev = stat?.std_dev ?? null;
      const prevStat = prevTurnData?.layer_stats?.[layer.layer_idx];
      const prevMean = prevStat?.mean ?? null;

      // Delta as signed absolute change (4dp)
      let delta = null;
      if (prevMean !== null && prevMean > 1e-8) {
        const d = layer.mean - prevMean;
        if (Math.abs(d) > 1e-6) delta = d;
      }

      // Forward pass signals from layer_stats
      const attn_entropy = stat?.attn_entropy ?? null;
      const residual_norm = stat?.residual_norm ?? null;
      const residual_cosine = stat?.residual_cosine ?? null;
      const gate_sparsity = stat?.gate_sparsity ?? null;
      const rms_scale = stat?.rms_scale ?? null;
      const sparsity = stat?.sparsity ?? null;
      const q_proj_norm = stat?.q_proj_norm ?? null;
      const q_k_cosine = stat?.q_k_cosine ?? null;
      const logit_confidence = stat?.logit_confidence ?? null;
      const logit_top_token = stat?.logit_top_token ?? null;
      const entropy_lens = stat?.entropy_lens ?? null;
      const entropy_lens_deriv = stat?.entropy_lens_deriv ?? null;
      const spectral_centroid = stat?.spectral_centroid ?? null;
      const spectral_bandwidth = stat?.spectral_bandwidth ?? null;
      const spectral_rolloff = stat?.spectral_rolloff ?? null;

      return { ...layer, std_dev: stdDev, delta, attn_entropy, residual_norm, residual_cosine, gate_sparsity, rms_scale, sparsity, q_proj_norm, q_k_cosine, logit_confidence, logit_top_token, entropy_lens, entropy_lens_deriv, spectral_centroid, spectral_bandwidth, spectral_rolloff };
    });

    // Compute percentile rank within each zone
    const zoneGroups = {};
    for (const l of layers) {
      if (!zoneGroups[l.zone]) zoneGroups[l.zone] = [];
      zoneGroups[l.zone].push(l.mean);
    }
    // Sort zone groups ascending
    for (const z in zoneGroups) zoneGroups[z].sort((a, b) => a - b);

    return layers.map(l => {
      const sorted = zoneGroups[l.zone] || [];
      const rank = sorted.filter(v => v < l.mean).length;
      const pctile = sorted.length > 1
        ? Math.round((rank / (sorted.length - 1)) * 100)
        : 50;
      return { ...l, pctile };
    });
  })();

  // Filter by active zones
  $: filteredLayers = enrichedLayers.filter(l => zoneFilter[l.zone]);

  // Sort
  $: sortedLayers = (() => {
    const arr = [...filteredLayers];
    arr.sort((a, b) => {
      let va = a[sortCol], vb = b[sortCol];
      if (va == null && vb == null) return 0;
      if (va == null) return 1;
      if (vb == null) return -1;
      if (typeof va === 'string') return sortAsc ? va.localeCompare(vb) : vb.localeCompare(va);
      return sortAsc ? va - vb : vb - va;
    });
    return arr;
  })();

  // ── Summary statistics ────────────────────────────────────────────────

  $: summary = (() => {
    if (!report || enrichedLayers.length === 0) return null;

    const activeLayers = enrichedLayers.filter(l => l.mean > 1e-8);
    const totalLayers = enrichedLayers.length;
    const activeCount = activeLayers.length;

    const allMeans = enrichedLayers.map(l => l.mean);
    const globalMean = allMeans.reduce((s, v) => s + v, 0) / totalLayers;

    let peakIdx = 0, peakVal = 0;
    for (const l of enrichedLayers) {
      if (l.mean > peakVal) { peakVal = l.mean; peakIdx = l.layer_idx; }
    }

    // Zone means
    const zoneMeans = {};
    for (const z of ZONE_ORDER) {
      const inZone = enrichedLayers.filter(l => l.zone === z);
      zoneMeans[z] = inZone.length > 0
        ? inZone.reduce((s, l) => s + l.mean, 0) / inZone.length
        : 0;
    }

    const mostActiveZone = ZONE_ORDER.reduce((best, z) =>
      zoneMeans[z] > zoneMeans[best] ? z : best, ZONE_ORDER[0]);
    const leastActiveZone = ZONE_ORDER.reduce((best, z) =>
      zoneMeans[z] < zoneMeans[best] ? z : best, ZONE_ORDER[0]);

    return { activeCount, totalLayers, globalMean, peakIdx, peakVal, mostActiveZone, leastActiveZone };
  })();

  // ── Zone summary with trend ───────────────────────────────────────────

  $: zoneSummaries = (() => {
    if (!report) return [];

    const turnIdx = report.turn_idx;
    const prevTurnData = turnIdx > 0 ? turns[turnIdx - 1] : null;

    return report.zones.map(z => {
      const zoneLayers = enrichedLayers.filter(l => l.zone === z.name);
      const means = zoneLayers.map(l => l.mean);
      const n = means.length;
      const avg = n > 0 ? means.reduce((s, v) => s + v, 0) / n : 0;
      const variance = n > 1
        ? means.reduce((s, v) => s + (v - avg) ** 2, 0) / (n - 1)
        : 0;
      const sd = Math.sqrt(variance);

      // Find max layer within zone
      let maxLayer = z.start, maxVal = 0;
      for (const l of zoneLayers) {
        if (l.mean > maxVal) { maxVal = l.mean; maxLayer = l.layer_idx; }
      }

      // Trend: compare zone mean this turn vs previous
      let trend = null;
      if (prevTurnData && prevTurnData.layer_stats) {
        const prevMeans = [];
        for (let i = z.start; i < z.end; i++) {
          prevMeans.push(prevTurnData.layer_stats[i]?.mean ?? 0);
        }
        const prevAvg = prevMeans.length > 0
          ? prevMeans.reduce((s, v) => s + v, 0) / prevMeans.length
          : 0;
        if (prevAvg > 1e-8) {
          const delta = avg - prevAvg;
          if (Math.abs(delta) > 1e-6) trend = delta;
        }
      }

      return { ...z, avg, sd, maxLayer, maxVal, trend };
    });
  })();

  // ── Sorting ───────────────────────────────────────────────────────────

  function toggleSort(col) {
    if (col === 'bar') return;
    if (sortCol === col) {
      sortAsc = !sortAsc;
    } else {
      sortCol = col;
      sortAsc = col === 'layer_idx' || col === 'zone';
    }
  }

  function sortIndicator(col) {
    if (sortCol !== col) return '';
    return sortAsc ? '\u25B4' : '\u25BE';
  }

  // ── Zone filter ───────────────────────────────────────────────────────

  function toggleZone(zone) {
    zoneFilter = { ...zoneFilter, [zone]: !zoneFilter[zone] };
  }

  $: activeZoneCount = ZONE_ORDER.filter(z => zoneFilter[z]).length;

  // ── Formatting ────────────────────────────────────────────────────────

  function fmt6(v) { return v != null ? v.toFixed(6) : '\u2014'; }

  function fmtDelta(v) {
    if (v == null) return '';
    const sign = v > 0 ? '+' : '';
    return sign + v.toFixed(5);
  }
  function fmtPctile(v) { return 'P' + v; }

  function daColor(_da) { return '#f87171'; }

  // Significance: P80+ = hot, P90+ = very hot
  function layerOpacity(pctile) {
    if (pctile >= 90) return 1.0;
    if (pctile >= 75) return 0.85;
    if (pctile >= 50) return 0.6;
    return 0.35;
  }

  function pctileColor(pctile) {
    if (pctile >= 90) return '#f87171'; // top 10% — red hot
    if (pctile >= 75) return '#f59e0b'; // top 25% — orange
    if (pctile >= 50) return '#4ade80'; // above median — green
    return 'var(--text-disabled)';
  }

  function rowGlow(zone, pctile) {
    if (pctile >= 90) return `rgba(${hexToRgb(ZONE_COLORS[zone])}, 0.08)`;
    return 'transparent';
  }

  function hexToRgb(hex) {
    const r = parseInt(hex.slice(1,3), 16);
    const g = parseInt(hex.slice(3,5), 16);
    const b = parseInt(hex.slice(5,7), 16);
    return `${r},${g},${b}`;
  }
</script>

<div class="layer-report">
  <!-- ── Header ──────────────────────────────────────────────────────── -->
  <div class="header-row">
    {#if turns.length > 1}
      <div class="turn-selector">
        <select
          on:change={(e) => selectTurn(parseInt(e.target.value))}
          value={selectedTurnIdx ?? turns.length - 1}
        >
          {#each turns as t, i}
            <option value={i}>T{i} DA:{t.da.toFixed(2)}</option>
          {/each}
        </select>
      </div>
    {/if}
    {#if turns.length > 1}
      <button
        class="delta-toggle"
        class:active={showDelta}
        on:click={() => showDelta = !showDelta}
        title="Show delta from previous turn"
      >Delta</button>
    {/if}
  </div>

  {#if error}
    <div class="error">{error}</div>
  {:else if report && summary}
    <!-- ── Meta bar ──────────────────────────────────────────────────── -->
    <div class="meta-bar">
      <span>T{report.turn_idx}</span>
      <span>DA <strong style="color:{daColor(report.da)}">{report.da.toFixed(3)}</strong></span>
      <span class="prompt" title={report.prompt_preview}>{report.prompt_preview}</span>
    </div>

    <!-- ── Summary statistics ────────────────────────────────────────── -->
    <div class="summary-grid">
      <div class="stat">
        <span class="stat-label">Active</span>
        <span class="stat-value">{summary.activeCount}/{summary.totalLayers}</span>
      </div>
      <div class="stat">
        <span class="stat-label">Mean</span>
        <span class="stat-value">{fmt6(summary.globalMean)}</span>
      </div>
      <div class="stat">
        <span class="stat-label">Peak</span>
        <span class="stat-value">L{summary.peakIdx} {fmt6(summary.peakVal)}</span>
      </div>
      <div class="stat">
        <span class="stat-label">Most</span>
        <span class="stat-value" style="color:{ZONE_COLORS[summary.mostActiveZone]}">{summary.mostActiveZone}</span>
      </div>
      <div class="stat">
        <span class="stat-label">Least</span>
        <span class="stat-value" style="color:{ZONE_COLORS[summary.leastActiveZone]}">{summary.leastActiveZone}</span>
      </div>
    </div>

    <!-- ── Zone filter pills ─────────────────────────────────────────── -->
    <div class="filter-row">
      <span class="filter-count">{filteredLayers.length}/{enrichedLayers.length}</span>
      {#each ZONE_ORDER as zone}
        <button
          class="zone-pill"
          class:off={!zoneFilter[zone]}
          style="--zc:{ZONE_COLORS[zone]}"
          on:click={() => toggleZone(zone)}
        >{zone}</button>
      {/each}
    </div>

    <!-- ── Layer table ───────────────────────────────────────────────── -->
    <div class="table-wrap">
      <table>
        <thead>
          <tr>
            {#each COLUMNS as col}
              {#if col.key !== 'delta_pct' || showDelta}
                <th
                  class="col-{col.key}"
                  style="text-align:{col.align}; width:{col.width}"
                  on:click={() => toggleSort(col.key)}
                  class:sortable={col.key !== 'bar'}
                >
                  {col.label}{sortIndicator(col.key)}
                </th>
              {/if}
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each sortedLayers as layer (layer.layer_idx)}
            <tr class="data-row" class:hot={layer.pctile >= 90} style="background:{rowGlow(layer.zone, layer.pctile)}">
              <td class="col-idx" style="color:{ZONE_COLORS[layer.zone]}; opacity:{layerOpacity(layer.pctile)}">{layer.layer_idx}</td>
              <td class="col-zone">
                <span class="zone-badge" style="background:{ZONE_COLORS[layer.zone]}20; color:{ZONE_COLORS[layer.zone]}; border:1px solid {ZONE_COLORS[layer.zone]}40">
                  {layer.zone}
                </span>
              </td>
              <td class="col-num" style="color:{ZONE_COLORS[layer.zone]}; opacity:{layerOpacity(layer.pctile)}">{fmt6(layer.mean)}</td>
              <td class="col-num" style="opacity:{layerOpacity(layer.pctile)}">{fmt6(layer.max)}</td>
              <td class="col-num" style="opacity:{layerOpacity(layer.pctile)}">{fmt6(layer.std_dev)}</td>
              {#if showDelta}
                <td class="col-delta" class:pos={layer.delta > 0} class:neg={layer.delta < 0}>
                  {fmtDelta(layer.delta)}
                </td>
              {/if}
              {#if hasFwdData}
                {#each FWD_COLUMNS as col}
                  <td class="col-num" style="opacity:{layerOpacity(layer.pctile)}">
                    {#if col.key === 'logit_top_token'}
                      {layer[col.key] != null ? layer[col.key] : '\u2014'}
                    {:else}
                      {fmt6(layer[col.key])}
                    {/if}
                  </td>
                {/each}
              {/if}
              <td class="col-pctile" style="color:{pctileColor(layer.pctile)}; font-weight:{layer.pctile >= 75 ? 700 : 400}">{fmtPctile(layer.pctile)}</td>
              <td class="col-bar">
                <svg width="50" height="6" viewBox="0 0 50 6">
                  <rect x="0" y="0" width="50" height="6" rx="1" fill="rgba(255,255,255,0.04)" />
                  <rect x="0" y="0" width={layer.bar_pct * 50} height="6" rx="1" fill={ZONE_COLORS[layer.zone]} opacity="0.85" />
                </svg>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <!-- ── Zone summary ──────────────────────────────────────────────── -->
    <div class="zone-section">
      <div class="zone-section-label">Zone Summary</div>
      {#each zoneSummaries as z}
        <div class="zone-row">
          <span class="zone-dot" style="background:{ZONE_COLORS[z.name]}"></span>
          <span class="zone-name" style="color:{ZONE_COLORS[z.name]}">{z.name}</span>
          <span class="zone-range">[{z.start}-{z.end})</span>
          <span class="zone-stat">{fmt6(z.avg)}&plusmn;{fmt6(z.sd)}</span>
          <span class="zone-peak">L{z.maxLayer}={fmt6(z.maxVal)}</span>
          {#if z.trend !== null}
            <span class="zone-trend" class:trend-up={z.trend > 0} class:trend-down={z.trend < 0}>
              {z.trend > 0 ? '\u25B2' : '\u25BC'}{fmt6(Math.abs(z.trend))}
            </span>
          {:else}
            <span class="zone-trend neutral">\u2500</span>
          {/if}
        </div>
      {/each}
    </div>
  {:else if turns.length === 0}
    <div class="empty">No turns recorded.</div>
  {:else}
    <div class="empty">Loading layer data...</div>
  {/if}
</div>

<style>
  /* ── Root ─────────────────────────────────────────────────────────── */
  .layer-report {
    height: 100%;
    display: flex;
    flex-direction: column;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-variant-numeric: tabular-nums;
    color: var(--text-secondary, #b0b0b0);
  }

  /* ── Header ────────────────────────────────────────────────────────── */
  .header-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 4px;
  }

  .turn-selector select {
    background: var(--bg-input, #1a1a2e);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 3px;
    color: var(--text-secondary, #b0b0b0);
    font-size: 9px;
    font-family: inherit;
    padding: 1px 4px;
  }

  .delta-toggle {
    margin-left: auto;
    background: var(--bg-tertiary, #1a1a2e);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 3px;
    color: var(--text-muted, #666);
    font-size: 9px;
    font-family: inherit;
    padding: 1px 6px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .delta-toggle:hover { border-color: var(--text-muted, #666); }
  .delta-toggle.active {
    background: rgba(96, 165, 250, 0.12);
    border-color: #60a5fa;
    color: #60a5fa;
  }

  /* ── Meta bar ──────────────────────────────────────────────────────── */
  .meta-bar {
    display: flex;
    gap: 10px;
    align-items: center;
    font-size: 9px;
    color: var(--text-muted, #666);
    padding: 3px 6px;
    background: var(--bg-tertiary, #141420);
    border-radius: 3px;
    margin-bottom: 4px;
  }

  .meta-bar .prompt {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-disabled, #444);
  }

  /* ── Summary statistics ────────────────────────────────────────────── */
  .summary-grid {
    display: flex;
    gap: 2px;
    margin-bottom: 4px;
  }

  .stat {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 3px 4px;
    background: var(--bg-tertiary, #141420);
    border-radius: 3px;
  }

  .stat-label {
    font-size: 8px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-disabled, #555);
  }

  .stat-value {
    font-size: 9px;
    font-weight: 600;
    color: var(--text-primary, #e0e0e0);
  }

  /* ── Zone filter pills ─────────────────────────────────────────────── */
  .filter-row {
    display: flex;
    align-items: center;
    gap: 3px;
    margin-bottom: 4px;
  }

  .filter-count {
    font-size: 8px;
    color: var(--text-disabled, #555);
    margin-right: 2px;
    min-width: 32px;
  }

  .zone-pill {
    font-size: 8px;
    font-family: inherit;
    font-weight: 600;
    padding: 1px 5px;
    border-radius: 2px;
    border: 1px solid var(--zc);
    background: color-mix(in srgb, var(--zc) 12%, transparent);
    color: var(--zc);
    cursor: pointer;
    transition: all 0.15s;
  }

  .zone-pill:hover { background: color-mix(in srgb, var(--zc) 25%, transparent); }
  .zone-pill.off {
    opacity: 0.25;
    background: transparent;
    border-color: var(--border-secondary, #333);
    color: var(--text-disabled, #555);
  }

  /* ── Table ─────────────────────────────────────────────────────────── */
  .table-wrap {
    flex: 1;
    overflow: auto;
    min-height: 0;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 10px;
  }

  thead th {
    position: sticky;
    top: 0;
    z-index: 2;
    background: var(--bg-secondary, #1a1a2e);
    color: var(--text-disabled, #555);
    padding: 2px 4px;
    border-bottom: 1px solid var(--border-primary, #2a2a3e);
    font-weight: 500;
    font-size: 9px;
    text-transform: uppercase;
    letter-spacing: 0.03em;
    white-space: nowrap;
    user-select: none;
  }

  th.sortable { cursor: pointer; }
  th.sortable:hover { color: var(--text-secondary, #b0b0b0); }

  /* ── Table rows ────────────────────────────────────────────────────── */
  .data-row {
    height: 18px;
    transition: background 0.1s;
  }

  .data-row:hover { background: rgba(255, 255, 255, 0.04) !important; }
  .data-row.hot { font-weight: 600; }

  .data-row td {
    padding: 0 4px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.02);
    white-space: nowrap;
    vertical-align: middle;
  }

  /* Column-specific alignment */
  .col-idx {
    text-align: right;
    font-weight: 700;
    padding-right: 6px !important;
  }

  .col-zone { text-align: left; }

  .zone-badge {
    display: inline-block;
    font-size: 8px;
    font-weight: 600;
    padding: 0 4px;
    border-radius: 2px;
    line-height: 14px;
  }

  .col-num {
    text-align: right;
    color: var(--text-secondary, #b0b0b0);
  }

  .col-delta {
    text-align: right;
    font-size: 9px;
    color: var(--text-disabled, #555);
  }

  .col-delta.pos { color: #4ade80; }
  .col-delta.neg { color: #f87171; }

  .col-pctile {
    text-align: right;
    font-size: 9px;
    color: var(--text-muted, #888);
  }

  .col-bar {
    text-align: left;
    padding-left: 4px !important;
  }

  .col-bar svg { display: block; }

  /* ── Zone summary section ──────────────────────────────────────────── */
  .zone-section {
    margin-top: 4px;
    border-top: 1px solid var(--border-primary, #2a2a3e);
    padding-top: 4px;
  }

  .zone-section-label {
    font-size: 8px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-disabled, #555);
    margin-bottom: 3px;
  }

  .zone-row {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 16px;
    font-size: 9px;
  }

  .zone-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .zone-name {
    font-weight: 600;
    width: 32px;
    flex-shrink: 0;
  }

  .zone-range {
    color: var(--text-disabled, #555);
    width: 42px;
    flex-shrink: 0;
    font-size: 8px;
  }

  .zone-stat {
    color: var(--text-secondary, #b0b0b0);
    flex: 1;
    min-width: 0;
  }

  .zone-peak {
    color: var(--text-muted, #888);
    font-size: 8px;
    flex-shrink: 0;
  }

  .zone-trend {
    font-size: 8px;
    flex-shrink: 0;
    width: 52px;
    text-align: right;
  }

  .zone-trend.trend-up { color: #4ade80; }
  .zone-trend.trend-down { color: #f87171; }
  .zone-trend.neutral { color: var(--text-disabled, #444); }

  /* ── States ────────────────────────────────────────────────────────── */
  .error {
    color: var(--accent-error, #f87171);
    font-size: 10px;
    padding: 16px;
    text-align: center;
  }

  .empty {
    color: var(--text-disabled, #555);
    font-size: 10px;
    text-align: center;
    padding: 24px;
  }
</style>
