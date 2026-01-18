<script>
  /**
   * LayerHeatmap - 80-layer visualization with zone color coding
   *
   * Displays layer distribution as a heatmap grid
   * Shows neurotransmitter zones and activation patterns
   */

  import { layerDistribution } from '../lib/stores.js';
  import { getZoneForLayer, V8_ZONES } from '../lib/neurotransmitters.js';

  export let width = 400;
  export let height = 120;
  export let showSparkline = true;
  export let mode = 'zones'; // 'zones', 'gradient', 'per-head'

  $: percentages = $layerDistribution?.percentages || new Array(80).fill(0);
  $: top10 = $layerDistribution?.top_10_layers || [];
  $: totalDelta = $layerDistribution?.totalDelta || 0;

  // GABA gate detection (high GABA in GABA zone = inhibition active)
  $: gabaZoneActivation = percentages.slice(10, 20).reduce((sum, pct) => sum + pct, 0);
  $: gabaGateActive = gabaZoneActivation > 15; // >15% in GABA zone = gate closed

  function getCellColor(pct, layer) {
    if (mode === 'zones') {
      return getCellColorZoned(pct, layer);
    } else if (mode === 'per-head') {
      return getCellColorGradient(pct);
    }
    return getCellColorGradient(pct);
  }

  function getCellColorZoned(pct, layer) {
    const zone = getZoneForLayer(layer);
    const zoneInfo = V8_ZONES[zone];
    const baseColor = zoneInfo.color;

    // Parse base color and apply intensity
    const intensity = Math.min(1, pct / 3);

    // Convert hex to RGB
    const r = parseInt(baseColor.slice(1, 3), 16);
    const g = parseInt(baseColor.slice(3, 5), 16);
    const b = parseInt(baseColor.slice(5, 7), 16);

    // Apply intensity while maintaining zone color
    const finalR = Math.round(r * (0.2 + intensity * 0.8));
    const finalG = Math.round(g * (0.2 + intensity * 0.8));
    const finalB = Math.round(b * (0.2 + intensity * 0.8));

    return `rgb(${finalR}, ${finalG}, ${finalB})`;
  }

  function getCellColorGradient(pct) {
    // Original gradient theme
    const intensity = Math.min(1, pct / 3);
    const r = Math.round(10 + intensity * 50);
    const g = Math.round(10 + intensity * 180);
    const b = Math.round(15 + intensity * 150);
    return `rgb(${r}, ${g}, ${b})`;
  }

  function getZoneBoundaryColor(layer) {
    // Zone boundaries at: 10, 20, 35, 50, 65
    const boundaries = [10, 20, 35, 50, 65];
    if (boundaries.includes(layer)) {
      return 'rgba(255, 255, 255, 0.4)';
    }
    return 'rgba(255, 255, 255, 0.1)';
  }

  function getSparklineChar(pct) {
    const chars = ['_', '.', '-', '=', '+', '*', '#', '@'];
    const idx = Math.min(7, Math.floor(pct / 0.4));
    return chars[idx];
  }

  function toggleMode() {
    const modes = ['zones', 'gradient', 'per-head'];
    const currentIdx = modes.indexOf(mode);
    mode = modes[(currentIdx + 1) % modes.length];
  }
</script>

