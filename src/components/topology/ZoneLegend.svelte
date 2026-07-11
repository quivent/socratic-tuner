<script>
  /**
   * ZoneLegend.svelte — Side panel showing the 5 building zones with colors.
   * Click a zone to focus the camera on it.
   */

  import { createEventDispatcher } from 'svelte';
  import { BUILDING_ZONES, NODES } from '../../lib/topologyData.js';

  const dispatch = createEventDispatcher();

  $: zoneCounts = BUILDING_ZONES.map(z => ({
    ...z,
    count: NODES.filter(n => n.zone === z.id).length,
  }));
</script>

<div class="legend">
  <span class="section-title">Building Zones</span>

  {#each zoneCounts as zone}
    <button class="zone-row" on:click={() => dispatch('focusZone', zone.id)}>
      <span class="color-dot" style="background: {zone.color}"></span>
      <div class="zone-info">
        <span class="zone-name">{zone.name}</span>
        <span class="zone-subtitle">{zone.subtitle}</span>
      </div>
      <span class="zone-count">{zone.count}</span>
    </button>
  {/each}
</div>

<style>
  .legend {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .section-title {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 4px;
  }

  .zone-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    background: none;
    border: 1px solid transparent;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.2s;
    text-align: left;
    width: 100%;
  }

  .zone-row:hover {
    background: rgba(255, 255, 255, 0.03);
    border-color: rgba(255, 255, 255, 0.06);
  }

  .color-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .zone-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .zone-name {
    font-size: 12px;
    color: #ddd;
    font-weight: 600;
  }

  .zone-subtitle {
    font-size: 10px;
    color: #666;
  }

  .zone-count {
    font-size: 11px;
    font-family: monospace;
    color: #555;
  }
</style>
