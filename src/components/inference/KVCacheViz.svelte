<script>
  export let data = null;
</script>

{#if data && data.keys?.length > 0}
  <div class="kv-cache-viz">
    <h3>KV Cache Layer Activations</h3>
    <div class="layer-heatmap">
      {#each data.keys[0] || [] as keyVal, layerIdx}
        <div
          class="layer-cell"
          style="background: rgba(33, 150, 243, {Math.min(keyVal * 2, 1)})"
          title="Layer {layerIdx}: K={keyVal.toFixed(3)}, V={data.values?.[0]?.[layerIdx]?.toFixed(3) || '-'}"
        >
          <span class="layer-num">{layerIdx}</span>
        </div>
      {/each}
    </div>
    <div class="heatmap-legend">
      <span>Low activation</span>
      <div class="legend-gradient"></div>
      <span>High activation</span>
    </div>
  </div>
{/if}

<style>
  .kv-cache-viz {
    padding: 1rem;
    background: #252525;
    border-radius: 8px;
  }

  h3 {
    margin: 0 0 0.75rem;
    font-size: 0.95rem;
    color: #ccc;
  }

  .layer-heatmap {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .layer-cell {
    width: 32px;
    height: 32px;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.7rem;
    color: white;
    cursor: default;
  }

  .layer-num { opacity: 0.8; }

  .heatmap-legend {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    margin-top: 1rem;
    font-size: 0.75rem;
    color: #888;
  }

  .legend-gradient {
    width: 100px;
    height: 8px;
    background: linear-gradient(to right, rgba(33, 150, 243, 0.1), rgba(33, 150, 243, 1));
    border-radius: 4px;
  }
</style>
