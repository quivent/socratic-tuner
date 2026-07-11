<script>
  /**
   * AnomalyLog.svelte — Z-score spike/anomaly detection across zones & turns
   *
   * Iteration 6 research note (Event-Related Potentials / biosignal anomaly
   * detection): ERP analysis flags trials as artifacts using fixed or
   * statistically-derived thresholds (e.g. amplitude/slope beyond N standard
   * deviations), and general anomaly-detection practice commonly uses a
   * z-score threshold (|z| > 2 or 3) to flag a spike relative to a rolling
   * baseline. We apply the same z-score approach per-zone across the turn
   * history: for each zone, compute the mean/stddev of its average signal
   * value over all turns, then flag any turn where that zone's z-score
   * exceeds the threshold — surfacing exactly which zone spiked, on which
   * turn, and by how much. This complements LearningIndicator (which only
   * tracks DA) by covering all 5 zones and keeping a scrollable annotation
   * log, similar to how ERP software logs rejected/flagged trials.
   */

  import { ZONE_RANGES, ZONE_COLORS } from '../../lib/zoneConstants.js';
  import { createEventDispatcher } from 'svelte';

  export let turns = [];
  export let selectedSignal = 'mean';
  export let zThreshold = 2.0;

  const dispatch = createEventDispatcher();

  // Per-zone, per-turn average value
  $: zoneSeriesByTurn = turns.map(t => {
    const out = {};
    for (const z of ZONE_RANGES) {
      if (!t.layer_stats) { out[z.name] = null; continue; }
      const vals = [];
      for (let i = z.start; i < z.end; i++) {
        const stat = t.layer_stats[i];
        const v = stat ? stat[selectedSignal] : null;
        if (v != null) vals.push(v);
      }
      out[z.name] = vals.length > 0 ? vals.reduce((a, b) => a + b, 0) / vals.length : null;
    }
    return out;
  });

  function meanStd(arr) {
    const valid = arr.filter(v => v != null);
    if (valid.length < 2) return { mean: 0, std: 0, n: valid.length };
    const mean = valid.reduce((a, b) => a + b, 0) / valid.length;
    const variance = valid.reduce((a, v) => a + (v - mean) ** 2, 0) / valid.length;
    return { mean, std: Math.sqrt(variance), n: valid.length };
  }

  // Detect anomalies: for each zone, compute stats across all turns, flag |z| > threshold
  $: anomalies = (() => {
    if (turns.length < 4) return [];
    const results = [];
    for (const z of ZONE_RANGES) {
      const series = zoneSeriesByTurn.map(row => row[z.name]);
      const { mean, std } = meanStd(series);
      if (std <= 1e-12) continue;
      for (let ti = 0; ti < series.length; ti++) {
        const v = series[ti];
        if (v == null) continue;
        const zScore = (v - mean) / std;
        if (Math.abs(zScore) >= zThreshold) {
          results.push({ turnIdx: ti, zone: z.name, color: ZONE_COLORS[z.name], value: v, zScore, mean, std });
        }
      }
    }
    // Most recent / most extreme first
    results.sort((a, b) => b.turnIdx - a.turnIdx || Math.abs(b.zScore) - Math.abs(a.zScore));
    return results;
  })();

  function fmtSig(v) {
    if (v == null) return '\u2014';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    return v.toExponential(2);
  }

  function labelFor(a) {
    // ERP-style deflection naming: sign + magnitude class, e.g. "P2.4" / "N3.1"
    const sign = a.zScore > 0 ? 'P' : 'N';
    return `${sign}${Math.abs(a.zScore).toFixed(1)}`;
  }
</script>

<div class="anomaly-log">
  <div class="anomaly-header">
    <span class="anomaly-title">Anomaly Log</span>
    <span class="anomaly-count" class:has-items={anomalies.length > 0}>{anomalies.length}</span>
  </div>

  {#if turns.length < 4}
    <div class="anomaly-empty">Needs 4+ turns to establish a baseline.</div>
  {:else if anomalies.length === 0}
    <div class="anomaly-empty">No spikes \u2265 {zThreshold}\u03c3 detected.</div>
  {:else}
    <div class="anomaly-list">
      {#each anomalies.slice(0, 12) as a}
        <button class="anomaly-item" on:click={() => dispatch('jumpToTurn', a.turnIdx)} title="Jump to turn {a.turnIdx + 1}">
          <span class="anomaly-marker" style="background: {a.color}; box-shadow: 0 0 4px {a.color}">{labelFor(a)}</span>
          <span class="anomaly-detail">
            <span class="anomaly-zone" style="color: {a.color}">{a.zone}</span>
            <span class="anomaly-turn">turn {a.turnIdx + 1}</span>
          </span>
          <span class="anomaly-z" class:pos={a.zScore > 0} class:neg={a.zScore < 0}>
            {a.zScore > 0 ? '+' : ''}{a.zScore.toFixed(2)}\u03c3
          </span>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .anomaly-log {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 8px;
    margin-bottom: 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .anomaly-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .anomaly-title {
    font-size: 10px;
    font-weight: 700;
    color: var(--text-secondary, #ccc);
    text-transform: uppercase;
    letter-spacing: 0.4px;
  }

  .anomaly-count {
    font-size: 10px;
    font-family: monospace;
    color: var(--text-disabled, #666);
    padding: 1px 6px;
    border-radius: 8px;
    background: var(--bg-secondary, #14141c);
  }

  .anomaly-count.has-items {
    color: #fb923c;
    background: rgba(251, 146, 60, 0.12);
  }

  .anomaly-empty {
    font-size: 10px;
    color: var(--text-disabled, #666);
    text-align: center;
    padding: 8px 4px;
  }

  .anomaly-list {
    display: flex;
    flex-direction: column;
    gap: 3px;
    max-height: 160px;
    overflow-y: auto;
  }

  .anomaly-item {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-secondary, #14141c);
    border: 1px solid var(--border-secondary, #333);
    border-radius: 4px;
    padding: 3px 6px;
    cursor: pointer;
    text-align: left;
    transition: border-color 0.15s;
  }

  .anomaly-item:hover {
    border-color: var(--accent-primary, #4a9);
  }

  .anomaly-marker {
    font-size: 8px;
    font-weight: 700;
    font-family: monospace;
    color: #08080c;
    border-radius: 3px;
    padding: 1px 3px;
    flex-shrink: 0;
  }

  .anomaly-detail {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    line-height: 1.2;
  }

  .anomaly-zone {
    font-size: 10px;
    font-weight: 700;
  }

  .anomaly-turn {
    font-size: 9px;
    color: var(--text-disabled, #666);
    font-family: monospace;
  }

  .anomaly-z {
    font-size: 10px;
    font-family: monospace;
    font-weight: 700;
    flex-shrink: 0;
  }

  .anomaly-z.pos { color: #4ade80; }
  .anomaly-z.neg { color: #f87171; }
</style>
