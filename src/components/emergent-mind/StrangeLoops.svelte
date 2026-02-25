<script>
  /**
   * Strange Loops - Unified visualization of emergence
   *
   * A living canvas where:
   * - The 65th Mind pulses at the center
   * - 64 genius minds orbit around it with tension lines
   * - Dimensional river flows beneath with live activations
   * - Metrics panel shows frontier zones vs settled knowledge
   */

  import { onMount, onDestroy } from 'svelte';
  import {
    geniusGetEmergentState,
    geniusGetMinds,
    geniusGetDimensions,
    emergentStats,
    trainingLoopStatus,
    trainingLoopTrainLora
  } from '../../lib/api.js';

  // State from backend
  let emergentIdentity = {
    trainingProgress: 0.0,
    sessions: 0,
    specialties: [],
    novelDimensions: 0,
    activeDimensions: 0
  };

  let orbitingMinds = [];
  let geniusDimensions = [];
  let dimensions = [];
  let frontierZones = [];
  let settledKnowledge = [];
  let crossTalkScore = 0;
  let isLive = false;
  let loading = true;
  let error = null;

  // Training controls
  let trainingActive = false;
  let trainingStatusData = null;
  let modelStatsData = null;

  // Inspect mind
  let selectedMindSlug = '';

  // Animation state
  let animationFrame;
  let time = 0;

  // Polling
  let pollInterval;

  onMount(async () => {
    // Start animation loop
    const animate = () => {
      time += 0.016; // ~60fps
      animationFrame = requestAnimationFrame(animate);
    };
    animate();

    // Load real data from backend
    await loadEmergentState();

    // Start polling for live updates
    pollInterval = setInterval(pollIfActive, 4000);
  });

  onDestroy(() => {
    if (animationFrame) {
      cancelAnimationFrame(animationFrame);
    }
    if (pollInterval) {
      clearInterval(pollInterval);
    }
  });

  async function pollIfActive() {
    if (!trainingActive && !isLive) return;
    try {
      const [status, stats] = await Promise.all([
        trainingLoopStatus().catch(() => trainingStatusData),
        emergentStats().catch(() => modelStatsData)
      ]);
      trainingStatusData = status;
      modelStatsData = stats;

      // Also refresh emergent state during active training
      await loadEmergentState(true);
    } catch (e) {
      console.warn('Poll refresh failed:', e);
    }
  }

  async function loadEmergentState(silent = false) {
    if (!silent) {
      loading = true;
    }
    error = null;

    try {
      // Load all data in parallel
      const [state, minds, dims, stats, status] = await Promise.all([
        geniusGetEmergentState().catch(() => null),
        geniusGetMinds().catch(() => []),
        geniusGetDimensions().catch(() => []),
        emergentStats().catch(() => null),
        trainingLoopStatus().catch(() => null)
      ]);

      // Store reference data
      orbitingMinds = minds || [];
      geniusDimensions = dims || [];
      modelStatsData = stats;
      trainingStatusData = status;

      if (state) {
        // Map backend state to component state
        emergentIdentity = {
          trainingProgress: state.identity?.training_progress || 0,
          sessions: state.identity?.total_sessions || 0,
          specialties: (state.specialties || []).map(s => ({
            name: s.specialty_id,
            score: s.score,
            delta: s.delta,
            novel: s.is_novel
          })),
          novelDimensions: state.identity?.novel_dimensions || 0,
          activeDimensions: state.identity?.active_dimensions || 0
        };

        crossTalkScore = state.identity?.cross_talk_score || 0;

        // Map frontier zones
        frontierZones = (state.frontier_zones || []).map(z => ({
          name: z.specialty_id,
          variance: z.variance
        }));

        // Settled knowledge is already an array of names
        settledKnowledge = state.settled_knowledge || [];

        // Map dimensional state
        dimensions = (state.dimensions || []).map(d => ({
          id: d.dimension_id,
          activation: d.activation,
          expected: d.expected_activation,
          surprising: d.is_surprising
        }));
      }

      // Determine live status from training state
      isLive = !!(status?.training?.is_active || trainingActive);

    } catch (e) {
      console.warn('Failed to load emergent state:', e);
      if (!silent) {
        error = e.toString();
      }
    }
    if (!silent) {
      loading = false;
    }
  }

  // ---- Controls ----

  async function handleStartTraining() {
    trainingActive = true;
    isLive = true;
    try {
      await trainingLoopTrainLora('adapters/strange-loop-session');
    } catch (e) {
      console.error('Training failed:', e);
    } finally {
      trainingActive = false;
      await loadEmergentState(true);
    }
  }

  async function handleRefresh() {
    await loadEmergentState();
  }

  async function handleExportSnapshot() {
    try {
      const snapshot = {
        timestamp: new Date().toISOString(),
        emergentIdentity,
        orbitingMinds: orbitingMinds.map(m => ({ slug: m.slug, name: m.name })),
        dimensions,
        frontierZones,
        settledKnowledge,
        crossTalkScore,
        trainingStatus: trainingStatusData,
        modelStats: modelStatsData
      };
      const json = JSON.stringify(snapshot, null, 2);
      const tauri = window.__TAURI__;
      if (tauri?.dialog?.save && tauri?.fs?.writeTextFile) {
        const filePath = await tauri.dialog.save({
          filters: [{ name: 'JSON', extensions: ['json'] }],
          defaultPath: `strange-loops-snapshot-${Date.now()}.json`
        });
        if (filePath) {
          await tauri.fs.writeTextFile(filePath, json);
        }
      } else {
        // Fallback: download via blob
        const blob = new Blob([json], { type: 'application/json' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `strange-loops-snapshot-${Date.now()}.json`;
        a.click();
        URL.revokeObjectURL(url);
      }
    } catch (e) {
      console.error('Export failed:', e);
    }
  }

  function handleInspectMind(event) {
    selectedMindSlug = event.target.value;
    // Dispatch custom event for parent components to react
    if (selectedMindSlug) {
      const detail = orbitingMinds.find(m => m.slug === selectedMindSlug);
      if (detail) {
        const el = document.querySelector('.strange-loops');
        el?.dispatchEvent(new CustomEvent('inspect-mind', { detail, bubbles: true }));
      }
    }
  }

  // ---- Helpers ----

  function getMindInitials(name) {
    if (!name) return '?';
    return name.split(' ').map(w => w[0]).join('').slice(0, 2).toUpperCase();
  }

  function getMindAngle(index, total) {
    return (index / Math.max(total, 1)) * 360;
  }

  function getMindDistance(index) {
    // Slight variation in distance for visual interest
    return 110 + (index % 3) * 15;
  }

  function getSkillColor(score) {
    const hue = score * 120;
    return `hsl(${hue}, 70%, 45%)`;
  }

  // Compute surprising count from real data
  $: surprisingCount = dimensions.filter(d => d.surprising).length;

  // Find cross-talk pairs from dimensions (highest activation pairs)
  $: crossTalkLabel = (() => {
    if (dimensions.length < 2) return '';
    const sorted = [...dimensions].sort((a, b) => (b.activation || 0) - (a.activation || 0));
    if (sorted.length >= 2 && sorted[0].activation > 0.3 && sorted[1].activation > 0.3) {
      const nameA = geniusDimensions[sorted[0].id]?.name || `dim-${sorted[0].id}`;
      const nameB = geniusDimensions[sorted[1].id]?.name || `dim-${sorted[1].id}`;
      return `${nameA.replace(/_/g, ' ')}↔${nameB.replace(/_/g, ' ')}`;
    }
    return '';
  })();
</script>

<div class="strange-loops">
  <!-- Main visualization area -->
  <div class="visualization-area">

    <!-- Left: Epistemological Field (real orbiting minds) -->
    <div class="epistemological-field">
      <h3>Epistemological Field</h3>
      <div class="orbit-container">
        <div class="orbit-placeholder">
          {#each orbitingMinds as mind, i}
            <div
              class="placeholder-mind"
              class:highlighted={selectedMindSlug === mind.slug}
              style="--angle: {getMindAngle(i, orbitingMinds.length)}deg; --distance: {getMindDistance(i)}px;"
              title={mind.name}
            >
              {getMindInitials(mind.name)}
            </div>
          {/each}
        </div>

        <!-- Central 65th Mind -->
        <div class="emergent-core" class:live={isLive}>
          <div class="core-inner">
            <span class="core-label">65th</span>
            <span class="core-subtitle">MIND</span>
          </div>
          <div class="core-ring"></div>
          <div class="core-ring ring-2"></div>
        </div>
      </div>
    </div>

    <!-- Right: Metrics Panel -->
    <div class="metrics-panel">
      <h3>Emergence Metrics</h3>

      <div class="metric-group">
        <div class="metric">
          <span class="metric-label">Training</span>
          <div class="metric-bar">
            <div class="metric-fill" style="width: {emergentIdentity.trainingProgress * 100}%"></div>
          </div>
          <span class="metric-value">{Math.round(emergentIdentity.trainingProgress * 100)}%</span>
        </div>

        <div class="metric">
          <span class="metric-label">Sessions</span>
          <span class="metric-value">{emergentIdentity.sessions}</span>
        </div>

        <div class="metric">
          <span class="metric-label">Novel Dims</span>
          <span class="metric-value">{emergentIdentity.novelDimensions}</span>
        </div>

        <div class="metric">
          <span class="metric-label">Cross-talk</span>
          <span class="metric-value">{crossTalkScore.toFixed(2)}</span>
        </div>
      </div>

      <h4>Frontier Zones</h4>
      <div class="frontier-list">
        {#each frontierZones as zone}
          <div class="frontier-item">
            <span class="frontier-dot"></span>
            <span class="frontier-name">{zone.name}</span>
            <span class="frontier-variance">var: {zone.variance.toFixed(2)}</span>
          </div>
        {/each}
      </div>

      <h4>Settled Knowledge</h4>
      <div class="settled-list">
        {#each settledKnowledge as item}
          <div class="settled-item">
            <span class="settled-check">✓</span>
            <span>{item}</span>
          </div>
        {/each}
      </div>
    </div>
  </div>

  <!-- Emerging Specialties (below core) -->
  <div class="emerging-specialties">
    <h3>Emerging Specialties</h3>
    <div class="specialty-list">
      {#each emergentIdentity.specialties as spec}
        <div class="specialty-item">
          <span class="specialty-name">
            {#if spec.novel}<span class="novel-badge">★</span>{/if}
            {spec.name}
          </span>
          <div class="specialty-bar-container">
            <div class="specialty-bar" style="width: {spec.score * 100}%; background: {getSkillColor(spec.score)}"></div>
          </div>
          <span class="specialty-score">{Math.round(spec.score * 100)}%</span>
          {#if spec.delta > 0}
            <span class="specialty-delta">↑ +{Math.round(spec.delta * 100)}%</span>
          {/if}
        </div>
      {/each}
    </div>
  </div>

  <!-- Dimensional River -->
  <div class="dimensional-river">
    <div class="river-header">
      <h3>Dimensional Awakening</h3>
      <span class="live-badge" class:active={isLive}>
        {isLive ? 'LIVE' : 'PAUSED'}
      </span>
    </div>

    <div class="river-flow">
      {#if dimensions.length > 0}
        <!-- Real dimensional data -->
        {#each dimensions as dim, i}
          {@const activation = dim.activation || 0}
          {@const isSurprising = dim.surprising}
          {@const dimName = geniusDimensions[dim.id]?.name || `Dimension ${dim.id}`}
          <div
            class="dimension-node"
            class:surprising={isSurprising}
            style="--activation: {activation}"
            title="{dimName.replace(/_/g, ' ')}: {Math.round(activation * 100)}%{isSurprising ? ' (surprising)' : ''}"
          >
            {#if isSurprising}<span class="spark">⚡</span>{/if}
          </div>
        {/each}
      {:else}
        <!-- Fallback: show genius dimensions as empty slots -->
        {#each geniusDimensions.slice(0, 64) as dim, i}
          <div
            class="dimension-node"
            style="--activation: 0.05"
            title="{(dim.name || `Dimension ${i}`).replace(/_/g, ' ')}: inactive"
          ></div>
        {/each}
      {/if}
    </div>

    <div class="river-stats">
      <span>Active: {emergentIdentity.activeDimensions}/64 dimensions</span>
      <span class="separator">│</span>
      <span>Surprising: {surprisingCount}</span>
      {#if crossTalkLabel}
        <span class="separator">│</span>
        <span>Cross-talk forming at: <em>{crossTalkLabel}</em></span>
      {/if}
    </div>
  </div>

  <!-- Controls -->
  <div class="loop-controls">
    <button
      class="control-btn primary"
      disabled={trainingActive}
      on:click={handleStartTraining}
    >
      {trainingActive ? '⏳ Training...' : '▶ Start Training'}
    </button>
    <button class="control-btn" on:click={handleRefresh}>
      ⟳ Refresh
    </button>
    <button class="control-btn" on:click={handleExportSnapshot}>
      Export Snapshot
    </button>
    <div class="inspect-dropdown">
      <!-- svelte-ignore a11y-label-has-associated-control -->
      <label>Inspect Mind:</label>
      <select
        value={selectedMindSlug}
        on:change={handleInspectMind}
        disabled={orbitingMinds.length === 0}
      >
        <option value="">Select a mind...</option>
        {#each orbitingMinds as mind}
          <option value={mind.slug}>{mind.name}</option>
        {/each}
      </select>
    </div>
  </div>
</div>

<style>
  .strange-loops {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 20px;
    background: #0a0a0f;
    min-height: 100%;
    color: #e0e0e0;
  }

  h3 {
    margin: 0 0 12px;
    font-size: 13px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  h4 {
    margin: 16px 0 8px;
    font-size: 11px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  /* Visualization Area */
  .visualization-area {
    display: grid;
    grid-template-columns: 1fr 280px;
    gap: 24px;
    min-height: 350px;
  }

  /* Epistemological Field */
  .epistemological-field {
    background: linear-gradient(135deg, #12121a 0%, #0d0d14 100%);
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
    position: relative;
  }

  .orbit-container {
    position: relative;
    width: 100%;
    height: 280px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .orbit-placeholder {
    position: absolute;
    width: 100%;
    height: 100%;
  }

  .placeholder-mind {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 36px;
    height: 36px;
    background: #1a1a24;
    border: 2px solid #2a2a34;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 14px;
    font-weight: bold;
    color: #666;
    transform:
      translate(-50%, -50%)
      rotate(var(--angle))
      translateX(var(--distance))
      rotate(calc(-1 * var(--angle)));
    transition: all 0.3s ease;
  }

  .placeholder-mind:hover,
  .placeholder-mind.highlighted {
    border-color: #4a9;
    color: #4a9;
    transform:
      translate(-50%, -50%)
      rotate(var(--angle))
      translateX(var(--distance))
      rotate(calc(-1 * var(--angle)))
      scale(1.15);
  }

  .placeholder-mind.highlighted {
    box-shadow: 0 0 12px rgba(74, 170, 153, 0.5);
    z-index: 10;
  }

  /* Central Core */
  .emergent-core {
    position: relative;
    width: 100px;
    height: 100px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .core-inner {
    width: 70px;
    height: 70px;
    background: linear-gradient(135deg, #1a2a24 0%, #0d1a14 100%);
    border: 2px solid #4a9;
    border-radius: 50%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    z-index: 2;
    box-shadow: 0 0 20px rgba(74, 170, 153, 0.3);
  }

  .core-label {
    font-size: 18px;
    font-weight: bold;
    color: #4a9;
  }

  .core-subtitle {
    font-size: 9px;
    color: #4a9;
    letter-spacing: 2px;
  }

  .core-ring {
    position: absolute;
    width: 85px;
    height: 85px;
    border: 1px solid rgba(74, 170, 153, 0.3);
    border-radius: 50%;
    animation: pulse 3s ease-in-out infinite;
  }

  .core-ring.ring-2 {
    width: 100px;
    height: 100px;
    animation-delay: 1.5s;
  }

  .emergent-core.live .core-inner {
    box-shadow: 0 0 30px rgba(74, 170, 153, 0.5);
  }

  .emergent-core.live .core-ring {
    animation-duration: 1.5s;
  }

  @keyframes pulse {
    0%, 100% { opacity: 0.3; transform: scale(1); }
    50% { opacity: 0.6; transform: scale(1.05); }
  }

  /* Metrics Panel */
  .metrics-panel {
    background: #12121a;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
  }

  .metric-group {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .metric {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .metric-label {
    font-size: 11px;
    color: #666;
    width: 70px;
  }

  .metric-bar {
    flex: 1;
    height: 6px;
    background: #1a1a24;
    border-radius: 3px;
    overflow: hidden;
  }

  .metric-fill {
    height: 100%;
    background: linear-gradient(90deg, #4a9, #6cb);
    border-radius: 3px;
    transition: width 0.3s ease;
  }

  .metric-value {
    font-size: 12px;
    font-weight: bold;
    color: #4a9;
    min-width: 35px;
    text-align: right;
  }

  .frontier-list, .settled-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .frontier-item {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
  }

  .frontier-dot {
    width: 6px;
    height: 6px;
    background: #e5c07b;
    border-radius: 50%;
  }

  .frontier-name {
    flex: 1;
    color: #ccc;
  }

  .frontier-variance {
    color: #888;
    font-size: 10px;
  }

  .settled-item {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    color: #888;
  }

  .settled-check {
    color: #4a9;
  }

  /* Emerging Specialties */
  .emerging-specialties {
    background: #12121a;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
  }

  .specialty-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .specialty-item {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .specialty-name {
    width: 160px;
    font-size: 12px;
    color: #ccc;
  }

  .novel-badge {
    color: #e5c07b;
    margin-right: 4px;
  }

  .specialty-bar-container {
    flex: 1;
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
  }

  .specialty-bar {
    height: 100%;
    border-radius: 4px;
    transition: width 0.3s ease;
  }

  .specialty-score {
    width: 40px;
    font-size: 12px;
    font-weight: bold;
    color: #ccc;
    text-align: right;
  }

  .specialty-delta {
    font-size: 10px;
    color: #4a9;
    width: 50px;
  }

  /* Dimensional River */
  .dimensional-river {
    background: linear-gradient(180deg, #12121a 0%, #0d0d14 100%);
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
  }

  .river-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .river-header h3 {
    margin: 0;
  }

  .live-badge {
    font-size: 10px;
    padding: 3px 8px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 10px;
    color: #666;
  }

  .live-badge.active {
    background: rgba(74, 170, 153, 0.2);
    border-color: #4a9;
    color: #4a9;
    animation: live-pulse 1s ease-in-out infinite;
  }

  @keyframes live-pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.6; }
  }

  .river-flow {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 12px;
    background: #0a0a0f;
    border-radius: 8px;
    margin-bottom: 12px;
  }

  .dimension-node {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: rgba(74, 170, 153, calc(var(--activation) * 0.8));
    border: 1px solid rgba(74, 170, 153, calc(var(--activation) + 0.2));
    position: relative;
    cursor: pointer;
    transition: all 0.2s ease;
  }

  .dimension-node:hover {
    transform: scale(1.3);
    z-index: 10;
  }

  .dimension-node.surprising {
    background: rgba(229, 192, 123, calc(var(--activation) * 0.9));
    border-color: #e5c07b;
    box-shadow: 0 0 8px rgba(229, 192, 123, 0.5);
  }

  .spark {
    position: absolute;
    top: -8px;
    right: -4px;
    font-size: 10px;
  }

  .river-stats {
    display: flex;
    gap: 8px;
    font-size: 11px;
    color: #666;
  }

  .river-stats em {
    color: #4a9;
    font-style: normal;
  }

  .separator {
    color: #333;
  }

  /* Controls */
  .loop-controls {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    background: #12121a;
    border: 1px solid #1a1a24;
    border-radius: 12px;
  }

  .control-btn {
    padding: 8px 16px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .control-btn:hover:not(:disabled) {
    border-color: #4a9;
    color: #ccc;
  }

  .control-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .control-btn.primary {
    background: rgba(74, 170, 153, 0.2);
    border-color: #4a9;
    color: #4a9;
  }

  .control-btn.primary:hover:not(:disabled) {
    background: rgba(74, 170, 153, 0.3);
  }

  .inspect-dropdown {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: #888;
  }

  .inspect-dropdown select {
    padding: 6px 10px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 4px;
    color: #888;
    font-size: 11px;
  }
</style>
