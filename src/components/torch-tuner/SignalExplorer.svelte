<script>
  import { ZONE_COLORS, ZONE_RANGES, ZONE_ORDER, zoneForLayer } from '../../lib/zoneConstants.js';
  import { currentView } from '../../lib/stores.js';

  export let turns = [];

  // ── State ────────────────────────────────────────────────────────────
  let selectedTurnIdx = null;
  let normalize = false;
  let compare = false;
  let hoverLayer = -1;

  // Signal group visibility
  let groups = {
    structural: true,
    attention: true,
    mlp: true,
    lens: false,
  };

  // ── Signal definitions ───────────────────────────────────────────────

  const SIGNAL_DEFS = [
    // Structural
    { key: 'mean',             label: 'KV Mean',      short: 'KV',    color: '#4ade80', group: 'structural' },
    { key: 'residual_norm',    label: 'Resid Norm',   short: 'RNrm',  color: '#a78bfa', group: 'structural' },
    { key: 'residual_cosine',  label: 'Resid Cos',    short: 'RCos',  color: '#818cf8', group: 'structural' },
    { key: 'rms_scale',        label: 'RMS Scale',    short: 'RMS',   color: '#94a3b8', group: 'structural' },
    // Attention
    { key: 'attn_entropy',     label: 'Attn Entropy', short: 'AE',    color: '#fb923c', group: 'attention' },
    { key: 'q_proj_norm',      label: 'Q Norm',       short: 'QN',    color: '#f472b6', group: 'attention' },
    { key: 'q_k_cosine',       label: 'Q·K Cos',      short: 'QK',    color: '#e879f9', group: 'attention' },
    // MLP
    { key: 'gate_sparsity',    label: 'Gate Sparsity', short: 'GS',   color: '#2dd4bf', group: 'mlp' },
    // Lens
    { key: 'logit_confidence', label: 'Logit Conf',   short: 'LC',    color: '#fbbf24', group: 'lens' },
    { key: 'entropy_lens',     label: 'Entropy Lens', short: 'EL',    color: '#38bdf8', group: 'lens' },
    { key: 'entropy_lens_deriv',label:'Ent Lens Δ',    short: 'ELΔ',   color: '#22d3ee', group: 'lens' },
    { key: 'spectral_centroid',label: 'Spec Centroid', short: 'SC',    color: '#a3e635', group: 'lens' },
    { key: 'spectral_bandwidth',label:'Spec BW',       short: 'SB',    color: '#d946ef', group: 'lens' },
    { key: 'spectral_rolloff', label: 'Spec Rolloff',  short: 'SR',    color: '#f43f5e', group: 'lens' },
  ];

  // ── Derived data ─────────────────────────────────────────────────────

  $: activeTurnIdx = selectedTurnIdx ?? (turns.length > 0 ? turns.length - 1 : 0);
  $: turn = turns[activeTurnIdx] ?? null;
  $: prevTurn = activeTurnIdx > 0 ? turns[activeTurnIdx - 1] : null;

  // Enabled signals = those whose group is toggled on
  $: enabledSignals = SIGNAL_DEFS.filter(s => groups[s.group]);

  // Extract per-layer data for active turn (layers 0-79)
  $: layerData = (() => {
    if (!turn || !turn.layer_stats) return [];
    const result = [];
    for (let i = 0; i < 80; i++) {
      const stat = turn.layer_stats[i];
      if (stat) {
        result.push({ layer: i, zone: zoneForLayer(i), ...stat });
      }
    }
    return result;
  })();

  $: prevLayerData = (() => {
    if (!prevTurn || !prevTurn.layer_stats) return [];
    const result = [];
    for (let i = 0; i < 80; i++) {
      const stat = prevTurn.layer_stats[i];
      if (stat) {
        result.push({ layer: i, zone: zoneForLayer(i), ...stat });
      }
    }
    return result;
  })();

  // Check which signals have any data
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

  // ── Chart geometry ───────────────────────────────────────────────────

  const CW = 800;  // chart viewbox width
  const CH = 280;  // chart viewbox height
  const PAD_L = 50; // left padding for y-axis
  const PAD_R = 10;
  const PAD_T = 10;
  const PAD_B = 24; // bottom for zone labels
  const PLOT_W = CW - PAD_L - PAD_R;
  const PLOT_H = CH - PAD_T - PAD_B;

  function layerX(layerIdx) {
    return PAD_L + (layerIdx / 79) * PLOT_W;
  }

  function valueY(val, sig) {
    if (normalize) {
      const r = signalRanges[sig.key];
      const norm = (val - r.min) / (r.max - r.min);
      return PAD_T + PLOT_H - norm * PLOT_H;
    }
    // Auto-scale: use the signal's own range
    const r = signalRanges[sig.key];
    const norm = (val - r.min) / (r.max - r.min);
    return PAD_T + PLOT_H - norm * PLOT_H;
  }

  // Build SVG path for a signal trace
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

  // Zone band rectangles
  $: zoneBands = ZONE_RANGES.map(z => ({
    x: layerX(z.start),
    width: layerX(Math.min(z.end - 1, 79)) - layerX(z.start),
    name: z.name,
    color: ZONE_COLORS[z.name],
    labelX: layerX((z.start + Math.min(z.end - 1, 79)) / 2),
  }));

  // Y-axis ticks (when normalized: 0, 0.25, 0.5, 0.75, 1.0)
  $: yTicks = normalize
    ? [0, 0.25, 0.5, 0.75, 1.0].map(v => ({
        y: PAD_T + PLOT_H - v * PLOT_H,
        label: v.toFixed(2),
      }))
    : (() => {
        // Use global min/max across all visible signals
        let gMin = Infinity, gMax = -Infinity;
        for (const sig of availableSignals) {
          const r = signalRanges[sig.key];
          if (r.min < gMin) gMin = r.min;
          if (r.max > gMax) gMax = r.max;
        }
        if (!isFinite(gMin)) { gMin = 0; gMax = 1; }
        const steps = [0, 0.25, 0.5, 0.75, 1.0];
        return steps.map(s => ({
          y: PAD_T + PLOT_H - s * PLOT_H,
          label: fmtCompact(gMin + s * (gMax - gMin)),
        }));
      })();

  // ── Hover ────────────────────────────────────────────────────────────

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

  // ── Turn navigation ──────────────────────────────────────────────────

  function prevTurnNav() {
    if (activeTurnIdx > 0) selectedTurnIdx = activeTurnIdx - 1;
  }
  function nextTurnNav() {
    if (activeTurnIdx < turns.length - 1) selectedTurnIdx = activeTurnIdx + 1;
  }

  // ── Utilities ────────────────────────────────────────────────────────

  function fmtSig(v) {
    if (v == null) return '—';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.01) return v.toFixed(5);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(6);
    return v.toExponential(2);
  }

  function fmtCompact(v) {
    if (v == null) return '';
    const abs = Math.abs(v);
    if (abs >= 1) return v.toFixed(1);
    if (abs >= 0.01) return v.toFixed(3);
    if (abs >= 0.001) return v.toFixed(5);
    return v.toExponential(1);
  }

  function meanStd(vals) {
    if (vals.length === 0) return { mean: 0, std: 0 };
    const m = vals.reduce((a, b) => a + b, 0) / vals.length;
    const v = vals.reduce((a, x) => a + (x - m) ** 2, 0) / vals.length;
    return { mean: m, std: Math.sqrt(v) };
  }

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

  function corrColor(v) {
    if (v >= 0.7) return 'rgba(74, 222, 128, 0.6)';
    if (v >= 0.3) return 'rgba(74, 222, 128, 0.25)';
    if (v <= -0.7) return 'rgba(248, 113, 113, 0.6)';
    if (v <= -0.3) return 'rgba(248, 113, 113, 0.25)';
    return 'rgba(255, 255, 255, 0.06)';
  }

  function daColor() { return '#f87171'; }

  // ── Turn summary ─────────────────────────────────────────────────────

  $: hasFwdAggregates = turn && (
    turn.signals?.attn_entropy != null || turn.signals?.residual_drift != null ||
    turn.signals?.gate_sparsity != null || turn.signals?.decision_depth != null ||
    turn.signals?.entropy_profile_slope != null || turn.signals?.spectral_complexity != null
  );

  // ── Zone breakdown ───────────────────────────────────────────────────

  $: zoneBreakdown = (() => {
    if (layerData.length === 0) return [];
    return ZONE_RANGES.map(z => {
      const zoneLayers = layerData.filter(l => l.layer >= z.start && l.layer < z.end);
      const stats = {};
      for (const sig of availableSignals) {
        const vals = zoneLayers.map(l => l[sig.key]).filter(v => v != null);
        stats[sig.key] = vals.length > 0
          ? vals.reduce((a, b) => a + b, 0) / vals.length
          : null;
      }
      return { name: z.name, color: ZONE_COLORS[z.name], stats };
    });
  })();

  // ── Signal statistics ────────────────────────────────────────────────

  $: signalStats = (() => {
    const result = [];
    for (const sig of availableSignals) {
      const vals = layerData.map(l => l[sig.key]).filter(v => v != null);
      if (vals.length === 0) continue;
      const { mean, std } = meanStd(vals);
      result.push({
        ...sig,
        min: Math.min(...vals),
        max: Math.max(...vals),
        mean,
        std,
        n: vals.length,
      });
    }
    return result;
  })();

  // ── Correlation matrix ───────────────────────────────────────────────

  $: corrSignals = availableSignals.filter(sig =>
    layerData.filter(l => l[sig.key] != null).length >= 3
  );

  $: corrMatrix = (() => {
    const vecs = corrSignals.map(sig =>
      layerData.map(l => l[sig.key] ?? 0)
    );
    return corrSignals.map((_, i) =>
      corrSignals.map((_, j) => i === j ? 1.0 : pearson(vecs[i], vecs[j]))
    );
  })();

  // ── Intensity color for zone table cells ─────────────────────────────

  function cellIntensity(val, sig) {
    if (val == null) return 'transparent';
    const r = signalRanges[sig.key];
    if (!r) return 'transparent';
    const norm = (val - r.min) / (r.max - r.min);
    const alpha = 0.1 + norm * 0.5;
    return `rgba(${hexToRgb(sig.color)}, ${alpha.toFixed(2)})`;
  }

  function hexToRgb(hex) {
    const r = parseInt(hex.slice(1,3), 16);
    const g = parseInt(hex.slice(3,5), 16);
    const b = parseInt(hex.slice(5,7), 16);
    return `${r},${g},${b}`;
  }
