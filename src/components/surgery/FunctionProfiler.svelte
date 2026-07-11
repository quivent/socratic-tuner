<script>
  /**
   * FunctionProfiler.svelte — visual designer for layer application functions.
   *
   * Pick an application function (gaussian / gradient / flat / window / amplify /
   * dampen / sigmoid taper), tweak its parameters, and SEE the resulting per-layer
   * multiplier profile as a live curve across all 60 layers — baseline at 1.0,
   * full-attention layers ticked, peak/min/max read out — before committing it.
   *
   * Emits the generated profile via `onApply(profile, meta)` so any host (the
   * Gemma Studio sandbox today, the unified Model Surgery workspace next) can
   * stamp it onto a Plan. Built on the shared, tested src/lib/surgery model.
   */
  import {
    TOTAL_LAYERS, FULL_ATTN_LAYERS,
  } from '../../lib/surgery/architecture.js';
  import {
    APPLICATION_FUNCTIONS, gaussian, gradient, flat, window as windowFn,
    amplify, dampen, sigmoidTaper,
  } from '../../lib/surgery/applicationFunctions.js';

  export let n = TOTAL_LAYERS;
  export let onApply = () => {};
  export let applyLabel = 'Apply to plan';

  // Parameter schema per function → drives generic input rendering + compute.
  const SCHEMA = {
    gaussian: {
      fn: gaussian,
      params: [
        { key: 'peak', label: 'Peak layer', min: 1, max: n, step: 1, def: 30 },
        { key: 'intensity', label: 'Intensity', min: -2, max: 5, step: 0.01, def: 1.15 },
        { key: 'sigma', label: 'Spread σ', min: 1, max: 40, step: 0.5, def: 12 },
      ],
    },
    gradient: {
      fn: gradient,
      params: [
        { key: 'start', label: 'Start', min: -2, max: 5, step: 0.01, def: 1.0 },
        { key: 'end', label: 'End', min: -2, max: 5, step: 0.01, def: 1.15 },
      ],
    },
    flat: {
      fn: flat,
      params: [{ key: 'value', label: 'Value', min: -2, max: 5, step: 0.01, def: 1.1, positional: true }],
    },
    window: {
      fn: windowFn,
      params: [
        { key: 'value', label: 'Value', min: -2, max: 5, step: 0.01, def: 1.2 },
        { key: 'startLayer', label: 'From layer', min: 1, max: n, step: 1, def: 20 },
        { key: 'endLayer', label: 'To layer', min: 1, max: n, step: 1, def: 40 },
      ],
    },
    amplify: {
      fn: amplify,
      params: [
        { key: 'factor', label: 'Factor', min: 1, max: 5, step: 0.01, def: 1.3 },
        { key: 'startLayer', label: 'From layer', min: 1, max: n, step: 1, def: 20 },
        { key: 'endLayer', label: 'To layer', min: 1, max: n, step: 1, def: 40 },
      ],
    },
    dampen: {
      fn: dampen,
      params: [
        { key: 'factor', label: 'Factor', min: 0, max: 1, step: 0.01, def: 0.7 },
        { key: 'startLayer', label: 'From layer', min: 1, max: n, step: 1, def: 20 },
        { key: 'endLayer', label: 'To layer', min: 1, max: n, step: 1, def: 40 },
      ],
    },
    sigmoidTaper: {
      fn: sigmoidTaper,
      params: [
        { key: 'value', label: 'Target', min: -2, max: 5, step: 0.01, def: 1.2 },
        { key: 'midLayer', label: 'Midpoint', min: 1, max: n, step: 1, def: 30 },
        { key: 'k', label: 'Steepness k', min: 0.1, max: 4, step: 0.1, def: 0.6 },
      ],
    },
  };

  let funcKey = 'gaussian';
  let params = {};

  // Seed defaults whenever the function changes.
  $: if (funcKey) {
    const next = {};
    for (const p of SCHEMA[funcKey].params) next[p.key] = params[p.key] ?? p.def;
    params = next;
  }

  // Build the profile from the current function + params.
  $: profile = (() => {
    const spec = SCHEMA[funcKey];
    if (funcKey === 'flat') return flat(params.value ?? 1, { n });
    return spec.fn({ ...params, n });
  })();

  // Readouts + chart scaling.
  $: maxV = Math.max(1, ...profile);
  $: minV = Math.min(1, ...profile);
  $: peakIdx = profile.indexOf(Math.max(...profile));
  $: modified = profile.filter((v) => v !== 1).length;

  // Chart geometry (SVG viewBox, responsive).
  const W = 600, H = 120, padL = 8, padR = 8, padT = 10, padB = 14;
  $: span = (maxV - minV) || 1;
  function xFor(i) { return padL + (n > 1 ? i / (n - 1) : 0) * (W - padL - padR); }
  function yFor(v) { return padT + (1 - (v - minV) / span) * (H - padT - padB); }
  $: baselineY = yFor(1);
  $: linePts = profile.map((v, i) => `${xFor(i).toFixed(1)},${yFor(v).toFixed(1)}`).join(' ');
  $: areaPts = `${xFor(0).toFixed(1)},${baselineY.toFixed(1)} ${linePts} ${xFor(n - 1).toFixed(1)},${baselineY.toFixed(1)}`;

  function apply() {
    onApply(profile, { funcKey, params: { ...params }, min: minV, max: maxV, peakLayer: peakIdx + 1, modified });
  }
</script>

