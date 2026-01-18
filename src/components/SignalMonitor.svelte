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
  import { invoke } from '@tauri-apps/api/core';
  import { currentSignals, signalHistory, isGenerating } from '../lib/stores.js';
  import { NEUROTRANSMITTERS, SPECULATIVE_SIGNALS, getSignalGradient, formatSignalValue, getSignalStatus, getSpeculativeGradient } from '../lib/neurotransmitters.js';

  export let width = 800;
  export let height = 200;
  export let showLabels = true;
  export let mode = 'oscilloscope'; // 'oscilloscope', 'bars', 'combined'

  let canvas;
  let ctx;
  let animationId;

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

  const maxPoints = 200;
  const signalOrder = ['dopamine', 'gaba', 'ne', 'ach', 'serotonin', 'glutamate'];
  const speculativeOrder = ['kl_divergence', 'rejection_rate', 'acceptance_streak', 'confidence_delta'];

  onMount(async () => {
    ctx = canvas.getContext('2d');
    animate();

    // Check if speculative decoding is enabled
    try {
      const config = await invoke('get_speculative_config');
      speculativeEnabled = config.enabled;
    } catch (e) {
      console.warn('Could not get speculative config:', e);
    }

    // Poll for speculative signals when enabled
    const checkSpeculative = setInterval(async () => {
      if (speculativeEnabled) {
        try {
          const signals = await invoke('get_speculative_signals');
          if (signals) {
            speculativeSignals = signals;
          }
        } catch (e) {
          console.warn('Could not get speculative signals:', e);
        }
      }
    }, 1000);

    return () => clearInterval(checkSpeculative);
  });

  onDestroy(() => {
    if (animationId) {
      cancelAnimationFrame(animationId);
    }
  });

  // Update signals from store
  $: if ($currentSignals) {
    for (const nt of signalOrder) {
      signals[nt].push($currentSignals[nt] || 0);
      if (signals[nt].length > maxPoints) {
        signals[nt].shift();
      }
    }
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
  }

  function drawGrid() {
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.05)';
    ctx.lineWidth = 1;

    // Vertical lines
    for (let x = 0; x < width; x += 50) {
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, height);
      ctx.stroke();
    }

    // Horizontal lines
    for (let y = 0; y < height; y += 30) {
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(width, y);
      ctx.stroke();
    }
  }

  function drawOscilloscope() {
    const trackHeight = height / signalOrder.length;

    signalOrder.forEach((nt, trackIdx) => {
      const data = signals[nt];
      const { color, colorRGB } = NEUROTRANSMITTERS[nt];
      const yBase = trackIdx * trackHeight + trackHeight / 2;

      // Draw signal line
      ctx.beginPath();
      ctx.strokeStyle = color;
      ctx.lineWidth = 2;

      // Glow effect
      ctx.shadowBlur = 10;
      ctx.shadowColor = color;

      for (let i = 0; i < data.length; i++) {
        const x = (i / maxPoints) * width;
        const y = yBase - (data[i] * trackHeight * 0.4);

        if (i === 0) {
          ctx.moveTo(x, y);
        } else {
          ctx.lineTo(x, y);
        }
      }

      ctx.stroke();

      // Fill under the line with gradient
      if (data.length > 1) {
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
        gradient.addColorStop(0, `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, 0.3)`);
        gradient.addColorStop(1, `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, 0.05)`);
        ctx.fillStyle = gradient;
        ctx.fill();
      }

      ctx.shadowBlur = 0;

      // Draw track separator
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.1)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(0, trackIdx * trackHeight);
      ctx.lineTo(width, trackIdx * trackHeight);
      ctx.stroke();

      // Draw track label
      ctx.fillStyle = color;
      ctx.font = 'bold 10px monospace';
      ctx.fillText(NEUROTRANSMITTERS[nt].shortName, 5, trackIdx * trackHeight + 12);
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

      // Bar background
      ctx.fillStyle = 'rgba(255, 255, 255, 0.05)';
      ctx.fillRect(x, 20, barWidth, maxBarHeight);

      // Active bar with gradient
      const gradient = ctx.createLinearGradient(x, height - 20 - barHeight, x, height - 20);
      gradient.addColorStop(0, color);
      gradient.addColorStop(1, `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, 0.5)`);
      ctx.fillStyle = gradient;
      ctx.fillRect(x, height - 20 - barHeight, barWidth, barHeight);

      // Glow effect on high values
      if (value > 0.7) {
        ctx.shadowBlur = 20;
        ctx.shadowColor = color;
        ctx.fillRect(x, height - 20 - barHeight, barWidth, barHeight);
        ctx.shadowBlur = 0;
      }

      // Label
      ctx.fillStyle = color;
      ctx.font = 'bold 10px monospace';
      ctx.textAlign = 'center';
      ctx.fillText(NEUROTRANSMITTERS[nt].shortName, x + barWidth / 2, height - 5);

      // Value
      ctx.fillStyle = 'white';
      ctx.font = '9px monospace';
      ctx.fillText(formatSignalValue(value, 2), x + barWidth / 2, height - 25 - barHeight);
    });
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

      // Status indicator
      ctx.fillStyle = status === 'High' ? color : (status === 'Low' ? '#666' : '#999');
      ctx.fillText(status, labelX + 80, labelY);

      labelY += 14;
    });
  }

  // Toggle mode
  function cycleMode() {
    const modes = ['oscilloscope', 'bars', 'combined'];
    const currentIdx = modes.indexOf(mode);
    mode = modes[(currentIdx + 1) % modes.length];
  }
