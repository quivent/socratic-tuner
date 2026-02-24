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
  } from '../../lib/api.js';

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

  // Click selection state
  let selectedMind = null;
  let selectedDimension = null;
  let showCoreDetail = false;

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

  // Selected mind: dimensions it activates (top N with values)
  $: selectedMindTopDims = selectedMind ? getMindTopDimensions(selectedMind, 8) : [];

  // Selected dimension: minds that strongly activate it
  $: selectedDimContributors = selectedDimension !== null ? (() => {
    const dimIdx = selectedDimension.idx;
    return contributingMinds
      .map(mind => {
        const val = Math.abs((mind.embedding || [])[dimIdx] || 0);
        return { mind, val };
      })
      .filter(m => m.val > 0.05)
      .sort((a, b) => b.val - a.val);
  })() : [];

  // Category strength breakdown for core detail
  $: categoryBreakdown = DIMENSION_CATEGORIES.map(cat => {
    const slice = steeringValues.slice(cat.range[0], cat.range[1]);
    const strength = slice.length > 0 ? slice.reduce((s, v) => s + Math.abs(v), 0) / slice.length : 0;
    return { ...cat, strength };
  }).sort((a, b) => b.strength - a.strength);

  // Top emerging specialties (dimensions with highest activation)
  $: topSpecialties = steeringValues
    .map((v, i) => ({ idx: i, val: Math.abs(v), dim: geniusDimensions[i] }))
    .filter(d => d.dim)
    .sort((a, b) => b.val - a.val)
    .slice(0, 5);

  // ============================================
  // EMERGENCE SIGNALS
  // ============================================

  // Surprise detection: dimensions whose activation exceeds mean + 1.5 * stddev
  $: surprisingDimensions = (() => {
    if (steeringValues.length === 0) return [];
    const absValues = steeringValues.map(v => Math.abs(v));
    const mean = absValues.reduce((s, v) => s + v, 0) / absValues.length;
    const variance = absValues.reduce((s, v) => s + (v - mean) ** 2, 0) / absValues.length;
    const stddev = Math.sqrt(variance);
    const threshold = mean + 1.5 * stddev;

    return absValues
      .map((v, i) => ({ idx: i, value: v }))
      .filter(d => d.value > threshold);
  })();

  // Top 3 surprising dimensions by activation
  $: topSurprising = surprisingDimensions
    .slice()
    .sort((a, b) => b.value - a.value)
    .slice(0, 3)
    .map(d => ({
      ...d,
      name: geniusDimensions[d.idx]?.name?.replace(/_/g, ' ') || `Dim ${d.idx}`,
      category: getDimCategory(d.idx)
    }));

  // Set of surprising indices for fast lookup in SVG rendering
  $: surprisingSet = new Set(surprisingDimensions.map(d => d.idx));

  // Cross-talk scoring: correlation between active dimensions in different categories
  $: crossTalkScore = (() => {
    if (steeringValues.length === 0) return 0;
    const activationThreshold = 0.1;
    const activeDims = steeringValues
      .map((v, i) => ({ idx: i, value: Math.abs(v), cat: getDimCategory(i).id }))
      .filter(d => d.value > activationThreshold);

    if (activeDims.length < 2) return 0;

    let crossSum = 0;
    let pairCount = 0;
    for (let i = 0; i < activeDims.length; i++) {
      for (let j = i + 1; j < activeDims.length; j++) {
        if (activeDims[i].cat !== activeDims[j].cat) {
          crossSum += activeDims[i].value * activeDims[j].value;
          pairCount++;
        }
      }
    }

    if (pairCount === 0) return 0;
    return Math.min(1, crossSum / pairCount);
  })();

  // Cross-talk qualitative label
  $: crossTalkLabel = crossTalkScore < 0.2 ? 'low'
    : crossTalkScore <= 0.5 ? 'moderate'
    : 'high emergence potential';

  // Cross-talk arc pairs: surprising dimensions in different categories (for SVG arcs)
  $: crossTalkArcs = (() => {
    if (surprisingDimensions.length < 2) return [];
    const arcs = [];
    for (let i = 0; i < surprisingDimensions.length; i++) {
      for (let j = i + 1; j < surprisingDimensions.length; j++) {
        const a = surprisingDimensions[i];
        const b = surprisingDimensions[j];
        if (getDimCategory(a.idx).id !== getDimCategory(b.idx).id) {
          arcs.push({ from: a.idx, to: b.idx, strength: a.value * b.value });
        }
      }
    }
    return arcs.sort((a, b) => b.strength - a.strength).slice(0, 8);
  })();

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

  // ============================================
  // CLICK INTERACTIONS
  // ============================================

  function handleMindClick(mind) {
    if (selectedMind?.slug === mind.slug) {
      selectedMind = null; // deselect
    } else {
      selectedMind = mind;
      selectedDimension = null; // clear other selection
      showCoreDetail = false;
    }
  }

  function handleDimensionClick(dim, idx) {
    if (selectedDimension?.idx === idx) {
      selectedDimension = null; // deselect
    } else {
      selectedDimension = { ...dim, idx, value: getSteeringValue(idx) };
      selectedMind = null; // clear other selection
      showCoreDetail = false;
    }
  }

  function handleCoreClick() {
    showCoreDetail = !showCoreDetail;
    if (showCoreDetail) {
      selectedMind = null;
      selectedDimension = null;
    }
  }

  function handleBackgroundClick(e) {
    // Only deselect if clicking directly on the SVG background
    if (e.target.tagName === 'svg') {
      selectedMind = null;
      selectedDimension = null;
      showCoreDetail = false;
    }
  }

  // Check if a dimension index is activated by the selected mind
  function isDimActivatedBySelectedMind(idx) {
    if (!selectedMind) return false;
    return selectedMindTopDims.some(d => d.idx === idx);
  }

  // Check if a mind strongly activates the selected dimension
  function isMindActivatingSelectedDim(mind) {
    if (!selectedDimension) return false;
    const val = Math.abs((mind.embedding || [])[selectedDimension.idx] || 0);
    return val > 0.05;
  }

  // ============================================
  // EXPORT SNAPSHOT
  // ============================================

  let exportStatus = null; // null | 'saving' | 'success' | 'error'
  let exportStatusTimeout;

  function setExportStatus(status) {
    exportStatus = status;
    clearTimeout(exportStatusTimeout);
    if (status === 'success' || status === 'error') {
      exportStatusTimeout = setTimeout(() => { exportStatus = null; }, 3000);
    }
  }

  function buildSnapshot() {
    const categoryBreakdown = DIMENSION_CATEGORIES.map(cat => {
      const slice = steeringValues.slice(cat.range[0], cat.range[1]);
      const strength = slice.length > 0
        ? slice.reduce((s, v) => s + Math.abs(v), 0) / slice.length
        : 0;
      return { id: cat.id, name: cat.name, strength };
    });

    const dimensionData = geniusDimensions.map((dim, idx) => ({
      index: idx,
      name: dim.name || `dim_${idx}`,
      activation: getSteeringValue(idx),
      category: getDimCategory(idx).id
    }));

    return {
      timestamp: new Date().toISOString(),
      emergent_identity: {
        concept_count: modelStats?.concept_count || 0,
        dimension_count: modelStats?.dimension_count || 0,
        turn_count: modelStats?.turn_count || 0,
        learning_rate: modelStats?.learning_rate || 0
      },
      steering_vector: steeringValues,
      dominant_category: dominantCategory
        ? { name: dominantCategory.name, strength: dominantCategory.strength }
        : null,
      category_breakdown: categoryBreakdown,
      training_status: {
        da_threshold: trainingStatus?.training?.da_threshold || 0,
        candidate_count: trainingStatus?.training?.candidate_count || 0,
        batches_trained: trainingStatus?.training_stats?.batches_trained || 0
      },
      contributing_minds: contributingMinds.map(m => m.name),
      dimensions: dimensionData
    };
  }

  async function exportSnapshot() {
    setExportStatus('saving');

    try {
      const snapshot = buildSnapshot();
      const json = JSON.stringify(snapshot, null, 2);
      const dateStr = new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19);
      const filename = `observatory-snapshot-${dateStr}.json`;

      // Try Tauri dialog + fs plugins if available (requires @tauri-apps/plugin-dialog
      // and @tauri-apps/plugin-fs to be installed as npm + Cargo dependencies)
      let saved = false;
      try {
        const { save } = await import('@tauri-apps/plugin-dialog');
        const { writeTextFile } = await import('@tauri-apps/plugin-fs');

        const filePath = await save({
          defaultPath: filename,
          filters: [{ name: 'JSON', extensions: ['json'] }]
        });

        if (filePath) {
          await writeTextFile(filePath, json);
          saved = true;
        } else {
          // User cancelled the dialog
          setExportStatus(null);
          return;
        }
      } catch (_tauriErr) {
        // Tauri dialog/fs plugins not installed -- fall back to browser download
        const blob = new Blob([json], { type: 'application/json' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = filename;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
        saved = true;
      }

      if (saved) {
        setExportStatus('success');
      }
    } catch (e) {
      console.error('Export snapshot failed:', e);
      setExportStatus('error');
    }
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
      <!-- svelte-ignore a11y-click-events-have-key-events -->
      <svg viewBox="0 0 800 800" class="observatory-svg" on:click={handleBackgroundClick}>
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
            {@const isSelected = selectedDimension?.idx === idx}
            {@const isActivatedByMind = isDimActivatedBySelectedMind(idx)}
            {@const isHighlighted = isSelected || isActivatedByMind}
            <g
              class="dimension-indicator"
              class:dim-selected={isSelected}
              class:dim-highlighted={isActivatedByMind}
              transform="translate({pos.x}, {pos.y})"
              on:mouseenter={() => handleDimensionHover(dim, idx)}
              on:mouseleave={handleDimensionLeave}
              on:click|stopPropagation={() => handleDimensionClick(dim, idx)}
              role="button"
              tabindex="0"
            >
              <!-- Selection / mind-activation glow -->
              {#if isHighlighted}
                <circle
                  r={14}
                  fill={cat.color}
                  opacity="0.5"
                  filter="url(#glow)"
                />
              {/if}

              <!-- Activation glow -->
              {#if value > 0.1}
                <circle
                  r={8 + value * 12}
                  fill={cat.color}
                  opacity={isHighlighted ? 0.6 + value * 0.3 : 0.3 + value * 0.4}
                  filter="url(#softGlow)"
                />
              {/if}

              <!-- Core dot -->
              <circle
                class:surprise-pulse={surprisingSet.has(idx)}
                r={isSelected ? 7 : isHovered || isActivatedByMind ? 6 : 4}
                fill={isHighlighted || value > 0.1 ? cat.color : '#333'}
                stroke={isSelected ? '#fff' : isHovered ? '#fff' : isActivatedByMind ? cat.color : 'none'}
                stroke-width={isSelected ? 2.5 : 2}
              />

              <!-- Surprise spark indicator -->
              {#if surprisingSet.has(idx)}
                <polygon
                  points="0,-10 2,-4 8,-4 3,0 5,6 0,3 -5,6 -3,0 -8,-4 -2,-4"
                  fill={cat.color}
                  opacity="0.9"
                  filter="url(#softGlow)"
                  class="surprise-spark"
                  transform="translate(0, -14)"
                />
              {/if}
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
            {@const isSelected = selectedMind?.slug === mind.slug}
            {@const activatesDim = isMindActivatingSelectedDim(mind)}
            {@const isEmphasized = isHovered || isSelected || activatesDim}
            <!-- Lines from mind to its activated dimensions -->
            {#each topDims as dim}
              {@const dimPos = getDimensionPosition(dim.idx, 64, 360, 400, 400)}
              <line
                x1={mindPos.x} y1={mindPos.y}
                x2={dimPos.x} y2={dimPos.y}
                stroke={getDimCategory(dim.idx).color}
                stroke-width={isSelected ? 2.5 : isEmphasized ? 1.5 : 0.5}
                opacity={isSelected ? 0.8 : isEmphasized ? 0.6 : 0.1 + dim.val * 0.15}
                stroke-dasharray={isEmphasized ? 'none' : '2 4'}
              />
            {/each}
            <!-- Line from mind to core -->
            <line
              x1={mindPos.x} y1={mindPos.y}
              x2="400" y2="400"
              stroke={cat?.color || '#4a9'}
              stroke-width={isSelected ? 2 : isEmphasized ? 1.2 : 0.3}
              opacity={isSelected ? 0.6 : isEmphasized ? 0.4 : 0.06}
            />
          {/each}
        </g>

        <!-- CROSS-TALK ARCS: connections between surprising dimensions in different categories -->
        <g class="cross-talk-zone">
          {#each crossTalkArcs as arc}
            {@const fromPos = getDimensionPosition(arc.from, 64, 360, 400, 400)}
            {@const toPos = getDimensionPosition(arc.to, 64, 360, 400, 400)}
            {@const fromCat = getDimCategory(arc.from)}
            {@const toCat = getDimCategory(arc.to)}
            {@const midX = (fromPos.x + toPos.x) / 2 + (400 - (fromPos.x + toPos.x) / 2) * 0.3}
            {@const midY = (fromPos.y + toPos.y) / 2 + (400 - (fromPos.y + toPos.y) / 2) * 0.3}
            <path
              d="M {fromPos.x} {fromPos.y} Q {midX} {midY} {toPos.x} {toPos.y}"
              fill="none"
              stroke={fromCat.color}
              stroke-width={1 + arc.strength * 2}
              opacity={0.15 + arc.strength * 0.25}
              stroke-dasharray="4 6"
              class="cross-talk-arc"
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
            {@const isSelected = selectedMind?.slug === mind.slug}
            {@const activatesDim = isMindActivatingSelectedDim(mind)}
            {@const breathe = Math.sin(pulsePhase + idx * 0.4) * 2}
            {@const mindColor = cat?.color || '#4a9'}
            <g
              class="mind-node"
              class:mind-selected={isSelected}
              class:mind-highlighted={activatesDim}
              transform="translate({pos.x}, {pos.y})"
              on:mouseenter={() => handleMindHover(mind)}
              on:mouseleave={handleMindLeave}
              on:click|stopPropagation={() => handleMindClick(mind)}
              role="button"
              tabindex="0"
            >
              <!-- Selection ring -->
              {#if isSelected}
                <circle r="32" fill={mindColor} opacity="0.15" filter="url(#glow)"/>
                <circle r="26" fill="none" stroke={mindColor} stroke-width="1.5" opacity="0.6" stroke-dasharray="3 3"/>
              {:else if activatesDim}
                <circle r="28" fill={mindColor} opacity="0.2" filter="url(#glow)"/>
              {:else if isHovered}
                <circle r="28" fill={mindColor} opacity="0.2" filter="url(#glow)"/>
              {/if}

              <!-- Breathing aura -->
              <circle
                r={16 + breathe}
                fill={mindColor}
                opacity={isSelected ? 0.12 : 0.05 + Math.sin(pulsePhase + idx) * 0.03}
              />

              <!-- Mind circle -->
              <circle
                r={isSelected ? 20 : isHovered || activatesDim ? 18 : 14}
                fill="#12121a"
                stroke={mindColor}
                stroke-width={isSelected ? 3 : 2}
              />

              <!-- Initials -->
              <text
                class="mind-initials"
                fill={mindColor}
                text-anchor="middle"
                dominant-baseline="middle"
                font-size={isSelected ? 12 : 10}
              >
                {mind.name.split(' ').map(w => w[0]).join('').slice(0, 2)}
              </text>
            </g>
          {/each}
        </g>

        <!-- CORE ZONE: The 65th Mind -->
        <g class="core-zone" class:core-active={showCoreDetail}
           on:click|stopPropagation={handleCoreClick}
           role="button"
           tabindex="0"
           style="cursor: pointer"
        >
          <!-- Outer pulse ring -->
          <circle
            cx="400" cy="400"
            r={100 + Math.sin(pulsePhase) * 10}
            fill="none"
            stroke={coreColor}
            stroke-width={showCoreDetail ? 2 : 1}
            opacity={showCoreDetail ? 0.7 : 0.3 + Math.sin(pulsePhase) * 0.2}
          />

          <!-- Selected ring -->
          {#if showCoreDetail}
            <circle
              cx="400" cy="400"
              r={115 + Math.sin(pulsePhase * 0.5) * 5}
              fill="none"
              stroke={coreColor}
              stroke-width="1"
              opacity="0.4"
              stroke-dasharray="6 4"
            />
          {/if}

          <!-- Middle ring (dimension activation) -->
          <circle
            cx="400" cy="400"
            r={70 + dimensionActivation * 20}
            fill="none"
            stroke={coreColor}
            stroke-width={2 + dimensionActivation * 3}
            opacity={showCoreDetail ? 0.8 : 0.5}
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

          <!-- Hit target (invisible large circle for easier clicking) -->
          <circle
            cx="400" cy="400"
            r={100}
            fill="transparent"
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

      {#if hoveredMind && !selectedMind}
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

      <!-- SELECTED MIND DETAIL PANEL -->
      {#if selectedMind}
        {@const mindCat = categories.find(c => c.id === categoryAssignments[selectedMind.slug])}
        {@const mindColor = mindCat?.color || '#4a9'}
        <div class="detail-panel mind-detail" style="border-color: {mindColor}">
          <div class="detail-header" style="color: {mindColor}">
            <span class="detail-title">{selectedMind.name}</span>
            <button class="detail-close" on:click={() => selectedMind = null}>x</button>
          </div>
          {#if selectedMind.era}
            <div class="detail-meta">{selectedMind.era}</div>
          {/if}
          {#if selectedMind.domain?.length}
            <div class="detail-domains">
              {#each selectedMind.domain as d}
                <span class="domain-tag" style="border-color: {mindColor}">{d}</span>
              {/each}
            </div>
          {/if}
          {#if selectedMindTopDims.length > 0}
            <div class="detail-section">
              <div class="detail-section-title">Top Activated Dimensions</div>
              {#each selectedMindTopDims as dim}
                {@const dimCat = getDimCategory(dim.idx)}
                {@const dimInfo = geniusDimensions[dim.idx]}
                <div class="detail-dim-row">
                  <span class="detail-dim-dot" style="background: {dimCat.color}"></span>
                  <span class="detail-dim-name">{dimInfo?.name?.replace(/_/g, ' ') || `Dim ${dim.idx}`}</span>
                  <span class="detail-dim-val" style="color: {dimCat.color}">{(dim.val * 100).toFixed(0)}%</span>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      <!-- SELECTED DIMENSION DETAIL PANEL -->
      {#if selectedDimension}
        {@const dimCat = getDimCategory(selectedDimension.idx)}
        <div class="detail-panel dimension-detail" style="border-color: {dimCat.color}">
          <div class="detail-header" style="color: {dimCat.color}">
            <span class="detail-title">{selectedDimension.name?.replace(/_/g, ' ') || `Dimension ${selectedDimension.idx}`}</span>
            <button class="detail-close" on:click={() => selectedDimension = null}>x</button>
          </div>
          <div class="detail-meta">
            Category: {dimCat.name} &middot; Index: {selectedDimension.idx}
          </div>
          <div class="detail-activation">
            <span class="detail-activation-label">Activation</span>
            <div class="detail-activation-bar">
              <div class="detail-activation-fill" style="width: {selectedDimension.value * 100}%; background: {dimCat.color}"></div>
            </div>
            <span class="detail-activation-val" style="color: {dimCat.color}">{(selectedDimension.value * 100).toFixed(0)}%</span>
          </div>
          {#if selectedDimension.description}
            <div class="detail-desc">{selectedDimension.description}</div>
          {/if}
          {#if selectedDimContributors.length > 0}
            <div class="detail-section">
              <div class="detail-section-title">Contributing Minds</div>
              {#each selectedDimContributors as contributor}
                {@const cCat = categories.find(c => c.id === categoryAssignments[contributor.mind.slug])}
                <div class="detail-mind-row">
                  <span class="detail-mind-dot" style="background: {cCat?.color || '#4a9'}"></span>
                  <span class="detail-mind-name">{contributor.mind.name}</span>
                  <span class="detail-mind-val" style="color: {cCat?.color || '#4a9'}">{(contributor.val * 100).toFixed(0)}%</span>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}

      <!-- CORE DETAIL OVERLAY -->
      {#if showCoreDetail}
        <div class="detail-panel core-detail" style="border-color: {coreColor}">
          <div class="detail-header" style="color: {coreColor}">
            <span class="detail-title">65th Mind</span>
            <button class="detail-close" on:click={() => showCoreDetail = false}>x</button>
          </div>
          <div class="core-stats-grid">
            <div class="core-stat">
              <span class="core-stat-val" style="color: {coreColor}">{modelStats?.concept_count || 0}</span>
              <span class="core-stat-label">Concepts</span>
            </div>
            <div class="core-stat">
              <span class="core-stat-val" style="color: {coreColor}">{modelStats?.dimension_count || 0}</span>
              <span class="core-stat-label">Dimensions</span>
            </div>
            <div class="core-stat">
              <span class="core-stat-val" style="color: {coreColor}">{modelStats?.turn_count || 0}</span>
              <span class="core-stat-label">Training Turns</span>
            </div>
          </div>
          {#if dominantCategory}
            <div class="detail-section">
              <div class="detail-section-title">Dominant Category</div>
              <div class="core-dominant" style="color: {dominantCategory.color}">
                {dominantCategory.name}
                <span class="core-dominant-strength">{(dominantCategory.strength * 100).toFixed(0)}%</span>
              </div>
            </div>
          {/if}
          <div class="detail-section">
            <div class="detail-section-title">Category Strength</div>
            {#each categoryBreakdown as cat}
              <div class="core-cat-row">
                <span class="core-cat-name" style="color: {cat.color}">{cat.name}</span>
                <div class="core-cat-bar-track">
                  <div class="core-cat-bar-fill" style="width: {cat.strength * 100}%; background: {cat.color}"></div>
                </div>
                <span class="core-cat-val">{(cat.strength * 100).toFixed(0)}%</span>
              </div>
            {/each}
          </div>
          {#if topSpecialties.length > 0}
            <div class="detail-section">
              <div class="detail-section-title">Top Emerging Specialties</div>
              {#each topSpecialties as spec}
                {@const specCat = getDimCategory(spec.idx)}
                <div class="detail-dim-row">
                  <span class="detail-dim-dot" style="background: {specCat.color}"></span>
                  <span class="detail-dim-name">{spec.dim?.name?.replace(/_/g, ' ') || `Dim ${spec.idx}`}</span>
                  <span class="detail-dim-val" style="color: {specCat.color}">{(spec.val * 100).toFixed(0)}%</span>
                </div>
              {/each}
            </div>
          {/if}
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

      <!-- Export Snapshot -->
      <div class="export-section">
        <button
          class="export-btn"
          on:click={exportSnapshot}
          disabled={exportStatus === 'saving'}
        >
          {#if exportStatus === 'saving'}
            Exporting...
          {:else if exportStatus === 'success'}
            Snapshot Saved
          {:else if exportStatus === 'error'}
            Export Failed
          {:else}
            Export Snapshot
          {/if}
        </button>
        {#if exportStatus === 'success'}
          <span class="export-feedback success">JSON saved</span>
        {:else if exportStatus === 'error'}
          <span class="export-feedback error">Could not save snapshot</span>
        {/if}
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

  /* Export Snapshot */
  .export-section {
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 8px;
  }

  .export-btn {
    padding: 10px 16px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    color: #aaa;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s ease;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .export-btn:hover:not(:disabled) {
    background: #222230;
    border-color: #4a9;
    color: #4a9;
  }

  .export-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .export-feedback {
    font-size: 11px;
    text-align: center;
  }

  .export-feedback.success {
    color: #4a9;
  }

  .export-feedback.error {
    color: #f66;
  }

  /* Surprise pulse animation */
  .surprise-pulse {
    animation: surprisePulse 1.2s ease-in-out infinite;
  }

  @keyframes surprisePulse {
    0%, 100% { r: 4; opacity: 1; }
    50% { r: 7; opacity: 0.7; }
  }

  .surprise-spark {
    animation: sparkFlicker 0.8s ease-in-out infinite alternate;
    pointer-events: none;
  }

  @keyframes sparkFlicker {
    0% { opacity: 0.6; transform: translate(0, -14) scale(0.8); }
    100% { opacity: 1; transform: translate(0, -14) scale(1.1); }
  }

  /* Cross-talk arcs */
  .cross-talk-zone {
    pointer-events: none;
  }

  .cross-talk-arc {
    animation: arcPulse 3s ease-in-out infinite;
  }

  @keyframes arcPulse {
    0%, 100% { opacity: 0.15; }
    50% { opacity: 0.35; }
  }

  /* Emergence Signals metrics */
  .emergence-signals {
    border-top: 1px solid #2a1a3a;
    padding-top: 16px;
  }

  .emergence-signals h3 {
    color: #C678DD;
  }

  .flash-icon {
    font-size: 12px;
    margin-right: 2px;
  }

  .cross-talk-value {
    display: flex;
    align-items: baseline;
    gap: 4px;
  }

  .cross-talk-label {
    font-size: 10px;
    font-weight: 400;
    opacity: 0.7;
  }

  .surprising-list {
    margin-top: 8px;
    padding: 8px 0;
  }

  .surprising-list-header {
    font-size: 10px;
    color: #666;
    margin-bottom: 6px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .surprising-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 0;
    font-size: 11px;
    color: #aaa;
  }

  .surprising-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .surprising-name {
    flex: 1;
    text-transform: capitalize;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .surprising-val {
    font-family: monospace;
    font-size: 10px;
    color: #f0c674;
    flex-shrink: 0;
  }

  /* Detail Panels (click selection) */
  .detail-panel {
    position: absolute;
    bottom: 20px;
    left: 20px;
    padding: 16px;
    background: rgba(12, 12, 18, 0.96);
    border: 1px solid #2a2a34;
    border-radius: 10px;
    z-index: 200;
    max-width: 300px;
    min-width: 220px;
    backdrop-filter: blur(8px);
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
  }

  .detail-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  .detail-title {
    font-size: 16px;
    font-weight: 700;
    text-transform: capitalize;
  }

  .detail-close {
    width: 22px;
    height: 22px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    cursor: pointer;
    font-size: 12px;
    line-height: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.15s;
  }

  .detail-close:hover {
    background: #2a2a34;
    color: #fff;
  }

  .detail-meta {
    font-size: 11px;
    color: #666;
    margin-bottom: 10px;
  }

  .detail-domains {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 12px;
  }

  .detail-section {
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid #1a1a24;
  }

  .detail-section-title {
    font-size: 9px;
    color: #555;
    text-transform: uppercase;
    letter-spacing: 1px;
    margin-bottom: 8px;
  }

  .detail-dim-row,
  .detail-mind-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    font-size: 11px;
  }

  .detail-dim-dot,
  .detail-mind-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .detail-dim-name,
  .detail-mind-name {
    flex: 1;
    color: #aaa;
    text-transform: capitalize;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .detail-dim-val,
  .detail-mind-val {
    font-family: monospace;
    font-size: 10px;
    flex-shrink: 0;
  }

  /* Dimension detail: activation bar */
  .detail-activation {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }

  .detail-activation-label {
    font-size: 10px;
    color: #666;
    flex-shrink: 0;
  }

  .detail-activation-bar {
    flex: 1;
    height: 6px;
    background: #1a1a24;
    border-radius: 3px;
    overflow: hidden;
  }

  .detail-activation-fill {
    height: 100%;
    border-radius: 3px;
    transition: width 0.3s ease;
  }

  .detail-activation-val {
    font-family: monospace;
    font-size: 11px;
    font-weight: 600;
    flex-shrink: 0;
  }

  .detail-desc {
    font-size: 11px;
    color: #777;
    line-height: 1.4;
    margin-bottom: 4px;
  }

  /* Core detail panel */
  .core-stats-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
    margin-bottom: 12px;
  }

  .core-stat {
    text-align: center;
    padding: 8px 4px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
  }

  .core-stat-val {
    display: block;
    font-size: 18px;
    font-weight: 700;
    font-family: monospace;
  }

  .core-stat-label {
    display: block;
    font-size: 9px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-top: 2px;
  }

  .core-dominant {
    font-size: 14px;
    font-weight: 600;
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .core-dominant-strength {
    font-size: 11px;
    font-weight: 400;
    opacity: 0.7;
  }

  .core-cat-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 0;
  }

  .core-cat-name {
    font-size: 10px;
    font-weight: 500;
    width: 60px;
    flex-shrink: 0;
  }

  .core-cat-bar-track {
    flex: 1;
    height: 5px;
    background: #1a1a24;
    border-radius: 3px;
    overflow: hidden;
  }

  .core-cat-bar-fill {
    height: 100%;
    border-radius: 3px;
    transition: width 0.3s ease;
  }

  .core-cat-val {
    font-family: monospace;
    font-size: 10px;
    color: #888;
    width: 30px;
    text-align: right;
    flex-shrink: 0;
  }

  /* Selected state classes for SVG elements */
  .dim-selected,
  .dim-highlighted {
    transition: transform 0.15s;
  }

  .dim-selected {
    transform: scale(1.8);
  }

  .dim-highlighted {
    transform: scale(1.4);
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

    .detail-panel {
      bottom: 10px;
      left: 10px;
      max-width: 260px;
    }
  }
</style>
