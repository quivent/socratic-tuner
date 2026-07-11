<script>
  /**
   * SignalMonitor - Real-time neurotransmitter signal visualization
   *
   * Displays oscilloscope/EEG-style visualization of:
   * - Dopamine (Gold): Insight spikes
   * - GABA (Blue): Clarity levels
   * - Norepinephrine (Red): Focus intensity
   * - Acetylcholine (Green): Learning/retrieval
   * - Serotonin (Purple): Stability
   * - Glutamate (White): Raw activation
   */

  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '../lib/invoke.js';
  import { currentView, currentSignals, signalHistory, isGenerating, streamingActive, currentGenerationSignals, metacognitionMetrics, metacogLevelColors } from '../lib/stores.js';
  import { NEUROTRANSMITTERS, SPECULATIVE_SIGNALS, SIGNAL_ORDER, getSignalGradient, formatSignalValue, getSignalStatus, getSpeculativeGradient } from '../lib/neurotransmitters.js';
  import SpeculativePanel from './signal-monitor/SpeculativePanel.svelte';
  import MetacogOverlay from './signal-monitor/MetacogOverlay.svelte';
  import SignalLegend from './signal-monitor/SignalLegend.svelte';

  export let width = 800;
  export let height = 200;
  export let showLabels = true;
  export let mode = 'oscilloscope'; // 'oscilloscope', 'bars', 'combined'

  let canvas;
  let containerEl;
  let ctx;
  let animationId;
  let dpr = 1;
  let resizeObserver;

  // Inspection state
  let paused = false;          // freeze ring buffers to read a trace
  let hoverX = null;           // logical x of hover cursor (null = none)

  // Signal state
  let signals = {
    dopamine: [],
    gaba: [],
    ne: [],
    ach: [],
    serotonin: [],
    glutamate: []
  };

  // Speculative decoding state
  let speculativeEnabled = false;
  let speculativeSignals = null;
  let showSpeculative = false;

  // GABA gate state
  let gabaGateActive = false;

  // Metacognition state
  let showMetacog = false;

  const maxPoints = 200;
  const signalOrder = SIGNAL_ORDER;

  // Only animate + poll when parent view is visible (discourse or experiments)
  let monitorVisible = false;
  let specInterval = null;

  const unsubView = currentView.subscribe(v => {
    monitorVisible = v === 'discourse' || v === 'experiments';
    if (monitorVisible) {
      if (!animationId && ctx) animate();
      if (!specInterval) startSpecPoll();
    } else {
      if (animationId) { cancelAnimationFrame(animationId); animationId = null; }
      if (specInterval) { clearInterval(specInterval); specInterval = null; }
    }
  });

  function startSpecPoll() {
    specInterval = setInterval(async () => {
      if (speculativeEnabled) {
        try {
          const signals = await invoke('get_speculative_signals');
          if (signals) speculativeSignals = signals;
        } catch (e) {}
      }
    }, 1000);
  }

  function setupCanvas() {
    if (!canvas) return;
    dpr = window.devicePixelRatio || 1;
    // Backing store at physical resolution, CSS box in logical px → crisp on Retina.
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    canvas.style.width = width + 'px';
    canvas.style.height = height + 'px';
    ctx = canvas.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }

  onMount(async () => {
    setupCanvas();

    // Responsive: fill available container width, re-init backing store on resize.
    if (typeof ResizeObserver !== 'undefined' && containerEl) {
      resizeObserver = new ResizeObserver((entries) => {
        for (const entry of entries) {
          const avail = Math.max(320, Math.floor(entry.contentRect.width) - 24);
          if (avail && Math.abs(avail - width) > 1) {
            width = avail;
            setupCanvas();
          }
        }
      });
      resizeObserver.observe(containerEl);
    }

    if (monitorVisible) animate();

    try {
      const config = await invoke('get_speculative_config');
      speculativeEnabled = config.enabled;
    } catch (e) {
      console.warn('Could not get speculative config:', e);
    }

    if (monitorVisible) startSpecPoll();
  });

  onDestroy(() => {
    if (animationId) cancelAnimationFrame(animationId);
    if (specInterval) clearInterval(specInterval);
    if (resizeObserver) resizeObserver.disconnect();
    unsubView();
  });

  // Update signals from store (skip while paused so a trace can be inspected)
  $: if ($currentSignals && !paused) {
    for (const nt of signalOrder) {
      signals[nt].push($currentSignals[nt] || 0);
      if (signals[nt].length > maxPoints) {
        signals[nt].shift();
      }
    }
  }

  // Accessible text summary of the latest signal values for screen readers.
  $: ariaSummary = 'Neural signal monitor. ' + signalOrder.map(nt => {
    const v = signals[nt][signals[nt].length - 1] || 0;
    return `${NEUROTRANSMITTERS[nt].name} ${v.toFixed(2)}`;
  }).join(', ') + '.';

  function handleHover(e) {
    const rect = canvas.getBoundingClientRect();
    hoverX = e.clientX - rect.left;
  }
  function clearHover() {
    hoverX = null;
  }

  function animate() {
    draw();
    animationId = requestAnimationFrame(animate);
  }

  function draw() {
    if (!ctx) return;

    // Clear canvas
    ctx.fillStyle = '#0a0a0f';
    ctx.fillRect(0, 0, width, height);

    // Draw grid
    drawGrid();

    if (mode === 'oscilloscope' || mode === 'combined') {
      drawOscilloscope();
    }

    if (mode === 'bars' || mode === 'combined') {
      drawBars();
    }

    // Draw current values
    if (showLabels) {
      drawLabels();
    }

    // Draw GABA gate indicator overlay
    drawGabaGateIndicator();

    // Draw hover cursor + per-signal readout (oscilloscope inspection)
    drawHoverReadout();
  }

  function drawHoverReadout() {
    if (hoverX == null || mode === 'bars') return;

    // Map hover x → sample index in the ring buffer.
    const frac = Math.min(1, Math.max(0, hoverX / width));
    const idx = Math.round(frac * maxPoints);
    const trackHeight = height / signalOrder.length;

    // Vertical cursor line.
    ctx.save();
    ctx.strokeStyle = 'rgba(255,255,255,0.35)';
    ctx.lineWidth = 1;
    ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.moveTo(hoverX, 0);
    ctx.lineTo(hoverX, height);
    ctx.stroke();
    ctx.setLineDash([]);

    // Dot on each trace at the cursor + collect values.
    const rows = [];
    signalOrder.forEach((nt, trackIdx) => {
      const data = signals[nt];
      if (!data.length) return;
      const di = Math.min(data.length - 1, idx);
      const value = data[di] ?? 0;
      const yBase = trackIdx * trackHeight + trackHeight / 2;
      const y = yBase - value * trackHeight * 0.4;
      const { color } = NEUROTRANSMITTERS[nt];
      ctx.fillStyle = color;
      ctx.beginPath();
      ctx.arc(hoverX, y, 2.5, 0, Math.PI * 2);
      ctx.fill();
      rows.push({ nt, color, value });
    });

    // Tooltip box (flips to the left if near the right edge).
    const boxW = 96;
    const boxH = rows.length * 14 + 8;
    let bx = hoverX + 8;
    if (bx + boxW > width) bx = hoverX - boxW - 8;
    const by = 6;
    ctx.fillStyle = 'rgba(10,10,15,0.9)';
    ctx.strokeStyle = 'rgba(255,255,255,0.15)';
    ctx.lineWidth = 1;
    ctx.fillRect(bx, by, boxW, boxH);
    ctx.strokeRect(bx, by, boxW, boxH);
    ctx.font = 'bold 10px monospace';
    ctx.textAlign = 'left';
    rows.forEach((r, i) => {
      const ry = by + 14 + i * 14;
      ctx.fillStyle = r.color;
      ctx.fillText(NEUROTRANSMITTERS[r.nt].shortName, bx + 6, ry);
      ctx.fillStyle = '#fff';
      ctx.fillText(r.value.toFixed(3), bx + 48, ry);
    });
    ctx.restore();
  }

  function drawGrid() {
    const trackHeight = height / signalOrder.length;

    ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
    ctx.lineWidth = 1;

    for (let x = 0; x < width; x += 100) {
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, height);
      ctx.stroke();
    }

    for (let i = 0; i <= signalOrder.length; i++) {
      const y = i * trackHeight;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(width, y);
      ctx.stroke();
    }

    ctx.strokeStyle = 'rgba(255, 255, 255, 0.03)';

    for (let x = 25; x < width; x += 25) {
      if (x % 100 !== 0) {
        ctx.beginPath();
        ctx.moveTo(x, 0);
        ctx.lineTo(x, height);
        ctx.stroke();
      }
    }

    for (let i = 0; i < signalOrder.length; i++) {
      const y = i * trackHeight + trackHeight / 2;
      ctx.setLineDash([2, 4]);
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(width, y);
      ctx.stroke();
      ctx.setLineDash([]);
    }

    ctx.fillStyle = 'rgba(255, 255, 255, 0.3)';
    ctx.font = '8px monospace';
    for (let i = 0; i < signalOrder.length; i++) {
      const y = i * trackHeight;
      ctx.fillText('1.0', 2, y + 10);
      ctx.fillText('0.5', 2, y + trackHeight / 2 + 3);
      ctx.fillText('0.0', 2, y + trackHeight - 4);
    }
  }

  function drawOscilloscope() {
    const trackHeight = height / signalOrder.length;

    signalOrder.forEach((nt, trackIdx) => {
      const data = signals[nt];
      const { color, colorRGB } = NEUROTRANSMITTERS[nt];
      const yBase = trackIdx * trackHeight + trackHeight / 2;

      if (data.length > 1) {
        for (let trailOffset = 3; trailOffset >= 1; trailOffset--) {
          ctx.beginPath();
          ctx.strokeStyle = `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, ${0.1 / trailOffset})`;
          ctx.lineWidth = 3 - trailOffset;

          for (let i = trailOffset; i < data.length; i++) {
            const x = (i / maxPoints) * width;
            const prevY = yBase - (data[i - trailOffset] * trackHeight * 0.4);

            if (i === trailOffset) {
              ctx.moveTo(x, prevY);
            } else {
              ctx.lineTo(x, prevY);
            }
          }
          ctx.stroke();
        }
      }

      ctx.beginPath();
      ctx.strokeStyle = color;
      ctx.lineWidth = 2.5;
      ctx.shadowBlur = 15;
      ctx.shadowColor = color;

      for (let i = 0; i < data.length; i++) {
        const x = (i / maxPoints) * width;
        const y = yBase - (data[i] * trackHeight * 0.4);

        if (i === 0) {
          ctx.moveTo(x, y);
        } else {
          const prevX = ((i - 1) / maxPoints) * width;
          const prevY = yBase - (data[i - 1] * trackHeight * 0.4);
          const cpX = (prevX + x) / 2;
          const cpY = (prevY + y) / 2;
          ctx.quadraticCurveTo(prevX, prevY, cpX, cpY);
        }
      }

      ctx.stroke();

      if (data.length > 1) {
        ctx.shadowBlur = 0;
        ctx.beginPath();
        ctx.moveTo(0, yBase);

        for (let i = 0; i < data.length; i++) {
          const x = (i / maxPoints) * width;
          const y = yBase - (data[i] * trackHeight * 0.4);
          ctx.lineTo(x, y);
        }

        ctx.lineTo(((data.length - 1) / maxPoints) * width, yBase);
        ctx.closePath();

        const gradient = ctx.createLinearGradient(0, yBase - trackHeight / 2, 0, yBase);
        gradient.addColorStop(0, `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, 0.35)`);
        gradient.addColorStop(0.5, `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, 0.15)`);
        gradient.addColorStop(1, `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, 0.05)`);
        ctx.fillStyle = gradient;
        ctx.fill();
      }

      ctx.shadowBlur = 0;

      ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
      ctx.fillRect(30, trackIdx * trackHeight + 3, 40, 14);

      ctx.fillStyle = color;
      ctx.font = 'bold 11px monospace';
      ctx.fillText(NEUROTRANSMITTERS[nt].shortName, 35, trackIdx * trackHeight + 14);

      if (data.length > 0) {
        const currentValue = data[data.length - 1];
        const currentY = yBase - (currentValue * trackHeight * 0.4);

        ctx.shadowBlur = 10;
        ctx.shadowColor = color;
        ctx.fillStyle = color;
        ctx.beginPath();
        ctx.arc(width - 10, currentY, 3, 0, Math.PI * 2);
        ctx.fill();
        ctx.shadowBlur = 0;
      }
    });
  }

  function drawBars() {
    const barWidth = 60;
    const barSpacing = 20;
    const startX = mode === 'combined' ? width - (signalOrder.length * (barWidth + barSpacing)) - 20 : 50;
    const maxBarHeight = height - 40;

    signalOrder.forEach((nt, idx) => {
      const { color, colorRGB } = NEUROTRANSMITTERS[nt];
      const x = startX + idx * (barWidth + barSpacing);
      const value = signals[nt][signals[nt].length - 1] || 0;
      const barHeight = value * maxBarHeight;

      ctx.fillStyle = 'rgba(255, 255, 255, 0.05)';
      ctx.fillRect(x, 20, barWidth, maxBarHeight);

      const gradient = ctx.createLinearGradient(x, height - 20 - barHeight, x, height - 20);
      gradient.addColorStop(0, color);
      gradient.addColorStop(1, `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, 0.5)`);
      ctx.fillStyle = gradient;
      ctx.fillRect(x, height - 20 - barHeight, barWidth, barHeight);

      if (value > 0.7) {
        ctx.shadowBlur = 20;
        ctx.shadowColor = color;
        ctx.fillRect(x, height - 20 - barHeight, barWidth, barHeight);
        ctx.shadowBlur = 0;
      }

      ctx.fillStyle = color;
      ctx.font = 'bold 10px monospace';
      ctx.textAlign = 'center';
      ctx.fillText(NEUROTRANSMITTERS[nt].shortName, x + barWidth / 2, height - 5);

      ctx.fillStyle = 'white';
      ctx.font = '9px monospace';
      ctx.fillText(formatSignalValue(value, 2), x + barWidth / 2, height - 25 - barHeight);
    });

    // Reset text alignment so it does not leak into oscilloscope/label draws.
    ctx.textAlign = 'left';
  }

  function drawLabels() {
    const labelX = width - 120;
    let labelY = 15;

    ctx.font = 'bold 11px monospace';

    signalOrder.forEach(nt => {
      const { color, shortName } = NEUROTRANSMITTERS[nt];
      const value = signals[nt][signals[nt].length - 1] || 0;
      const status = getSignalStatus(nt, value);

      ctx.fillStyle = color;
      ctx.fillText(`${shortName}: ${formatSignalValue(value, 3)}`, labelX, labelY);

      ctx.fillStyle = status === 'High' ? color : (status === 'Low' ? '#666' : '#999');
      ctx.fillText(status, labelX + 80, labelY);

      labelY += 14;
    });
  }

  function cycleMode() {
    const modes = ['oscilloscope', 'bars', 'combined'];
    const currentIdx = modes.indexOf(mode);
    mode = modes[(currentIdx + 1) % modes.length];
  }

  $: {
    const gabaValue = signals.gaba[signals.gaba.length - 1] || 0;
    gabaGateActive = gabaValue > 0.7;
  }

  function drawGabaGateIndicator() {
    if (!gabaGateActive) return;

    ctx.strokeStyle = '#4169E1';
    ctx.lineWidth = 3;
    ctx.shadowBlur = 15;
    ctx.shadowColor = '#4169E1';

    const pulseAlpha = 0.5 + 0.3 * Math.sin(Date.now() / 500);
    ctx.globalAlpha = pulseAlpha;

    ctx.beginPath();
    ctx.rect(2, 2, width - 4, height - 4);
    ctx.stroke();

    ctx.globalAlpha = 1;
    ctx.shadowBlur = 0;

    ctx.fillStyle = 'rgba(65, 105, 225, 0.9)';
    ctx.fillRect(width - 90, 5, 85, 20);

    ctx.fillStyle = '#fff';
    ctx.font = 'bold 11px monospace';
    ctx.fillText('\u{1F30A} GABA GATE', width - 85, 18);
  }
