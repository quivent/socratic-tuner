<script>
  export let turns = [];
  export let threshold = 0.10;

  let hoverIdx = -1;

  // Derive rows directly from turns prop — no redundant backend fetch
  $: rows = turns.map(t => ({
    turn_idx: t.turn_idx,
    da: t.da,
    quality: t.signals.quality,
    novelty: t.signals.novelty,
    coherence: t.signals.coherence,
    entropy: t.signals.entropy,
    confidence: t.signals.confidence,
    attn_entropy: t.signals.attn_entropy ?? null,
    residual_drift: t.signals.residual_drift ?? null,
    gate_sparsity: t.signals.gate_sparsity ?? null,
    decision_depth: t.signals.decision_depth ?? null,
    entropy_profile_slope: t.signals.entropy_profile_slope ?? null,
    spectral_complexity: t.signals.spectral_complexity ?? null,
  }));
  $: hasFwdSignals = rows.some(r => r.attn_entropy != null || r.residual_drift != null || r.gate_sparsity != null || r.decision_depth != null || r.entropy_profile_slope != null || r.spectral_complexity != null);
  $: n = rows.length;

  // ── Summary statistics ──────────────────────────────────────────────

  function meanStd(vals) {
    if (vals.length === 0) return { mean: 0, std: 0 };
    const m = vals.reduce((a, b) => a + b, 0) / vals.length;
    const v = vals.reduce((a, x) => a + (x - m) ** 2, 0) / vals.length;
    return { mean: m, std: Math.sqrt(v) };
  }

  $: daStat = meanStd(rows.map(r => r.da));
  $: qualStat = meanStd(rows.map(r => r.quality));
  $: novStat = meanStd(rows.map(r => r.novelty));
  $: cohStat = meanStd(rows.map(r => r.coherence));
  $: entMean = n > 0 ? rows.reduce((a, r) => a + r.entropy, 0) / n : 0;

  // ── Delta DA ────────────────────────────────────────────────────────

  function deltaDA(i) {
    if (i === 0) return null;
    return rows[i].da - rows[i - 1].da;
  }

  // ── Pearson correlation ─────────────────────────────────────────────

  function pearson(xs, ys) {
    const n = xs.length;
    if (n < 2) return 0;
    const mx = xs.reduce((a, b) => a + b, 0) / n;
    const my = ys.reduce((a, b) => a + b, 0) / n;
    let num = 0, dx2 = 0, dy2 = 0;
    for (let i = 0; i < n; i++) {
      const dx = xs[i] - mx;
      const dy = ys[i] - my;
      num += dx * dy;
      dx2 += dx * dx;
      dy2 += dy * dy;
    }
    const denom = Math.sqrt(dx2 * dy2);
    return denom < 1e-12 ? 0 : num / denom;
  }

  const baseCorrLabels = ['DA', 'Qual', 'Nov', 'Coh'];
  const fwdCorrLabels = ['AE', 'RD', 'GS', 'DD', 'EPS', 'SC'];
  $: corrLabels = hasFwdSignals ? [...baseCorrLabels, ...fwdCorrLabels] : baseCorrLabels;
  $: corrVecs = hasFwdSignals ? [
    rows.map(r => r.da),
    rows.map(r => r.quality),
    rows.map(r => r.novelty),
    rows.map(r => r.coherence),
    rows.map(r => r.attn_entropy ?? 0),
    rows.map(r => r.residual_drift ?? 0),
    rows.map(r => r.gate_sparsity ?? 0),
    rows.map(r => r.decision_depth ?? 0),
    rows.map(r => r.entropy_profile_slope ?? 0),
    rows.map(r => r.spectral_complexity ?? 0),
  ] : [
    rows.map(r => r.da),
    rows.map(r => r.quality),
    rows.map(r => r.novelty),
    rows.map(r => r.coherence),
  ];
  $: corrMatrix = corrLabels.map((_, i) =>
    corrLabels.map((_, j) => i === j ? 1.0 : pearson(corrVecs[i], corrVecs[j]))
  );

  function corrColor(v) {
    if (v >= 0.7) return 'rgba(74, 222, 128, 0.6)';
    if (v >= 0.3) return 'rgba(74, 222, 128, 0.25)';
    if (v <= -0.7) return 'rgba(248, 113, 113, 0.6)';
    if (v <= -0.3) return 'rgba(248, 113, 113, 0.25)';
    return 'rgba(255, 255, 255, 0.06)';
  }

  // ── Linear regression (DA trend) ────────────────────────────────────

  function linreg(ys) {
    const n = ys.length;
    if (n < 2) return { slope: 0, r2: 0 };
    let sx = 0, sy = 0, sxy = 0, sx2 = 0, sy2 = 0;
    for (let i = 0; i < n; i++) {
      sx += i; sy += ys[i]; sxy += i * ys[i]; sx2 += i * i; sy2 += ys[i] * ys[i];
    }
    const denom = n * sx2 - sx * sx;
    if (Math.abs(denom) < 1e-12) return { slope: 0, r2: 0 };
    const slope = (n * sxy - sx * sy) / denom;
    const corr = (n * sxy - sx * sy) / Math.sqrt((n * sx2 - sx * sx) * (n * sy2 - sy * sy));
    return { slope, r2: isFinite(corr) ? corr * corr : 0 };
  }

  $: daRegression = linreg(rows.map(r => r.da));

  function fmtSlope(s) {
    const abs = Math.abs(s);
    if (abs < 0.001) return s.toExponential(2);
    return (s >= 0 ? '+' : '') + s.toFixed(4);
  }

  $: trendLabel = daRegression.slope > 0.005 ? 'Improving'
    : daRegression.slope < -0.005 ? 'Declining'
    : 'Stable';

  $: trendColor = trendLabel === 'Improving' ? '#4ade80'
    : trendLabel === 'Declining' ? '#f87171'
    : '#888';

  $: trendArrow = daRegression.slope > 0.005 ? '\u2191'
    : daRegression.slope < -0.005 ? '\u2193'
    : '\u2192';

  // ── Sparkline geometry ──────────────────────────────────────────────

  const SPARK_H = 60;
  const BASE_SIGNALS = [
    { key: 'da',        color: '#f87171', label: 'DA' },
    { key: 'quality',   color: '#4ade80', label: 'Quality' },
    { key: 'novelty',   color: '#60a5fa', label: 'Novelty' },
    { key: 'coherence', color: '#c084fc', label: 'Coherence' },
  ];
  const FWD_SIGNALS = [
    { key: 'attn_entropy',         color: '#fb923c', label: 'AtnEnt' },
    { key: 'residual_drift',       color: '#a78bfa', label: 'ResDrift' },
    { key: 'gate_sparsity',        color: '#2dd4bf', label: 'GateSp' },
    { key: 'decision_depth',       color: '#fbbf24', label: 'DecDep' },
    { key: 'entropy_profile_slope',color: '#e879f9', label: 'EPS' },
    { key: 'spectral_complexity',  color: '#38bdf8', label: 'SpComp' },
  ];
  $: SIGNALS = hasFwdSignals ? [...BASE_SIGNALS, ...FWD_SIGNALS] : BASE_SIGNALS;

  $: sparkMax = rows.length > 0
    ? Math.max(
        ...rows.flatMap(r => [r.da, r.quality, r.novelty, r.coherence,
          r.attn_entropy ?? 0, r.residual_drift ?? 0, r.gate_sparsity ?? 0, r.decision_depth ?? 0,
          r.entropy_profile_slope ?? 0, r.spectral_complexity ?? 0]),
        threshold + 0.05,
        0.01
      )
    : 1;

  function sparkPath(key) {
    if (rows.length < 2) return '';
    const step = 100 / (rows.length - 1);
    // Filter out null values for forward pass signals
    let segments = [];
    let current = '';
    for (let i = 0; i < rows.length; i++) {
      const val = rows[i][key];
      if (val == null) {
        if (current) { segments.push(current); current = ''; }
        continue;
      }
      const x = i * step;
      const y = SPARK_H - (val / sparkMax) * (SPARK_H - 4);
      current += (current ? 'L' : 'M') + x.toFixed(2) + ',' + y.toFixed(2) + ' ';
    }
    if (current) segments.push(current);
    return segments.join(' ');
  }

  function sparkY(val) {
    return SPARK_H - (val / sparkMax) * (SPARK_H - 4);
  }

  // ── DA color coding ─────────────────────────────────────────────────

  function daColor(_val) { return '#f87171'; }

  function deltaColor(d) {
    if (d > 0.01) return '#4ade80';
    if (d < -0.01) return '#f87171';
    return '#888';
  }

  // ── Hover crosshair ─────────────────────────────────────────────────

  let sparkContainer;

  function handleSparkMove(e) {
    if (!sparkContainer || rows.length < 2) { hoverIdx = -1; return; }
    const rect = sparkContainer.getBoundingClientRect();
    const pct = (e.clientX - rect.left) / rect.width;
    hoverIdx = Math.round(pct * (rows.length - 1));
    if (hoverIdx < 0) hoverIdx = 0;
    if (hoverIdx >= rows.length) hoverIdx = rows.length - 1;
  }

  function handleSparkLeave() {
    hoverIdx = -1;
  }
