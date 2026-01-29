<script>
  /**
   * SpecialtyDimensionMap.svelte - Semantic Projection Visualizer
   *
   * Shows how 35 specialties map to the 64 underlying dimensions.
   *
   * Conceptual Framework (Hinton/Shannon/Hopper):
   * - Specialties are human-readable projections of dimensional space
   * - Each specialty is driven by a subset of correlated dimensions
   * - Visualization reveals the semantic structure beneath the UI
   *
   * Training Integration:
   * - Specialty weights can inform steering vector construction
   * - High-scoring dimensions for a specialty = steering targets
   */

  import { onMount } from 'svelte';
  import {
    geniusGetDimensions,
    geniusGetCategories,
    geniusGetMatrix,
    geniusGetMinds
  } from '../../lib/api.js';

  // Data
  let dimensions = [];
  let categories = [];
  let specialties = [];
  let specialtyScores = {}; // mind_slug -> { specialty_id: score }
  let minds = [];
  let matrix = []; // minds x dimensions
  let categoryAssignments = {};

  // Computed mappings
  let specialtyDimensionCorrelations = {}; // specialty_id -> [{dim_id, correlation}]
  let selectedSpecialty = null;
  let selectedCategory = null;

  // View mode
  let viewMode = 'heatmap'; // heatmap, projection, network

  // Loading
  let loading = true;
  let error = null;

  // Dimension categories for grouping
  const dimGroups = [
    { name: 'Cognitive', range: [0, 16], color: '#E06C75' },
    { name: 'Domain', range: [16, 32], color: '#61AFEF' },
    { name: 'Method', range: [32, 48], color: '#C678DD' },
    { name: 'Impact', range: [48, 64], color: '#98C379' }
  ];

  onMount(async () => {
    await loadData();
  });

  async function loadData() {
    loading = true;
    error = null;
    try {
      const [dims, catData, mat, mindsData] = await Promise.all([
        geniusGetDimensions(),
        geniusGetCategories(),
        geniusGetMatrix(),
        geniusGetMinds()
      ]);

      dimensions = dims || [];
      categories = catData.categories || [];
      specialties = catData.specialties || [];
      categoryAssignments = catData.assignments || {};
      minds = mindsData || [];
      matrix = mat || [];

      // Build specialty scores lookup
      const scoreMap = {};
      for (const s of (catData.scores || [])) {
        if (!scoreMap[s.mind_slug]) scoreMap[s.mind_slug] = {};
        scoreMap[s.mind_slug][s.specialty_id] = s.score;
      }
      specialtyScores = scoreMap;

      // Compute correlations
      computeCorrelations();
      loading = false;
    } catch (e) {
      error = String(e);
      loading = false;
    }
  }

  /**
   * Compute correlation between each specialty and each dimension.
   * For minds in a specialty's category, correlate specialty score with dimension weight.
   */
  function computeCorrelations() {
    specialtyDimensionCorrelations = {};

    for (const spec of specialties) {
      const catId = spec.category_id;
      // Get minds in this category
      const catMinds = minds.filter(m => categoryAssignments[m.slug] === catId);

      if (catMinds.length < 3) {
        specialtyDimensionCorrelations[spec.id] = [];
        continue;
      }

      // Get specialty scores and dimension values for these minds
      const specScores = catMinds.map(m => specialtyScores[m.slug]?.[spec.id] || 0);

      const dimCorrs = dimensions.map((dim, dimIdx) => {
        // Get dimension values for category minds
        const dimValues = catMinds.map(m => {
          const mindIdx = minds.findIndex(mm => mm.slug === m.slug);
          return mindIdx >= 0 && matrix[mindIdx] ? matrix[mindIdx][dimIdx] : 0;
        });

        // Compute Pearson correlation
        const corr = pearsonCorrelation(specScores, dimValues);
        return {
          dim_id: dimIdx,
          dim_name: dim.name,
          correlation: isNaN(corr) ? 0 : corr
        };
      });

      // Sort by absolute correlation
      dimCorrs.sort((a, b) => Math.abs(b.correlation) - Math.abs(a.correlation));
      specialtyDimensionCorrelations[spec.id] = dimCorrs;
    }
  }

  /**
   * Pearson correlation coefficient
   */
  function pearsonCorrelation(x, y) {
    if (x.length !== y.length || x.length < 2) return 0;
    const n = x.length;
    const sumX = x.reduce((a, b) => a + b, 0);
    const sumY = y.reduce((a, b) => a + b, 0);
    const sumXY = x.reduce((acc, xi, i) => acc + xi * y[i], 0);
    const sumX2 = x.reduce((acc, xi) => acc + xi * xi, 0);
    const sumY2 = y.reduce((acc, yi) => acc + yi * yi, 0);

    const num = n * sumXY - sumX * sumY;
    const den = Math.sqrt((n * sumX2 - sumX * sumX) * (n * sumY2 - sumY * sumY));
    return den === 0 ? 0 : num / den;
  }

  // Derived
  $: filteredSpecialties = selectedCategory
    ? specialties.filter(s => s.category_id === selectedCategory)
    : specialties;

  $: topDimensionsForSpec = selectedSpecialty
    ? (specialtyDimensionCorrelations[selectedSpecialty.id] || []).slice(0, 10)
    : [];

  $: categoryColor = (catId) => {
    const cat = categories.find(c => c.id === catId);
    return cat?.color || '#888';
  };

  function selectSpecialty(spec) {
    selectedSpecialty = selectedSpecialty?.id === spec.id ? null : spec;
  }

  function getDimGroup(dimIdx) {
    for (const g of dimGroups) {
      if (dimIdx >= g.range[0] && dimIdx < g.range[1]) return g;
    }
    return dimGroups[0];
  }

  function getCorrColor(corr) {
    // Blue (negative) -> Gray (zero) -> Orange (positive)
    if (corr > 0) {
      const intensity = Math.min(corr, 1);
      return `rgba(255, 136, 68, ${0.3 + intensity * 0.7})`;
    } else {
      const intensity = Math.min(-corr, 1);
      return `rgba(97, 175, 239, ${0.3 + intensity * 0.7})`;
    }
  }
