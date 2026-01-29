<script>
  /**
   * EmergentMindVisuals.svelte
   *
   * Genius Matrix: 64 minds × 64 dimensions
   * A semantic index of famous thinkers with heuristic embeddings.
   */

  import { onMount } from 'svelte';
  import {
    geniusStats,
    geniusGetDimensions,
    geniusGetMinds,
    geniusGetMatrix,
    geniusQuery
  } from '../lib/api.js';
  import Matrix3DViewer from './visuals/Matrix3DViewer.svelte';
  import VectorDetail from './visuals/VectorDetail.svelte';
  import SpecialtyDimensionMap from './visuals/SpecialtyDimensionMap.svelte';

  // View tabs
  let activeTab = 'protocol'; // protocol, matrix, minds, query, projection, detail

  // Data
  let dimensions = [];
  let minds = [];
  let matrix = [];
  let stats = null;

  // Query state
  let queryWeights = {};
  let queryResults = [];

  // Selected mind
  let selectedMind = null;

  // Loading
  let loading = true;
  let error = null;

  // Derived
  $: mindLabels = minds.map(m => m.name.split(' ').pop());
  $: dimensionLabels = dimensions.map(d => d.name.replace(/_/g, ' ').slice(0, 12));

  onMount(async () => {
    await loadData();
  });

  async function loadData() {
    loading = true;
    error = null;
    try {
      const [s, d, m, mat] = await Promise.all([
        geniusStats(),
        geniusGetDimensions(),
        geniusGetMinds(),
        geniusGetMatrix()
      ]);
      stats = s;
      dimensions = d || [];
      minds = m || [];
      matrix = mat || [];
      loading = false;
    } catch (e) {
      error = String(e);
      loading = false;
    }
  }

  async function runQuery() {
    try {
      queryResults = await geniusQuery(queryWeights, 10);
    } catch (e) {
      console.error('Query failed:', e);
    }
  }

  function handleCellSelect(event) {
    const { row } = event.detail;
    if (row < minds.length) {
      selectedMind = minds[row];
      activeTab = 'detail';
    }
  }

  function setQueryDimension(dimName, value) {
    if (value > 0) {
      queryWeights[dimName] = value;
    } else {
      delete queryWeights[dimName];
    }
    queryWeights = queryWeights;
  }

  function clearQuery() {
    queryWeights = {};
    queryResults = [];
  }

  function selectMind(mind) {
    selectedMind = mind;
    activeTab = 'detail';
  }
</script>

