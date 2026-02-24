<script>
  export let selectedTurn;
</script>

{#if selectedTurn && selectedTurn.layer_distribution}
  <div class="layer-detail-panel">
    <h4>Layer Distribution - Turn {selectedTurn.turn_idx + 1}</h4>
    <div class="layer-grid">
      {#each selectedTurn.layer_distribution.percentages as pct, idx}
        <div
          class="layer-cell"
          style="background: rgba(255, 255, 255, {pct / 100 * 3})"
          title="Layer {idx + 1}: {pct.toFixed(2)}%"
        ></div>
      {/each}
    </div>
    <div class="top-layers">
      <span>Top layers:</span>
      {#each selectedTurn.layer_distribution.top_10_layers.slice(0, 5) as [layer, pct]}
        <span class="top-layer">L{layer + 1}: {pct.toFixed(1)}%</span>
      {/each}
    </div>
  </div>
{/if}

<style>
  .layer-detail-panel {
    padding: 12px 16px;
    border-top: 1px solid #1a1a24;
    background: rgba(255, 255, 255, 0.02);
  }

  .layer-detail-panel h4 {
    margin: 0 0 12px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .layer-grid {
    display: grid;
    grid-template-columns: repeat(20, 1fr);
    gap: 2px;
    margin-bottom: 8px;
  }

  .layer-cell {
    aspect-ratio: 1;
    border-radius: 2px;
    min-height: 8px;
  }

  .top-layers {
    display: flex;
    gap: 8px;
    font-size: 11px;
    color: #666;
  }

  .top-layer {
    color: #4a9;
    font-family: monospace;
  }
</style>