<div class="fp">
  <div class="fp-head">
    <h3>⟐ Function Profiler</h3>
    <span class="fp-sub">preview across {n} layers</span>
  </div>

  <!-- Function chooser -->
  <div class="fp-funcs">
    {#each Object.keys(SCHEMA) as key}
      <button class="fp-func" class:active={funcKey === key} on:click={() => funcKey = key}>
        {APPLICATION_FUNCTIONS[key]?.label ?? key}
      </button>
    {/each}
  </div>

  <!-- Live profile chart -->
  <svg class="fp-chart" viewBox="0 0 {W} {H}" preserveAspectRatio="none" role="img" aria-label="Layer profile preview">
    <!-- baseline (1.0) -->
    <line x1={padL} y1={baselineY} x2={W - padR} y2={baselineY} class="fp-baseline" />
    <!-- full-attention layer ticks -->
    {#each [...FULL_ATTN_LAYERS] as L}
      {#if L <= n}
        <line x1={xFor(L - 1)} y1={padT} x2={xFor(L - 1)} y2={H - padB} class="fp-attn-tick" />
      {/if}
    {/each}
    <!-- area + curve -->
    <polygon points={areaPts} class="fp-area" />
    <polyline points={linePts} class="fp-line" />
    <!-- peak marker -->
    <circle cx={xFor(peakIdx)} cy={yFor(profile[peakIdx])} r="3" class="fp-peak" />
  </svg>
  <div class="fp-axis">
    <span>L1</span>
    <span class="fp-axis-mid">baseline 1.0 · ◆ = full-attn</span>
    <span>L{n}</span>
  </div>

  <!-- Parameters -->
  <div class="fp-params">
    {#each SCHEMA[funcKey].params as p}
      <label class="fp-param">
        <span class="fp-param-lbl">{p.label}</span>
        <input type="range" min={p.min} max={p.max} step={p.step} bind:value={params[p.key]} />
        <input type="number" min={p.min} max={p.max} step={p.step} bind:value={params[p.key]} class="fp-num" />
      </label>
    {/each}
  </div>

  <!-- Readouts + apply -->
  <div class="fp-foot">
    <div class="fp-readout">
      <span>min <b>{minV.toFixed(3)}</b></span>
      <span>max <b>{maxV.toFixed(3)}</b></span>
      <span>peak <b>L{peakIdx + 1}</b></span>
      <span>{modified}/{n} layers</span>
    </div>
    <button class="fp-apply" on:click={apply}>{applyLabel}</button>
  </div>
</div>

<style>
  .fp {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
  }
  .fp-head { display: flex; align-items: baseline; justify-content: space-between; }
  .fp-head h3 { margin: 0; font-size: 12px; color: var(--accent-primary, #4a9); font-weight: 600; }
  .fp-sub { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.5px; }

  .fp-funcs { display: flex; flex-wrap: wrap; gap: 4px; }
  .fp-func {
    padding: 3px 8px; font-size: 10px; border-radius: 4px; cursor: pointer;
    background: var(--bg-tertiary, #1a1a24); color: var(--text-muted, #888);
    border: 1px solid var(--border-secondary, #333);
  }
  .fp-func:hover { color: var(--text-secondary, #ccc); }
  .fp-func.active { background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); border-color: var(--accent-primary, #4a9); }

  .fp-chart {
    width: 100%; height: 120px; display: block;
    background: var(--bg-primary, #08080c); border-radius: 6px;
    border: 1px solid var(--border-primary, #1a1a24);
  }
  .fp-baseline { stroke: rgba(255,255,255,0.28); stroke-width: 1; stroke-dasharray: 4 4; }
  .fp-attn-tick { stroke: rgba(96,165,250,0.25); stroke-width: 1; }
  .fp-area { fill: rgba(68,170,153,0.14); stroke: none; }
  .fp-line { fill: none; stroke: var(--accent-primary, #4a9); stroke-width: 1.5; }
  .fp-peak { fill: var(--accent-warning, #fa0); }

  .fp-axis { display: flex; justify-content: space-between; font-size: 8.5px; color: var(--text-disabled, #666); }
  .fp-axis-mid { color: var(--text-disabled, #555); }

  .fp-params { display: flex; flex-direction: column; gap: 6px; }
  .fp-param { display: grid; grid-template-columns: 78px 1fr 62px; align-items: center; gap: 8px; }
  .fp-param-lbl { font-size: 9.5px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; }
  .fp-param input[type="range"] { width: 100%; accent-color: var(--accent-primary, #4a9); }
  .fp-num {
    background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333);
    border-radius: 4px; padding: 3px 6px; color: var(--text-primary, #fff);
    font-size: 11px; font-family: inherit; width: 100%; box-sizing: border-box;
  }
  .fp-num:focus { outline: none; border-color: var(--accent-primary, #4a9); }

  .fp-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .fp-readout { display: flex; flex-wrap: wrap; gap: 10px; font-size: 10px; color: var(--text-disabled, #666); }
  .fp-readout b { color: var(--text-secondary, #ccc); font-weight: 600; }
  .fp-apply {
    padding: 6px 14px; border-radius: 5px; cursor: pointer; font-size: 11px; font-weight: 600;
    background: rgba(68,170,153,0.15); color: var(--accent-primary, #4a9);
    border: 1px solid var(--accent-primary, #4a9); white-space: nowrap;
  }
  .fp-apply:hover { background: rgba(68,170,153,0.28); }
</style>
