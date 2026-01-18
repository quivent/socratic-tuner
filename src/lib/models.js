/**
 * Llama Model Configurations for Socratic Finetuning
 *
 * Three models available for experimentation:
 * - 1B: Fast iteration, validation, draft model
 * - 3B: Mid-range capability, balanced speed/quality
 * - 70B: Full capability, production finetuning
 *
 * Based on: docs/04-research/1B_DRAFT_MODEL_FINETUNING_ANALYSIS.md
 *           docs/04-research/identity/KV_CACHE_TECHNICAL_ANALYSIS.md
 */

export const MODELS = {
  '1B': {
    name: 'Llama 3.2 1B',
    fullName: 'Meta Llama 3.2 1B Instruct',
    id: 'mlx-community/Llama-3.2-1B-Instruct-4bit',
    parameters: '1.2B',
    releaseDate: 'September 2024',
    architecture: {
      layers: 16,
      kvHeads: 8,
      headDim: 64,
      hiddenSize: 2048,
      vocabSize: 128256
    },
    kvCache: {
      sizeAt2K: '65 MB',
      sizeAt4K: '130 MB',
      sizeAt8K: '260 MB'
    },
    layerZones: {
      glutamate: { start: 0, end: 2, description: 'Raw activation' },
      gaba: { start: 2, end: 4, description: 'Signal sharpening (compressed)' },
      ach: { start: 4, end: 10, description: 'Processing/learning' },
      ne: { start: 10, end: 13, description: 'Amplification' },
      dopamine: { start: 13, end: 16, description: 'Output' }
    },
    qualities: {
      speed: 'Fastest',
      memory: 'Lowest',
      reasoning: 'Basic',
      metacognition: 'Limited',
      useCase: 'Fast iteration, validation, speculative decoding draft'
    },
    trainingNotes: [
      'Layer zones are highly compressed (2 layers for GABA)',
      'May not show clear neurotransmitter patterns',
      'Use for rapid hypothesis testing before scaling',
      'Draft model in speculative decoding - trained to predict 70B outputs',
      'Effect size may be below threshold'
    ],
    color: '#4CAF50'  // Green - fast/light
  },

  '3B': {
    name: 'Llama 3.2 3B',
    fullName: 'Meta Llama 3.2 3B Instruct',
    id: 'mlx-community/Llama-3.2-3B-Instruct-4bit',
    parameters: '3.2B',
    releaseDate: 'September 2024',
    architecture: {
      layers: 28,
      kvHeads: 8,
      headDim: 128,
      hiddenSize: 3072,
      vocabSize: 128256
    },
    kvCache: {
      sizeAt2K: '115 MB',
      sizeAt4K: '230 MB',
      sizeAt8K: '460 MB'
    },
    layerZones: {
      glutamate: { start: 0, end: 3, description: 'Raw activation' },
      gaba: { start: 3, end: 7, description: 'Signal sharpening' },
      ach: { start: 7, end: 17, description: 'Processing/learning' },
      ne: { start: 17, end: 24, description: 'Amplification' },
      dopamine: { start: 24, end: 28, description: 'Output' }
    },
    qualities: {
      speed: 'Fast',
      memory: 'Low',
      reasoning: 'Moderate',
      metacognition: 'Emerging',
      useCase: 'Balanced iteration, prototype experiments'
    },
    trainingNotes: [
      'Better layer zone resolution than 1B',
      'May show clearer neurotransmitter patterns',
      'Good balance of speed and capability',
      'Can validate before committing to 70B',
      'Reasonable for Socratic dialogue'
    ],
    color: '#2196F3'  // Blue - balanced
  },

  '70B': {
    name: 'Llama 3.3 70B',
    fullName: 'Meta Llama 3.3 70B Instruct',
    id: 'mlx-community/Llama-3.3-70B-Instruct-4bit',
    parameters: '70B',
    releaseDate: 'December 2024',
    architecture: {
      layers: 80,
      kvHeads: 8,
      headDim: 128,
      hiddenSize: 8192,
      vocabSize: 128256
    },
    kvCache: {
      sizeAt2K: '655 MB',
      sizeAt4K: '1.3 GB',
      sizeAt8K: '2.6 GB'
    },
    layerZones: {
      glutamate: { start: 0, end: 10, description: 'Raw activation' },
      gaba: { start: 10, end: 20, description: 'Signal sharpening (INHIBITION ZONE)' },
      ach: { start: 20, end: 50, description: 'Processing/learning' },
      ne: { start: 50, end: 70, description: 'Amplification' },
      dopamine: { start: 70, end: 80, description: 'Output (36.2% of total effect)' }
    },
    qualities: {
      speed: 'Slow',
      memory: 'High',
      reasoning: 'Advanced',
      metacognition: 'Strong',
      useCase: 'Full Socratic finetuning, production adapters'
    },
    trainingNotes: [
      'Clear layer zone differentiation observed',
      'Layers 71-80 concentrate 36.2% of behavioral change',
      'Layers 11-20 show NEGATIVE delta (inhibition zone)',
      'L74-78 dominated in Discourse 2 experiments',
      'Full neurotransmitter signal detection validated'
    ],
    color: '#9C27B0'  // Purple - full capability
  }
};

