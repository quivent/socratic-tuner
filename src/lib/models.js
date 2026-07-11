/**
 * Gemma 4 31B Model Configuration
 *
 * Single-model config — this app is Gemma-4-31B-focused only.
 *
 * Architecture summary:
 * - 60 transformer layers total
 * - Attention pattern: 5/6 layers use linear (sliding-window) attention,
 *   1/6 layers use full global attention — one full-attention layer every 6 layers.
 * - Sliding window: 1024 tokens for local/linear attention layers
 * - Full attention layers have unrestricted context (up to max_kv_size)
 * - MLP block (GeGLU): gate_proj, up_proj, down_proj on every layer —
 *   these three matrices hold the overwhelming majority of per-layer weight mass
 * - Released: April 2026
 */

export const GEMMA_4_31B = {
  name: 'Gemma 4 31B',
  fullName: 'Google Gemma 4 31B',
  id: 'google/gemma-4-31b',
  parameters: '31B',
  releaseDate: 'April 2026',

  architecture: {
    layers: 60,
    // Attention split: 1/6 full global attention, 5/6 linear (sliding-window) attention.
    // One full-attention layer every 6 layers (10 total), the other 50 are local/linear.
    attentionPattern: {
      ratio: '1:6 full-to-total',
      fullAttentionLayers: [6, 12, 18, 24, 30, 36, 42, 48, 54, 60],
      fullAttentionCount: 10,
      linearAttentionCount: 50,
      slidingWindow: 1024,
      description: 'Every 6th layer uses full global attention; the remaining 5 of every 6 layers use linear attention restricted to a 1024-token sliding window.'
    },
    kvHeads: 8,
    queryHeads: 32,
    headDim: 128,
    hiddenSize: 4608,
    intermediateSize: 36864,
    vocabSize: 262144,
    activationFn: 'geglu',
  },

  // The MLP block dominates parameter count: three matrices per layer,
  // each roughly 324MB in bf16, present on all 60 layers.
  projections: {
    gate_proj: { shape: [4608, 36864], sizePerLayer: '~324 MB (bf16)', role: 'GeGLU gate — primary nonlinearity source, largest single matrix per layer' },
    up_proj:   { shape: [4608, 36864], sizePerLayer: '~324 MB (bf16)', role: 'GeGLU up-projection — expands to intermediate dim' },
    down_proj: { shape: [36864, 4608], sizePerLayer: '~324 MB (bf16)', role: 'GeGLU down-projection — contracts back to hidden dim' },
    q_proj:    { shape: [4608, 4608],  sizePerLayer: '~40 MB (bf16)' },
    k_proj:    { shape: [4608, 4608],  sizePerLayer: '~40 MB (bf16)' },
    v_proj:    { shape: [4608, 4608],  sizePerLayer: '~40 MB (bf16)' },
    o_proj:    { shape: [4608, 4608],  sizePerLayer: '~40 MB (bf16)' },
  },

  // gate/up/down together account for the bulk of weights — roughly 972MB per
  // layer vs ~160MB for all four attention projections combined.
  weightMassNote: 'gate_proj + up_proj + down_proj ≈ 972 MB/layer vs q/k/v/o ≈ 160 MB/layer combined — the MLP block holds ~86% of per-layer weight mass.',

  kvCache: {
    // Full-attention layers dominate KV cache growth since sliding-window
    // layers cap their cache at the 1024-token window regardless of context length.
    sizeAt2K: '~460 MB',
    sizeAt4K: '~920 MB',
    sizeAt8K: '~1.8 GB',
    note: 'Only the 10 full-attention layers scale with total context; the 50 sliding-window layers stay capped near the 1024-token window size.'
  },

  // Layer zones (neurotransmitter-inspired grouping for 60 layers)
  layerZones: {
    glutamate: { start: 1, end: 8, description: 'Early embedding / raw activation' },
    gaba: { start: 9, end: 15, description: 'Signal sharpening / inhibition' },
    ach: { start: 16, end: 38, description: 'Core processing / learning zone' },
    ne: { start: 39, end: 52, description: 'Amplification / refinement' },
    dopamine: { start: 53, end: 60, description: 'Output / behavioral steering' }
  },

  qualities: {
    speed: 'Medium (local Metal inference)',
    memory: '~18 GB quantized (4-bit), ~62 GB bf16',
    reasoning: 'Strong',
    metacognition: 'Advanced',
    useCase: 'Layer multiplier tuning, direct memory manipulation, gate/up/down projection surgery'
  },

  trainingNotes: [
    'Sliding-window (linear attention) layers cap KV cache growth — most memory pressure comes from the 10 full-attention layers.',
    'gate_proj, up_proj, and down_proj are present on every layer and dominate weight mass — target these first for surgery/injection experiments.',
    'Full-attention layers occur every 6th layer (6, 12, 18, ... 60) — these are the layers most likely to carry long-range / cross-context signal.',
    'The 1024-token sliding window on linear layers means local context effects saturate quickly; look to full-attention layers for long-range behavior changes.',
  ],

  color: '#89b4fa'
};

