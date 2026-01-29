<script>
  /**
   * VectorDetail.svelte
   *
   * Detailed visualization of individual vectors with:
   * - Bar chart where each bar represents one dimension
   * - Color coding: positive values (green), negative values (red/purple)
   * - Hover tooltips showing dimension index, value, and percentile
   * - Statistics panel (min, max, mean, std, L2 norm, sparsity)
   * - Value distribution histogram
   * - Optional side-by-side comparison of two vectors
   * - Click to select dimension and highlight connections
   */

  import { createEventDispatcher } from 'svelte';

  // Props
  export let values = [];
  export let name = 'Vector';
  export let compareValues = null;
  export let compareName = '';
  export let highlightIndices = [];

  const dispatch = createEventDispatcher();

  // Colors matching app theme
  const COLORS = {
    background: '#08080c',
    panel: '#0d0d12',
    border: '#1a1a24',
    accent: '#4a9999',
    positive: '#44ff88',
    negative: '#aa44aa',
    highlight: '#ffcc44',
    text: '#ccc',
    textMuted: '#888',
    textDim: '#666'
  };

  // State
  let hoveredIndex = null;
  let selectedIndex = null;
  let tooltipPosition = { x: 0, y: 0 };
  let showHistogram = true;
  let showComparison = true;

  // Histogram bins
  const HISTOGRAM_BINS = 20;

  // Compute statistics for a vector
  function computeStats(vals) {
    if (!vals || vals.length === 0) {
      return { min: 0, max: 0, mean: 0, std: 0, l2Norm: 0, sparsity: 0 };
    }

    const n = vals.length;
    let min = Infinity;
    let max = -Infinity;
    let sum = 0;
    let sumSq = 0;
    let nearZeroCount = 0;
    const nearZeroThreshold = 0.01;

    for (const v of vals) {
      if (v < min) min = v;
      if (v > max) max = v;
      sum += v;
      sumSq += v * v;
      if (Math.abs(v) < nearZeroThreshold) nearZeroCount++;
    }

    const mean = sum / n;
    const variance = (sumSq / n) - (mean * mean);
    const std = Math.sqrt(Math.max(0, variance));
    const l2Norm = Math.sqrt(sumSq);
    const sparsity = (nearZeroCount / n) * 100;

    return { min, max, mean, std, l2Norm, sparsity };
  }

  // Compute percentile rank for a value within the vector
  function computePercentile(val, vals) {
    if (!vals || vals.length === 0) return 0;
    const sorted = [...vals].sort((a, b) => a - b);
    const rank = sorted.filter(v => v < val).length;
    return (rank / vals.length) * 100;
  }

  // Compute histogram bins
  function computeHistogram(vals, numBins = HISTOGRAM_BINS) {
    if (!vals || vals.length === 0) return [];

    const min = Math.min(...vals);
    const max = Math.max(...vals);
    const range = max - min || 1;
    const binWidth = range / numBins;

    const bins = new Array(numBins).fill(0).map((_, i) => ({
      start: min + i * binWidth,
      end: min + (i + 1) * binWidth,
      count: 0
    }));

    for (const v of vals) {
      let binIndex = Math.floor((v - min) / binWidth);
      if (binIndex >= numBins) binIndex = numBins - 1;
      if (binIndex < 0) binIndex = 0;
      bins[binIndex].count++;
    }

    return bins;
  }

  // Reactive stats
  $: stats = computeStats(values);
  $: compareStats = compareValues ? computeStats(compareValues) : null;
  $: histogram = computeHistogram(values);
  $: compareHistogram = compareValues ? computeHistogram(compareValues) : null;
  $: maxHistCount = Math.max(...histogram.map(b => b.count), 1);
  $: compareMaxHistCount = compareHistogram ? Math.max(...compareHistogram.map(b => b.count), 1) : 1;

  // Compute bar dimensions
  $: barWidth = values.length > 0 ? Math.max(2, Math.min(12, 600 / values.length)) : 4;
  $: maxAbsValue = Math.max(Math.abs(stats.min), Math.abs(stats.max), 0.001);
  $: compareMaxAbsValue = compareStats ? Math.max(Math.abs(compareStats.min), Math.abs(compareStats.max), 0.001) : 1;
  $: normalizedMaxAbs = compareValues ? Math.max(maxAbsValue, compareMaxAbsValue) : maxAbsValue;

  // Get bar color based on value
  function getBarColor(value, isHighlighted = false) {
    if (isHighlighted) return COLORS.highlight;
    return value >= 0 ? COLORS.positive : COLORS.negative;
  }

  // Get bar opacity based on magnitude
  function getBarOpacity(value, maxVal) {
    const magnitude = Math.abs(value) / maxVal;
    return 0.4 + magnitude * 0.6;
  }

  // Handle mouse events
  function handleBarMouseEnter(event, index) {
    hoveredIndex = index;
    const rect = event.target.getBoundingClientRect();
    const containerRect = event.target.closest('.bar-chart-container')?.getBoundingClientRect();
    if (containerRect) {
      tooltipPosition = {
        x: rect.left - containerRect.left + rect.width / 2,
        y: rect.top - containerRect.top - 10
      };
    }
  }

  function handleBarMouseLeave() {
    hoveredIndex = null;
  }

  function handleBarClick(index) {
    selectedIndex = selectedIndex === index ? null : index;
    dispatch('selectDimension', { index, value: values[index] });
  }

  // Format numbers for display
  function formatValue(val, precision = 4) {
    if (Math.abs(val) < 0.0001) return val.toExponential(2);
    return val.toFixed(precision);
  }

  function formatPercent(val) {
    return val.toFixed(1) + '%';
  }
