<script>
  /**
   * LayerHeatmap - 80-layer visualization
   *
   * Displays layer distribution as a heatmap grid
   * Shows the characteristic late-layer concentration pattern
   */

  import { layerDistribution } from '../lib/stores.js';

  export let width = 400;
  export let height = 120;
  export let showSparkline = true;

  $: percentages = $layerDistribution?.percentages || new Array(80).fill(0);
  $: top10 = $layerDistribution?.top_10_layers || [];
  $: totalDelta = $layerDistribution?.totalDelta || 0;

  function getCellColor(pct) {
    // Scale from dark to bright (green/teal theme)
    const intensity = Math.min(1, pct / 3); // Normalize (max ~3% per layer)
    const r = Math.round(10 + intensity * 50);
    const g = Math.round(10 + intensity * 180);
    const b = Math.round(15 + intensity * 150);
    return `rgb(${r}, ${g}, ${b})`;
  }

  function getSparklineChar(pct) {
    const chars = ['_', '.', '-', '=', '+', '*', '#', '@'];
    const idx = Math.min(7, Math.floor(pct / 0.4));
    return chars[idx];
  }
</script>

<div class="layer-heatmap" style="width: {width}px;">
  <div class="header">
    <span class="title">Layer Distribution (80 layers)</span>
    <span class="delta">delta = {totalDelta.toFixed(6)}</span>
  </div>

  <!-- Main 8x10 grid -->
  <div class="grid-container">
    <div class="grid" style="height: {height}px;">
      {#each percentages as pct, idx}
        <div
          class="cell"
          style="background: {getCellColor(pct)}"
          title="L{idx + 1}: {pct.toFixed(2)}%"
        >
          <span class="layer-num">{idx + 1}</span>
        </div>
      {/each}
    </div>

    <!-- Row labels -->
    <div class="row-labels">
      {#each [1, 11, 21, 31, 41, 51, 61, 71] as start, idx}
        <div class="row-label">{start}-{start + 9}</div>
      {/each}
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

  <!-- Group percentages -->
  <div class="group-stats">
    {#each [[0, 10, '1-10'], [10, 20, '11-20'], [20, 30, '21-30'], [30, 40, '31-40'], [40, 50, '41-50'], [50, 60, '51-60'], [60, 70, '61-70'], [70, 80, '71-80']] as [start, end, label]}
      {@const groupPct = percentages.slice(start, end).reduce((a, b) => a + b, 0)}
      <div class="group">
        <span class="group-label">{label}</span>
        <div class="group-bar">
          <div class="fill" style="width: {groupPct}%; background: {getCellColor(groupPct / 10)}"></div>
        </div>
        <span class="group-pct">{groupPct.toFixed(1)}%</span>
      </div>
    {/each}
  </div>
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
    transition: transform 0.1s;
  }

  .cell:hover {
    transform: scale(1.2);
    z-index: 1;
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
</style>
