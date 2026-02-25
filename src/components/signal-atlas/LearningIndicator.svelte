<script>
  /**
   * LearningIndicator.svelte — DA trend sparkline + learning phase detection
   */

  export let turns = [];
  export let activeTurn = -1;

  // Sparkline geometry
  const WIDTH = 230;
  const HEIGHT = 80;
  const PAD = 4;
  const PLOT_W = WIDTH - PAD * 2;
  const PLOT_H = HEIGHT - PAD * 2;

  // daRaw keeps 1:1 with turns (null-safe); daValid excludes nulls for stats
  $: daRaw = turns.map(t => t.da ?? null);
  $: daValid = daRaw.filter(v => v != null);
  $: daMin = daValid.length > 0 ? Math.min(...daValid) : 0;
  $: daMax = daValid.length > 0 ? Math.max(...daValid) : 1;
  $: daRange = daMax === daMin ? 1 : daMax - daMin;

  // Running statistics (null-filtered)
  $: daMean = daValid.length > 0
    ? daValid.reduce((a, b) => a + b, 0) / daValid.length
    : 0;
  $: daStd = (() => {
    if (daValid.length < 2) return 0;
    const v = daValid.reduce((a, x) => a + (x - daMean) ** 2, 0) / daValid.length;
    return Math.sqrt(v);
  })();
  $: threshold = Math.max(0.10, daMean + 1.5 * daStd);

  // Current DA z-score
  $: currentDa = activeTurn >= 0 && activeTurn < turns.length ? turns[activeTurn].da : null;
  $: zScore = currentDa != null && daStd > 0 ? (currentDa - daMean) / daStd : 0;

  // Phase detection
  $: phase = (() => {
    if (daValid.length < 3) return 'baseline';
    const recent = daValid.slice(-5);
    const recentMean = recent.reduce((a, b) => a + b, 0) / recent.length;
    if (recentMean > daMean + daStd) return 'acquisition';
    if (recentMean < daMean - daStd) return 'consolidation';
    return 'integration';
  })();

  const phaseColors = {
    baseline: '#666',
    acquisition: '#4ade80',
    integration: '#facc15',
    consolidation: '#60a5fa',
  };

  // Sparkline path (uses daRaw to keep 1:1 turn alignment, skips nulls)
  $: sparkPath = (() => {
    if (daRaw.length < 2) return '';
    let d = '';
    let first = true;
    for (let i = 0; i < daRaw.length; i++) {
      if (daRaw[i] == null) continue;
      const x = PAD + (i / (daRaw.length - 1)) * PLOT_W;
      const y = PAD + PLOT_H - ((daRaw[i] - daMin) / daRange) * PLOT_H;
      d += (first ? 'M' : 'L') + x.toFixed(1) + ',' + y.toFixed(1);
      first = false;
    }
    return d;
  })();

  // Threshold line y position
  $: threshY = PAD + PLOT_H - ((threshold - daMin) / daRange) * PLOT_H;

  // Active turn marker
  $: activeX = activeTurn >= 0 && daRaw.length > 1
    ? PAD + (activeTurn / (daRaw.length - 1)) * PLOT_W
    : -10;
  $: activeY = activeTurn >= 0 && activeTurn < daRaw.length && daRaw[activeTurn] != null
    ? PAD + PLOT_H - ((daRaw[activeTurn] - daMin) / daRange) * PLOT_H
    : -10;

  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    return v.toExponential(2);
  }
</script>

<div class="learning-indicator">
  <div class="li-header">
    <span class="li-title">Learning</span>
    <span class="li-phase" style="color: {phaseColors[phase]}">{phase}</span>
  </div>

  <svg viewBox="0 0 {WIDTH} {HEIGHT}" class="sparkline" role="img" aria-label="DA signal trend sparkline">
    <!-- Threshold line -->
    {#if daValid.length >= 3 && threshY >= PAD && threshY <= HEIGHT - PAD}
      <line
        x1={PAD} y1={threshY} x2={WIDTH - PAD} y2={threshY}
        stroke="#f87171" stroke-width="0.5" stroke-dasharray="3,3" opacity="0.5"
      />
    {/if}

    <!-- DA sparkline -->
    {#if sparkPath}
      <path d={sparkPath} fill="none" stroke="#f87171" stroke-width="1.5" />
    {/if}

    <!-- Active turn marker -->
    {#if activeTurn >= 0 && activeTurn < daRaw.length}
      <circle cx={activeX} cy={activeY} r="3" fill="#f87171" stroke="#fff" stroke-width="0.5" />
    {/if}

    <!-- Turn phase markers -->
    {#each daRaw as da, i}
      {#if da != null && i > 0 && i < daRaw.length - 1}
        <circle
          cx={PAD + (i / (daRaw.length - 1)) * PLOT_W}
          cy={PAD + PLOT_H - ((da - daMin) / daRange) * PLOT_H}
          r="1.5"
          fill={da > threshold ? '#fff' : '#333'}
          opacity="0.6"
        />
      {/if}
    {/each}
  </svg>

  <div class="li-stats">
    <div class="li-stat">
      <span class="li-label">DA</span>
      <span class="li-value" style="color: #f87171">{fmtSig(currentDa)}</span>
    </div>
    <div class="li-stat">
      <span class="li-label">z</span>
      <span class="li-value" class:high={Math.abs(zScore) > 1.5}>{zScore.toFixed(2)}</span>
    </div>
    <div class="li-stat">
      <span class="li-label">&mu;</span>
      <span class="li-value">{fmtSig(daMean)}</span>
    </div>
    <div class="li-stat">
      <span class="li-label">&sigma;</span>
      <span class="li-value">{fmtSig(daStd)}</span>
    </div>
  </div>
</div>

<style>
  .learning-indicator {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 8px;
  }

  .li-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 4px;
  }

  .li-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-secondary, #ccc);
  }

  .li-phase {
    font-size: 10px;
    font-weight: 600;
    text-transform: capitalize;
  }

  .sparkline {
    width: 100%;
    height: 80px;
    display: block;
  }

  .li-stats {
    display: flex;
    gap: 8px;
    margin-top: 4px;
  }

  .li-stat {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    flex: 1;
  }

  .li-label {
    font-size: 9px;
    color: var(--text-disabled, #666);
  }

  .li-value {
    font-size: 11px;
    font-family: monospace;
    color: var(--text-secondary, #ccc);
  }

  .li-value.high {
    color: #f87171;
    font-weight: 600;
  }
</style>
