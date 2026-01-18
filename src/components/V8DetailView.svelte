<script>
  /**
   * V8DetailView - V8 Concept-Boundary Experiment Details
   *
   * Displays V8-specific information:
   * - Per-head signal architecture (5120 units)
   * - Concept boundary detection
   * - Neurotransmitter zone mappings
   * - GABA gate status
   * - V8 configuration parameters
   */

  import { createEventDispatcher, onMount } from 'svelte';
  import { V8_ZONES, getZoneColorForLayer } from '../lib/neurotransmitters.js';

  export let definition;

  const dispatch = createEventDispatcher();

  // V8 configuration from v8.toml
  let v8Config = {
    unit: {
      type: 'head',
      count: 5120
    },
    model: {
      layers: 80,
      heads: 64,
      head_dim: 128,
      lora_rank: 32
    },
    boundaries: {
      type: 'concept',
      detection: 'attention',
      closure_threshold: 0.3,
      min_tokens: 50,
      max_tokens: 500
    },
    neuromodulation: {
      enable: true,
      zones: V8_ZONES,
      thresholds: {
        da_min: 0.1,
        gaba_polarity: 'negative',
        ne_amplification: 1.5
      }
    },
    update: {
      rule: 'hebbian_modulated',
      learning_rate: 1e-6,
      components: ['DA', 'NE', 'activation'],
      gate: 'GABA'
    }
  };

  // Mock per-head heatmap data (80 layers × 64 heads)
  let perHeadData = Array(80).fill(null).map(() =>
    Array(64).fill(0).map(() => Math.random() * 0.5)
  );

  // Concept boundary mock data
  let conceptBoundaryDetected = false;
  let gabaGateStatus = 'waiting'; // 'waiting', 'passed', 'failed'
  let currentConceptProgress = 0;

  onMount(() => {
    // Simulate concept progress
    const interval = setInterval(() => {
      currentConceptProgress = (currentConceptProgress + 5) % 100;
      if (currentConceptProgress === 0) {
        conceptBoundaryDetected = true;
        gabaGateStatus = Math.random() > 0.5 ? 'passed' : 'failed';
        setTimeout(() => {
          conceptBoundaryDetected = false;
          gabaGateStatus = 'waiting';
        }, 2000);
      }
    }, 200);

    return () => clearInterval(interval);
  });

  function handleStart() {
    dispatch('start');
  }
</script>

