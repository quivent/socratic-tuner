<script>
  /**
   * CorrelationHeatmap.svelte — Canvas-rendered cross-signal correlation matrix
   */

  import { onMount, tick } from 'svelte';

  export let layerData = [];

  let canvasEl;

  // Signal definitions we correlate (must have data)
  const ALL_SIGNALS = [
    { key: 'mean',             label: 'KV' },
    { key: 'residual_norm',    label: 'RNrm' },
    { key: 'residual_cosine',  label: 'RCos' },
    { key: 'rms_scale',        label: 'RMS' },
    { key: 'attn_entropy',     label: 'AE' },
    { key: 'q_proj_norm',      label: 'QN' },
    { key: 'q_k_cosine',       label: 'QK' },
    { key: 'gate_sparsity',    label: 'GS' },
    { key: 'logit_confidence', label: 'LC' },
    { key: 'entropy_lens',     label: 'EL' },
    { key: 'spectral_centroid',label: 'SC' },
    { key: 'spectral_bandwidth',label:'SB' },
    { key: 'spectral_rolloff', label: 'SR' },
  ];

  $: signals = ALL_SIGNALS.filter(s =>
    layerData.filter(l => l[s.key] != null).length >= 3
  );

  // Compute Pearson correlation matrix
  function pearson(xs, ys) {
    const n = xs.length;
    if (n < 2) return 0;
    const mx = xs.reduce((a, b) => a + b, 0) / n;
    const my = ys.reduce((a, b) => a + b, 0) / n;
    let num = 0, dx2 = 0, dy2 = 0;
    for (let i = 0; i < n; i++) {
      const dx = xs[i] - mx;
      const dy = ys[i] - my;
      num += dx * dy;
      dx2 += dx * dx;
      dy2 += dy * dy;
    }
    const denom = Math.sqrt(dx2 * dy2);
    return denom < 1e-12 ? 0 : num / denom;
  }

  $: matrix = (() => {
    // Pairwise Pearson: only include layers where BOTH signals are non-null
    return signals.map((si, i) =>
      signals.map((sj, j) => {
        if (i === j) return 1.0;
        const pairs = [];
        for (const l of layerData) {
          const a = l[si.key], b = l[sj.key];
          if (a != null && b != null) pairs.push([a, b]);
        }
        if (pairs.length < 3) return 0;
        return pearson(pairs.map(p => p[0]), pairs.map(p => p[1]));
      })
    );
  })();

  // Tooltip
  let hoverInfo = null;

  function corrToColor(v) {
    if (v >= 0) {
      const t = v;
      const r = Math.round(255 - t * 200);
      const g = Math.round(255 - t * 130);
      const b = Math.round(255);
      return `rgb(${r},${g},${b})`;
    } else {
      const t = -v;
      const r = Math.round(255);
      const g = Math.round(255 - t * 180);
      const b = Math.round(255 - t * 180);
      return `rgb(${r},${g},${b})`;
    }
  }

  // Canvas rendering
  const CELL = 22;
  const LABEL_W = 34;

  function draw() {
    if (!canvasEl || signals.length === 0) return;
    const ctx = canvasEl.getContext('2d');
    const n = signals.length;
    const w = LABEL_W + n * CELL;
    const h = LABEL_W + n * CELL;
    canvasEl.width = w;
    canvasEl.height = h;

    ctx.fillStyle = '#0d0d12';
    ctx.fillRect(0, 0, w, h);

    // Column labels (top)
    ctx.save();
    ctx.font = '9px monospace';
    ctx.fillStyle = '#888';
    ctx.textAlign = 'center';
    for (let j = 0; j < n; j++) {
      ctx.fillText(signals[j].label, LABEL_W + j * CELL + CELL / 2, LABEL_W - 4);
    }
    ctx.restore();

    // Row labels + cells
    for (let i = 0; i < n; i++) {
      // Row label
      ctx.font = '9px monospace';
      ctx.fillStyle = '#888';
      ctx.textAlign = 'right';
      ctx.fillText(signals[i].label, LABEL_W - 4, LABEL_W + i * CELL + CELL / 2 + 3);

      for (let j = 0; j < n; j++) {
        const val = matrix[i]?.[j] ?? 0;
        const x = LABEL_W + j * CELL;
        const y = LABEL_W + i * CELL;

        ctx.fillStyle = corrToColor(val);
        ctx.globalAlpha = Math.abs(val) * 0.8 + 0.1;
        ctx.fillRect(x + 1, y + 1, CELL - 2, CELL - 2);
        ctx.globalAlpha = 1;

        // Cell border
        ctx.strokeStyle = '#1a1a24';
        ctx.lineWidth = 0.5;
        ctx.strokeRect(x + 1, y + 1, CELL - 2, CELL - 2);
      }
    }
  }

  // Redraw only when matrix or signals change (not on tooltip hover)
  $: if (canvasEl && matrix && signals) { tick().then(draw); }
  onMount(draw);

  let hoverRafPending = false;
  let pendingHoverEvent = null;

  function handleCanvasMove(e) {
    pendingHoverEvent = e;
    if (hoverRafPending) return;
    hoverRafPending = true;
    requestAnimationFrame(processCanvasHover);
  }

  function processCanvasHover() {
    hoverRafPending = false;
    const e = pendingHoverEvent;
    if (!e || !canvasEl || signals.length === 0) return;
    const rect = canvasEl.getBoundingClientRect();
    const scaleX = canvasEl.width / rect.width;
    const scaleY = canvasEl.height / rect.height;
    const mx = (e.clientX - rect.left) * scaleX;
    const my = (e.clientY - rect.top) * scaleY;

    const col = Math.floor((mx - LABEL_W) / CELL);
    const row = Math.floor((my - LABEL_W) / CELL);

    if (col >= 0 && col < signals.length && row >= 0 && row < signals.length) {
      hoverInfo = {
        x: e.clientX - rect.left,
        y: e.clientY - rect.top,
        label: `${signals[row].label} \u00d7 ${signals[col].label}`,
        value: matrix[row]?.[col]?.toFixed(3) ?? '?',
      };
    } else {
      hoverInfo = null;
    }
  }
