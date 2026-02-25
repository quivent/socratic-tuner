<script>
  /**
   * GenotypeExplorer - Dashboard for the 65th Mind genotype matrix
   *
   * Sub-views:
   * 1. Summary Card - C_score gauge, metrics, progression sparkline
   * 2. Feature Explorer - Searchable list of 1024 features with mind scores
   * 3. Mind Distance Matrix - 64x64 heatmap of pairwise distances
   */
  import { onMount } from 'svelte';
  import { readGenotypeJson } from '../../lib/api.js';

  // Sub-view selection
  let activeView = 'summary';

  // Data
  let auditFinal = null;
  let features = null;
  let matrix = null;
  let auditProgression = []; // [{label, C_score, verdict}]
  let loading = true;
  let error = null;

  // Feature Explorer state
  let featureSearch = '';
  let featureSortBy = 'index'; // 'index' | 'variance-low' | 'variance-high'
  let selectedFeatureIdx = null;
  let featureVariances = []; // computed per-feature variance across 64 minds

  // Mind Distance Matrix state
  let distanceMatrix = []; // 64x64
  let hoveredCell = null; // {i, j, dist}
  let closestPair = null;
  let farthestPair = null;

  onMount(async () => {
    try {
      // Load all data in parallel
      const [finalData, featData, matData] = await Promise.all([
        readGenotypeJson('GENOTYPE_AUDIT_FINAL.json'),
        readGenotypeJson('GENOTYPE_FEATURES.json'),
        readGenotypeJson('GENOTYPE_MATRIX.json'),
      ]);
      auditFinal = finalData;
      features = featData;
      matrix = matData;

      // Load progression audits (V1 may have different format)
      const progression = [];
      const auditFiles = [
        { file: 'GENOTYPE_AUDIT.json', label: 'V1' },
        { file: 'GENOTYPE_AUDIT_V2.json', label: 'V2' },
        { file: 'GENOTYPE_AUDIT_V3.json', label: 'V3' },
        { file: 'GENOTYPE_AUDIT_FINAL.json', label: 'Final' },
      ];
      for (const { file, label } of auditFiles) {
        try {
          const data = await readGenotypeJson(file);
          progression.push({
            label,
            C_score: data.C_score ?? null,
            verdict: data.verdict ?? null,
          });
        } catch { /* skip missing files */ }
      }
      auditProgression = progression;

      // Compute per-feature variance
      if (matrix?.matrix) {
        featureVariances = matrix.matrix.map(row => {
          const mean = row.reduce((s, v) => s + v, 0) / row.length;
          return row.reduce((s, v) => s + (v - mean) ** 2, 0) / row.length;
        });
      }

      // Compute 64x64 distance matrix
      if (matrix?.matrix && matrix.minds) {
        computeDistanceMatrix();
      }
    } catch (e) {
      error = e.toString();
    }
    loading = false;
  });

  function computeDistanceMatrix() {
    const numMinds = matrix.minds.length;
    const numFeatures = matrix.matrix.length;
    const dm = Array.from({ length: numMinds }, () => new Float32Array(numMinds));

    let minDist = Infinity, maxDist = 0;
    let minI = 0, minJ = 1, maxI = 0, maxJ = 1;

    for (let i = 0; i < numMinds; i++) {
      for (let j = i + 1; j < numMinds; j++) {
        let sum = 0;
        for (let f = 0; f < numFeatures; f++) {
          const diff = matrix.matrix[f][i] - matrix.matrix[f][j];
          sum += diff * diff;
        }
        const dist = Math.sqrt(sum);
        dm[i][j] = dist;
        dm[j][i] = dist;
        if (dist < minDist) { minDist = dist; minI = i; minJ = j; }
        if (dist > maxDist) { maxDist = dist; maxI = i; maxJ = j; }
      }
    }

    distanceMatrix = dm;
    closestPair = { i: minI, j: minJ, dist: minDist, names: [matrix.minds[minI], matrix.minds[minJ]] };
    farthestPair = { i: maxI, j: maxJ, dist: maxDist, names: [matrix.minds[maxI], matrix.minds[maxJ]] };
  }

  // Feature filtering and sorting
  $: prefixGroups = features ? groupByPrefix(filteredFeatures) : {};
  $: filteredFeatures = features
    ? features.filter(f =>
        !featureSearch ||
        f.code.toLowerCase().includes(featureSearch.toLowerCase()) ||
        f.desc.toLowerCase().includes(featureSearch.toLowerCase())
      )
    : [];
  $: sortedFeatures = sortFeatures(filteredFeatures, featureSortBy);

  function groupByPrefix(feats) {
    const groups = {};
    for (const f of feats) {
      const prefix = f.code.split('.')[0] || 'OTHER';
      if (!groups[prefix]) groups[prefix] = [];
      groups[prefix].push(f);
    }
    return groups;
  }

  function sortFeatures(feats, sortBy) {
    const sorted = [...feats];
    if (sortBy === 'variance-low') {
      sorted.sort((a, b) => (featureVariances[a.idx] || 0) - (featureVariances[b.idx] || 0));
    } else if (sortBy === 'variance-high') {
      sorted.sort((a, b) => (featureVariances[b.idx] || 0) - (featureVariances[a.idx] || 0));
    }
    // 'index' keeps original order
    return sorted;
  }

  // Selected feature: scores across 64 minds
  $: selectedFeatureScores = (selectedFeatureIdx !== null && matrix?.matrix && matrix?.minds)
    ? matrix.minds.map((name, i) => ({
        name,
        score: matrix.matrix[selectedFeatureIdx]?.[i] ?? 0,
      })).sort((a, b) => b.score - a.score)
    : [];

  // Verdict badge styling
  function verdictColor(verdict) {
    if (verdict === 'CANONICAL') return '#4a9';
    if (verdict === 'ADEQUATE') return '#f90';
    return '#f44';
  }

  // C_score gauge percentage (0-1 mapped to 0-100)
  function scorePercent(score) {
    return Math.round(score * 100);
  }

  // Composite factors (computed reactively)
  $: rankFactor = auditFinal ? Math.min(1, (auditFinal.effective_rank || 0) / 64) : 0;
  $: redundancyFactor = auditFinal ? 1 - (auditFinal.redundant_fraction || 0) : 0;
  $: discFactor = auditFinal?.d_median ? Math.min(1, auditFinal.d_median * 10) : 0;
  $: sepFactor = auditFinal?.s_min ? Math.min(1, auditFinal.s_min) : 0;

  // Heatmap color for distance values
  function distColor(dist) {
    if (!farthestPair) return '#1a1a24';
    const t = dist / farthestPair.dist; // 0=close, 1=far
    // Blue (close) -> Yellow -> Red (far)
    const r = Math.round(255 * Math.min(1, t * 2));
    const g = Math.round(255 * Math.min(1, (1 - t) * 2));
    const b = Math.round(80 * (1 - t));
    return `rgb(${r}, ${g}, ${b})`;
  }

  // Short name for heatmap labels
  function shortName(name) {
    const parts = name.split(' ');
    if (parts.length >= 2) return parts[parts.length - 1].slice(0, 6);
    return name.slice(0, 6);
  }
