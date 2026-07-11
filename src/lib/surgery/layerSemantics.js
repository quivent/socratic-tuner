/**
 * surgery/layerSemantics.js — shared, corrected layer semantics for the merged
 * surgery UI. Lifts GemmaSurgery's excellent per-layer meaning, layer groups,
 * and Quick Actions into one reusable place, and FIXES the attention-type bug:
 * GemmaSurgery marked attention by `layer % 2` (even = local); Gemma 4 is
 * actually global on every 6th layer (`FULL_ATTN_LAYERS`).
 *
 * Pure + declarative so any host (GemmaSurgery today, the unified panel next)
 * can consume it regardless of how its multiplier matrix is keyed.
 */

import { TOTAL_LAYERS, COMPONENTS, isFullAttention } from './architecture.js';

/** Semantic function band for a layer (position-based, from GemmaSurgery). */
export function layerFunction(layer) {
  if (layer <= 10) return 'Surface patterns, token embeddings';
  if (layer <= 20) return 'Syntax, early composition';
  if (layer <= 30) return 'Semantics, entity relations';
  if (layer <= 40) return 'Reasoning, multi-hop';
  if (layer <= 50) return 'Planning, coherence';
  return 'Output refinement, style';
}

/**
 * Per-layer info for tooltips/labels. Attention type is now correct: full
 * global attention on every 6th layer, local/sliding-window otherwise.
 */
export function getLayerInfo(layer) {
  const global = isFullAttention(layer);
  return {
    attentionType: global ? 'global' : 'local',
    windowSize: global ? 'full context' : '4K window',
    functionDesc: layerFunction(layer),
    icon: global ? '⟡' : '⟐',
  };
}

/** Progressive-disclosure groups (Early / Middle / Late). */
export const LAYER_GROUPS = [
  { name: 'early',  label: 'Early Layers (1-20)',   desc: 'Input embedding, initial feature extraction', from: 1,  to: 20, color: '#60a5fa' },
  { name: 'middle', label: 'Middle Layers (21-40)', desc: 'Deep feature processing, attention patterns',  from: 21, to: 40, color: '#facc15' },
  { name: 'late',   label: 'Late Layers (41-60)',   desc: 'Output projection, final representations',      from: 41, to: 60, color: '#f87171' },
];

export function groupForLayer(layer) {
  return LAYER_GROUPS.find(g => layer >= g.from && layer <= g.to) || null;
}

/**
 * Quick Actions as declarative intents. `writes(n)` returns the list of
 * { layer, comp, value } edits to stamp onto a multiplier matrix — the host
 * applies them in whatever key format it uses. "Dampen Attention" now targets
 * local (non-full-attention) layers, consistent with the corrected model.
 */
export const QUICK_ACTIONS = [
  {
    key: 'boost_reasoning',
    name: 'Boost Reasoning',
    desc: 'Enhance layers 31-40 (multi-hop, logic)',
    writes: (n = TOTAL_LAYERS) => rangeWrites(31, Math.min(40, n), { gate: 1.3, up: 1.2, down: 1.2 }),
  },
  {
    key: 'dampen_attention',
    name: 'Dampen Attention',
    desc: 'Reduce local (sliding-window) attention layers',
    writes: (n = TOTAL_LAYERS) => {
      const w = [];
      for (let l = 1; l <= n; l++) if (!isFullAttention(l)) w.push({ layer: l, comp: 'gate', value: 0.7 });
      return w;
    },
  },
  {
    key: 'enhance_coherence',
    name: 'Enhance Coherence',
    desc: 'Strengthen late layers for planning',
    writes: (n = TOTAL_LAYERS) => rangeWrites(41, Math.min(50, n), { gate: 1.4, up: 1.3, down: 1.3 }),
  },
  {
    key: 'reset_all',
    name: 'Reset All',
    desc: 'Return all multipliers to 1.0',
    writes: (n = TOTAL_LAYERS) => {
      const w = [];
      for (let l = 1; l <= n; l++) for (const c of COMPONENTS) w.push({ layer: l, comp: c, value: 1.0 });
      return w;
    },
  },
];

function rangeWrites(from, to, comps) {
  const w = [];
  for (let l = from; l <= to; l++) for (const c of COMPONENTS) {
    if (comps[c] != null) w.push({ layer: l, comp: c, value: comps[c] });
  }
  return w;
}

export function quickActionByKey(key) {
  return QUICK_ACTIONS.find(a => a.key === key) || null;
}
