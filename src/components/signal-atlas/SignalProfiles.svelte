<script>
  /**
   * SignalProfiles.svelte — Multi-signal layer traces in a compact panel
   *
   * Line traces of per-layer signals across all 80 layers with group toggles,
   * zone band backgrounds, hover crosshair, and normalize toggle.
   * Designed to fit in the 320px right panel of Signal Atlas.
   */

  import { ZONE_COLORS, ZONE_RANGES, zoneForLayer } from '../../lib/zoneConstants.js';

  export let layerData = [];

  // ── State ──────────────────────────────────────────────────────────────
  let normalize = false;
  let hoverLayer = -1;

  let groups = {
    structural: true,
    attention: true,
    mlp: true,
    lens: false,
  };

  // ── Signal definitions (same as SignalExplorer) ────────────────────────
  const SIGNAL_DEFS = [
    { key: 'mean',             label: 'KV Mean',       short: 'KV',   color: '#4ade80', group: 'structural' },
    { key: 'residual_norm',    label: 'Resid Norm',    short: 'RNrm', color: '#a78bfa', group: 'structural' },
    { key: 'residual_cosine',  label: 'Resid Cos',     short: 'RCos', color: '#818cf8', group: 'structural' },
    { key: 'rms_scale',        label: 'RMS Scale',     short: 'RMS',  color: '#94a3b8', group: 'structural' },
    { key: 'attn_entropy',     label: 'Attn Entropy',  short: 'AE',   color: '#fb923c', group: 'attention' },
    { key: 'q_proj_norm',      label: 'Q Norm',        short: 'QN',   color: '#f472b6', group: 'attention' },
    { key: 'q_k_cosine',       label: 'Q\u00b7K Cos',  short: 'QK',   color: '#e879f9', group: 'attention' },
    { key: 'gate_sparsity',    label: 'Gate Sparsity', short: 'GS',   color: '#2dd4bf', group: 'mlp' },
    { key: 'logit_confidence', label: 'Logit Conf',    short: 'LC',   color: '#fbbf24', group: 'lens' },
    { key: 'entropy_lens',     label: 'Entropy Lens',  short: 'EL',   color: '#38bdf8', group: 'lens' },
    { key: 'entropy_lens_deriv',label:'Ent Lens \u0394', short: 'EL\u0394', color: '#22d3ee', group: 'lens' },
    { key: 'spectral_centroid',label: 'Spec Centroid', short: 'SC',   color: '#a3e635', group: 'lens' },
    { key: 'spectral_bandwidth',label:'Spec BW',       short: 'SB',   color: '#d946ef', group: 'lens' },
    { key: 'spectral_rolloff', label: 'Spec Rolloff',  short: 'SR',   color: '#f43f5e', group: 'lens' },
  ];

  const GROUP_META = [
    { key: 'structural', label: 'Struct', color: '#a78bfa' },
    { key: 'attention',  label: 'Attn',   color: '#fb923c' },
    { key: 'mlp',        label: 'MLP',    color: '#2dd4bf' },
    { key: 'lens',       label: 'Lens',   color: '#38bdf8' },
  ];

  // ── Derived data ───────────────────────────────────────────────────────

  $: enabledSignals = SIGNAL_DEFS.filter(s => groups[s.group]);

  $: availableSignals = enabledSignals.filter(sig =>
    layerData.some(l => l[sig.key] != null)
  );

  // Compute min/max per signal for normalization
  $: signalRanges = (() => {
    const ranges = {};
    for (const sig of availableSignals) {
      const vals = layerData.map(l => l[sig.key]).filter(v => v != null);
      if (vals.length === 0) { ranges[sig.key] = { min: 0, max: 1 }; continue; }
      const min = Math.min(...vals);
      const max = Math.max(...vals);
      ranges[sig.key] = { min, max: max === min ? min + 1 : max };
    }
    return ranges;
  })();

  // ── Chart geometry (compact for 320px panel) ──────────────────────────

  const CW = 600;
  const CH = 240;
  const PAD_L = 36;
  const PAD_R = 8;
  const PAD_T = 8;
  const PAD_B = 20;
  const PLOT_W = CW - PAD_L - PAD_R;
  const PLOT_H = CH - PAD_T - PAD_B;

  function layerX(layerIdx) {
    return PAD_L + (layerIdx / 79) * PLOT_W;
  }

  // Global range across all visible signals (for un-normalized mode)
  $: globalRange = (() => {
    let min = Infinity, max = -Infinity;
    for (const sig of availableSignals) {
      const r = signalRanges[sig.key];
      if (r) { if (r.min < min) min = r.min; if (r.max > max) max = r.max; }
    }
    return { min: isFinite(min) ? min : 0, max: isFinite(max) && max !== min ? max : 1 };
  })();

  function valueY(val, sig) {
    if (normalize) {
      // Per-signal normalization to 0-1
      const r = signalRanges[sig.key];
      if (!r) return PAD_T + PLOT_H;
      const norm = (val - r.min) / (r.max - r.min);
      return PAD_T + PLOT_H - norm * PLOT_H;
    } else {
      // Shared global range — shows true relative magnitudes
      const norm = (val - globalRange.min) / (globalRange.max - globalRange.min);
      return PAD_T + PLOT_H - norm * PLOT_H;
    }
  }

  function tracePath(data, sig) {
    let d = '';
    for (const l of data) {
      const val = l[sig.key];
      if (val == null) continue;
      const x = layerX(l.layer);
      const y = valueY(val, sig);
      d += (d ? 'L' : 'M') + x.toFixed(1) + ',' + y.toFixed(1) + ' ';
    }
    return d;
  }

  // Zone bands
  $: zoneBands = ZONE_RANGES.map(z => ({
    x: layerX(z.start),
    width: layerX(Math.min(z.end - 1, 79)) - layerX(z.start),
    name: z.name,
    color: ZONE_COLORS[z.name],
    labelX: layerX((z.start + Math.min(z.end - 1, 79)) / 2),
  }));

  // Y-axis ticks
  $: yTicks = [0, 0.25, 0.5, 0.75, 1.0].map(v => {
    const y = PAD_T + PLOT_H - v * PLOT_H;
    if (normalize) {
      return { y, label: v.toFixed(1) };
    } else {
      const val = globalRange.min + v * (globalRange.max - globalRange.min);
      return { y, label: val < 0.001 && val !== 0 ? val.toExponential(1) : val.toFixed(3) };
    }
  });

  // ── Hover ──────────────────────────────────────────────────────────────

  let chartEl;

  function handleChartMove(e) {
    if (!chartEl || layerData.length === 0) { hoverLayer = -1; return; }
    const rect = chartEl.getBoundingClientRect();
    const pctX = (e.clientX - rect.left) / rect.width;
    const lx = (pctX * CW - PAD_L) / PLOT_W;
    hoverLayer = Math.round(lx * 79);
    if (hoverLayer < 0) hoverLayer = 0;
    if (hoverLayer > 79) hoverLayer = 79;
  }

  function handleChartLeave() { hoverLayer = -1; }

  $: hoverData = hoverLayer >= 0 ? layerData.find(l => l.layer === hoverLayer) : null;
  $: hoverX = hoverLayer >= 0 ? layerX(hoverLayer) : 0;

  // ── Utilities ──────────────────────────────────────────────────────────

  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(5);
    return v.toExponential(2);
  }