<div class="container">
  <!-- Tab Bar -->
  <div class="tab-bar">
    <button class:active={activeTab === 'protocol'} on:click={() => activeTab = 'protocol'}>
      Protocol
    </button>
    <button class:active={activeTab === 'matrix'} on:click={() => activeTab = 'matrix'}>
      Matrix ({stats?.num_minds || 0}×{stats?.num_dimensions || 0})
    </button>
    <button class:active={activeTab === 'minds'} on:click={() => activeTab = 'minds'}>
      Minds ({minds.length})
    </button>
    <button class:active={activeTab === 'query'} on:click={() => activeTab = 'query'}>
      Query
    </button>
    <button class:active={activeTab === 'projection'} on:click={() => activeTab = 'projection'}>
      Projection
    </button>
    {#if selectedMind}
      <button class:active={activeTab === 'detail'} on:click={() => activeTab = 'detail'}>
        {selectedMind.name.split(' ').pop()}
      </button>
    {/if}
  </div>

  <!-- Content -->
  <div class="content">
    {#if loading}
      <div class="center-msg">
        <div class="spinner"></div>
        <p>Loading Genius Matrix...</p>
      </div>
    {:else if error}
      <div class="center-msg error">
        <p>Error: {error}</p>
        <button on:click={loadData}>Retry</button>
      </div>

    {:else if activeTab === 'protocol'}
      <!-- PROTOCOL TAB -->
      <div class="protocol-view">
        <h1>Genius Matrix Protocol</h1>

        <div class="protocol-section">
          <h2>1. What Is This?</h2>
          <p>A <strong>64 minds × 64 dimensions</strong> semantic index of famous thinkers.</p>
          <ul>
            <li><strong>64 Minds</strong>: Einstein, Feynman, Turing, Hinton, etc.</li>
            <li><strong>64 Dimensions</strong>: Cognitive traits that characterize genius</li>
            <li><strong>Heuristic Weights</strong>: Initial guesses (0.0-1.0) for how much each mind exhibits each dimension</li>
          </ul>
        </div>

        <div class="protocol-section">
          <h2>2. The Dimensions (64 total)</h2>
          <div class="dim-categories">
            <div class="dim-cat">
              <h3>Cognitive Style (0-15)</h3>
              <p>mathematical_rigor, visual_spatial, first_principles, analogical, systems_thinking, abstract_concrete, synthetic_analytic, divergent_convergent, intuitive_deliberate, pattern_recognition, mental_simulation, probabilistic, temporal_reasoning, counterfactual, meta_cognitive, embodied</p>
            </div>
            <div class="dim-cat">
              <h3>Domain Expertise (16-31)</h3>
              <p>physics_depth, mathematics_depth, computer_science, neuroscience, philosophy, biology, engineering, psychology, economics, art_aesthetics, language_linguistics, history, chemistry, information_theory, complexity_science, cross_disciplinary</p>
            </div>
            <div class="dim-cat">
              <h3>Methodology (32-47)</h3>
              <p>experimental, formal_proof, simulation, observation, invention, critique, synthesis, simplification, formalization, iteration, collaboration, documentation, questioning, contrarian, risk_taking, persistence</p>
            </div>
            <div class="dim-cat">
              <h3>Communication & Impact (48-63)</h3>
              <p>clarity, technical_writing, storytelling, teaching, inspiration, debate, popularization, mentorship, institution_building, paradigm_shifting, practical_impact, aesthetic_impact, ethical_consideration, humility, humor, provocation</p>
            </div>
          </div>
        </div>

        <div class="protocol-section">
          <h2>3. Calibration Goal</h2>
          <p>The heuristic weights are <strong>guesses</strong>. The goal is to calibrate them through iteration:</p>
          <ol>
            <li><strong>Query Test</strong>: Set dimension weights → Does the expected mind appear in results?</li>
            <li><strong>Adjust</strong>: If query for "visual_spatial + first_principles + teaching" doesn't return Feynman #1, adjust his embedding</li>
            <li><strong>Validate</strong>: Run multiple queries to ensure the matrix is coherent</li>
          </ol>
        </div>

        <div class="protocol-section">
          <h2>4. How To Use</h2>
          <div class="how-to">
            <div class="step">
              <span class="step-num">1</span>
              <div>
                <strong>Matrix Tab</strong>
                <p>See the full 64×64 matrix visualization. Each bar is a weight.</p>
              </div>
            </div>
            <div class="step">
              <span class="step-num">2</span>
              <div>
                <strong>Minds Tab</strong>
                <p>Browse all 64 minds with their domains and eras.</p>
              </div>
            </div>
            <div class="step">
              <span class="step-num">3</span>
              <div>
                <strong>Query Tab</strong>
                <p>Set dimension weights and find matching minds. Test if the right minds come up.</p>
              </div>
            </div>
            <div class="step">
              <span class="step-num">4</span>
              <div>
                <strong>Detail View</strong>
                <p>Click any mind to see their full dimensional profile.</p>
              </div>
            </div>
          </div>
        </div>

        <div class="protocol-section">
          <h2>5. Current Status</h2>
          <div class="status-grid">
            <div class="status-item">
              <span class="label">Minds</span>
              <span class="value">{stats?.num_minds || 0}</span>
            </div>
            <div class="status-item">
              <span class="label">Dimensions</span>
              <span class="value">{stats?.num_dimensions || 0}</span>
            </div>
            <div class="status-item">
              <span class="label">Version</span>
              <span class="value">v{stats?.version || 1}</span>
            </div>
            <div class="status-item">
              <span class="label">Status</span>
              <span class="value highlight">Needs Calibration</span>
            </div>
          </div>
        </div>
      </div>

    {:else if activeTab === 'matrix'}
      <!-- MATRIX TAB -->
      <Matrix3DViewer
        data={matrix}
        title="Genius Matrix ({minds.length} minds × {dimensions.length} dimensions)"
        rowLabels={mindLabels}
        colLabels={dimensionLabels}
        colorScheme="sequential"
        on:cellSelect={handleCellSelect}
      />

    {:else if activeTab === 'minds'}
      <!-- MINDS TAB -->
      <div class="minds-view">
        <div class="minds-header">
          <h2>All {minds.length} Minds</h2>
          <p>Click any mind to see their dimensional profile</p>
        </div>
        <div class="minds-grid">
          {#each minds as mind, i}
            <button class="mind-card" on:click={() => selectMind(mind)}>
              <span class="mind-num">#{i + 1}</span>
              <div class="mind-info">
                <span class="mind-name">{mind.name}</span>
                <span class="mind-era">{mind.era}</span>
                <div class="mind-domains">
                  {#each mind.domain as d}
                    <span class="domain-tag">{d}</span>
                  {/each}
                </div>
              </div>
            </button>
          {/each}
        </div>
      </div>

    {:else if activeTab === 'query'}
      <!-- QUERY TAB -->
      <div class="query-view">
        <div class="query-panel">
          <h3>Set Dimension Weights</h3>
          <p class="query-hint">Adjust sliders to find minds that match the profile</p>

          <div class="dim-groups">
            {#each ['Cognitive (0-15)', 'Domain (16-31)', 'Method (32-47)', 'Impact (48-63)'] as group, gi}
              <div class="dim-group">
                <h4>{group}</h4>
                {#each dimensions.slice(gi * 16, (gi + 1) * 16) as dim}
                  <div class="dim-slider">
                    <label for="dim-{dim.name}" title={dim.description}>{dim.name.replace(/_/g, ' ')}</label>
                    <input
                      id="dim-{dim.name}"
                      type="range"
                      min="0"
                      max="100"
                      value={(queryWeights[dim.name] || 0) * 100}
                      on:input={(e) => setQueryDimension(dim.name, e.target.value / 100)}
                    />
                    <span class="dim-val">{((queryWeights[dim.name] || 0) * 100).toFixed(0)}%</span>
                  </div>
                {/each}
              </div>
            {/each}
          </div>

          <div class="query-actions">
            <button class="primary" on:click={runQuery}>Find Minds</button>
            <button class="secondary" on:click={clearQuery}>Clear</button>
          </div>
        </div>

        <div class="results-panel">
          <h3>Results</h3>
          {#if queryResults.length === 0}
            <p class="no-results">Set dimension weights and click "Find Minds"</p>
          {:else}
            <div class="results-list">
              {#each queryResults as result, i}
                <button class="result-card" on:click={() => selectMind(result)}>
                  <span class="rank">#{i + 1}</span>
                  <div class="result-info">
                    <span class="result-name">{result.name}</span>
                    <span class="result-domains">{result.domain.join(', ')}</span>
                  </div>
                  <span class="result-score">{(result.similarity * 100).toFixed(1)}%</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      </div>

    {:else if activeTab === 'projection'}
      <!-- PROJECTION TAB: Specialty-Dimension Map -->
      <div class="projection-view">
        <SpecialtyDimensionMap />
      </div>

    {:else if activeTab === 'detail' && selectedMind}
      <!-- DETAIL TAB -->
      <div class="detail-view">
        <div class="detail-header">
          <h2>{selectedMind.name}</h2>
          <p class="detail-meta">{selectedMind.era} | {selectedMind.domain.join(', ')}</p>
        </div>

        <div class="detail-vector">
          <VectorDetail values={selectedMind.embedding} name="Dimensional Profile" />
        </div>

        <div class="detail-dims">
          <h3>Top 15 Dimensions</h3>
          <div class="top-dims">
            {#each selectedMind.embedding
              .map((v, i) => ({ value: v, dim: dimensions[i] }))
              .sort((a, b) => b.value - a.value)
              .slice(0, 15) as item}
              <div class="top-dim">
                <span class="dim-name">{item.dim?.name?.replace(/_/g, ' ') || '?'}</span>
                <div class="dim-bar-bg">
                  <div class="dim-bar" style="width: {item.value * 100}%"></div>
                </div>
                <span class="dim-val">{(item.value * 100).toFixed(0)}%</span>
              </div>
            {/each}
          </div>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .container {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: #08080c;
    overflow: hidden;
  }

  /* Tab Bar */
  .tab-bar {
    display: flex;
    gap: 4px;
    padding: 8px 16px;
    background: #0d0d12;
    border-bottom: 1px solid #1a1a24;
    flex-shrink: 0;
  }

  .tab-bar button {
    padding: 8px 16px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 4px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .tab-bar button:hover {
    background: #252530;
    color: #ccc;
  }

  .tab-bar button.active {
    background: rgba(255, 136, 68, 0.2);
    border-color: #f84;
    color: #f84;
  }

  /* Content */
  .content {
    flex: 1;
    overflow: auto;
    min-height: 0;
  }

  .center-msg {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    gap: 16px;
    color: #666;
  }

  .center-msg.error p { color: #f66; }

  .spinner {
    width: 32px;
    height: 32px;
    border: 3px solid #2a2a34;
    border-top-color: #f84;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin { to { transform: rotate(360deg); } }

  /* Protocol View */
  .protocol-view {
    padding: 32px;
    max-width: 900px;
    margin: 0 auto;
  }

  .protocol-view h1 {
    font-size: 24px;
    color: #f84;
    margin: 0 0 32px 0;
    text-align: center;
  }

  .protocol-section {
    margin-bottom: 32px;
    padding: 20px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
  }

  .protocol-section h2 {
    font-size: 16px;
    color: #f84;
    margin: 0 0 12px 0;
  }

  .protocol-section p {
    color: #aaa;
    font-size: 13px;
    line-height: 1.6;
    margin: 0 0 12px 0;
  }

  .protocol-section ul, .protocol-section ol {
    margin: 0;
    padding-left: 20px;
    color: #888;
    font-size: 13px;
    line-height: 1.8;
  }

  .protocol-section strong {
    color: #ccc;
  }

  .dim-categories {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
  }

  .dim-cat {
    padding: 12px;
    background: #1a1a24;
    border-radius: 6px;
  }

  .dim-cat h3 {
    font-size: 11px;
    color: #f84;
    margin: 0 0 8px 0;
    text-transform: uppercase;
  }

  .dim-cat p {
    font-size: 10px;
    color: #666;
    line-height: 1.6;
    margin: 0;
    font-family: monospace;
  }

  .how-to {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .step {
    display: flex;
    gap: 12px;
    align-items: flex-start;
  }

  .step-num {
    width: 28px;
    height: 28px;
    background: #f84;
    color: #000;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: bold;
    font-size: 14px;
    flex-shrink: 0;
  }

  .step strong {
    display: block;
    color: #ccc;
    margin-bottom: 4px;
  }

  .step p {
    margin: 0;
    font-size: 12px;
    color: #888;
  }

  .status-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
  }

  .status-item {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px;
    background: #1a1a24;
    border-radius: 6px;
    text-align: center;
  }

  .status-item .label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .status-item .value {
    font-size: 18px;
    color: #f84;
    font-weight: bold;
    font-family: monospace;
  }

  .status-item .value.highlight {
    font-size: 12px;
    color: #fa0;
  }

  /* Minds View */
  .minds-view {
    padding: 24px;
  }

  .minds-header {
    margin-bottom: 20px;
  }

  .minds-header h2 {
    font-size: 18px;
    color: #f84;
    margin: 0 0 4px 0;
  }

  .minds-header p {
    font-size: 12px;
    color: #666;
    margin: 0;
  }

  .minds-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 12px;
  }

  .mind-card {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
    text-align: left;
  }

  .mind-card:hover {
    background: #252530;
    border-color: #f84;
  }

  .mind-num {
    font-size: 11px;
    color: #555;
    font-family: monospace;
    min-width: 24px;
  }

  .mind-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .mind-name {
    font-size: 13px;
    color: #ccc;
    font-weight: 500;
  }

  .mind-era {
    font-size: 10px;
    color: #666;
  }

  .mind-domains {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 4px;
  }

  .domain-tag {
    font-size: 9px;
    padding: 2px 6px;
    background: #2a2a34;
    border-radius: 3px;
    color: #888;
  }

  /* Query View */
  .query-view {
    display: flex;
    height: 100%;
    overflow: hidden;
  }

  .query-panel {
    width: 400px;
    padding: 20px;
    border-right: 1px solid #1a1a24;
    overflow-y: auto;
  }

  .query-panel h3 {
    font-size: 14px;
    color: #f84;
    margin: 0 0 4px 0;
  }

  .query-hint {
    font-size: 11px;
    color: #666;
    margin: 0 0 16px 0;
  }

  .dim-groups {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .dim-group h4 {
    font-size: 10px;
    color: #888;
    text-transform: uppercase;
    margin: 0 0 8px 0;
    padding-bottom: 4px;
    border-bottom: 1px solid #2a2a34;
  }

  .dim-slider {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 4px;
  }

  .dim-slider label {
    width: 100px;
    font-size: 10px;
    color: #666;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dim-slider input[type="range"] {
    flex: 1;
    height: 4px;
    -webkit-appearance: none;
    background: #2a2a34;
    border-radius: 2px;
  }

  .dim-slider input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 12px;
    height: 12px;
    background: #f84;
    border-radius: 50%;
    cursor: pointer;
  }

  .dim-slider .dim-val {
    width: 32px;
    text-align: right;
    font-size: 10px;
    color: #f84;
    font-family: monospace;
  }

  .query-actions {
    display: flex;
    gap: 8px;
    margin-top: 20px;
  }

  .query-actions button {
    flex: 1;
    padding: 10px;
    border: none;
    border-radius: 4px;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.15s;
  }

  .query-actions .primary {
    background: #f84;
    color: #000;
  }

  .query-actions .primary:hover {
    background: #fa6;
  }

  .query-actions .secondary {
    background: #2a2a34;
    color: #888;
  }

  .query-actions .secondary:hover {
    background: #3a3a44;
    color: #ccc;
  }

  .results-panel {
    flex: 1;
    padding: 20px;
    overflow-y: auto;
  }

  .results-panel h3 {
    font-size: 14px;
    color: #888;
    margin: 0 0 16px 0;
  }

  .no-results {
    color: #555;
    font-style: italic;
    font-size: 12px;
  }

  .results-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .result-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
    text-align: left;
  }

  .result-card:hover {
    background: #252530;
    border-color: #f84;
  }

  .rank {
    font-size: 14px;
    font-weight: bold;
    color: #f84;
    width: 28px;
  }

  .result-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .result-name {
    font-size: 13px;
    color: #ccc;
    font-weight: 500;
  }

  .result-domains {
    font-size: 10px;
    color: #666;
  }

  .result-score {
    font-size: 16px;
    font-weight: bold;
    color: #4a9;
    font-family: monospace;
  }

  /* Detail View */
  .detail-view {
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 20px;
    height: 100%;
    overflow: auto;
  }

  .detail-header h2 {
    font-size: 24px;
    color: #f84;
    margin: 0 0 4px 0;
  }

  .detail-meta {
    font-size: 13px;
    color: #888;
    margin: 0;
  }

  .detail-vector {
    height: 200px;
    min-height: 200px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    overflow: hidden;
  }

  .detail-dims {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
  }

  .detail-dims h3 {
    font-size: 13px;
    color: #888;
    margin: 0 0 16px 0;
  }

  .top-dims {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .top-dim {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .top-dim .dim-name {
    width: 140px;
    font-size: 12px;
    color: #aaa;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dim-bar-bg {
    flex: 1;
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
  }

  .dim-bar {
    height: 100%;
    background: linear-gradient(90deg, #f84 0%, #fa6 100%);
    border-radius: 4px;
  }

  .top-dim .dim-val {
    width: 40px;
    text-align: right;
    font-size: 12px;
    color: #f84;
    font-family: monospace;
  }

  /* Projection View */
  .projection-view {
    height: 100%;
    overflow: hidden;
  }

  .projection-view :global(.container) {
    height: 100%;
  }
</style>