<div class="v8-detail">
  <div class="detail-header">
    <span class="exp-id">{definition.id}</span>
    <h2>{definition.name}</h2>
    <span class="category-badge">V8 Concept-Boundary</span>
  </div>

  <p class="description">{definition.description}</p>

  <!-- Architecture Overview -->
  <div class="section">
    <h4>Architecture</h4>
    <div class="arch-grid">
      <div class="arch-card">
        <span class="arch-label">Signal Granularity</span>
        <span class="arch-value">Per-Head</span>
        <span class="arch-detail">64 heads × 80 layers = 5,120 units</span>
      </div>
      <div class="arch-card">
        <span class="arch-label">Boundary Type</span>
        <span class="arch-value">Concept</span>
        <span class="arch-detail">Consolidate when concept completes</span>
      </div>
      <div class="arch-card">
        <span class="arch-label">Update Rule</span>
        <span class="arch-value">Hebbian + Neuromod</span>
        <span class="arch-detail">DA × NE × activation (GABA-gated)</span>
      </div>
      <div class="arch-card">
        <span class="arch-label">Learning Rate</span>
        <span class="arch-value">{v8Config.update.learning_rate}</span>
        <span class="arch-detail">Adaptive per concept</span>
      </div>
    </div>
  </div>

  <!-- Neurotransmitter Zones -->
  <div class="section">
    <h4>Neurotransmitter Zone Mapping</h4>
    <div class="zone-visualizer">
      <div class="zone-bars">
        {#each Object.entries(V8_ZONES) as [key, zone]}
          <div
            class="zone-bar"
            style="
              flex: {zone.layers[1] - zone.layers[0]};
              background: linear-gradient(180deg, {zone.color}40, {zone.color}20);
              border-left: 3px solid {zone.color};
            "
          >
            <div class="zone-info">
              <span class="zone-icon">{zone.icon}</span>
              <span class="zone-name">{zone.name}</span>
              <span class="zone-layers">L{zone.layers[0]}-{zone.layers[1]}</span>
              <span class="zone-system">{zone.system}</span>
            </div>
          </div>
        {/each}
      </div>
    </div>
  </div>

  <!-- Per-Head Heatmap -->
  <div class="section">
    <h4>Per-Head Signal Visualization</h4>
    <div class="heatmap-container">
      <div class="heatmap-header">
        <span class="heatmap-title">80 Layers × 64 Heads = 5,120 Units</span>
        <span class="heatmap-legend">
          <span class="legend-item">
            <span class="legend-swatch" style="background: #001"></span>
            Low
          </span>
          <span class="legend-item">
            <span class="legend-swatch" style="background: #4a9"></span>
            High
          </span>
        </span>
      </div>
      <div class="per-head-heatmap">
        <div class="layer-labels">
          {#each Array(8) as _, idx}
            <span class="layer-group-label">L{idx * 10 + 1}-{(idx + 1) * 10}</span>
          {/each}
        </div>
        <div class="heatmap-grid">
          {#each perHeadData as layerHeads, layerIdx}
            {#each layerHeads as activation, headIdx}
              {@const zoneColor = getZoneColorForLayer(layerIdx)}
              <div
                class="head-cell"
                style="background: rgba({Math.floor(activation * 255)}, {Math.floor(activation * 153)}, {Math.floor(activation * 153)}, {0.3 + activation * 0.7}); border-color: {zoneColor}20"
                title="L{layerIdx + 1} H{headIdx + 1}: {activation.toFixed(3)}"
              ></div>
            {/each}
          {/each}
        </div>
        <div class="head-labels">
          <span>Head 1</span>
          <span>Head 32</span>
          <span>Head 64</span>
        </div>
      </div>
    </div>
  </div>

  <!-- Concept Boundary Detection -->
  <div class="section">
    <h4>Concept Boundary Detection</h4>
    <div class="boundary-monitor">
      <div class="boundary-status" class:active={conceptBoundaryDetected}>
        <span class="status-icon">{conceptBoundaryDetected ? '✓' : '○'}</span>
        <span class="status-text">
          {conceptBoundaryDetected ? 'Boundary Detected' : 'Accumulating Concept'}
        </span>
      </div>
      <div class="concept-progress">
        <div class="progress-bar">
          <div class="progress-fill" style="width: {currentConceptProgress}%"></div>
        </div>
        <span class="progress-label">{currentConceptProgress}% to boundary check</span>
      </div>
      <div class="detection-methods">
        <div class="method">
          <span class="method-name">Topic Shift</span>
          <span class="method-status">Enabled</span>
        </div>
        <div class="method">
          <span class="method-name">Attention Closure</span>
          <span class="method-status">Enabled (θ={v8Config.boundaries.closure_threshold})</span>
        </div>
        <div class="method">
          <span class="method-name">Resolution Markers</span>
          <span class="method-status">Enabled</span>
        </div>
      </div>
    </div>
  </div>

  <!-- GABA Gate Status -->
  <div class="section">
    <h4>GABA Gate Status</h4>
    <div class="gaba-gate">
      <div class="gate-indicator" class:passed={gabaGateStatus === 'passed'} class:failed={gabaGateStatus === 'failed'}>
        <span class="gate-icon">
          {gabaGateStatus === 'passed' ? '✓' : gabaGateStatus === 'failed' ? '✗' : '⏳'}
        </span>
        <span class="gate-status">
          {gabaGateStatus === 'passed' ? 'Passed - Consolidating' :
           gabaGateStatus === 'failed' ? 'Failed - Noise Filtered' :
           'Waiting for Boundary'}
        </span>
      </div>
      <div class="gate-info">
        <p class="gate-desc">
          GABA gate requires <strong>negative delta</strong> in layers 10-20 (inhibition increased = filtering worked).
          Concepts that fail the gate are not consolidated, preventing noise accumulation.
        </p>
        <div class="gate-threshold">
          <span class="threshold-label">Polarity Required:</span>
          <span class="threshold-value">{v8Config.neuromodulation.thresholds.gaba_polarity}</span>
        </div>
      </div>
    </div>
  </div>

  <!-- Configuration Parameters -->
  <div class="section">
    <h4>Configuration Parameters</h4>
    <div class="config-grid">
      <div class="config-group">
        <h5>Model</h5>
        <div class="config-item">
          <span class="config-key">Layers:</span>
          <span class="config-val">{v8Config.model.layers}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Heads per Layer:</span>
          <span class="config-val">{v8Config.model.heads}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Head Dimension:</span>
          <span class="config-val">{v8Config.model.head_dim}</span>
        </div>
        <div class="config-item">
          <span class="config-key">LoRA Rank:</span>
          <span class="config-val">{v8Config.model.lora_rank}</span>
        </div>
      </div>

      <div class="config-group">
        <h5>Boundaries</h5>
        <div class="config-item">
          <span class="config-key">Type:</span>
          <span class="config-val">{v8Config.boundaries.type}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Detection:</span>
          <span class="config-val">{v8Config.boundaries.detection}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Min Tokens:</span>
          <span class="config-val">{v8Config.boundaries.min_tokens}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Max Tokens:</span>
          <span class="config-val">{v8Config.boundaries.max_tokens}</span>
        </div>
      </div>

      <div class="config-group">
        <h5>Update Rule</h5>
        <div class="config-item">
          <span class="config-key">Rule:</span>
          <span class="config-val">{v8Config.update.rule}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Learning Rate:</span>
          <span class="config-val">{v8Config.update.learning_rate}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Components:</span>
          <span class="config-val">{v8Config.update.components.join(' × ')}</span>
        </div>
        <div class="config-item">
          <span class="config-key">Gate:</span>
          <span class="config-val">{v8Config.update.gate}</span>
        </div>
      </div>
    </div>
  </div>

  <button class="start-btn" on:click={handleStart}>
    Start V8 Experiment
  </button>
</div>

<style>
  .v8-detail {
    color: #ccc;
  }

  .detail-header {
    margin-bottom: 16px;
  }

  .detail-header h2 {
    margin: 8px 0;
    font-size: 20px;
    color: #fff;
  }

  .exp-id {
    font-size: 10px;
    color: #666;
    background: rgba(255, 255, 255, 0.05);
    padding: 2px 6px;
    border-radius: 3px;
    font-family: monospace;
  }

  .category-badge {
    font-size: 11px;
    padding: 4px 10px;
    border-radius: 4px;
    background: #9370DB;
    color: #000;
    font-weight: bold;
    text-transform: uppercase;
    margin-left: 8px;
  }

  .description {
    color: #888;
    font-size: 14px;
    line-height: 1.6;
    margin-bottom: 24px;
  }

  .section {
    margin-bottom: 24px;
    padding: 16px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 8px;
    border: 1px solid #1a1a24;
  }

  h4 {
    color: #888;
    font-size: 12px;
    text-transform: uppercase;
    margin: 0 0 12px;
    letter-spacing: 1px;
  }

  h5 {
    color: #888;
    font-size: 11px;
    text-transform: uppercase;
    margin: 0 0 8px;
    letter-spacing: 1px;
  }

  /* Architecture Grid */
  .arch-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 12px;
  }

  .arch-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px;
    background: rgba(147, 112, 219, 0.05);
    border-radius: 6px;
    border: 1px solid rgba(147, 112, 219, 0.2);
  }

  .arch-label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .arch-value {
    font-size: 16px;
    font-weight: bold;
    color: #9370DB;
  }

  .arch-detail {
    font-size: 11px;
    color: #888;
  }

  /* Zone Visualizer */
  .zone-visualizer {
    width: 100%;
  }

  .zone-bars {
    display: flex;
    width: 100%;
    height: 120px;
    border-radius: 6px;
    overflow: hidden;
  }

  .zone-bar {
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    padding: 8px;
  }

  .zone-info {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    text-align: center;
  }

  .zone-icon {
    font-size: 20px;
  }

  .zone-name {
    font-size: 11px;
    font-weight: bold;
    color: #fff;
  }

  .zone-layers {
    font-size: 9px;
    color: #888;
    font-family: monospace;
  }

  .zone-system {
    font-size: 9px;
    color: #666;
  }

  /* Per-Head Heatmap */
  .heatmap-container {
    background: rgba(0, 0, 0, 0.3);
    border-radius: 6px;
    padding: 12px;
  }

  .heatmap-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .heatmap-title {
    font-size: 11px;
    color: #888;
    font-family: monospace;
  }

  .heatmap-legend {
    display: flex;
    gap: 12px;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 10px;
    color: #666;
  }

  .legend-swatch {
    width: 16px;
    height: 10px;
    border-radius: 2px;
  }

  .per-head-heatmap {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .layer-labels {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    font-size: 8px;
    color: #666;
    font-family: monospace;
    padding: 2px 0;
  }

  .layer-group-label {
    writing-mode: vertical-rl;
    text-orientation: mixed;
  }

  .heatmap-grid {
    display: grid;
    grid-template-columns: repeat(64, 1fr);
    grid-template-rows: repeat(80, 1fr);
    gap: 1px;
    width: 320px;
    height: 400px;
    background: #000;
    border-radius: 4px;
    overflow: hidden;
  }

  .head-cell {
    width: 100%;
    height: 100%;
    border: 1px solid;
    cursor: help;
    transition: transform 0.1s;
  }

  .head-cell:hover {
    transform: scale(2);
    z-index: 10;
  }

  .head-labels {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    font-size: 8px;
    color: #666;
    font-family: monospace;
  }

  /* Boundary Monitor */
  .boundary-monitor {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .boundary-status {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.03);
    border-radius: 6px;
    border: 2px solid #333;
    transition: all 0.3s;
  }

  .boundary-status.active {
    background: rgba(147, 112, 219, 0.15);
    border-color: #9370DB;
  }

  .status-icon {
    font-size: 24px;
    color: #666;
  }

  .boundary-status.active .status-icon {
    color: #9370DB;
  }

  .status-text {
    font-size: 14px;
    font-weight: bold;
    color: #888;
  }

  .boundary-status.active .status-text {
    color: #9370DB;
  }

  .concept-progress {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .progress-bar {
    height: 8px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 4px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: linear-gradient(90deg, #9370DB, #DA70D6);
    transition: width 0.2s linear;
  }

  .progress-label {
    font-size: 10px;
    color: #666;
  }

  .detection-methods {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }

  .method {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 4px;
  }

  .method-name {
    font-size: 10px;
    color: #888;
    font-weight: bold;
  }

  .method-status {
    font-size: 9px;
    color: #4a9;
  }

  /* GABA Gate */
  .gaba-gate {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .gate-indicator {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px;
    background: rgba(255, 255, 255, 0.03);
    border-radius: 6px;
    border: 2px solid #333;
    transition: all 0.3s;
  }

  .gate-indicator.passed {
    background: rgba(74, 153, 153, 0.15);
    border-color: #4a9;
  }

  .gate-indicator.failed {
    background: rgba(220, 20, 60, 0.15);
    border-color: #DC143C;
  }

  .gate-icon {
    font-size: 32px;
    color: #666;
  }

  .gate-indicator.passed .gate-icon {
    color: #4a9;
  }

  .gate-indicator.failed .gate-icon {
    color: #DC143C;
  }

  .gate-status {
    font-size: 16px;
    font-weight: bold;
    color: #888;
  }

  .gate-indicator.passed .gate-status {
    color: #4a9;
  }

  .gate-indicator.failed .gate-status {
    color: #DC143C;
  }

  .gate-info {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .gate-desc {
    font-size: 12px;
    color: #888;
    line-height: 1.5;
    margin: 0;
  }

  .gate-desc strong {
    color: #4169E1;
  }

  .gate-threshold {
    display: flex;
    gap: 8px;
    padding: 8px;
    background: rgba(65, 105, 225, 0.1);
    border-radius: 4px;
    border-left: 3px solid #4169E1;
  }

  .threshold-label {
    font-size: 11px;
    color: #888;
  }

  .threshold-value {
    font-size: 11px;
    font-weight: bold;
    color: #4169E1;
    font-family: monospace;
  }

  /* Configuration Grid */
  .config-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 16px;
  }

  .config-group {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .config-item {
    display: flex;
    justify-content: space-between;
    padding: 6px 8px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 4px;
    font-size: 11px;
  }

  .config-key {
    color: #888;
  }

  .config-val {
    color: #4a9;
    font-family: monospace;
    font-weight: bold;
  }

  /* Start Button */
  .start-btn {
    width: 100%;
    padding: 14px;
    background: linear-gradient(135deg, #9370DB 0%, #DA70D6 100%);
    border: none;
    border-radius: 8px;
    color: #fff;
    font-weight: bold;
    font-size: 14px;
    cursor: pointer;
    transition: transform 0.1s;
    margin-top: 8px;
  }

  .start-btn:hover {
    transform: scale(1.01);
  }
</style>
