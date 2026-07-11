<script>
  export let percentages = [];
  export let fill = false;

  // V8 zone colors — what the user is conditioned to
  const COLORS = {
    glu:  '#FFFFFF',  // white
    gaba: '#4169E1',  // royal blue
    ne:   '#DC143C',  // crimson
    ach:  '#32CD32',  // lime green
    ser:  '#9370DB',  // purple
    da:   '#FFD700',  // gold
  };

  // V8 zone boundaries (6 zones, 80 layers)
  function zoneColor(i) {
    if (i < 10) return COLORS.glu;
    if (i < 20) return COLORS.gaba;
    if (i < 35) return COLORS.ne;
    if (i < 50) return COLORS.ach;
    if (i < 65) return COLORS.ser;
    return COLORS.da;
  }

  function zoneName(i) {
    if (i < 10) return 'GLU';
    if (i < 20) return 'GABA';
    if (i < 35) return 'NE';
    if (i < 50) return 'ACh';
    if (i < 65) return '5-HT';
    return 'DA';
  }

  $: maxPct = Math.max(...percentages, 0.001);
</script>

<div class="layer-strip" class:fill>
  {#each percentages as pct, i}
    {@const color = zoneColor(i)}
    <div
      class="layer-row"
      title="L{i} [{zoneName(i)}]: {pct.toFixed(4)}%"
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

  .layer-row:hover .layer-val {
    display: block;
    color: rgba(255, 255, 255, 0.9);
  }

  /* In fill mode, always show values since rows are taller */
  .fill .layer-val {
    display: block;
  }
</style>
