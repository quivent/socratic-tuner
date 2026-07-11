<script>
  /**
   * TopographicMinimap.svelte — EEG-style topographic map
   *
   * Iteration 1 research note (Wikipedia — Electroencephalography / EEG topography):
   * Clinical EEG maps scalp voltage onto a 2D projection by interpolating between
   * discrete electrode sites (10-20 system), producing a smooth color field rather
   * than a list of numbers. William Grey Walter's 1950s "EEG topography" was the
   * first attempt to render electrical activity this way. We borrow that idea here:
   * the 5 NT zones are treated like 5 macro-electrode sites arranged around a
   * radial "scalp", and the current signal is interpolated across the disc using
   * inverse-distance weighting — the same category of technique (nearest-neighbor /
   * distance-weighted interpolation) used by real topoplot tools.
   */

  import { ZONE_COLORS, ZONE_ORDER } from '../../lib/zoneConstants.js';

  export let zones = []; // [{ name, color, avg, delta, start, end }]
  export let selectedLayer = null;

  const SIZE = 180;
  const CENTER = SIZE / 2;
  const RADIUS = SIZE / 2 - 14;
  const RES = 48; // grid resolution for interpolation

  // Zone "electrode" positions — evenly spaced around the circle,
  // ordered GLU -> GABA -> ACh -> NE -> DA (bottom-of-stack to top-of-stack)
  $: sitePositions = ZONE_ORDER.map((name, i) => {
    const angle = -Math.PI / 2 + (i / ZONE_ORDER.length) * Math.PI * 2;
    return {
      name,
      x: CENTER + Math.cos(angle) * RADIUS * 0.82,
      y: CENTER + Math.sin(angle) * RADIUS * 0.82,
      angle,
    };
  });

  // Normalize zone averages to 0..1 for color interpolation
  $: zoneByName = new Map(zones.map(z => [z.name, z]));
  $: values = ZONE_ORDER.map(name => {
    const z = zoneByName.get(name);
    return z ? z.avg : 0;
  });
  $: vmin = Math.min(...values, 0);
  $: vmax = Math.max(...values, vmin + 1e-9);
  $: normValues = values.map(v => (v - vmin) / (vmax - vmin || 1));

  // Build interpolated grid using inverse-distance weighting (IDW) —
  // same family of technique as topoplot's spline/IDW interpolation between electrodes.
  function buildField(norms) {
    const cells = [];
    const step = (RADIUS * 2) / RES;
    for (let gy = 0; gy < RES; gy++) {
      for (let gx = 0; gx < RES; gx++) {
        const px = CENTER - RADIUS + gx * step + step / 2;
        const py = CENTER - RADIUS + gy * step + step / 2;
        const dx = px - CENTER;
        const dy = py - CENTER;
        const distFromCenter = Math.sqrt(dx * dx + dy * dy);
        if (distFromCenter > RADIUS) continue;

        let weightSum = 0;
        let valueSum = 0;
        for (let i = 0; i < sitePositions.length; i++) {
          const site = sitePositions[i];
          const ddx = px - site.x;
          const ddy = py - site.y;
          const d = Math.sqrt(ddx * ddx + ddy * ddy) + 0.001;
          const w = 1 / (d * d);
          weightSum += w;
          valueSum += w * norms[i];
        }
        const val = valueSum / weightSum;
        cells.push({ x: px, y: py, val, size: step });
      }
    }
    return cells;
  }

  $: field = buildField(normValues);

  // Diverging colormap: blue (low) -> teal (mid, matches app accent) -> amber/red (high)
  function colorForValue(t) {
    t = Math.max(0, Math.min(1, t));
    if (t < 0.5) {
      const k = t * 2;
      const r = Math.round(59 + (68 - 59) * k);
      const g = Math.round(90 + (170 - 90) * k);
      const b = Math.round(160 + (153 - 160) * k);
      return `rgb(${r},${g},${b})`;
    } else {
      const k = (t - 0.5) * 2;
      const r = Math.round(68 + (248 - 68) * k);
      const g = Math.round(170 + (113 - 170) * k);
      const b = Math.round(153 + (113 - 153) * k);
      return `rgb(${r},${g},${b})`;
    }
  }

  $: activeZoneName = (() => {
    if (selectedLayer == null) return null;
    const z = zones.find(z => selectedLayer >= z.start && selectedLayer < z.end);
    return z ? z.name : null;
  })();
</script>

<div class="topo-minimap">
  <div class="topo-header">
    <span class="topo-title">Topographic Map</span>
    <span class="topo-hint">zone field</span>
  </div>
  <svg viewBox="0 0 {SIZE} {SIZE}" class="topo-svg">
    <defs>
      <clipPath id="topo-disc">
        <circle cx={CENTER} cy={CENTER} r={RADIUS} />
      </clipPath>
    </defs>

    <!-- Interpolated field -->
    <g clip-path="url(#topo-disc)">
      {#each field as cell}
        <rect
          x={cell.x - cell.size / 2}
          y={cell.y - cell.size / 2}
          width={cell.size + 0.5}
          height={cell.size + 0.5}
          fill={colorForValue(cell.val)}
          opacity="0.92"
        />
      {/each}
    </g>

    <!-- Outer ring (scalp outline analog) -->
    <circle cx={CENTER} cy={CENTER} r={RADIUS} fill="none" stroke="var(--border-secondary, #333)" stroke-width="1.5" />

    <!-- Zone site markers -->
    {#each sitePositions as site, i}
      <g>
        <circle
          cx={site.x}
          cy={site.y}
          r={activeZoneName === site.name ? 6 : 4}
          fill={ZONE_COLORS[site.name]}
          stroke="#08080c"
          stroke-width="1.5"
        />
        <text
          x={site.x + Math.cos(site.angle) * 14}
          y={site.y + Math.sin(site.angle) * 14 + 3}
          text-anchor="middle"
          class="topo-label"
          fill={ZONE_COLORS[site.name]}
        >{site.name}</text>
      </g>
    {/each}
  </svg>
</div>

<style>
  .topo-minimap {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 8px;
    margin-bottom: 10px;
    flex-shrink: 0;
  }

  .topo-header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 4px;
  }

  .topo-title {
    font-size: 10px;
    font-weight: 700;
    color: var(--text-secondary, #ccc);
    text-transform: uppercase;
    letter-spacing: 0.4px;
  }

  .topo-hint {
    font-size: 9px;
    color: var(--text-disabled, #666);
  }

  .topo-svg {
    width: 100%;
    height: auto;
    display: block;
  }

  .topo-label {
    font-size: 8px;
    font-weight: 700;
    font-family: monospace;
  }
</style>
