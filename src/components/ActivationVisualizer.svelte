<script>
  /**
   * ActivationVisualizer - Unified heatmap visualization component
   *
   * Modes:
   * - 'layer': 80-layer grid view with zone color coding (replaces LayerHeatmap)
   * - 'heads': Full 80x64 per-head matrix with V8 config (replaces V8DetailView)
   * - 'single-head': Filterable per-head view with legend (replaces PerHeadHeatmap)
   */

  import { createEventDispatcher, onMount } from 'svelte';
  import { layerDistribution } from '../lib/stores.js';
  import { getZoneForLayer, getZoneColorForLayer, V8_ZONES } from '../lib/neurotransmitters.js';

  // Props
  export let mode = 'layer';
  export let width = 400;
  export let height = 120;
  export let showSparkline = true;
  export let colorMode = 'zones';
  export let definition = null;
  export let filterZone = null;

  const dispatch = createEventDispatcher();

  // Shared reactive data
  $: percentages = $layerDistribution?.percentages || new Array(80).fill(0);
  $: top10 = $layerDistribution?.top_10_layers || [];
  $: totalDelta = $layerDistribution?.totalDelta || 0;
  $: gabaZoneActivation = percentages.slice(10, 20).reduce((sum, pct) => sum + pct, 0);
  $: gabaGateActive = gabaZoneActivation > 15;

  // Color utilities
  const hexToRgb = hex => ({
    r: parseInt(hex.slice(1, 3), 16),
    g: parseInt(hex.slice(3, 5), 16),
    b: parseInt(hex.slice(5, 7), 16)
  });

  function getZonedColor(pct, layer) {
    const { color } = V8_ZONES[getZoneForLayer(layer)];
    const { r, g, b } = hexToRgb(color);
    const i = Math.min(1, pct / 3);
    return `rgb(${Math.round(r * (0.2 + i * 0.8))}, ${Math.round(g * (0.2 + i * 0.8))}, ${Math.round(b * (0.2 + i * 0.8))})`;
  }

  function getGradientColor(pct) {
    const i = Math.min(1, pct / 3);
    return `rgb(${Math.round(10 + i * 50)}, ${Math.round(10 + i * 180)}, ${Math.round(15 + i * 150)})`;
  }

  const getCellColor = (pct, layer) => colorMode === 'zones' ? getZonedColor(pct, layer) : getGradientColor(pct);

  function getHeadColor(val, layer) {
    const { r, g, b } = hexToRgb(V8_ZONES[getZoneForLayer(layer)].color);
    const i = Math.min(1, val);
    return `rgb(${Math.round(r * i)}, ${Math.round(g * i)}, ${Math.round(b * i)})`;
  }

  const getZoneBoundaryColor = layer => [10, 20, 35, 50, 65].includes(layer) ? 'rgba(255, 255, 255, 0.4)' : 'rgba(255, 255, 255, 0.1)';
  const getSparklineChar = pct => ['_', '.', '-', '=', '+', '*', '#', '@'][Math.min(7, Math.floor(pct / 0.4))];
  const toggleColorMode = () => { colorMode = colorMode === 'zones' ? 'gradient' : 'zones'; };

  // V8 configuration
  const v8Config = {
    model: { layers: 80, heads: 64, head_dim: 128, lora_rank: 32 },
    boundaries: { type: 'concept', detection: 'attention', closure_threshold: 0.3, min_tokens: 50, max_tokens: 500 },
    neuromodulation: { thresholds: { gaba_polarity: 'negative' } },
    update: { rule: 'hebbian_modulated', learning_rate: 1e-6, components: ['DA', 'NE', 'activation'], gate: 'GABA' }
  };

  // Heads mode state
  let perHeadData = Array(80).fill(null).map(() => Array(64).fill(0).map(() => Math.random() * 0.5));
  let conceptBoundaryDetected = false;
  let gabaGateStatus = 'waiting';
  let currentConceptProgress = 0;

  onMount(() => {
    if (mode === 'heads') {
      const interval = setInterval(() => {
        currentConceptProgress = (currentConceptProgress + 5) % 100;
        if (currentConceptProgress === 0) {
          conceptBoundaryDetected = true;
          gabaGateStatus = Math.random() > 0.5 ? 'passed' : 'failed';
          setTimeout(() => { conceptBoundaryDetected = false; gabaGateStatus = 'waiting'; }, 2000);
        }
      }, 200);
      return () => clearInterval(interval);
    }
  });

  const handleStart = () => dispatch('start');

  // Single-head mode data
  $: headData = percentages.map(layerPct =>
    Array(64).fill(0).map(() => Math.min(1, (layerPct / 100) * (Math.random() * 0.5 + 0.75)))
  );
  $: filteredLayers = filterZone && V8_ZONES[filterZone]
    ? [...Array(V8_ZONES[filterZone].layers[1] - V8_ZONES[filterZone].layers[0]).keys()].map(i => i + V8_ZONES[filterZone].layers[0])
    : [...Array(80).keys()];

  const clearFilter = () => { filterZone = null; };

  // Helper arrays
  const groupRanges = [[0, 10, '1-10'], [10, 20, '11-20'], [20, 30, '21-30'], [30, 40, '31-40'],
                       [40, 50, '41-50'], [50, 60, '51-60'], [60, 70, '61-70'], [70, 80, '71-80']];
  const rowStarts = [1, 11, 21, 31, 41, 51, 61, 71];
  const headTicks = [0, 15, 31, 47, 63];
