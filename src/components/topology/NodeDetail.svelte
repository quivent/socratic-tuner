<script>
  /**
   * NodeDetail.svelte — Side panel showing details for a selected component node.
   */

  import { createEventDispatcher } from 'svelte';
  import { BUILDING_ZONES, KEY_FILES } from '../../lib/topologyData.js';

  const dispatch = createEventDispatcher();

  export let node = null;

  $: zone = node ? BUILDING_ZONES.find(z => z.id === node.zone) : null;
  $: files = node ? (KEY_FILES[node.id] || []) : [];
</script>

{#if node}
  <div class="detail-panel">
    <div class="header" style="border-left-color: {zone?.color || '#555'}">
      <h3>{node.name}</h3>
      <span class="lines">{node.lines.toLocaleString()} lines</span>
    </div>

    <p class="purpose">{node.purpose}</p>

    <div class="meta">
      <div class="meta-row">
        <span class="label">Zone</span>
        <span class="value" style="color: {zone?.color || '#888'}">{zone?.name || '—'}</span>
      </div>
      <div class="meta-row">
        <span class="label">Layer</span>
        <span class="value">{node.layer}</span>
      </div>
    </div>

    {#if files.length > 0}
      <div class="files">
        <span class="section-title">Key Files</span>
        {#each files as file}
          <div class="file-path">{file}</div>
        {/each}
      </div>
    {/if}

    {#if node.view}
      <button class="nav-btn" on:click={() => dispatch('navigate', node.view)}>
        Go to {node.name} Tab
      </button>
    {/if}
  </div>
{:else}
  <div class="empty">
    <p>Click a component in the 3D view to see details.</p>
  </div>
{/if}

<style>
  .detail-panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .header {
    border-left: 3px solid;
    padding-left: 10px;
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .header h3 {
    margin: 0;
    font-size: 15px;
    color: #fff;
  }

  .lines {
    font-size: 11px;
    color: #888;
    font-family: monospace;
  }

  .purpose {
    font-size: 12px;
    color: #aaa;
    margin: 0;
    line-height: 1.5;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .meta-row {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
  }

  .meta-row .label {
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .meta-row .value {
    font-family: monospace;
  }

  .files {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .section-title {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 2px;
  }

  .file-path {
    font-size: 11px;
    font-family: monospace;
    color: #4a9;
    padding: 3px 6px;
    background: rgba(74, 170, 153, 0.06);
    border-radius: 3px;
  }

  .nav-btn {
    margin-top: 4px;
    padding: 8px 14px;
    background: rgba(74, 170, 153, 0.12);
    border: 1px solid rgba(74, 170, 153, 0.3);
    border-radius: 6px;
    color: #4a9;
    font-size: 12px;
    cursor: pointer;
    transition: background 0.2s;
  }

  .nav-btn:hover {
    background: rgba(74, 170, 153, 0.2);
  }

  .empty {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 30px 0;
  }

  .empty p {
    font-size: 12px;
    color: #555;
    text-align: center;
  }
</style>
