<script>
  /** @type {{ budget_bytes: number, used_bytes: number, hot_minds: number, warm_minds: number, total_minds: number, avg_bytes_per_mind: number, utilization_percent: number, total_accesses: number, eviction_count: number }} */
  export let memory;

  function formatBytes(bytes) {
    if (bytes === 0) return '0 B';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + ' MB';
    return (bytes / (1024 * 1024 * 1024)).toFixed(2) + ' GB';
  }

  $: utilPct = memory?.utilization_percent ?? 0;
  $: barColor = utilPct < 60 ? '#4a9' : utilPct < 85 ? '#fa0' : '#f44';
</script>

<div class="system-status">
  <div class="budget-bar">
    <div class="bar-label">
      <span>Memory Budget</span>
      <span class="bar-value">{formatBytes(memory?.used_bytes ?? 0)} / {formatBytes(memory?.budget_bytes ?? 0)}</span>
    </div>
    <div class="bar-track">
      <div class="bar-fill" style="width: {utilPct}%; background: {barColor}"></div>
    </div>
    <div class="bar-pct" style="color: {barColor}">{utilPct.toFixed(1)}%</div>
  </div>

  <div class="stats-row">
    <div class="stat">
      <span class="stat-value hot">{memory?.hot_minds ?? 0}</span>
      <span class="stat-label">Hot</span>
    </div>
    <div class="stat">
      <span class="stat-value warm">{memory?.warm_minds ?? 0}</span>
      <span class="stat-label">Warm</span>
    </div>
    <div class="stat">
      <span class="stat-value">{memory?.total_minds ?? 0}</span>
      <span class="stat-label">Total</span>
    </div>
    <div class="stat">
      <span class="stat-value">{memory?.total_accesses ?? 0}</span>
      <span class="stat-label">Accesses</span>
    </div>
    <div class="stat">
      <span class="stat-value">{memory?.eviction_count ?? 0}</span>
      <span class="stat-label">Evictions</span>
    </div>
    <div class="stat">
      <span class="stat-value">{formatBytes(memory?.avg_bytes_per_mind ?? 0)}</span>
      <span class="stat-label">Avg/Mind</span>
    </div>
  </div>
</div>

<style>
  .system-status {
    padding: 12px 16px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    border: 1px solid #1a1a24;
    margin-bottom: 16px;
  }

  .budget-bar {
    margin-bottom: 12px;
  }

  .bar-label {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: #888;
    margin-bottom: 6px;
  }

  .bar-value {
    font-family: monospace;
    color: #ccc;
  }

  .bar-track {
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 4px;
    transition: width 0.3s, background 0.3s;
  }

  .bar-pct {
    font-size: 10px;
    font-family: monospace;
    text-align: right;
    margin-top: 2px;
  }

  .stats-row {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 60px;
  }

  .stat-value {
    font-size: 14px;
    font-weight: bold;
    color: #ccc;
    font-family: monospace;
  }

  .stat-value.hot {
    color: #4a9;
  }

  .stat-value.warm {
    color: #4A90D9;
  }

  .stat-label {
    font-size: 9px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
</style>