</script>

<div class="genotype-explorer">
  {#if loading}
    <div class="loading-state">Loading genotype data...</div>
  {:else if error}
    <div class="error-state">Error: {error}</div>
  {:else}
    <!-- Sub-view nav -->
    <nav class="sub-nav">
      <button class:active={activeView === 'summary'} on:click={() => activeView = 'summary'}>
        Summary
      </button>
      <button class:active={activeView === 'features'} on:click={() => activeView = 'features'}>
        Features ({features?.length || 0})
      </button>
      <button class:active={activeView === 'distances'} on:click={() => activeView = 'distances'}>
        Mind Distances
      </button>
    </nav>

    <!-- SUMMARY VIEW -->
    {#if activeView === 'summary'}
      <div class="summary-view">
        <!-- C_score Gauge -->
        <div class="gauge-section">
          <div class="gauge">
            <svg viewBox="0 0 120 70" class="gauge-svg">
              <!-- Background arc -->
              <path
                d="M 10 60 A 50 50 0 0 1 110 60"
                fill="none"
                stroke="#1a1a24"
                stroke-width="8"
                stroke-linecap="round"
              />
              <!-- Filled arc -->
              <path
                d="M 10 60 A 50 50 0 0 1 110 60"
                fill="none"
                stroke={verdictColor(auditFinal.verdict)}
                stroke-width="8"
                stroke-linecap="round"
                stroke-dasharray="{scorePercent(auditFinal.C_score) * 1.57} 157"
              />
            </svg>
            <div class="gauge-value">{(auditFinal.C_score * 100).toFixed(1)}%</div>
            <div class="gauge-label">C Score</div>
          </div>
          <div
            class="verdict-badge"
            style="background: {verdictColor(auditFinal.verdict)}22; color: {verdictColor(auditFinal.verdict)}; border-color: {verdictColor(auditFinal.verdict)}"
          >
            {auditFinal.verdict}
          </div>
        </div>

        <!-- Metrics Grid -->
        <div class="metrics-grid">
          <div class="metric">
            <span class="metric-value">{auditFinal.effective_rank}</span>
            <span class="metric-label">Effective Rank</span>
          </div>
          <div class="metric">
            <span class="metric-value">{auditFinal.low_disc_count}</span>
            <span class="metric-label">Low Disc</span>
          </div>
          <div class="metric">
            <span class="metric-value">{auditFinal.redundant_pairs}</span>
            <span class="metric-label">Redundant Pairs</span>
          </div>
          <div class="metric">
            <span class="metric-value">{auditFinal.d_min?.toFixed(4)}</span>
            <span class="metric-label">Min Discrimination</span>
          </div>
          <div class="metric">
            <span class="metric-value">{auditFinal.d_median?.toFixed(4)}</span>
            <span class="metric-label">Median Discrimination</span>
          </div>
          <div class="metric">
            <span class="metric-value">{auditFinal.d_eff?.toFixed(1)}</span>
            <span class="metric-label">d_eff</span>
          </div>
        </div>

        <!-- Progression Sparkline -->
        {#if auditProgression.length > 1}
          <div class="progression-section">
            <h3>Canonicality Progression</h3>
            <div class="sparkline">
              {#each auditProgression as step, i}
                {#if step.C_score !== null}
                  {@const pct = step.C_score * 100}
                  <div class="spark-bar-container">
                    <div
                      class="spark-bar"
                      style="height: {pct}%; background: {verdictColor(step.verdict)}"
                      title="{step.label}: C={step.C_score.toFixed(4)} ({step.verdict})"
                    ></div>
                    <span class="spark-label">{step.label}</span>
                    <span class="spark-value" style="color: {verdictColor(step.verdict)}">{(step.C_score * 100).toFixed(1)}%</span>
                  </div>
                {/if}
              {/each}
            </div>
          </div>
        {/if}

        <!-- Composite Factor Breakdown -->
        <div class="factors-section">
          <h3>Composite Factors</h3>
          <div class="factor-bars">
            <div class="factor">
              <span class="factor-label">Rank</span>
              <div class="factor-track">
                <div class="factor-fill" style="width: {rankFactor * 100}%"></div>
              </div>
              <span class="factor-value">{(rankFactor * 100).toFixed(0)}%</span>
            </div>
            <div class="factor">
              <span class="factor-label">Non-redundancy</span>
              <div class="factor-track">
                <div class="factor-fill" style="width: {redundancyFactor * 100}%"></div>
              </div>
              <span class="factor-value">{(redundancyFactor * 100).toFixed(1)}%</span>
            </div>
            <div class="factor">
              <span class="factor-label">Discrimination</span>
              <div class="factor-track">
                <div class="factor-fill" style="width: {discFactor * 100}%"></div>
              </div>
              <span class="factor-value">{(discFactor * 100).toFixed(0)}%</span>
            </div>
            <div class="factor">
              <span class="factor-label">Separation</span>
              <div class="factor-track">
                <div class="factor-fill" style="width: {sepFactor * 100}%"></div>
              </div>
              <span class="factor-value">{(sepFactor * 100).toFixed(0)}%</span>
            </div>
          </div>
        </div>
      </div>

    <!-- FEATURES VIEW -->
    {:else if activeView === 'features'}
      <div class="features-view">
        <div class="features-toolbar">
          <input
            type="text"
            placeholder="Search features..."
            bind:value={featureSearch}
            class="feature-search"
          />
          <select bind:value={featureSortBy} class="sort-select">
            <option value="index">By Index</option>
            <option value="variance-low">Variance (Low first)</option>
            <option value="variance-high">Variance (High first)</option>
          </select>
          <span class="feature-count">{filteredFeatures.length} features</span>
        </div>

        <div class="features-layout">
          <!-- Feature list -->
          <div class="feature-list">
            {#each sortedFeatures.slice(0, 200) as feature (feature.idx)}
              {@const variance = featureVariances[feature.idx] || 0}
              <button
                class="feature-item"
                class:selected={selectedFeatureIdx === feature.idx}
                on:click={() => selectedFeatureIdx = feature.idx}
              >
                <span class="feature-code">{feature.code}</span>
                <span class="feature-desc">{feature.desc}</span>
                <div class="feature-variance-bar">
                  <div
                    class="variance-fill"
                    style="width: {Math.min(100, variance * 400)}%"
                  ></div>
                </div>
              </button>
            {/each}
            {#if filteredFeatures.length > 200}
              <div class="more-note">Showing 200 of {filteredFeatures.length}. Narrow search to see more.</div>
            {/if}
          </div>

          <!-- Feature detail: scores across minds -->
          <div class="feature-detail">
            {#if selectedFeatureIdx !== null && features}
              {@const feat = features[selectedFeatureIdx]}
              <div class="detail-header">
                <h4>{feat.code}</h4>
                <p>{feat.desc}</p>
                <span class="detail-variance">Variance: {(featureVariances[selectedFeatureIdx] || 0).toFixed(4)}</span>
              </div>
              <div class="mind-scores">
                {#each selectedFeatureScores as ms}
                  <div class="mind-score-row">
                    <span class="ms-name">{ms.name}</span>
                    <div class="ms-bar-track">
                      <div
                        class="ms-bar-fill"
                        style="width: {ms.score * 100}%; background: hsl({ms.score * 120}, 70%, 45%)"
                      ></div>
                    </div>
                    <span class="ms-value">{ms.score.toFixed(2)}</span>
                  </div>
                {/each}
              </div>
            {:else}
              <div class="detail-empty">Click a feature to see scores across 64 minds</div>
            {/if}
          </div>
        </div>
      </div>

    <!-- MIND DISTANCE MATRIX VIEW -->
    {:else if activeView === 'distances'}
      <div class="distances-view">
        {#if closestPair && farthestPair}
          <div class="distance-stats">
            <div class="dist-stat closest">
              <span class="dist-label">Closest Pair</span>
              <span class="dist-names">{closestPair.names[0]} / {closestPair.names[1]}</span>
              <span class="dist-value">{closestPair.dist.toFixed(2)}</span>
            </div>
            <div class="dist-stat farthest">
              <span class="dist-label">Farthest Pair</span>
              <span class="dist-names">{farthestPair.names[0]} / {farthestPair.names[1]}</span>
              <span class="dist-value">{farthestPair.dist.toFixed(2)}</span>
            </div>
          </div>
        {/if}

        {#if hoveredCell}
          <div class="hover-info">
            {matrix.minds[hoveredCell.i]} - {matrix.minds[hoveredCell.j]}: {hoveredCell.dist.toFixed(3)}
          </div>
        {/if}

        <div class="heatmap-container">
          <div class="heatmap" style="grid-template-columns: 60px repeat({matrix.minds.length}, 1fr)">
            <!-- Header row -->
            <div class="heatmap-corner"></div>
            {#each matrix.minds as mind, j}
              <div class="heatmap-col-label" title={mind}>
                {shortName(mind)}
              </div>
            {/each}

            <!-- Data rows -->
            {#each matrix.minds as rowMind, i}
              <div class="heatmap-row-label" title={rowMind}>
                {shortName(rowMind)}
              </div>
              {#each matrix.minds as _, j}
                {@const dist = distanceMatrix[i]?.[j] ?? 0}
                {@const isClosest = closestPair && ((i === closestPair.i && j === closestPair.j) || (i === closestPair.j && j === closestPair.i))}
                {@const isFarthest = farthestPair && ((i === farthestPair.i && j === farthestPair.j) || (i === farthestPair.j && j === farthestPair.i))}
                <div
                  class="heatmap-cell"
                  class:diagonal={i === j}
                  class:highlight-closest={isClosest}
                  class:highlight-farthest={isFarthest}
                  style="background: {i === j ? '#0d0d12' : distColor(dist)}"
                  role="presentation"
                  on:mouseenter={() => hoveredCell = { i, j, dist }}
                  on:mouseleave={() => hoveredCell = null}
                ></div>
              {/each}
            {/each}
          </div>
        </div>

        <!-- Color legend -->
        <div class="heatmap-legend">
          <span class="legend-label">Close</span>
          <div class="legend-gradient"></div>
          <span class="legend-label">Far</span>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .genotype-explorer {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .loading-state, .error-state {
    padding: 40px;
    text-align: center;
    color: #666;
  }

  .error-state { color: #f44; }

  /* Sub-nav */
  .sub-nav {
    display: flex;
    gap: 4px;
    background: #0d0d12;
    padding: 4px;
    border-radius: 8px;
    border: 1px solid #1a1a24;
  }

  .sub-nav button {
    flex: 1;
    padding: 8px 12px;
    background: transparent;
    border: none;
    border-radius: 6px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .sub-nav button:hover { color: #ccc; background: #1a1a24; }

  .sub-nav button.active {
    background: rgba(74, 153, 153, 0.15);
    color: #4a9;
  }

  /* Summary View */
  .gauge-section {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 24px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
  }

  .gauge {
    position: relative;
    width: 160px;
    text-align: center;
  }

  .gauge-svg { width: 100%; }

  .gauge-value {
    font-size: 28px;
    font-weight: bold;
    color: #fff;
    font-family: monospace;
    margin-top: -8px;
  }

  .gauge-label {
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .verdict-badge {
    padding: 6px 16px;
    border-radius: 20px;
    border: 1px solid;
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 1px;
  }

  .metrics-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 10px;
  }

  .metric {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 14px;
    text-align: center;
  }

  .metric-value {
    display: block;
    font-size: 18px;
    font-weight: bold;
    color: #4a9;
    font-family: monospace;
  }

  .metric-label {
    display: block;
    font-size: 10px;
    color: #888;
    margin-top: 4px;
    text-transform: uppercase;
  }

  /* Progression */
  .progression-section, .factors-section {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
  }

  .progression-section h3, .factors-section h3 {
    margin: 0 0 12px;
    font-size: 13px;
    color: #888;
  }

  .sparkline {
    display: flex;
    gap: 12px;
    align-items: flex-end;
    height: 100px;
    padding: 8px 0;
  }

  .spark-bar-container {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    height: 100%;
    justify-content: flex-end;
  }

  .spark-bar {
    width: 100%;
    max-width: 40px;
    border-radius: 4px 4px 0 0;
    transition: height 0.3s;
  }

  .spark-label {
    font-size: 10px;
    color: #666;
  }

  .spark-value {
    font-size: 11px;
    font-weight: 600;
    font-family: monospace;
  }

  /* Factors */
  .factor-bars {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .factor {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .factor-label {
    width: 110px;
    font-size: 11px;
    color: #888;
    text-align: right;
    flex-shrink: 0;
  }

  .factor-track {
    flex: 1;
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
  }

  .factor-fill {
    height: 100%;
    background: #4a9;
    border-radius: 4px;
    transition: width 0.3s;
  }

  .factor-value {
    width: 45px;
    font-size: 11px;
    color: #ccc;
    font-family: monospace;
    text-align: right;
  }

  /* Features View */
  .features-toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 12px;
  }

  .feature-search {
    flex: 1;
    padding: 8px 12px;
    background: #12121a;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    color: #ccc;
    font-size: 12px;
    outline: none;
  }

  .feature-search:focus { border-color: #4a9; }

  .sort-select {
    padding: 8px 10px;
    background: #12121a;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    color: #ccc;
    font-size: 12px;
    outline: none;
  }

  .feature-count {
    font-size: 11px;
    color: #666;
    white-space: nowrap;
  }

  .features-layout {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
    min-height: 400px;
  }

  .feature-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
    max-height: 600px;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 4px;
  }

  .feature-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 4px;
    cursor: pointer;
    text-align: left;
    color: #ccc;
    font-size: 11px;
    transition: all 0.1s;
  }

  .feature-item:hover { background: #1a1a24; border-color: #2a2a34; }
  .feature-item.selected { background: rgba(74, 153, 153, 0.15); border-color: #4a9; }

  .feature-code {
    font-family: monospace;
    color: #4a9;
    font-size: 10px;
    width: 140px;
    flex-shrink: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .feature-desc {
    flex: 1;
    color: #888;
    font-size: 10px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .feature-variance-bar {
    width: 40px;
    height: 4px;
    background: #1a1a24;
    border-radius: 2px;
    overflow: hidden;
    flex-shrink: 0;
  }

  .variance-fill {
    height: 100%;
    background: #f84;
    border-radius: 2px;
  }

  .more-note {
    padding: 12px;
    text-align: center;
    font-size: 11px;
    color: #666;
  }

  /* Feature Detail Panel */
  .feature-detail {
    border: 1px solid #1a1a24;
    border-radius: 8px;
    overflow-y: auto;
    max-height: 600px;
  }

  .detail-header {
    padding: 12px;
    border-bottom: 1px solid #1a1a24;
    position: sticky;
    top: 0;
    background: #0d0d12;
    z-index: 1;
  }

  .detail-header h4 {
    margin: 0;
    font-size: 14px;
    color: #4a9;
    font-family: monospace;
  }

  .detail-header p {
    margin: 4px 0 0;
    font-size: 12px;
    color: #888;
  }

  .detail-variance {
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .detail-empty {
    padding: 40px;
    text-align: center;
    color: #666;
    font-size: 13px;
  }

  .mind-scores {
    padding: 4px;
  }

  .mind-score-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 8px;
  }

  .ms-name {
    width: 120px;
    font-size: 10px;
    color: #aaa;
    text-align: right;
    flex-shrink: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ms-bar-track {
    flex: 1;
    height: 6px;
    background: #1a1a24;
    border-radius: 3px;
    overflow: hidden;
  }

  .ms-bar-fill {
    height: 100%;
    border-radius: 3px;
    transition: width 0.2s;
  }

  .ms-value {
    width: 30px;
    font-size: 10px;
    color: #666;
    font-family: monospace;
    text-align: right;
  }

  /* Distance Matrix View */
  .distance-stats {
    display: flex;
    gap: 12px;
    margin-bottom: 12px;
  }

  .dist-stat {
    flex: 1;
    padding: 12px;
    border-radius: 8px;
    border: 1px solid #1a1a24;
    background: #0d0d12;
  }

  .dist-stat.closest { border-color: rgba(74, 153, 153, 0.4); }
  .dist-stat.farthest { border-color: rgba(255, 136, 68, 0.4); }

  .dist-label {
    display: block;
    font-size: 10px;
    color: #888;
    text-transform: uppercase;
    margin-bottom: 4px;
  }

  .dist-names {
    display: block;
    font-size: 12px;
    color: #ccc;
    margin-bottom: 2px;
  }

  .dist-value {
    font-size: 16px;
    font-weight: bold;
    font-family: monospace;
  }

  .dist-stat.closest .dist-value { color: #4a9; }
  .dist-stat.farthest .dist-value { color: #f84; }

  .hover-info {
    padding: 6px 12px;
    background: #1a1a24;
    border-radius: 6px;
    font-size: 12px;
    color: #ccc;
    text-align: center;
    margin-bottom: 8px;
    font-family: monospace;
    min-height: 28px;
  }

  .heatmap-container {
    overflow: auto;
    border: 1px solid #1a1a24;
    border-radius: 8px;
  }

  .heatmap {
    display: grid;
    gap: 1px;
    min-width: 700px;
  }

  .heatmap-corner {
    background: #0d0d12;
  }

  .heatmap-col-label, .heatmap-row-label {
    font-size: 7px;
    color: #666;
    display: flex;
    align-items: center;
    padding: 1px 2px;
    overflow: hidden;
    background: #0d0d12;
  }

  .heatmap-col-label {
    justify-content: center;
    writing-mode: vertical-rl;
    text-orientation: mixed;
    height: 50px;
  }

  .heatmap-row-label {
    justify-content: flex-end;
  }

  .heatmap-cell {
    aspect-ratio: 1;
    min-width: 6px;
    min-height: 6px;
    transition: opacity 0.1s;
  }

  .heatmap-cell:hover { opacity: 0.7; }
  .heatmap-cell.diagonal { background: #0d0d12 !important; }

  .heatmap-cell.highlight-closest {
    outline: 2px solid #4a9;
    outline-offset: -1px;
    z-index: 1;
  }

  .heatmap-cell.highlight-farthest {
    outline: 2px solid #f84;
    outline-offset: -1px;
    z-index: 1;
  }

  .heatmap-legend {
    display: flex;
    align-items: center;
    gap: 8px;
    justify-content: center;
    margin-top: 8px;
  }

  .legend-label {
    font-size: 10px;
    color: #888;
  }

  .legend-gradient {
    width: 120px;
    height: 8px;
    border-radius: 4px;
    background: linear-gradient(to right, rgb(0, 255, 80), rgb(255, 255, 0), rgb(255, 0, 0));
  }

  @media (max-width: 768px) {
    .metrics-grid { grid-template-columns: repeat(2, 1fr); }
    .features-layout { grid-template-columns: 1fr; }
    .distance-stats { flex-direction: column; }
  }
</style>