</script>

<div class="signal-explorer">
  {#if turns.length === 0}
    <div class="empty">No turns recorded. Begin discourse to explore signal profiles.</div>
  {:else}
    <!-- ── 1. Header Bar ──────────────────────────────────────────────── -->
    <div class="header-bar">
      <div class="turn-nav">
        <button class="nav-btn" on:click={prevTurnNav} disabled={activeTurnIdx <= 0}>◂</button>
        <select
          class="turn-select"
          on:change={(e) => selectedTurnIdx = parseInt(e.target.value)}
          value={activeTurnIdx}
        >
          {#each turns as t, i}
            <option value={i}>T{i} DA:{t.da.toFixed(3)}</option>
          {/each}
        </select>
        <button class="nav-btn" on:click={nextTurnNav} disabled={activeTurnIdx >= turns.length - 1}>▸</button>
      </div>

      <div class="group-toggles">
        {#each [
          { key: 'structural', label: 'Struct', color: '#a78bfa' },
          { key: 'attention',  label: 'Attn',   color: '#fb923c' },
          { key: 'mlp',        label: 'MLP',    color: '#2dd4bf' },
          { key: 'lens',       label: 'Lens',   color: '#38bdf8' },
        ] as g}
          <button
            class="group-btn"
            class:active={groups[g.key]}
            style="--gc:{g.color}"
            on:click={() => groups = { ...groups, [g.key]: !groups[g.key] }}
          >{g.label}</button>
        {/each}
      </div>

      <div class="mode-toggles">
        <button
          class="mode-btn"
          class:active={normalize}
          on:click={() => normalize = !normalize}
          title="Normalize all signals to 0-1 range"
        >Norm</button>
        <button
          class="mode-btn"
          class:active={compare}
          on:click={() => compare = !compare}
          disabled={activeTurnIdx <= 0}
          title="Overlay previous turn as dashed traces"
        >Δ Cmp</button>
        <button
          class="mode-btn atlas-btn"
          on:click={() => currentView.set('signal-atlas')}
          title="Open 3D Signal Atlas"
        >Atlas</button>
      </div>
    </div>

    <!-- ── 2. Layer Profile Chart ─────────────────────────────────────── -->
    <div class="chart-section">
      <div
        class="chart-wrap"
        bind:this={chartEl}
        on:mousemove={handleChartMove}
        on:mouseleave={handleChartLeave}
        role="img"
        aria-label="Signal profile across 80 transformer layers"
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
              x={band.labelX} y={CH - 4}
              fill={band.color} opacity="0.7"
              font-size="9" text-anchor="middle" font-family="monospace"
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

          <!-- Y-axis ticks -->
          {#each yTicks as tick}
            <line
              x1={PAD_L - 4} y1={tick.y}
              x2={PAD_L} y2={tick.y}
              stroke="rgba(255,255,255,0.2)" stroke-width="0.5"
            />
            <text
              x={PAD_L - 6} y={tick.y + 3}
              fill="rgba(255,255,255,0.35)" font-size="7"
              text-anchor="end" font-family="monospace"
            >{tick.label}</text>
            <!-- Grid line -->
            <line
              x1={PAD_L} y1={tick.y}
              x2={CW - PAD_R} y2={tick.y}
              stroke="rgba(255,255,255,0.04)" stroke-width="0.5"
            />
          {/each}

          <!-- Plot border -->
          <rect
            x={PAD_L} y={PAD_T}
            width={PLOT_W} height={PLOT_H}
            fill="none" stroke="rgba(255,255,255,0.08)" stroke-width="0.5"
          />

          <!-- Compare traces (previous turn, dashed) -->
          {#if compare && prevLayerData.length > 0}
            {#each availableSignals as sig}
              {@const d = tracePath(prevLayerData, sig)}
              {#if d}
                <path d={d} fill="none" stroke={sig.color} stroke-width="1"
                      opacity="0.3" stroke-dasharray="4,3" />
              {/if}
            {/each}
          {/if}

          <!-- Signal traces (current turn) -->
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
            <!-- Dots at signal values -->
            {#if hoverData}
              {#each availableSignals as sig}
                {#if hoverData[sig.key] != null}
                  <circle
                    cx={hoverX}
                    cy={valueY(hoverData[sig.key], sig)}
                    r="2.5" fill={sig.color} opacity="0.9"
                  />
                {/if}
              {/each}
            {/if}
            <!-- Layer index label -->
            <text
              x={hoverX} y={PAD_T - 2}
              fill="rgba(255,255,255,0.6)" font-size="8"
              text-anchor="middle" font-family="monospace"
            >L{hoverLayer}</text>
          {/if}
        </svg>

        <!-- Hover tooltip -->
        {#if hoverLayer >= 0 && hoverData}
          <div class="chart-tooltip" style="left:{(hoverX / CW) * 100}%">
            <div class="tt-header">
              <span class="tt-layer">L{hoverLayer}</span>
              <span class="tt-zone" style="color:{ZONE_COLORS[hoverData.zone]}">{hoverData.zone}</span>
            </div>
            {#each availableSignals as sig}
              {#if hoverData[sig.key] != null}
                <div class="tt-row">
                  <span class="tt-dot" style="background:{sig.color}"></span>
                  <span class="tt-label">{sig.short}</span>
                  <span class="tt-val" style="color:{sig.color}">{fmtSig(hoverData[sig.key])}</span>
                </div>
              {/if}
            {/each}
          </div>
        {/if}
      </div>

      <!-- Legend -->
      <div class="chart-legend">
        {#each availableSignals as sig}
          <span class="legend-item">
            <span class="legend-dot" style="background:{sig.color}"></span>
            <span class="legend-label">{sig.short}</span>
          </span>
        {/each}
        {#if compare && prevLayerData.length > 0}
          <span class="legend-item">
            <span class="legend-dash">---</span>
            <span class="legend-label">Prev</span>
          </span>
        {/if}
      </div>
    </div>

    <!-- ── 3. Turn Summary Strip ──────────────────────────────────────── -->
    {#if turn}
      <div class="summary-strip">
        <span class="ss-item">
          <span class="ss-label">DA</span>
          <span class="ss-val" style="color:{daColor()}">{fmtSig(turn.da)}</span>
        </span>
        <span class="ss-sep"></span>
        <span class="ss-item">
          <span class="ss-label">Qual</span>
          <span class="ss-val">{fmtSig(turn.signals?.quality)}</span>
        </span>
        <span class="ss-sep"></span>
        <span class="ss-item">
          <span class="ss-label">Nov</span>
          <span class="ss-val">{fmtSig(turn.signals?.novelty)}</span>
        </span>
        <span class="ss-sep"></span>
        <span class="ss-item">
          <span class="ss-label">Coh</span>
          <span class="ss-val">{fmtSig(turn.signals?.coherence)}</span>
        </span>
        {#if hasFwdAggregates}
          <span class="ss-sep"></span>
          <span class="ss-item">
            <span class="ss-label">AE</span>
            <span class="ss-val" style="color:#fb923c">{fmtSig(turn.signals?.attn_entropy)}</span>
          </span>
          <span class="ss-sep"></span>
          <span class="ss-item">
            <span class="ss-label">RD</span>
            <span class="ss-val" style="color:#a78bfa">{fmtSig(turn.signals?.residual_drift)}</span>
          </span>
          <span class="ss-sep"></span>
          <span class="ss-item">
            <span class="ss-label">GS</span>
            <span class="ss-val" style="color:#2dd4bf">{fmtSig(turn.signals?.gate_sparsity)}</span>
          </span>
          <span class="ss-sep"></span>
          <span class="ss-item">
            <span class="ss-label">DD</span>
            <span class="ss-val" style="color:#fbbf24">{fmtSig(turn.signals?.decision_depth)}</span>
          </span>
          <span class="ss-sep"></span>
          <span class="ss-item">
            <span class="ss-label">EPS</span>
            <span class="ss-val" style="color:#e879f9">{fmtSig(turn.signals?.entropy_profile_slope)}</span>
          </span>
          <span class="ss-sep"></span>
          <span class="ss-item">
            <span class="ss-label">SC</span>
            <span class="ss-val" style="color:#38bdf8">{fmtSig(turn.signals?.spectral_complexity)}</span>
          </span>
        {/if}
      </div>
    {/if}

    <!-- ── 4. Zone Breakdown + Signal Stats ───────────────────────────── -->
    {#if layerData.length > 0}
      <div class="analysis-section">
        <!-- Zone × Signal table -->
        {#if availableSignals.length > 0 && zoneBreakdown.length > 0}
          <div class="zone-table-wrap">
            <div class="section-label">Zone × Signal</div>
            <div class="zone-table-scroll">
              <table class="zone-table">
                <thead>
                  <tr>
                    <th class="zt-zone-col">Zone</th>
                    {#each availableSignals as sig}
                      <th style="color:{sig.color}">{sig.short}</th>
                    {/each}
                  </tr>
                </thead>
                <tbody>
                  {#each zoneBreakdown as z}
                    <tr>
                      <td class="zt-zone-cell">
                        <span class="zt-dot" style="background:{z.color}"></span>
                        <span style="color:{z.color}">{z.name}</span>
                      </td>
                      {#each availableSignals as sig}
                        <td
                          class="zt-val"
                          style="background:{cellIntensity(z.stats[sig.key], sig)}"
                        >{fmtSig(z.stats[sig.key])}</td>
                      {/each}
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </div>
        {/if}

        <!-- Signal statistics -->
        {#if signalStats.length > 0}
          <div class="signal-stats-wrap">
            <div class="section-label">Signal Statistics</div>
            <table class="stats-table">
              <thead>
                <tr>
                  <th>Signal</th>
                  <th>Min</th>
                  <th>Max</th>
                  <th>Mean</th>
                  <th>Std</th>
                  <th>N</th>
                </tr>
              </thead>
              <tbody>
                {#each signalStats as s}
                  <tr>
                    <td class="st-name">
                      <span class="st-dot" style="background:{s.color}"></span>
                      <span style="color:{s.color}">{s.short}</span>
                    </td>
                    <td class="st-num">{fmtSig(s.min)}</td>
                    <td class="st-num">{fmtSig(s.max)}</td>
                    <td class="st-num">{fmtSig(s.mean)}</td>
                    <td class="st-num">{fmtSig(s.std)}</td>
                    <td class="st-num st-n">{s.n}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>

      <!-- ── 5. Correlation Matrix ──────────────────────────────────────── -->
      {#if corrSignals.length >= 2}
        <div class="corr-section">
          <div class="section-label">Cross-Layer Correlation</div>
          <div class="corr-scroll">
            <table class="corr-table">
              <thead>
                <tr>
                  <th></th>
                  {#each corrSignals as sig}
                    <th style="color:{sig.color}">{sig.short}</th>
                  {/each}
                </tr>
              </thead>
              <tbody>
                {#each corrSignals as rowSig, i}
                  <tr>
                    <td class="corr-row-label" style="color:{rowSig.color}">{rowSig.short}</td>
                    {#each corrMatrix[i] as val, j}
                      <td
                        class="corr-cell"
                        class:diag={i === j}
                        style="background:{corrColor(val)}"
                      >{val.toFixed(2)}</td>
                    {/each}
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        </div>
      {/if}
    {/if}
  {/if}
</div>

<style>
  /* ── Root ─────────────────────────────────────────────────────────── */
  .signal-explorer {
    height: 100%;
    display: flex;
    flex-direction: column;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', 'JetBrains Mono', monospace;
    font-variant-numeric: tabular-nums;
    gap: 6px;
    overflow-y: auto;
  }

  .empty {
    color: var(--text-disabled);
    font-size: 11px;
    text-align: center;
    padding: 40px 20px;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }

  .section-label {
    font-size: 8px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-disabled);
    margin-bottom: 3px;
    font-weight: 600;
  }

  /* ── 1. Header Bar ───────────────────────────────────────────────── */
  .header-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .turn-nav {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .nav-btn {
    padding: 1px 5px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--text-muted);
    font-size: 10px;
    cursor: pointer;
    line-height: 1;
  }

  .nav-btn:hover:not(:disabled) { color: var(--text-primary); background: var(--bg-hover); }
  .nav-btn:disabled { opacity: 0.3; cursor: not-allowed; }

  .turn-select {
    background: var(--bg-input);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--text-secondary);
    font-size: 9px;
    font-family: inherit;
    padding: 1px 4px;
  }

  .group-toggles {
    display: flex;
    border-radius: 3px;
    overflow: hidden;
    border: 1px solid var(--border-secondary);
  }

  .group-btn {
    font-size: 8px;
    padding: 2px 6px;
    border: none;
    border-right: 1px solid var(--border-secondary);
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
    transition: all 0.15s;
  }

  .group-btn:last-child { border-right: none; }
  .group-btn:hover { color: var(--text-primary); background: var(--bg-hover); }

  .group-btn.active {
    background: color-mix(in srgb, var(--gc) 15%, transparent);
    color: var(--gc);
  }

  .mode-toggles {
    display: flex;
    gap: 3px;
    margin-left: auto;
  }

  .mode-btn {
    font-size: 8px;
    padding: 2px 6px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
    transition: all 0.15s;
  }

  .mode-btn:hover:not(:disabled) { color: var(--text-primary); }
  .mode-btn:disabled { opacity: 0.3; cursor: not-allowed; }

  .mode-btn.active {
    background: rgba(96, 165, 250, 0.12);
    border-color: #60a5fa;
    color: #60a5fa;
  }

  .mode-btn.atlas-btn {
    border-color: var(--accent-primary, #4a9);
    color: var(--accent-primary, #4a9);
  }

  .mode-btn.atlas-btn:hover {
    background: rgba(68, 170, 153, 0.15);
  }

  /* ── 2. Chart Section ────────────────────────────────────────────── */
  .chart-section {
    flex-shrink: 0;
  }

  .chart-wrap {
    position: relative;
    width: 100%;
    height: 220px;
    background: rgba(0, 0, 0, 0.25);
    border-radius: 4px;
    overflow: hidden;
    cursor: crosshair;
  }

  .chart-wrap svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  .chart-tooltip {
    position: absolute;
    top: 8px;
    transform: translateX(-50%);
    background: rgba(0, 0, 0, 0.92);
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 4px;
    padding: 4px 8px;
    pointer-events: none;
    white-space: nowrap;
    z-index: 10;
    min-width: 90px;
  }

  .tt-header {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 2px;
    padding-bottom: 2px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }

  .tt-layer {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-primary);
  }

  .tt-zone {
    font-size: 8px;
    font-weight: 600;
  }

  .tt-row {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 8px;
    line-height: 1.5;
  }

  .tt-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .tt-label {
    color: var(--text-disabled);
    min-width: 24px;
  }

  .tt-val {
    margin-left: auto;
    font-weight: 500;
  }

  .chart-legend {
    display: flex;
    gap: 8px;
    justify-content: center;
    padding: 3px 0;
    flex-wrap: wrap;
  }

  .legend-item {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 7px;
    color: var(--text-disabled);
  }

  .legend-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .legend-label {
    font-size: 7px;
  }

  .legend-dash {
    font-size: 7px;
    color: var(--text-disabled);
    letter-spacing: -1px;
  }

  /* ── 3. Summary Strip ────────────────────────────────────────────── */
  .summary-strip {
    display: flex;
    align-items: center;
    padding: 3px 6px;
    background: var(--bg-tertiary);
    border-radius: 3px;
    flex-wrap: wrap;
    min-height: 20px;
  }

  .ss-item {
    display: inline-flex;
    align-items: baseline;
    gap: 3px;
    padding: 0 5px;
  }

  .ss-label {
    font-size: 7px;
    text-transform: uppercase;
    color: var(--text-disabled);
    letter-spacing: 0.04em;
  }

  .ss-val {
    font-size: 9px;
    color: var(--text-secondary);
  }

  .ss-sep {
    width: 1px;
    height: 10px;
    background: rgba(255, 255, 255, 0.08);
    flex-shrink: 0;
  }

  /* ── 4. Analysis Section ─────────────────────────────────────────── */
  .analysis-section {
    display: flex;
    gap: 6px;
    min-height: 0;
  }

  .zone-table-wrap {
    flex: 1;
    min-width: 0;
  }

  .zone-table-scroll {
    overflow-x: auto;
  }

  .zone-table {
    border-collapse: collapse;
    font-size: 8px;
    width: 100%;
  }

  .zone-table th {
    padding: 2px 4px;
    font-weight: 500;
    text-align: center;
    font-size: 7px;
    text-transform: uppercase;
    color: var(--text-disabled);
    border-bottom: 1px solid rgba(255,255,255,0.06);
    white-space: nowrap;
  }

  .zt-zone-col {
    text-align: left !important;
    width: 48px;
  }

  .zt-zone-cell {
    display: flex;
    align-items: center;
    gap: 3px;
    font-weight: 600;
    font-size: 8px;
    padding: 2px 4px;
  }

  .zt-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .zt-val {
    text-align: center;
    padding: 2px 3px;
    color: var(--text-secondary);
    border-radius: 2px;
    font-size: 8px;
    white-space: nowrap;
  }

  .signal-stats-wrap {
    flex: 1;
    min-width: 0;
  }

  .stats-table {
    border-collapse: collapse;
    font-size: 8px;
    width: 100%;
  }

  .stats-table th {
    padding: 2px 4px;
    font-weight: 500;
    text-align: right;
    font-size: 7px;
    text-transform: uppercase;
    color: var(--text-disabled);
    border-bottom: 1px solid rgba(255,255,255,0.06);
    white-space: nowrap;
  }

  .stats-table th:first-child {
    text-align: left;
  }

  .st-name {
    display: flex;
    align-items: center;
    gap: 3px;
    font-weight: 600;
    font-size: 8px;
    padding: 2px 4px;
  }

  .st-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .st-num {
    text-align: right;
    padding: 2px 4px;
    color: var(--text-secondary);
    font-size: 8px;
    white-space: nowrap;
  }

  .st-n {
    color: var(--text-disabled);
  }

  /* ── 5. Correlation Matrix ───────────────────────────────────────── */
  .corr-section {
    flex-shrink: 0;
  }

  .corr-scroll {
    overflow-x: auto;
  }

  .corr-table {
    border-collapse: collapse;
    font-size: 8px;
  }

  .corr-table th {
    padding: 2px 4px;
    font-weight: 500;
    text-align: center;
    font-size: 7px;
    text-transform: uppercase;
    white-space: nowrap;
  }

  .corr-row-label {
    padding: 2px 4px;
    font-size: 7px;
    text-transform: uppercase;
    text-align: right;
    font-weight: 500;
  }

  .corr-cell {
    padding: 2px 3px;
    text-align: center;
    color: var(--text-secondary);
    min-width: 28px;
    border-radius: 2px;
  }

  .corr-cell.diag {
    color: var(--text-disabled);
  }
</style>
