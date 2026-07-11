<script>
  /**
   * CompressionFunnel.svelte — CSS visualization of signal compression.
   * 14.7M raw tensor values → 1 DA score in 7 tiers.
   */

  import { COMPRESSION_TIERS } from '../../lib/topologyData.js';

  // Max bar width (percentage)
  const maxLogVal = Math.log10(COMPRESSION_TIERS[0].scalars);

  function barWidth(scalars) {
    const logVal = Math.log10(Math.max(scalars, 1));
    return Math.max((logVal / maxLogVal) * 100, 5);
  }

  // Gradient from teal to red
  function barColor(index) {
    const t = index / (COMPRESSION_TIERS.length - 1);
    const r = Math.round(74 + (248 - 74) * t);
    const g = Math.round(153 + (113 - 153) * t);
    const b = Math.round(153 + (113 - 153) * t);
    return `rgb(${r}, ${g}, ${b})`;
  }
</script>

<div class="funnel">
  <span class="section-title">Signal Compression</span>
  <span class="subtitle">28.6M tensor values to 1 DA score</span>

  <div class="tiers">
    {#each COMPRESSION_TIERS as tier, i}
      <div class="tier-row">
        <span class="tier-label">{tier.tier}</span>
        <div class="bar-container">
          <div
            class="bar"
            style="width: {barWidth(tier.scalars)}%; background: {barColor(i)}"
          ></div>
        </div>
        <div class="tier-info">
          <span class="tier-count">{tier.count}</span>
          <span class="tier-name">{tier.name}</span>
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .funnel {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .section-title {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .subtitle {
    font-size: 11px;
    color: #555;
    margin-bottom: 6px;
  }

  .tiers {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .tier-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .tier-label {
    width: 14px;
    font-size: 10px;
    font-family: monospace;
    color: #555;
    font-weight: bold;
    text-align: center;
    flex-shrink: 0;
  }

  .bar-container {
    flex: 1;
    height: 14px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 3px;
    overflow: hidden;
  }

  .bar {
    height: 100%;
    border-radius: 3px;
    opacity: 0.75;
    transition: width 0.5s ease;
  }

  .tier-info {
    width: 90px;
    display: flex;
    flex-direction: column;
    gap: 0px;
    flex-shrink: 0;
  }

  .tier-count {
    font-size: 11px;
    font-family: monospace;
    color: #aaa;
    font-weight: bold;
  }

  .tier-name {
    font-size: 9px;
    color: #555;
  }
</style>
