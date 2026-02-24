<script>
  export let selectedAdapter;
  export let adapterStats;
  export let onLoadAdapter;
  export let onShowExport;
  export let formatDate;
  export let formatDelta;
</script>

<div class="detail-panel">
  <h4>Adapter Details</h4>
  <div class="detail-content">
    <div class="detail-row">
      <span class="label">Name</span>
      <span class="value">{selectedAdapter.name}</span>
    </div>
    <div class="detail-row">
      <span class="label">Path</span>
      <span class="value path">{selectedAdapter.path}</span>
    </div>
    <div class="detail-row">
      <span class="label">Turns</span>
      <span class="value">{selectedAdapter.turn_count}</span>
    </div>
    <div class="detail-row">
      <span class="label">Total Delta</span>
      <span class="value">{formatDelta(selectedAdapter.total_delta)}</span>
    </div>
    <div class="detail-row">
      <span class="label">Created</span>
      <span class="value">{formatDate(selectedAdapter.created_at)}</span>
    </div>
    {#if selectedAdapter.notes}
      <div class="detail-row">
        <span class="label">Notes</span>
        <span class="value">{selectedAdapter.notes}</span>
      </div>
    {/if}

    {#if adapterStats}
      <div class="stats-section">
        <h5>Weight Statistics</h5>
        <div class="detail-row">
          <span class="label">Total Parameters</span>
          <span class="value">{adapterStats.total_parameters.toLocaleString()}</span>
        </div>
        <div class="detail-row">
          <span class="label">L1 Norm</span>
          <span class="value">{adapterStats.l1_norm.toFixed(4)}</span>
        </div>
        <div class="detail-row">
          <span class="label">L2 Norm</span>
          <span class="value">{adapterStats.l2_norm.toFixed(4)}</span>
        </div>
        <div class="detail-row">
          <span class="label">Sparsity</span>
          <span class="value">{(adapterStats.sparsity * 100).toFixed(2)}%</span>
        </div>
        <div class="detail-row">
          <span class="label">Max Weight</span>
          <span class="value">{adapterStats.max_abs_weight.toFixed(6)}</span>
        </div>
        <div class="detail-row">
          <span class="label">Mean Weight</span>
          <span class="value">{adapterStats.mean_abs_weight.toFixed(6)}</span>
        </div>
        <div class="detail-row">
          <span class="label">Layer Count</span>
          <span class="value">{adapterStats.layer_count}</span>
        </div>
      </div>
    {/if}

    <div class="detail-actions">
      <button class="action-btn" on:click={onLoadAdapter}>Load Adapter</button>
      <button class="action-btn secondary" on:click={onShowExport}>Export</button>
    </div>
  </div>
</div>

<style>
  .detail-panel {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    margin-top: 16px;
  }

  h4 {
    margin: 0 0 12px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .detail-row {
    display: flex;
    justify-content: space-between;
    padding: 8px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }

  .detail-row .label {
    color: #666;
    font-size: 12px;
  }

  .detail-row .value {
    color: #ccc;
    font-size: 12px;
  }

  .detail-row .value.path {
    font-family: monospace;
    font-size: 11px;
    color: #888;
  }

  .detail-actions {
    display: flex;
    gap: 8px;
    margin-top: 16px;
  }

  .action-btn {
    flex: 1;
    padding: 10px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
  }

  .action-btn:not(.secondary) {
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    color: #fff;
  }

  .action-btn.secondary {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
  }

  .stats-section {
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .stats-section h5 {
    margin: 0 0 12px;
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }
</style>
