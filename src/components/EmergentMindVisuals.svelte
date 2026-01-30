<script>
  /**
   * EMERGENCE OBSERVATORY
   *
   * A living visualization of the 65th Mind's formation.
   * Designed by Alan Kay & Buckminster Fuller.
   *
   * Not a filing cabinet - an instrument.
   * Shows the ACTUAL model state through three concentric zones:
   * - CORE: The 65th Mind's current state (breathing, pulsing)
   * - ORBIT: Minds that have influenced the emergence
   * - FIELD: 64 dimensions as a spectrum around the edge
   */

  import { onMount, onDestroy } from 'svelte';
  import {
    emergentStats,
    emergentListConcepts,
    emergentListDimensions,
    emergentGetSteeringVector,
    trainingLoopStatus,
    geniusGetDimensions,
    geniusGetMinds,
    geniusGetCategories
  } from '../lib/api.js';

  // ============================================
  // STATE
  // ============================================

  // Model state (the actual 65th mind)
  let modelStats = null;
  let concepts = [];
  let dimensions = [];
  let steeringVector = null;

  // Training state
  let trainingStatus = null;

  // Reference data (the 64 minds & dimensions)
  let geniusDimensions = [];
  let geniusMinds = [];
  let categories = [];
  let categoryAssignments = {};

  // UI state
  let loading = true;
  let error = null;
  let hoveredDimension = null;
  let hoveredMind = null;
  let selectedView = 'observatory'; // observatory | details

  // Animation
  let pulsePhase = 0;
  let orbitPhase = 0;
  let daPulseRadius = 0;
  let daPulseOpacity = 0;
  let animationFrame;
  let pollInterval;
  let lastDaStrength = 0;

  // ============================================
  // COMPUTED VALUES
  // ============================================

  // Dimension categories with colors
  const DIMENSION_CATEGORIES = [
    { id: 'cognitive', name: 'Cognitive', range: [0, 16], color: '#E06C75', hue: 0 },
    { id: 'domain', name: 'Domain', range: [16, 32], color: '#61AFEF', hue: 210 },
    { id: 'method', name: 'Method', range: [32, 48], color: '#98C379', hue: 100 },
    { id: 'impact', name: 'Impact', range: [48, 64], color: '#C678DD', hue: 280 }
  ];

  // Get category for dimension index
  function getDimCategory(idx) {
    for (const cat of DIMENSION_CATEGORIES) {
      if (idx >= cat.range[0] && idx < cat.range[1]) return cat;
    }
    return DIMENSION_CATEGORIES[0];
  }

  // Calculate dominant category from steering vector
  // Extract the raw values array from the SteeringVectorData object
  $: steeringValues = Array.isArray(steeringVector?.values) ? steeringVector.values
    : Array.isArray(steeringVector) ? steeringVector : [];

  $: dominantCategory = (() => {
    if (steeringValues.length === 0) return null;

    const categoryStrengths = DIMENSION_CATEGORIES.map(cat => {
      const slice = steeringValues.slice(cat.range[0], cat.range[1]);
      return {
        ...cat,
        strength: slice.reduce((sum, v) => sum + Math.abs(v), 0) / slice.length
      };
    });

    return categoryStrengths.sort((a, b) => b.strength - a.strength)[0];
  })();

  // Core color based on dominant category
  $: coreColor = dominantCategory?.color || '#4a9';
  $: coreHue = dominantCategory?.hue || 160;

  // Training progress (0-1)
  $: trainingProgress = modelStats ? Math.min(1, (modelStats.turn_count || 0) / 100) : 0;

  // Concept density (how "full" the mind is)
  $: conceptDensity = modelStats ? Math.min(1, (modelStats.concept_count || 0) / 50) : 0;

  // Dimension activation (how many dimensions are active)
  $: dimensionActivation = modelStats ? Math.min(1, (modelStats.dimension_count || 0) / 20) : 0;

  // DA signal strength (from training status)
  $: daStrength = trainingStatus?.emergent?.average_da || 0;

  // Minds that have contributed (mock for now - would come from discourse history)
  $: contributingMinds = geniusMinds.slice(0, Math.min(12, Math.floor(trainingProgress * 20)));

  // ============================================
  // LIFECYCLE
  // ============================================

  onMount(async () => {
    await loadAllData();
    startAnimation();
    pollInterval = setInterval(refreshData, 3000);
  });

  onDestroy(() => {
    if (animationFrame) cancelAnimationFrame(animationFrame);
    if (pollInterval) clearInterval(pollInterval);
  });

  async function loadAllData() {
    loading = true;
    error = null;

    try {
      const [stats, cons, dims, steering, training, gDims, gMinds, cats] = await Promise.all([
        emergentStats().catch(() => null),
        emergentListConcepts().catch(() => []),
        emergentListDimensions().catch(() => []),
        emergentGetSteeringVector().catch(() => null),
        trainingLoopStatus().catch(() => null),
        geniusGetDimensions().catch(() => []),
        geniusGetMinds().catch(() => []),
        geniusGetCategories().catch(() => ({ categories: [], assignments: {} }))
      ]);

      modelStats = stats;
      concepts = cons || [];
      dimensions = dims || [];
      steeringVector = steering;
      trainingStatus = training;
      geniusDimensions = gDims || [];
      geniusMinds = gMinds || [];
      categories = cats.categories || [];
      categoryAssignments = cats.assignments || {};

      loading = false;
    } catch (e) {
      error = String(e);
      loading = false;
    }
  }

  async function refreshData() {
    try {
      const [stats, steering, training] = await Promise.all([
        emergentStats().catch(() => modelStats),
        emergentGetSteeringVector().catch(() => steeringVector),
        trainingLoopStatus().catch(() => trainingStatus)
      ]);

      modelStats = stats;
      steeringVector = steering;
      trainingStatus = training;
    } catch (e) {
      console.error('Refresh failed:', e);
    }
  }

  function startAnimation() {
    function animate() {
      pulsePhase = (pulsePhase + 0.02) % (Math.PI * 2);
      orbitPhase = (orbitPhase + 0.003) % (Math.PI * 2);

      // DA pulse ripple decay
      if (daPulseRadius > 0) {
        daPulseRadius += 3;
        daPulseOpacity *= 0.96;
        if (daPulseOpacity < 0.01) {
          daPulseRadius = 0;
          daPulseOpacity = 0;
        }
      }

      // Trigger DA pulse when strength spikes
      const currentDa = daStrength;
      if (currentDa > 0.5 && currentDa > lastDaStrength + 0.1 && daPulseRadius === 0) {
        daPulseRadius = 30;
        daPulseOpacity = 0.6;
      }
      lastDaStrength = currentDa;

      animationFrame = requestAnimationFrame(animate);
    }
    animate();
  }

  // ============================================
  // GEOMETRY HELPERS
  // ============================================

  // Position on a circle (for dimensions and minds)
  function polarToCartesian(angle, radius, cx, cy) {
    const rad = (angle - 90) * Math.PI / 180;
    return {
      x: cx + radius * Math.cos(rad),
      y: cy + radius * Math.sin(rad)
    };
  }

  // Get dimension position (arranged in circle)
  function getDimensionPosition(idx, total, radius, cx, cy) {
    const angle = (idx / total) * 360;
    return polarToCartesian(angle, radius, cx, cy);
  }

  // Get steering value for dimension (normalized)
  function getSteeringValue(idx) {
    if (!steeringValues || idx >= steeringValues.length) return 0;
    return Math.abs(steeringValues[idx]);
  }

  // Get mind position in orbit (based on their primary dimension + drift)
  function getMindOrbitPosition(mind, idx, radius, cx, cy) {
    const embedding = mind.embedding || [];
    let maxIdx = 0;
    let maxVal = 0;
    embedding.forEach((v, i) => {
      if (Math.abs(v) > maxVal) {
        maxVal = Math.abs(v);
        maxIdx = i;
      }
    });

    const baseAngle = (maxIdx / 64) * 360;
    const offset = (idx % 5) * 15 - 30;
    // Gentle orbital drift
    const drift = Math.sin(orbitPhase + idx * 0.5) * 3;
    const radiusDrift = Math.sin(orbitPhase * 0.7 + idx * 0.3) * 8;
    return polarToCartesian(baseAngle + offset + drift, radius + radiusDrift, cx, cy);
  }

  // Get the dominant dimension index for a mind (for tension lines)
  function getMindDominantDimIndex(mind) {
    const embedding = mind.embedding || [];
    let maxIdx = 0;
    let maxVal = 0;
    embedding.forEach((v, i) => {
      if (Math.abs(v) > maxVal) {
        maxVal = Math.abs(v);
        maxIdx = i;
      }
    });
    return maxIdx;
  }

  // Get top N activated dimensions for a mind
  function getMindTopDimensions(mind, n = 3) {
    const embedding = mind.embedding || [];
    return embedding
      .map((v, i) => ({ idx: i, val: Math.abs(v) }))
      .sort((a, b) => b.val - a.val)
      .slice(0, n)
      .filter(d => d.val > 0.1);
  }

  // ============================================
  // INTERACTION
  // ============================================

  function handleDimensionHover(dim, idx) {
    hoveredDimension = { ...dim, idx, value: getSteeringValue(idx) };
  }

  function handleDimensionLeave() {
    hoveredDimension = null;
  }

  function handleMindHover(mind) {
    hoveredMind = mind;
  }

  function handleMindLeave() {
    hoveredMind = null;
  }