/**
 * Layer zone ratios (normalized to any model size)
 */
export const LAYER_ZONE_RATIOS = {
  glutamate: { start: 0.0, end: 0.125 },
  gaba: { start: 0.125, end: 0.25 },
  ach: { start: 0.25, end: 0.625 },
  ne: { start: 0.625, end: 0.875 },
  dopamine: { start: 0.875, end: 1.0 }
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
  return 'dopamine';  // Last zone
}

/**
 * Calculate consolidation weight for a layer
 * Based on LAYER_PROPAGATION_NEUROTRANSMITTER_MAPPING.md
 */
export function getLayerConsolidationWeight(layer, totalLayers, signals) {
  const zone = getZoneForLayer(layer, totalLayers);

  const baseWeights = {
    glutamate: 0.1,   // Minimal - preserve base
    gaba: 0.2,        // GABA gates inhibition zone
    ach: 0.5,         // ACh gates learning zone
    ne: 1.0,          // NE gates amplification
    dopamine: 1.5     // DA gates output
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
 * Model comparison for experiment selection
 */
export const MODEL_COMPARISON = [
  {
    feature: 'Parameters',
    '1B': '1.2B',
    '3B': '3.2B',
    '70B': '70B'
  },
  {
    feature: 'Layers',
    '1B': '16',
    '3B': '28',
    '70B': '80'
  },
  {
    feature: 'Training Speed',
    '1B': '~seconds/iteration',
    '3B': '~10s/iteration',
    '70B': '~minutes/iteration'
  },
  {
    feature: 'GABA Zone Layers',
    '1B': '2 layers (compressed)',
    '3B': '4 layers',
    '70B': '10 layers'
  },
  {
    feature: 'Metacognition',
    '1B': 'Limited',
    '3B': 'Emerging',
    '70B': 'Strong'
  },
  {
    feature: 'Speculative Role',
    '1B': 'Draft (System 1)',
    '3B': 'N/A',
    '70B': 'Verifier (System 2)'
  },
  {
    feature: 'Recommended For',
    '1B': 'Hypothesis testing',
    '3B': 'Prototype validation',
    '70B': 'Production finetuning'
  }
];

/**
 * Experimental recommendations by model
 */
export const EXPERIMENT_RECOMMENDATIONS = {
  '1B': {
    recommended: ['F4', 'F2'],  // Layer zones, consolidation vs none
    suitable: ['F1'],           // Random vs DA
    notRecommended: ['F6', 'F5'], // Human correlation, cross-scale
    reason: 'Fast iteration for basic hypothesis validation'
  },
  '3B': {
    recommended: ['F1', 'F2', 'F4'],
    suitable: ['F7', 'F3'],
    notRecommended: ['F6'],
    reason: 'Balanced capability for prototype experiments'
  },
  '70B': {
    recommended: ['F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7'],
    suitable: [],
    notRecommended: [],
    reason: 'Full capability for all experiments'
  }
};

/**
 * Default model for new sessions
 */
export const DEFAULT_MODEL = '3B';

/**
 * Get model by ID
 */
export function getModel(modelId) {
  return MODELS[modelId] || MODELS[DEFAULT_MODEL];
}

/**
 * Get all model IDs
 */
export function getModelIds() {
  return Object.keys(MODELS);
}
