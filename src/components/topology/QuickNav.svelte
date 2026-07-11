<script>
  /**
   * QuickNav.svelte — Side panel listing all 29 components grouped by zone.
   * Click to highlight/navigate.
   */

  import { createEventDispatcher } from 'svelte';
  import { BUILDING_ZONES, NODES } from '../../lib/topologyData.js';

  const dispatch = createEventDispatcher();

  export let selectedNodeId = null;

  $: grouped = BUILDING_ZONES.map(zone => ({
    ...zone,
    nodes: NODES.filter(n => n.zone === zone.id),
  }));
</script>

<div class="quicknav">
  <span class="section-title">All Components</span>

  {#each grouped as group}
    <div class="zone-group">
      <span class="zone-label" style="color: {group.color}">{group.name}</span>
      {#each group.nodes as node}
        <button
          class="node-btn"
          class:selected={selectedNodeId === node.id}
          style="--zone-color: {group.color}"
          on:click={() => dispatch('focusNode', node.id)}
        >
          <span class="node-name">{node.name}</span>
          <span class="node-lines">{node.lines}</span>
        </button>
      {/each}
    </div>
  {/each}
</div>

<style>
  .quicknav {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .section-title {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 2px;
  }

  .zone-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .zone-label {
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.5px;
    text-transform: uppercase;
    margin-bottom: 2px;
  }

  .node-btn {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 4px 8px;
    background: none;
    border: none;
    border-left: 2px solid transparent;
    border-radius: 3px;
    cursor: pointer;
    transition: all 0.15s;
    text-align: left;
    width: 100%;
  }

  .node-btn:hover {
    background: rgba(255, 255, 255, 0.03);
    border-left-color: var(--zone-color);
  }

  .node-btn.selected {
    background: rgba(255, 255, 255, 0.05);
    border-left-color: var(--zone-color);
  }

  .node-name {
    font-size: 11px;
    color: #bbb;
  }

  .node-lines {
    font-size: 10px;
    font-family: monospace;
    color: #555;
  }
</style>