</script>

<div class="signal-profiles">
  <!-- Controls -->
  <div class="sp-controls">
    <div class="sp-group-toggles">
      {#each GROUP_META as g}
        <button
          class="sp-group-btn"
          class:active={groups[g.key]}
          style="--gc:{g.color}"
          on:click={() => groups = { ...groups, [g.key]: !groups[g.key] }}
        >{g.label}</button>
      {/each}
    </div>
    <button
      class="sp-norm-btn"
      class:active={normalize}
      on:click={() => normalize = !normalize}
      title="Normalize signals to 0-1 range"
    >Norm</button>
  </div>

  <!-- Chart -->
  {#if layerData.length > 0 && availableSignals.length > 0}
    <div
      class="sp-chart"
      bind:this={chartEl}
      on:mousemove={handleChartMove}
      on:mouseleave={handleChartLeave}
      role="img"
      aria-label="Signal profiles across 80 transformer layers"
    >
      <svg width="100%" height="100%" viewBox="0 0 {CW} {CH}" preserveAspectRatio="xMidYMid meet">
        <!-- Zone background bands -->
        {#each zoneBands as band}
          <rect
            x={band.x} y={PAD_T}
            width={band.width} height={PLOT_H}
            fill={band.color} opacity="0.06"
          />
          <text
            x={band.labelX} y={CH - 3}
            fill={band.color} opacity="0.6"
            font-size="8" text-anchor="middle" font-family="monospace"
          >{band.name}</text>
        {/each}

        <!-- Zone boundary lines -->
        {#each ZONE_RANGES.slice(1) as z}
          <line
            x1={layerX(z.start)} y1={PAD_T}
            x2={layerX(z.start)} y2={PAD_T + PLOT_H}
            stroke="rgba(255,255,255,0.08)" stroke-width="0.5" stroke-dasharray="3,3"
          />
        {/each}

        <!-- Y-axis grid + labels -->
        {#each yTicks as tick}
          <line
            x1={PAD_L} y1={tick.y}
            x2={CW - PAD_R} y2={tick.y}
            stroke="rgba(255,255,255,0.04)" stroke-width="0.5"
          />
          {#if tick.label}
            <text
              x={PAD_L - 3} y={tick.y + 2.5}
              fill="rgba(255,255,255,0.35)" font-size="6"
              text-anchor="end" font-family="monospace"
            >{tick.label}</text>
          {/if}
        {/each}

        <!-- Plot border -->
        <rect
          x={PAD_L} y={PAD_T}
          width={PLOT_W} height={PLOT_H}
          fill="none" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"
        />

        <!-- Signal traces -->
        {#each availableSignals as sig}
          {@const d = tracePath(layerData, sig)}
          {#if d}
            <path d={d} fill="none" stroke={sig.color} stroke-width="1.2" opacity="0.85" />
          {/if}
        {/each}

        <!-- Hover crosshair -->
        {#if hoverLayer >= 0}
          <line
            x1={hoverX} y1={PAD_T}
            x2={hoverX} y2={PAD_T + PLOT_H}
            stroke="rgba(255,255,255,0.4)" stroke-width="0.5"
          />
          {#if hoverData}
            {#each availableSignals as sig}
              {#if hoverData[sig.key] != null}
                <circle
                  cx={hoverX}
                  cy={valueY(hoverData[sig.key], sig)}
                  r="2" fill={sig.color} opacity="0.9"
                />
              {/if}
            {/each}
          {/if}
          <text
            x={hoverX} y={PAD_T - 2}
            fill="rgba(255,255,255,0.6)" font-size="7"
            text-anchor="middle" font-family="monospace"
          >L{hoverLayer}</text>
        {/if}
      </svg>

      <!-- Hover tooltip -->
      {#if hoverLayer >= 0 && hoverData}
        <div class="sp-tooltip" style="left:{(hoverX / CW) * 100}%">
          <div class="sp-tt-header">
            <span class="sp-tt-layer">L{hoverLayer}</span>
            <span class="sp-tt-zone" style="color:{ZONE_COLORS[zoneForLayer(hoverLayer)]}">{zoneForLayer(hoverLayer)}</span>
          </div>
          {#each availableSignals as sig}
            {#if hoverData[sig.key] != null}
              <div class="sp-tt-row">
                <span class="sp-tt-dot" style="background:{sig.color}"></span>
                <span class="sp-tt-label">{sig.short}</span>
                <span class="sp-tt-val" style="color:{sig.color}">{fmtSig(hoverData[sig.key])}</span>
              </div>
            {/if}
          {/each}
        </div>
      {/if}
    </div>
  {:else}
    <div class="sp-empty">
      <p>{layerData.length === 0 ? 'No layer data.' : 'Toggle signal groups to display traces.'}</p>
    </div>
  {/if}

  <!-- Legend -->
  {#if availableSignals.length > 0}
    <div class="sp-legend">
      {#each availableSignals as sig}
        <span class="sp-legend-item">
          <span class="sp-legend-dot" style="background:{sig.color}"></span>
          <span class="sp-legend-label">{sig.short}</span>
        </span>
      {/each}
    </div>
  {/if}
</div>

<style>
  .signal-profiles {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  /* Controls */
  .sp-controls {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .sp-group-toggles {
    display: flex;
    border-radius: 3px;
    overflow: hidden;
    border: 1px solid var(--border-secondary, #333);
  }

  .sp-group-btn {
    font-size: 8px;
    padding: 2px 5px;
    border: none;
    border-right: 1px solid var(--border-secondary, #333);
    background: var(--bg-tertiary, #1a1a24);
    color: var(--text-muted, #888);
    cursor: pointer;
    font-family: monospace;
    transition: all 0.15s;
  }

  .sp-group-btn:last-child { border-right: none; }
  .sp-group-btn:hover { color: var(--text-primary, #fff); }

  .sp-group-btn.active {
    background: color-mix(in srgb, var(--gc) 15%, transparent);
    color: var(--gc);
  }

  .sp-norm-btn {
    font-size: 8px;
    padding: 2px 6px;
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 3px;
    color: var(--text-muted, #888);
    cursor: pointer;
    font-family: monospace;
    margin-left: auto;
  }

  .sp-norm-btn:hover { color: var(--text-primary, #fff); }

  .sp-norm-btn.active {
    background: rgba(96, 165, 250, 0.12);
    border-color: #60a5fa;
    color: #60a5fa;
  }

  /* Chart */
  .sp-chart {
    position: relative;
    width: 100%;
    height: 200px;
    background: rgba(0, 0, 0, 0.25);
    border-radius: 4px;
    overflow: hidden;
    cursor: crosshair;
  }

  .sp-chart svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  /* Tooltip */
  .sp-tooltip {
    position: absolute;
    top: 6px;
    transform: translateX(-50%);
    background: rgba(0, 0, 0, 0.92);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 6px;
    pointer-events: none;
    white-space: nowrap;
    z-index: 10;
    min-width: 80px;
  }

  .sp-tt-header {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    margin-bottom: 2px;
    padding-bottom: 2px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }

  .sp-tt-layer { font-size: 8px; font-weight: 700; color: var(--text-primary, #fff); }
  .sp-tt-zone { font-size: 7px; font-weight: 600; }

  .sp-tt-row {
    display: flex;
    align-items: center;
    gap: 3px;
    font-size: 7px;
    line-height: 1.5;
  }

  .sp-tt-dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .sp-tt-label { color: var(--text-disabled, #666); min-width: 20px; }
  .sp-tt-val { margin-left: auto; font-weight: 500; }

  /* Legend */
  .sp-legend {
    display: flex;
    gap: 6px;
    justify-content: center;
    flex-wrap: wrap;
  }

  .sp-legend-item {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    font-size: 7px;
    color: var(--text-disabled, #666);
  }

  .sp-legend-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .sp-legend-label { font-size: 7px; }

  /* Empty */
  .sp-empty {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 120px;
    color: var(--text-disabled, #666);
    font-size: 11px;
  }

  .sp-empty p { margin: 0; }
</style>