// Kept as a map for backward compatibility with code that iterates MODELS —
// this app only ever configures Gemma 4 31B.
export const MODELS = {
  '31B': GEMMA_4_31B
};

/**
 * Layer zone ratios (normalized to any model size)
 */
export const LAYER_ZONE_RATIOS = {
  glutamate: { start: 0.0, end: 0.13 },
  gaba: { start: 0.13, end: 0.25 },
  ach: { start: 0.25, end: 0.63 },
  ne: { start: 0.63, end: 0.87 },
  dopamine: { start: 0.87, end: 1.0 }
};

/**
 * Get layer zones for any model size
 */
export function getLayerZones(totalLayers) {
  const zones = {};
  for (const [zone, ratio] of Object.entries(LAYER_ZONE_RATIOS)) {
    zones[zone] = {
      start: Math.floor(ratio.start * totalLayers),
      end: Math.floor(ratio.end * totalLayers)
    };
  }
  return zones;
}

/**
 * Get zone for a specific layer
 */
export function getZoneForLayer(layer, totalLayers) {
  const normalizedPosition = layer / totalLayers;
  for (const [zone, ratio] of Object.entries(LAYER_ZONE_RATIOS)) {
    if (normalizedPosition >= ratio.start && normalizedPosition < ratio.end) {
      return zone;
    }
  }
  return 'dopamine';
}

/**
 * Is this layer a full-attention layer (vs linear/sliding-window)?
 * Gemma 4 31B: every 6th layer is full attention.
 */
export function isFullAttentionLayer(layer, totalLayers = 60) {
  return layer % 6 === 0;
}

/**
 * Calculate consolidation weight for a layer
 */
export function getLayerConsolidationWeight(layer, totalLayers, signals) {
  const zone = getZoneForLayer(layer, totalLayers);

  const baseWeights = {
    glutamate: 0.1,
    gaba: 0.2,
    ach: 0.5,
    ne: 1.0,
    dopamine: 1.5
  };

  const signalMultipliers = {
    glutamate: signals?.glutamate || 1.0,
    gaba: signals?.gaba || 1.0,
    ach: signals?.ach || 1.0,
    ne: signals?.ne || 1.0,
    dopamine: signals?.dopamine || 1.0
  };

  return baseWeights[zone] * signalMultipliers[zone];
}

/**
 * Default model — always Gemma 4 31B, the only supported model.
 */
export const DEFAULT_MODEL = '31B';

/**
 * Get model by ID (always returns Gemma 4 31B — single-model app)
 */
export function getModel(modelId) {
  return GEMMA_4_31B;
}

/**
 * Get all model IDs
 */
export function getModelIds() {
  return Object.keys(MODELS);
}

/**
 * Architecture spec table for display — single-column, Gemma 4 31B only.
 */
export const MODEL_SPEC_TABLE = [
  { feature: 'Parameters', value: '31B' },
  { feature: 'Released', value: 'April 2026' },
  { feature: 'Total Layers', value: '60' },
  { feature: 'Attention Split', value: '1/6 full global · 5/6 linear (sliding-window)' },
  { feature: 'Sliding Window', value: '1024 tokens' },
  { feature: 'Full-Attention Layers', value: '10 (every 6th layer)' },
  { feature: 'Hidden Size', value: '4608' },
  { feature: 'Intermediate Size', value: '36864 (GeGLU)' },
  { feature: 'KV Heads', value: '8' },
  { feature: 'Query Heads', value: '32' },
  { feature: 'Head Dim', value: '128' },
  { feature: 'Vocabulary', value: '262,144' },
  { feature: 'Memory (4-bit)', value: '~18 GB' },
  { feature: 'Memory (bf16)', value: '~62 GB' },
];

/**
 * Experiment recommendations
 */
export const EXPERIMENT_RECOMMENDATIONS = {
  '31B': {
    recommended: ['Gate/Up/Down projection scaling', 'Layer multiplier tuning'],
    suitable: ['Gaussian curves', 'Linear gradients', 'Full-attention-layer-only targeting'],
    notRecommended: [],
    reason: 'gate_proj/up_proj/down_proj hold ~86% of per-layer weight mass — target these first via direct memory manipulation (VMMap surgery) for the highest-impact experiments.'
  }
};
