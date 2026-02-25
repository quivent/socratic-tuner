<script>
  /**
   * LayerInspector.svelte — Detail panel for a clicked layer
   *
   * Shows all per-layer signal fields with proper formatting.
   */

  import { zoneForLayer } from '../../lib/zoneConstants.js';
  import { ZONE_COLORS } from '../../lib/zoneConstants.js';

  export let layer = null;       // Current layer stat object
  export let prevLayer = null;   // Previous turn's stat for same layer
  export let turns = [];
  export let layerIdx = null;
  export let signal = 'mean';    // Selected signal for sparkline

  $: zone = layerIdx != null ? zoneForLayer(layerIdx) : null;
  $: zoneColor = zone ? ZONE_COLORS[zone] : '#888';

  // All fields we know about from TtLayerStat
  const FIELDS = [
    { key: 'mean',              label: 'KV Mean',           group: 'KV Cache' },
    { key: 'std',               label: 'KV Std',            group: 'KV Cache' },
    { key: 'min',               label: 'KV Min',            group: 'KV Cache' },
    { key: 'max',               label: 'KV Max',            group: 'KV Cache' },
    { key: 'attn_entropy',      label: 'Attn Entropy',      group: 'Attention' },
    { key: 'attn_recency',      label: 'Attn Recency',      group: 'Attention' },
    { key: 'q_proj_norm',       label: 'Q Proj Norm',       group: 'Attention' },
    { key: 'q_k_cosine',        label: 'Q-K Cosine',        group: 'Attention' },
    { key: 'residual_norm',     label: 'Residual Norm',     group: 'Residual' },
    { key: 'residual_cosine',   label: 'Residual Cosine',   group: 'Residual' },
    { key: 'rms_scale',         label: 'RMS Scale',         group: 'Residual' },
    { key: 'gate_sparsity',     label: 'Gate Sparsity',     group: 'MLP' },
    { key: 'gate_entropy',      label: 'Gate Entropy',      group: 'MLP' },
    { key: 'logit_confidence',  label: 'Logit Confidence',  group: 'Lens' },
    { key: 'logit_top_token',   label: 'Top Token',         group: 'Lens' },
    { key: 'entropy_lens',      label: 'Entropy Lens',      group: 'Lens' },
    { key: 'entropy_lens_deriv', label: 'Entropy Lens \u0394', group: 'Lens' },
    { key: 'spectral_centroid', label: 'Spectral Centroid', group: 'Spectral' },
    { key: 'spectral_bandwidth', label: 'Spectral BW',     group: 'Spectral' },
    { key: 'spectral_rolloff',  label: 'Spectral Rolloff',  group: 'Spectral' },
  ];

  // Filter to fields that have data
  $: visibleFields = layer ? FIELDS.filter(f => layer[f.key] != null) : [];

  // Group visible fields
  $: groupedFields = (() => {
    const groups = {};
    for (const f of visibleFields) {
      if (!groups[f.group]) groups[f.group] = [];
      groups[f.group].push(f);
    }
    return groups;
  })();

  // Layer history sparkline data (tracks selected signal across all turns)
  $: layerHistory = (() => {
    if (layerIdx == null) return [];
    return turns.map(t => {
      const stat = t.layer_stats?.[layerIdx];
      return stat?.[signal] ?? null;
    }).filter(v => v != null);
  })();

  $: historyPath = (() => {
    if (layerHistory.length < 2) return '';
    const min = Math.min(...layerHistory);
    const max = Math.max(...layerHistory);
    const range = max === min ? 1 : max - min;
    const w = 260, h = 30, pad = 2;
    let d = '';
    for (let i = 0; i < layerHistory.length; i++) {
      const x = pad + (i / (layerHistory.length - 1)) * (w - pad * 2);
      const y = pad + (h - pad * 2) - ((layerHistory[i] - min) / range) * (h - pad * 2);
      d += (i === 0 ? 'M' : 'L') + x.toFixed(1) + ',' + y.toFixed(1);
    }
    return d;
  })();

  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    if (typeof v === 'string') return v;
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(5);
    return v.toExponential(2);
  }

  function fmtDelta(curr, prev) {
    if (curr == null || prev == null) return '';
    if (typeof curr === 'string' || typeof prev === 'string') return '';
    const d = curr - prev;
    if (d === 0) return '';
    const sign = d > 0 ? '+' : '';
    return sign + fmtSig(d);
  }
</script>

<div class="layer-inspector">
  {#if layer && layerIdx != null}
    <div class="li-header">
      <span class="li-layer" style="color: {zoneColor}">Layer {layerIdx}</span>
      <span class="li-zone" style="color: {zoneColor}">{zone}</span>
    </div>

    <!-- Mini sparkline of this layer's mean across turns -->
    {#if layerHistory.length > 1}
      <svg viewBox="0 0 260 30" class="layer-sparkline">
        <path d={historyPath} fill="none" stroke={zoneColor} stroke-width="1.2" />
      </svg>
    {/if}

    <!-- Grouped fields -->
    {#each Object.entries(groupedFields) as [group, fields]}
      <div class="field-group">
        <span class="group-label">{group}</span>
        {#each fields as f}
          <div class="field-row">
            <span class="field-label">{f.label}</span>
            <span class="field-value">{fmtSig(layer[f.key])}</span>
            {#if prevLayer}
              {@const delta = fmtDelta(layer[f.key], prevLayer[f.key])}
              {#if delta}
                <span class="field-delta" class:positive={delta.startsWith('+')} class:negative={delta.startsWith('-')}>
                  {delta}
                </span>
              {/if}
            {/if}
          </div>
        {/each}
      </div>
    {/each}
  {:else}
    <div class="empty">
      <p>Click a layer in the tower to inspect.</p>
    </div>
  {/if}
</div>

<style>
  .layer-inspector {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 10px;
    min-height: 120px;
  }

  .li-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 6px;
  }

  .li-layer {
    font-weight: 700;
    font-size: 14px;
  }

  .li-zone {
    font-size: 11px;
    font-weight: 600;
  }

  .layer-sparkline {
    width: 100%;
    height: 30px;
    display: block;
    margin-bottom: 8px;
  }

  .field-group {
    margin-bottom: 8px;
  }

  .group-label {
    display: block;
    font-size: 9px;
    color: var(--text-disabled, #666);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 3px;
    padding-bottom: 2px;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .field-row {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 2px 0;
    font-size: 11px;
  }

  .field-label {
    color: var(--text-muted, #888);
    flex: 1;
  }

  .field-value {
    font-family: monospace;
    color: var(--text-primary, #fff);
    font-weight: 500;
  }

  .field-delta {
    font-family: monospace;
    font-size: 10px;
    min-width: 60px;
    text-align: right;
  }

  .field-delta.positive { color: #4ade80; }
  .field-delta.negative { color: #f87171; }

  .empty {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 100px;
    color: var(--text-disabled, #666);
    font-size: 12px;
  }

  .empty p { margin: 0; }
</style>
