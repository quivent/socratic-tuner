<script>
  /**
   * SessionVitals.svelte — Live neurofeedback-style dashboard strip
   *
   * Iteration 7 research note (neurofeedback / biofeedback dashboards):
   * Neurofeedback systems give a continuous visual reward tied to a target
   * brain state, and closed-loop biofeedback dashboards (reviewed in this
   * iteration's research) consolidate multiple physiological streams into a
   * single glanceable summary rather than forcing the user to cross-reference
   * separate panels. This component is the capstone view that ties together
   * everything built in iterations 1-6: the DA "reward" signal (the app's
   * analog of the trained brain state), per-zone mini reward bars, the
   * anomaly count from this session's z-score spike detector, and a session
   * trend arrow — all in one strip, so a user glancing at Signal Atlas for a
   * few seconds gets the same "how is this session going" read a neurofeedback
   * operator gets from a live vitals dashboard.
   */

  import { ZONE_RANGES, ZONE_COLORS } from '../../lib/zoneConstants.js';

  export let turns = [];
  export let zoneSummaries = [];
  export let turn = null;
  export let zThreshold = 2.0;
  export let selectedSignal = 'mean';

  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    return v.toExponential(2);
  }

  // DA trend across recent turns (reward signal trajectory)
  $: daSeries = turns.map(t => t.da).filter(v => v != null);
  $: daTrend = (() => {
    if (daSeries.length < 4) return 0;
    const recent = daSeries.slice(-4);
    const first = recent.slice(0, 2).reduce((a, b) => a + b, 0) / 2;
    const last = recent.slice(-2).reduce((a, b) => a + b, 0) / 2;
    return last - first;
  })();

  $: currentDa = turn?.da ?? null;

  // Zone reward-bar normalization (0..1 within this turn's zone averages)
  $: zoneMax = Math.max(...zoneSummaries.map(z => Math.abs(z.avg || 0)), 1e-9);

  // Session-wide anomaly count (reuses the same z-score logic as AnomalyLog)
  $: anomalyCount = (() => {
    if (turns.length < 4) return 0;
    let count = 0;
    for (const z of ZONE_RANGES) {
      const series = turns.map(t => {
        if (!t.layer_stats) return null;
        const vals = [];
        for (let i = z.start; i < z.end; i++) {
          const stat = t.layer_stats[i];
          const v = stat ? stat[selectedSignal] : null;
          if (v != null) vals.push(v);
        }
        return vals.length > 0 ? vals.reduce((a, b) => a + b, 0) / vals.length : null;
      });
      const valid = series.filter(v => v != null);
      if (valid.length < 2) continue;
      const mean = valid.reduce((a, b) => a + b, 0) / valid.length;
      const variance = valid.reduce((a, v) => a + (v - mean) ** 2, 0) / valid.length;
      const std = Math.sqrt(variance);
      if (std <= 1e-12) continue;
      for (const v of series) {
        if (v == null) continue;
        if (Math.abs((v - mean) / std) >= zThreshold) count++;
      }
    }
    return count;
  })();

  $: sessionState = (() => {
    if (turns.length === 0) return { label: 'Idle', color: '#666' };
    if (daTrend > 0.02) return { label: 'Improving', color: '#4ade80' };
    if (daTrend < -0.02) return { label: 'Declining', color: '#f87171' };
    return { label: 'Stable', color: '#facc15' };
  })();
</script>

<div class="session-vitals">
  <div class="vital-block reward">
    <span class="vital-label">Reward (DA)</span>
    <span class="vital-value" style="color: #f87171">{fmtSig(currentDa)}</span>
    <span class="vital-trend" class:up={daTrend > 0.005} class:down={daTrend < -0.005}>
      {#if daTrend > 0.005}&#9650;{:else if daTrend < -0.005}&#9660;{:else}&#8212;{/if}
    </span>
  </div>

  <span class="vital-sep"></span>

  <div class="vital-block zones">
    <span class="vital-label">Zones</span>
    <div class="zone-bars">
      {#each zoneSummaries as z}
        {@const pct = Math.min(100, (Math.abs(z.avg || 0) / zoneMax) * 100)}
        <div class="zone-bar-item" title="{z.name}: {fmtSig(z.avg)}">
          <div class="zone-bar-track">
            <div class="zone-bar-fill" style="height: {pct}%; background: {z.color}"></div>
          </div>
          <span class="zone-bar-label" style="color: {z.color}">{z.name}</span>
        </div>
      {/each}
    </div>
  </div>

  <span class="vital-sep"></span>

  <div class="vital-block">
    <span class="vital-label">Anomalies</span>
    <span class="vital-value" class:alert={anomalyCount > 0} style={anomalyCount > 0 ? 'color: #fb923c' : ''}>{anomalyCount}</span>
  </div>

  <span class="vital-sep"></span>

  <div class="vital-block">
    <span class="vital-label">Turns</span>
    <span class="vital-value">{turns.length}</span>
  </div>

  <span class="vital-sep"></span>

  <div class="vital-block session-state">
    <span class="state-dot" style="background: {sessionState.color}; box-shadow: 0 0 6px {sessionState.color}"></span>
    <span class="vital-value" style="color: {sessionState.color}">{sessionState.label}</span>
  </div>
</div>

<style>
  .session-vitals {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 6px 16px;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-primary);
    box-shadow: 0 1px 0 rgba(68, 170, 153, 0.06) inset;
    flex-shrink: 0;
    overflow-x: auto;
  }

  .vital-block {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .vital-label {
    font-size: 9px;
    color: var(--text-disabled, #666);
    text-transform: uppercase;
    letter-spacing: 0.4px;
    white-space: nowrap;
  }

  .vital-value {
    font-size: 13px;
    font-weight: 700;
    font-family: monospace;
    color: var(--text-primary, #fff);
  }

  .vital-value.alert {
    animation: alert-pulse 1.6s ease-in-out infinite;
  }

  .vital-trend {
    font-size: 10px;
    color: var(--text-disabled, #666);
  }

  .vital-trend.up { color: #4ade80; }
  .vital-trend.down { color: #f87171; }

  .vital-sep {
    width: 1px;
    height: 20px;
    background: var(--border-secondary, #333);
    flex-shrink: 0;
  }

  .zone-bars {
    display: flex;
    align-items: flex-end;
    gap: 5px;
    height: 24px;
  }

  .zone-bar-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    height: 100%;
    justify-content: flex-end;
  }

  .zone-bar-track {
    width: 6px;
    height: 18px;
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 2px;
    display: flex;
    align-items: flex-end;
    overflow: hidden;
  }

  .zone-bar-fill {
    width: 100%;
    border-radius: 2px;
    transition: height 0.3s ease;
  }

  .zone-bar-label {
    font-size: 7px;
    font-weight: 700;
    font-family: monospace;
  }

  .session-state {
    margin-left: auto;
  }

  .state-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  @keyframes alert-pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
  }
</style>
