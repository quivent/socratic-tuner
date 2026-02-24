<script>
  /** @type {{token_count: number, byte_size: number, access_count: number, idle_time_secs: number, max_tokens: number, utilization_percent: number, is_dirty: boolean}} */
  export let router;
  /** @type {() => void} */
  export let onSave;
  /** @type {() => void} */
  export let onClear;

  function formatBytes(bytes) {
    if (bytes === 0) return '0 B';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    return (bytes / (1024 * 1024)).toFixed(1) + ' MB';
  }

  $: utilPct = router?.utilization_percent ?? 0;
</script>

<div class="router-status">
  <div class="router-header">
    <span class="router-title">Router Cache</span>
    {#if router?.is_dirty}
      <span class="dirty-dot" title="Unsaved changes"></span>
    {/if}
    <div class="router-actions">
      <button class="btn" on:click={onSave} disabled={!router?.is_dirty} title="Save router state">Save</button>
      <button class="btn danger" on:click={onClear} title="Clear router cache">Clear</button>
    </div>
  </div>

  <div class="router-bar">
    <div class="bar-track">
      <div class="bar-fill" style="width: {utilPct}%"></div>
    </div>
    <span class="bar-label">{router?.token_count?.toLocaleString() ?? 0} / {router?.max_tokens?.toLocaleString() ?? 0} tokens ({utilPct.toFixed(1)}%)</span>
  </div>

  <div class="router-stats">
    <span class="stat">{formatBytes(router?.byte_size ?? 0)}</span>
    <span class="stat">{router?.access_count ?? 0} accesses</span>
  </div>
</div>

<style>
  .router-status {
    padding: 12px 16px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 6px;
    margin-top: 16px;
  }

  .router-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 10px;
  }

  .router-title {
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    flex: 1;
  }

  .dirty-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #fa0;
    box-shadow: 0 0 6px #fa0;
    flex-shrink: 0;
  }

  .router-actions {
    display: flex;
    gap: 6px;
  }

  .btn {
    padding: 3px 10px;
    font-size: 10px;
    border-radius: 3px;
    cursor: pointer;
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
    transition: all 0.15s;
  }

  .btn:hover:not(:disabled) {
    border-color: #555;
    color: #ccc;
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .btn.danger:hover:not(:disabled) {
    border-color: #f44;
    color: #f44;
    background: rgba(244, 68, 68, 0.1);
  }

  .router-bar {
    margin-bottom: 6px;
  }

  .bar-track {
    height: 6px;
    background: #1a1a24;
    border-radius: 3px;
    overflow: hidden;
    margin-bottom: 4px;
  }

  .bar-fill {
    height: 100%;
    background: #4A90D9;
    border-radius: 3px;
    transition: width 0.3s;
  }

  .bar-label {
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .router-stats {
    display: flex;
    gap: 16px;
  }

  .router-stats .stat {
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }
</style>
