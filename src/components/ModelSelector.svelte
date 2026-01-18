<script>
  /**
   * ModelSelector - Display and select from available Llama models
   * Shows full specifications, layer zones, and training recommendations
   */

  import { MODELS, MODEL_COMPARISON, EXPERIMENT_RECOMMENDATIONS, getLayerZones } from '../lib/models.js';
  import { writable } from 'svelte/store';

  export let onSelect = () => {};

  let selectedModel = '3B';
  let showDetails = true;

  $: model = MODELS[selectedModel];
  $: zones = model?.layerZones || {};
  $: recommendations = EXPERIMENT_RECOMMENDATIONS[selectedModel];
</script>

<div class="model-selector">
  <header class="header">
    <h2>Llama Models for Socratic Finetuning</h2>
    <p class="subtitle">Select a model to view specifications and begin experiments</p>
  </header>

  <!-- Model Cards -->
  <div class="model-cards">
    {#each Object.entries(MODELS) as [id, m]}
      <div
        class="model-card"
        class:selected={selectedModel === id}
        style="--accent-color: {m.color}"
        on:click={() => { selectedModel = id; onSelect(id); }}
        role="button"
        tabindex="0"
        on:keypress={(e) => e.key === 'Enter' && (selectedModel = id)}
      >
        <div class="card-header">
          <span class="model-name">{m.name}</span>
          <span class="params">{m.parameters}</span>
        </div>

        <div class="card-body">
          <div class="stat">
            <span class="label">Layers</span>
            <span class="value">{m.architecture.layers}</span>
          </div>
          <div class="stat">
            <span class="label">KV Heads</span>
            <span class="value">{m.architecture.kvHeads}</span>
          </div>
          <div class="stat">
            <span class="label">Head Dim</span>
            <span class="value">{m.architecture.headDim}</span>
          </div>
          <div class="stat">
            <span class="label">Released</span>
            <span class="value">{m.releaseDate}</span>
          </div>
        </div>

        <div class="card-footer">
          <span class="speed">{m.qualities.speed}</span>
          <span class="use-case">{m.qualities.useCase.split(',')[0]}</span>
        </div>
      </div>
    {/each}
  </div>

  <!-- Selected Model Details -->
  {#if model}
    <div class="model-details">
      <div class="details-header">
        <h3>{model.fullName}</h3>
        <button class="toggle-btn" on:click={() => showDetails = !showDetails}>
          {showDetails ? 'Hide Details' : 'Show Details'}
        </button>
      </div>

      {#if showDetails}
        <!-- Architecture Section -->
        <section class="section">
          <h4>Architecture</h4>
          <div class="specs-grid">
            <div class="spec">
              <span class="spec-label">Total Layers</span>
              <span class="spec-value">{model.architecture.layers}</span>
            </div>
            <div class="spec">
              <span class="spec-label">KV Heads</span>
              <span class="spec-value">{model.architecture.kvHeads}</span>
            </div>
            <div class="spec">
              <span class="spec-label">Head Dimension</span>
              <span class="spec-value">{model.architecture.headDim}</span>
            </div>
            <div class="spec">
              <span class="spec-label">Hidden Size</span>
              <span class="spec-value">{model.architecture.hiddenSize}</span>
            </div>
            <div class="spec">
              <span class="spec-label">Vocabulary</span>
              <span class="spec-value">{model.architecture.vocabSize.toLocaleString()}</span>
            </div>
            <div class="spec">
              <span class="spec-label">Model ID</span>
              <span class="spec-value mono">{model.id}</span>
            </div>
          </div>
        </section>

        <!-- KV Cache Section -->
        <section class="section">
          <h4>KV Cache Memory</h4>
          <div class="cache-table">
            <div class="cache-row header">
              <span>Context</span>
              <span>Cache Size</span>
            </div>
            <div class="cache-row">
              <span>2K tokens</span>
              <span>{model.kvCache.sizeAt2K}</span>
            </div>
            <div class="cache-row">
              <span>4K tokens</span>
              <span>{model.kvCache.sizeAt4K}</span>
            </div>
            <div class="cache-row">
              <span>8K tokens</span>
              <span>{model.kvCache.sizeAt8K}</span>
            </div>
          </div>
        </section>

        <!-- Layer Zones Section -->
        <section class="section">
          <h4>Neurotransmitter Layer Zones</h4>
          <div class="layer-visualization">
            {#each Object.entries(zones) as [zone, range]}
              {@const width = ((range.end - range.start) / model.architecture.layers) * 100}
              {@const left = (range.start / model.architecture.layers) * 100}
              <div
                class="zone-bar {zone}"
                style="width: {width}%; left: {left}%"
                title="{zone.toUpperCase()}: Layers {range.start}-{range.end}"
              >
                <span class="zone-label">{zone.toUpperCase()}</span>
              </div>
            {/each}
          </div>
          <div class="zone-legend">
            <div class="legend-item glu"><span class="dot"></span> Glutamate (Raw)</div>
            <div class="legend-item gaba"><span class="dot"></span> GABA (Inhibition)</div>
            <div class="legend-item ach"><span class="dot"></span> ACh (Learning)</div>
            <div class="legend-item ne"><span class="dot"></span> NE (Amplification)</div>
            <div class="legend-item dopamine"><span class="dot"></span> DA (Output)</div>
          </div>
          <div class="zone-details">
            {#each Object.entries(zones) as [zone, range]}
              <div class="zone-detail">
                <span class="zone-name">{zone.toUpperCase()}</span>
                <span class="zone-range">Layers {range.start}-{range.end}</span>
                <span class="zone-desc">{range.description}</span>
              </div>
            {/each}
          </div>
        </section>

        <!-- Qualities Section -->
        <section class="section">
          <h4>Training Characteristics</h4>
          <div class="qualities-grid">
            <div class="quality">
              <span class="q-label">Speed</span>
              <span class="q-value">{model.qualities.speed}</span>
            </div>
            <div class="quality">
              <span class="q-label">Memory</span>
              <span class="q-value">{model.qualities.memory}</span>
            </div>
            <div class="quality">
              <span class="q-label">Reasoning</span>
              <span class="q-value">{model.qualities.reasoning}</span>
            </div>
            <div class="quality">
              <span class="q-label">Metacognition</span>
              <span class="q-value">{model.qualities.metacognition}</span>
            </div>
          </div>
          <div class="use-case-full">
            <strong>Best For:</strong> {model.qualities.useCase}
          </div>
        </section>

        <!-- Training Notes -->
        <section class="section">
          <h4>Training Notes</h4>
          <ul class="notes-list">
            {#each model.trainingNotes as note}
              <li>{note}</li>
            {/each}
          </ul>
        </section>

        <!-- Experiment Recommendations -->
        {#if recommendations}
          <section class="section">
            <h4>Recommended Experiments</h4>
            <div class="exp-recommendations">
              <div class="exp-group recommended">
                <span class="exp-label">Recommended</span>
                <span class="exp-list">{recommendations.recommended.join(', ') || 'None'}</span>
              </div>
              <div class="exp-group suitable">
                <span class="exp-label">Suitable</span>
                <span class="exp-list">{recommendations.suitable.join(', ') || 'None'}</span>
              </div>
              <div class="exp-group not-recommended">
                <span class="exp-label">Not Recommended</span>
                <span class="exp-list">{recommendations.notRecommended.join(', ') || 'None'}</span>
              </div>
            </div>
            <p class="exp-reason">{recommendations.reason}</p>
          </section>
        {/if}
      {/if}
    </div>
  {/if}

  <!-- Comparison Table -->
  <div class="comparison-section">
    <h3>Model Comparison</h3>
    <table class="comparison-table">
      <thead>
        <tr>
          <th>Feature</th>
          <th>1B</th>
          <th>3B</th>
          <th>70B</th>
        </tr>
      </thead>
      <tbody>
        {#each MODEL_COMPARISON as row}
          <tr>
            <td class="feature">{row.feature}</td>
            <td>{row['1B']}</td>
            <td>{row['3B']}</td>
            <td>{row['70B']}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</div>

<style>
  .model-selector {
    padding: 20px;
    max-width: 1200px;
    margin: 0 auto;
  }

  .header {
    margin-bottom: 24px;
  }

  .header h2 {
    margin: 0 0 8px 0;
    color: #fff;
    font-size: 24px;
  }

  .subtitle {
    color: #888;
    margin: 0;
  }

  /* Model Cards */
  .model-cards {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 16px;
    margin-bottom: 24px;
  }

  .model-card {
    background: #0d0d12;
    border: 2px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .model-card:hover {
    border-color: #333;
    transform: translateY(-2px);
  }

  .model-card.selected {
    border-color: var(--accent-color);
    background: rgba(74, 153, 153, 0.05);
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
    padding-bottom: 12px;
    border-bottom: 1px solid #1a1a24;
  }

  .model-name {
    font-size: 16px;
    font-weight: bold;
    color: #fff;
  }

  .params {
    font-size: 14px;
    color: var(--accent-color, #4a9);
    font-weight: bold;
  }

  .card-body {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 12px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .stat .label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .stat .value {
    font-size: 14px;
    color: #ccc;
    font-family: monospace;
  }

  .card-footer {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: #888;
  }

  .speed {
    color: var(--accent-color, #4a9);
  }

  /* Model Details */
  .model-details {
    background: #0a0a0f;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 20px;
    margin-bottom: 24px;
  }

  .details-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 20px;
  }

  .details-header h3 {
    margin: 0;
    color: #fff;
  }

  .toggle-btn {
    padding: 6px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    cursor: pointer;
    font-size: 12px;
  }

  .section {
    margin-bottom: 24px;
    padding-bottom: 24px;
    border-bottom: 1px solid #1a1a24;
  }

  .section:last-child {
    margin-bottom: 0;
    padding-bottom: 0;
    border-bottom: none;
  }

  .section h4 {
    margin: 0 0 12px 0;
    color: #4a9;
    font-size: 14px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .specs-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }

  .spec {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .spec-label {
    font-size: 11px;
    color: #666;
  }

  .spec-value {
    font-size: 16px;
    color: #fff;
  }

  .spec-value.mono {
    font-family: monospace;
    font-size: 11px;
    color: #888;
  }

  /* Cache Table */
  .cache-table {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .cache-row {
    display: flex;
    justify-content: space-between;
    padding: 8px 12px;
    background: #0d0d12;
    border-radius: 4px;
  }

  .cache-row.header {
    background: #1a1a24;
    font-weight: bold;
    color: #888;
  }

  /* Layer Visualization */
  .layer-visualization {
    position: relative;
    height: 40px;
    background: #1a1a24;
    border-radius: 4px;
    margin-bottom: 12px;
    overflow: hidden;
  }

  .zone-bar {
    position: absolute;
    top: 0;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 10px;
    font-weight: bold;
    color: #000;
    opacity: 0.9;
  }

  .zone-bar.glutamate { background: #fff; }
  .zone-bar.gaba { background: #4169E1; color: #fff; }
  .zone-bar.ach { background: #32CD32; }
  .zone-bar.ne { background: #DC143C; color: #fff; }
  .zone-bar.dopamine { background: #FFD700; }

  .zone-label {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    padding: 0 4px;
  }

  .zone-legend {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
    margin-bottom: 12px;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: #888;
  }

  .legend-item .dot {
    width: 12px;
    height: 12px;
    border-radius: 2px;
  }

  .legend-item.glu .dot { background: #fff; }
  .legend-item.gaba .dot { background: #4169E1; }
  .legend-item.ach .dot { background: #32CD32; }
  .legend-item.ne .dot { background: #DC143C; }
  .legend-item.dopamine .dot { background: #FFD700; }

  .zone-details {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 8px;
  }

  .zone-detail {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px;
    background: #0d0d12;
    border-radius: 4px;
  }

  .zone-name {
    font-size: 11px;
    font-weight: bold;
    color: #4a9;
  }

  .zone-range {
    font-size: 12px;
    color: #fff;
    font-family: monospace;
  }

  .zone-desc {
    font-size: 10px;
    color: #666;
  }

  /* Qualities */
  .qualities-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
    margin-bottom: 12px;
  }

  .quality {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px;
    background: #0d0d12;
    border-radius: 4px;
  }

  .q-label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .q-value {
    font-size: 14px;
    color: #fff;
  }

  .use-case-full {
    font-size: 13px;
    color: #888;
    padding: 12px;
    background: #0d0d12;
    border-radius: 4px;
  }

  /* Notes */
  .notes-list {
    margin: 0;
    padding-left: 20px;
    color: #888;
    font-size: 13px;
    line-height: 1.6;
  }

  .notes-list li {
    margin-bottom: 4px;
  }

  /* Experiment Recommendations */
  .exp-recommendations {
    display: flex;
    gap: 16px;
    margin-bottom: 12px;
  }

  .exp-group {
    flex: 1;
    padding: 12px;
    border-radius: 4px;
  }

  .exp-group.recommended { background: rgba(74, 153, 153, 0.1); }
  .exp-group.suitable { background: rgba(255, 215, 0, 0.1); }
  .exp-group.not-recommended { background: rgba(244, 68, 68, 0.1); }

  .exp-label {
    display: block;
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    margin-bottom: 4px;
  }

  .exp-list {
    font-family: monospace;
    font-size: 14px;
    color: #fff;
  }

  .exp-reason {
    font-size: 12px;
    color: #888;
    margin: 0;
    font-style: italic;
  }

  /* Comparison Table */
  .comparison-section {
    background: #0a0a0f;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 20px;
  }

  .comparison-section h3 {
    margin: 0 0 16px 0;
    color: #fff;
  }

  .comparison-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }

  .comparison-table th,
  .comparison-table td {
    padding: 10px 12px;
    text-align: left;
    border-bottom: 1px solid #1a1a24;
  }

  .comparison-table th {
    color: #4a9;
    font-weight: bold;
    background: #0d0d12;
  }

  .comparison-table td {
    color: #ccc;
  }

  .comparison-table td.feature {
    color: #888;
    font-weight: bold;
  }

  .comparison-table tr:hover td {
    background: rgba(74, 153, 153, 0.05);
  }
</style>
