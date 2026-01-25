<script>
  export let tokens = [];

  function getEntropyColor(entropy) {
    if (entropy < 1) return '#4CAF50';
    if (entropy < 2) return '#8BC34A';
    if (entropy < 3) return '#FFC107';
    if (entropy < 4) return '#FF9800';
    return '#f44336';
  }

  function getZoneColor(zone) {
    const colors = {
      glu: '#E91E63',
      gaba: '#3F51B5',
      ach: '#009688',
      ne: '#FF9800',
      da: '#9C27B0'
    };
    return colors[zone.toLowerCase()] || '#666';
  }
</script>

{#if tokens.length > 0}
  <div class="token-internals">
    <h3>Per-Token Analysis</h3>
    <div class="token-grid">
      {#each tokens.slice(0, 20) as token}
        <div class="token-card">
          <div class="token-header">
            <span class="token-idx">#{token.token_idx}</span>
            <span class="token-text">"{token.token_text}"</span>
          </div>
          <div class="token-metrics">
            <div class="token-metric">
              <span class="metric-label">Entropy</span>
              <span class="metric-value" style="color: {getEntropyColor(token.entropy)}">
                {token.entropy?.toFixed(2) || '-'}
              </span>
            </div>
            <div class="token-metric">
              <span class="metric-label">Confidence</span>
              <span class="metric-value">{(token.confidence * 100)?.toFixed(0) || '-'}%</span>
            </div>
            <div class="token-metric">
              <span class="metric-label">Perplexity</span>
              <span class="metric-value">{token.perplexity?.toFixed(1) || '-'}</span>
            </div>
          </div>
          {#if token.zone_stats}
            <div class="token-zones">
              {#each token.zone_stats as zone}
                <div
                  class="mini-zone"
                  style="background: {getZoneColor(zone.zone_name)}; opacity: {0.3 + zone.mean_abs * 2}"
                  title="{zone.zone_name}: {zone.mean_abs.toFixed(3)}"
                ></div>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
    </div>
    {#if tokens.length > 20}
      <p class="more-tokens">+ {tokens.length - 20} more tokens</p>
    {/if}
  </div>
{/if}

<style>
  .token-internals {
    margin-bottom: 1.5rem;
  }

  h3 {
    margin: 0 0 0.75rem;
    font-size: 0.95rem;
    color: #ccc;
  }

  .token-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 0.75rem;
  }

  .token-card {
    background: #252525;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 0.75rem;
  }

  .token-header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 0.5rem;
    padding-bottom: 0.5rem;
    border-bottom: 1px solid #333;
  }

  .token-idx {
    font-size: 0.7rem;
    color: #666;
  }

  .token-text {
    font-size: 0.85rem;
    font-weight: 600;
    color: #e0e0e0;
    max-width: 80px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .token-metrics {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .token-metric {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
  }

  .metric-label { color: #888; }
  .metric-value { font-weight: 600; }

  .token-zones {
    display: flex;
    gap: 2px;
    margin-top: 0.5rem;
    padding-top: 0.5rem;
    border-top: 1px solid #333;
  }

  .mini-zone {
    flex: 1;
    height: 6px;
    border-radius: 2px;
  }

  .more-tokens {
    text-align: center;
    color: #666;
    font-size: 0.85rem;
    margin-top: 1rem;
  }
</style>
