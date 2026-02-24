<script>
  export let turns = [];
  export let threshold = 0.6;
  export let status = null;
  export let connected = false;

  // ── Utility ──────────────────────────────────────────────────

  function fp(v, d = 4) {
    return v == null || isNaN(v) ? '\u2014' : v.toFixed(d);
  }

  function daColor(v) {
    if (v == null) return 'var(--text-disabled)';
    return '#f87171';
  }

  function pct(v) {
    return v == null || isNaN(v) ? '\u2014' : (v * 100).toFixed(1) + '%';
  }

  function stdDev(arr) {
    if (arr.length < 2) return 0;
    const m = arr.reduce((a, b) => a + b, 0) / arr.length;
    const variance = arr.reduce((s, x) => s + (x - m) ** 2, 0) / (arr.length - 1);
    return Math.sqrt(variance);
  }

  function mean(arr) {
    if (!arr.length) return 0;
    return arr.reduce((a, b) => a + b, 0) / arr.length;
  }

  function linReg(arr) {
    const n = arr.length;
    if (n < 3) return { slope: 0, r2: 0, pValue: 1 };
    let sx = 0, sy = 0, sxy = 0, sx2 = 0, sy2 = 0;
    for (let i = 0; i < n; i++) {
      sx += i; sy += arr[i]; sxy += i * arr[i]; sx2 += i * i; sy2 += arr[i] ** 2;
    }
    const denom = n * sx2 - sx * sx;
    if (denom === 0) return { slope: 0, r2: 0, pValue: 1 };
    const slope = (n * sxy - sx * sy) / denom;
    const ssRes = arr.reduce((s, y, i) => {
      const yhat = (sy / n) + slope * (i - sx / n);
      return s + (y - yhat) ** 2;
    }, 0);
    const ssTot = arr.reduce((s, y) => s + (y - sy / n) ** 2, 0);
    const r2 = ssTot > 0 ? 1 - ssRes / ssTot : 0;
    // t-test for slope significance
    const se = Math.sqrt(ssRes / (n - 2) / (sx2 - sx * sx / n));
    const tStat = se > 0 ? Math.abs(slope / se) : 0;
    // Approximate two-tailed p-value using t-distribution (rough for df > 5)
    const df = n - 2;
    const pValue = df > 0 ? Math.exp(-0.717 * tStat - 0.416 * tStat * tStat / df) : 1;
    return { slope, r2, pValue: Math.min(1, Math.max(0, pValue)) };
  }

  function sigLabel(p) {
    if (p < 0.001) return { text: '***', color: '#4ade80' };
    if (p < 0.01) return { text: '**', color: '#4ade80' };
    if (p < 0.05) return { text: '*', color: '#facc15' };
    return { text: 'ns', color: 'var(--text-disabled)' };
  }

  function formatTime(s) {
    if (s == null || isNaN(s)) return '\u2014';
    if (s < 60) return s.toFixed(1) + 's';
    const m = Math.floor(s / 60);
    const rem = (s % 60).toFixed(0);
    return `${m}m${rem.padStart(2, '0')}s`;
  }

  // ── Reactive derivations ─────────────────────────────────────

  $: hasTurns = turns.length > 0;
  $: daValues = turns.map(t => t.da ?? 0);
  $: qualityValues = turns.map(t => t.signals?.quality ?? 0);
  $: noveltyValues = turns.map(t => t.signals?.novelty ?? 0);
  $: coherenceValues = turns.map(t => t.signals?.coherence ?? 0);
  $: entropyValues = turns.map(t => t.signals?.entropy ?? 0);
  $: confidenceValues = turns.map(t => t.signals?.confidence ?? 0);
  $: elapsedValues = turns.map(t => t.elapsed ?? 0).filter(v => v > 0);
  $: tpsValues = turns.map(t => t.tokens_per_second ?? 0).filter(v => v > 0);

  // Session metadata
  $: turnCount = status?.turn_count ?? turns.length;
  $: trained = status?.trained ?? false;
  $: modelName = status?.model_name ?? null;
  $: sessionIdShort = status?.session_id ? status.session_id.slice(0, 12) : null;

  // DA statistics
  $: daMean = status?.avg_da ?? (hasTurns ? mean(daValues) : null);
  $: daStd = hasTurns ? stdDev(daValues) : null;
  $: daMin = hasTurns ? Math.min(...daValues) : null;
  $: daMax = hasTurns ? Math.max(...daValues) : null;
  $: highCount = status?.high_count ?? (hasTurns ? daValues.filter(v => v >= threshold).length : 0);
  $: highPct = turnCount > 0 ? highCount / turnCount : null;

  // Signal decomposition
  $: qualityMean = hasTurns ? mean(qualityValues) : null;
  $: qualityStd = hasTurns ? stdDev(qualityValues) : null;
  $: noveltyMean = hasTurns ? mean(noveltyValues) : null;
  $: noveltyStd = hasTurns ? stdDev(noveltyValues) : null;
  $: coherenceMean = hasTurns ? mean(coherenceValues) : null;
  $: coherenceStd = hasTurns ? stdDev(coherenceValues) : null;
  $: entropyMean = hasTurns ? mean(entropyValues) : null;
  $: entropyStd = hasTurns ? stdDev(entropyValues) : null;
  $: confidenceMean = hasTurns ? mean(confidenceValues) : null;
  $: confidenceStd = hasTurns ? stdDev(confidenceValues) : null;

  // Trend analysis (linear regression on DA)
  $: regression = hasTurns && daValues.length >= 3 ? linReg(daValues) : { slope: 0, r2: 0, pValue: 1 };
  $: sig = sigLabel(regression.pValue);
  $: trendDir = regression.slope > 0.001 ? '\u2191' : regression.slope < -0.001 ? '\u2193' : '\u2192';
  $: trendColor = regression.slope > 0.001 ? '#4ade80' : regression.slope < -0.001 ? '#f87171' : 'var(--text-muted)';

  // Timing
  $: totalTime = status?.total_time ?? (hasTurns ? elapsedValues.reduce((a, b) => a + b, 0) : 0);
  $: meanLatency = elapsedValues.length > 0 ? mean(elapsedValues) : null;
  $: meanTps = status?.avg_tps ?? (tpsValues.length > 0 ? mean(tpsValues) : null);
  $: tpsStd = tpsValues.length > 0 ? stdDev(tpsValues) : null;

  // Histogram bins (DA distribution, 8 bins from 0..1)
  $: histBins = (() => {
    const nBins = 8;
    const bins = new Array(nBins).fill(0);
    if (!hasTurns) return bins;
    for (const v of daValues) {
      const idx = Math.min(Math.floor(v * nBins), nBins - 1);
      bins[idx]++;
    }
    return bins;
  })();
  $: histMax = Math.max(1, ...histBins);
