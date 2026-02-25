<script>
  import { MINDS } from '../../lib/minds/index.js';

  /** @type {Array<{id: string, name: string, is_hot: boolean, token_count: number, byte_size: number, access_count: number, idle_time_secs: number, disk_path: string}>} */
  export let hotMinds = [];
  /** @type {string[]} */
  export let warmMinds = [];
  /** @type {string|null} */
  export let selectedId = null;
  /** @type {(id: string) => void} */
  export let onSelect;
  /** @type {(id: string) => void} */
  export let onLoad;
  /** @type {(id: string) => void} */
  export let onEvict;

  function getMindMeta(id) {
    return MINDS.find(m => m.id === id) || { name: id, color: '#666', domain: 'Unknown' };
  }

  function formatBytes(bytes) {
    if (bytes === 0) return '0 B';
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + ' MB';
    return (bytes / (1024 * 1024 * 1024)).toFixed(2) + ' GB';
  }

  function formatIdle(secs) {
    if (secs < 60) return Math.round(secs) + 's';
    if (secs < 3600) return Math.round(secs / 60) + 'm';
    return (secs / 3600).toFixed(1) + 'h';
  }

  // Sort hot minds by last access (lowest idle = most recent first)
  $: sortedHot = [...hotMinds].sort((a, b) => a.idle_time_secs - b.idle_time_secs);
</script>

<div class="pool-list">
  {#if hotMinds.length === 0 && warmMinds.length === 0}
    <div class="empty-state">
      <span class="empty-icon">🗄️</span>
      <h4>No Minds Loaded</h4>
      <p>Run a discourse to populate the KV cache pool.</p>
    </div>
  {:else}
    {#if sortedHot.length > 0}
      <div class="section-label">Hot ({sortedHot.length})</div>
      {#each sortedHot as mind (mind.id)}
        {@const meta = getMindMeta(mind.id)}
        <div
          class="mind-card hot"
          class:selected={selectedId === mind.id}
          on:click={() => onSelect(mind.id)}
          on:keydown={(e) => e.key === 'Enter' && onSelect(mind.id)}
          role="button"
          tabindex="0"
          style="border-left-color: {meta.color}"
        >
          <div class="card-main">
            <div class="card-header">
              <span class="mind-name">{meta.name || mind.name}</span>
              <span class="domain-tag">{meta.domain}</span>
            </div>
            <div class="card-stats">
              <span class="stat">{mind.token_count.toLocaleString()} tokens</span>
              <span class="stat">{formatBytes(mind.byte_size)}</span>
              <span class="stat">idle {formatIdle(mind.idle_time_secs)}</span>
            </div>
          </div>
          <button class="action-btn evict-btn" on:click|stopPropagation={() => onEvict(mind.id)} title="Evict to disk">
            ⏏
          </button>
        </div>
      {/each}
    {/if}

    {#if warmMinds.length > 0}
      <div class="section-label">Warm ({warmMinds.length})</div>
      {#each warmMinds as mindId (mindId)}
        {@const meta = getMindMeta(mindId)}
        <div
          class="mind-card warm"
          class:selected={selectedId === mindId}
          on:click={() => onSelect(mindId)}
          on:keydown={(e) => e.key === 'Enter' && onSelect(mindId)}
          role="button"
          tabindex="0"
          style="border-left-color: {meta.color}"
        >
          <div class="card-main">
            <div class="card-header">
              <span class="mind-name">{meta.name}</span>
              <span class="disk-badge">on disk</span>
            </div>
          </div>
          <button class="action-btn load-btn" on:click|stopPropagation={() => onLoad(mindId)} title="Load to hot">
            ▲
          </button>
        </div>
      {/each}
    {/if}
  {/if}
</div>

<style>
  .pool-list {
    flex: 1;
  }

  .empty-state {
    text-align: center;
    padding: 40px;
    color: #666;
  }

  .empty-icon {
    font-size: 32px;
    display: block;
    margin-bottom: 12px;
  }

  .empty-state h4 {
    margin: 0 0 8px;
    color: #888;
    font-size: 14px;
  }

  .empty-state p {
    margin: 0;
    font-size: 12px;
  }

  .section-label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    padding: 8px 0 4px;
    margin-top: 8px;
  }

  .section-label:first-child {
    margin-top: 0;
  }

  .mind-card {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 6px;
    border-left: 3px solid;
    margin-bottom: 4px;
    cursor: pointer;
    transition: background 0.15s;
    background: rgba(255, 255, 255, 0.02);
  }

  .mind-card:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .mind-card.selected {
    background: rgba(68, 170, 153, 0.1);
    outline: 1px solid rgba(68, 170, 153, 0.3);
  }

  .card-main {
    flex: 1;
    min-width: 0;
  }

  .card-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 4px;
  }

  .mind-name {
    font-size: 13px;
    font-weight: 600;
    color: #ccc;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .domain-tag {
    font-size: 9px;
    padding: 1px 6px;
    background: rgba(255, 255, 255, 0.05);
    border-radius: 3px;
    color: #888;
    white-space: nowrap;
  }

  .disk-badge {
    font-size: 9px;
    padding: 1px 6px;
    background: rgba(74, 144, 217, 0.15);
    border-radius: 3px;
    color: #4A90D9;
  }

  .card-stats {
    display: flex;
    gap: 12px;
  }

  .card-stats .stat {
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .action-btn {
    width: 28px;
    height: 28px;
    border-radius: 4px;
    border: 1px solid #333;
    background: #1a1a24;
    color: #888;
    cursor: pointer;
    font-size: 12px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: all 0.15s;
  }

  .action-btn:hover {
    border-color: #555;
    color: #ccc;
  }

  .evict-btn:hover {
    border-color: #fa0;
    color: #fa0;
    background: rgba(255, 170, 0, 0.1);
  }

  .load-btn:hover {
    border-color: #4a9;
    color: #4a9;
    background: rgba(68, 170, 153, 0.1);
  }
</style>
