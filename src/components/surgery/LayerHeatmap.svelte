<script>
  /**
   * LayerHeatmap.svelte — at-a-glance overview of the whole layer stack.
   *
   * One cell per layer, colored by boost (green) / dampen (red) relative to the
   * 1.0 baseline, bordered by attention type (global = every 6th layer, local
   * otherwise — corrected model). Click a cell to select that layer. Lifted from
   * GemmaSurgery, now driven by the shared surgery model.
   */
  import { createEventDispatcher } from 'svelte';
  import { TOTAL_LAYERS } from '../../lib/surgery/architecture.js';
  import { getLayerInfo } from '../../lib/surgery/layerSemantics.js';

  export let values = [];            // per-layer multiplier for the active component
  export let n = TOTAL_LAYERS;
  export let activeComp = 'gate';
  export let selectedLayer = null;

  const dispatch = createEventDispatcher();

  function cellBg(mult) {
    const d = (mult ?? 1) - 1;
    if (Math.abs(d) < 1e-6) return 'var(--bg-tertiary, #1a1a24)';
    return d > 0
      ? `rgba(68, 170, 153, ${Math.min(d * 0.5, 0.6)})`
      : `rgba(244, 68, 68, ${Math.min(Math.abs(d) * 0.5, 0.6)})`;
  }
</script>

<div class="lh">
  <div class="lh-label">Overview — <b>{activeComp}</b> across {n} layers</div>
  <div class="lh-grid">
    {#each Array(n) as _, i}
      {@const layer = i + 1}
      {@const info = getLayerInfo(layer)}
      {@const mult = values[i] ?? 1}
      <button
        class="lh-cell"
        class:local={info.attentionType === 'local'}
        class:global-att={info.attentionType === 'global'}
        class:sel={selectedLayer === layer}
        style="background: {cellBg(mult)}"
        title="L{layer} · {mult.toFixed(2)}× · {info.attentionType} · {info.functionDesc}"
        on:click={() => dispatch('selectLayer', layer)}
      >{layer}</button>
    {/each}
  </div>
  <div class="lh-legend">
    <span class="li"><i class="box local"></i>local</span>
    <span class="li"><i class="box global"></i>global (every 6th)</span>
    <span class="li"><i class="box boost"></i>boost</span>
    <span class="li"><i class="box damp"></i>dampen</span>
  </div>
</div>

<style>
  .lh { padding: 8px; background: var(--bg-tertiary, #1a1a24); border-radius: 6px; }
  .lh-label { font-size: 10px; color: var(--text-disabled, #666); margin-bottom: 6px; }
  .lh-label b { color: var(--text-secondary, #ccc); text-transform: uppercase; }
  .lh-grid { display: grid; grid-template-columns: repeat(20, 1fr); gap: 2px; margin-bottom: 8px; }
  .lh-cell {
    width: 100%; aspect-ratio: 1; padding: 0; border-radius: 2px;
    font-size: 7px; line-height: 1; color: var(--text-primary, #fff);
    display: flex; align-items: center; justify-content: center;
    border: 1px solid transparent; cursor: pointer; transition: transform 0.1s;
  }
  .lh-cell:hover { transform: scale(1.35); z-index: 10; }
  .lh-cell.local { border-color: rgba(250, 204, 21, 0.3); }
  .lh-cell.global-att { border-color: rgba(68, 170, 153, 0.45); }
  .lh-cell.sel { box-shadow: 0 0 0 2px var(--accent-warning, #fa0); }
  .lh-legend { display: flex; flex-wrap: wrap; gap: 10px; font-size: 8.5px; color: var(--text-disabled, #666); }
  .li { display: flex; align-items: center; gap: 4px; }
  .box { width: 9px; height: 9px; border-radius: 2px; }
  .box.local { background: transparent; border: 1px solid rgba(250,204,21,0.6); }
  .box.global { background: transparent; border: 1px solid rgba(68,170,153,0.7); }
  .box.boost { background: rgba(68,170,153,0.6); }
  .box.damp { background: rgba(244,68,68,0.6); }
</style>
