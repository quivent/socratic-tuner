<script>
  import { ZONE_COLORS, ZONE_NAMES } from '../../lib/neurotransmitters.js';
  import SignalBar from './SignalBar.svelte';

  export let stats = null;

  function getColor(zone) { return ZONE_COLORS[zone.toLowerCase()] || '#666'; }
  function getName(zone) { return ZONE_NAMES[zone.toLowerCase()] || zone; }
</script>

{#if stats}
  <div class="zone-summary">
    <h3>Neurotransmitter Zone Activity</h3>
    <p class="description">Layer activations mapped to neurotransmitter-inspired processing zones</p>
    <div class="zone-bars">
      {#each Object.entries(stats) as [zone, value]}
        <div class="zone-row">
          <div class="bar-wrapper">
            <SignalBar {value} color={getColor(zone)} label={zone.toUpperCase()} />
          </div>
          <div class="zone-name">{getName(zone)}</div>
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .zone-summary {
    margin-bottom: 1.5rem;
    padding: 1rem;
    background: #252525;
    border-radius: 8px;
  }

  h3 {
    margin: 0 0 0.75rem;
    font-size: 0.95rem;
    color: #ccc;
  }

  .description {
    font-size: 0.8rem;
    color: #888;
    margin-bottom: 1rem;
  }

  .zone-row {
    display: grid;
    grid-template-columns: 1fr 100px;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0;
  }

  .bar-wrapper {
    min-width: 0;
  }

  .zone-name {
    font-size: 0.75rem;
    color: #666;
  }
</style>
