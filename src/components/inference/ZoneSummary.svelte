<script>
  export let stats = null;

  const ZONE_COLORS = {
    glu: '#E91E63',
    gaba: '#3F51B5',
    ach: '#009688',
    ne: '#FF9800',
    da: '#9C27B0'
  };

  const ZONE_NAMES = {
    glu: 'Glutamate',
    gaba: 'GABA',
    ach: 'Acetylcholine',
    ne: 'Norepinephrine',
    da: 'Dopamine'
  };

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
          <div class="zone-label" style="color: {getColor(zone)}">{zone.toUpperCase()}</div>
          <div class="zone-bar-container">
            <div
              class="zone-bar"
              style="width: {Math.min(Math.abs(value) * 100, 100)}%; background: {getColor(zone)}"
            ></div>
          </div>
          <div class="zone-value">{typeof value === 'number' ? value.toFixed(3) : value}</div>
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
    grid-template-columns: 50px 1fr 60px 100px;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0;
  }

  .zone-label {
    font-weight: 700;
    font-size: 0.8rem;
  }

  .zone-bar-container {
    height: 12px;
    background: #333;
    border-radius: 6px;
    overflow: hidden;
  }

  .zone-bar {
    height: 100%;
    border-radius: 6px;
    transition: width 0.3s;
  }

  .zone-value {
    font-size: 0.8rem;
    font-family: monospace;
    color: #aaa;
    text-align: right;
  }

  .zone-name {
    font-size: 0.75rem;
    color: #666;
  }
</style>
