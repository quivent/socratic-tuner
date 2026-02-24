<script>
  /**
   * Curriculum Weights - Shows how each selected mind's specialty scores
   * translate to training weights.
   *
   * Weight formula: weight = 0.2 + 0.8 * avgSpecialtyScore
   * This ensures even low-scoring minds contribute minimally (0.2 floor)
   * while experts have strong influence (up to 1.0).
   */

  export let selectedMinds = [];       // Array of selected mind objects
  export let specialtyScores = {};     // mind_slug -> { specialty_id: score }
  export let categories = [];          // Array of { id, name, color }
  export let assignments = {};         // mind_slug -> category_id

  // Build category color lookup
  $: categoryColorMap = Object.fromEntries(categories.map(c => [c.id, c.color]));

  // Compute weights for each selected mind
  $: mindWeights = selectedMinds.map(mind => {
    const slug = mind.id || mind.slug;
    const scores = specialtyScores[slug] || {};
    const scoreValues = Object.values(scores);
    const avgScore = scoreValues.length > 0
      ? scoreValues.reduce((a, b) => a + b, 0) / scoreValues.length
      : 0;
    const weight = 0.2 + 0.8 * avgScore;
    const catId = assignments[slug];
    const catColor = categoryColorMap[catId] || '#666';
    return { mind, slug, avgScore, weight, catColor };
  });

  // Total weight for normalization indicator
  $: totalWeight = mindWeights.reduce((sum, m) => sum + m.weight, 0);
  $: normalizedAvg = mindWeights.length > 0 ? totalWeight / mindWeights.length : 0;

  function formatWeight(w) {
    return w.toFixed(2);
  }

  function getBarWidth(weight) {
    // Scale from 0.2-1.0 to 0-100%
    return ((weight - 0.2) / 0.8) * 100;
  }
</script>

{#if selectedMinds.length > 0}
  <div class="curriculum-weights">
    <div class="header">
      <h3>Curriculum Weights</h3>
      <p class="subtitle">Teaching influence based on expertise</p>
    </div>

    <div class="weights-list">
      {#each mindWeights as { mind, weight, catColor, avgScore }}
        <div class="weight-row">
          <span class="cat-dot" style="background: {catColor}"></span>
          <span class="mind-name">{mind.name}</span>
          <div class="weight-bar-container">
            <div
              class="weight-bar"
              style="width: {getBarWidth(weight)}%; background: {catColor}"
            ></div>
          </div>
          <span class="weight-value">{formatWeight(weight)}</span>
        </div>
      {/each}
    </div>

    <div class="normalization">
      <span class="norm-label">Total</span>
      <span class="norm-value">{formatWeight(totalWeight)}</span>
      <span class="norm-detail">({selectedMinds.length} minds, avg {formatWeight(normalizedAvg)})</span>
    </div>
  </div>
{/if}

<style>
  .curriculum-weights {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 10px;
    padding: 16px;
    margin-bottom: 20px;
  }

  .header {
    margin-bottom: 14px;
  }

  .header h3 {
    margin: 0;
    font-size: 14px;
    color: #4a9;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .subtitle {
    margin: 4px 0 0;
    font-size: 11px;
    color: #666;
  }

  .weights-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .weight-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 0;
  }

  .cat-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .mind-name {
    width: 140px;
    font-size: 12px;
    color: #ccc;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex-shrink: 0;
  }

  .weight-bar-container {
    flex: 1;
    height: 10px;
    background: rgba(255, 255, 255, 0.06);
    border-radius: 5px;
    overflow: hidden;
  }

  .weight-bar {
    height: 100%;
    border-radius: 5px;
    min-width: 2px;
    transition: width 0.3s ease;
  }

  .weight-value {
    width: 36px;
    font-size: 12px;
    font-family: monospace;
    color: #888;
    text-align: right;
    flex-shrink: 0;
  }

  .normalization {
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid #1a1a24;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .norm-label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .norm-value {
    font-size: 14px;
    font-family: monospace;
    color: #4a9;
    font-weight: 600;
  }

  .norm-detail {
    font-size: 10px;
    color: #555;
  }
</style>
