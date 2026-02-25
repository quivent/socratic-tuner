<script>
  import { createEventDispatcher } from 'svelte';

  export let turns = [];
  export let preview = null;
  export let kFactor = 1.5;
  export let loading = false;

  const dispatch = createEventDispatcher();

  // --- Sort state for per-turn table ---
  let sortCol = 'turn_idx';
  let sortAsc = true;

  function toggleSort(col) {
    if (sortCol === col) { sortAsc = !sortAsc; }
    else { sortCol = col; sortAsc = true; }
  }

  function sortIndicator(col) {
    if (sortCol !== col) return '';
    return sortAsc ? ' \u25B4' : ' \u25BE';
  }

  // --- Current statistics ---
  $: currentDas = turns.map(t => t.da);
  $: n = currentDas.length;
  $: currentMean = n > 0 ? currentDas.reduce((s, v) => s + v, 0) / n : 0;
  $: currentStd = n > 1
    ? Math.sqrt(currentDas.reduce((s, v) => s + (v - currentMean) ** 2, 0) / (n - 1))
    : 0;
  $: currentMedian = computeMedian(currentDas);
  $: currentMin = n > 0 ? Math.min(...currentDas) : 0;
  $: currentMax = n > 0 ? Math.max(...currentDas) : 0;
  $: currentAbove = turns.filter(t => (t.da_z ?? 0) > kFactor).length;

  // --- Preview statistics ---
  $: previewDas = preview ? preview.map(p => p.da) : [];
  $: pn = previewDas.length;
  $: previewMean = pn > 0 ? previewDas.reduce((s, v) => s + v, 0) / pn : 0;
  $: previewStd = pn > 1
    ? Math.sqrt(previewDas.reduce((s, v) => s + (v - previewMean) ** 2, 0) / (pn - 1))
    : 0;
  $: previewMedian = computeMedian(previewDas);
  $: previewMin = pn > 0 ? Math.min(...previewDas) : 0;
  $: previewMax = pn > 0 ? Math.max(...previewDas) : 0;
  $: previewAbove = preview ? preview.filter(p => (p.da_z ?? 0) > kFactor).length : 0;

  // --- Delta analysis ---
  $: paired = preview ? preview.map(p => {
    const turn = turns.find(t => t.turn_idx === p.turn_idx);
    return { current: turn?.da ?? 0, preview: p.da };
  }) : [];
  $: deltas = paired.map(p => p.preview - p.current);
  $: deltaMean = deltas.length > 0 ? deltas.reduce((s, v) => s + v, 0) / deltas.length : 0;
  $: deltaStd = deltas.length > 1
    ? Math.sqrt(deltas.reduce((s, v) => s + (v - deltaMean) ** 2, 0) / (deltas.length - 1))
    : 0;
  $: deltaSE = deltas.length > 0 ? deltaStd / Math.sqrt(deltas.length) : 0;
  $: ci95Lower = deltaMean - 1.96 * deltaSE;
  $: ci95Upper = deltaMean + 1.96 * deltaSE;
  $: ciExcludesZero = deltas.length > 1 && (ci95Lower > 0 || ci95Upper < 0);

  // Cohen's d: mean delta / pooled std
  $: pooledStd = (currentStd > 0 && previewStd > 0)
    ? Math.sqrt((currentStd ** 2 + previewStd ** 2) / 2)
    : Math.max(currentStd, previewStd);
  $: cohensD = pooledStd > 0 ? deltaMean / pooledStd : 0;

  // Approximate Wilcoxon signed-rank p-value (normal approximation)
  $: wilcoxonP = computeWilcoxonApprox(deltas);

  // --- Significance classification ---
  $: significance = classifySignificance(wilcoxonP, ciExcludesZero, cohensD);

  // --- Row data for table ---
  $: rows = preview ? preview.map(p => {
    const turn = turns.find(t => t.turn_idx === p.turn_idx);
    const curDa = turn?.da ?? 0;
    return {
      turn_idx: p.turn_idx,
      current_da: curDa,
      preview_da: p.da,
      delta: p.da - curDa,
      da_z: p.da_z ?? 0,
      quality: p.quality ?? 0,
      coherence: p.coherence ?? 0,
      above: (p.da_z ?? 0) > kFactor,
    };
  }) : [];

  $: sortedRows = [...rows].sort((a, b) => {
    const va = a[sortCol];
    const vb = b[sortCol];
    if (va < vb) return sortAsc ? -1 : 1;
    if (va > vb) return sortAsc ? 1 : -1;
    return 0;
  });

  // --- Histogram bins ---
  $: histBins = 12;
  $: allDas = [...currentDas, ...previewDas];
  $: histMin = allDas.length > 0 ? Math.min(...allDas) : 0;
  $: histMax = allDas.length > 0 ? Math.max(...allDas) : 1;
  $: histRange = histMax - histMin || 1;
  $: currentHist = computeHistogram(currentDas, histMin, histRange, histBins);
  $: previewHist = computeHistogram(previewDas, histMin, histRange, histBins);
  $: histPeak = Math.max(1, ...currentHist, ...previewHist);
  $: thresholdDa = currentStd > 0 ? currentMean + kFactor * currentStd : currentMean;
  $: thresholdX = ((thresholdDa - histMin) / histRange) * 150;

  $: isDirty = preview !== null;

  // --- Helpers ---
  function computeMedian(arr) {
    if (arr.length === 0) return 0;
    const sorted = [...arr].sort((a, b) => a - b);
    const mid = Math.floor(sorted.length / 2);
    return sorted.length % 2 !== 0 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
  }

  function computeHistogram(data, min, range, bins) {
    const counts = new Array(bins).fill(0);
    for (const v of data) {
      let idx = Math.floor(((v - min) / range) * bins);
      if (idx >= bins) idx = bins - 1;
      if (idx < 0) idx = 0;
      counts[idx]++;
    }
    return counts;
  }

  function computeWilcoxonApprox(d) {
    // Normal approximation to Wilcoxon signed-rank test
    const nonzero = d.filter(v => v !== 0);
    const nn = nonzero.length;
    if (nn < 3) return 1.0;

    const absRanked = nonzero
      .map((v, i) => ({ abs: Math.abs(v), sign: Math.sign(v), idx: i }))
      .sort((a, b) => a.abs - b.abs)
      .map((v, rank) => ({ ...v, rank: rank + 1 }));

    const wPlus = absRanked.filter(v => v.sign > 0).reduce((s, v) => s + v.rank, 0);
    const expectedW = nn * (nn + 1) / 4;
    const varW = nn * (nn + 1) * (2 * nn + 1) / 24;
    const z = (wPlus - expectedW) / Math.sqrt(varW);
    // Two-tailed p-value from z using approximation
    const p = 2 * (1 - normalCDF(Math.abs(z)));
    return Math.max(0, Math.min(1, p));
  }

  function normalCDF(x) {
    // Abramowitz & Stegun approximation 26.2.17
    const a1 = 0.254829592, a2 = -0.284496736, a3 = 1.421413741;
    const a4 = -1.453152027, a5 = 1.061405429, p = 0.3275911;
    const sign = x < 0 ? -1 : 1;
    x = Math.abs(x) / Math.SQRT2;
    const t = 1.0 / (1.0 + p * x);
    const y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * Math.exp(-x * x);
    return 0.5 * (1.0 + sign * y);
  }

  function classifySignificance(p, ciExcl, d) {
    if (p < 0.01 && ciExcl && Math.abs(d) >= 0.5) return 'significant';
    if (p < 0.05 && ciExcl) return 'marginal';
    return 'ns';
  }

  function fmtSig(v) {
    if (v == null) return '?';
    const a = Math.abs(v);
    if (a >= 0.01) return v.toFixed(4);
    if (a >= 0.001) return v.toFixed(5);
    if (a === 0) return '0';
    return v.toExponential(2);
  }
  function fmtStat(v, dp) { return dp !== undefined ? v.toFixed(dp) : fmtSig(v); }
  function fmtSigned(v, dp) { return (v >= 0 ? '+' : '') + (dp !== undefined ? v.toFixed(dp) : fmtSig(v)); }

  function deltaColor(d) {
    if (d > 0.001) return 'improve';
    if (d < -0.001) return 'regress';
    return 'neutral';
  }

  function effectLabel(d) {
    const a = Math.abs(d);
    if (a >= 0.8) return 'large';
    if (a >= 0.5) return 'medium';
    if (a >= 0.2) return 'small';
    return 'negligible';
  }

  function handleApply() { dispatch('apply'); }
