<script>
  import { metacognitionMetrics, metacogCategoryIcons } from '../../lib/stores';

  export let testResponse = '';
  export let evaluating = false;
  export let onEvaluate;
  export const getLevelStyle = undefined;
</script>

<div class="metrics-tab">
  <div class="quick-eval">
    <textarea
      bind:value={testResponse}
      placeholder="Paste a response to evaluate metacognitive indicators..."
      rows="4"
    ></textarea>
    <button class="eval-btn" on:click={onEvaluate} disabled={evaluating}>
      {evaluating ? 'Evaluating...' : 'Evaluate'}
    </button>
  </div>

  <div class="dimension-grid">
    {#each ['self_modeling', 'epistemic', 'learning', 'uncertainty', 'recursive'] as dim}
      <div class="dimension-card">
        <div class="dim-header">
          <span class="dim-icon">{metacogCategoryIcons[dim] || metacogCategoryIcons[dim + '_awareness'] || '\u{1F9E0}'}</span>
          <span class="dim-name">{dim.replace('_', ' ')}</span>
        </div>
        <div class="dim-bar">
          <div
            class="dim-fill"
            style="width: {Math.min($metacognitionMetrics[dim] / 3 * 100, 100)}%"
          ></div>
        </div>
        <div class="dim-value">{$metacognitionMetrics[dim]?.toFixed(2) || '0.00'} / 3.00</div>
      </div>
    {/each}
  </div>

  <div class="flags-section">
    <h3>Response Flags</h3>
    <div class="flag-grid">
      <div class="flag" class:active={$metacognitionMetrics.coherent}>
        <span class="flag-icon">{$metacognitionMetrics.coherent ? '\u{2705}' : '\u{274C}'}</span>
        Coherent
      </div>
      <div class="flag" class:active={$metacognitionMetrics.specific}>
        <span class="flag-icon">{$metacognitionMetrics.specific ? '\u{2705}' : '\u{274C}'}</span>
        Specific
      </div>
      <div class="flag negative" class:active={$metacognitionMetrics.deflection}>
        <span class="flag-icon">{$metacognitionMetrics.deflection ? '\u{26A0}' : '\u{2705}'}</span>
        Deflection
      </div>
      <div class="flag negative" class:active={$metacognitionMetrics.generic_response}>
        <span class="flag-icon">{$metacognitionMetrics.generic_response ? '\u{26A0}' : '\u{2705}'}</span>
        Generic "As AI"
      </div>
    </div>
  </div>
</div>

<style>
  .quick-eval {
    display: flex;
    gap: 8px;
    margin-bottom: 16px;
  }

  .quick-eval textarea {
    flex: 1;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 10px;
    color: #fff;
    font-size: 13px;
    resize: none;
  }

  .eval-btn {
    padding: 8px 16px;
    background: #9B59B6;
    border: none;
    border-radius: 8px;
    color: #fff;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
  }

  .eval-btn:hover:not(:disabled) {
    background: #8E44AD;
  }

  .eval-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .dimension-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 12px;
    margin-bottom: 16px;
  }

  .dimension-card {
    background: #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .dim-header {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 8px;
  }

  .dim-icon {
    font-size: 16px;
  }

  .dim-name {
    font-size: 11px;
    text-transform: capitalize;
    color: #888;
  }

  .dim-bar {
    height: 6px;
    background: #333;
    border-radius: 3px;
    overflow: hidden;
    margin-bottom: 4px;
  }

  .dim-fill {
    height: 100%;
    background: linear-gradient(90deg, #9B59B6, #E74C3C);
    border-radius: 3px;
    transition: width 0.3s;
  }

  .dim-value {
    font-size: 12px;
    color: #666;
    text-align: right;
  }

  .flags-section h3 {
    font-size: 14px;
    color: #888;
    margin-bottom: 8px;
  }

  .flag-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 8px;
  }

  .flag {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px;
    background: #1a1a24;
    border-radius: 6px;
    font-size: 12px;
    color: #666;
  }

  .flag.active {
    color: #27ae60;
  }

  .flag.negative.active {
    color: #e74c3c;
  }
</style>
