<script>
  /**
   * EmergentCapabilities - Visualizes model's evolving capabilities
   * Derived from learned dimensions grouped into logical clusters
   */
  export let modelStats = null;
  export let dimensions = [];
  export let concepts = [];

  // Cluster definitions by dimension index ranges
  const clusters = [
    { name: 'Cognitive', range: [0, 15], color: '#4a9' },
    { name: 'Domain', range: [16, 31], color: '#f84' },
    { name: 'Methodology', range: [32, 47], color: '#84f' },
    { name: 'Impact', range: [48, 63], color: '#fa4' }
  ];

  // Calculate cluster averages from dimensions
  function getClusterScore(dims, [start, end]) {
    const clusterDims = dims.filter((_, i) => i >= start && i <= end);
    if (clusterDims.length === 0) return 0;
    const total = clusterDims.reduce((sum, d) => sum + (d.confidence || d.da_accumulator || 0), 0);
    return total / clusterDims.length;
  }

  // Get top N dimensions by confidence
  function getTopDimensions(dims, n = 5) {
    return [...dims]
      .sort((a, b) => (b.confidence || b.da_accumulator || 0) - (a.confidence || a.da_accumulator || 0))
      .slice(0, n);
  }

  $: clusterScores = clusters.map(c => ({
    ...c,
    score: getClusterScore(dimensions, c.range)
  }));

  $: topDimensions = getTopDimensions(dimensions, 5);
</script>

<div class="capabilities">
  <header class="cap-header">
    <h3>Model Capabilities</h3>
    <p class="subtitle">Tracking emergent specializations</p>
  </header>

  <section class="clusters">
    <h4>Capability Clusters</h4>
    {#each clusterScores as cluster}
      <div class="cluster-row">
        <span class="cluster-name" style="color: {cluster.color}">{cluster.name}</span>
        <div class="progress-track">
          <div
            class="progress-fill"
            style="width: {Math.min(cluster.score * 100, 100)}%; background: {cluster.color}"
          ></div>
        </div>
        <span class="cluster-score">{(cluster.score * 100).toFixed(0)}%</span>
      </div>
    {/each}
  </section>

  <section class="strengths">
    <h4>Top Dimension Strengths</h4>
    {#if topDimensions.length === 0}
      <p class="empty">No dimensions learned yet</p>
    {:else}
      {#each topDimensions as dim, i}
        <div class="strength-row">
          <span class="rank">#{i + 1}</span>
          <span class="dim-name">{dim.name?.replace(/_/g, ' ') || `Dimension ${dim.index || i}`}</span>
          <span class="dim-value">{((dim.confidence || dim.da_accumulator || 0) * 100).toFixed(1)}%</span>
        </div>
      {/each}
    {/if}
  </section>

  <div class="summary">
    <span class="stat">{dimensions.length} dims</span>
    <span class="stat">{concepts.length} concepts</span>
    <span class="stat">{modelStats?.turn_count || 0} turns</span>
  </div>
</div>

<style>
  .capabilities {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
  }

  .cap-header {
    margin-bottom: 16px;
  }

  .cap-header h3 {
    margin: 0;
    font-size: 14px;
    color: #4a9;
  }

  .subtitle {
    margin: 4px 0 0;
    font-size: 11px;
    color: #666;
  }

  section {
    margin-bottom: 16px;
  }

  section h4 {
    margin: 0 0 10px;
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .cluster-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }

  .cluster-name {
    width: 80px;
    font-size: 12px;
    font-weight: 500;
  }

  .progress-track {
    flex: 1;
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    border-radius: 4px;
    transition: width 0.3s ease;
  }

  .cluster-score {
    width: 40px;
    font-size: 11px;
    color: #ccc;
    text-align: right;
    font-family: monospace;
  }

  .strength-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px;
    background: #1a1a24;
    border-radius: 4px;
    margin-bottom: 4px;
  }

  .rank {
    width: 24px;
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .dim-name {
    flex: 1;
    font-size: 12px;
    color: #ccc;
    text-transform: capitalize;
  }

  .dim-value {
    font-size: 12px;
    color: #4a9;
    font-family: monospace;
    font-weight: 500;
  }

  .empty {
    font-size: 11px;
    color: #666;
    font-style: italic;
    text-align: center;
    padding: 12px;
  }

  .summary {
    display: flex;
    justify-content: center;
    gap: 16px;
    padding-top: 12px;
    border-top: 1px solid #1a1a24;
  }

  .stat {
    font-size: 10px;
    color: #666;
  }
</style>
