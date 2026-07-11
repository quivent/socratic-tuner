<script>
  /**
   * MultiplierSlider.svelte — a precision slider for layer multipliers.
   *
   * Fixes the weak points of the old inline range inputs:
   *  - fine step (0.01, not 0.1)
   *  - a BIPOLAR fill anchored at the 1.0 baseline: green fills rightward when
   *    amplifying (>1), red fills leftward when dampening (<1), so "above/below
   *    no-change" is visible at a glance instead of implied by a bare thumb.
   *  - a taller, easier-to-hit track and a clear 2-decimal + %Δ readout.
   *  - double-click anywhere to snap back to the 1.0 baseline.
   *
   * Two-way bindable: <MultiplierSlider bind:value={m[layer].gate} />
   */
  export let value = 1.0;
  export let min = 0.1;
  export let max = 3.0;
  export let step = 0.01;
  export let baseline = 1.0;
  export let disabled = false;
  export let onInput = null; // optional callback(value) — for host-owned matrices

  const pct = (v) => ((Math.min(max, Math.max(min, v)) - min) / (max - min)) * 100;
  $: basePct = pct(baseline);
  $: valPct = pct(value);
  $: fillLeft = Math.min(basePct, valPct);
  $: fillWidth = Math.abs(valPct - basePct);
  $: above = value > baseline;
  $: deltaPct = ((value - baseline) / baseline) * 100;

  function handleInput(e) { value = parseFloat(e.target.value); if (onInput) onInput(value); }
  function reset() { value = baseline; if (onInput) onInput(value); }
</script>

<div class="msl" class:disabled>
  <div class="msl-track">
    <div class="msl-baseline" style="left: {basePct}%"></div>
    <div
      class="msl-fill"
      class:above
      class:below={!above}
      style="left: {fillLeft}%; width: {fillWidth}%"
    ></div>
  </div>
  <input
    type="range"
    {min} {max} {step} {disabled}
    value={value}
    on:input={handleInput}
    on:dblclick={reset}
    aria-label="layer multiplier"
  />
  <span class="msl-val" class:above class:below={!above && value !== baseline}>
    {value.toFixed(2)}×
  </span>
  {#if value !== baseline}
    <span class="msl-delta" class:above class:below={!above}>
      {above ? '+' : ''}{deltaPct.toFixed(0)}%
    </span>
  {/if}
</div>

<style>
  .msl {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 0;
  }
  .msl.disabled { opacity: 0.4; pointer-events: none; }

  /* Custom track sits behind the (transparent-track) native range. */
  .msl-track {
    position: absolute;
    left: 0;
    right: 74px; /* leave room for value + delta */
    top: 50%;
    transform: translateY(-50%);
    height: 6px;
    border-radius: 3px;
    background: var(--bg-primary, #08080c);
    box-shadow: inset 0 0 0 1px var(--border-secondary, #333);
    pointer-events: none;
  }
  .msl-baseline {
    position: absolute; top: -2px; bottom: -2px; width: 1px;
    background: rgba(255, 255, 255, 0.35);
  }
  .msl-fill {
    position: absolute; top: 0; bottom: 0; border-radius: 3px;
  }
  .msl-fill.above { background: linear-gradient(90deg, rgba(68,170,153,0.5), #4a9); }
  .msl-fill.below { background: linear-gradient(90deg, #f44, rgba(244,68,68,0.5)); }

  /* Native range: transparent track, styled thumb, occupies the track area. */
  input[type="range"] {
    -webkit-appearance: none;
    appearance: none;
    position: relative;
    flex: 1;
    margin-right: 74px;
    height: 18px;
    background: transparent;
    cursor: pointer;
  }
  input[type="range"]::-webkit-slider-runnable-track {
    background: transparent; height: 18px;
  }
  input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 12px; height: 12px; margin-top: 3px;
    border-radius: 50%;
    background: var(--text-primary, #fff);
    border: 2px solid var(--bg-primary, #08080c);
    box-shadow: 0 0 0 1px rgba(255,255,255,0.4);
  }
  input[type="range"]:focus { outline: none; }
  input[type="range"]:focus::-webkit-slider-thumb { box-shadow: 0 0 0 2px var(--accent-primary, #4a9); }

  .msl-val {
    position: absolute; right: 40px;
    width: 44px; text-align: right;
    font-family: 'JetBrains Mono', monospace; font-size: 11px;
    color: var(--text-muted, #888);
  }
  .msl-val.above { color: var(--accent-success, #4CAF50); }
  .msl-val.below { color: var(--accent-error, #f44); }

  .msl-delta {
    position: absolute; right: 0;
    width: 36px; text-align: right;
    font-size: 9px; font-weight: 600;
  }
  .msl-delta.above { color: var(--accent-success, #4CAF50); }
  .msl-delta.below { color: var(--accent-error, #f44); }
</style>