</script>

<div class="container">
  <header class="header">
    <h2>Semantic Projection</h2>
    <p>How specialties map to underlying dimensions</p>
  </header>

  {#if loading}
    <div class="loading">
      <div class="spinner"></div>
      <p>Computing correlations...</p>
    </div>
  {:else if error}
    <div class="error">
      <p>Error: {error}</p>
      <button on:click={loadData}>Retry</button>
    </div>
  {:else}
    <!-- View Mode Tabs -->
    <div class="view-tabs">
      <button class:active={viewMode === 'heatmap'} on:click={() => viewMode = 'heatmap'}>
        Heatmap
      </button>
      <button class:active={viewMode === 'projection'} on:click={() => viewMode = 'projection'}>
        Projection
      </button>
      <button class:active={viewMode === 'detail'} on:click={() => viewMode = 'detail'}>
        Detail
      </button>
    </div>

    <!-- Category Filter -->
    <div class="category-filter">
      <button
        class="cat-btn"
        class:active={selectedCategory === null}
        on:click={() => selectedCategory = null}
      >All ({specialties.length})</button>
      {#each categories as cat}
        <button
          class="cat-btn"
          class:active={selectedCategory === cat.id}
          style="--cat-color: {cat.color}"
          on:click={() => selectedCategory = selectedCategory === cat.id ? null : cat.id}
        >
          <span class="cat-dot" style="background: {cat.color}"></span>
          {cat.name.split(' ')[0]}
        </button>
      {/each}
    </div>

    <div class="content">
      {#if viewMode === 'heatmap'}
        <!-- HEATMAP VIEW: Specialties x Dimension Groups -->
        <div class="heatmap-view">
          <div class="heatmap-legend">
            <span class="legend-neg">Negative</span>
            <div class="legend-bar"></div>
            <span class="legend-pos">Positive</span>
          </div>

          <div class="heatmap-grid">
            <!-- Header Row: Dimension Groups -->
            <div class="heatmap-corner"></div>
            {#each dimGroups as group}
              <div class="dim-group-header" style="background: {group.color}20; border-color: {group.color}">
                {group.name}
                <span class="dim-range">{group.range[0]}-{group.range[1]}</span>
              </div>
            {/each}

            <!-- Data Rows: Specialties -->
            {#each filteredSpecialties as spec}
              {@const corrs = specialtyDimensionCorrelations[spec.id] || []}
              <button
                class="spec-row-label"
                class:selected={selectedSpecialty?.id === spec.id}
                style="--spec-color: {categoryColor(spec.category_id)}"
                on:click={() => selectSpecialty(spec)}
              >
                {spec.name}
              </button>
              {#each dimGroups as group}
                {@const groupCorrs = corrs.filter(c => c.dim_id >= group.range[0] && c.dim_id < group.range[1])}
                {@const avgCorr = groupCorrs.length > 0
                  ? groupCorrs.reduce((sum, c) => sum + c.correlation, 0) / groupCorrs.length
                  : 0}
                {@const maxCorr = groupCorrs.length > 0
                  ? groupCorrs.reduce((max, c) => Math.abs(c.correlation) > Math.abs(max) ? c.correlation : max, 0)
                  : 0}
                <div
                  class="heatmap-cell"
                  style="background: {getCorrColor(maxCorr)}"
                  title="{spec.name} -> {group.name}: max={maxCorr.toFixed(2)}, avg={avgCorr.toFixed(2)}"
                >
                  {#if Math.abs(maxCorr) > 0.3}
                    <span class="cell-val">{(maxCorr * 100).toFixed(0)}</span>
                  {/if}
                </div>
              {/each}
            {/each}
          </div>
        </div>

      {:else if viewMode === 'projection'}
        <!-- PROJECTION VIEW: Specialty as vector in dimension space -->
        <div class="projection-view">
          <div class="projection-grid">
            {#each filteredSpecialties as spec}
              {@const corrs = (specialtyDimensionCorrelations[spec.id] || []).slice(0, 5)}
              <button
                class="projection-card"
                class:selected={selectedSpecialty?.id === spec.id}
                style="--card-color: {categoryColor(spec.category_id)}"
                on:click={() => selectSpecialty(spec)}
              >
                <div class="proj-header">
                  <span class="proj-name">{spec.name}</span>
                </div>
                <div class="proj-dims">
                  {#each corrs as c}
                    {@const group = getDimGroup(c.dim_id)}
                    <div class="proj-dim" title="{c.dim_name}: {(c.correlation * 100).toFixed(0)}%">
                      <span class="proj-dim-name" style="color: {group.color}">
                        {c.dim_name.replace(/_/g, ' ')}
                      </span>
                      <div class="proj-bar-track">
                        <div
                          class="proj-bar"
                          style="width: {Math.abs(c.correlation) * 100}%; background: {c.correlation > 0 ? '#f84' : '#61AFEF'}"
                        ></div>
                      </div>
                    </div>
                  {/each}
                </div>
              </button>
            {/each}
          </div>
        </div>

      {:else if viewMode === 'detail'}
        <!-- DETAIL VIEW: Selected specialty deep dive -->
        <div class="detail-view">
          {#if !selectedSpecialty}
            <div class="detail-empty">
              <p>Select a specialty to see its dimensional profile</p>
              <div class="spec-quick-select">
                {#each filteredSpecialties.slice(0, 12) as spec}
                  <button
                    class="quick-spec"
                    style="border-color: {categoryColor(spec.category_id)}"
                    on:click={() => selectSpecialty(spec)}
                  >
                    {spec.name}
                  </button>
                {/each}
              </div>
            </div>
          {:else}
            <div class="detail-content">
              <div class="detail-header">
                <h3 style="color: {categoryColor(selectedSpecialty.category_id)}">
                  {selectedSpecialty.name}
                </h3>
                <p class="detail-desc">{selectedSpecialty.description}</p>
              </div>

              <div class="detail-section">
                <h4>Top Correlated Dimensions</h4>
                <p class="section-hint">
                  These dimensions explain variance in {selectedSpecialty.name} scores
                </p>
                <div class="corr-list">
                  {#each topDimensionsForSpec as c, i}
                    {@const group = getDimGroup(c.dim_id)}
                    <div class="corr-row">
                      <span class="corr-rank">#{i + 1}</span>
                      <span class="corr-dim" style="color: {group.color}">
                        {c.dim_name.replace(/_/g, ' ')}
                      </span>
                      <div class="corr-bar-track">
                        <div
                          class="corr-bar"
                          class:negative={c.correlation < 0}
                          style="width: {Math.abs(c.correlation) * 100}%"
                        ></div>
                      </div>
                      <span class="corr-val" class:negative={c.correlation < 0}>
                        {c.correlation > 0 ? '+' : ''}{(c.correlation * 100).toFixed(0)}%
                      </span>
                    </div>
                  {/each}
                </div>
              </div>

              <div class="detail-section">
                <h4>Training Implications</h4>
                <div class="training-hints">
                  <div class="hint-card">
                    <span class="hint-icon">S</span>
                    <div class="hint-text">
                      <strong>Steering Target</strong>
                      <p>Boost dimensions: {topDimensionsForSpec.slice(0, 3).filter(c => c.correlation > 0).map(c => c.dim_name.replace(/_/g, ' ')).join(', ') || 'none'}</p>
                    </div>
                  </div>
                  <div class="hint-card">
                    <span class="hint-icon">M</span>
                    <div class="hint-text">
                      <strong>Mind Selection</strong>
                      <p>Route to minds high on correlated dimensions</p>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .container {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: #08080c;
  }

  .header {
    padding: 16px 20px;
    border-bottom: 1px solid #1a1a24;
  }

  .header h2 {
    margin: 0 0 4px 0;
    font-size: 16px;
    color: #f84;
  }

  .header p {
    margin: 0;
    font-size: 12px;
    color: #666;
  }

  .loading, .error {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    color: #666;
  }

  .spinner {
    width: 24px;
    height: 24px;
    border: 2px solid #2a2a34;
    border-top-color: #f84;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin { to { transform: rotate(360deg); } }

  .error p { color: #f66; }
  .error button {
    padding: 8px 16px;
    background: #2a2a34;
    border: none;
    border-radius: 4px;
    color: #ccc;
    cursor: pointer;
  }

  /* View Tabs */
  .view-tabs {
    display: flex;
    gap: 4px;
    padding: 12px 20px;
    border-bottom: 1px solid #1a1a24;
  }

  .view-tabs button {
    padding: 6px 14px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 4px;
    color: #888;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .view-tabs button:hover {
    background: #252530;
    color: #ccc;
  }

  .view-tabs button.active {
    background: rgba(255, 136, 68, 0.15);
    border-color: #f84;
    color: #f84;
  }

  /* Category Filter */
  .category-filter {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 12px 20px;
    border-bottom: 1px solid #1a1a24;
  }

  .cat-btn {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 12px;
    color: #888;
    font-size: 10px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .cat-btn:hover {
    border-color: var(--cat-color, #666);
    color: #ccc;
  }

  .cat-btn.active {
    border-color: var(--cat-color, #f84);
    color: #fff;
    background: #2a2a34;
  }

  .cat-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }

  .content {
    flex: 1;
    overflow: auto;
    padding: 16px 20px;
  }

  /* HEATMAP VIEW */
  .heatmap-view {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .heatmap-legend {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 10px;
    color: #666;
  }

  .legend-bar {
    width: 100px;
    height: 8px;
    background: linear-gradient(90deg, #61AFEF 0%, #333 50%, #f84 100%);
    border-radius: 4px;
  }

  .heatmap-grid {
    display: grid;
    grid-template-columns: 140px repeat(4, 1fr);
    gap: 2px;
  }

  .heatmap-corner {
    background: #0d0d12;
  }

  .dim-group-header {
    padding: 8px 12px;
    font-size: 10px;
    font-weight: 600;
    text-align: center;
    border-radius: 4px;
    border: 1px solid;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .dim-range {
    font-size: 8px;
    opacity: 0.6;
    font-weight: normal;
  }

  .spec-row-label {
    padding: 6px 10px;
    background: #1a1a24;
    border: 1px solid transparent;
    border-left: 3px solid var(--spec-color, #666);
    border-radius: 4px 0 0 4px;
    font-size: 10px;
    color: #aaa;
    text-align: left;
    cursor: pointer;
    transition: all 0.15s;
  }

  .spec-row-label:hover {
    background: #252530;
    color: #fff;
  }

  .spec-row-label.selected {
    background: #252530;
    border-color: var(--spec-color, #666);
    color: #fff;
  }

  .heatmap-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 6px;
    border-radius: 2px;
    font-size: 9px;
    font-weight: 600;
    color: #fff;
    min-height: 28px;
  }

  .cell-val {
    text-shadow: 0 1px 2px rgba(0,0,0,0.5);
  }

  /* PROJECTION VIEW */
  .projection-view {
    padding: 8px 0;
  }

  .projection-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 12px;
  }

  .projection-card {
    padding: 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-left: 3px solid var(--card-color, #666);
    border-radius: 6px;
    text-align: left;
    cursor: pointer;
    transition: all 0.15s;
  }

  .projection-card:hover {
    background: #222230;
    border-color: var(--card-color, #666);
  }

  .projection-card.selected {
    background: #252535;
    border-color: var(--card-color, #f84);
  }

  .proj-header {
    margin-bottom: 10px;
  }

  .proj-name {
    font-size: 12px;
    font-weight: 600;
    color: #ccc;
  }

  .proj-dims {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .proj-dim {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .proj-dim-name {
    font-size: 9px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .proj-bar-track {
    height: 4px;
    background: #0d0d12;
    border-radius: 2px;
    overflow: hidden;
  }

  .proj-bar {
    height: 100%;
    border-radius: 2px;
  }

  /* DETAIL VIEW */
  .detail-view {
    height: 100%;
  }

  .detail-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    gap: 20px;
    color: #666;
  }

  .spec-quick-select {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    max-width: 500px;
    justify-content: center;
  }

  .quick-spec {
    padding: 6px 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 4px;
    color: #888;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .quick-spec:hover {
    background: #252530;
    color: #ccc;
  }

  .detail-content {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .detail-header h3 {
    margin: 0 0 4px 0;
    font-size: 18px;
  }

  .detail-desc {
    margin: 0;
    font-size: 12px;
    color: #888;
  }

  .detail-section {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
  }

  .detail-section h4 {
    margin: 0 0 4px 0;
    font-size: 13px;
    color: #f84;
  }

  .section-hint {
    margin: 0 0 12px 0;
    font-size: 11px;
    color: #666;
  }

  .corr-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .corr-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .corr-rank {
    width: 24px;
    font-size: 10px;
    color: #555;
    font-family: monospace;
  }

  .corr-dim {
    width: 120px;
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .corr-bar-track {
    flex: 1;
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
  }

  .corr-bar {
    height: 100%;
    background: #f84;
    border-radius: 4px;
  }

  .corr-bar.negative {
    background: #61AFEF;
  }

  .corr-val {
    width: 40px;
    text-align: right;
    font-size: 11px;
    font-family: monospace;
    color: #f84;
  }

  .corr-val.negative {
    color: #61AFEF;
  }

  /* Training Hints */
  .training-hints {
    display: flex;
    gap: 12px;
  }

  .hint-card {
    flex: 1;
    display: flex;
    gap: 10px;
    padding: 12px;
    background: #1a1a24;
    border-radius: 6px;
  }

  .hint-icon {
    width: 28px;
    height: 28px;
    background: #f84;
    color: #000;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: bold;
    font-size: 12px;
    flex-shrink: 0;
  }

  .hint-text strong {
    display: block;
    font-size: 11px;
    color: #ccc;
    margin-bottom: 4px;
  }

  .hint-text p {
    margin: 0;
    font-size: 10px;
    color: #666;
  }

  @media (max-width: 600px) {
    .heatmap-grid {
      grid-template-columns: 100px repeat(4, 1fr);
    }

    .training-hints {
      flex-direction: column;
    }
  }
</style>
