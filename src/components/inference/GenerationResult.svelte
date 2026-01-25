<script>
  export let result = null;
</script>

{#if result}
  <div class="result-panel">
    <h3>Generated Output</h3>
    <div class="result-text">{result.text}</div>
    <div class="result-stats">
      <div class="stat">
        <span class="stat-value">{result.tokens}</span>
        <span class="stat-label">tokens</span>
      </div>
      <div class="stat">
        <span class="stat-value">{result.tps.toFixed(1)}</span>
        <span class="stat-label">tok/sec</span>
      </div>
      <div class="stat">
        <span class="stat-value">{result.elapsed.toFixed(2)}s</span>
        <span class="stat-label">elapsed</span>
      </div>
      {#if result.speculative}
        <div class="stat highlight">
          <span class="stat-value">{(result.speculative.acceptance_rate * 100).toFixed(0)}%</span>
          <span class="stat-label">accepted</span>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .result-panel {
    margin-top: 1.5rem;
    padding: 1rem;
    background: #252525;
    border-radius: 8px;
  }

  h3 {
    margin: 0 0 0.75rem;
    font-size: 0.95rem;
    color: #ccc;
  }

  .result-text {
    padding: 0.75rem;
    background: #1a1a1a;
    border-radius: 6px;
    font-size: 0.9rem;
    line-height: 1.6;
    margin-bottom: 1rem;
    max-height: 150px;
    overflow-y: auto;
    color: #e0e0e0;
  }

  .result-stats {
    display: flex;
    gap: 1.5rem;
  }

  .stat { text-align: center; }

  .stat-value {
    display: block;
    font-size: 1.25rem;
    font-weight: 700;
    color: #4CAF50;
  }

  .stat-label {
    font-size: 0.75rem;
    color: #888;
    text-transform: uppercase;
  }

  .stat.highlight .stat-value { color: #9C27B0; }
</style>
