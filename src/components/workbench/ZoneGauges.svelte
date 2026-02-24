<script>
  export let turns = [];
  export let threshold = 0.6;

  const ZONES = [
    { key: 'glu',  label: 'GLU',  role: 'Excitatory', color: '#4ade80' },
    { key: 'gaba', label: 'GABA', role: 'Inhibitory', color: '#60a5fa' },
    { key: 'ach',  label: 'ACh',  role: 'Modulatory', color: '#facc15' },
    { key: 'ne',   label: 'NE',   role: 'Arousal',    color: '#a78bfa' },
    { key: 'da',   label: 'DA',   role: 'Reward',     color: '#f87171' },
  ];

  // ── Helpers ──────────────────────────────────────────────────
  function fmt(v, d = 4) {
    return v === null || v === undefined ? '\u2014' : v.toFixed(d);
  }

  function stddev(arr) {
    if (arr.length < 2) return 0;
    const m = arr.reduce((s, v) => s + v, 0) / arr.length;
    return Math.sqrt(arr.reduce((s, v) => s + (v - m) ** 2, 0) / (arr.length - 1));
  }

  // ── Per-zone statistics ──────────────────────────────────────
  $: zoneTimeseries = (() => {
    const series = {};
    for (const z of ZONES) series[z.key] = [];
    for (const t of turns) {
      const zs = t?.signals?.zone_summary;
      if (!zs) continue;
      for (const z of ZONES) series[z.key].push(zs[z.key] ?? 0);
    }
    return series;
  })();

  $: zoneStats = (() => {
    const stats = {};
    for (const z of ZONES) {
      const arr = zoneTimeseries[z.key];
      if (arr.length === 0) {
        stats[z.key] = { current: null, min: null, max: null, mean: null, std: null };
      } else {
        const current = arr[arr.length - 1];
        const min = Math.min(...arr);
        const max = Math.max(...arr);
        const mean = arr.reduce((s, v) => s + v, 0) / arr.length;
        stats[z.key] = { current, min, max, mean, std: stddev(arr) };
      }
    }
    return stats;
  })();

  // Global scale across all zones for consistent meter rendering
  $: globalMax = (() => {
    let m = 0;
    for (const z of ZONES) {
      const s = zoneStats[z.key];
      if (s.max !== null && s.max > m) m = s.max;
    }
    return m || 1;
  })();

  // ── DA statistics ────────────────────────────────────────────
  $: daValues = turns.filter(t => typeof t.da === 'number').map(t => t.da);
  $: daStats = (() => {
    if (daValues.length === 0) return null;
    const mean = daValues.reduce((s, v) => s + v, 0) / daValues.length;
    const std = stddev(daValues);
    const peak = Math.max(...daValues);
    const aboveThreshold = daValues.filter(v => v >= threshold).length;
    return { mean, std, peak, aboveThreshold, n: daValues.length };
  })();

  $: daTrend = (() => {
    if (daValues.length < 4) return { dir: '\u2014', mag: 0, label: 'insufficient data' };
    const half = Math.floor(daValues.length / 2);
    const first = daValues.slice(0, half).reduce((s, v) => s + v, 0) / half;
    const second = daValues.slice(half).reduce((s, v) => s + v, 0) / (daValues.length - half);
    const diff = second - first;
    if (Math.abs(diff) < 0.005) return { dir: '\u2192', mag: Math.abs(diff), label: 'stable' };
    return diff > 0
      ? { dir: '\u2191', mag: diff, label: 'ascending' }
      : { dir: '\u2193', mag: Math.abs(diff), label: 'descending' };
  })();

  // ── Sparkline path generator ─────────────────────────────────
  const SPARK_W = 80;
  const SPARK_H = 18;

  function sparklinePath(arr) {
    if (arr.length < 2) return '';
    const max = Math.max(...arr, 1e-9);
    const min = Math.min(...arr);
    const range = max - min || 1e-9;
    const step = SPARK_W / (arr.length - 1);
    return arr.map((v, i) => {
      const x = i * step;
      const y = SPARK_H - ((v - min) / range) * (SPARK_H - 2) - 1;
      return `${i === 0 ? 'M' : 'L'}${x.toFixed(1)},${y.toFixed(1)}`;
    }).join(' ');
  }

  // ── Meter geometry ───────────────────────────────────────────
  const METER_W = 12;
  const METER_H = 64;

  function meterY(value, scale) {
    if (value === null || scale === 0) return METER_H;
    return METER_H - Math.min(value / scale, 1) * METER_H;
  }
</script>

