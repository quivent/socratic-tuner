<script>
  export let adapters;
  export let selectedAdapter;
  export let compareMode;
  export let compareAdapters;
  export let onSelectAdapter;
  export let formatDate;
  export let formatDelta;
</script>

{#if adapters.length === 0}
  <div class="empty-state">
    <span class="icon">💾</span>
    <h4>No Saved Adapters</h4>
    <p>Save your first adapter after running a discourse.</p>
  </div>
{:else}
  <div class="adapter-list">
    {#each adapters as adapter}
      <div
        class="adapter-card"
        class:selected={selectedAdapter?.id === adapter.id}
        class:comparing={compareAdapters.some(a => a.id === adapter.id)}
        role="button"
        tabindex="0"
        on:click={() => onSelectAdapter(adapter)}
        on:keydown={e => e.key === 'Enter' && onSelectAdapter(adapter)}
      >
        <div class="card-header">
          <div class="adapter-name">{adapter.name}</div>
          {#if compareMode && compareAdapters.some(a => a.id === adapter.id)}
            <span class="compare-badge">
              {compareAdapters.findIndex(a => a.id === adapter.id) + 1}
            </span>
          {/if}
        </div>

        <div class="adapter-stats">
          <div class="stat">
            <span class="label">Turns</span>
            <span class="value">{adapter.turn_count}</span>
          </div>
          <div class="stat">
            <span class="label">Delta</span>
            <span class="value">{formatDelta(adapter.total_delta)}</span>
          </div>
        </div>

        <div class="adapter-meta">
          <span class="date">{formatDate(adapter.created_at)}</span>
        </div>

        {#if adapter.notes}
          <div class="adapter-notes">{adapter.notes}</div>
        {/if}

        {#if adapter.parent_id}
          <div class="lineage">
            Parent: {adapters.find(a => a.id === adapter.parent_id)?.name || 'Unknown'}
          </div>
        {/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .empty-state {
    text-align: center;
    padding: 40px;
    color: #666;
  }

  .empty-state .icon {
    font-size: 48px;
    display: block;
    margin-bottom: 16px;
  }

  .empty-state h4 {
    margin: 0 0 8px;
    color: #888;
  }

  .empty-state p {
    margin: 0;
    font-size: 13px;
  }

  .adapter-list {
    display: grid;
    gap: 12px;
    margin-bottom: 16px;
  }

  .adapter-card {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .adapter-card:hover {
    background: rgba(255, 255, 255, 0.04);
    border-color: #333;
  }

  .adapter-card.selected {
    background: rgba(74, 153, 153, 0.1);
    border-color: #4a9;
  }

  .adapter-card.comparing {
    background: rgba(255, 160, 0, 0.1);
    border-color: #fa0;
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  .adapter-name {
    font-weight: bold;
    color: #ccc;
    font-size: 14px;
  }

  .compare-badge {
    width: 20px;
    height: 20px;
    background: #fa0;
    color: #000;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 11px;
    font-weight: bold;
  }

  .adapter-stats {
    display: flex;
    gap: 16px;
    margin-bottom: 8px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .stat .label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .stat .value {
    font-size: 13px;
    color: #4a9;
    font-family: monospace;
  }

  .adapter-meta {
    font-size: 11px;
    color: #666;
  }

  .adapter-notes {
    margin-top: 8px;
    font-size: 12px;
    color: #888;
    font-style: italic;
  }

  .lineage {
    margin-top: 8px;
    font-size: 11px;
    color: #666;
    padding-top: 8px;
    border-top: 1px dashed #1a1a24;
  }
</style>
