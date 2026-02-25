<script>
  export let turns = [];
  export let useZoneColors = true;

  const NUM_LAYERS = 80;
  const ZONES = [
    { name: 'GLU',  start: 0,  end: 10, color: '#4ade80' },
    { name: 'GABA', start: 10, end: 20, color: '#60a5fa' },
    { name: 'ACh',  start: 20, end: 50, color: '#facc15' },
    { name: 'NE',   start: 50, end: 70, color: '#a78bfa' },
    { name: 'DA',   start: 70, end: 80, color: '#f87171' },
  ];

  const ZONE_TICK_LAYERS = [0, 10, 20, 50, 70, 80];

  function zoneForLayer(i) {
    return ZONES.find(z => i >= z.start && i < z.end) || ZONES[0];
  }

  // Layout constants
  const CELL_W = 6;
  const CELL_H = 18;
  const Y_LABEL_W = 44;           // left margin for turn labels
  const X_LABEL_H = 22;           // bottom margin for layer index labels
  const ZONE_BRACKET_H = 28;      // top margin for zone bracket labels
  const ZONE_LABEL_H = 16;        // zone name label row
  const TOP_MARGIN = ZONE_BRACKET_H + ZONE_LABEL_H;
  const LEGEND_W = 24;            // right margin for color legend
  const LEGEND_GAP = 12;
  const LEGEND_BAR_W = 14;
  const SUMMARY_ROW_H = 52;       // below heatmap: per-zone stats

  // Normalization mode
  let normMode = 'global';  // 'global' | 'per-turn' | 'per-layer'

  // ---------- Derived data ----------

  // Matrix: [turnIdx][layerIdx] = mean value (or 0)
  $: matrix = turns.map(t => {
    const row = new Float64Array(NUM_LAYERS);
    if (!t.layer_stats) return row;
    for (let l = 0; l < NUM_LAYERS; l++) {
      row[l] = t.layer_stats[l]?.mean || 0;
    }
    return row;
  });

  // Global max
  $: globalMax = (() => {
    let mx = 0;
    for (const row of matrix) for (const v of row) if (v > mx) mx = v;
    return mx || 1;
  })();

  // Per-turn max
  $: turnMaxes = matrix.map(row => {
    let mx = 0;
    for (const v of row) if (v > mx) mx = v;
    return mx || 1;
  });

  // Per-layer max
  $: layerMaxes = (() => {
    const out = new Float64Array(NUM_LAYERS);
    for (let l = 0; l < NUM_LAYERS; l++) {
      let mx = 0;
      for (const row of matrix) if (row[l] > mx) mx = row[l];
      out[l] = mx || 1;
    }
    return out;
  })();

  // Normalized intensity [0..1]
  function intensity(turnIdx, layerIdx) {
    const val = matrix[turnIdx]?.[layerIdx] || 0;
    if (normMode === 'per-turn') return Math.min(val / turnMaxes[turnIdx], 1);
    if (normMode === 'per-layer') return Math.min(val / layerMaxes[layerIdx], 1);
    return Math.min(val / globalMax, 1);
  }

  // Percentile: rank of value within a sorted array
  function percentile(val, sorted) {
    if (sorted.length === 0) return 0;
    let count = 0;
    for (const v of sorted) { if (v <= val) count++; else break; }
    return (count / sorted.length) * 100;
  }

  // Sorted values per turn (for percentile within turn)
  $: turnSorted = matrix.map(row => {
    const arr = Array.from(row).filter(v => v > 0);
    arr.sort((a, b) => a - b);
    return arr;
  });

  // Sorted values per layer across turns (for percentile within layer)
  $: layerSorted = (() => {
    const out = [];
    for (let l = 0; l < NUM_LAYERS; l++) {
      const arr = [];
      for (const row of matrix) if (row[l] > 0) arr.push(row[l]);
      arr.sort((a, b) => a - b);
      out.push(arr);
    }
    return out;
  })();

  // Per-zone summary statistics
  $: zoneSummary = ZONES.map(zone => {
    const vals = [];
    for (const row of matrix) {
      for (let l = zone.start; l < zone.end; l++) {
        if (row[l] > 0) vals.push(row[l]);
      }
    }
    if (vals.length === 0) return { mean: 0, max: 0, variance: 0 };
    const sum = vals.reduce((a, b) => a + b, 0);
    const mean = sum / vals.length;
    const max = Math.max(...vals);
    const variance = vals.reduce((a, v) => a + (v - mean) ** 2, 0) / vals.length;
    return { mean, max, variance };
  });

  // SVG dimensions
  $: gridW = NUM_LAYERS * CELL_W;
  $: gridH = turns.length * CELL_H;
  $: svgW = Y_LABEL_W + gridW + LEGEND_GAP + LEGEND_W + 40;
  $: svgH = TOP_MARGIN + gridH + X_LABEL_H + 4;

  // Legend dimensions
  $: legendH = Math.max(gridH, 60);
  $: legendX = Y_LABEL_W + gridW + LEGEND_GAP;
  $: legendY = TOP_MARGIN;

  // Color for a cell
  function cellFill(turnIdx, layerIdx) {
    const t = intensity(turnIdx, layerIdx);
    if (t < 0.01) return 'rgba(255,255,255,0.02)';
    if (!useZoneColors) {
      const alpha = 0.08 + t * 0.92;
      return `rgba(220,220,230,${alpha.toFixed(3)})`;
    }
    const zone = zoneForLayer(layerIdx);
    // Parse zone hex color to RGB, then modulate alpha
    const hex = zone.color;
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    // Blend: from dark (zone-tinted black) to full zone color
    const lo = 0.08; // minimum brightness floor
    const alpha = lo + t * (1 - lo);
    return `rgba(${r},${g},${b},${alpha.toFixed(3)})`;
  }

  // ---------- Crosshair + tooltip ----------
  let hoverTurn = -1;
  let hoverLayer = -1;
  let mouseX = 0;
  let mouseY = 0;

  function handleCellEnter(e, turnIdx, layerIdx) {
    hoverTurn = turnIdx;
    hoverLayer = layerIdx;
    updateMouse(e);
  }

  function updateMouse(e) {
    const rect = e.currentTarget.closest('.heatmap-scroll')?.getBoundingClientRect();
    if (rect) {
      mouseX = e.clientX - rect.left;
      mouseY = e.clientY - rect.top;
    }
  }

  function handleMouseMove(e) {
    updateMouse(e);
  }

  function handleMouseLeave() {
    hoverTurn = -1;
    hoverLayer = -1;
  }

  // Tooltip data
  $: tooltipData = (() => {
    if (hoverTurn < 0 || hoverLayer < 0 || !turns[hoverTurn]) return null;
    const turn = turns[hoverTurn];
    const stat = turn.layer_stats?.[hoverLayer];
    const zone = zoneForLayer(hoverLayer);
    const val = matrix[hoverTurn]?.[hoverLayer] || 0;
    const pctTurn = percentile(val, turnSorted[hoverTurn]);
    const pctLayer = percentile(val, layerSorted[hoverLayer]);
    return {
      turnIdx: turn.turn_idx ?? hoverTurn,
      layerIdx: hoverLayer,
      zoneName: zone.name,
      zoneColor: zone.color,
      value: val,
      headCount: stat?.head_count ?? '—',
      pctInTurn: pctTurn,
      pctInLayer: pctLayer,
    };
  })();

  // Crosshair positions (in SVG coords)
  $: crosshairX = Y_LABEL_W + hoverLayer * CELL_W + CELL_W / 2;
  $: crosshairY = TOP_MARGIN + hoverTurn * CELL_H + CELL_H / 2;

  // Legend gradient stops for each zone (5 ticks)
  $: legendMax = normMode === 'global' ? globalMax : 1;

  // Generate legend gradient: use the DA zone color (red) as generic, or average
  // Actually: legend shows intensity 0→1 mapped to a neutral gray→white ramp
  // since each zone has its own hue
  function legendStops() {
    return [
      { offset: '0%', color: 'rgba(255,255,255,0.02)' },
      { offset: '25%', color: 'rgba(255,255,255,0.20)' },
      { offset: '50%', color: 'rgba(255,255,255,0.40)' },
      { offset: '75%', color: 'rgba(255,255,255,0.65)' },
      { offset: '100%', color: 'rgba(255,255,255,0.90)' },
    ];
  }