</script>

<div class="correlation-heatmap">
  <div class="ch-header">
    <span class="ch-title">Cross-Signal Correlation</span>
    <span class="ch-count">{signals.length} signals</span>
  </div>

  <div class="ch-canvas-wrap">
    <canvas
      bind:this={canvasEl}
      class="ch-canvas"
      on:mousemove={handleCanvasMove}
      on:mouseleave={() => hoverInfo = null}
      aria-label="Cross-signal Pearson correlation matrix"
    ></canvas>

    {#if hoverInfo}
      <div
        class="ch-tooltip"
        style="left: {hoverInfo.x + 10}px; top: {hoverInfo.y - 20}px"
      >
        {hoverInfo.label}: <strong>{hoverInfo.value}</strong>
      </div>
    {/if}
  </div>

  <!-- Legend -->
  <div class="ch-legend">
    <span style="color: {corrToColor(-1)}">-1</span>
    <div class="ch-gradient"></div>
    <span style="color: {corrToColor(1)}">+1</span>
  </div>
</div>

<style>
  .correlation-heatmap {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 10px;
  }

  .ch-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 6px;
  }

  .ch-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-secondary, #ccc);
  }

  .ch-count {
    font-size: 9px;
    color: var(--text-disabled, #666);
  }

  .ch-canvas-wrap {
    position: relative;
    overflow: hidden;
  }

  .ch-canvas {
    width: 100%;
    height: auto;
    display: block;
    image-rendering: pixelated;
  }

  .ch-tooltip {
    position: absolute;
    pointer-events: none;
    background: rgba(13, 13, 18, 0.92);
    border: 1px solid #333;
    border-radius: 3px;
    padding: 3px 8px;
    font-size: 10px;
    font-family: monospace;
    color: #fff;
    white-space: nowrap;
    z-index: 10;
  }

  .ch-legend {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    margin-top: 6px;
    font-size: 9px;
    font-family: monospace;
  }

  .ch-gradient {
    width: 80px;
    height: 8px;
    border-radius: 4px;
    background: linear-gradient(to right, rgb(255, 75, 75), rgb(255, 255, 255), rgb(55, 55, 255));
  }
</style>
