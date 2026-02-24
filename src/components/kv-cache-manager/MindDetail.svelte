<script>
  /** @type {{id: string, name: string, is_hot: boolean, token_count: number, byte_size: number, access_count: number, idle_time_secs: number, disk_path: string}|null} */
  export let mind;
  /** @type {{name: string, color: string, domain: string, description: string}|null} */
  export let mindMeta;
  /** @type {(id: string) => void} */
  export let onEvict;
  /** @type {(id: string) => void} */
  export let onLoad;

  function formatBytes(bytes) {
    if (bytes === 0) return '0 B';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + ' MB';
    return (bytes / (1024 * 1024 * 1024)).toFixed(2) + ' GB';
  }
</script>

{#if mind}
  <div class="detail-panel">
    <div class="detail-header">
      <div class="color-swatch" style="background: {mindMeta?.color ?? '#666'}"></div>
      <div class="header-text">
        <h4>{mindMeta?.name ?? mind.name}</h4>
        <span class="domain">{mindMeta?.domain ?? 'Unknown'}</span>
      </div>
      <span class="status-badge" class:hot={mind.is_hot} class:warm={!mind.is_hot}>
        {mind.is_hot ? 'HOT' : 'WARM'}
      </span>
    </div>

    {#if mindMeta?.description}
      <p class="description">{mindMeta.description}</p>
    {/if}

    <div class="detail-grid">
      <div class="detail-row">
        <span class="label">Tokens</span>
        <span class="value">{mind.token_count.toLocaleString()}</span>
      </div>
      <div class="detail-row">
        <span class="label">Size</span>
        <span class="value">{formatBytes(mind.byte_size)}</span>
      </div>
      <div class="detail-row">
        <span class="label">Accesses</span>
        <span class="value">{mind.access_count}</span>
      </div>
      <div class="detail-row">
        <span class="label">Idle</span>
        <span class="value">{mind.idle_time_secs.toFixed(1)}s</span>
      </div>
      <div class="detail-row full">
        <span class="label">Disk Path</span>
        <span class="value path">{mind.disk_path || '—'}</span>
      </div>
    </div>

    <div class="detail-actions">
      {#if mind.is_hot}
        <button class="btn evict" on:click={() => onEvict(mind.id)}>Evict to Disk</button>
      {:else}
        <button class="btn load" on:click={() => onLoad(mind.id)}>Load to Hot</button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .detail-panel {
    padding: 16px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 6px;
    margin-top: 16px;
  }

  .detail-header {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 12px;
  }

  .color-swatch {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    flex-shrink: 0;
  }

  .header-text {
    flex: 1;
    min-width: 0;
  }

  h4 {
    margin: 0;
    font-size: 14px;
    color: #fff;
  }

  .domain {
    font-size: 11px;
    color: #888;
  }

  .status-badge {
    font-size: 9px;
    font-weight: bold;
    padding: 2px 8px;
    border-radius: 3px;
    letter-spacing: 0.5px;
  }

  .status-badge.hot {
    background: rgba(68, 170, 153, 0.15);
    color: #4a9;
  }

  .status-badge.warm {
    background: rgba(74, 144, 217, 0.15);
    color: #4A90D9;
  }

  .description {
    font-size: 11px;
    color: #888;
    margin: 0 0 12px;
    line-height: 1.4;
  }

  .detail-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 16px;
  }

  .detail-row {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .detail-row.full {
    grid-column: 1 / -1;
  }

  .label {
    font-size: 9px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .value {
    font-size: 13px;
    color: #ccc;
    font-family: monospace;
  }

  .value.path {
    font-size: 10px;
    color: #888;
    word-break: break-all;
  }

  .detail-actions {
    display: flex;
    gap: 8px;
  }

  .btn {
    padding: 6px 16px;
    border-radius: 4px;
    font-size: 12px;
    cursor: pointer;
    font-weight: 600;
  }

  .btn.evict {
    background: rgba(255, 170, 0, 0.15);
    border: 1px solid #fa0;
    color: #fa0;
  }

  .btn.evict:hover {
    background: rgba(255, 170, 0, 0.25);
  }

  .btn.load {
    background: rgba(68, 170, 153, 0.15);
    border: 1px solid #4a9;
    color: #4a9;
  }

  .btn.load:hover {
    background: rgba(68, 170, 153, 0.25);
  }
</style>
