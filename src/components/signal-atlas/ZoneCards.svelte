<script>
  /**
   * ZoneCards.svelte — 5 interactive zone identity cards with live signal values
   */

  import { createEventDispatcher } from 'svelte';

  export let zones = [];
  export let selectedLayer = null;

  const dispatch = createEventDispatcher();

  const ZONE_NAMES = {
    GLU: 'Glutamate',
    GABA: 'GABA',
    ACh: 'Acetylcholine',
    NE: 'Norepinephrine',
    DA: 'Dopamine',
  };

  const ZONE_ROLES = {
    GLU: 'Activation / Token Processing',
    GABA: 'Inhibition / Filtering',
    ACh: 'Learning / Association',
    NE: 'Amplification / Salience',
    DA: 'Output / Reward Signal',
  };

  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(5);
    return v.toExponential(2);
  }

  function fmtDelta(v) {
    if (v == null || v === 0) return '';
    const sign = v > 0 ? '+' : '';
    return sign + fmtSig(v);
  }

  function isActive(zone) {
    if (selectedLayer == null) return false;
    return selectedLayer >= zone.start && selectedLayer < zone.end;
  }
</script>

<div class="zone-cards">
  {#each zones as zone}
    <button
      class="zone-card"
      class:active={isActive(zone)}
      on:click={() => dispatch('zoneClick', zone.name)}
    >
      <div class="zone-color-bar" style="background: {zone.color}"></div>
      <div class="zone-content">
        <div class="zone-header">
          <span class="zone-name" style="color: {zone.color}">{zone.name}</span>
          <span class="zone-full">{ZONE_NAMES[zone.name] || zone.name}</span>
        </div>
        <div class="zone-range">Layers {zone.start}\u2013{zone.end - 1}</div>
        <div class="zone-role">{ZONE_ROLES[zone.name] || ''}</div>
        <div class="zone-values">
          <span class="zone-mean">{fmtSig(zone.avg)}</span>
          {#if zone.delta != null && zone.delta !== 0}
            <span class="zone-delta" class:positive={zone.delta > 0} class:negative={zone.delta < 0}>
              {fmtDelta(zone.delta)}
            </span>
          {/if}
        </div>
      </div>
    </button>
  {/each}
</div>

<style>
  .zone-cards {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .zone-card {
    display: flex;
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    overflow: hidden;
    cursor: pointer;
    transition: all 0.15s;
    text-align: left;
    padding: 0;
  }

  .zone-card:hover {
    border-color: var(--border-secondary, #333);
    background: var(--bg-elevated, #252525);
  }

  .zone-card.active {
    border-color: var(--accent-primary, #4a9);
    box-shadow: inset 0 0 8px rgba(68, 170, 153, 0.15);
  }

  .zone-color-bar {
    width: 4px;
    flex-shrink: 0;
  }

  .zone-content {
    padding: 8px 10px;
    flex: 1;
    min-width: 0;
  }

  .zone-header {
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin-bottom: 2px;
  }

  .zone-name {
    font-weight: 700;
    font-size: 13px;
  }

  .zone-full {
    font-size: 10px;
    color: var(--text-disabled, #666);
  }

  .zone-range {
    font-size: 10px;
    color: var(--text-muted, #888);
    font-family: monospace;
  }

  .zone-role {
    font-size: 9px;
    color: var(--text-disabled, #666);
    margin-top: 2px;
  }

  .zone-values {
    display: flex;
    align-items: baseline;
    gap: 6px;
    margin-top: 4px;
  }

  .zone-mean {
    font-size: 13px;
    font-family: monospace;
    font-weight: 600;
    color: var(--text-primary, #fff);
  }

  .zone-delta {
    font-size: 10px;
    font-family: monospace;
  }

  .zone-delta.positive { color: #4ade80; }
  .zone-delta.negative { color: #f87171; }
</style>
