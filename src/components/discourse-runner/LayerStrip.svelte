<script>
  import { getZoneColorForLayer } from '../../lib/neurotransmitters.js';

  export let percentages = [];
  export let fill = false;

  // Zone color now comes from the canonical V8_ZONES model (neurotransmitters.js),
  // not a local copy — single source of truth (identical hex + boundaries).
  const zoneColor = getZoneColorForLayer;

  function zoneName(i) {
    if (i < 10) return 'GLU';
    if (i < 20) return 'GABA';
    if (i < 35) return 'NE';
    if (i < 50) return 'ACh';
    if (i < 65) return '5-HT';
    return 'DA';
  }

  $: safePct = Array.isArray(percentages) ? percentages : [];
  $: maxPct = safePct.length ? Math.max(...safePct, 0.001) : 0.001;
  // Peak / "commitment" layer — the depth carrying the most activity (logit/entropy-lens analog).
  $: peakIdx = safePct.length ? safePct.indexOf(Math.max(...safePct)) : -1;
</script>

<div class="layer-strip" class:fill>
  {#each safePct as pct, i}
    {@const color = zoneColor(i)}
    <div
      class="layer-row"
      class:peak={i === peakIdx}
      title="L{i} [{zoneName(i)}]: {pct.toFixed(4)}%{i === peakIdx ? '  ← peak layer' : ''}"
    >
      <div
        class="layer-bar"
        style="width: {(pct / maxPct) * 100}%; background: {color};"
      ></div>
      <span class="layer-val">{pct.toFixed(2)}</span>
    </div>
  {/each}
</div>

<style>
  .layer-strip {
    display: flex;
    flex-direction: column;
    gap: 1px;
    width: 120px;
    flex-shrink: 0;
  }

  .layer-strip.fill {
    width: 100%;
    height: 100%;
    justify-content: space-between;
  }

  .layer-row {
    flex: 0 0 4px;
    position: relative;
    display: flex;
    align-items: center;
  }

  .fill .layer-row {
    flex: 1;
  }

  .layer-bar {
    height: 100%;
    border-radius: 1px;
    min-width: 1px;
    opacity: 0.85;
    transition: opacity 0.15s;
    position: absolute;
    left: 0;
    top: 0;
  }

  .layer-val {
    position: relative;
    z-index: 1;
    font-size: 7px;
    font-family: monospace;
    color: rgba(255, 255, 255, 0.5);
    padding-left: 2px;
    pointer-events: none;
    display: none;
  }

  .layer-row:hover .layer-bar {
    opacity: 1;
  }

  /* Peak / commitment layer — the depth with the most activity. */
  .layer-row.peak {
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.85);
    border-radius: 2px;
  }
  .layer-row.peak .layer-bar {
    opacity: 1;
  }
  .layer-row.peak::after {
    content: '';
    position: absolute;
    right: 1px;
    top: 50%;
    transform: translateY(-50%);
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 4px 1px rgba(255, 255, 255, 0.8);
    pointer-events: none;
  }

  .layer-row:hover .layer-val {
    display: block;
    color: rgba(255, 255, 255, 0.9);
  }

  /* In fill mode, always show values since rows are taller */
  .fill .layer-val {
    display: block;
  }
</style>
