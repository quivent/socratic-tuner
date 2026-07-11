<script>
  /**
   * ModelSelector - Gemma 4 31B specification page
   *
   * Single-model display (this app is Gemma 4 31B only). Compact, information-
   * dense layout matching the rest of the app (Resources, GPU Control, etc.) —
   * no hero sections, no gradients, just tight cards and clear numbers.
   */

  import { GEMMA_4_31B, MODEL_SPEC_TABLE, EXPERIMENT_RECOMMENDATIONS, getLayerZones, isFullAttentionLayer } from '../lib/models.js';

  const model = GEMMA_4_31B;
  const zones = getLayerZones(model.architecture.layers);
  const recommendations = EXPERIMENT_RECOMMENDATIONS['31B'];

  const layerStrip = Array.from({ length: model.architecture.layers }, (_, i) => {
    const layer = i + 1;
    return { layer, full: isFullAttentionLayer(layer) };
  });

  const zoneColors = {
    glutamate: '#94a3b8',
    gaba: '#60a5fa',
    ach: '#4ade80',
    ne: '#f87171',
    dopamine: '#facc15',
  };
</script>

<div class="model-page">
  <div class="page-header">
    <div class="hdr-left">
      <h1>{model.fullName}</h1>
      <span class="release-badge">{model.releaseDate}</span>
    </div>
    <span class="subtitle">{model.parameters} · {model.architecture.layers} layers · GeGLU · hybrid linear/full attention</span>
  </div>

  <!-- Summary strip -->
  <div class="summary">
    <div class="summary-cell">
      <span class="s-label">Full Attn</span>
      <span class="s-value">{model.architecture.attentionPattern.fullAttentionCount}</span>
      <span class="s-sub">1/6 layers</span>
    </div>
    <div class="summary-cell">
      <span class="s-label">Linear Attn</span>
      <span class="s-value">{model.architecture.attentionPattern.linearAttentionCount}</span>
      <span class="s-sub">5/6 layers</span>
    </div>
    <div class="summary-cell">
      <span class="s-label">Sliding Window</span>
      <span class="s-value">{model.architecture.attentionPattern.slidingWindow}</span>
      <span class="s-sub">tokens</span>
    </div>
    <div class="summary-cell">
      <span class="s-label">MLP Matrices</span>
      <span class="s-value">3</span>
      <span class="s-sub">gate/up/down</span>
    </div>
    <div class="summary-cell">
      <span class="s-label">Memory</span>
      <span class="s-value">18 GB</span>
      <span class="s-sub">4-bit quantized</span>
    </div>
  </div>

  <!-- Attention pattern -->
  <div class="panel">
    <div class="panel-header">
      <span class="panel-title">Attention Pattern — 60 Layers</span>
    </div>
    <p class="panel-note">{model.architecture.attentionPattern.description}</p>
    <div class="attention-strip">
      {#each layerStrip as { layer, full }}
        <div
          class="attn-cell"
          class:full
          title="Layer {layer}: {full ? 'Full global attention' : `Linear attention (${model.architecture.attentionPattern.slidingWindow}-token window)`}"
        >{#if full}<span class="attn-mark">F</span>{/if}</div>
      {/each}
    </div>
    <div class="legend-row">
      <span class="legend-item"><span class="dot" style="background:#facc15"></span><strong>F</strong> — Full global attention — every 6th layer</span>
      <span class="legend-item"><span class="dot" style="background:#60a5fa; opacity:0.5"></span>Linear attention — {model.architecture.attentionPattern.slidingWindow}-token window</span>
    </div>
  </div>

  <!-- MLP weight distribution -->
  <div class="panel">
    <div class="panel-header">
      <span class="panel-title">MLP Block — gate_proj / up_proj / down_proj</span>
    </div>
    <p class="panel-note">{model.weightMassNote}</p>

    <div class="weight-bar">
      <div class="weight-seg mlp" style="width: 86%">MLP ~86%</div>
      <div class="weight-seg attn" style="width: 14%">Attn ~14%</div>
    </div>

    <div class="proj-grid">
      {#each Object.entries(model.projections) as [name, proj]}
        {@const isMlp = name.startsWith('gate') || name.startsWith('up') || name.startsWith('down')}
        <div class="proj-card" class:mlp={isMlp}>
          <div class="proj-name">{name}</div>
          <div class="proj-shape">{proj.shape.join(' × ')}</div>
          <div class="proj-size" class:mlp-size={isMlp}>{proj.sizePerLayer}</div>
          {#if proj.role}<div class="proj-role">{proj.role}</div>{/if}
        </div>
      {/each}
    </div>
  </div>

  <div class="two-col">
    <!-- Specification -->
    <div class="panel">
      <div class="panel-header">
        <span class="panel-title">Specification</span>
      </div>
      <div class="spec-list">
        {#each MODEL_SPEC_TABLE as row}
          <div class="spec-row">
            <span class="spec-feature">{row.feature}</span>
            <span class="spec-val">{row.value}</span>
          </div>
        {/each}
      </div>
    </div>

    <!-- KV Cache -->
    <div class="panel">
      <div class="panel-header">
        <span class="panel-title">KV Cache Memory</span>
      </div>
      <p class="panel-note">{model.kvCache.note}</p>
      <div class="cache-list">
        <div class="cache-row hdr"><span>Context</span><span>Cache Size</span></div>
        <div class="cache-row"><span>2K tokens</span><span class="mono">{model.kvCache.sizeAt2K}</span></div>
        <div class="cache-row"><span>4K tokens</span><span class="mono">{model.kvCache.sizeAt4K}</span></div>
        <div class="cache-row"><span>8K tokens</span><span class="mono">{model.kvCache.sizeAt8K}</span></div>
      </div>
    </div>
  </div>

  <!-- Layer zones -->
  <div class="panel">
    <div class="panel-header">
      <span class="panel-title">Neurotransmitter Layer Zones</span>
    </div>
    <div class="layer-viz">
      {#each Object.entries(zones) as [zone, range]}
        {@const width = ((range.end - range.start) / model.architecture.layers) * 100}
        {@const left = (range.start / model.architecture.layers) * 100}
        <div class="zone-bar" style="width: {width}%; left: {left}%; background: {zoneColors[zone]}" title="{zone.toUpperCase()}: Layers {range.start}-{range.end}">
          <span class="zone-label">{zone.toUpperCase()}</span>
        </div>
      {/each}
    </div>
    <div class="zone-details">
      {#each Object.entries(model.layerZones) as [zone, range]}
        <div class="zone-detail" style="--zone-color: {zoneColors[zone]}">
          <span class="zone-name">{zone.toUpperCase()}</span>
          <span class="zone-range mono">L{range.start}–{range.end}</span>
          <span class="zone-desc">{range.description}</span>
        </div>
      {/each}
    </div>
  </div>

  <div class="two-col">
    <!-- Training characteristics -->
    <div class="panel">
      <div class="panel-header">
        <span class="panel-title">Training Characteristics</span>
      </div>
      <div class="qual-list">
        <div class="qual-row"><span class="q-label">Speed</span><span class="q-value">{model.qualities.speed}</span></div>
        <div class="qual-row"><span class="q-label">Memory</span><span class="q-value">{model.qualities.memory}</span></div>
        <div class="qual-row"><span class="q-label">Reasoning</span><span class="q-value">{model.qualities.reasoning}</span></div>
        <div class="qual-row"><span class="q-label">Metacognition</span><span class="q-value">{model.qualities.metacognition}</span></div>
      </div>
      <p class="use-case"><strong>Best for:</strong> {model.qualities.useCase}</p>
    </div>

    <!-- Experiment recommendations -->
    {#if recommendations}
      <div class="panel">
        <div class="panel-header">
          <span class="panel-title">Recommended Experiments</span>
        </div>
        <div class="exp-row recommended">
          <span class="exp-label">Recommended</span>
          <span class="exp-list">{recommendations.recommended.join(', ') || 'None'}</span>
        </div>
        <div class="exp-row suitable">
          <span class="exp-label">Suitable</span>
          <span class="exp-list">{recommendations.suitable.join(', ') || 'None'}</span>
        </div>
        <div class="exp-row not-recommended">
          <span class="exp-label">Not Recommended</span>
          <span class="exp-list">{recommendations.notRecommended.join(', ') || 'None'}</span>
        </div>
        <p class="exp-reason">{recommendations.reason}</p>
      </div>
    {/if}
  </div>

  <!-- Training notes -->
  <div class="panel">
    <div class="panel-header">
      <span class="panel-title">Training Notes</span>
    </div>
    <ul class="notes-list">
      {#each model.trainingNotes as note}
        <li>{note}</li>
      {/each}
    </ul>
  </div>
</div>

<style>
  .model-page {
    padding: 1.5rem; max-width: 1100px; margin: 0 auto;
    height: 100%; overflow-y: auto;
    display: flex; flex-direction: column; gap: 10px;
  }
  .model-page::-webkit-scrollbar { width: 6px; }
  .model-page::-webkit-scrollbar-thumb { background: rgba(255,255,255,0.08); border-radius: 3px; }

  .mono { font-family: monospace; }

  /* Header */
  .page-header {
    display: flex; align-items: baseline; justify-content: space-between;
    padding-bottom: 8px; border-bottom: 1px solid var(--border-primary, #1a1a24);
    flex-wrap: wrap; gap: 6px;
  }
  .hdr-left { display: flex; align-items: center; gap: 10px; }
  h1 { margin: 0; font-size: 18px; color: var(--text-primary, #fff); }
  .release-badge {
    font-size: 10px; font-weight: 700; padding: 2px 8px; border-radius: 999px;
    background: rgba(var(--accent-primary-rgb, 68, 170, 153), 0.12);
    border: 1px solid rgba(var(--accent-primary-rgb, 68, 170, 153), 0.3);
    color: var(--accent-primary, #4a9);
  }
  .subtitle { font-size: 11px; color: var(--text-disabled, #666); }

  /* Summary strip */
  .summary {
    display: flex; gap: 1px; background: var(--border-primary, #1a1a24);
    border-radius: 8px; overflow: hidden;
  }
  .summary-cell {
    flex: 1; padding: 10px 10px; background: var(--bg-secondary, #0d0d12);
    display: flex; flex-direction: column; align-items: center; gap: 2px;
  }
  .s-label { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.5px; }
  .s-value { font-size: 15px; font-weight: 700; font-family: monospace; color: var(--text-primary, #fff); }
  .s-sub { font-size: 8px; color: var(--text-disabled, #555); font-family: monospace; text-align: center; }

  /* Panels */
  .panel {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 14px 16px;
  }
  .panel-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }
  .panel-title { font-size: 12px; font-weight: 700; color: var(--text-muted, #888); text-transform: uppercase; letter-spacing: 0.4px; }
  .panel-note { font-size: 11px; color: var(--text-disabled, #666); line-height: 1.5; margin: 0 0 10px; }

  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }

  /* Attention strip */
  .attention-strip { display: grid; grid-template-columns: repeat(60, 1fr); gap: 1px; margin-bottom: 8px; }
  .attn-cell {
    height: 20px; border-radius: 1px; background: #60a5fa; opacity: 0.3;
    display: flex; align-items: center; justify-content: center;
  }
  .attn-cell.full { background: #facc15; opacity: 0.85; }
  .attn-mark { font-size: 7px; font-weight: 800; color: #08080c; line-height: 1; }

  .legend-row { display: flex; gap: 16px; flex-wrap: wrap; }
  .legend-item { display: flex; align-items: center; gap: 6px; font-size: 10px; color: var(--text-disabled, #666); }
  .legend-item .dot { width: 8px; height: 8px; border-radius: 2px; flex-shrink: 0; }

  /* Weight bar + projections */
  .weight-bar { display: flex; height: 24px; border-radius: 5px; overflow: hidden; margin-bottom: 10px; }
  .weight-seg { display: flex; align-items: center; justify-content: center; font-size: 10px; font-weight: 600; white-space: nowrap; overflow: hidden; }
  .weight-seg.mlp { background: rgba(250, 204, 21, 0.15); color: #facc15; }
  .weight-seg.attn { background: rgba(96, 165, 250, 0.12); color: #60a5fa; }

  .proj-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .proj-card {
    background: var(--bg-tertiary, #1a1a24); border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px; padding: 10px; display: flex; flex-direction: column; gap: 3px;
  }
  .proj-card.mlp { border-color: rgba(250, 204, 21, 0.2); background: rgba(250, 204, 21, 0.03); }
  .proj-name { font-family: monospace; font-size: 11px; color: var(--text-primary, #fff); font-weight: 600; }
  .proj-shape { font-family: monospace; font-size: 9.5px; color: var(--text-disabled, #666); }
  .proj-size { font-size: 10px; color: var(--accent-primary, #4a9); }
  .proj-size.mlp-size { color: #facc15; }
  .proj-role { font-size: 9px; color: var(--text-disabled, #555); line-height: 1.35; margin-top: 2px; }

  /* Spec list */
  .spec-list { display: flex; flex-direction: column; gap: 4px; }
  .spec-row { display: flex; justify-content: space-between; padding: 5px 8px; background: var(--bg-tertiary, #1a1a24); border-radius: 4px; }
  .spec-feature { color: var(--text-disabled, #666); font-size: 10.5px; }
  .spec-val { color: var(--text-primary, #fff); font-family: monospace; font-size: 10.5px; }

  /* Cache list */
  .cache-list { display: flex; flex-direction: column; gap: 3px; }
  .cache-row { display: flex; justify-content: space-between; padding: 6px 10px; background: var(--bg-tertiary, #1a1a24); border-radius: 4px; font-size: 11px; }
  .cache-row.hdr { background: transparent; color: var(--text-disabled, #555); font-size: 9px; text-transform: uppercase; letter-spacing: 0.4px; padding: 0 10px; }

  /* Layer zones */
  .layer-viz { position: relative; height: 28px; background: var(--bg-tertiary, #1a1a24); border-radius: 5px; margin-bottom: 10px; overflow: hidden; }
  .zone-bar { position: absolute; top: 0; height: 100%; display: flex; align-items: center; justify-content: center; font-size: 9px; font-weight: 700; color: #08080c; opacity: 0.85; }
  .zone-label { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; padding: 0 4px; }

  .zone-details { display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px; }
  .zone-detail { display: flex; flex-direction: column; gap: 3px; padding: 8px; background: var(--bg-tertiary, #1a1a24); border-radius: 5px; border-left: 2px solid var(--zone-color); }
  .zone-name { font-size: 9.5px; font-weight: 700; color: var(--accent-primary, #4a9); letter-spacing: 0.3px; }
  .zone-range { font-size: 10px; color: var(--text-primary, #fff); }
  .zone-desc { font-size: 9px; color: var(--text-disabled, #555); line-height: 1.3; }

  /* Qualities */
  .qual-list { display: flex; flex-direction: column; gap: 4px; margin-bottom: 10px; }
  .qual-row { display: flex; justify-content: space-between; padding: 6px 8px; background: var(--bg-tertiary, #1a1a24); border-radius: 4px; }
  .q-label { font-size: 9.5px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; }
  .q-value { font-size: 11px; color: var(--text-primary, #fff); }

  .use-case { font-size: 11px; line-height: 1.5; color: var(--text-muted, #888); margin: 0; }
  .use-case strong { color: var(--text-primary, #fff); }

  /* Experiment recommendations */
  .exp-row { padding: 8px; border-radius: 5px; margin-bottom: 6px; }
  .exp-row.recommended { background: rgba(var(--accent-primary-rgb, 68, 170, 153), 0.08); }
  .exp-row.suitable { background: rgba(250, 204, 21, 0.06); }
  .exp-row.not-recommended { background: rgba(244, 68, 68, 0.06); }
  .exp-label { display: block; font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; margin-bottom: 3px; }
  .exp-list { font-family: monospace; font-size: 11px; color: var(--text-primary, #fff); }
  .exp-reason { font-size: 10.5px; color: var(--text-disabled, #666); margin: 8px 0 0; line-height: 1.5; }

  /* Notes */
  .notes-list { margin: 0; padding-left: 18px; color: var(--text-muted, #888); font-size: 11.5px; line-height: 1.6; }
  .notes-list li { margin-bottom: 5px; }
</style>