<div class="layer-heatmap" style="width: {width}px;">
  <div class="header">
    <span class="title">Layer Distribution (80 layers)</span>
    <div class="header-controls">
      {#if gabaGateActive}
        <span class="gaba-gate" title="GABA inhibition active - learning suppressed">
          🌊 GATE
        </span>
      {/if}
      <button class="mode-toggle" on:click={toggleMode}>
        {mode === 'zones' ? 'Zones' : mode === 'gradient' ? 'Gradient' : 'Per-Head'}
      </button>
      <span class="delta">Δ{totalDelta.toFixed(6)}</span>
    </div>
  </div>

  <!-- Zone labels (shown in zones mode) -->
  {#if mode === 'zones'}
    <div class="zone-labels">
      {#each Object.entries(V8_ZONES) as [key, zone]}
        <div class="zone-label" style="color: {zone.color}">
          <span class="zone-icon">{zone.icon}</span>
          <span class="zone-name">{zone.name.replace(' Zone', '')}</span>
          <span class="zone-range">L{zone.layers[0] + 1}-{zone.layers[1]}</span>
        </div>
      {/each}
    </div>
  {/if}

  <!-- Main 8x10 grid -->
  <div class="grid-container">
    <div class="grid" style="height: {height}px;" class:zone-mode={mode === 'zones'}>
      {#each percentages as pct, idx}
        {@const layer = idx}
        {@const zone = getZoneForLayer(layer)}
        {@const zoneInfo = V8_ZONES[zone]}
        <div
          class="cell"
          class:zone-boundary={[10, 20, 35, 50, 65].includes(layer)}
          style="background: {getCellColor(pct, layer)}; border-color: {getZoneBoundaryColor(layer)}"
          title="{zoneInfo.name} - L{layer + 1}: {pct.toFixed(2)}%"
        >
          <span class="layer-num">{layer + 1}</span>
        </div>
      {/each}
    </div>

    <!-- Zone-aware row labels -->
    <div class="row-labels">
      {#if mode === 'zones'}
        <div class="zone-marker glu-zone" style="color: {V8_ZONES.glu.color}">GLU</div>
        <div class="zone-marker gaba-zone" style="color: {V8_ZONES.gaba.color}">GABA</div>
        <div class="zone-marker ne-zone" style="color: {V8_ZONES.ne.color}">NE</div>
        <div class="zone-marker ach-zone" style="color: {V8_ZONES.ach.color}">ACh</div>
        <div class="zone-marker serotonin-zone" style="color: {V8_ZONES.serotonin.color}">5-HT</div>
        <div class="zone-marker da-zone" style="color: {V8_ZONES.da.color}">DA</div>
      {:else}
        {#each [1, 11, 21, 31, 41, 51, 61, 71] as start}
          <div class="row-label">{start}-{start + 9}</div>
        {/each}
      {/if}
    </div>
  </div>

  {#if showSparkline}
    <div class="sparkline">
      {#each percentages as pct}
        <span
          class="spark-char"
          style="color: {getCellColor(pct)}"
        >{getSparklineChar(pct)}</span>
      {/each}
    </div>
  {/if}

  <!-- Top 10 layers -->
  <div class="top-layers">
    <span class="label">Top 10:</span>
    {#each top10.slice(0, 10) as [layer, pct]}
      <span class="top-layer" style="background: {getCellColor(pct)}">
        L{layer + 1}: {pct.toFixed(1)}%
      </span>
    {/each}
  </div>

  <!-- Zone statistics (when in zones mode) -->
  {#if mode === 'zones'}
    <div class="zone-stats">
      {#each Object.entries(V8_ZONES) as [key, zone]}
        {@const zonePct = percentages.slice(zone.layers[0], zone.layers[1]).reduce((a, b) => a + b, 0)}
        <div class="zone-stat">
          <div class="zone-stat-header">
            <span class="zone-stat-icon" style="color: {zone.color}">{zone.icon}</span>
            <span class="zone-stat-name">{zone.name.replace(' Zone', '')}</span>
          </div>
          <div class="zone-stat-bar">
            <div class="fill" style="width: {zonePct}%; background: {zone.color}"></div>
          </div>
          <span class="zone-stat-pct" style="color: {zone.color}">{zonePct.toFixed(1)}%</span>
        </div>
      {/each}
    </div>
  {:else}
    <!-- Group percentages (gradient mode) -->
    <div class="group-stats">
      {#each [[0, 10, '1-10'], [10, 20, '11-20'], [20, 30, '21-30'], [30, 40, '31-40'], [40, 50, '41-50'], [50, 60, '51-60'], [60, 70, '61-70'], [70, 80, '71-80']] as [start, end, label]}
        {@const groupPct = percentages.slice(start, end).reduce((a, b) => a + b, 0)}
        <div class="group">
          <span class="group-label">{label}</span>
          <div class="group-bar">
            <div class="fill" style="width: {groupPct}%; background: {getCellColorGradient(groupPct / 10)}"></div>
          </div>
          <span class="group-pct">{groupPct.toFixed(1)}%</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .layer-heatmap {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .header-controls {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .title {
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .delta {
    font-size: 11px;
    color: #4a9;
    font-family: monospace;
  }

  .mode-toggle {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
    padding: 2px 8px;
    border-radius: 3px;
    font-size: 9px;
    cursor: pointer;
    text-transform: uppercase;
  }

  .mode-toggle:hover {
    background: #252532;
    color: #fff;
  }

  .gaba-gate {
    font-size: 10px;
    color: #4169E1;
    background: rgba(65, 105, 225, 0.2);
    padding: 3px 8px;
    border-radius: 3px;
    border: 1px solid #4169E1;
    animation: gaba-pulse 2s infinite;
    font-weight: bold;
  }

  @keyframes gaba-pulse {
    0%, 100% { opacity: 1; box-shadow: 0 0 5px rgba(65, 105, 225, 0.5); }
    50% { opacity: 0.7; box-shadow: 0 0 10px rgba(65, 105, 225, 0.8); }
  }

  .grid-container {
    display: flex;
    gap: 8px;
    margin-bottom: 8px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    grid-template-rows: repeat(8, 1fr);
    gap: 2px;
    flex: 1;
  }

  .cell {
    position: relative;
    border-radius: 2px;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: help;
    transition: transform 0.1s, border-color 0.3s;
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .zone-mode .cell.zone-boundary {
    border-width: 2px;
    border-style: solid;
  }

  .cell:hover {
    transform: scale(1.2);
    z-index: 1;
    box-shadow: 0 0 8px rgba(255, 255, 255, 0.5);
  }

  .layer-num {
    font-size: 7px;
    color: rgba(255, 255, 255, 0.3);
    display: none;
  }

  .cell:hover .layer-num {
    display: block;
    color: rgba(255, 255, 255, 0.8);
  }

  .row-labels {
    display: flex;
    flex-direction: column;
    justify-content: space-around;
    font-size: 9px;
    color: #666;
    padding: 2px 0;
  }

  .zone-marker {
    font-weight: bold;
    font-size: 9px;
    text-align: center;
    padding: 2px 3px;
    background: rgba(0, 0, 0, 0.3);
    border-radius: 2px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  /* Zone sizes proportional to layer count (80 total layers) */
  .zone-marker.glu-zone { flex: 10; } /* 10 layers: 0-9 */
  .zone-marker.gaba-zone { flex: 10; } /* 10 layers: 10-19 */
  .zone-marker.ne-zone { flex: 15; } /* 15 layers: 20-34 */
  .zone-marker.ach-zone { flex: 15; } /* 15 layers: 35-49 */
  .zone-marker.serotonin-zone { flex: 15; } /* 15 layers: 50-64 */
  .zone-marker.da-zone { flex: 15; } /* 15 layers: 65-79 */

  .zone-labels {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 8px;
    padding: 8px;
    background: rgba(0, 0, 0, 0.3);
    border-radius: 4px;
  }

  .zone-label {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 9px;
    font-weight: bold;
  }

  .zone-icon {
    font-size: 11px;
  }

  .zone-name {
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .zone-range {
    font-size: 8px;
    opacity: 0.7;
    font-family: monospace;
  }

  .sparkline {
    font-family: monospace;
    font-size: 10px;
    letter-spacing: 1px;
    line-height: 1;
    margin-bottom: 12px;
    overflow: hidden;
    white-space: nowrap;
  }

  .spark-char {
    display: inline-block;
    width: 4px;
    text-align: center;
  }

  .top-layers {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 12px;
  }

  .top-layers .label {
    font-size: 10px;
    color: #666;
    align-self: center;
  }

  .top-layer {
    font-size: 9px;
    padding: 2px 6px;
    border-radius: 3px;
    color: #fff;
    font-family: monospace;
  }

  .group-stats {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 8px;
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .group-label {
    font-size: 9px;
    color: #666;
  }

  .group-bar {
    height: 6px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 3px;
    overflow: hidden;
  }

  .fill {
    height: 100%;
    border-radius: 3px;
    transition: width 0.3s;
  }

  .group-pct {
    font-size: 10px;
    color: #4a9;
    font-family: monospace;
  }

  .zone-stats {
    display: grid;
    grid-template-columns: 1fr;
    gap: 6px;
  }

  .zone-stat {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 8px;
    align-items: center;
    padding: 4px;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 3px;
  }

  .zone-stat-header {
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 120px;
  }

  .zone-stat-icon {
    font-size: 12px;
  }

  .zone-stat-name {
    font-size: 9px;
    font-weight: bold;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .zone-stat-bar {
    height: 8px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 4px;
    overflow: hidden;
  }

  .zone-stat-pct {
    font-size: 11px;
    font-family: monospace;
    font-weight: bold;
    min-width: 45px;
    text-align: right;
  }
</style>