</script>

<div class="readout">
  <!-- SECTION: Session Metadata -->
  <div class="section-header">SESSION</div>
  <table class="reg-table">
    <tr>
      <td class="lbl">Status</td>
      <td class="val">
        <span class="dot" class:on={connected}></span>
        <span style="color: {connected ? '#4ade80' : '#f87171'}">{connected ? 'ONLINE' : 'OFFLINE'}</span>
      </td>
      <td class="lbl">Model</td>
      <td class="val">{modelName ?? '\u2014'}</td>
    </tr>
    <tr>
      <td class="lbl">Turns</td>
      <td class="val num">{turnCount || '\u2014'}</td>
      <td class="lbl">Trained</td>
      <td class="val">
        <span class="badge" class:yes={trained} class:no={!trained}>{trained ? 'YES' : 'NO'}</span>
      </td>
    </tr>
    <tr>
      <td class="lbl">Session</td>
      <td class="val mono-sm">{sessionIdShort ?? '\u2014'}</td>
      <td class="lbl">Elapsed</td>
      <td class="val num">{formatTime(totalTime)}</td>
    </tr>
  </table>

  <!-- SECTION: DA Statistics -->
  <div class="section-header">DA STATISTICS <span class="threshold-tag">thr={fp(threshold, 2)}</span></div>
  <table class="reg-table">
    <thead>
      <tr>
        <th></th>
        <th>Mean</th>
        <th>Std</th>
        <th>Min</th>
        <th>Max</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <td class="lbl">DA</td>
        <td class="val num" style="color: {daColor(daMean)}">{fp(daMean)}</td>
        <td class="val num">{fp(daStd)}</td>
        <td class="val num" style="color: {daColor(daMin)}">{fp(daMin)}</td>
        <td class="val num" style="color: {daColor(daMax)}">{fp(daMax)}</td>
      </tr>
    </tbody>
  </table>

  <div class="dist-row">
    <div class="dist-stat">
      <span class="lbl">Above Thr</span>
      <span class="val num" style="color: {highCount > 0 ? '#4ade80' : 'var(--text-disabled)'}">{highCount}/{turnCount}</span>
      <span class="val num pct">({pct(highPct)})</span>
    </div>
    <!-- Mini histogram -->
    <div class="histogram">
      <svg viewBox="0 0 160 28" preserveAspectRatio="none">
        {#each histBins as count, i}
          {@const w = 160 / 8}
          {@const h = histMax > 0 ? (count / histMax) * 24 : 0}
          {@const binMid = (i + 0.5) / 8}
          <rect
            x={i * w + 1}
            y={24 - h}
            width={w - 2}
            height={Math.max(h, 0.5)}
            fill={daColor(binMid)}
            opacity="0.7"
          />
        {/each}
        <!-- threshold line -->
        <line
          x1={threshold * 160} y1="0"
          x2={threshold * 160} y2="24"
          stroke="#fff" stroke-width="0.8" stroke-dasharray="2,1" opacity="0.5"
        />
        <!-- axis -->
        <line x1="0" y1="24" x2="160" y2="24" stroke="var(--text-disabled)" stroke-width="0.5" />
        <text x="2" y="28" class="axis-label">0</text>
        <text x="76" y="28" class="axis-label">.5</text>
        <text x="150" y="28" class="axis-label">1</text>
      </svg>
    </div>
  </div>

  <!-- SECTION: Signal Decomposition -->
  <div class="section-header">SIGNAL DECOMPOSITION</div>
  <table class="reg-table compact">
    <thead>
      <tr>
        <th>Signal</th>
        <th>Mean</th>
        <th>Std</th>
        <th>Wt</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <td class="lbl">Quality</td>
        <td class="val num">{fp(qualityMean)}</td>
        <td class="val num dim">{fp(qualityStd)}</td>
        <td class="val num dim">0.50</td>
      </tr>
      <tr>
        <td class="lbl">Novelty</td>
        <td class="val num">{fp(noveltyMean)}</td>
        <td class="val num dim">{fp(noveltyStd)}</td>
        <td class="val num dim">0.25</td>
      </tr>
      <tr>
        <td class="lbl">Coherence</td>
        <td class="val num">{fp(coherenceMean)}</td>
        <td class="val num dim">{fp(coherenceStd)}</td>
        <td class="val num dim">0.25</td>
      </tr>
      <tr class="sep-row">
        <td class="lbl">Entropy</td>
        <td class="val num">{fp(entropyMean)}</td>
        <td class="val num dim">{fp(entropyStd)}</td>
        <td class="val num dim">\u2014</td>
      </tr>
      <tr>
        <td class="lbl">Confidence</td>
        <td class="val num">{fp(confidenceMean)}</td>
        <td class="val num dim">{fp(confidenceStd)}</td>
        <td class="val num dim">\u2014</td>
      </tr>
    </tbody>
  </table>

  <!-- SECTION: Trend Analysis -->
  <div class="section-header">TREND ANALYSIS</div>
  <table class="reg-table">
    <tr>
      <td class="lbl">Slope</td>
      <td class="val num" style="color: {trendColor}">{trendDir} {fp(regression.slope, 6)}</td>
      <td class="lbl">R&sup2;</td>
      <td class="val num">{fp(regression.r2)}</td>
    </tr>
    <tr>
      <td class="lbl">p-value</td>
      <td class="val num">{fp(regression.pValue)}</td>
      <td class="lbl">Sig</td>
      <td class="val num" style="color: {sig.color}">{sig.text}</td>
    </tr>
  </table>

  <!-- SECTION: Timing -->
  <div class="section-header">TIMING</div>
  <table class="reg-table">
    <tr>
      <td class="lbl">Total</td>
      <td class="val num">{formatTime(totalTime)}</td>
      <td class="lbl">Latency</td>
      <td class="val num">{meanLatency != null ? fp(meanLatency, 1) + 's' : '\u2014'}</td>
    </tr>
    <tr>
      <td class="lbl">tok/s</td>
      <td class="val num">{meanTps != null ? fp(meanTps, 1) : '\u2014'}</td>
      <td class="lbl">&sigma; tok/s</td>
      <td class="val num">{tpsStd != null ? fp(tpsStd, 1) : '\u2014'}</td>
    </tr>
  </table>
</div>

<style>
  .readout {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-family: 'SF Mono', 'Menlo', 'Consolas', monospace;
    font-size: 10px;
    line-height: 1.3;
    color: var(--text-secondary);
    user-select: text;
  }

  /* Section headers — thin separators */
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

  .threshold-tag {
    font-weight: 500;
    font-size: 8px;
    color: var(--text-muted);
    margin-left: 4px;
    letter-spacing: 0;
  }

  /* Register table — dense 2 or 4-column layout */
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

  .reg-table.compact td {
    padding: 0px 4px;
  }

  /* Cell types */
  .lbl {
    font-size: 9px;
    color: var(--text-disabled);
    font-weight: 600;
    letter-spacing: 0.3px;
    width: 28%;
  }

  .val {
    font-size: 10px;
    color: var(--text-primary);
  }

  .val.num {
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.2px;
  }

  .val.dim {
    color: var(--text-muted);
  }

  .val.pct {
    color: var(--text-muted);
    font-size: 9px;
    margin-left: 2px;
  }

  .mono-sm {
    font-size: 9px;
    color: var(--text-muted);
  }

  /* Status dot */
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

  /* Badge */
  .badge {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.5px;
  }

  .badge.yes { color: #4ade80; }
  .badge.no { color: var(--text-disabled); }

  /* Distribution row: stat + histogram side by side */
  .dist-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 4px;
  }

  .dist-stat {
    display: flex;
    align-items: baseline;
    gap: 4px;
    flex-shrink: 0;
    min-width: 90px;
  }

  .dist-stat .lbl {
    font-size: 9px;
  }

  .dist-stat .val {
    font-size: 10px;
  }

  /* Histogram */
  .histogram {
    flex: 1;
    min-width: 80px;
    max-width: 180px;
    height: 28px;
  }

  .histogram svg {
    width: 100%;
    height: 100%;
  }

  .histogram .axis-label {
    font-size: 5px;
    fill: var(--text-disabled);
    font-family: inherit;
  }

  /* Separator row (visual grouping) */
  .sep-row td {
    border-top: 1px solid rgba(255,255,255,0.04);
  }
</style>
