<script>
  /**
   * OscilloscopeTrace.svelte — CRT-phosphor-style waveform display
   *
   * Iteration 2 research note (oscilloscope / digital phosphor technology):
   * Analog scopes draw a beam across phosphor that fades over a fraction of a
   * second (afterglow/persistence). Digital Phosphor Oscilloscopes (DPO) emulate
   * this by rasterizing each sweep into a decaying intensity buffer — recent
   * sweeps glow bright, older ones fade — which lets you see the *history* and
   * *density* of a waveform, not just its current value (useful for spotting
   * jitter / eye patterns). We apply the same idea here: X = layer 0-79 (the
   * "sweep"), Y = selected signal value, and each turn is one sweep. A decaying
   * phosphor buffer keeps recent turns' traces glowing on screen as translucent
   * ghosts behind the current bright trace, so drift/instability across turns
   * becomes visible at a glance instead of requiring turn-by-turn navigation.
   */

  import { onMount, onDestroy, afterUpdate } from 'svelte';
  import { ZONE_COLORS, ZONE_RANGES, zoneForLayer } from '../../lib/zoneConstants.js';

  export let turns = [];          // full turn history (for phosphor trail)
  export let activeTurnIdx = -1;
  export let selectedSignal = 'mean';
  export let selectedLayer = null;
  export let accentColor = '#4ade80';

  let canvas;
  let ctx;
  let dpr = 1;
  let raf;

  const TRAIL_LEN = 6; // how many past turns leave a phosphor ghost

  function extractSeries(turn, signal) {
    if (!turn || !turn.layer_stats) return null;
    const arr = new Array(80).fill(null);
    for (let i = 0; i < 80; i++) {
      const stat = turn.layer_stats[i];
      arr[i] = stat ? stat[signal] : null;
    }
    return arr;
  }

  function resize() {
    if (!canvas) return;
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    const rect = canvas.getBoundingClientRect();
    canvas.width = Math.max(1, rect.width * dpr);
    canvas.height = Math.max(1, rect.height * dpr);
    ctx = canvas.getContext('2d');
  }

  function draw() {
    if (!ctx || !canvas) { raf = requestAnimationFrame(draw); return; }
    const w = canvas.width, h = canvas.height;

    // Background — near-black with a very subtle scanline vignette (CRT feel)
    ctx.fillStyle = '#050507';
    ctx.fillRect(0, 0, w, h);

    // Grid — like a scope's graticule (10 divisions)
    ctx.strokeStyle = 'rgba(255,255,255,0.06)';
    ctx.lineWidth = 1;
    for (let i = 1; i < 10; i++) {
      const x = (w / 10) * i;
      ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke();
    }
    for (let i = 1; i < 6; i++) {
      const y = (h / 6) * i;
      ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
    }
    // Center line brighter (zero/reference)
    ctx.strokeStyle = 'rgba(255,255,255,0.12)';
    ctx.beginPath(); ctx.moveTo(0, h / 2); ctx.lineTo(w, h / 2); ctx.stroke();

    if (activeTurnIdx < 0 || turns.length === 0) {
      raf = requestAnimationFrame(draw);
      return;
    }

    // Determine global min/max across visible trail for consistent scaling
    const trailIdxs = [];
    for (let k = TRAIL_LEN; k >= 0; k--) {
      const idx = activeTurnIdx - k;
      if (idx >= 0) trailIdxs.push(idx);
    }

    let vmin = Infinity, vmax = -Infinity;
    const seriesCache = [];
    for (const idx of trailIdxs) {
      const s = extractSeries(turns[idx], selectedSignal);
      seriesCache.push(s);
      if (s) for (const v of s) {
        if (v != null) { if (v < vmin) vmin = v; if (v > vmax) vmax = v; }
      }
    }
    if (!isFinite(vmin)) { vmin = 0; vmax = 1; }
    if (vmax === vmin) vmax = vmin + 1e-9;

    const xForLayer = (layer) => (layer / 79) * w;
    const yForVal = (v) => {
      const t = (v - vmin) / (vmax - vmin);
      return h - t * h * 0.86 - h * 0.07; // 7% margin top/bottom
    };

    // Zone-colored background bands (ties trace back to zone identity)
    for (const z of ZONE_RANGES) {
      const x0 = xForLayer(z.start);
      const x1 = xForLayer(z.end);
      ctx.fillStyle = ZONE_COLORS[z.name] + '14';
      ctx.fillRect(x0, 0, x1 - x0, h);
    }

    // Draw phosphor trail — oldest = dimmest/coolest, newest = brightest
    trailIdxs.forEach((idx, order) => {
      const series = seriesCache[order];
      if (!series) return;
      const isCurrent = idx === activeTurnIdx;
      const age = trailIdxs.length - 1 - order; // 0 = current
      const alpha = isCurrent ? 1 : Math.max(0.05, 0.38 * Math.pow(0.55, age));

      ctx.save();
      if (isCurrent) {
        ctx.shadowColor = accentColor;
        ctx.shadowBlur = 8 * dpr;
      }
      ctx.strokeStyle = accentColor;
      ctx.globalAlpha = alpha;
      ctx.lineWidth = isCurrent ? 2 * dpr : 1 * dpr;
      ctx.beginPath();
      let started = false;
      for (let i = 0; i < 80; i++) {
        const v = series[i];
        if (v == null) continue;
        const x = xForLayer(i);
        const y = yForVal(v);
        if (!started) { ctx.moveTo(x, y); started = true; }
        else ctx.lineTo(x, y);
      }
      ctx.stroke();
      ctx.restore();

      // Iteration 6: spike markers on the current sweep — layer-axis z-score.
      // Flags layers whose value deviates sharply from this turn's own mean,
      // the same "beyond N std-dev from baseline" idea used for ERP artifact/
      // spike flagging, but applied along the layer axis instead of the turn axis.
      if (isCurrent) {
        const valid = series.filter(v => v != null);
        if (valid.length >= 8) {
          const mean = valid.reduce((a, b) => a + b, 0) / valid.length;
          const variance = valid.reduce((a, v) => a + (v - mean) ** 2, 0) / valid.length;
          const std = Math.sqrt(variance);
          if (std > 1e-12) {
            for (let i = 0; i < 80; i++) {
              const v = series[i];
              if (v == null) continue;
              const z = (v - mean) / std;
              if (Math.abs(z) < 2.2) continue;
              const x = xForLayer(i);
              const y = yForVal(v);
              const up = z > 0;
              ctx.save();
              ctx.fillStyle = up ? '#4ade80' : '#f87171';
              ctx.shadowColor = ctx.fillStyle;
              ctx.shadowBlur = 6 * dpr;
              ctx.beginPath();
              const s = 4 * dpr;
              if (up) {
                ctx.moveTo(x, y - s * 1.6); ctx.lineTo(x - s, y - s * 0.2); ctx.lineTo(x + s, y - s * 0.2);
              } else {
                ctx.moveTo(x, y + s * 1.6); ctx.lineTo(x - s, y + s * 0.2); ctx.lineTo(x + s, y + s * 0.2);
              }
              ctx.closePath();
              ctx.fill();
              ctx.restore();
            }
          }
        }
      }
    });

    // Selected layer marker
    if (selectedLayer != null) {
      const x = xForLayer(selectedLayer);
      ctx.strokeStyle = 'rgba(255,255,255,0.5)';
      ctx.setLineDash([3 * dpr, 3 * dpr]);
      ctx.lineWidth = 1;
      ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke();
      ctx.setLineDash([]);
    }

    raf = requestAnimationFrame(draw);
  }

  onMount(() => {
    resize();
    draw();
    window.addEventListener('resize', resize);
  });

  onDestroy(() => {
    window.removeEventListener('resize', resize);
    if (raf) cancelAnimationFrame(raf);
  });
</script>

<div class="scope-panel">
  <div class="scope-header">
    <span class="scope-title">Phosphor Trace</span>
    <span class="scope-hint">{Math.min(TRAIL_LEN + 1, Math.max(0, activeTurnIdx + 1))} sweeps</span>
  </div>
  <canvas bind:this={canvas} class="scope-canvas"></canvas>
</div>

<style>
  .scope-panel {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .scope-header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }

  .scope-title {
    font-size: 10px;
    font-weight: 700;
    color: var(--text-secondary, #ccc);
    text-transform: uppercase;
    letter-spacing: 0.4px;
  }

  .scope-hint {
    font-size: 9px;
    color: var(--text-disabled, #666);
    font-family: monospace;
  }

  .scope-canvas {
    width: 100%;
    height: 110px;
    display: block;
    border-radius: 4px;
  }
</style>
