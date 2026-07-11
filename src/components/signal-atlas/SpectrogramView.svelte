<script>
  /**
   * SpectrogramView.svelte — Layer x Turn spectral heatmap
   *
   * Iteration 3 research note (Spectrogram / Short-time Fourier transform):
   * A spectrogram plots time on one axis, frequency on the other, and encodes
   * amplitude as color/intensity at each (time, frequency) cell — this is how
   * audio/seismic/EEG-band analysis makes spectral evolution visible at a glance
   * instead of reading numbers turn by turn. We adapt the same layout: turn index
   * stands in for "time" (X), transformer layer 0-79 stands in for "frequency" (Y,
   * since each layer sits at a different point in the model's representational
   * spectrum), and color intensity encodes the selected spectral signal already
   * extracted per-layer (spectral_centroid / spectral_bandwidth / spectral_rolloff).
   * This turns per-turn spectral scalars into a continuous evolving picture.
   */

  import { onMount, onDestroy } from 'svelte';
  import { ZONE_RANGES, ZONE_COLORS, zoneForLayer } from '../../lib/zoneConstants.js';

  export let turns = [];
  export let activeTurnIdx = -1;

  let canvas;
  let ctx;
  let containerEl;
  let hoverInfo = null;

  const SPEC_SIGNALS = [
    { key: 'spectral_centroid', label: 'Centroid' },
    { key: 'spectral_bandwidth', label: 'Bandwidth' },
    { key: 'spectral_rolloff', label: 'Rolloff' },
  ];
  let signalKey = 'spectral_centroid';

  $: availableSignals = SPEC_SIGNALS.filter(s =>
    turns.some(t => t.layer_stats && t.layer_stats.some(ls => ls && ls[s.key] != null))
  );

  // Build a [turn][layer] grid of values
  $: grid = turns.map(t => {
    const row = new Array(80).fill(null);
    if (t.layer_stats) {
      for (let i = 0; i < 80; i++) {
        const stat = t.layer_stats[i];
        row[i] = stat ? stat[signalKey] : null;
      }
    }
    return row;
  });

  $: vrange = (() => {
    let min = Infinity, max = -Infinity;
    for (const row of grid) for (const v of row) {
      if (v != null) { if (v < min) min = v; if (v > max) max = v; }
    }
    if (!isFinite(min)) { min = 0; max = 1; }
    if (max === min) max = min + 1e-9;
    return { min, max };
  })();

  // Perceptual-ish heat colormap: dark navy -> teal (app accent) -> amber -> white-hot
  function heatColor(t) {
    t = Math.max(0, Math.min(1, t));
    const stops = [
      [8, 8, 20],      // near-black navy
      [23, 55, 80],    // deep blue
      [22, 130, 120],  // teal (app accent territory)
      [230, 175, 46],  // amber
      [255, 245, 220], // hot white
    ];
    const n = stops.length - 1;
    const seg = Math.min(n - 1, Math.floor(t * n));
    const localT = t * n - seg;
    const [r0, g0, b0] = stops[seg];
    const [r1, g1, b1] = stops[seg + 1];
    const r = Math.round(r0 + (r1 - r0) * localT);
    const g = Math.round(g0 + (g1 - g0) * localT);
    const b = Math.round(b0 + (b1 - b0) * localT);
    return `rgb(${r},${g},${b})`;
  }

  function draw() {
    if (!ctx || !canvas) return;
    const w = canvas.width, h = canvas.height;
    ctx.fillStyle = '#08080c';
    ctx.fillRect(0, 0, w, h);

    const nTurns = grid.length;
    if (nTurns === 0) return;

    const cellW = w / nTurns;
    const cellH = h / 80;

    for (let ti = 0; ti < nTurns; ti++) {
      const row = grid[ti];
      for (let li = 0; li < 80; li++) {
        const v = row[li];
        if (v == null) continue;
        const t = (v - vrange.min) / (vrange.max - vrange.min);
        ctx.fillStyle = heatColor(t);
        // y=0 is layer 79 (top of tower) so the spectrogram reads bottom(GLU)->top(DA)
        const y = (79 - li) * cellH;
        ctx.fillRect(ti * cellW, y, Math.max(1, cellW), Math.max(1, cellH));
      }
    }

    // Zone boundary lines
    ctx.strokeStyle = 'rgba(255,255,255,0.25)';
    ctx.lineWidth = 1;
    for (const z of ZONE_RANGES) {
      const y = (79 - z.end) * cellH;
      ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
    }

    // Active turn marker
    if (activeTurnIdx >= 0 && activeTurnIdx < nTurns) {
      ctx.strokeStyle = 'rgba(255,255,255,0.85)';
      ctx.lineWidth = 1.5;
      const x = activeTurnIdx * cellW + cellW / 2;
      ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke();
    }
  }

  function resizeAndDraw() {
    if (!canvas || !containerEl) return;
    const rect = containerEl.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.max(1, rect.width * dpr);
    canvas.height = Math.max(1, 140 * dpr);
    ctx = canvas.getContext('2d');
    draw();
  }

  $: if (ctx) draw();
  $: grid, activeTurnIdx, signalKey, (ctx && draw());

  function handleMouseMove(e) {
    if (!canvas || grid.length === 0) return;
    const rect = canvas.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const ti = Math.min(grid.length - 1, Math.max(0, Math.floor((x / rect.width) * grid.length)));
    const li = Math.min(79, Math.max(0, 79 - Math.floor((y / rect.height) * 80)));
    const v = grid[ti]?.[li];
    hoverInfo = { ti, li, v, zone: zoneForLayer(li), x, y };
  }

  function handleMouseLeave() { hoverInfo = null; }

  onMount(() => {
    resizeAndDraw();
    window.addEventListener('resize', resizeAndDraw);
  });
  onDestroy(() => window.removeEventListener('resize', resizeAndDraw));

  function fmtVal(v) {
    if (v == null) return '\u2014';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    return v.toExponential(2);
  }
