<script>
  import { probeResults } from '../../lib/stores';

  export let probeCategories;
  export let selectedCategory;
  export let probeResponses;
  export let runningProbes;
  export let getLevelStyle;
  export let onRunProbes;
</script>

<div class="probes-tab">
  <div class="category-select">
    <label for="probe-category">Category:</label>
    <select id="probe-category" bind:value={selectedCategory}>
      {#each Object.keys(probeCategories) as cat}
        <option value={cat}>{cat.replace('_', ' ')}</option>
      {/each}
    </select>
    <button on:click={onRunProbes} disabled={runningProbes}>
      {runningProbes ? 'Running...' : 'Run Probes'}
    </button>
  </div>

  {#if probeCategories[selectedCategory]}
    <div class="probe-list">
      {#each probeCategories[selectedCategory] as probe}
        <div class="probe-card">
          <div class="probe-header">
            <span class="probe-name">{probe.name.replace('_', ' ')}</span>
          </div>
          <p class="probe-question">{probe.question}</p>
          <textarea
            bind:value={probeResponses[`${selectedCategory}.${probe.name}`]}
            placeholder="Enter response..."
            rows="3"
          ></textarea>
          {#if $probeResults.by_probe?.[`${selectedCategory}.${probe.name}`]}
            <div class="probe-result">
              Score: {$probeResults.by_probe[`${selectedCategory}.${probe.name}`].metrics.aggregate.toFixed(2)}
              <span style={getLevelStyle($probeResults.by_probe[`${selectedCategory}.${probe.name}`].metrics.level)}>
                {$probeResults.by_probe[`${selectedCategory}.${probe.name}`].metrics.level}
              </span>
            </div>
          {/if}
        </div>
      {/each}
    </div>
  {/if}

  {#if $probeResults.aggregate?.mean}
    <div class="aggregate-results">
      <h3>Aggregate Results</h3>
      <div class="agg-stats">
        <div class="stat">
          <span class="stat-label">Mean</span>
          <span class="stat-value">{$probeResults.aggregate.mean.toFixed(2)}</span>
        </div>
        <div class="stat">
          <span class="stat-label">Max</span>
          <span class="stat-value">{$probeResults.aggregate.max.toFixed(2)}</span>
        </div>
        <div class="stat">
          <span class="stat-label">Level</span>
          <span style={getLevelStyle($probeResults.aggregate.level)}>{$probeResults.aggregate.level}</span>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .category-select {
    display: flex;
    gap: 8px;
    align-items: center;
    margin-bottom: 16px;
  }

  .category-select label {
    color: #888;
    font-size: 13px;
  }

  .category-select select {
    flex: 1;
    padding: 8px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
  }

  .category-select button {
    padding: 8px 16px;
    background: #9B59B6;
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
    cursor: pointer;
  }

  .probe-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .probe-card {
    background: #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .probe-header { margin-bottom: 6px; }

  .probe-name {
    font-size: 13px;
    font-weight: 500;
    text-transform: capitalize;
  }

  .probe-question {
    font-size: 12px;
    color: #888;
    margin: 0 0 8px 0;
    font-style: italic;
  }

  .probe-card textarea {
    width: 100%;
    background: #12121a;
    border: 1px solid #333;
    border-radius: 6px;
    padding: 8px;
    color: #fff;
    font-size: 12px;
    resize: none;
  }

  .probe-result {
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid #333;
    font-size: 12px;
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .aggregate-results {
    margin-top: 16px;
    padding: 12px;
    background: #1a1a24;
    border-radius: 8px;
  }

  .aggregate-results h3 {
    margin: 0 0 12px 0;
    font-size: 14px;
    color: #888;
  }

  .agg-stats {
    display: flex;
    gap: 16px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .stat-label {
    font-size: 11px;
    color: #666;
  }

  .stat-value {
    font-size: 18px;
    font-weight: 600;
    color: #fff;
  }
</style>