</script>

<div class="signal-monitor" style="width: {width}px;">
  <div class="header">
    <h3>Neural Signal Monitor</h3>
    <div class="controls">
      <button class="mode-btn" on:click={cycleMode}>
        {mode === 'oscilloscope' ? 'Scope' : mode === 'bars' ? 'Bars' : 'Combined'}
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
      {#if $isGenerating}
        <span class="generating">LIVE</span>
      {/if}
    </div>
  </div>

  <canvas
    bind:this={canvas}
    {width}
    {height}
    class="canvas"
  />

  <div class="legend">
    {#each signalOrder as nt}
      <div class="legend-item">
        <span class="dot" style="background: {NEUROTRANSMITTERS[nt].color}"></span>
        <span class="name">{NEUROTRANSMITTERS[nt].name}</span>
        <span class="icon">{NEUROTRANSMITTERS[nt].icon}</span>
      </div>
    {/each}
  </div>

  {#if speculativeEnabled && showSpeculative && speculativeSignals}
    <div class="speculative-panel">
      <h4>Speculative Decoding Signals</h4>
      <div class="speculative-grid">
        <div class="spec-item">
          <span class="spec-icon">{SPECULATIVE_SIGNALS.kl_divergence.icon}</span>
          <div class="spec-info">
            <div class="spec-name">KL Divergence</div>
            <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.kl_divergence.color}">
              {speculativeSignals.mean_kl_divergence.toFixed(4)}
            </div>
            <div class="spec-desc">Peak: {speculativeSignals.peak_kl_divergence.toFixed(4)}</div>
          </div>
        </div>

        <div class="spec-item">
          <span class="spec-icon">{SPECULATIVE_SIGNALS.rejection_rate.icon}</span>
          <div class="spec-info">
            <div class="spec-name">Rejection Rate</div>
            <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.rejection_rate.color}">
              {(speculativeSignals.rejection_rate * 100).toFixed(1)}%
            </div>
            <div class="spec-desc">{SPECULATIVE_SIGNALS.rejection_rate.interpretation}</div>
          </div>
        </div>

        <div class="spec-item">
          <span class="spec-icon">{SPECULATIVE_SIGNALS.acceptance_streak.icon}</span>
          <div class="spec-info">
            <div class="spec-name">Acceptance Streak</div>
            <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.acceptance_streak.color}">
              {speculativeSignals.max_acceptance_streak}
            </div>
            <div class="spec-desc">Mean: {speculativeSignals.mean_acceptance_streak.toFixed(1)}</div>
          </div>
        </div>

        <div class="spec-item">
          <span class="spec-icon">{SPECULATIVE_SIGNALS.confidence_delta.icon}</span>
          <div class="spec-info">
            <div class="spec-name">Confidence Delta</div>
            <div class="spec-value" style="color: {SPECULATIVE_SIGNALS.confidence_delta.color}">
              {speculativeSignals.confidence_delta >= 0 ? '+' : ''}{(speculativeSignals.confidence_delta * 100).toFixed(2)}%
            </div>
            <div class="spec-desc">{SPECULATIVE_SIGNALS.confidence_delta.interpretation}</div>
          </div>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .signal-monitor {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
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
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .controls {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .mode-btn {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
    padding: 4px 10px;
    border-radius: 4px;
    font-size: 11px;
    cursor: pointer;
    text-transform: uppercase;
  }

  .mode-btn:hover {
    background: #252532;
    color: #fff;
  }

  .generating {
    color: #ff4444;
    font-size: 10px;
    font-weight: bold;
    animation: pulse 1s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
  }

  .canvas {
    border-radius: 4px;
    display: block;
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid #1a1a24;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: #666;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .name {
    color: #888;
  }

  .icon {
    font-size: 12px;
  }

  .speculative-btn.active {
    background: #FFD700;
    color: #0a0a0f;
    border-color: #FFD700;
  }

  .speculative-panel {
    margin-top: 12px;
    padding: 12px;
    background: #0a0a0f;
    border-radius: 6px;
    border: 1px solid #FFD700;
  }

  .speculative-panel h4 {
    margin: 0 0 10px 0;
    font-size: 12px;
    color: #FFD700;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .speculative-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 12px;
  }

  .spec-item {
    display: flex;
    gap: 8px;
    align-items: flex-start;
    padding: 8px;
    background: #0d0d12;
    border-radius: 4px;
    border: 1px solid #1a1a24;
  }

  .spec-icon {
    font-size: 20px;
    line-height: 1;
  }

  .spec-info {
    flex: 1;
  }

  .spec-name {
    font-size: 10px;
    color: #888;
    text-transform: uppercase;
    margin-bottom: 4px;
  }

  .spec-value {
    font-size: 18px;
    font-weight: bold;
    font-family: 'Courier New', monospace;
    margin-bottom: 2px;
  }

  .spec-desc {
    font-size: 9px;
    color: #666;
    line-height: 1.3;
  }
</style>
