/**
 * surgery/architecture.js — canonical Gemma 4 surgery constants.
 *
 * Single source of truth for the layer/component model that was previously
 * copy-pasted across GemmaStudio, VmMapExplorer, and ModelSurgery. Import from
 * here instead of re-declaring.
 */

export const TOTAL_LAYERS = 60;
export const COMPONENTS = ['gate', 'up', 'down'];
export const TOTAL_SLOTS = TOTAL_LAYERS * COMPONENTS.length; // 180

// Every 6th layer is full global attention; the rest are local/sliding-window.
export const FULL_ATTN_LAYERS = new Set([6, 12, 18, 24, 30, 36, 42, 48, 54, 60]);

/** Expected raw block sizes (MB) so the memory scan can flag weight tensors. */
export const EXPECTED_BLOCKS = [
  { key: 'mlp', mb: 324, label: 'MLP proj', tol: 0.18 },
  { key: 'attn', mb: 40, label: 'attn q/k/v/o', tol: 0.25 },
];

export const GEMMA_REF = `Gemma 4 31B — 60 Layers
10 Full Global Attention (every 6th)
50 Local/Sliding Window

Per-Layer MLP (GeGLU):
  gate_proj: 4608×36864 ≈ 324 MB
  up_proj:   4608×36864 ≈ 324 MB
  down_proj: 36864×4608 ≈ 324 MB

Per-Layer Attention:
  q/k/v/o:   4608×4608  ≈ 40 MB each

Expect: ~180 large blocks (gate+up+down × 60)
        ~240 medium blocks (q/k/v/o × 60)`;

/** Slot key used by the tag store, e.g. "layer_12.gate". */
export function slotKey(layer, comp) {
  return `layer_${layer}.${comp}`;
}

/** Parse a slot key back to { layer, comp } (null if malformed). */
export function parseSlot(slot) {
  const m = /^layer_(\d+)\.(\w+)$/.exec(slot);
  return m ? { layer: parseInt(m[1], 10), comp: m[2] } : null;
}

export function isFullAttention(layer) {
  return FULL_ATTN_LAYERS.has(layer);
}

/** Classify a block size (MB) against expected weight tensors. */
export function classifyBlock(mb) {
  for (const e of EXPECTED_BLOCKS) {
    if (e.mb > 0 && Math.abs(mb - e.mb) / e.mb <= e.tol) return e;
  }
  return null;
}
