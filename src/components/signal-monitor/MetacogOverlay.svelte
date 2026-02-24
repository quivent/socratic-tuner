<script>
  import { metacognitionMetrics, metacogLevelColors } from '../../lib/stores.js';

  const METACOG_SIGNALS = {
    self_modeling: { name: 'Self-Modeling', shortName: 'SELF', color: '#FF1493', colorRGB: [255, 20, 147], icon: '\u{1FA9E}' },
    epistemic: { name: 'Epistemic', shortName: 'EPIS', color: '#FFD700', colorRGB: [255, 215, 0], icon: '\u{1F4DA}' },
    learning: { name: 'Learning', shortName: 'LEARN', color: '#32CD32', colorRGB: [50, 205, 50], icon: '\u{1F4A1}' },
    uncertainty: { name: 'Uncertainty', shortName: 'UNCRT', color: '#00CED1', colorRGB: [0, 206, 209], icon: '\u{2753}' },
    recursive: { name: 'Recursive', shortName: 'RECUR', color: '#9B59B6', colorRGB: [155, 89, 182], icon: '\u{1F504}' }
  };

  const metacogOrder = ['self_modeling', 'epistemic', 'learning', 'uncertainty', 'recursive'];
</script>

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

<style>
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