</script>

<div class="observatory">
  {#if loading}
    <div class="loading">
      <div class="loading-ring"></div>
      <p>Initializing Observatory...</p>
    </div>
  {:else if error}
    <div class="error">
      <p>Observatory Error: {error}</p>
      <button on:click={loadAllData}>Retry</button>
    </div>
  {:else}
    <!-- Main Visualization -->
    <div class="visualization">
      <svg viewBox="0 0 800 800" class="observatory-svg">
        <defs>
          <!-- Glow filters -->
          <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
            <feGaussianBlur stdDeviation="4" result="coloredBlur"/>
            <feMerge>
              <feMergeNode in="coloredBlur"/>
              <feMergeNode in="SourceGraphic"/>
            </feMerge>
          </filter>

          <filter id="softGlow" x="-50%" y="-50%" width="200%" height="200%">
            <feGaussianBlur stdDeviation="2" result="coloredBlur"/>
            <feMerge>
              <feMergeNode in="coloredBlur"/>
              <feMergeNode in="SourceGraphic"/>
            </feMerge>
          </filter>

          <!-- Radial gradient for core -->
          <radialGradient id="coreGradient" cx="50%" cy="50%" r="50%">
            <stop offset="0%" stop-color={coreColor} stop-opacity="0.8"/>
            <stop offset="50%" stop-color={coreColor} stop-opacity="0.4"/>
            <stop offset="100%" stop-color={coreColor} stop-opacity="0.1"/>
          </radialGradient>

          <!-- Category arc gradients -->
          {#each DIMENSION_CATEGORIES as cat, i}
            <linearGradient id="catGrad-{cat.id}" x1="0%" y1="0%" x2="100%" y2="0%">
              <stop offset="0%" stop-color={cat.color} stop-opacity="0.3"/>
              <stop offset="50%" stop-color={cat.color} stop-opacity="0.6"/>
              <stop offset="100%" stop-color={cat.color} stop-opacity="0.3"/>
            </linearGradient>
          {/each}
        </defs>

        <!-- FIELD ZONE: Dimensional Spectrum (outer ring) -->
        <g class="field-zone">
          <!-- Category sector backgrounds -->
          {#each DIMENSION_CATEGORIES as cat, catIdx}
            <path
              class="category-arc"
              d={(() => {
                const startAngle = (cat.range[0] / 64) * 360 - 90;
                const endAngle = (cat.range[1] / 64) * 360 - 90;
                const r1 = 340;
                const r2 = 380;
                const start1 = polarToCartesian(startAngle + 90, r1, 400, 400);
                const end1 = polarToCartesian(endAngle + 90, r1, 400, 400);
                const start2 = polarToCartesian(startAngle + 90, r2, 400, 400);
                const end2 = polarToCartesian(endAngle + 90, r2, 400, 400);
                return `M ${start1.x} ${start1.y} A ${r1} ${r1} 0 0 1 ${end1.x} ${end1.y} L ${end2.x} ${end2.y} A ${r2} ${r2} 0 0 0 ${start2.x} ${start2.y} Z`;
              })()}
              fill="url(#catGrad-{cat.id})"
              opacity="0.3"
            />
          {/each}

          <!-- Individual dimension indicators -->
          {#each geniusDimensions as dim, idx}
            {@const pos = getDimensionPosition(idx, 64, 360, 400, 400)}
            {@const value = getSteeringValue(idx)}
            {@const cat = getDimCategory(idx)}
            {@const isHovered = hoveredDimension?.idx === idx}
            <g
              class="dimension-indicator"
              transform="translate({pos.x}, {pos.y})"
              on:mouseenter={() => handleDimensionHover(dim, idx)}
              on:mouseleave={handleDimensionLeave}
              role="button"
              tabindex="0"
            >
              <!-- Activation glow -->
              {#if value > 0.1}
                <circle
                  r={8 + value * 12}
                  fill={cat.color}
                  opacity={0.3 + value * 0.4}
                  filter="url(#softGlow)"
                />
              {/if}

              <!-- Core dot -->
              <circle
                r={isHovered ? 6 : 4}
                fill={value > 0.1 ? cat.color : '#333'}
                stroke={isHovered ? '#fff' : 'none'}
                stroke-width="2"
              />
            </g>
          {/each}

          <!-- Category labels -->
          {#each DIMENSION_CATEGORIES as cat, i}
            {@const angle = ((cat.range[0] + cat.range[1]) / 2 / 64) * 360}
            {@const pos = polarToCartesian(angle, 395, 400, 400)}
            <text
              x={pos.x}
              y={pos.y}
              class="category-label"
              fill={cat.color}
              text-anchor="middle"
              dominant-baseline="middle"
              transform="rotate({angle > 90 && angle < 270 ? angle + 180 : angle}, {pos.x}, {pos.y})"
            >
              {cat.name}
            </text>
          {/each}
        </g>

        <!-- TENSION LINES: Mind-to-Dimension connections -->
        <g class="tension-zone">
          {#each contributingMinds as mind, idx}
            {@const mindPos = getMindOrbitPosition(mind, idx, 220 + (idx % 3) * 30, 400, 400)}
            {@const topDims = getMindTopDimensions(mind)}
            {@const cat = categories.find(c => c.id === categoryAssignments[mind.slug])}
            {@const isHovered = hoveredMind?.slug === mind.slug}
            <!-- Lines from mind to its activated dimensions -->
            {#each topDims as dim}
              {@const dimPos = getDimensionPosition(dim.idx, 64, 360, 400, 400)}
              <line
                x1={mindPos.x} y1={mindPos.y}
                x2={dimPos.x} y2={dimPos.y}
                stroke={getDimCategory(dim.idx).color}
                stroke-width={isHovered ? 1.5 : 0.5}
                opacity={isHovered ? 0.6 : 0.1 + dim.val * 0.15}
                stroke-dasharray={isHovered ? 'none' : '2 4'}
              />
            {/each}
            <!-- Line from mind to core -->
            <line
              x1={mindPos.x} y1={mindPos.y}
              x2="400" y2="400"
              stroke={cat?.color || '#4a9'}
              stroke-width={isHovered ? 1.2 : 0.3}
              opacity={isHovered ? 0.4 : 0.06}
            />
          {/each}
        </g>

        <!-- DA PULSE RIPPLE -->
        {#if daPulseRadius > 0}
          <circle
            cx="400" cy="400"
            r={daPulseRadius}
            fill="none"
            stroke={coreColor}
            stroke-width="2"
            opacity={daPulseOpacity}
            filter="url(#softGlow)"
          />
          <circle
            cx="400" cy="400"
            r={daPulseRadius * 0.7}
            fill="none"
            stroke={coreColor}
            stroke-width="1"
            opacity={daPulseOpacity * 0.5}
          />
        {/if}

        <!-- ORBIT ZONE: Contributing Minds -->
        <g class="orbit-zone">
          <!-- Orbit ring (breathing) -->
          <circle
            cx="400" cy="400"
            r={250 + Math.sin(orbitPhase * 2) * 3}
            fill="none"
            stroke="#1a1a24"
            stroke-width="1"
            stroke-dasharray="4 4"
            opacity={0.4 + Math.sin(orbitPhase) * 0.1}
          />
          <circle
            cx="400" cy="400"
            r={190 + Math.sin(orbitPhase * 1.5 + 1) * 2}
            fill="none"
            stroke="#1a1a24"
            stroke-width="0.5"
            stroke-dasharray="2 6"
            opacity="0.2"
          />

          <!-- Mind nodes -->
          {#each contributingMinds as mind, idx}
            {@const pos = getMindOrbitPosition(mind, idx, 220 + (idx % 3) * 30, 400, 400)}
            {@const cat = categories.find(c => c.id === categoryAssignments[mind.slug])}
            {@const isHovered = hoveredMind?.slug === mind.slug}
            {@const breathe = Math.sin(pulsePhase + idx * 0.4) * 2}
            <g
              class="mind-node"
              transform="translate({pos.x}, {pos.y})"
              on:mouseenter={() => handleMindHover(mind)}
              on:mouseleave={handleMindLeave}
              role="button"
              tabindex="0"
            >
              <!-- Glow on hover -->
              {#if isHovered}
                <circle r="28" fill={cat?.color || '#4a9'} opacity="0.2" filter="url(#glow)"/>
              {/if}

              <!-- Breathing aura -->
              <circle
                r={16 + breathe}
                fill={cat?.color || '#4a9'}
                opacity={0.05 + Math.sin(pulsePhase + idx) * 0.03}
              />

              <!-- Mind circle -->
              <circle
                r={isHovered ? 18 : 14}
                fill="#12121a"
                stroke={cat?.color || '#4a9'}
                stroke-width="2"
              />

              <!-- Initials -->
              <text
                class="mind-initials"
                fill={cat?.color || '#4a9'}
                text-anchor="middle"
                dominant-baseline="middle"
                font-size="10"
              >
                {mind.name.split(' ').map(w => w[0]).join('').slice(0, 2)}
              </text>
            </g>
          {/each}
        </g>

        <!-- CORE ZONE: The 65th Mind -->
        <g class="core-zone">
          <!-- Outer pulse ring -->
          <circle
            cx="400" cy="400"
            r={100 + Math.sin(pulsePhase) * 10}
            fill="none"
            stroke={coreColor}
            stroke-width="1"
            opacity={0.3 + Math.sin(pulsePhase) * 0.2}
          />

          <!-- Middle ring (dimension activation) -->
          <circle
            cx="400" cy="400"
            r={70 + dimensionActivation * 20}
            fill="none"
            stroke={coreColor}
            stroke-width={2 + dimensionActivation * 3}
            opacity="0.5"
          />

          <!-- Core gradient -->
          <circle
            cx="400" cy="400"
            r={50 + conceptDensity * 30}
            fill="url(#coreGradient)"
            filter="url(#glow)"
          />

          <!-- Inner core (training progress) -->
          <circle
            cx="400" cy="400"
            r={20 + trainingProgress * 25}
            fill={coreColor}
            opacity={0.6 + Math.sin(pulsePhase * 2) * 0.2}
          />

          <!-- Center symbol -->
          <text
            x="400" y="400"
            class="core-symbol"
            fill="#fff"
            text-anchor="middle"
            dominant-baseline="middle"
            font-size="24"
          >
            ◉
          </text>

          <!-- Label -->
          <text
            x="400" y="440"
            class="core-label"
            fill={coreColor}
            text-anchor="middle"
            font-size="11"
          >
            65th Mind
          </text>
        </g>
      </svg>

      <!-- Hover tooltip -->
      {#if hoveredDimension}
        <div class="tooltip dimension-tooltip">
          <div class="tooltip-header" style="color: {getDimCategory(hoveredDimension.idx).color}">
            {hoveredDimension.name?.replace(/_/g, ' ')}
          </div>
          <div class="tooltip-value">
            Activation: {(hoveredDimension.value * 100).toFixed(0)}%
          </div>
          <div class="tooltip-desc">
            {hoveredDimension.description || 'No description'}
          </div>
        </div>
      {/if}

      {#if hoveredMind}
        <div class="tooltip mind-tooltip">
          <div class="tooltip-header">{hoveredMind.name}</div>
          <div class="tooltip-meta">{hoveredMind.era}</div>
          <div class="tooltip-domains">
            {#each hoveredMind.domain || [] as d}
              <span class="domain-tag">{d}</span>
            {/each}
          </div>
        </div>
      {/if}
    </div>

    <!-- Metrics Panel -->
    <div class="metrics-panel">
      <h2>Observatory Readings</h2>

      <div class="metric-group">
        <h3>65th Mind State</h3>
        <div class="metric">
          <span class="metric-label">Concepts Emerged</span>
          <span class="metric-value" style="color: {coreColor}">{modelStats?.concept_count || 0}</span>
        </div>
        <div class="metric">
          <span class="metric-label">Active Dimensions</span>
          <span class="metric-value" style="color: {coreColor}">{modelStats?.dimension_count || 0}</span>
        </div>
        <div class="metric">
          <span class="metric-label">Training Turns</span>
          <span class="metric-value">{modelStats?.turn_count || 0}</span>
        </div>
        <div class="metric">
          <span class="metric-label">Learning Rate</span>
          <span class="metric-value">{(modelStats?.learning_rate || 0).toFixed(3)}</span>
        </div>
      </div>

      <div class="metric-group">
        <h3>Training Status</h3>
        <div class="metric">
          <span class="metric-label">Weight Floor</span>
          <span class="metric-value">{((trainingStatus?.training?.da_threshold || 0) * 100).toFixed(0)}%</span>
        </div>
        <div class="metric">
          <span class="metric-label">Candidates</span>
          <span class="metric-value">{trainingStatus?.training?.candidate_count || 0}</span>
        </div>
        <div class="metric">
          <span class="metric-label">Batches Trained</span>
          <span class="metric-value">{trainingStatus?.training_stats?.batches_trained || 0}</span>
        </div>
      </div>

      <div class="metric-group">
        <h3>Dominant Category</h3>
        {#if dominantCategory}
          <div class="dominant-category" style="border-color: {dominantCategory.color}">
            <span class="cat-name" style="color: {dominantCategory.color}">{dominantCategory.name}</span>
            <span class="cat-strength">{(dominantCategory.strength * 100).toFixed(0)}% strength</span>
          </div>
        {:else}
          <div class="no-category">No steering active</div>
        {/if}
      </div>

      <div class="metric-group">
        <h3>Category Breakdown</h3>
        <div class="category-bars">
          {#each DIMENSION_CATEGORIES as cat}
            {@const strength = steeringValues.length > 0 ?
              steeringValues.slice(cat.range[0], cat.range[1]).reduce((s, v) => s + Math.abs(v), 0) / 16 : 0}
            <div class="cat-bar">
              <span class="cat-bar-label" style="color: {cat.color}">{cat.name}</span>
              <div class="cat-bar-track">
                <div class="cat-bar-fill" style="width: {strength * 100}%; background: {cat.color}"></div>
              </div>
            </div>
          {/each}
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .observatory {
    display: flex;
    height: 100%;
    background: #08080c;
    overflow: hidden;
  }

  /* Loading & Error */
  .loading, .error {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    color: #666;
  }

  .loading-ring {
    width: 48px;
    height: 48px;
    border: 3px solid #1a1a24;
    border-top-color: #4a9;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin { to { transform: rotate(360deg); } }

  .error p { color: #f66; }
  .error button {
    padding: 8px 16px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    cursor: pointer;
  }

  /* Main Visualization */
  .visualization {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    min-width: 0;
  }

  .observatory-svg {
    width: 100%;
    height: 100%;
    max-width: 800px;
    max-height: 800px;
  }

  /* Dimension indicators */
  .dimension-indicator {
    cursor: pointer;
    transition: transform 0.15s;
  }

  .dimension-indicator:hover {
    transform: scale(1.5);
  }

  /* Category labels */
  .category-label {
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  /* Tension lines */
  .tension-zone line {
    transition: opacity 0.3s ease, stroke-width 0.2s ease;
    pointer-events: none;
  }

  /* Mind nodes */
  .mind-node {
    cursor: pointer;
    transition: transform 0.2s;
  }

  .mind-node:hover {
    transform: scale(1.2);
  }

  .mind-initials {
    font-weight: bold;
    pointer-events: none;
  }

  /* Core zone */
  .core-symbol {
    font-weight: bold;
    pointer-events: none;
  }

  .core-label {
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 1px;
    pointer-events: none;
  }

  /* Tooltips */
  .tooltip {
    position: absolute;
    top: 20px;
    left: 20px;
    padding: 12px 16px;
    background: rgba(18, 18, 26, 0.95);
    border: 1px solid #2a2a34;
    border-radius: 8px;
    pointer-events: none;
    z-index: 100;
    max-width: 250px;
  }

  .tooltip-header {
    font-size: 14px;
    font-weight: 600;
    margin-bottom: 4px;
    text-transform: capitalize;
  }

  .tooltip-value {
    font-size: 12px;
    color: #4a9;
    font-family: monospace;
    margin-bottom: 4px;
  }

  .tooltip-desc {
    font-size: 11px;
    color: #888;
    line-height: 1.4;
  }

  .tooltip-meta {
    font-size: 11px;
    color: #666;
    margin-bottom: 8px;
  }

  .tooltip-domains {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .domain-tag {
    font-size: 9px;
    padding: 2px 6px;
    background: #2a2a34;
    border-radius: 3px;
    color: #888;
  }

  /* Metrics Panel */
  .metrics-panel {
    width: 280px;
    padding: 20px;
    background: #0d0d12;
    border-left: 1px solid #1a1a24;
    overflow-y: auto;
    flex-shrink: 0;
  }

  .metrics-panel h2 {
    font-size: 14px;
    color: #fff;
    margin: 0 0 20px 0;
    padding-bottom: 12px;
    border-bottom: 1px solid #1a1a24;
  }

  .metric-group {
    margin-bottom: 24px;
  }

  .metric-group h3 {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 1px;
    margin: 0 0 12px 0;
  }

  .metric {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 0;
    border-bottom: 1px solid #1a1a24;
  }

  .metric-label {
    font-size: 12px;
    color: #888;
  }

  .metric-value {
    font-size: 14px;
    font-weight: 600;
    color: #fff;
    font-family: monospace;
  }

  /* Dominant category */
  .dominant-category {
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid;
    border-radius: 8px;
    text-align: center;
  }

  .cat-name {
    display: block;
    font-size: 16px;
    font-weight: 600;
    margin-bottom: 4px;
  }

  .cat-strength {
    font-size: 11px;
    color: #666;
  }

  .no-category {
    padding: 12px;
    text-align: center;
    color: #555;
    font-style: italic;
    font-size: 12px;
  }

  /* Category bars */
  .category-bars {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .cat-bar {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .cat-bar-label {
    font-size: 10px;
    font-weight: 500;
  }

  .cat-bar-track {
    height: 6px;
    background: #1a1a24;
    border-radius: 3px;
    overflow: hidden;
  }

  .cat-bar-fill {
    height: 100%;
    border-radius: 3px;
    transition: width 0.3s ease;
  }

  /* Responsive */
  @media (max-width: 900px) {
    .observatory {
      flex-direction: column;
    }

    .metrics-panel {
      width: 100%;
      border-left: none;
      border-top: 1px solid #1a1a24;
      max-height: 300px;
    }
  }
</style>
