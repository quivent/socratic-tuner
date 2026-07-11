<script>
  export let hwStats = null;
  export let manifest = null;
  export let error = null;

  $: memUsedGb = hwStats ? (hwStats.memory_used_mb / 1024).toFixed(1) : null;
  $: memTotalGb = hwStats ? (hwStats.memory_total_mb / 1024).toFixed(0) : (manifest?.memory_budget?.hbm3_total_gb || null);
  $: memPct = hwStats ? (hwStats.memory_used_mb / hwStats.memory_total_mb * 100).toFixed(0) : null;

  $: tempColor = hwStats
    ? hwStats.temperature_c > 85 ? '#f44' : hwStats.temperature_c > 70 ? '#fa0' : '#4CAF50'
    : '#666';

  $: memColor = memPct
    ? memPct > 95 ? '#f44' : memPct > 80 ? '#fa0' : '#4CAF50'
    : '#666';
</script>

<div class="card">
  <div class="card-header">
    <span class="card-title">Hardware</span>
    {#if hwStats}
      <span class="status-dot online"></span>
    {:else}
      <span class="status-dot offline"></span>
    {/if}
  </div>

  {#if hwStats}
    <div class="gpu-name">{hwStats.gpu_name}</div>

    <div class="stat-row">
      <span class="stat-label">HBM3</span>
      <div class="progress-track">
        <div class="progress-fill" style="width: {memPct}%; background: {memColor}"></div>
      </div>
      <span class="stat-value">{memUsedGb} / {memTotalGb} GB</span>
    </div>

    <div class="stat-row">
      <span class="stat-label">Temp</span>
      <span class="stat-value" style="color: {tempColor}">{hwStats.temperature_c}°C</span>
    </div>

    <div class="stat-row">
      <span class="stat-label">GPU Util</span>
      <span class="stat-value">{hwStats.utilization_pct}%</span>
    </div>

    <div class="meta">
      <span>{hwStats.hostname}</span>
      <span>{hwStats.arch}</span>
      <span>Up: {hwStats.uptime}</span>
    </div>
  {:else if error}
    <div class="offline-info">
      <span class="offline-label">Offline</span>
      {#if manifest?.memory_budget}
        <div class="fallback-stat">
          <span class="stat-label">HBM3 Total</span>
          <span class="stat-value">{manifest.memory_budget.hbm3_total_gb} GB</span>
        </div>
      {/if}
      <div class="error-msg">{error}</div>
    </div>
  {:else}
    <div class="offline-info">
      <span class="offline-label">Connecting...</span>
    </div>
  {/if}
</div>

<style>
  .card {
    background: var(--bg-secondary);
    border: 1px solid var(--border-primary);
    border-radius: 8px;
    padding: 16px;
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .card-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .status-dot.online {
    background: #4CAF50;
    box-shadow: 0 0 6px #4CAF50;
  }

  .status-dot.offline {
    background: #666;
  }

  .gpu-name {
    font-size: 14px;
    color: var(--text-primary);
    margin-bottom: 12px;
    font-weight: 500;
  }

  .stat-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }

  .stat-label {
    font-size: 11px;
    color: var(--text-muted);
    min-width: 55px;
  }

  .stat-value {
    font-size: 12px;
    font-family: monospace;
    color: var(--text-secondary);
  }

  .progress-track {
    flex: 1;
    height: 6px;
    background: var(--bg-tertiary);
    border-radius: 3px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    border-radius: 3px;
    transition: width 0.5s ease;
  }

  .meta {
    display: flex;
    gap: 12px;
    margin-top: 12px;
    font-size: 10px;
    color: var(--text-disabled);
  }

  .offline-info {
    text-align: center;
    padding: 16px 0;
  }

  .offline-label {
    font-size: 13px;
    color: var(--text-muted);
  }

  .fallback-stat {
    display: flex;
    justify-content: center;
    gap: 8px;
    margin-top: 10px;
  }

  .error-msg {
    font-size: 10px;
    color: var(--text-disabled);
    margin-top: 8px;
    word-break: break-all;
  }
</style>
