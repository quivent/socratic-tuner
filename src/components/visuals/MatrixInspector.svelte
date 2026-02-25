<script>
  /**
   * MatrixInspector.svelte
   *
   * A precision visualization component for tensor matrices.
   * Displays a 2D matrix as a heatmap with windowed navigation,
   * hover tooltips with statistics, and zoom controls.
   *
   * Features:
   * - Windowed viewport for large matrices (configurable max rows/cols)
   * - Hover tooltips with cell value, row/col statistics
   * - Click to pin tooltip
   * - Scroll/pan navigation
   * - Zoom controls
   * - Color scale: blue (negative) -> white (zero) -> orange (positive)
   */

  import { createEventDispatcher, onMount, onDestroy } from 'svelte';

  // Props
  export let data = [];                // number[][] - the matrix data
  export let rowLabels = [];           // string[] - optional row labels
  export let colLabels = [];           // string[] - optional column labels
  export let title = 'Matrix';         // string - matrix name
  export let maxRows = 32;             // max visible rows
  export let maxCols = 32;             // max visible cols

  const dispatch = createEventDispatcher();

  // Viewport state
  let viewportRow = 0;    // top row of viewport
  let viewportCol = 0;    // left col of viewport
  let zoomLevel = 1;      // 1 = default, 0.5 = zoomed out (more cells), 2 = zoomed in (fewer cells)

  // Hover/selection state
  let hoveredCell = null;     // { row, col } or null
  let pinnedCell = null;      // { row, col } or null
  let tooltipPosition = { x: 0, y: 0 };

  // Container ref for scroll handling
  let containerRef;
  let gridRef;

  // Computed values
  $: totalRows = data?.length || 0;
  $: totalCols = data?.[0]?.length || 0;
  $: hasData = totalRows > 0 && totalCols > 0;

  // Effective visible rows/cols based on zoom
  $: effectiveMaxRows = Math.min(Math.ceil(maxRows / zoomLevel), totalRows);
  $: effectiveMaxCols = Math.min(Math.ceil(maxCols / zoomLevel), totalCols);

  // Clamp viewport bounds
  $: {
    if (viewportRow > totalRows - effectiveMaxRows) {
      viewportRow = Math.max(0, totalRows - effectiveMaxRows);
    }
    if (viewportCol > totalCols - effectiveMaxCols) {
      viewportCol = Math.max(0, totalCols - effectiveMaxCols);
    }
  }

  // Visible slice of data
  $: visibleRows = data?.slice(viewportRow, viewportRow + effectiveMaxRows) || [];
  $: visibleData = visibleRows.map(row =>
    row?.slice(viewportCol, viewportCol + effectiveMaxCols) || []
  );

  // Global min/max for color scaling
  $: globalStats = computeGlobalStats(data);

  // Row statistics (for visible rows only, computed on demand)
  function getRowStats(rowIndex) {
    const absoluteRow = viewportRow + rowIndex;
    if (!data[absoluteRow]) return { min: 0, max: 0, mean: 0 };

    const row = data[absoluteRow];
    const values = row.filter(v => typeof v === 'number' && !isNaN(v));
    if (values.length === 0) return { min: 0, max: 0, mean: 0 };

    const min = Math.min(...values);
    const max = Math.max(...values);
    const mean = values.reduce((a, b) => a + b, 0) / values.length;
    return { min, max, mean };
  }

  // Column statistics (for visible cols only, computed on demand)
  function getColStats(colIndex) {
    const absoluteCol = viewportCol + colIndex;
    const values = [];

    for (let r = 0; r < totalRows; r++) {
      const val = data[r]?.[absoluteCol];
      if (typeof val === 'number' && !isNaN(val)) {
        values.push(val);
      }
    }

    if (values.length === 0) return { min: 0, max: 0, mean: 0 };

    const min = Math.min(...values);
    const max = Math.max(...values);
    const mean = values.reduce((a, b) => a + b, 0) / values.length;
    return { min, max, mean };
  }

  function computeGlobalStats(matrix) {
    if (!matrix || matrix.length === 0) {
      return { min: -1, max: 1, absMax: 1, hasNegative: true };
    }

    let min = Infinity;
    let max = -Infinity;

    for (const row of matrix) {
      if (!row) continue;
      for (const val of row) {
        if (typeof val === 'number' && !isNaN(val)) {
          if (val < min) min = val;
          if (val > max) max = val;
        }
      }
    }

    if (min === Infinity) min = 0;
    if (max === -Infinity) max = 0;

    const absMax = Math.max(Math.abs(min), Math.abs(max), 0.0001);
    const hasNegative = min < 0;

    return { min, max, absMax, hasNegative };
  }

  /**
   * Get color for a cell value
   * Blue (negative) -> White (zero) -> Orange (positive)
   */
  function getCellColor(value) {
    if (typeof value !== 'number' || isNaN(value)) {
      return 'rgba(128, 128, 128, 0.3)';
    }

    const { absMax } = globalStats;
    const normalized = value / absMax; // Range: -1 to 1

    if (normalized < 0) {
      // Blue for negative: interpolate from white to blue
      const intensity = Math.abs(normalized);
      const r = Math.round(255 * (1 - intensity));
      const g = Math.round(255 * (1 - intensity));
      const b = 255;
      return `rgb(${r}, ${g}, ${b})`;
    } else if (normalized > 0) {
      // Orange/green for positive: interpolate from white to #4a9999 (teal accent) -> to orange
      const intensity = Math.abs(normalized);
      if (intensity < 0.5) {
        // White to teal
        const t = intensity * 2;
        const r = Math.round(255 * (1 - t) + 74 * t);
        const g = Math.round(255 * (1 - t) + 153 * t);
        const b = Math.round(255 * (1 - t) + 153 * t);
        return `rgb(${r}, ${g}, ${b})`;
      } else {
        // Teal to orange
        const t = (intensity - 0.5) * 2;
        const r = Math.round(74 * (1 - t) + 255 * t);
        const g = Math.round(153 * (1 - t) + 140 * t);
        const b = Math.round(153 * (1 - t) + 0 * t);
        return `rgb(${r}, ${g}, ${b})`;
      }
    } else {
      return 'rgb(255, 255, 255)';
    }
  }

  /**
   * Format value for display (scientific notation for small values)
   */
  function formatValue(value, precision = 4) {
    if (typeof value !== 'number' || isNaN(value)) {
      return 'NaN';
    }

    const absVal = Math.abs(value);

    // Use scientific notation for very small or very large values
    if (absVal !== 0 && (absVal < 0.001 || absVal >= 10000)) {
      return value.toExponential(precision);
    }

    return value.toFixed(precision);
  }

  /**
   * Format statistics
   */
  function formatStats(stats) {
    return {
      min: formatValue(stats.min, 3),
      max: formatValue(stats.max, 3),
      mean: formatValue(stats.mean, 3)
    };
  }

  // Event handlers
  function handleCellMouseEnter(rowIndex, colIndex, event) {
    const absoluteRow = viewportRow + rowIndex;
    const absoluteCol = viewportCol + colIndex;
    hoveredCell = { row: absoluteRow, col: absoluteCol };

    const rect = event.target.getBoundingClientRect();
    const containerRect = containerRef?.getBoundingClientRect() || { left: 0, top: 0 };
    tooltipPosition = {
      x: rect.right - containerRect.left + 8,
      y: rect.top - containerRect.top
    };
  }

  function handleCellMouseLeave() {
    if (!pinnedCell) {
      hoveredCell = null;
    }
  }

  function handleCellClick(rowIndex, colIndex) {
    const absoluteRow = viewportRow + rowIndex;
    const absoluteCol = viewportCol + colIndex;

    if (pinnedCell && pinnedCell.row === absoluteRow && pinnedCell.col === absoluteCol) {
      // Unpin if clicking same cell
      pinnedCell = null;
      hoveredCell = null;
    } else {
      pinnedCell = { row: absoluteRow, col: absoluteCol };
      hoveredCell = pinnedCell;
    }

    dispatch('cellSelect', { row: absoluteRow, col: absoluteCol, value: data[absoluteRow]?.[absoluteCol] });
  }

  function handleKeyDown(event) {
    const step = event.shiftKey ? 10 : 1;

    switch (event.key) {
      case 'ArrowUp':
        event.preventDefault();
        viewportRow = Math.max(0, viewportRow - step);
        break;
      case 'ArrowDown':
        event.preventDefault();
        viewportRow = Math.min(totalRows - effectiveMaxRows, viewportRow + step);
        break;
      case 'ArrowLeft':
        event.preventDefault();
        viewportCol = Math.max(0, viewportCol - step);
        break;
      case 'ArrowRight':
        event.preventDefault();
        viewportCol = Math.min(totalCols - effectiveMaxCols, viewportCol + step);
        break;
      case 'Escape':
        pinnedCell = null;
        hoveredCell = null;
        break;
    }
  }

  function handleWheel(event) {
    if (event.ctrlKey || event.metaKey) {
      // Zoom with Ctrl/Cmd + scroll
      event.preventDefault();
      const delta = event.deltaY > 0 ? 0.1 : -0.1;
      zoomLevel = Math.max(0.5, Math.min(2, zoomLevel + delta));
    } else if (event.shiftKey) {
      // Horizontal scroll with Shift + scroll
      event.preventDefault();
      const delta = Math.sign(event.deltaY) * 3;
      viewportCol = Math.max(0, Math.min(totalCols - effectiveMaxCols, viewportCol + delta));
    } else {
      // Vertical scroll
      event.preventDefault();
      const delta = Math.sign(event.deltaY) * 3;
      viewportRow = Math.max(0, Math.min(totalRows - effectiveMaxRows, viewportRow + delta));
    }
  }

  // Zoom controls
  function zoomIn() {
    zoomLevel = Math.min(2, zoomLevel + 0.25);
  }

  function zoomOut() {
    zoomLevel = Math.max(0.5, zoomLevel - 0.25);
  }

  function resetZoom() {
    zoomLevel = 1;
  }

  // Navigation controls
  function goToStart() {
    viewportRow = 0;
    viewportCol = 0;
  }

  function goToEnd() {
    viewportRow = Math.max(0, totalRows - effectiveMaxRows);
    viewportCol = Math.max(0, totalCols - effectiveMaxCols);
  }

  function goToCenter() {
    viewportRow = Math.max(0, Math.floor((totalRows - effectiveMaxRows) / 2));
    viewportCol = Math.max(0, Math.floor((totalCols - effectiveMaxCols) / 2));
  }

  // Get cell size based on zoom
  $: cellSize = Math.max(12, Math.round(20 * zoomLevel));

  // Active cell for tooltip display (pinned takes precedence)
  $: activeCell = pinnedCell || hoveredCell;
  $: activeCellValue = activeCell ? data[activeCell.row]?.[activeCell.col] : null;
  $: activeRowStats = activeCell ? formatStats(getRowStats(activeCell.row - viewportRow)) : null;
  $: activeColStats = activeCell ? formatStats(getColStats(activeCell.col - viewportCol)) : null;

  // Get row/col label for active cell
  $: activeRowLabel = activeCell && rowLabels[activeCell.row] ? rowLabels[activeCell.row] : `Row ${activeCell?.row ?? '-'}`;
  $: activeColLabel = activeCell && colLabels[activeCell.col] ? colLabels[activeCell.col] : `Col ${activeCell?.col ?? '-'}`;

  onMount(() => {
    if (containerRef) {
      containerRef.addEventListener('keydown', handleKeyDown);
      containerRef.focus();
    }
  });

  onDestroy(() => {
    if (containerRef) {
      containerRef.removeEventListener('keydown', handleKeyDown);
    }
  });