</script>

<div class="vector-detail">
  <!-- Header -->
  <div class="header">
    <div class="title-section">
      <h3 class="title">{name}</h3>
      <span class="dim-count">{values.length} dimensions</span>
    </div>
    <div class="controls">
      <button
        class="control-btn"
        class:active={showHistogram}
        on:click={() => showHistogram = !showHistogram}
      >
        Histogram
      </button>
      {#if compareValues}
        <button
          class="control-btn"
          class:active={showComparison}
          on:click={() => showComparison = !showComparison}
        >
          Compare
        </button>
      {/if}
    </div>
  </div>

  <!-- Statistics Panel -->
  <div class="stats-panel">
    <div class="stats-section">
      <h4>Statistics</h4>
      <div class="stats-grid">
        <div class="stat-item">
          <span class="stat-label">Min</span>
          <span class="stat-value negative">{formatValue(stats.min)}</span>
        </div>
        <div class="stat-item">
          <span class="stat-label">Max</span>
          <span class="stat-value positive">{formatValue(stats.max)}</span>
        </div>
        <div class="stat-item">
          <span class="stat-label">Mean</span>
          <span class="stat-value">{formatValue(stats.mean)}</span>
        </div>
        <div class="stat-item">
          <span class="stat-label">Std</span>
          <span class="stat-value">{formatValue(stats.std)}</span>
        </div>
        <div class="stat-item">
          <span class="stat-label">L2 Norm</span>
          <span class="stat-value accent">{formatValue(stats.l2Norm)}</span>
        </div>
        <div class="stat-item">
          <span class="stat-label">Sparsity</span>
          <span class="stat-value muted">{formatPercent(stats.sparsity)}</span>
        </div>
      </div>
    </div>

    {#if compareValues && compareStats && showComparison}
      <div class="stats-section compare">
        <h4>{compareName || 'Comparison'}</h4>
        <div class="stats-grid">
          <div class="stat-item">
            <span class="stat-label">Min</span>
            <span class="stat-value negative">{formatValue(compareStats.min)}</span>
          </div>
          <div class="stat-item">
            <span class="stat-label">Max</span>
            <span class="stat-value positive">{formatValue(compareStats.max)}</span>
          </div>
          <div class="stat-item">
            <span class="stat-label">Mean</span>
            <span class="stat-value">{formatValue(compareStats.mean)}</span>
          </div>
          <div class="stat-item">
            <span class="stat-label">Std</span>
            <span class="stat-value">{formatValue(compareStats.std)}</span>
          </div>
          <div class="stat-item">
            <span class="stat-label">L2 Norm</span>
            <span class="stat-value accent">{formatValue(compareStats.l2Norm)}</span>
          </div>
          <div class="stat-item">
            <span class="stat-label">Sparsity</span>
            <span class="stat-value muted">{formatPercent(compareStats.sparsity)}</span>
          </div>
        </div>
      </div>
    {/if}
  </div>

  <!-- Bar Chart Visualization -->
  <div class="bar-chart-section">
    <h4>Dimension Values</h4>
    <div class="bar-chart-wrapper">
      <div class="bar-chart-container">
        <!-- Zero line -->
        <div class="zero-line"></div>

        <!-- Primary vector bars -->
        <div class="bar-chart primary">
          {#each values as val, i}
            {@const isHighlighted = highlightIndices.includes(i) || selectedIndex === i}
            {@const isHovered = hoveredIndex === i}
            {@const barHeight = Math.abs(val) / normalizedMaxAbs * 100}
            {@const barColor = getBarColor(val, isHighlighted)}
            {@const barOpacity = getBarOpacity(val, normalizedMaxAbs)}
            <div
              class="bar-wrapper"
              style="width: {barWidth}px"
              role="button"
              tabindex="0"
              on:mouseenter={(e) => handleBarMouseEnter(e, i)}
              on:mouseleave={handleBarMouseLeave}
              on:click={() => handleBarClick(i)}
              on:keydown={(e) => e.key === 'Enter' && handleBarClick(i)}
            >
              <div
                class="bar"
                class:positive={val >= 0}
                class:negative={val < 0}
                class:highlighted={isHighlighted}
                class:hovered={isHovered}
                style="
                  height: {barHeight}%;
                  background-color: {barColor};
                  opacity: {barOpacity};
                "
              ></div>
            </div>
          {/each}
        </div>

        <!-- Comparison vector bars (if provided) -->
        {#if compareValues && showComparison}
          <div class="bar-chart compare-overlay">
            {#each compareValues as val, i}
              {@const barHeight = Math.abs(val) / normalizedMaxAbs * 100}
              <div
                class="bar-wrapper"
                style="width: {barWidth}px"
              >
                <div
                  class="bar compare-bar"
                  class:positive={val >= 0}
                  class:negative={val < 0}
                  style="
                    height: {barHeight}%;
                    border-color: {val >= 0 ? COLORS.positive : COLORS.negative};
                  "
                ></div>
              </div>
            {/each}
          </div>
        {/if}

        <!-- Tooltip -->
        {#if hoveredIndex !== null}
          <div
            class="tooltip"
            style="left: {tooltipPosition.x}px; top: {tooltipPosition.y}px"
          >
            <div class="tooltip-header">Dimension {hoveredIndex}</div>
            <div class="tooltip-row">
              <span class="tooltip-label">Value:</span>
              <span class="tooltip-value" class:positive={values[hoveredIndex] >= 0} class:negative={values[hoveredIndex] < 0}>
                {formatValue(values[hoveredIndex], 6)}
              </span>
            </div>
            <div class="tooltip-row">
              <span class="tooltip-label">Percentile:</span>
              <span class="tooltip-value">{formatPercent(computePercentile(values[hoveredIndex], values))}</span>
            </div>
            {#if compareValues && compareValues[hoveredIndex] !== undefined}
              <div class="tooltip-row compare">
                <span class="tooltip-label">{compareName || 'Compare'}:</span>
                <span class="tooltip-value">{formatValue(compareValues[hoveredIndex], 6)}</span>
              </div>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Axis labels -->
      <div class="axis-labels">
        <span class="axis-label">0</span>
        <span class="axis-label">{Math.floor(values.length / 2)}</span>
        <span class="axis-label">{values.length - 1}</span>
      </div>
    </div>
  </div>

  <!-- Histogram -->
  {#if showHistogram}
    <div class="histogram-section">
      <h4>Value Distribution</h4>
      <div class="histogram-wrapper">
        <!-- Primary histogram -->
        <div class="histogram">
          <div class="histogram-bars">
            {#each histogram as bin, i}
              {@const barHeight = (bin.count / maxHistCount) * 100}
              {@const midValue = (bin.start + bin.end) / 2}
              {@const barColor = midValue >= 0 ? COLORS.positive : COLORS.negative}
              <div
                class="histogram-bar"
                style="
                  height: {barHeight}%;
                  background-color: {barColor};
                  opacity: 0.7;
                "
                title="{bin.count} values in [{formatValue(bin.start, 2)}, {formatValue(bin.end, 2)})"
              ></div>
            {/each}
          </div>
          <div class="histogram-axis">
            <span>{formatValue(stats.min, 2)}</span>
            <span>0</span>
            <span>{formatValue(stats.max, 2)}</span>
          </div>
          <div class="histogram-label">{name}</div>
        </div>

        <!-- Comparison histogram -->
        {#if compareValues && compareHistogram && showComparison}
          <div class="histogram compare">
            <div class="histogram-bars">
              {#each compareHistogram as bin, i}
                {@const barHeight = (bin.count / compareMaxHistCount) * 100}
                {@const midValue = (bin.start + bin.end) / 2}
                {@const barColor = midValue >= 0 ? COLORS.positive : COLORS.negative}
                <div
                  class="histogram-bar"
                  style="
                    height: {barHeight}%;
                    background-color: {barColor};
                    opacity: 0.5;
                    border: 1px solid {barColor};
                    background: transparent;
                  "
                  title="{bin.count} values in [{formatValue(bin.start, 2)}, {formatValue(bin.end, 2)})"
                ></div>
              {/each}
            </div>
            <div class="histogram-axis">
              <span>{formatValue(compareStats.min, 2)}</span>
              <span>0</span>
              <span>{formatValue(compareStats.max, 2)}</span>
            </div>
            <div class="histogram-label">{compareName || 'Comparison'}</div>
          </div>
        {/if}
      </div>
    </div>
  {/if}

  <!-- Selected dimension info -->
  {#if selectedIndex !== null}
    <div class="selected-info">
      <div class="selected-header">
        <span class="selected-title">Selected: Dimension {selectedIndex}</span>
        <button class="close-btn" on:click={() => selectedIndex = null}>x</button>
      </div>
      <div class="selected-details">
        <div class="detail-row">
          <span class="detail-label">Value:</span>
          <span class="detail-value" class:positive={values[selectedIndex] >= 0} class:negative={values[selectedIndex] < 0}>
            {formatValue(values[selectedIndex], 8)}
          </span>
        </div>
        <div class="detail-row">
          <span class="detail-label">Percentile:</span>
          <span class="detail-value">{formatPercent(computePercentile(values[selectedIndex], values))}</span>
        </div>
        <div class="detail-row">
          <span class="detail-label">Deviation from mean:</span>
          <span class="detail-value">
            {formatValue(values[selectedIndex] - stats.mean)} ({formatValue((values[selectedIndex] - stats.mean) / (stats.std || 1))} sigma)
          </span>
        </div>
        {#if compareValues && compareValues[selectedIndex] !== undefined}
          <div class="detail-row compare">
            <span class="detail-label">{compareName || 'Compare'} value:</span>
            <span class="detail-value">{formatValue(compareValues[selectedIndex], 8)}</span>
          </div>
          <div class="detail-row compare">
            <span class="detail-label">Difference:</span>
            <span class="detail-value">{formatValue(values[selectedIndex] - compareValues[selectedIndex], 8)}</span>
          </div>
        {/if}
      </div>
    </div>
  {/if}

  <!-- Legend -->
  <div class="legend">
    <div class="legend-item">
      <span class="legend-swatch positive"></span>
      <span class="legend-label">Positive values</span>
    </div>
    <div class="legend-item">
      <span class="legend-swatch negative"></span>
      <span class="legend-label">Negative values</span>
    </div>
    {#if highlightIndices.length > 0}
      <div class="legend-item">
        <span class="legend-swatch highlight"></span>
        <span class="legend-label">Highlighted</span>
      </div>
    {/if}
    {#if compareValues}
      <div class="legend-item">
        <span class="legend-swatch compare"></span>
        <span class="legend-label">{compareName || 'Comparison'} (outline)</span>
      </div>
    {/if}
  </div>
</div>

<style>
  .vector-detail {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    color: #ccc;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  }

  /* Header */
  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
    padding-bottom: 12px;
    border-bottom: 1px solid #1a1a24;
  }

  .title-section {
    display: flex;
    align-items: baseline;
    gap: 12px;
  }

  .title {
    margin: 0;
    font-size: 16px;
    font-weight: bold;
    color: #fff;
  }

  .dim-count {
    font-size: 11px;
    color: #666;
    font-family: monospace;
  }

  .controls {
    display: flex;
    gap: 8px;
  }

  .control-btn {
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 4px;
    padding: 4px 10px;
    color: #888;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.2s;
    text-transform: uppercase;
  }

  .control-btn:hover {
    background: #252530;
    color: #ccc;
  }

  .control-btn.active {
    background: rgba(74, 153, 153, 0.15);
    border-color: #4a9999;
    color: #4a9999;
  }

  /* Statistics Panel */
  .stats-panel {
    display: flex;
    gap: 16px;
    margin-bottom: 20px;
    flex-wrap: wrap;
  }

  .stats-section {
    flex: 1;
    min-width: 250px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 12px;
  }

  .stats-section.compare {
    border-color: rgba(74, 153, 153, 0.3);
  }

  .stats-section h4 {
    margin: 0 0 10px 0;
    font-size: 11px;
    text-transform: uppercase;
    color: #888;
    letter-spacing: 0.5px;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }

  .stat-item {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px 8px;
    background: #0d0d12;
    border-radius: 4px;
  }

  .stat-label {
    font-size: 9px;
    color: #666;
    text-transform: uppercase;
  }

  .stat-value {
    font-size: 13px;
    font-weight: bold;
    font-family: monospace;
    color: #ccc;
  }

  .stat-value.positive {
    color: #44ff88;
  }

  .stat-value.negative {
    color: #aa44aa;
  }

  .stat-value.accent {
    color: #4a9999;
  }

  .stat-value.muted {
    color: #888;
  }

  /* Bar Chart */
  .bar-chart-section {
    margin-bottom: 20px;
  }

  .bar-chart-section h4 {
    margin: 0 0 10px 0;
    font-size: 11px;
    text-transform: uppercase;
    color: #888;
    letter-spacing: 0.5px;
  }

  .bar-chart-wrapper {
    background: rgba(0, 0, 0, 0.3);
    border-radius: 6px;
    padding: 12px;
  }

  .bar-chart-container {
    position: relative;
    height: 160px;
    display: flex;
    align-items: center;
  }

  .zero-line {
    position: absolute;
    left: 0;
    right: 0;
    top: 50%;
    height: 1px;
    background: rgba(255, 255, 255, 0.2);
    z-index: 1;
  }

  .bar-chart {
    display: flex;
    align-items: center;
    height: 100%;
    gap: 1px;
    overflow-x: auto;
    padding: 0 4px;
  }

  .bar-chart.compare-overlay {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    bottom: 0;
    pointer-events: none;
    padding: 0 4px;
  }

  .bar-wrapper {
    height: 100%;
    display: flex;
    align-items: center;
    cursor: pointer;
    flex-shrink: 0;
  }

  .bar {
    width: 100%;
    border-radius: 1px;
    transition: opacity 0.15s, transform 0.15s;
    min-height: 1px;
  }

  .bar.positive {
    align-self: flex-end;
    margin-bottom: 50%;
  }

  .bar.negative {
    align-self: flex-start;
    margin-top: 50%;
  }

  .bar.highlighted {
    box-shadow: 0 0 6px rgba(255, 204, 68, 0.6);
  }

  .bar.hovered {
    transform: scaleX(1.5);
    z-index: 10;
  }

  .bar.compare-bar {
    background: transparent !important;
    border: 1px solid;
    opacity: 0.6;
  }

  .axis-labels {
    display: flex;
    justify-content: space-between;
    margin-top: 8px;
    padding: 0 4px;
  }

  .axis-label {
    font-size: 9px;
    color: #666;
    font-family: monospace;
  }

  /* Tooltip */
  .tooltip {
    position: absolute;
    background: rgba(13, 13, 18, 0.95);
    border: 1px solid #4a9999;
    border-radius: 6px;
    padding: 8px 12px;
    pointer-events: none;
    z-index: 100;
    transform: translate(-50%, -100%);
    min-width: 140px;
    backdrop-filter: blur(10px);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
  }

  .tooltip-header {
    font-size: 11px;
    font-weight: bold;
    color: #4a9999;
    margin-bottom: 6px;
    padding-bottom: 4px;
    border-bottom: 1px solid #2a2a34;
  }

  .tooltip-row {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 10px;
    margin-bottom: 3px;
  }

  .tooltip-row.compare {
    border-top: 1px solid #2a2a34;
    padding-top: 4px;
    margin-top: 4px;
  }

  .tooltip-label {
    color: #888;
  }

  .tooltip-value {
    color: #ccc;
    font-family: monospace;
    font-weight: bold;
  }

  .tooltip-value.positive {
    color: #44ff88;
  }

  .tooltip-value.negative {
    color: #aa44aa;
  }

  /* Histogram */
  .histogram-section {
    margin-bottom: 20px;
  }

  .histogram-section h4 {
    margin: 0 0 10px 0;
    font-size: 11px;
    text-transform: uppercase;
    color: #888;
    letter-spacing: 0.5px;
  }

  .histogram-wrapper {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
  }

  .histogram {
    flex: 1;
    min-width: 200px;
    background: rgba(0, 0, 0, 0.3);
    border-radius: 6px;
    padding: 12px;
  }

  .histogram.compare {
    border: 1px solid rgba(74, 153, 153, 0.3);
  }

  .histogram-bars {
    display: flex;
    align-items: flex-end;
    height: 80px;
    gap: 2px;
  }

  .histogram-bar {
    flex: 1;
    border-radius: 2px 2px 0 0;
    transition: opacity 0.15s;
    min-height: 2px;
    cursor: help;
  }

  .histogram-bar:hover {
    opacity: 1 !important;
  }

  .histogram-axis {
    display: flex;
    justify-content: space-between;
    margin-top: 6px;
    font-size: 9px;
    color: #666;
    font-family: monospace;
  }

  .histogram-label {
    text-align: center;
    margin-top: 6px;
    font-size: 10px;
    color: #888;
  }

  /* Selected dimension info */
  .selected-info {
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid #4a9999;
    border-radius: 6px;
    padding: 12px;
    margin-bottom: 16px;
  }

  .selected-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 10px;
  }

  .selected-title {
    font-size: 12px;
    font-weight: bold;
    color: #4a9999;
  }

  .close-btn {
    background: none;
    border: none;
    color: #888;
    font-size: 14px;
    cursor: pointer;
    padding: 2px 6px;
    border-radius: 3px;
  }

  .close-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: #ccc;
  }

  .selected-details {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .detail-row {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
  }

  .detail-row.compare {
    border-top: 1px solid rgba(74, 153, 153, 0.3);
    padding-top: 6px;
    margin-top: 4px;
  }

  .detail-label {
    color: #888;
  }

  .detail-value {
    font-family: monospace;
    font-weight: bold;
    color: #ccc;
  }

  .detail-value.positive {
    color: #44ff88;
  }

  .detail-value.negative {
    color: #aa44aa;
  }

  /* Legend */
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    padding-top: 12px;
    border-top: 1px solid #1a1a24;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .legend-swatch {
    width: 12px;
    height: 12px;
    border-radius: 2px;
  }

  .legend-swatch.positive {
    background: #44ff88;
  }

  .legend-swatch.negative {
    background: #aa44aa;
  }

  .legend-swatch.highlight {
    background: #ffcc44;
  }

  .legend-swatch.compare {
    background: transparent;
    border: 2px solid #4a9999;
  }

  .legend-label {
    font-size: 10px;
    color: #888;
  }

  /* Scrollbar styling */
  .bar-chart::-webkit-scrollbar {
    height: 6px;
  }

  .bar-chart::-webkit-scrollbar-track {
    background: rgba(255, 255, 255, 0.05);
    border-radius: 3px;
  }

  .bar-chart::-webkit-scrollbar-thumb {
    background: #4a9999;
    border-radius: 3px;
  }

  .bar-chart::-webkit-scrollbar-thumb:hover {
    background: #5ababa;
  }
</style>