</script>

<div class="heatmap-container">
  <div class="header-row">
    <div class="section-label">Layer Activation Heatmap</div>
    <div class="controls">
      <label class="norm-label">
        <span class="norm-text">Normalize:</span>
        <select bind:value={normMode} class="norm-select">
          <option value="global">Global max</option>
          <option value="per-turn">Per-turn max</option>
          <option value="per-layer">Per-layer max</option>
        </select>
      </label>
    </div>
  </div>

  {#if turns.length === 0}
    <div class="empty-state">
      <div class="empty-icon">
        <svg width="32" height="32" viewBox="0 0 32 32" fill="none">
          <rect x="2" y="6" width="5" height="20" rx="1" fill="var(--text-disabled)" opacity="0.2"/>
          <rect x="9" y="10" width="5" height="16" rx="1" fill="var(--text-disabled)" opacity="0.15"/>
          <rect x="16" y="4" width="5" height="22" rx="1" fill="var(--text-disabled)" opacity="0.25"/>
          <rect x="23" y="8" width="5" height="18" rx="1" fill="var(--text-disabled)" opacity="0.18"/>
        </svg>
      </div>
      <div class="empty-text">No turn data available</div>
      <div class="empty-sub">Run discourse turns to populate the layer heatmap</div>
    </div>
  {:else}
    <div class="heatmap-scroll"
         role="presentation"
         on:mouseleave={handleMouseLeave}>
      <svg width={svgW} height={svgH} class="heatmap-svg">
        <defs>
          <linearGradient id="legend-grad" x1="0" y1="1" x2="0" y2="0">
            {#each legendStops() as stop}
              <stop offset={stop.offset} stop-color={stop.color}/>
            {/each}
          </linearGradient>
        </defs>

        <!-- ===== Zone brackets + labels (top margin) ===== -->
        {#each ZONES as zone}
          {@const x1 = Y_LABEL_W + zone.start * CELL_W}
          {@const x2 = Y_LABEL_W + zone.end * CELL_W}
          {@const cx = (x1 + x2) / 2}

          <!-- Zone name -->
          <text
            x={cx}
            y={10}
            fill={zone.color}
            font-size="10"
            font-weight="600"
            text-anchor="middle"
            font-family="monospace"
          >{zone.name}</text>

          <!-- Bracket lines -->
          <line x1={x1 + 1} y1={16} x2={x1 + 1} y2={ZONE_BRACKET_H - 2}
                stroke={zone.color} stroke-width="1" opacity="0.5"/>
          <line x1={x1 + 1} y1={ZONE_BRACKET_H - 2} x2={x2 - 1} y2={ZONE_BRACKET_H - 2}
                stroke={zone.color} stroke-width="1" opacity="0.5"/>
          <line x1={x2 - 1} y1={16} x2={x2 - 1} y2={ZONE_BRACKET_H - 2}
                stroke={zone.color} stroke-width="1" opacity="0.5"/>

          <!-- Layer range sub-label -->
          <text
            x={cx}
            y={ZONE_BRACKET_H + 10}
            fill={zone.color}
            font-size="8"
            text-anchor="middle"
            font-family="monospace"
            opacity="0.6"
          >{zone.start}–{zone.end - 1}</text>
        {/each}

        <!-- ===== Zone boundary dashed lines ===== -->
        {#each ZONE_TICK_LAYERS as boundary}
          {#if boundary > 0 && boundary < NUM_LAYERS}
            <line
              x1={Y_LABEL_W + boundary * CELL_W}
              y1={TOP_MARGIN}
              x2={Y_LABEL_W + boundary * CELL_W}
              y2={TOP_MARGIN + gridH}
              stroke="var(--border-secondary, #444)"
              stroke-width="1"
              stroke-dasharray="3,3"
              opacity="0.5"
            />
          {/if}
        {/each}

        <!-- ===== Grid border ===== -->
        <rect
          x={Y_LABEL_W}
          y={TOP_MARGIN}
          width={gridW}
          height={gridH}
          fill="none"
          stroke="var(--border-primary, #555)"
          stroke-width="1"
        />

        <!-- ===== Y-axis: Turn labels ===== -->
        {#each turns as turn, rowIdx}
          <text
            x={Y_LABEL_W - 6}
            y={TOP_MARGIN + rowIdx * CELL_H + CELL_H / 2 + 4}
            fill={hoverTurn === rowIdx ? 'var(--text-primary, #fff)' : 'var(--text-secondary, #aaa)'}
            font-size="10"
            font-weight={hoverTurn === rowIdx ? '700' : '400'}
            text-anchor="end"
            font-family="monospace"
          >{turn.turn_idx ?? rowIdx}</text>
        {/each}

        <!-- Y-axis label -->
        <text
          x={12}
          y={TOP_MARGIN + gridH / 2}
          fill="var(--text-muted, #888)"
          font-size="10"
          font-family="monospace"
          text-anchor="middle"
          transform="rotate(-90, 12, {TOP_MARGIN + gridH / 2})"
        >Turn</text>

        <!-- ===== X-axis: Layer index tick marks ===== -->
        {#each ZONE_TICK_LAYERS as tick}
          <text
            x={Y_LABEL_W + tick * CELL_W}
            y={TOP_MARGIN + gridH + 14}
            fill="var(--text-muted, #888)"
            font-size="9"
            text-anchor="middle"
            font-family="monospace"
          >{tick}</text>
          <line
            x1={Y_LABEL_W + tick * CELL_W}
            y1={TOP_MARGIN + gridH}
            x2={Y_LABEL_W + tick * CELL_W}
            y2={TOP_MARGIN + gridH + 4}
            stroke="var(--text-muted, #888)"
            stroke-width="1"
          />
        {/each}

        <!-- X-axis label -->
        <text
          x={Y_LABEL_W + gridW / 2}
          y={TOP_MARGIN + gridH + X_LABEL_H}
          fill="var(--text-muted, #888)"
          font-size="10"
          font-family="monospace"
          text-anchor="middle"
        >Layer Index</text>

        <!-- ===== Heatmap cells ===== -->
        {#each turns as turn, rowIdx}
          {#each Array(NUM_LAYERS) as _, layerIdx}
            <rect
              x={Y_LABEL_W + layerIdx * CELL_W}
              y={TOP_MARGIN + rowIdx * CELL_H}
              width={CELL_W - 0.5}
              height={CELL_H - 1}
              fill={cellFill(rowIdx, layerIdx)}
              class="cell"
              role="presentation"
              on:mouseenter={(e) => handleCellEnter(e, rowIdx, layerIdx)}
              on:mousemove={handleMouseMove}
            />
          {/each}
        {/each}

        <!-- ===== Crosshair ===== -->
        {#if hoverTurn >= 0 && hoverLayer >= 0}
          <!-- Vertical -->
          <line
            x1={crosshairX}
            y1={TOP_MARGIN}
            x2={crosshairX}
            y2={TOP_MARGIN + gridH}
            stroke="rgba(255,255,255,0.25)"
            stroke-width="1"
            pointer-events="none"
          />
          <!-- Horizontal -->
          <line
            x1={Y_LABEL_W}
            y1={crosshairY}
            x2={Y_LABEL_W + gridW}
            y2={crosshairY}
            stroke="rgba(255,255,255,0.25)"
            stroke-width="1"
            pointer-events="none"
          />
        {/if}

        <!-- ===== Color scale legend ===== -->
        <rect
          x={legendX}
          y={legendY}
          width={LEGEND_BAR_W}
          height={legendH}
          fill="url(#legend-grad)"
          stroke="var(--border-primary, #555)"
          stroke-width="0.5"
        />

        <!-- Legend tick marks + values -->
        {#each [0, 0.25, 0.5, 0.75, 1.0] as frac, i}
          {@const ty = legendY + legendH * (1 - frac)}
          {@const val = normMode === 'global' ? (frac * globalMax) : frac}
          <line
            x1={legendX + LEGEND_BAR_W}
            y1={ty}
            x2={legendX + LEGEND_BAR_W + 3}
            y2={ty}
            stroke="var(--text-muted, #888)"
            stroke-width="1"
          />
          <text
            x={legendX + LEGEND_BAR_W + 5}
            y={ty + 3}
            fill="var(--text-muted, #888)"
            font-size="8"
            font-family="monospace"
          >{val.toFixed(normMode === 'global' ? 3 : 2)}</text>
        {/each}

        <!-- Legend title -->
        <text
          x={legendX + LEGEND_BAR_W / 2}
          y={legendY - 6}
          fill="var(--text-secondary, #aaa)"
          font-size="8"
          font-family="monospace"
          text-anchor="middle"
        >Intensity</text>
      </svg>

      <!-- ===== Tooltip ===== -->
      {#if tooltipData}
        <div class="tooltip"
             style="left: {mouseX + 14}px; top: {mouseY - 8}px">
          <div class="tooltip-header">
            <span class="tooltip-zone" style="color: {tooltipData.zoneColor}">{tooltipData.zoneName}</span>
            <span class="tooltip-coord">T{tooltipData.turnIdx} / L{tooltipData.layerIdx}</span>
          </div>
          <div class="tooltip-row">
            <span class="tooltip-label">Value</span>
            <span class="tooltip-val">{tooltipData.value.toFixed(5)}</span>
          </div>
          <div class="tooltip-row">
            <span class="tooltip-label">Heads</span>
            <span class="tooltip-val">{tooltipData.headCount}</span>
          </div>
          <div class="tooltip-divider"></div>
          <div class="tooltip-row">
            <span class="tooltip-label">%ile (turn)</span>
            <span class="tooltip-val">{tooltipData.pctInTurn.toFixed(1)}%</span>
          </div>
          <div class="tooltip-row">
            <span class="tooltip-label">%ile (layer)</span>
            <span class="tooltip-val">{tooltipData.pctInLayer.toFixed(1)}%</span>
          </div>
        </div>
      {/if}
    </div>

    <!-- ===== Summary statistics row ===== -->
    <div class="summary-row">
      {#each ZONES as zone, zi}
        <div class="summary-zone" style="border-color: {zone.color}30">
          <div class="summary-zone-name" style="color: {zone.color}">{zone.name}</div>
          <div class="summary-stats">
            <div class="stat">
              <span class="stat-label">mean</span>
              <span class="stat-value">{zoneSummary[zi].mean.toFixed(4)}</span>
            </div>
            <div class="stat">
              <span class="stat-label">max</span>
              <span class="stat-value">{zoneSummary[zi].max.toFixed(4)}</span>
            </div>
            <div class="stat">
              <span class="stat-label">var</span>
              <span class="stat-value">{zoneSummary[zi].variance.toFixed(5)}</span>
            </div>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .heatmap-container {
    position: relative;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', monospace;
  }

  .header-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }

  .section-label {
    font-size: 10px;
    font-weight: 600;
    color: var(--text-secondary, #aaa);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .norm-label {
    display: flex;
    align-items: center;
    gap: 4px;
    cursor: pointer;
  }

  .norm-text {
    font-size: 9px;
    color: var(--text-muted, #888);
    font-family: monospace;
    text-transform: uppercase;
    letter-spacing: 0.3px;
  }

  .norm-select {
    font-size: 10px;
    font-family: monospace;
    background: var(--bg-tertiary, #1a1a1a);
    color: var(--text-secondary, #aaa);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 3px;
    padding: 2px 4px;
    cursor: pointer;
    outline: none;
  }

  .norm-select:focus {
    border-color: var(--border-primary, #555);
  }

  .norm-select option {
    background: var(--bg-primary, #0d0d0d);
    color: var(--text-secondary, #aaa);
  }

  /* Empty state */
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 32px 16px;
    gap: 6px;
  }

  .empty-icon {
    opacity: 0.5;
    margin-bottom: 4px;
  }

  .empty-text {
    font-size: 11px;
    color: var(--text-disabled, #555);
    font-weight: 500;
  }

  .empty-sub {
    font-size: 9px;
    color: var(--text-disabled, #555);
    opacity: 0.7;
  }

  /* Heatmap scroll area */
  .heatmap-scroll {
    overflow-x: auto;
    position: relative;
    padding-bottom: 4px;
  }

  .heatmap-svg {
    display: block;
  }

  .heatmap-svg .cell {
    cursor: crosshair;
    transition: opacity 0.06s;
  }

  .heatmap-svg .cell:hover {
    stroke: rgba(255,255,255,0.5);
    stroke-width: 1;
  }

  /* Tooltip */
  .tooltip {
    position: absolute;
    background: var(--bg-primary, #0d0d0d);
    border: 1px solid var(--border-primary, #444);
    padding: 6px 8px;
    font-size: 10px;
    font-family: monospace;
    color: var(--text-primary, #eee);
    border-radius: 4px;
    pointer-events: none;
    white-space: nowrap;
    z-index: 20;
    box-shadow: 0 2px 8px rgba(0,0,0,0.5);
    min-width: 140px;
  }

  .tooltip-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 4px;
    padding-bottom: 3px;
    border-bottom: 1px solid var(--border-secondary, #333);
  }

  .tooltip-zone {
    font-weight: 700;
    font-size: 11px;
  }

  .tooltip-coord {
    color: var(--text-muted, #888);
    font-size: 9px;
  }

  .tooltip-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    line-height: 1.6;
  }

  .tooltip-label {
    color: var(--text-muted, #888);
    font-size: 9px;
  }

  .tooltip-val {
    font-weight: 500;
    font-size: 10px;
    font-variant-numeric: tabular-nums;
  }

  .tooltip-divider {
    height: 1px;
    background: var(--border-secondary, #333);
    margin: 3px 0;
  }

  /* Summary statistics row */
  .summary-row {
    display: flex;
    gap: 6px;
    margin-top: 8px;
    flex-wrap: wrap;
  }

  .summary-zone {
    flex: 1;
    min-width: 90px;
    background: var(--bg-tertiary, #1a1a1a);
    border: 1px solid;
    border-radius: 4px;
    padding: 6px 8px;
  }

  .summary-zone-name {
    font-size: 10px;
    font-weight: 700;
    font-family: monospace;
    margin-bottom: 4px;
    letter-spacing: 0.3px;
  }

  .summary-stats {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .stat {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-family: monospace;
  }

  .stat-label {
    font-size: 8px;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    letter-spacing: 0.3px;
  }

  .stat-value {
    font-size: 9px;
    color: var(--text-secondary, #aaa);
    font-variant-numeric: tabular-nums;
  }
</style>
