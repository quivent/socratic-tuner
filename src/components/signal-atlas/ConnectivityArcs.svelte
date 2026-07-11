<script>
  /**
   * ConnectivityArcs.svelte — Zone-to-zone coherence chord diagram
   *
   * Iteration 4 research note (Wikipedia — Neural oscillation / EEG connectivity):
   * Real EEG connectivity analysis studies coherence between electrode sites —
   * how synchronized two regions' activity is over time — and a common way to
   * visualize the resulting pairwise matrix is a chord/connectogram diagram:
   * regions arranged around a ring, with curved arcs drawn between pairs whose
   * connectivity is strong, line thickness/opacity encoding coupling strength,
   * color encoding sign (in-phase vs anti-phase, analogous to positive/negative
   * correlation). We apply this directly to our 5 NT zones: instead of scalp
   * sites we use GLU/GABA/ACh/NE/DA, and instead of band-power coherence we
   * compute Pearson correlation of each zone's average signal *across turns* —
   * i.e. do two zones tend to rise and fall together turn-over-turn? That is a
   * time-domain analog of coherence, and it is new information the app didn't
   * expose anywhere else (existing CorrelationHeatmap only correlates signals
   * within a single turn's layers, not zones across turns).
   */

  import { ZONE_COLORS, ZONE_ORDER, ZONE_RANGES } from '../../lib/zoneConstants.js';

  export let turns = [];
  export let selectedSignal = 'mean';

  const SIZE = 180;
  const CENTER = SIZE / 2;
  const RADIUS = SIZE / 2 - 16;

  $: sitePositions = ZONE_ORDER.map((name, i) => {
    const angle = -Math.PI / 2 + (i / ZONE_ORDER.length) * Math.PI * 2;
    return { name, x: CENTER + Math.cos(angle) * RADIUS, y: CENTER + Math.sin(angle) * RADIUS, angle };
  });

  // Per-turn, per-zone average of selectedSignal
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

  function pearson(xs, ys) {
    const n = xs.length;
    if (n < 3) return 0;
    const mx = xs.reduce((a, b) => a + b, 0) / n;
    const my = ys.reduce((a, b) => a + b, 0) / n;
    let num = 0, dx2 = 0, dy2 = 0;
    for (let i = 0; i < n; i++) {
      const dx = xs[i] - mx, dy = ys[i] - my;
      num += dx * dy; dx2 += dx * dx; dy2 += dy * dy;
    }
    const denom = Math.sqrt(dx2 * dy2);
    return denom < 1e-12 ? 0 : num / denom;
  }

  // All zone pairs with correlation across turn history
  $: pairs = (() => {
    const result = [];
    for (let i = 0; i < ZONE_ORDER.length; i++) {
      for (let j = i + 1; j < ZONE_ORDER.length; j++) {
        const a = ZONE_ORDER[i], b = ZONE_ORDER[j];
        const xs = [], ys = [];
        for (const row of zoneSeriesByTurn) {
          if (row[a] != null && row[b] != null) { xs.push(row[a]); ys.push(row[b]); }
        }
        const corr = pearson(xs, ys);
        result.push({ a, b, corr, n: xs.length });
      }
    }
    return result;
  })();

  $: minSamples = 3;
  $: hasEnoughData = turns.length >= minSamples;

  function siteFor(name) { return sitePositions.find(s => s.name === name); }

  function arcPath(p1, p2) {
    // Quadratic bezier through the disc center for a chord-diagram look
    const midX = (p1.x + p2.x) / 2 + (CENTER - (p1.x + p2.x) / 2) * 0.55;
    const midY = (p1.y + p2.y) / 2 + (CENTER - (p1.y + p2.y) / 2) * 0.55;
    return `M ${p1.x} ${p1.y} Q ${midX} ${midY} ${p2.x} ${p2.y}`;
  }

  let hoverPair = null;
</script>

<div class="conn-arcs">
  <div class="conn-header">
    <span class="conn-title">Zone Connectivity</span>
    <span class="conn-hint">{hasEnoughData ? `${turns.length} turns` : `needs ${minSamples}+ turns`}</span>
  </div>

  <svg viewBox="0 0 {SIZE} {SIZE}" class="conn-svg">
    <circle cx={CENTER} cy={CENTER} r={RADIUS} fill="none" stroke="var(--border-secondary, #333)" stroke-width="1" stroke-dasharray="2,3" />

    {#if hasEnoughData}
      {#each pairs as pair}
        {#if Math.abs(pair.corr) > 0.15}
          {@const p1 = siteFor(pair.a)}
          {@const p2 = siteFor(pair.b)}
          <path
            d={arcPath(p1, p2)}
            fill="none"
            stroke={pair.corr > 0 ? '#4ade80' : '#f87171'}
            stroke-width={0.6 + Math.abs(pair.corr) * 3.4}
            opacity={0.25 + Math.abs(pair.corr) * 0.6}
            on:mouseenter={() => hoverPair = pair}
            on:mouseleave={() => hoverPair = null}
            role="presentation"
          />
        {/if}
      {/each}
    {/if}

    {#each sitePositions as site}
      <circle cx={site.x} cy={site.y} r="5" fill={ZONE_COLORS[site.name]} stroke="#08080c" stroke-width="1.5" />
      <text
        x={CENTER + Math.cos(site.angle) * (RADIUS + 12)}
        y={CENTER + Math.sin(site.angle) * (RADIUS + 12) + 3}
        text-anchor="middle"
        class="conn-label"
        fill={ZONE_COLORS[site.name]}
      >{site.name}</text>
    {/each}
  </svg>

  {#if hoverPair}
    <div class="conn-tooltip">
      {hoverPair.a} \u2194 {hoverPair.b}: <strong>{hoverPair.corr.toFixed(2)}</strong>
      <span class="conn-tooltip-meaning">{hoverPair.corr > 0 ? 'move together' : 'move opposite'}</span>
    </div>
  {:else}
    <div class="conn-legend">
      <span class="conn-legend-item"><span class="conn-swatch pos"></span>together</span>
      <span class="conn-legend-item"><span class="conn-swatch neg"></span>opposite</span>
    </div>
  {/if}
</div>

<style>
  .conn-arcs {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 8px;
    margin-bottom: 10px;
    flex-shrink: 0;
  }

  .conn-header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 4px;
  }

  .conn-title {
    font-size: 10px;
    font-weight: 700;
    color: var(--text-secondary, #ccc);
    text-transform: uppercase;
    letter-spacing: 0.4px;
  }

  .conn-hint {
    font-size: 9px;
    color: var(--text-disabled, #666);
    font-family: monospace;
  }

  .conn-svg {
    width: 100%;
    height: auto;
    display: block;
  }

  .conn-label {
    font-size: 8px;
    font-weight: 700;
    font-family: monospace;
  }

  .conn-tooltip {
    font-size: 10px;
    color: var(--text-secondary, #ccc);
    text-align: center;
    margin-top: 2px;
  }

  .conn-tooltip-meaning {
    display: block;
    font-size: 9px;
    color: var(--text-disabled, #666);
  }

  .conn-legend {
    display: flex;
    justify-content: center;
    gap: 12px;
    margin-top: 2px;
  }

  .conn-legend-item {
    font-size: 9px;
    color: var(--text-disabled, #666);
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .conn-swatch {
    width: 10px;
    height: 2px;
    display: inline-block;
    border-radius: 1px;
  }

  .conn-swatch.pos { background: #4ade80; }
  .conn-swatch.neg { background: #f87171; }
</style>