</script>

<div class="signal-monitor" bind:this={containerEl}>
  <div class="header">
    <h3>Neural Signal Monitor</h3>
    <div class="controls">
      <button class="mode-btn" on:click={cycleMode}>
        {mode === 'oscilloscope' ? 'Scope' : mode === 'bars' ? 'Bars' : 'Combined'}
      </button>
      <button
        class="mode-btn freeze-btn"
        class:active={paused}
        on:click={() => paused = !paused}
        title="Freeze the trace to inspect values"
      >
        {paused ? 'Frozen' : 'Freeze'}
      </button>
      {#if speculativeEnabled}
        <button
          class="mode-btn speculative-btn"
          class:active={showSpeculative}
          on:click={() => showSpeculative = !showSpeculative}
        >
          Speculative
        </button>
      {/if}
      <button
        class="mode-btn metacog-btn"
        class:active={showMetacog}
        on:click={() => showMetacog = !showMetacog}
      >
        Metacog
      </button>
      {#if $streamingActive}
        <span class="generating streaming">STREAMING</span>
        <span class="token-count">{$currentGenerationSignals.length} tokens</span>
      {:else if $isGenerating}
        <span class="generating">LIVE</span>
      {/if}
    </div>
  </div>

  <canvas
    bind:this={canvas}
    class="canvas"
    on:mousemove={handleHover}
    on:mouseleave={clearHover}
  />

  {#if paused}
    <div class="freeze-hint">Trace frozen — hover to read values</div>
  {/if}

  <SignalLegend {signalOrder} />

  {#if speculativeEnabled && showSpeculative && speculativeSignals}
    <SpeculativePanel {speculativeSignals} />
  {/if}

  {#if showMetacog}
    <MetacogOverlay />
  {/if}
</div>

<style>
  .signal-monitor {
    background: var(--bg-secondary);
    border: 1px solid var(--border-primary);
    border-radius: 8px;
    padding: 12px;
    width: 100%;
    box-sizing: border-box;
  }

  .canvas { cursor: crosshair; }

  .freeze-btn.active {
    background: var(--accent-primary, #4169E1);
    color: #0a0a0f;
    border-color: var(--accent-primary, #4169E1);
  }

  .freeze-hint {
    margin-top: 6px;
    font-size: 10px;
    color: var(--text-disabled);
    font-family: monospace;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  h3 {
    margin: 0;
    font-size: 14px;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .controls {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .mode-btn {
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    color: var(--text-muted);
    padding: 4px 10px;
    border-radius: 4px;
    font-size: 11px;
    cursor: pointer;
    text-transform: uppercase;
  }

  .mode-btn:hover {
    background: var(--border-muted);
    color: var(--text-primary);
  }

  .generating {
    color: var(--accent-error);
    font-size: 10px;
    font-weight: bold;
    animation: pulse 1s infinite;
  }

  .generating.streaming {
    color: var(--accent-primary);
  }

  .token-count {
    color: var(--text-disabled);
    font-size: 9px;
    margin-left: 6px;
    font-family: monospace;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
  }

  .canvas {
    border-radius: 4px;
    display: block;
  }

  .speculative-btn.active {
    background: #FFD700;
    color: #0a0a0f;
    border-color: #FFD700;
  }

  .metacog-btn.active {
    background: #9B59B6;
    color: #fff;
    border-color: #9B59B6;
  }
</style>