<div class="zone-instruments">
  <!-- Color scale legend -->
  <div class="legend-row">
    <span class="legend-title">ZONE SIGNALS</span>
    <div class="legend-items">
      {#each ZONES as z}
        <span class="legend-item">
          <span class="legend-swatch" style="background:{z.color}"></span>
          <span class="legend-key">{z.label}</span>
          <span class="legend-role">{z.role}</span>
        </span>
      {/each}
    </div>
    <span class="legend-unit">mean |K|</span>
  </div>

  <!-- Gauge strip -->
  <div class="gauge-strip">
    {#each ZONES as zone}
      {@const st = zoneStats[zone.key]}
      {@const ts = zoneTimeseries[zone.key]}
      {@const hasData = st.current !== null}
      <div class="gauge-col">
        <!-- Zone label -->
        <div class="gauge-header" style="color:{zone.color}">{zone.label}</div>

        <div class="gauge-body">
          <!-- Vertical bar meter -->
          <div class="meter-wrap">
            <svg width={METER_W} height={METER_H} class="meter-svg">
              <!-- Background track -->
              <rect x="0" y="0" width={METER_W} height={METER_H}
                    fill="rgba(255,255,255,0.03)" rx="1" />
              <!-- Min-max range band -->
              {#if hasData && st.max > 0}
                {@const rangeTop = meterY(st.max, globalMax)}
                {@const rangeBot = meterY(st.min, globalMax)}
                <rect x="1" y={rangeTop} width={METER_W - 2}
                      height={Math.max(rangeBot - rangeTop, 1)}
                      fill={zone.color} opacity="0.12" />
              {/if}
              <!-- Current value fill -->
              {#if hasData}
                {@const fillTop = meterY(st.current, globalMax)}
                <rect x="2" y={fillTop} width={METER_W - 4}
                      height={METER_H - fillTop}
                      fill={zone.color} opacity="0.7" rx="1" />
              {/if}
              <!-- Mean tick mark -->
              {#if hasData && st.mean !== null}
                {@const meanY = meterY(st.mean, globalMax)}
                <line x1="0" y1={meanY} x2={METER_W} y2={meanY}
                      stroke={zone.color} stroke-width="1"
                      stroke-dasharray="2,1" opacity="0.9" />
              {/if}
              <!-- Threshold tick (DA only) -->
              {#if zone.key === 'da'}
                {@const threshY = meterY(threshold, globalMax)}
                <line x1="0" y1={threshY} x2={METER_W} y2={threshY}
                      stroke="#fff" stroke-width="1" opacity="0.4" />
              {/if}
              <!-- Scale markers -->
              <line x1="0" y1="0.5" x2={METER_W} y2="0.5"
                    stroke="rgba(255,255,255,0.08)" stroke-width="0.5" />
              <line x1="0" y1={METER_H / 2} x2={METER_W} y2={METER_H / 2}
                    stroke="rgba(255,255,255,0.05)" stroke-width="0.5" />
            </svg>
          </div>

          <!-- Sparkline -->
          <div class="sparkline-wrap">
            <svg width={SPARK_W} height={SPARK_H} class="sparkline-svg">
              {#if ts.length >= 2}
                <path d={sparklinePath(ts)} fill="none"
                      stroke={zone.color} stroke-width="1" opacity="0.7" />
                <!-- Last point dot -->
                {@const lastX = SPARK_W}
                {@const maxV = Math.max(...ts, 1e-9)}
                {@const minV = Math.min(...ts)}
                {@const rangeV = maxV - minV || 1e-9}
                {@const lastY = SPARK_H - ((ts[ts.length - 1] - minV) / rangeV) * (SPARK_H - 2) - 1}
                <circle cx={SPARK_W - 0.5} cy={lastY} r="1.5"
                        fill={zone.color} opacity="0.9" />
              {:else}
                <text x={SPARK_W / 2} y={SPARK_H / 2 + 3}
                      text-anchor="middle" font-size="8"
                      fill="var(--text-disabled)" font-family="monospace">
                  {ts.length === 0 ? 'no data' : '1 pt'}
                </text>
              {/if}
            </svg>
          </div>
        </div>

        <!-- Statistics table -->
        <div class="stat-table">
          <div class="stat-row">
            <span class="stat-label">cur</span>
            <span class="stat-value" style="color:{hasData ? zone.color : 'var(--text-disabled)'}">
              {hasData ? fmt(st.current) : '\u2014'}
            </span>
          </div>
          <div class="stat-row">
            <span class="stat-label">min</span>
            <span class="stat-value">{hasData ? fmt(st.min) : '\u2014'}</span>
          </div>
          <div class="stat-row">
            <span class="stat-label">max</span>
            <span class="stat-value">{hasData ? fmt(st.max) : '\u2014'}</span>
          </div>
          <div class="stat-row">
            <span class="stat-label">mean</span>
            <span class="stat-value">{hasData ? fmt(st.mean) : '\u2014'}</span>
          </div>
          <div class="stat-row">
            <span class="stat-label">&sigma;</span>
            <span class="stat-value">{hasData ? fmt(st.std) : '\u2014'}</span>
          </div>
        </div>
      </div>
    {/each}
  </div>

  <!-- DA summary row -->
  {#if daStats}
    <div class="da-summary">
      <div class="da-row">
        <span class="da-cell">
          <span class="da-label">DA avg</span>
          <span class="da-val" style="color:#f87171">{fmt(daStats.mean)}</span>
        </span>
        <span class="da-cell">
          <span class="da-label">&sigma;</span>
          <span class="da-val">{fmt(daStats.std)}</span>
        </span>
        <span class="da-cell">
          <span class="da-label">peak</span>
          <span class="da-val">{fmt(daStats.peak)}</span>
        </span>
        <span class="da-cell">
          <span class="da-label">trend</span>
          <span class="da-val">
            {daTrend.dir}
            {#if daTrend.mag > 0}
              <span class="da-trend-mag">{daTrend.mag.toFixed(4)}</span>
            {/if}
          </span>
        </span>
        <span class="da-cell">
          <span class="da-label">N</span>
          <span class="da-val">{daStats.n}</span>
        </span>
        <span class="da-cell">
          <span class="da-label">&ge; {threshold}</span>
          <span class="da-val" style="color:{daStats.aboveThreshold > 0 ? '#4ade80' : 'var(--text-disabled)'}">
            {daStats.aboveThreshold}
          </span>
        </span>
      </div>
    </div>
  {/if}
</div>

<style>
  .zone-instruments {
    padding: 4px 6px;
    background: var(--bg-primary);
    border: 1px solid var(--border-primary);
    border-radius: 3px;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  /* ── Legend row ─────────────────────────────────────────────── */
  .legend-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 0;
    border-bottom: 1px solid var(--border-primary);
  }

  .legend-title {
    font-size: 9px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.8px;
    color: var(--text-disabled);
    flex-shrink: 0;
  }

  .legend-items {
    display: flex;
    gap: 6px;
    flex: 1;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .legend-swatch {
    width: 6px;
    height: 6px;
    border-radius: 1px;
    flex-shrink: 0;
  }

  .legend-key {
    font-size: 9px;
    font-weight: 700;
    font-family: monospace;
    color: var(--text-secondary);
  }

  .legend-role {
    font-size: 8px;
    color: var(--text-disabled);
    font-style: italic;
  }

  .legend-unit {
    font-size: 8px;
    font-family: monospace;
    color: var(--text-disabled);
    flex-shrink: 0;
  }

  /* ── Gauge strip (horizontal row of all zones) ─────────────── */
  .gauge-strip {
    display: flex;
    gap: 2px;
  }

  .gauge-col {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 3px 4px;
    background: rgba(255, 255, 255, 0.015);
    border-radius: 2px;
    border: 1px solid rgba(255, 255, 255, 0.03);
  }

  .gauge-header {
    font-size: 10px;
    font-weight: 700;
    font-family: monospace;
    text-align: center;
    letter-spacing: 0.5px;
    line-height: 1;
  }

  .gauge-body {
    display: flex;
    gap: 4px;
    align-items: stretch;
  }

  /* ── Vertical bar meter ────────────────────────────────────── */
  .meter-wrap {
    flex-shrink: 0;
    display: flex;
    align-items: flex-end;
  }

  .meter-svg {
    display: block;
  }

  /* ── Sparkline ─────────────────────────────────────────────── */
  .sparkline-wrap {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    overflow: hidden;
  }

  .sparkline-svg {
    display: block;
    width: 100%;
    height: 18px;
  }

  /* ── Statistics table ──────────────────────────────────────── */
  .stat-table {
    display: flex;
    flex-direction: column;
    gap: 0;
    border-top: 1px solid rgba(255, 255, 255, 0.04);
    padding-top: 2px;
  }

  .stat-row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    padding: 0 1px;
    line-height: 1.3;
  }

  .stat-label {
    font-size: 9px;
    font-family: monospace;
    color: var(--text-disabled);
    flex-shrink: 0;
  }

  .stat-value {
    font-size: 10px;
    font-family: monospace;
    color: var(--text-secondary);
    text-align: right;
    letter-spacing: -0.2px;
  }

  /* ── DA summary ────────────────────────────────────────────── */
  .da-summary {
    border-top: 1px solid var(--border-primary);
    padding-top: 3px;
  }

  .da-row {
    display: flex;
    gap: 2px;
    justify-content: space-between;
  }

  .da-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0;
    min-width: 0;
  }

  .da-label {
    font-size: 8px;
    font-family: monospace;
    color: var(--text-disabled);
    text-transform: uppercase;
    letter-spacing: 0.3px;
    line-height: 1;
    white-space: nowrap;
  }

  .da-val {
    font-size: 11px;
    font-family: monospace;
    font-weight: 600;
    color: var(--text-secondary);
    line-height: 1.2;
    white-space: nowrap;
  }

  .da-trend-mag {
    font-size: 9px;
    font-weight: 400;
    opacity: 0.7;
  }
</style>