</script>

<div class="da-preview">
  <div class="section-label">DA Statistical Comparison</div>

  {#if n === 0}
    <div class="empty">No turn data available</div>
  {:else if !isDirty}
    <div class="stats-grid single">
      <div class="stat-col">
        <div class="col-header">Current (n={n})</div>
        <div class="stat-row"><span class="lbl">Mean DA</span><span class="val">{fmtStat(currentMean)} +/- {fmtStat(currentStd)}</span></div>
        <div class="stat-row"><span class="lbl">Median</span><span class="val">{fmtStat(currentMedian)}</span></div>
        <div class="stat-row"><span class="lbl">Range</span><span class="val">{fmtStat(currentMin)} .. {fmtStat(currentMax)}</span></div>
        <div class="stat-row"><span class="lbl">&gt;{kFactor.toFixed(1)}σ</span><span class="val">{currentAbove}/{n}</span></div>
      </div>
    </div>
  {:else}
    <!-- Side-by-side statistical comparison -->
    <div class="stats-grid">
      <div class="stat-col">
        <div class="col-header">Current (n={n})</div>
        <div class="stat-row"><span class="lbl">Mean DA</span><span class="val">{fmtStat(currentMean)} +/- {fmtStat(currentStd)}</span></div>
        <div class="stat-row"><span class="lbl">Median</span><span class="val">{fmtStat(currentMedian)}</span></div>
        <div class="stat-row"><span class="lbl">Range</span><span class="val">{fmtStat(currentMin)} .. {fmtStat(currentMax)}</span></div>
        <div class="stat-row"><span class="lbl">&gt;{kFactor.toFixed(1)}σ</span><span class="val">{currentAbove}/{n}</span></div>
      </div>
      <div class="stat-divider"></div>
      <div class="stat-col">
        <div class="col-header preview-header">Preview (n={pn})</div>
        <div class="stat-row"><span class="lbl">Mean DA</span><span class="val preview-val">{fmtStat(previewMean)} +/- {fmtStat(previewStd)}</span></div>
        <div class="stat-row"><span class="lbl">Median</span><span class="val preview-val">{fmtStat(previewMedian)}</span></div>
        <div class="stat-row"><span class="lbl">Range</span><span class="val preview-val">{fmtStat(previewMin)} .. {fmtStat(previewMax)}</span></div>
        <div class="stat-row"><span class="lbl">&gt;{kFactor.toFixed(1)}σ</span><span class="val preview-val">{previewAbove}/{pn}</span></div>
      </div>
    </div>

    <!-- Delta analysis -->
    <div class="delta-analysis">
      <div class="delta-title">Delta Analysis</div>
      <div class="delta-grid">
        <div class="stat-row">
          <span class="lbl">Mean delta</span>
          <span class="val {deltaColor(deltaMean)}">{fmtSigned(deltaMean)}</span>
        </div>
        <div class="stat-row">
          <span class="lbl">95% CI</span>
          <span class="val">[{fmtSigned(ci95Lower)}, {fmtSigned(ci95Upper)}]</span>
        </div>
        <div class="stat-row">
          <span class="lbl">Cohen's d</span>
          <span class="val">{fmtStat(cohensD, 3)} <span class="effect-tag {effectLabel(cohensD)}">{effectLabel(cohensD)}</span></span>
        </div>
        <div class="stat-row">
          <span class="lbl">Wilcoxon p</span>
          <span class="val">{wilcoxonP < 0.001 ? '\u003c0.001' : fmtStat(wilcoxonP, 3)}</span>
        </div>
        <div class="stat-row">
          <span class="lbl">Verdict</span>
          <span class="val">
            {#if significance === 'significant'}
              <span class="sig-badge sig-yes">Significant (CI excl. 0, p&lt;0.01)</span>
            {:else if significance === 'marginal'}
              <span class="sig-badge sig-marginal">Marginal (p&lt;0.05)</span>
            {:else}
              <span class="sig-badge sig-ns">Not significant</span>
            {/if}
          </span>
        </div>
      </div>
    </div>

    <!-- Distribution comparison histograms -->
    <div class="dist-compare">
      <div class="dist-title">Distribution Comparison</div>
      <div class="dist-row">
        <div class="dist-panel">
          <div class="dist-label">Current</div>
          <svg viewBox="0 0 150 50" class="hist-svg">
            {#each currentHist as count, i}
              <rect
                x={i * (150 / histBins)}
                y={50 - (count / histPeak) * 46}
                width={150 / histBins - 1}
                height={(count / histPeak) * 46}
                fill="rgba(148,163,184,0.5)"
              />
            {/each}
            {#if thresholdX >= 0 && thresholdX <= 150}
              <line x1={thresholdX} y1="0" x2={thresholdX} y2="50" stroke="#facc15" stroke-width="1" stroke-dasharray="2,2" />
            {/if}
          </svg>
        </div>
        <div class="dist-panel">
          <div class="dist-label">Preview</div>
          <svg viewBox="0 0 150 50" class="hist-svg">
            {#each previewHist as count, i}
              <rect
                x={i * (150 / histBins)}
                y={50 - (count / histPeak) * 46}
                width={150 / histBins - 1}
                height={(count / histPeak) * 46}
                fill="rgba(74,222,128,0.5)"
              />
            {/each}
            {#if thresholdX >= 0 && thresholdX <= 150}
              <line x1={thresholdX} y1="0" x2={thresholdX} y2="50" stroke="#facc15" stroke-width="1" stroke-dasharray="2,2" />
            {/if}
          </svg>
        </div>
      </div>
      <div class="dist-legend">
        <span class="legend-item"><span class="legend-swatch thr"></span>{kFactor.toFixed(1)}σ threshold</span>
      </div>
    </div>

    <!-- Per-turn data table -->
    {#if sortedRows.length > 0}
      <div class="turn-table-wrap">
        <div class="table-title">Per-Turn Data (n={sortedRows.length})</div>
        <div class="turn-table">
          <div class="table-header">
            <span class="th th-idx" on:click={() => toggleSort('turn_idx')} on:keydown={(e) => e.key === 'Enter' && toggleSort('turn_idx')} role="button" tabindex="0">Turn{sortIndicator('turn_idx')}</span>
            <span class="th th-num" on:click={() => toggleSort('current_da')} on:keydown={(e) => e.key === 'Enter' && toggleSort('current_da')} role="button" tabindex="0">Current{sortIndicator('current_da')}</span>
            <span class="th th-num" on:click={() => toggleSort('preview_da')} on:keydown={(e) => e.key === 'Enter' && toggleSort('preview_da')} role="button" tabindex="0">Preview{sortIndicator('preview_da')}</span>
            <span class="th th-num" on:click={() => toggleSort('delta')} on:keydown={(e) => e.key === 'Enter' && toggleSort('delta')} role="button" tabindex="0">Delta{sortIndicator('delta')}</span>
            <span class="th th-num" on:click={() => toggleSort('quality')} on:keydown={(e) => e.key === 'Enter' && toggleSort('quality')} role="button" tabindex="0">Qual{sortIndicator('quality')}</span>
            <span class="th th-num" on:click={() => toggleSort('coherence')} on:keydown={(e) => e.key === 'Enter' && toggleSort('coherence')} role="button" tabindex="0">Coh{sortIndicator('coherence')}</span>
            <span class="th th-status">σ</span>
          </div>
          <div class="table-body">
            {#each sortedRows as row (row.turn_idx)}
              <div class="table-row">
                <span class="td td-idx">T{row.turn_idx}</span>
                <span class="td td-num">{fmtStat(row.current_da)}</span>
                <span class="td td-num">{fmtStat(row.preview_da)}</span>
                <span class="td td-num {deltaColor(row.delta)}">{fmtSigned(row.delta)}</span>
                <span class="td td-num">{fmtStat(row.quality, 3)}</span>
                <span class="td td-num">{fmtStat(row.coherence, 3)}</span>
                <span class="td td-status">
                  <span class="status-dot" class:above={row.above} class:below={!row.above}></span>
                </span>
              </div>
            {/each}
          </div>
        </div>
      </div>
    {/if}

    <!-- Apply button -->
    <button class="apply-btn" on:click={handleApply} disabled={loading}>
      {#if loading}
        Applying...
      {:else}
        Apply Config ({previewAbove}/{pn} trainable, delta {fmtSigned(deltaMean)} mean DA)
      {/if}
    </button>
  {/if}
</div>

<style>
  .da-preview {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }

  .section-label {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.8px;
    padding-bottom: 2px;
    border-bottom: 1px solid var(--border-primary);
  }

  .empty {
    font-size: 10px;
    color: var(--text-disabled);
    padding: 4px 0;
  }

  /* --- Side-by-side stats grid --- */
  .stats-grid {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    gap: 0;
    padding: 4px 0;
  }
  .stats-grid.single {
    grid-template-columns: 1fr;
  }

  .stat-col {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .col-header {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.4px;
    padding-bottom: 2px;
    margin-bottom: 2px;
    border-bottom: 1px solid var(--border-secondary);
  }
  .preview-header { color: #4ade80; }

  .stat-divider {
    width: 1px;
    background: var(--border-primary);
    margin: 0 6px;
  }

  .stat-row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    padding: 1px 0;
    gap: 4px;
  }

  .lbl {
    font-size: 9px;
    color: var(--text-muted);
    white-space: nowrap;
    flex-shrink: 0;
  }

  .val {
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 10px;
    color: var(--text-primary);
    text-align: right;
    white-space: nowrap;
  }

  .preview-val { color: #4ade80; }
  .val.improve { color: #4ade80; }
  .val.regress { color: #f87171; }
  .val.neutral { color: var(--text-secondary); }

  /* --- Delta analysis --- */
  .delta-analysis {
    padding: 4px 6px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
  }

  .delta-title, .dist-title, .table-title {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.4px;
    margin-bottom: 3px;
  }

  .delta-grid {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .effect-tag {
    font-size: 8px;
    padding: 0 3px;
    border-radius: 2px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.3px;
    vertical-align: middle;
  }
  .effect-tag.large { background: rgba(74,222,128,0.2); color: #4ade80; }
  .effect-tag.medium { background: rgba(250,204,21,0.2); color: #facc15; }
  .effect-tag.small { background: rgba(148,163,184,0.2); color: var(--text-secondary); }
  .effect-tag.negligible { background: rgba(148,163,184,0.1); color: var(--text-muted); }

  .sig-badge {
    font-size: 8px;
    padding: 1px 4px;
    border-radius: 2px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.3px;
  }
  .sig-yes { background: rgba(74,222,128,0.15); color: #4ade80; border: 1px solid rgba(74,222,128,0.3); }
  .sig-marginal { background: rgba(250,204,21,0.15); color: #facc15; border: 1px solid rgba(250,204,21,0.3); }
  .sig-ns { background: rgba(148,163,184,0.1); color: var(--text-muted); border: 1px solid var(--border-secondary); }

  /* --- Distribution histograms --- */
  .dist-compare {
    padding: 4px 0;
  }

  .dist-row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }

  .dist-panel {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .dist-label {
    font-size: 8px;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.3px;
    font-weight: 600;
  }

  .hist-svg {
    width: 100%;
    max-width: 150px;
    height: 50px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
  }

  .dist-legend {
    margin-top: 2px;
    display: flex;
    gap: 8px;
  }

  .legend-item {
    font-size: 8px;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    gap: 3px;
  }

  .legend-swatch {
    display: inline-block;
    width: 8px;
    height: 2px;
  }
  .legend-swatch.thr {
    background: #facc15;
    border-top: 1px dashed #facc15;
  }

  /* --- Per-turn table --- */
  .turn-table-wrap {
    padding: 2px 0;
  }

  .turn-table {
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 9px;
    max-height: 180px;
    overflow-y: auto;
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
  }

  .table-header {
    display: grid;
    grid-template-columns: 32px 56px 56px 58px 40px 40px 24px;
    gap: 2px;
    padding: 2px 4px;
    background: var(--bg-tertiary);
    border-bottom: 1px solid var(--border-primary);
    position: sticky;
    top: 0;
    z-index: 1;
  }

  .th {
    font-size: 8px;
    font-weight: 700;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.3px;
    cursor: pointer;
    user-select: none;
    white-space: nowrap;
    overflow: hidden;
  }
  .th:hover { color: var(--text-secondary); }
  .th-num { text-align: right; }
  .th-status { text-align: center; }

  .table-body {
    display: flex;
    flex-direction: column;
  }

  .table-row {
    display: grid;
    grid-template-columns: 32px 56px 56px 58px 40px 40px 24px;
    gap: 2px;
    padding: 1px 4px;
    color: var(--text-secondary);
    border-bottom: 1px solid var(--border-secondary);
  }
  .table-row:last-child { border-bottom: none; }
  .table-row:hover { background: rgba(255,255,255,0.02); }

  .td {
    font-size: 9px;
    overflow: hidden;
    white-space: nowrap;
  }
  .td-num { text-align: right; }
  .td-status { text-align: center; display: flex; align-items: center; justify-content: center; }

  .td.improve { color: #4ade80; }
  .td.regress { color: #f87171; }
  .td.neutral { color: var(--text-secondary); }

  .status-dot {
    display: inline-block;
    width: 5px;
    height: 5px;
    border-radius: 50%;
  }
  .status-dot.above { background: #4ade80; }
  .status-dot.below { background: #f87171; }

  /* --- Apply button --- */
  .apply-btn {
    margin-top: 4px;
    padding: 5px 10px;
    background: rgba(74,222,128,0.12);
    color: #4ade80;
    border: 1px solid rgba(74,222,128,0.25);
    border-radius: 3px;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 10px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.15s;
    text-align: center;
  }
  .apply-btn:hover:not(:disabled) { background: rgba(74,222,128,0.22); }
  .apply-btn:disabled { opacity: 0.4; cursor: not-allowed; }
</style>