</script>

<!-- svelte-ignore a11y-no-noninteractive-tabindex -->
<div
  class="matrix-inspector"
  bind:this={containerRef}
  tabindex="0"
  on:wheel={handleWheel}
>
  <!-- Header -->
  <div class="header">
    <div class="title-section">
      <h3 class="title">{title}</h3>
      <span class="dimensions">{totalRows} x {totalCols}</span>
    </div>

    <div class="controls">
      <!-- Zoom controls -->
      <div class="control-group">
        <button class="control-btn" on:click={zoomOut} title="Zoom out (show more cells)">-</button>
        <span class="zoom-level">{Math.round(zoomLevel * 100)}%</span>
        <button class="control-btn" on:click={zoomIn} title="Zoom in (show fewer cells)">+</button>
        <button class="control-btn" on:click={resetZoom} title="Reset zoom">1:1</button>
      </div>

      <!-- Navigation controls -->
      <div class="control-group">
        <button class="control-btn" on:click={goToStart} title="Go to start">|&lt;</button>
        <button class="control-btn" on:click={goToCenter} title="Go to center">[ ]</button>
        <button class="control-btn" on:click={goToEnd} title="Go to end">&gt;|</button>
      </div>
    </div>
  </div>

  {#if !hasData}
    <div class="empty-state">
      <span class="empty-icon">[ ]</span>
      <span class="empty-text">No matrix data</span>
    </div>
  {:else}
    <div class="content">
      <!-- Matrix grid -->
      <div class="grid-container">
        <!-- Column labels -->
        {#if colLabels.length > 0 || true}
          <div class="col-labels" style="--cell-size: {cellSize}px;">
            <div class="corner-cell"></div>
            {#each visibleData[0] || [] as _, colIdx}
              {@const absoluteCol = viewportCol + colIdx}
              <div
                class="col-label"
                class:highlighted={activeCell && activeCell.col === absoluteCol}
              >
                {colLabels[absoluteCol] || absoluteCol}
              </div>
            {/each}
          </div>
        {/if}

        <div class="grid-with-labels">
          <!-- Row labels -->
          <div class="row-labels" style="--cell-size: {cellSize}px;">
            {#each visibleData as _, rowIdx}
              {@const absoluteRow = viewportRow + rowIdx}
              <div
                class="row-label"
                class:highlighted={activeCell && activeCell.row === absoluteRow}
              >
                {rowLabels[absoluteRow] || absoluteRow}
              </div>
            {/each}
          </div>

          <!-- Grid cells -->
          <div
            class="grid"
            bind:this={gridRef}
            style="--cell-size: {cellSize}px; --cols: {visibleData[0]?.length || 0};"
          >
            {#each visibleData as row, rowIdx}
              {#each row as value, colIdx}
                {@const absoluteRow = viewportRow + rowIdx}
                {@const absoluteCol = viewportCol + colIdx}
                {@const isHovered = hoveredCell && hoveredCell.row === absoluteRow && hoveredCell.col === absoluteCol}
                {@const isPinned = pinnedCell && pinnedCell.row === absoluteRow && pinnedCell.col === absoluteCol}
                <div
                  class="cell"
                  class:hovered={isHovered}
                  class:pinned={isPinned}
                  style="background-color: {getCellColor(value)};"
                  on:mouseenter={(e) => handleCellMouseEnter(rowIdx, colIdx, e)}
                  on:mouseleave={handleCellMouseLeave}
                  on:click={() => handleCellClick(rowIdx, colIdx)}
                  on:keydown={(e) => e.key === 'Enter' && handleCellClick(rowIdx, colIdx)}
                  role="button"
                  tabindex="0"
                  title="{absoluteRow},{absoluteCol}: {formatValue(value)}"
                >
                  {#if cellSize >= 28}
                    <span class="cell-value">{formatValue(value, 2)}</span>
                  {/if}
                </div>
              {/each}
            {/each}
          </div>
        </div>
      </div>

      <!-- Tooltip -->
      {#if activeCell}
        <div
          class="tooltip"
          class:pinned={pinnedCell !== null}
          style="left: {Math.min(tooltipPosition.x, 280)}px; top: {Math.max(0, tooltipPosition.y)}px;"
        >
          <div class="tooltip-header">
            {#if pinnedCell}
              <span class="pin-indicator">Pinned</span>
            {/if}
            <button class="close-btn" on:click={() => { pinnedCell = null; hoveredCell = null; }}>x</button>
          </div>

          <div class="tooltip-section">
            <div class="tooltip-title">Position</div>
            <div class="tooltip-row">
              <span class="label">{activeRowLabel}</span>
              <span class="label">{activeColLabel}</span>
            </div>
            <div class="tooltip-row indices">
              <span>Row: {activeCell.row}</span>
              <span>Col: {activeCell.col}</span>
            </div>
          </div>

          <div class="tooltip-section">
            <div class="tooltip-title">Value</div>
            <div class="value-display">{formatValue(activeCellValue, 8)}</div>
          </div>

          <div class="tooltip-section">
            <div class="tooltip-title">Row Statistics</div>
            <div class="stats-grid">
              <div class="stat">
                <span class="stat-label">Min</span>
                <span class="stat-value">{activeRowStats?.min}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Max</span>
                <span class="stat-value">{activeRowStats?.max}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Mean</span>
                <span class="stat-value">{activeRowStats?.mean}</span>
              </div>
            </div>
          </div>

          <div class="tooltip-section">
            <div class="tooltip-title">Column Statistics</div>
            <div class="stats-grid">
              <div class="stat">
                <span class="stat-label">Min</span>
                <span class="stat-value">{activeColStats?.min}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Max</span>
                <span class="stat-value">{activeColStats?.max}</span>
              </div>
              <div class="stat">
                <span class="stat-label">Mean</span>
                <span class="stat-value">{activeColStats?.mean}</span>
              </div>
            </div>
          </div>
        </div>
      {/if}

      <!-- Scroll indicators -->
      <div class="scroll-info">
        <span class="viewport-info">
          Viewing [{viewportRow}-{viewportRow + effectiveMaxRows - 1}] x [{viewportCol}-{viewportCol + effectiveMaxCols - 1}]
        </span>
        <span class="scroll-hint">Scroll: navigate | Shift+Scroll: horizontal | Ctrl+Scroll: zoom</span>
      </div>

      <!-- Color scale legend -->
      <div class="legend">
        <div class="legend-label">Scale</div>
        <div class="legend-bar">
          <div class="legend-gradient"></div>
        </div>
        <div class="legend-values">
          <span>{formatValue(globalStats.min, 2)}</span>
          <span>0</span>
          <span>{formatValue(globalStats.max, 2)}</span>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .matrix-inspector {
    background: #08080c;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    color: #ccc;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    position: relative;
    outline: none;
    min-height: 300px;
  }

  .matrix-inspector:focus {
    border-color: #4a9999;
    box-shadow: 0 0 0 2px rgba(74, 153, 153, 0.2);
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
    font-size: 14px;
    font-weight: 600;
    color: #fff;
  }

  .dimensions {
    font-size: 11px;
    color: #888;
    font-family: monospace;
    padding: 2px 6px;
    background: rgba(74, 153, 153, 0.1);
    border-radius: 3px;
    border: 1px solid #1a1a24;
  }

  .controls {
    display: flex;
    gap: 16px;
  }

  .control-group {
    display: flex;
    align-items: center;
    gap: 4px;
    background: #0d0d12;
    padding: 4px;
    border-radius: 4px;
    border: 1px solid #1a1a24;
  }

  .control-btn {
    background: #1a1a24;
    border: 1px solid #2a2a34;
    color: #888;
    padding: 4px 8px;
    font-size: 11px;
    border-radius: 3px;
    cursor: pointer;
    transition: all 0.2s;
    font-family: monospace;
  }

  .control-btn:hover {
    background: #252530;
    border-color: #4a9999;
    color: #ccc;
  }

  .zoom-level {
    font-size: 10px;
    color: #4a9999;
    font-family: monospace;
    min-width: 36px;
    text-align: center;
  }

  /* Empty state */
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 200px;
    color: #666;
  }

  .empty-icon {
    font-size: 32px;
    font-family: monospace;
    margin-bottom: 8px;
  }

  .empty-text {
    font-size: 12px;
  }

  /* Content layout */
  .content {
    display: flex;
    flex-direction: column;
    gap: 12px;
    position: relative;
  }

  .grid-container {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: #0a0a0e;
    border-radius: 6px;
    border: 1px solid #1a1a24;
  }

  /* Column labels */
  .col-labels {
    display: flex;
    padding-left: 48px;
    border-bottom: 1px solid #1a1a24;
  }

  .corner-cell {
    width: 0;
    height: 20px;
  }

  .col-label {
    width: var(--cell-size);
    height: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 9px;
    color: #666;
    font-family: monospace;
    overflow: hidden;
    text-overflow: ellipsis;
    transition: color 0.15s;
  }

  .col-label.highlighted {
    color: #4a9999;
    font-weight: bold;
  }

  .grid-with-labels {
    display: flex;
  }

  /* Row labels */
  .row-labels {
    display: flex;
    flex-direction: column;
    min-width: 48px;
    border-right: 1px solid #1a1a24;
  }

  .row-label {
    height: var(--cell-size);
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding-right: 8px;
    font-size: 9px;
    color: #666;
    font-family: monospace;
    overflow: hidden;
    text-overflow: ellipsis;
    transition: color 0.15s;
  }

  .row-label.highlighted {
    color: #4a9999;
    font-weight: bold;
  }

  /* Grid cells */
  .grid {
    display: grid;
    grid-template-columns: repeat(var(--cols), var(--cell-size));
    gap: 1px;
    background: #0a0a0e;
    padding: 1px;
  }

  .cell {
    width: var(--cell-size);
    height: var(--cell-size);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: crosshair;
    transition: transform 0.1s, box-shadow 0.1s;
    position: relative;
    border-radius: 1px;
  }

  .cell:hover {
    transform: scale(1.15);
    z-index: 10;
    box-shadow: 0 0 8px rgba(74, 153, 153, 0.5);
  }

  .cell.hovered {
    box-shadow: 0 0 0 2px #4a9999;
    z-index: 11;
  }

  .cell.pinned {
    box-shadow: 0 0 0 2px #ff8844, 0 0 12px rgba(255, 136, 68, 0.5);
    z-index: 12;
  }

  .cell-value {
    font-size: 7px;
    font-family: monospace;
    color: rgba(0, 0, 0, 0.7);
    text-shadow: 0 0 2px rgba(255, 255, 255, 0.5);
    white-space: nowrap;
    overflow: hidden;
  }

  /* Tooltip */
  .tooltip {
    position: absolute;
    top: 0;
    right: 0;
    width: 220px;
    background: rgba(13, 13, 18, 0.98);
    border: 1px solid #2a2a34;
    border-radius: 6px;
    padding: 12px;
    z-index: 100;
    backdrop-filter: blur(10px);
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);
  }

  .tooltip.pinned {
    border-color: #ff8844;
  }

  .tooltip-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
    padding-bottom: 6px;
    border-bottom: 1px solid #1a1a24;
  }

  .pin-indicator {
    font-size: 9px;
    color: #ff8844;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    font-weight: bold;
  }

  .close-btn {
    background: none;
    border: none;
    color: #666;
    cursor: pointer;
    font-size: 14px;
    padding: 0 4px;
    transition: color 0.15s;
  }

  .close-btn:hover {
    color: #fff;
  }

  .tooltip-section {
    margin-bottom: 10px;
  }

  .tooltip-section:last-child {
    margin-bottom: 0;
  }

  .tooltip-title {
    font-size: 9px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 4px;
  }

  .tooltip-row {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
  }

  .tooltip-row.indices {
    color: #666;
    font-family: monospace;
    font-size: 10px;
    margin-top: 2px;
  }

  .tooltip-row .label {
    color: #4a9999;
    font-weight: 500;
  }

  .value-display {
    font-size: 14px;
    font-family: monospace;
    color: #fff;
    background: #1a1a24;
    padding: 6px 8px;
    border-radius: 4px;
    word-break: break-all;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px 6px;
    background: #1a1a24;
    border-radius: 3px;
  }

  .stat-label {
    font-size: 8px;
    color: #666;
    text-transform: uppercase;
  }

  .stat-value {
    font-size: 10px;
    color: #4a9999;
    font-family: monospace;
  }

  /* Scroll info */
  .scroll-info {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 10px;
    color: #666;
    padding-top: 8px;
    border-top: 1px solid #1a1a24;
  }

  .viewport-info {
    font-family: monospace;
    color: #888;
  }

  .scroll-hint {
    font-style: italic;
  }

  /* Legend */
  .legend {
    display: flex;
    align-items: center;
    gap: 10px;
    padding-top: 8px;
  }

  .legend-label {
    font-size: 10px;
    color: #888;
    text-transform: uppercase;
  }

  .legend-bar {
    flex: 1;
    height: 12px;
    border-radius: 6px;
    overflow: hidden;
    background: #1a1a24;
    max-width: 200px;
  }

  .legend-gradient {
    width: 100%;
    height: 100%;
    background: linear-gradient(
      to right,
      rgb(0, 0, 255) 0%,
      rgb(255, 255, 255) 50%,
      rgb(74, 153, 153) 75%,
      rgb(255, 140, 0) 100%
    );
  }

  .legend-values {
    display: flex;
    gap: 16px;
    font-size: 9px;
    font-family: monospace;
    color: #666;
  }
</style>
