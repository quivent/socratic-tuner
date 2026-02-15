<script>
  /** Reusable signal bar for neurotransmitter zone values */
  export let value = 0;
  export let color = '#666';
  export let label = '';
  export let showValue = true;

  $: width = Math.min(Math.abs(value) * 100, 100);
  $: displayValue = typeof value === 'number' ? value.toFixed(3) : value;
</script>

<div class="signal-bar-row">
  {#if label}
    <div class="bar-label" style="color: {color}">{label}</div>
  {/if}
  <div class="bar-container">
    <div class="bar-fill" style="width: {width}%; background: {color}"></div>
  </div>
  {#if showValue}
    <div class="bar-value">{displayValue}</div>
  {/if}
</div>

<style>
  .signal-bar-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 16px;
  }

  .bar-label {
    font-weight: 700;
    font-size: 0.8rem;
    min-width: 42px;
    text-transform: uppercase;
  }

  .bar-container {
    flex: 1;
    height: 12px;
    background: #333;
    border-radius: 6px;
    overflow: hidden;
  }

  .bar-fill {
    height: 100%;
    border-radius: 6px;
    transition: width 0.3s;
  }

  .bar-value {
    font-size: 0.8rem;
    font-family: monospace;
    color: #aaa;
    text-align: right;
    min-width: 52px;
  }
</style>