</script>

<div class="spectrogram-view">
  <div class="spec-header">
    <span class="spec-title">Spectrogram</span>
    <select class="spec-select" bind:value={signalKey}>
      {#each availableSignals.length > 0 ? availableSignals : SPEC_SIGNALS as s}
        <option value={s.key}>{s.label}</option>
      {/each}
    </select>
  </div>

  {#if turns.length === 0}
    <div class="spec-empty">No turns yet — spectrogram fills in as turns accumulate.</div>
  {:else}
    <div class="spec-canvas-wrap" bind:this={containerEl}>
      <canvas
        bind:this={canvas}
        class="spec-canvas"
        on:mousemove={handleMouseMove}
        on:mouseleave={handleMouseLeave}
      ></canvas>
      {#if hoverInfo}
        <div class="spec-tooltip" style="left: {hoverInfo.x + 8}px; top: {hoverInfo.y}px">
          Turn {hoverInfo.ti + 1} · L{hoverInfo.li} ({hoverInfo.zone}) · {fmtVal(hoverInfo.v)}
        </div>
      {/if}
    </div>
    <div class="spec-axis-labels">
      <span>Layer 0 (GLU)</span>
      <span class="spec-axis-mid">\u2194 Turn {turns.length}</span>
      <span>Layer 79 (DA)</span>
    </div>
  {/if}
</div>

<style>
  .spectrogram-view {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .spec-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .spec-title {
    font-size: 10px;
    font-weight: 700;
    color: var(--text-secondary, #ccc);
    text-transform: uppercase;
    letter-spacing: 0.4px;
  }

  .spec-select {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333);
    color: var(--text-secondary, #ccc);
    border-radius: 4px;
    padding: 2px 6px;
    font-size: 10px;
  }

  .spec-canvas-wrap {
    position: relative;
    width: 100%;
    height: 140px;
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    overflow: hidden;
  }

  .spec-canvas {
    width: 100%;
    height: 100%;
    display: block;
    cursor: crosshair;
  }

  .spec-tooltip {
    position: absolute;
    pointer-events: none;
    background: rgba(13, 13, 18, 0.92);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 4px;
    padding: 3px 8px;
    font-size: 10px;
    font-family: monospace;
    color: var(--text-primary, #fff);
    white-space: nowrap;
    z-index: 5;
  }

  .spec-axis-labels {
    display: flex;
    justify-content: space-between;
    font-size: 9px;
    color: var(--text-disabled, #666);
    font-family: monospace;
  }

  .spec-axis-mid {
    color: var(--text-muted, #888);
  }

  .spec-empty {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100px;
    color: var(--text-disabled, #666);
    font-size: 11px;
    text-align: center;
    padding: 12px;
  }
</style>
