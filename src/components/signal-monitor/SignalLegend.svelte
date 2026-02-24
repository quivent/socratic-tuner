<script>
  import { NEUROTRANSMITTERS } from '../../lib/neurotransmitters.js';

  export let signalOrder;
</script>

<div class="legend">
  {#each signalOrder as nt}
    <div class="legend-item">
      <span class="dot" style="background: {NEUROTRANSMITTERS[nt].color}"></span>
      <span class="name">{NEUROTRANSMITTERS[nt].name}</span>
      <span class="icon">{NEUROTRANSMITTERS[nt].icon}</span>
    </div>
  {/each}
</div>

<style>
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--border-primary);
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-disabled);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .name { color: var(--text-muted); }
  .icon { font-size: 12px; }
</style>