</script>

<!-- LAYER MODE -->
{#if mode === 'layer'}
<div class="viz layer" style="width: {width}px;">
  <div class="header">
    <span class="title">Layer Distribution (80 layers)</span>
    <div class="controls">
      {#if gabaGateActive}<span class="gaba-gate">GATE</span>{/if}
      <button class="toggle" on:click={toggleColorMode}>{colorMode === 'zones' ? 'Zones' : 'Gradient'}</button>
      <span class="delta">D{totalDelta.toFixed(6)}</span>
    </div>
  </div>

  {#if colorMode === 'zones'}
    <div class="zone-labels">
      {#each Object.entries(V8_ZONES) as [k, z]}
        <div class="zone-label" style="color: {z.color}">
          <span>{z.icon}</span>
          <span>{z.name.replace(' Zone', '')}</span>
          <span class="zone-range">L{z.layers[0] + 1}-{z.layers[1]}</span>
        </div>
      {/each}
    </div>
  {/if}

  <div class="grid-container">
    <div class="grid" style="height: {height}px;" class:zone-mode={colorMode === 'zones'}>
      {#each percentages as pct, i}
        {@const z = V8_ZONES[getZoneForLayer(i)]}
        <div class="cell" class:zone-boundary={[10, 20, 35, 50, 65].includes(i)}
             style="background: {getCellColor(pct, i)}; border-color: {getZoneBoundaryColor(i)}"
             title="{z.name} - L{i + 1}: {pct.toFixed(2)}%">
          <span class="layer-num">{i + 1}</span>
        </div>
      {/each}
    </div>
    <div class="row-labels">
      {#if colorMode === 'zones'}
        {#each Object.entries(V8_ZONES) as [k, z]}
          <div class="zone-marker" style="color: {z.color}; flex: {z.layers[1] - z.layers[0]}">{k.toUpperCase()}</div>
        {/each}
      {:else}
        {#each rowStarts as s}<div class="row-label">{s}-{s + 9}</div>{/each}
      {/if}
    </div>
  </div>

  {#if showSparkline}
    <div class="sparkline">
      {#each percentages as pct}
        <span class="spark-char" style="color: {getCellColor(pct, 0)}">{getSparklineChar(pct)}</span>
      {/each}
    </div>
  {/if}

  <div class="top-layers">
    <span class="label">Top 10:</span>
    {#each top10.slice(0, 10) as [l, p]}
      <span class="top-layer" style="background: {getCellColor(p, l)}">L{l + 1}: {p.toFixed(1)}%</span>
    {/each}
  </div>

  {#if colorMode === 'zones'}
    <div class="zone-stats">
      {#each Object.entries(V8_ZONES) as [k, z]}
        {@const zp = percentages.slice(z.layers[0], z.layers[1]).reduce((a, b) => a + b, 0)}
        <div class="zone-stat">
          <div class="zone-stat-header"><span style="color: {z.color}">{z.icon}</span><span class="zone-stat-name">{z.name.replace(' Zone', '')}</span></div>
          <div class="zone-stat-bar"><div class="fill" style="width: {zp}%; background: {z.color}"></div></div>
          <span class="zone-stat-pct" style="color: {z.color}">{zp.toFixed(1)}%</span>
        </div>
      {/each}
    </div>
  {:else}
    <div class="group-stats">
      {#each groupRanges as [s, e, lb]}
        {@const gp = percentages.slice(s, e).reduce((a, b) => a + b, 0)}
        <div class="group">
          <span class="group-label">{lb}</span>
          <div class="group-bar"><div class="fill" style="width: {gp}%; background: {getGradientColor(gp / 10)}"></div></div>
          <span class="group-pct">{gp.toFixed(1)}%</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<!-- HEADS MODE (V8 Detail View) -->
{:else if mode === 'heads'}
<div class="viz heads">
  <div class="detail-header">
    <span class="exp-id">{definition?.id || 'v8-exp'}</span>
    <h2>{definition?.name || 'V8 Concept-Boundary'}</h2>
    <span class="category-badge">V8 Concept-Boundary</span>
  </div>
  <p class="description">{definition?.description || 'Per-head signal architecture with concept boundary detection.'}</p>

  <div class="section">
    <h4>Architecture</h4>
    <div class="arch-grid">
      <div class="arch-card"><span class="arch-label">Signal Granularity</span><span class="arch-value">Per-Head</span><span class="arch-detail">64 heads x 80 layers = 5,120 units</span></div>
      <div class="arch-card"><span class="arch-label">Boundary Type</span><span class="arch-value">Concept</span><span class="arch-detail">Consolidate when concept completes</span></div>
      <div class="arch-card"><span class="arch-label">Update Rule</span><span class="arch-value">Hebbian + Neuromod</span><span class="arch-detail">DA x NE x activation (GABA-gated)</span></div>
      <div class="arch-card"><span class="arch-label">Learning Rate</span><span class="arch-value">{v8Config.update.learning_rate}</span><span class="arch-detail">Adaptive per concept</span></div>
    </div>
  </div>

  <div class="section">
    <h4>Neurotransmitter Zone Mapping</h4>
    <div class="zone-bars">
      {#each Object.entries(V8_ZONES) as [k, z]}
        <div class="zone-bar" style="flex: {z.layers[1] - z.layers[0]}; background: linear-gradient(180deg, {z.color}40, {z.color}20); border-left: 3px solid {z.color};">
          <div class="zone-info"><span class="zone-icon">{z.icon}</span><span class="zone-name">{z.name}</span><span class="zone-layers">L{z.layers[0]}-{z.layers[1]}</span></div>
        </div>
      {/each}
    </div>
  </div>

  <div class="section">
    <h4>Per-Head Signal Visualization</h4>
    <div class="heatmap-container">
      <div class="heatmap-header">
        <span class="heatmap-title">80 Layers x 64 Heads = 5,120 Units</span>
        <span class="heatmap-legend">
          <span class="legend-item"><span class="legend-swatch" style="background: #001"></span>Low</span>
          <span class="legend-item"><span class="legend-swatch" style="background: #4a9"></span>High</span>
        </span>
      </div>
      <div class="per-head-heatmap">
        <div class="layer-labels">{#each Array(8) as _, i}<span class="layer-group-label">L{i * 10 + 1}-{(i + 1) * 10}</span>{/each}</div>
        <div class="heatmap-grid heads-grid">
          {#each perHeadData as lh, li}
            {#each lh as a, hi}
              {@const zc = getZoneColorForLayer(li)}
              <div class="head-cell" style="background: rgba({Math.floor(a * 255)}, {Math.floor(a * 153)}, {Math.floor(a * 153)}, {0.3 + a * 0.7}); border-color: {zc}20" title="L{li + 1} H{hi + 1}: {a.toFixed(3)}"></div>
            {/each}
          {/each}
        </div>
        <div class="head-labels"><span>Head 1</span><span>Head 32</span><span>Head 64</span></div>
      </div>
    </div>
  </div>

  <div class="section">
    <h4>Concept Boundary Detection</h4>
    <div class="boundary-monitor">
      <div class="boundary-status" class:active={conceptBoundaryDetected}>
        <span class="status-icon">{conceptBoundaryDetected ? '!' : 'o'}</span>
        <span class="status-text">{conceptBoundaryDetected ? 'Boundary Detected' : 'Accumulating Concept'}</span>
      </div>
      <div class="concept-progress">
        <div class="progress-bar"><div class="progress-fill" style="width: {currentConceptProgress}%"></div></div>
        <span class="progress-label">{currentConceptProgress}% to boundary check</span>
      </div>
      <div class="detection-methods">
        <div class="method"><span class="method-name">Topic Shift</span><span class="method-status">Enabled</span></div>
        <div class="method"><span class="method-name">Attention Closure</span><span class="method-status">Enabled (t={v8Config.boundaries.closure_threshold})</span></div>
        <div class="method"><span class="method-name">Resolution Markers</span><span class="method-status">Enabled</span></div>
      </div>
    </div>
  </div>

  <div class="section">
    <h4>GABA Gate Status</h4>
    <div class="gaba-gate-section">
      <div class="gate-indicator" class:passed={gabaGateStatus === 'passed'} class:failed={gabaGateStatus === 'failed'}>
        <span class="gate-icon">{gabaGateStatus === 'passed' ? '!' : gabaGateStatus === 'failed' ? 'x' : '...'}</span>
        <span class="gate-status">{gabaGateStatus === 'passed' ? 'Passed - Consolidating' : gabaGateStatus === 'failed' ? 'Failed - Noise Filtered' : 'Waiting for Boundary'}</span>
      </div>
      <div class="gate-info">
        <p class="gate-desc">GABA gate requires <strong>negative delta</strong> in layers 10-20.</p>
        <div class="gate-threshold"><span class="threshold-label">Polarity Required:</span><span class="threshold-value">{v8Config.neuromodulation.thresholds.gaba_polarity}</span></div>
      </div>
    </div>
  </div>

  <div class="section">
    <h4>Configuration Parameters</h4>
    <div class="config-grid">
      <div class="config-group">
        <h5>Model</h5>
        <div class="config-item"><span class="config-key">Layers:</span><span class="config-val">{v8Config.model.layers}</span></div>
        <div class="config-item"><span class="config-key">Heads/Layer:</span><span class="config-val">{v8Config.model.heads}</span></div>
        <div class="config-item"><span class="config-key">Head Dim:</span><span class="config-val">{v8Config.model.head_dim}</span></div>
        <div class="config-item"><span class="config-key">LoRA Rank:</span><span class="config-val">{v8Config.model.lora_rank}</span></div>
      </div>
      <div class="config-group">
        <h5>Boundaries</h5>
        <div class="config-item"><span class="config-key">Type:</span><span class="config-val">{v8Config.boundaries.type}</span></div>
        <div class="config-item"><span class="config-key">Detection:</span><span class="config-val">{v8Config.boundaries.detection}</span></div>
        <div class="config-item"><span class="config-key">Min Tokens:</span><span class="config-val">{v8Config.boundaries.min_tokens}</span></div>
        <div class="config-item"><span class="config-key">Max Tokens:</span><span class="config-val">{v8Config.boundaries.max_tokens}</span></div>
      </div>
      <div class="config-group">
        <h5>Update Rule</h5>
        <div class="config-item"><span class="config-key">Rule:</span><span class="config-val">{v8Config.update.rule}</span></div>
        <div class="config-item"><span class="config-key">LR:</span><span class="config-val">{v8Config.update.learning_rate}</span></div>
        <div class="config-item"><span class="config-key">Components:</span><span class="config-val">{v8Config.update.components.join(' x ')}</span></div>
        <div class="config-item"><span class="config-key">Gate:</span><span class="config-val">{v8Config.update.gate}</span></div>
      </div>
    </div>
  </div>

  <button class="start-btn" on:click={handleStart}>Start V8 Experiment</button>
</div>

<!-- SINGLE-HEAD MODE -->
{:else if mode === 'single-head'}
<div class="viz single-head" style="width: {width}px;">
  <div class="header">
    <div class="title-section">
      <span class="title">Per-Head Activation (80 layers x 64 heads)</span>
      {#if filterZone}
        <span class="filter-badge" style="border-color: {V8_ZONES[filterZone].color}; color: {V8_ZONES[filterZone].color}">
          {V8_ZONES[filterZone].icon} {V8_ZONES[filterZone].name}
          <button class="clear-filter" on:click={clearFilter}>x</button>
        </span>
      {/if}
    </div>
    <div class="zone-filters">
      {#each Object.entries(V8_ZONES) as [k, z]}
        <button class="zone-filter" class:active={filterZone === k}
                style="border-color: {z.color}; color: {filterZone === k ? z.color : '#666'}"
                on:click={() => filterZone = filterZone === k ? null : k}>{z.icon}</button>
      {/each}
    </div>
  </div>

  <div class="heatmap-container single-head-container" style="height: {height}px;">
    <div class="y-axis">
      <div class="axis-label">Layers</div>
      <div class="layer-labels">{#each filteredLayers.filter((_, i) => i % 10 === 0) as l}<div class="layer-tick">{l + 1}</div>{/each}</div>
    </div>
    <div class="heatmap-grid single-head-grid">
      {#each filteredLayers as l}
        <div class="layer-row">
          {#each headData[l] || [] as hv, hi}
            <div class="head-cell" style="background: {getHeadColor(hv, l)}" title="L{l + 1} H{hi + 1}: {(hv * 100).toFixed(2)}%"/>
          {/each}
        </div>
      {/each}
    </div>
    <div class="x-axis">
      <div class="axis-label">Attention Heads (64)</div>
      <div class="head-labels">{#each headTicks as h}<div class="head-tick">{h + 1}</div>{/each}</div>
    </div>
  </div>

  <div class="legend">
    <span class="legend-label">Activation:</span>
    <div class="gradient-bar"><div class="gradient-fill"></div></div>
    <div class="gradient-labels"><span>0%</span><span>50%</span><span>100%</span></div>
  </div>
</div>
{/if}

<style>
  /* Shared styles */
  .viz { background: #0d0d12; border: 1px solid #1a1a24; border-radius: 8px; padding: 12px; color: #ccc; }
  .header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; }
  .controls { display: flex; gap: 10px; align-items: center; }
  .title { font-size: 12px; color: #888; text-transform: uppercase; letter-spacing: 1px; }
  .section { margin-bottom: 24px; padding: 16px; background: rgba(255, 255, 255, 0.02); border-radius: 8px; border: 1px solid #1a1a24; }
  h4 { color: #888; font-size: 12px; text-transform: uppercase; margin: 0 0 12px; letter-spacing: 1px; }
  h5 { color: #888; font-size: 11px; text-transform: uppercase; margin: 0 0 8px; letter-spacing: 1px; }
  .fill { height: 100%; border-radius: 3px; transition: width 0.3s; }

  /* Layer mode */
  .layer .delta { font-size: 11px; color: #4a9; font-family: monospace; }
  .layer .toggle { background: #1a1a24; border: 1px solid #333; color: #888; padding: 2px 8px; border-radius: 3px; font-size: 9px; cursor: pointer; text-transform: uppercase; }
  .layer .toggle:hover { background: #252532; color: #fff; }
  .layer .gaba-gate { font-size: 10px; color: #4169E1; background: rgba(65, 105, 225, 0.2); padding: 3px 8px; border-radius: 3px; border: 1px solid #4169E1; animation: gaba-pulse 2s infinite; font-weight: bold; }
  @keyframes gaba-pulse { 0%, 100% { opacity: 1; box-shadow: 0 0 5px rgba(65, 105, 225, 0.5); } 50% { opacity: 0.7; box-shadow: 0 0 10px rgba(65, 105, 225, 0.8); } }
  .layer .grid-container { display: flex; gap: 8px; margin-bottom: 8px; }
  .layer .grid { display: grid; grid-template-columns: repeat(10, 1fr); grid-template-rows: repeat(8, 1fr); gap: 2px; flex: 1; }
  .layer .cell { position: relative; border-radius: 2px; display: flex; align-items: center; justify-content: center; cursor: help; transition: transform 0.1s; border: 1px solid rgba(255, 255, 255, 0.1); }
  .layer .zone-mode .cell.zone-boundary { border-width: 2px; }
  .layer .cell:hover { transform: scale(1.2); z-index: 1; box-shadow: 0 0 8px rgba(255, 255, 255, 0.5); }
  .layer .layer-num { font-size: 7px; color: rgba(255, 255, 255, 0.3); display: none; }
  .layer .cell:hover .layer-num { display: block; color: rgba(255, 255, 255, 0.8); }
  .layer .row-labels { display: flex; flex-direction: column; justify-content: space-around; font-size: 9px; color: #666; padding: 2px 0; }
  .layer .zone-marker { font-weight: bold; font-size: 9px; text-align: center; padding: 2px 3px; background: rgba(0, 0, 0, 0.3); border-radius: 2px; }
  .layer .zone-labels { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 8px; padding: 8px; background: rgba(0, 0, 0, 0.3); border-radius: 4px; }
  .layer .zone-label { display: flex; align-items: center; gap: 4px; font-size: 9px; font-weight: bold; }
  .layer .zone-range { font-size: 8px; opacity: 0.7; font-family: monospace; }
  .layer .sparkline { font-family: monospace; font-size: 10px; letter-spacing: 1px; line-height: 1; margin-bottom: 12px; overflow: hidden; white-space: nowrap; }
  .layer .spark-char { display: inline-block; width: 4px; text-align: center; }
  .layer .top-layers { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 12px; }
  .layer .top-layers .label { font-size: 10px; color: #666; align-self: center; }
  .layer .top-layer { font-size: 9px; padding: 2px 6px; border-radius: 3px; color: #fff; font-family: monospace; }
  .layer .group-stats { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .layer .group { display: flex; flex-direction: column; gap: 2px; }
  .layer .group-label { font-size: 9px; color: #666; }
  .layer .group-bar { height: 6px; background: rgba(255, 255, 255, 0.1); border-radius: 3px; overflow: hidden; }
  .layer .group-pct { font-size: 10px; color: #4a9; font-family: monospace; }
  .layer .zone-stats { display: grid; gap: 6px; }
  .layer .zone-stat { display: grid; grid-template-columns: auto 1fr auto; gap: 8px; align-items: center; padding: 4px; background: rgba(0, 0, 0, 0.2); border-radius: 3px; }
  .layer .zone-stat-header { display: flex; align-items: center; gap: 4px; min-width: 120px; }
  .layer .zone-stat-name { font-size: 9px; font-weight: bold; text-transform: uppercase; letter-spacing: 0.5px; }
  .layer .zone-stat-bar { height: 8px; background: rgba(255, 255, 255, 0.1); border-radius: 4px; overflow: hidden; }
  .layer .zone-stat-pct { font-size: 11px; font-family: monospace; font-weight: bold; min-width: 45px; text-align: right; }

  /* Heads mode */
  .heads .detail-header { margin-bottom: 16px; }
  .heads .detail-header h2 { margin: 8px 0; font-size: 20px; color: #fff; }
  .heads .exp-id { font-size: 10px; color: #666; background: rgba(255, 255, 255, 0.05); padding: 2px 6px; border-radius: 3px; font-family: monospace; }
  .heads .category-badge { font-size: 11px; padding: 4px 10px; border-radius: 4px; background: #9370DB; color: #000; font-weight: bold; text-transform: uppercase; margin-left: 8px; }
  .heads .description { color: #888; font-size: 14px; line-height: 1.6; margin-bottom: 24px; }
  .heads .arch-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 12px; }
  .heads .arch-card { display: flex; flex-direction: column; gap: 4px; padding: 12px; background: rgba(147, 112, 219, 0.05); border-radius: 6px; border: 1px solid rgba(147, 112, 219, 0.2); }
  .heads .arch-label { font-size: 10px; color: #666; text-transform: uppercase; }
  .heads .arch-value { font-size: 16px; font-weight: bold; color: #9370DB; }
  .heads .arch-detail { font-size: 11px; color: #888; }
  .heads .zone-bars { display: flex; width: 100%; height: 120px; border-radius: 6px; overflow: hidden; }
  .heads .zone-bar { display: flex; align-items: center; justify-content: center; padding: 8px; }
  .heads .zone-info { display: flex; flex-direction: column; align-items: center; gap: 4px; text-align: center; }
  .heads .zone-icon { font-size: 20px; }
  .heads .zone-name { font-size: 11px; font-weight: bold; color: #fff; }
  .heads .zone-layers { font-size: 9px; color: #888; font-family: monospace; }
  .heatmap-container { background: rgba(0, 0, 0, 0.3); border-radius: 6px; padding: 12px; }
  .heatmap-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 12px; }
  .heatmap-title { font-size: 11px; color: #888; font-family: monospace; }
  .heatmap-legend { display: flex; gap: 12px; }
  .legend-item { display: flex; align-items: center; gap: 4px; font-size: 10px; color: #666; }
  .legend-swatch { width: 16px; height: 10px; border-radius: 2px; }
  .per-head-heatmap { display: flex; gap: 8px; align-items: center; }
  .layer-labels { display: flex; flex-direction: column; justify-content: space-between; font-size: 8px; color: #666; font-family: monospace; }
  .layer-group-label { writing-mode: vertical-rl; text-orientation: mixed; }
  .heads-grid { display: grid; grid-template-columns: repeat(64, 1fr); grid-template-rows: repeat(80, 1fr); gap: 1px; width: 320px; height: 400px; background: #000; border-radius: 4px; overflow: hidden; }
  .head-cell { width: 100%; height: 100%; border: 1px solid; cursor: help; transition: transform 0.1s; }
  .heads .head-cell:hover { transform: scale(2); z-index: 10; }
  .head-labels { display: flex; flex-direction: column; justify-content: space-between; font-size: 8px; color: #666; font-family: monospace; }
  .boundary-monitor { display: flex; flex-direction: column; gap: 12px; }
  .boundary-status { display: flex; align-items: center; gap: 12px; padding: 12px; background: rgba(255, 255, 255, 0.03); border-radius: 6px; border: 2px solid #333; transition: all 0.3s; }
  .boundary-status.active { background: rgba(147, 112, 219, 0.15); border-color: #9370DB; }
  .status-icon { font-size: 24px; color: #666; }
  .boundary-status.active .status-icon { color: #9370DB; }
  .status-text { font-size: 14px; font-weight: bold; color: #888; }
  .boundary-status.active .status-text { color: #9370DB; }
  .concept-progress { display: flex; flex-direction: column; gap: 4px; }
  .progress-bar { height: 8px; background: rgba(255, 255, 255, 0.1); border-radius: 4px; overflow: hidden; }
  .progress-fill { height: 100%; background: linear-gradient(90deg, #9370DB, #DA70D6); transition: width 0.2s linear; }
  .progress-label { font-size: 10px; color: #666; }
  .detection-methods { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .method { display: flex; flex-direction: column; gap: 4px; padding: 8px; background: rgba(255, 255, 255, 0.02); border-radius: 4px; }
  .method-name { font-size: 10px; color: #888; font-weight: bold; }
  .method-status { font-size: 9px; color: #4a9; }
  .gaba-gate-section { display: flex; flex-direction: column; gap: 12px; }
  .gate-indicator { display: flex; align-items: center; gap: 12px; padding: 16px; background: rgba(255, 255, 255, 0.03); border-radius: 6px; border: 2px solid #333; transition: all 0.3s; }
  .gate-indicator.passed { background: rgba(74, 153, 153, 0.15); border-color: #4a9; }
  .gate-indicator.failed { background: rgba(220, 20, 60, 0.15); border-color: #DC143C; }
  .gate-icon { font-size: 32px; color: #666; }
  .gate-indicator.passed .gate-icon { color: #4a9; }
  .gate-indicator.failed .gate-icon { color: #DC143C; }
  .gate-status { font-size: 16px; font-weight: bold; color: #888; }
  .gate-indicator.passed .gate-status { color: #4a9; }
  .gate-indicator.failed .gate-status { color: #DC143C; }
  .gate-info { display: flex; flex-direction: column; gap: 8px; }
  .gate-desc { font-size: 12px; color: #888; line-height: 1.5; margin: 0; }
  .gate-desc strong { color: #4169E1; }
  .gate-threshold { display: flex; gap: 8px; padding: 8px; background: rgba(65, 105, 225, 0.1); border-radius: 4px; border-left: 3px solid #4169E1; }
  .threshold-label { font-size: 11px; color: #888; }
  .threshold-value { font-size: 11px; font-weight: bold; color: #4169E1; font-family: monospace; }
  .config-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; }
  .config-group { display: flex; flex-direction: column; gap: 8px; }
  .config-item { display: flex; justify-content: space-between; padding: 6px 8px; background: rgba(255, 255, 255, 0.02); border-radius: 4px; font-size: 11px; }
  .config-key { color: #888; }
  .config-val { color: #4a9; font-family: monospace; font-weight: bold; }
  .start-btn { width: 100%; padding: 14px; background: linear-gradient(135deg, #9370DB 0%, #DA70D6 100%); border: none; border-radius: 8px; color: #fff; font-weight: bold; font-size: 14px; cursor: pointer; transition: transform 0.1s; margin-top: 8px; }
  .start-btn:hover { transform: scale(1.01); }

  /* Single-head mode */
  .single-head .title-section { display: flex; align-items: center; gap: 10px; }
  .single-head .filter-badge { font-size: 10px; padding: 3px 8px; border-radius: 3px; border: 1px solid; display: flex; align-items: center; gap: 4px; font-weight: bold; }
  .single-head .clear-filter { background: none; border: none; color: inherit; cursor: pointer; font-size: 14px; padding: 0 2px; opacity: 0.7; }
  .single-head .clear-filter:hover { opacity: 1; }
  .single-head .zone-filters { display: flex; gap: 6px; }
  .single-head .zone-filter { background: #1a1a24; border: 1px solid; padding: 4px 8px; border-radius: 3px; font-size: 12px; cursor: pointer; transition: all 0.2s; }
  .single-head .zone-filter:hover { background: #252532; }
  .single-head .zone-filter.active { background: rgba(255, 255, 255, 0.1); }
  .single-head-container { display: flex; gap: 8px; overflow-y: auto; margin-bottom: 12px; }
  .single-head .y-axis { display: flex; flex-direction: column; gap: 4px; min-width: 50px; }
  .single-head .axis-label { font-size: 9px; color: #666; text-transform: uppercase; writing-mode: vertical-rl; text-align: center; flex-shrink: 0; }
  .single-head .layer-labels { flex: 1; display: flex; flex-direction: column; justify-content: space-between; }
  .single-head .layer-tick { font-size: 9px; color: #666; font-family: monospace; text-align: right; padding-right: 4px; }
  .single-head-grid { flex: 1; display: flex; flex-direction: column; gap: 1px; overflow-x: auto; }
  .single-head .layer-row { display: flex; gap: 1px; height: 4px; min-height: 4px; }
  .single-head .head-cell { flex: 1; min-width: 3px; cursor: help; transition: transform 0.1s; border-radius: 1px; border: none; }
  .single-head .head-cell:hover { transform: scaleY(2); z-index: 10; box-shadow: 0 0 4px rgba(255, 255, 255, 0.5); }
  .single-head .x-axis { display: flex; flex-direction: column; gap: 4px; }
  .single-head .head-labels { display: flex; justify-content: space-between; padding: 0 50px 0 0; flex-direction: row; }
  .single-head .head-tick { font-size: 9px; color: #666; font-family: monospace; }
  .legend { display: flex; align-items: center; gap: 10px; padding-top: 10px; border-top: 1px solid #1a1a24; }
  .legend-label { font-size: 10px; color: #888; }
  .gradient-bar { flex: 1; height: 12px; background: rgba(255, 255, 255, 0.1); border-radius: 6px; overflow: hidden; }
  .gradient-fill { height: 100%; background: linear-gradient(to right, #000, #32CD32, #FFD700, #DC143C); }
  .gradient-labels { display: flex; gap: 20px; font-size: 9px; color: #666; font-family: monospace; }
</style>
