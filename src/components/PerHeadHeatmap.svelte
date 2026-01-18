<script>
  /**
   * PerHeadHeatmap - 64 attention heads × 80 layers visualization
   *
   * Shows individual head activation patterns across all layers
   * Useful for detailed analysis of attention behavior
   */

  import { layerDistribution } from '../lib/stores.js';
  import { getZoneForLayer, V8_ZONES } from '../lib/neurotransmitters.js';

  export let width = 800;
  export let height = 400;
  export let filterZone = null; // null or zone key (glu, gaba, ach, ne, da)

  // Mock head data - in production this should come from backend
  $: headData = generateHeadData($layerDistribution?.percentages);
  $: filteredLayers = filterZone ? getLayersForZone(filterZone) : [...Array(80).keys()];

  function generateHeadData(percentages) {
    if (!percentages) return [];

    // Generate per-head data based on layer percentages
    // In real implementation, this would come from actual attention head values
    const data = [];
    for (let layer = 0; layer < 80; layer++) {
      const layerPct = percentages[layer] || 0;
      const heads = [];
      for (let head = 0; head < 64; head++) {
        // Distribute activation across heads with some variation
        const variation = Math.random() * 0.5 + 0.75; // 0.75-1.25 multiplier
        const headValue = (layerPct / 100) * variation;
        heads.push(Math.min(1, headValue));
      }
      data.push(heads);
    }
    return data;
  }

  function getLayersForZone(zoneKey) {
    const zone = V8_ZONES[zoneKey];
    if (!zone) return [...Array(80).keys()];
    return [...Array(zone.layers[1] - zone.layers[0]).keys()].map(i => i + zone.layers[0]);
  }

  function getHeadColor(value, layer) {
    const zone = getZoneForLayer(layer);
    const zoneInfo = V8_ZONES[zone];
    const baseColor = zoneInfo.color;

    // Parse hex color
    const r = parseInt(baseColor.slice(1, 3), 16);
    const g = parseInt(baseColor.slice(3, 5), 16);
    const b = parseInt(baseColor.slice(5, 7), 16);

    // Apply intensity
    const intensity = Math.min(1, value);
    const finalR = Math.round(r * intensity);
    const finalG = Math.round(g * intensity);
    const finalB = Math.round(b * intensity);

    return `rgb(${finalR}, ${finalG}, ${finalB})`;
  }

  function clearFilter() {
    filterZone = null;
  }
</script>

<div class="per-head-heatmap" style="width: {width}px;">
  <div class="header">
    <div class="title-section">
      <span class="title">Per-Head Activation (80 layers × 64 heads)</span>
      {#if filterZone}
        <span class="filter-badge" style="border-color: {V8_ZONES[filterZone].color}; color: {V8_ZONES[filterZone].color}">
          {V8_ZONES[filterZone].icon} {V8_ZONES[filterZone].name}
          <button class="clear-filter" on:click={clearFilter}>×</button>
        </span>
      {/if}
    </div>

    <div class="zone-filters">
      {#each Object.entries(V8_ZONES) as [key, zone]}
        <button
          class="zone-filter"
          class:active={filterZone === key}
          style="border-color: {zone.color}; color: {filterZone === key ? zone.color : '#666'}"
          on:click={() => filterZone = filterZone === key ? null : key}
        >
          {zone.icon}
        </button>
      {/each}
    </div>
  </div>

  <div class="heatmap-container" style="height: {height}px;">
    <div class="y-axis">
      <div class="axis-label">Layers</div>
      <div class="layer-labels">
        {#each filteredLayers.filter((_, i) => i % 10 === 0) as layer}
          <div class="layer-tick">{layer + 1}</div>
        {/each}
      </div>
    </div>

    <div class="heatmap-grid">
      {#each filteredLayers as layer}
        <div class="layer-row">
          {#each headData[layer] || [] as headValue, headIdx}
            <div
              class="head-cell"
              style="background: {getHeadColor(headValue, layer)}"
              title="L{layer + 1} H{headIdx + 1}: {(headValue * 100).toFixed(2)}%"
            />
          {/each}
        </div>
      {/each}
    </div>

    <div class="x-axis">
      <div class="axis-label">Attention Heads (64)</div>
      <div class="head-labels">
        {#each [0, 15, 31, 47, 63] as head}
          <div class="head-tick">{head + 1}</div>
        {/each}
      </div>
    </div>
  </div>

  <div class="legend">
    <span class="legend-label">Activation:</span>
    <div class="gradient-bar">
      <div class="gradient-fill"></div>
    </div>
    <div class="gradient-labels">
      <span>0%</span>
      <span>50%</span>
      <span>100%</span>
    </div>
  </div>
</div>

<style>
  .per-head-heatmap {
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

  .title-section {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .title {
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .filter-badge {
    font-size: 10px;
    padding: 3px 8px;
    border-radius: 3px;
    border: 1px solid;
    display: flex;
    align-items: center;
    gap: 4px;
    font-weight: bold;
  }

  .clear-filter {
    background: none;
    border: none;
    color: inherit;
    cursor: pointer;
    font-size: 14px;
    padding: 0 2px;
    opacity: 0.7;
  }

  .clear-filter:hover {
    opacity: 1;
  }

  .zone-filters {
    display: flex;
    gap: 6px;
  }

  .zone-filter {
    background: #1a1a24;
    border: 1px solid;
    padding: 4px 8px;
    border-radius: 3px;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .zone-filter:hover {
    background: #252532;
  }

  .zone-filter.active {
    background: rgba(255, 255, 255, 0.1);
  }

  .heatmap-container {
    display: flex;
    gap: 8px;
    overflow-y: auto;
    margin-bottom: 12px;
  }

  .y-axis {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 50px;
  }

  .axis-label {
    font-size: 9px;
    color: #666;
    text-transform: uppercase;
    writing-mode: vertical-rl;
    text-align: center;
    flex-shrink: 0;
  }

  .layer-labels {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    flex: 1;
  }

  .layer-tick {
    font-size: 9px;
    color: #666;
    font-family: monospace;
    text-align: right;
    padding-right: 4px;
  }

  .heatmap-grid {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 1px;
    overflow-x: auto;
  }

  .layer-row {
    display: flex;
    gap: 1px;
    height: 4px;
    min-height: 4px;
  }

  .head-cell {
    flex: 1;
    min-width: 3px;
    cursor: help;
    transition: transform 0.1s;
    border-radius: 1px;
  }

  .head-cell:hover {
    transform: scaleY(2);
    z-index: 10;
    box-shadow: 0 0 4px rgba(255, 255, 255, 0.5);
  }

  .x-axis {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .head-labels {
    display: flex;
    justify-content: space-between;
    padding: 0 50px 0 0;
  }

  .head-tick {
    font-size: 9px;
    color: #666;
    font-family: monospace;
  }

  .legend {
    display: flex;
    align-items: center;
    gap: 10px;
    padding-top: 10px;
    border-top: 1px solid #1a1a24;
  }

  .legend-label {
    font-size: 10px;
    color: #888;
  }

  .gradient-bar {
    flex: 1;
    height: 12px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 6px;
    overflow: hidden;
  }

  .gradient-fill {
    height: 100%;
    background: linear-gradient(to right, #000, #32CD32, #FFD700, #DC143C);
  }

  .gradient-labels {
    display: flex;
    gap: 20px;
    font-size: 9px;
    color: #666;
    font-family: monospace;
  }
</style>