</script>

<div class="signal-history">
  {#if n > 0}
    <!-- Summary statistics bar -->
    <div class="summary-bar">
      <span class="stat-item"><span class="stat-label">N</span><span class="stat-val">{n}</span></span>
      <span class="sep"></span>
      <span class="stat-item"><span class="stat-label">DA</span><span class="stat-val" style="color:{daColor(daStat.mean)}">{daStat.mean.toFixed(4)}<span class="pm">&plusmn;</span>{daStat.std.toFixed(4)}</span></span>
      <span class="sep"></span>
      <span class="stat-item"><span class="stat-label">Qual</span><span class="stat-val">{qualStat.mean.toFixed(4)}<span class="pm">&plusmn;</span>{qualStat.std.toFixed(4)}</span></span>
      <span class="sep"></span>
      <span class="stat-item"><span class="stat-label">Nov</span><span class="stat-val">{novStat.mean.toFixed(4)}<span class="pm">&plusmn;</span>{novStat.std.toFixed(4)}</span></span>
      <span class="sep"></span>
      <span class="stat-item"><span class="stat-label">Coh</span><span class="stat-val">{cohStat.mean.toFixed(4)}<span class="pm">&plusmn;</span>{cohStat.std.toFixed(4)}</span></span>
      <span class="sep"></span>
      <span class="stat-item"><span class="stat-label">Ent</span><span class="stat-val">{entMean.toFixed(3)}</span></span>
    </div>

    <!-- Multi-signal sparkline chart -->
    <div class="sparkline-section">
      <div
        class="spark-wrap"
        bind:this={sparkContainer}
        on:mousemove={handleSparkMove}
        on:mouseleave={handleSparkLeave}
        role="img"
        aria-label="Signal history sparkline chart"
      >
        <svg width="100%" height={SPARK_H} viewBox="0 0 100 {SPARK_H}" preserveAspectRatio="none">
          <!-- Threshold line -->
          <line
            x1="0" x2="100"
            y1={sparkY(threshold)} y2={sparkY(threshold)}
            stroke="#facc15" stroke-width="0.4" stroke-dasharray="2,1.5" opacity="0.6"
          />
          <!-- Signal traces -->
          {#each SIGNALS as sig}
            {@const d = sparkPath(sig.key)}
            {#if d}
              <path d={d} fill="none" stroke={sig.color} stroke-width="0.7" opacity="0.85" />
            {/if}
          {/each}
          <!-- Hover crosshair -->
          {#if hoverIdx >= 0 && hoverIdx < n}
            {@const cx = hoverIdx * (100 / (n - 1 || 1))}
            <line x1={cx} x2={cx} y1="0" y2={SPARK_H} stroke="rgba(255,255,255,0.3)" stroke-width="0.3" />
            {#each SIGNALS as sig}
              {@const val = rows[hoverIdx][sig.key]}
              {#if val != null}
                {@const cy = sparkY(val)}
                <circle cx={cx} cy={cy} r="1.2" fill={sig.color} />
              {/if}
            {/each}
          {/if}
        </svg>
        <!-- Hover tooltip -->
        {#if hoverIdx >= 0 && hoverIdx < n}
          {@const r = rows[hoverIdx]}
          <div class="spark-tooltip" style="left:{(hoverIdx / (n - 1 || 1)) * 100}%">
            <span>T{r.turn_idx}</span>
            <span style="color:#f87171">DA {r.da.toFixed(4)}</span>
            <span style="color:#4ade80">Q {r.quality.toFixed(4)}</span>
            <span style="color:#60a5fa">N {r.novelty.toFixed(4)}</span>
            <span style="color:#c084fc">C {r.coherence.toFixed(4)}</span>
            {#if r.attn_entropy != null}<span style="color:#fb923c">AE {r.attn_entropy.toFixed(4)}</span>{/if}
            {#if r.residual_drift != null}<span style="color:#a78bfa">RD {r.residual_drift.toFixed(4)}</span>{/if}
            {#if r.gate_sparsity != null}<span style="color:#2dd4bf">GS {r.gate_sparsity.toFixed(4)}</span>{/if}
            {#if r.decision_depth != null}<span style="color:#fbbf24">DD {r.decision_depth.toFixed(4)}</span>{/if}
            {#if r.entropy_profile_slope != null}<span style="color:#e879f9">EPS {r.entropy_profile_slope.toFixed(4)}</span>{/if}
            {#if r.spectral_complexity != null}<span style="color:#38bdf8">SC {r.spectral_complexity.toFixed(4)}</span>{/if}
          </div>
        {/if}
      </div>
      <div class="spark-legend">
        {#each SIGNALS as sig}
          <span class="legend-item"><span class="legend-dot" style="background:{sig.color}"></span>{sig.label}</span>
        {/each}
        <span class="legend-item"><span class="legend-dot dashed" style="background:#facc15"></span>Threshold</span>
      </div>
    </div>

    <!-- Trend analysis + Correlation matrix row -->
    <div class="analysis-row">
      <!-- Trend analysis -->
      <div class="trend-box">
        <span class="trend-title">DA Trend</span>
        <span class="trend-arrow" style="color:{trendColor}">{trendArrow}</span>
        <span class="trend-slope">{fmtSlope(daRegression.slope)}/turn</span>
        <span class="trend-r2">R²={daRegression.r2.toFixed(3)}</span>
        <span class="trend-label" style="color:{trendColor}">{trendLabel}</span>
      </div>

      <!-- Correlation matrix -->
      <div class="corr-box">
        <table class="corr-table">
          <thead>
            <tr>
              <th></th>
              {#each corrLabels as label}
                <th>{label}</th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each corrLabels as rowLabel, i}
              <tr>
                <td class="corr-row-label">{rowLabel}</td>
                {#each corrMatrix[i] as val, j}
                  <td
                    class="corr-cell"
                    style="background:{corrColor(val)}"
                    class:diag={i === j}
                  >{val.toFixed(2)}</td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>

    <!-- Time-series register table -->
    <div class="table-wrap">
      <table class="register-table">
        <thead>
          <tr>
            <th class="col-idx">#</th>
            <th class="col-num">DA</th>
            <th class="col-num">Qual</th>
            <th class="col-num">Nov</th>
            <th class="col-num">Coh</th>
            <th class="col-num">Ent</th>
            <th class="col-num">Conf</th>
            {#if hasFwdSignals}
              <th class="col-num">AE</th>
              <th class="col-num">RD</th>
              <th class="col-num">GS</th>
              <th class="col-num">DD</th>
              <th class="col-num">EPS</th>
              <th class="col-num">SC</th>
            {/if}
            <th class="col-status"></th>
            <th class="col-num">&Delta;DA</th>
          </tr>
        </thead>
        <tbody>
          {#each rows as t, i (t.turn_idx)}
            {@const delta = deltaDA(i)}
            <tr
              class:above={t.da >= threshold}
              class:hover-row={hoverIdx === i}
            >
              <td class="cell-idx">{t.turn_idx}</td>
              <td class="cell-num" style="color:{daColor(t.da)}; font-weight:600">{t.da.toFixed(4)}</td>
              <td class="cell-num">{t.quality.toFixed(4)}</td>
              <td class="cell-num">{t.novelty.toFixed(4)}</td>
              <td class="cell-num">{t.coherence.toFixed(4)}</td>
              <td class="cell-num">{t.entropy.toFixed(3)}</td>
              <td class="cell-num">{t.confidence.toFixed(3)}</td>
              {#if hasFwdSignals}
                <td class="cell-num" style="color:#fb923c">{t.attn_entropy != null ? t.attn_entropy.toFixed(3) : '\u2014'}</td>
                <td class="cell-num" style="color:#a78bfa">{t.residual_drift != null ? t.residual_drift.toFixed(4) : '\u2014'}</td>
                <td class="cell-num" style="color:#2dd4bf">{t.gate_sparsity != null ? t.gate_sparsity.toFixed(3) : '\u2014'}</td>
                <td class="cell-num" style="color:#fbbf24">{t.decision_depth != null ? t.decision_depth.toFixed(3) : '\u2014'}</td>
                <td class="cell-num" style="color:#e879f9">{t.entropy_profile_slope != null ? t.entropy_profile_slope.toFixed(4) : '\u2014'}</td>
                <td class="cell-num" style="color:#38bdf8">{t.spectral_complexity != null ? t.spectral_complexity.toFixed(4) : '\u2014'}</td>
              {/if}
              <td class="cell-status">{t.da >= threshold ? '\u2713' : '\u2014'}</td>
              <td class="cell-num cell-delta" style="color:{delta !== null ? deltaColor(delta) : '#555'}">
                {#if delta !== null}
                  {delta >= 0 ? '+' : ''}{delta.toFixed(4)}
                {:else}
                  &mdash;
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <div class="empty">No turns recorded. Begin discourse to observe signal evolution.</div>
  {/if}
</div>

<style>
  .signal-history {
    height: 100%;
    display: flex;
    flex-direction: column;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', 'JetBrains Mono', monospace;
    font-variant-numeric: tabular-nums;
  }

  /* ── Summary bar ───────────────────────────────────────── */
  .summary-bar {
    display: flex;
    align-items: center;
    gap: 0;
    padding: 4px 8px;
    background: var(--bg-tertiary);
    border-radius: 3px;
    margin-bottom: 6px;
    flex-wrap: wrap;
    min-height: 22px;
  }

  .stat-item {
    display: inline-flex;
    align-items: baseline;
    gap: 4px;
    padding: 0 6px;
  }

  .stat-label {
    font-size: 8px;
    text-transform: uppercase;
    color: var(--text-disabled);
    letter-spacing: 0.04em;
  }

  .stat-val {
    font-size: 10px;
    color: var(--text-secondary);
  }

  .pm {
    font-size: 8px;
    color: var(--text-disabled);
    margin: 0 1px;
  }

  .sep {
    width: 1px;
    height: 12px;
    background: rgba(255, 255, 255, 0.08);
    flex-shrink: 0;
  }

  /* ── Sparkline section ─────────────────────────────────── */
  .sparkline-section {
    margin-bottom: 6px;
  }

  .spark-wrap {
    position: relative;
    width: 100%;
    height: 60px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 3px;
    overflow: hidden;
    cursor: crosshair;
  }

  .spark-wrap svg {
    display: block;
  }

  .spark-tooltip {
    position: absolute;
    top: -2px;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    background: rgba(0, 0, 0, 0.88);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 3px;
    padding: 3px 6px;
    font-size: 8px;
    line-height: 1.3;
    pointer-events: none;
    white-space: nowrap;
    z-index: 10;
  }

  .spark-legend {
    display: flex;
    gap: 8px;
    justify-content: center;
    padding: 3px 0;
  }

  .legend-item {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 8px;
    color: var(--text-disabled);
  }

  .legend-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .legend-dot.dashed {
    border-radius: 0;
    height: 1px;
    width: 8px;
    border-top: 1px dashed;
    background: none;
    border-color: #facc15;
  }

  /* ── Analysis row: trend + correlation ─────────────────── */
  .analysis-row {
    display: flex;
    gap: 6px;
    margin-bottom: 6px;
  }

  .trend-box {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    background: var(--bg-tertiary);
    border-radius: 3px;
    font-size: 9px;
    flex-wrap: wrap;
  }

  .trend-title {
    color: var(--text-disabled);
    text-transform: uppercase;
    font-size: 8px;
    letter-spacing: 0.04em;
  }

  .trend-arrow {
    font-size: 12px;
    font-weight: bold;
    line-height: 1;
  }

  .trend-slope {
    color: var(--text-secondary);
    font-size: 9px;
  }

  .trend-r2 {
    color: var(--text-disabled);
    font-size: 9px;
  }

  .trend-label {
    font-size: 9px;
    font-weight: 600;
  }

  /* ── Correlation matrix ────────────────────────────────── */
  .corr-box {
    flex-shrink: 0;
  }

  .corr-table {
    border-collapse: collapse;
    font-size: 8px;
  }

  .corr-table th {
    padding: 2px 4px;
    color: var(--text-disabled);
    font-weight: normal;
    text-align: center;
    font-size: 7px;
    text-transform: uppercase;
  }

  .corr-row-label {
    padding: 2px 4px;
    color: var(--text-disabled);
    font-size: 7px;
    text-transform: uppercase;
    text-align: right;
  }

  .corr-cell {
    padding: 2px 3px;
    text-align: center;
    color: var(--text-secondary);
    font-size: 8px;
    min-width: 30px;
    border-radius: 2px;
  }

  .corr-cell.diag {
    color: var(--text-disabled);
  }

  /* ── Register table ────────────────────────────────────── */
  .table-wrap {
    flex: 1;
    overflow: auto;
    min-height: 0;
  }

  .register-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 10px;
  }

  .register-table thead th {
    position: sticky;
    top: 0;
    z-index: 2;
    background: var(--bg-secondary);
    color: var(--text-disabled);
    font-weight: normal;
    text-transform: uppercase;
    font-size: 8px;
    letter-spacing: 0.04em;
    padding: 3px 4px;
    border-bottom: 1px solid var(--border-primary);
    white-space: nowrap;
  }

  .col-idx { text-align: center; width: 24px; }
  .col-num { text-align: right; }
  .col-status { text-align: center; width: 18px; }

  .register-table tbody tr {
    height: 18px;
    transition: background 0.08s;
  }

  .register-table tbody tr:hover,
  .register-table tbody tr.hover-row {
    background: rgba(255, 255, 255, 0.04);
  }

  .register-table tbody tr.above {
    background: rgba(74, 222, 128, 0.04);
  }

  .register-table tbody tr.above:hover,
  .register-table tbody tr.above.hover-row {
    background: rgba(74, 222, 128, 0.08);
  }

  .cell-idx {
    text-align: center;
    color: var(--text-disabled);
    font-size: 9px;
    padding: 0 4px;
  }

  .cell-num {
    text-align: right;
    color: var(--text-secondary);
    padding: 0 4px;
    white-space: nowrap;
  }

  .cell-status {
    text-align: center;
    font-size: 10px;
    padding: 0 2px;
    color: var(--text-disabled);
  }

  tr.above .cell-status {
    color: #4ade80;
  }

  .cell-delta {
    font-size: 9px;
  }

  /* ── Empty state ───────────────────────────────────────── */
  .empty {
    color: var(--text-disabled);
    font-size: 11px;
    text-align: center;
    padding: 40px 20px;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }
</style>
