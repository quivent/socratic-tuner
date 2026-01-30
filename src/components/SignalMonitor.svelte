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
  import { currentSignals, signalHistory, isGenerating, streamingActive, currentGenerationSignals, metacognitionMetrics, metacogLevelColors } from '../lib/stores.js';
  import { NEUROTRANSMITTERS, SPECULATIVE_SIGNALS, getSignalGradient, formatSignalValue, getSignalStatus, getSpeculativeGradient } from '../lib/neurotransmitters.js';

  // Metacognition signal definitions
  const METACOG_SIGNALS = {
    self_modeling: { name: 'Self-Modeling', shortName: 'SELF', color: '#FF1493', colorRGB: [255, 20, 147], icon: '🪞' },
    epistemic: { name: 'Epistemic', shortName: 'EPIS', color: '#FFD700', colorRGB: [255, 215, 0], icon: '📚' },
    learning: { name: 'Learning', shortName: 'LEARN', color: '#32CD32', colorRGB: [50, 205, 50], icon: '💡' },
    uncertainty: { name: 'Uncertainty', shortName: 'UNCRT', color: '#00CED1', colorRGB: [0, 206, 209], icon: '❓' },
    recursive: { name: 'Recursive', shortName: 'RECUR', color: '#9B59B6', colorRGB: [155, 89, 182], icon: '🔄' }
  };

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

  // GABA gate state
  let gabaGateActive = false;

  // Metacognition state
  let showMetacog = false;
  let metacogSignals = {
    self_modeling: [],
    epistemic: [],
    learning: [],
    uncertainty: [],
    recursive: []
  };
  const metacogOrder = ['self_modeling', 'epistemic', 'learning', 'uncertainty', 'recursive'];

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

  // Update metacognition signals from store
  $: if ($metacognitionMetrics) {
    for (const dim of metacogOrder) {
      metacogSignals[dim].push($metacognitionMetrics[dim] || 0);
      if (metacogSignals[dim].length > maxPoints) {
        metacogSignals[dim].shift();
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

    // Draw GABA gate indicator overlay
    drawGabaGateIndicator();
  }

  function drawGrid() {
    const trackHeight = height / signalOrder.length;

    // Major grid lines (darker)
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.08)';
    ctx.lineWidth = 1;

    // Vertical major lines every 100px
    for (let x = 0; x < width; x += 100) {
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, height);
      ctx.stroke();
    }

    // Horizontal lines at track boundaries
    for (let i = 0; i <= signalOrder.length; i++) {
      const y = i * trackHeight;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(width, y);
      ctx.stroke();
    }

    // Minor grid lines (lighter)
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.03)';

    // Vertical minor lines every 25px
    for (let x = 25; x < width; x += 25) {
      if (x % 100 !== 0) {
        ctx.beginPath();
        ctx.moveTo(x, 0);
        ctx.lineTo(x, height);
        ctx.stroke();
      }
    }

    // Horizontal center lines for each track
    for (let i = 0; i < signalOrder.length; i++) {
      const y = i * trackHeight + trackHeight / 2;
      ctx.setLineDash([2, 4]);
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(width, y);
      ctx.stroke();
      ctx.setLineDash([]);
    }

    // Scale markers on the left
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

      // Draw fading trail effect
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

      // Draw main signal line with smooth interpolation
      ctx.beginPath();
      ctx.strokeStyle = color;
      ctx.lineWidth = 2.5;

      // Enhanced glow effect
      ctx.shadowBlur = 15;
      ctx.shadowColor = color;

      for (let i = 0; i < data.length; i++) {
        const x = (i / maxPoints) * width;
        const y = yBase - (data[i] * trackHeight * 0.4);

        if (i === 0) {
          ctx.moveTo(x, y);
        } else {
          // Use quadratic curves for smoother lines
          const prevX = ((i - 1) / maxPoints) * width;
          const prevY = yBase - (data[i - 1] * trackHeight * 0.4);
          const cpX = (prevX + x) / 2;
          const cpY = (prevY + y) / 2;
          ctx.quadraticCurveTo(prevX, prevY, cpX, cpY);
        }
      }

      ctx.stroke();

      // Fill under the line with gradient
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

      // Draw track label with background
      ctx.fillStyle = 'rgba(0, 0, 0, 0.7)';
      ctx.fillRect(30, trackIdx * trackHeight + 3, 40, 14);

      ctx.fillStyle = color;
      ctx.font = 'bold 11px monospace';
      ctx.fillText(NEUROTRANSMITTERS[nt].shortName, 35, trackIdx * trackHeight + 14);

      // Current value indicator
      if (data.length > 0) {
        const currentValue = data[data.length - 1];
        const currentY = yBase - (currentValue * trackHeight * 0.4);

        // Pulsing dot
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

  // GABA gate detection
  $: {
    const gabaValue = signals.gaba[signals.gaba.length - 1] || 0;
    gabaGateActive = gabaValue > 0.7; // High GABA = inhibition active
  }

  function drawGabaGateIndicator() {
    if (!gabaGateActive) return;

    // Draw border overlay
    ctx.strokeStyle = '#4169E1';
    ctx.lineWidth = 3;
    ctx.shadowBlur = 15;
    ctx.shadowColor = '#4169E1';

    // Animated border
    const pulseAlpha = 0.5 + 0.3 * Math.sin(Date.now() / 500);
    ctx.globalAlpha = pulseAlpha;

    ctx.beginPath();
    ctx.rect(2, 2, width - 4, height - 4);
    ctx.stroke();

    ctx.globalAlpha = 1;
    ctx.shadowBlur = 0;

    // GABA gate label
    ctx.fillStyle = 'rgba(65, 105, 225, 0.9)';
    ctx.fillRect(width - 90, 5, 85, 20);

    ctx.fillStyle = '#fff';
    ctx.font = 'bold 11px monospace';
    ctx.fillText('🌊 GABA GATE', width - 85, 18);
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

  {#if showMetacog}
    <div class="metacog-panel">
      <h4>Metacognition Signals</h4>
      <div class="metacog-header">
        <span class="level-badge" style="background: {metacogLevelColors[$metacognitionMetrics.level] || '#666'}">
          {$metacognitionMetrics.level}
        </span>
        <span class="aggregate-score">
          Aggregate: {($metacognitionMetrics.aggregate * 100).toFixed(0)}%
        </span>
      </div>
      <div class="metacog-grid">
        {#each metacogOrder as dim}
          <div class="metacog-item">
            <span class="metacog-icon">{METACOG_SIGNALS[dim].icon}</span>
            <div class="metacog-info">
              <div class="metacog-name">{METACOG_SIGNALS[dim].name}</div>
              <div class="metacog-bar">
                <div
                  class="metacog-fill"
                  style="width: {($metacognitionMetrics[dim] || 0) * 100}%; background: {METACOG_SIGNALS[dim].color}"
                ></div>
              </div>
              <div class="metacog-value" style="color: {METACOG_SIGNALS[dim].color}">
                {(($metacognitionMetrics[dim] || 0) * 100).toFixed(0)}%
              </div>
            </div>
          </div>
        {/each}
      </div>
      <div class="metacog-flags">
        {#if $metacognitionMetrics.coherent}
          <span class="flag positive">Coherent</span>
        {:else}
          <span class="flag negative">Incoherent</span>
        {/if}
        {#if $metacognitionMetrics.specific}
          <span class="flag positive">Specific</span>
        {/if}
        {#if $metacognitionMetrics.deflection}
          <span class="flag warning">Deflection</span>
        {/if}
        {#if $metacognitionMetrics.generic_response}
          <span class="flag warning">Generic</span>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .signal-monitor {
    background: var(--bg-secondary);
    border: 1px solid var(--border-primary);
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

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--border-primary);
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-disabled);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .name {
    color: var(--text-muted);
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
    background: var(--bg-primary);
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
    background: var(--bg-secondary);
    border-radius: 4px;
    border: 1px solid var(--border-primary);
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
    color: var(--text-muted);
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
    color: var(--text-disabled);
    line-height: 1.3;
  }

  /* Metacognition panel styles */
  .metacog-btn.active {
    background: #9B59B6;
    color: #fff;
    border-color: #9B59B6;
  }

  .metacog-panel {
    margin-top: 12px;
    padding: 12px;
    background: var(--bg-primary);
    border-radius: 6px;
    border: 1px solid #9B59B6;
  }

  .metacog-panel h4 {
    margin: 0 0 10px 0;
    font-size: 12px;
    color: #9B59B6;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .metacog-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--border-primary);
  }

  .level-badge {
    padding: 4px 10px;
    border-radius: 4px;
    font-size: 10px;
    font-weight: bold;
    text-transform: uppercase;
    color: var(--text-primary);
  }

  .aggregate-score {
    font-size: 14px;
    font-weight: bold;
    color: #9B59B6;
    font-family: monospace;
  }

  .metacog-grid {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .metacog-item {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 6px 8px;
    background: var(--bg-secondary);
    border-radius: 4px;
    border: 1px solid var(--border-primary);
  }

  .metacog-icon {
    font-size: 18px;
    line-height: 1;
    width: 24px;
    text-align: center;
  }

  .metacog-info {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .metacog-name {
    font-size: 11px;
    color: var(--text-muted);
    width: 80px;
  }

  .metacog-bar {
    flex: 1;
    height: 8px;
    background: var(--bg-tertiary);
    border-radius: 4px;
    overflow: hidden;
  }

  .metacog-fill {
    height: 100%;
    border-radius: 4px;
    transition: width 0.3s ease;
  }

  .metacog-value {
    font-size: 12px;
    font-weight: bold;
    font-family: monospace;
    width: 40px;
    text-align: right;
  }

  .metacog-flags {
    display: flex;
    gap: 8px;
    margin-top: 10px;
    flex-wrap: wrap;
  }

  .flag {
    padding: 3px 8px;
    border-radius: 3px;
    font-size: 9px;
    font-weight: bold;
    text-transform: uppercase;
  }

  .flag.positive {
    background: rgba(var(--accent-primary-rgb), 0.2);
    color: var(--accent-primary);
    border: 1px solid var(--accent-primary);
  }

  .flag.negative {
    background: rgba(var(--accent-error-rgb), 0.2);
    color: var(--accent-error);
    border: 1px solid var(--accent-error);
  }

  .flag.warning {
    background: rgba(var(--accent-warning-rgb), 0.2);
    color: var(--accent-warning);
    border: 1px solid var(--accent-warning);
  }
</style>
