<script>
  /**
   * AggregatesPanel.svelte — Per-turn aggregate signal values with mini sparklines
   *
   * Shows all 12+ per-turn aggregates grouped by category (Core, Forward Pass).
   * Each row: label | current value | mini sparkline across turns | delta from prev.
   */

  export let turn = null;
  export let prevTurn = null;
  export let turns = [];
  export const activeTurnIdx = -1;

  // Aggregate definitions grouped by category
  const AGGREGATES = [
    // Core signals
    { key: 'da',        field: null,                     label: 'DA',               color: '#f87171', group: 'Core' },
    { key: 'quality',   field: 'signals.quality',        label: 'Quality',          color: '#4ade80', group: 'Core' },
    { key: 'novelty',   field: 'signals.novelty',        label: 'Novelty',          color: '#facc15', group: 'Core' },
    { key: 'coherence', field: 'signals.coherence',      label: 'Coherence',        color: '#60a5fa', group: 'Core' },
    { key: 'entropy',   field: 'signals.entropy',        label: 'Entropy',          color: '#c084fc', group: 'Core' },
    // Forward pass aggregates
    { key: 'attn_entropy',          field: 'signals.attn_entropy',          label: 'Attn Entropy',    color: '#fb923c', group: 'Forward Pass' },
    { key: 'residual_drift',        field: 'signals.residual_drift',        label: 'Residual Drift',  color: '#a78bfa', group: 'Forward Pass' },
    { key: 'gate_sparsity',         field: 'signals.gate_sparsity',         label: 'Gate Sparsity',   color: '#2dd4bf', group: 'Forward Pass' },
    { key: 'decision_depth',        field: 'signals.decision_depth',        label: 'Decision Depth',  color: '#fbbf24', group: 'Forward Pass' },
    { key: 'entropy_profile_slope', field: 'signals.entropy_profile_slope', label: 'Entropy Slope',   color: '#e879f9', group: 'Forward Pass' },
    { key: 'spectral_complexity',   field: 'signals.spectral_complexity',   label: 'Spectral Cmplx',  color: '#38bdf8', group: 'Forward Pass' },
    { key: 'confidence',            field: 'signals.confidence',            label: 'Confidence',      color: '#94a3b8', group: 'Forward Pass' },
  ];

  // Extract a value from a turn using dot-path notation
  function extractVal(t, agg) {
    if (!t) return null;
    if (agg.field === null) return t[agg.key] ?? null;
    const parts = agg.field.split('.');
    let v = t;
    for (const p of parts) {
      if (v == null) return null;
      v = v[p];
    }
    return v ?? null;
  }

  // Get sparkline data for an aggregate across all turns
  function sparkData(agg) {
    return turns.map(t => extractVal(t, agg));
  }

  // Build sparkline SVG path
  function sparkPath(values) {
    const valid = values.map((v, i) => v != null ? { i, v } : null).filter(Boolean);
    if (valid.length < 2) return '';
    const min = Math.min(...valid.map(p => p.v));
    const max = Math.max(...valid.map(p => p.v));
    const range = max === min ? 1 : max - min;
    const w = 40, h = 16, pad = 1;
    let d = '';
    for (let j = 0; j < valid.length; j++) {
      const x = pad + (valid[j].i / Math.max(values.length - 1, 1)) * (w - pad * 2);
      const y = pad + (h - pad * 2) - ((valid[j].v - min) / range) * (h - pad * 2);
      d += (j === 0 ? 'M' : 'L') + x.toFixed(1) + ',' + y.toFixed(1);
    }
    return d;
  }

  // Group aggregates that have data
  $: groupedAggregates = (() => {
    const groups = {};
    for (const agg of AGGREGATES) {
      const val = extractVal(turn, agg);
      // Include all aggregates (show dash for missing)
      if (!groups[agg.group]) groups[agg.group] = [];
      groups[agg.group].push({
        ...agg,
        value: val,
        prevValue: extractVal(prevTurn, agg),
        spark: sparkData(agg),
      });
    }
    return groups;
  })();

  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(5);
    return v.toExponential(2);
  }

  function fmtDelta(curr, prev) {
    if (curr == null || prev == null) return '';
    const d = curr - prev;
    if (d === 0) return '';
    const sign = d > 0 ? '+' : '';
    return sign + fmtSig(d);
  }
</script>

<div class="aggregates-panel">
  {#each Object.entries(groupedAggregates) as [group, items]}
    <div class="agg-group">
      <span class="group-label">{group}</span>
      {#each items as agg}
        <div class="agg-row">
          <span class="agg-dot" style="background: {agg.color}"></span>
          <span class="agg-label">{agg.label}</span>
          <span class="agg-value" style="color: {agg.key === 'da' ? '#f87171' : 'var(--text-primary, #fff)'}">
            {fmtSig(agg.value)}
          </span>
          {#if agg.spark.length > 1}
            {@const path = sparkPath(agg.spark)}
            <svg viewBox="0 0 40 16" class="agg-sparkline">
              {#if path}
                <path d={path} fill="none" stroke={agg.color} stroke-width="1" opacity="0.7" />
              {/if}
            </svg>
          {:else}
            <div class="agg-sparkline-empty"></div>
          {/if}
          {#if fmtDelta(agg.value, agg.prevValue)}
            {@const delta = fmtDelta(agg.value, agg.prevValue)}
            <span class="agg-delta" class:positive={delta.startsWith('+')} class:negative={delta.startsWith('-')}>
              {delta}
            </span>
          {:else}
            <span class="agg-delta-empty"></span>
          {/if}
        </div>
      {/each}
    </div>
  {/each}

  {#if !turn}
    <div class="empty">
      <p>No turn data. Send a prompt to see aggregates.</p>
    </div>
  {/if}
</div>

<style>
  .aggregates-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .agg-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .group-label {
    display: block;
    font-size: 9px;
    color: var(--text-disabled, #666);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 2px;
    padding-bottom: 2px;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .agg-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 0;
    font-size: 11px;
  }

  .agg-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .agg-label {
    color: var(--text-muted, #888);
    flex: 1;
    min-width: 0;
    font-size: 10px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .agg-value {
    font-family: monospace;
    font-weight: 500;
    font-size: 10px;
    min-width: 58px;
    text-align: right;
  }

  .agg-sparkline {
    width: 40px;
    height: 16px;
    flex-shrink: 0;
  }

  .agg-sparkline-empty {
    width: 40px;
    height: 16px;
    flex-shrink: 0;
  }

  .agg-delta {
    font-family: monospace;
    font-size: 9px;
    min-width: 50px;
    text-align: right;
  }

  .agg-delta.positive { color: #4ade80; }
  .agg-delta.negative { color: #f87171; }

  .agg-delta-empty {
    min-width: 50px;
  }

  .empty {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 80px;
    color: var(--text-disabled, #666);
    font-size: 12px;
  }

  .empty p { margin: 0; }
</style>
