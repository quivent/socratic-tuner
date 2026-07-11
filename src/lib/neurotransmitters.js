/**
 * Neurotransmitter definitions and color schemes
 *
 * Based on V7 research:
 * - Dopamine: Insight, reward, improvement trajectory
 * - GABA: Clarity, inhibition, consolidation
 * - Norepinephrine: Focus, efficiency, noise filtering
 * - Acetylcholine: Learning mode, attention, retrieval
 * - Serotonin: Stability, sustained coherence
 * - Glutamate: Raw activation, firing magnitude
 */

export const NEUROTRANSMITTERS = {
  dopamine: {
    name: 'Dopamine',
    shortName: 'DA',
    color: '#FFD700',        // Gold
    colorRGB: [255, 215, 0],
    bgColor: 'rgba(255, 215, 0, 0.15)',
    description: 'Insight spike, improvement trajectory, reward prediction error',
    biology: 'Motivation, wanting, reward prediction error',
    implementation: 'da = fire[t] - fire[t-1]',
    phase: 'Evaluation',
    icon: '⚡',
    // Reward-prediction error is bidirectional: dips below baseline (negative PE) are meaningful.
    polarity: 'bipolar',
    range: [-1, 1],
    baseline: 0,
    thresholds: { low: 0.2, high: 0.5 }
  },

  gaba: {
    name: 'GABA',
    shortName: 'GABA',
    color: '#4169E1',        // Royal Blue
    colorRGB: [65, 105, 225],
    bgColor: 'rgba(65, 105, 225, 0.15)',
    description: 'Clarity, calm, inhibition, not overfiring',
    biology: 'Raises threshold, prevents over-excitation',
    implementation: '1.0 / (1.0 + entropy + variance)',
    phase: 'Consolidation',
    icon: '🌊',
    polarity: 'unipolar',
    range: [0, 1],
    baseline: 0,
    thresholds: { low: 0.4, high: 0.7 }
  },

  ne: {
    name: 'Norepinephrine',
    shortName: 'NE',
    color: '#DC143C',        // Crimson
    colorRGB: [220, 20, 60],
    bgColor: 'rgba(220, 20, 60, 0.15)',
    description: 'Focus, efficiency, noise filtering, directness',
    biology: 'Alertness, signal clarity',
    implementation: '|fire - baseline|',
    phase: 'Encoding',
    icon: '🎯',
    polarity: 'unipolar',
    range: [0, 1],
    baseline: 0,
    thresholds: { low: 0.3, high: 0.6 }
  },

  ach: {
    name: 'Acetylcholine',
    shortName: 'ACh',
    color: '#32CD32',        // Lime Green
    colorRGB: [50, 205, 50],
    bgColor: 'rgba(50, 205, 50, 0.15)',
    description: 'Learning mode, attention to context, retrieval',
    biology: 'Focus, memory consolidation',
    implementation: 'distant_attention / recent_attention',
    phase: 'Encoding',
    icon: '🧠',
    polarity: 'unipolar',
    range: [0, 1],
    baseline: 0,
    thresholds: { low: 0.3, high: 0.6 }
  },

  serotonin: {
    name: 'Serotonin',
    shortName: '5-HT',
    color: '#9370DB',        // Medium Purple
    colorRGB: [147, 112, 219],
    bgColor: 'rgba(147, 112, 219, 0.15)',
    description: 'Sustained coherence, patience, stability',
    biology: 'Mood regulation, stability',
    implementation: '1.0 / (1.0 + variance(gaba))',
    phase: 'Gate',
    icon: '☯️',
    polarity: 'unipolar',
    range: [0, 1],
    baseline: 0,
    thresholds: { low: 0.4, high: 0.7 }
  },

  glutamate: {
    name: 'Glutamate',
    shortName: 'GLU',
    color: '#FFFFFF',        // White
    colorRGB: [255, 255, 255],
    bgColor: 'rgba(255, 255, 255, 0.15)',
    description: 'Raw activation, firing magnitude',
    biology: 'Primary excitatory signal',
    implementation: 'mean(|KV values|)',
    phase: 'Encoding',
    icon: '✨',
    polarity: 'unipolar',
    range: [0, 1],
    baseline: 0,
    thresholds: { low: 0.3, high: 0.6 }
  }
};

/**
 * Canonical display order of the six neurotransmitter signals.
 * Exported so components stop re-declaring their own copies.
 */
export const SIGNAL_ORDER = ['dopamine', 'gaba', 'ne', 'ach', 'serotonin', 'glutamate'];

/**
 * Learning phases from the three-phase model
 */
export const LEARNING_PHASES = {
  encoding: {
    name: 'Encoding',
    description: 'Patterns form in KV cache, weights are plastic',
    dominant: ['glutamate', 'ach'],
    active: ['ne', 'dopamine'],
    suppressed: ['gaba'],
    color: '#FF6B6B'
  },
  evaluation: {
    name: 'Evaluation',
    description: 'Which patterns were improving? Mark for consolidation',
    dominant: ['dopamine'],
    active: ['ne', 'serotonin'],
    suppressed: [],
    color: '#FFD93D'
  },
  consolidation: {
    name: 'Consolidation',
    description: 'Plasticity decreases, patterns freeze into weights',
    dominant: ['gaba'],
    active: ['serotonin'],
    suppressed: ['glutamate'],
    color: '#6BCB77'
  }
};

/**
 * Get color with opacity
 */
export function getColorWithOpacity(nt, opacity) {
  const { colorRGB } = NEUROTRANSMITTERS[nt];
  return `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, ${opacity})`;
}

/**
 * Get gradient for signal strength visualization
 */
export function getSignalGradient(nt, value) {
  const { colorRGB } = NEUROTRANSMITTERS[nt];
  const intensity = Math.min(1, Math.max(0, value));
  return `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, ${0.3 + intensity * 0.7})`;
}

/**
 * Format signal value for display. Guards against undefined/null/NaN
 * (returns a zero-valued string at the requested precision) so callers
 * never throw on a missing signal.
 */
export function formatSignalValue(value, precision = 3) {
  const n = Number(value);
  return (Number.isFinite(n) ? n : 0).toFixed(precision);
}

/**
 * Get signal status text. Thresholds are read from each signal's own
 * definition (single source of truth); a legacy fallback map preserves
 * identical output if a definition ever lacks thresholds.
 */
export function getSignalStatus(nt, value) {
  const fallback = {
    dopamine: { low: 0.2, high: 0.5 },
    gaba: { low: 0.4, high: 0.7 },
    ne: { low: 0.3, high: 0.6 },
    ach: { low: 0.3, high: 0.6 },
    serotonin: { low: 0.4, high: 0.7 },
    glutamate: { low: 0.3, high: 0.6 }
  };

  const { low, high } = (NEUROTRANSMITTERS[nt] && NEUROTRANSMITTERS[nt].thresholds) || fallback[nt];

  if (value < low) return 'Low';
  if (value > high) return 'High';
  return 'Normal';
}

/**
 * Normalize a raw signal value into [0,1] for display using the signal's
 * declared polarity/range/baseline.
 *
 * - unipolar signals: clamped to their range then scaled to [0,1].
 * - bipolar signals (e.g. dopamine RPE): the baseline maps to 0.5 so that
 *   negative prediction-error "dips" are preserved below the midline instead
 *   of being clamped away.
 *
 * Additive helper — existing components are unaffected until they opt in.
 */
export function normalizeSignal(nt, raw) {
  const def = NEUROTRANSMITTERS[nt];
  const n = Number(raw);
  if (!def || !Number.isFinite(n)) return 0;
  const [min, max] = def.range || [0, 1];
  if (def.polarity === 'bipolar') {
    const base = def.baseline ?? 0;
    const span = Math.max(Math.abs(max - base), Math.abs(base - min)) || 1;
    return Math.min(1, Math.max(0, 0.5 + (n - base) / (2 * span)));
  }
  const span = (max - min) || 1;
  return Math.min(1, Math.max(0, (n - min) / span));
}

/**
 * Pick a readable text color (black/white) to render on top of a signal's
 * color, using relative luminance (WCAG-style). Useful for legend chips —
 * e.g. white Glutamate needs dark text.
 */
export function getTextOn(nt) {
  const rgb = (NEUROTRANSMITTERS[nt] && NEUROTRANSMITTERS[nt].colorRGB) || [0, 0, 0];
  const [r, g, b] = rgb.map(c => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  });
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return luminance > 0.5 ? '#0a0a0f' : '#ffffff';
}

/**
 * V8 Neurotransmitter Zone Mappings (per-head architecture)
 * Based on V8_CONCEPT_BOUNDARY_LEARNING.md
 *
 * NOTE: These zones map model layers to neurotransmitter analogs
 * Colors match the neurotransmitter definitions above for consistency
 */
export const V8_ZONES = {
  glu: {
    name: 'Glutamate Zone',
    layers: [0, 10],
    system: 'Base Activation',
    color: '#FFFFFF', // White - matches glutamate definition
    icon: '✨',
    computation: 'sum(activation[0:10]) - base firing'
  },
  gaba: {
    name: 'GABA Zone',
    layers: [10, 20],
    system: 'Inhibition/Filtering',
    color: '#4169E1', // Blue - matches GABA definition
    icon: '🌊',
    computation: 'delta(activation[10:20]) - NEGATIVE = filtering worked'
  },
  ne: {
    name: 'Norepinephrine Zone',
    layers: [20, 35],
    system: 'Signal Amplification',
    color: '#DC143C', // Red - matches NE definition
    icon: '🎯',
    computation: 'peak(activation[20:35]) - signal strength'
  },
  ach: {
    name: 'Acetylcholine Zone',
    layers: [35, 50],
    system: 'Focus/Attention',
    color: '#32CD32', // Green - matches ACh definition
    icon: '🧠',
    computation: 'attention_entropy[35:50] - low entropy = focused'
  },
  serotonin: {
    name: 'Serotonin Zone',
    layers: [50, 65],
    system: 'Stability/Coherence',
    color: '#9370DB', // Purple - matches serotonin definition
    icon: '☯️',
    computation: 'variance(activation[50:65]) - low variance = stable'
  },
  da: {
    name: 'Dopamine Zone',
    layers: [65, 80],
    system: 'Reward/Metacognition',
    color: '#FFD700', // Gold - matches dopamine definition
    icon: '⚡',
    computation: 'delta(activation[65:80]) - metacognitive shift'
  }
};

/**
 * Zone color lookup by zone key (glu, gaba, ne, ach, da, serotonin)
 * Derived from V8_ZONES for consistency across all components.
 */
export const ZONE_COLORS = Object.fromEntries(
  Object.entries(V8_ZONES).map(([key, zone]) => [key, zone.color])
);

/**
 * Zone display name lookup by zone key
 */
export const ZONE_NAMES = Object.fromEntries(
  Object.entries(V8_ZONES).map(([key, zone]) => [key, zone.name.replace(' Zone', '')])
);

/**
 * Get zone key for layer index
 */
export function getZoneForLayer(layer) {
  if (layer < 10) return 'glu';
  if (layer < 20) return 'gaba';
  if (layer < 35) return 'ne';
  if (layer < 50) return 'ach';
  if (layer < 65) return 'serotonin';
  return 'da';
}

/**
 * Get zone color for layer index
 */
export function getZoneColorForLayer(layer) {
  return V8_ZONES[getZoneForLayer(layer)].color;
}

/**
 * Speculative decoding signals
 *
 * These are learning signals derived from draft/target model mismatch.
 * The rejection pattern IS the dopamine-like surprise signal.
 */
export const SPECULATIVE_SIGNALS = {
  rejection_rate: {
    name: 'Rejection Rate',
    shortName: 'RR',
    color: '#FF6B6B',
    colorRGB: [255, 107, 107],
    bgColor: 'rgba(255, 107, 107, 0.15)',
    description: 'Fraction of draft tokens rejected by target model',
    interpretation: 'High rejection rate = many corrections needed = high learning signal',
    biology: 'Prediction error detection',
    implementation: '1 - acceptance_rate',
    phase: 'Evaluation',
    icon: '❌'
  },

  kl_divergence: {
    name: 'KL Divergence',
    shortName: 'KL',
    color: '#FFD700',  // Gold - same as dopamine
    colorRGB: [255, 215, 0],
    bgColor: 'rgba(255, 215, 0, 0.15)',
    description: 'Probability mismatch between draft and target predictions',
    interpretation: 'High KL = draft was very wrong = strong learning signal',
    biology: 'Dopamine-like surprise signal (prediction error magnitude)',
    implementation: 'D_KL(draft || target) = sum(target * log(target / draft))',
    phase: 'Evaluation',
    icon: '📊'
  },

  acceptance_streak: {
    name: 'Acceptance Streak',
    shortName: 'AS',
    color: '#4169E1',  // Royal Blue - like GABA
    colorRGB: [65, 105, 225],
    bgColor: 'rgba(65, 105, 225, 0.15)',
    description: 'Longest sequence of consecutively accepted tokens',
    interpretation: 'High streak = model is confident and stable',
    biology: 'Serotonin-like stability signal',
    implementation: 'max(consecutive_accepts)',
    phase: 'Gate',
    icon: '✓'
  },

  confidence_delta: {
    name: 'Confidence Delta',
    shortName: 'Δ',
    color: '#32CD32',  // Lime Green
    colorRGB: [50, 205, 50],
    bgColor: 'rgba(50, 205, 50, 0.15)',
    description: 'Difference between target and draft model confidence',
    interpretation: 'Positive = target more confident than draft',
    biology: 'Certainty gradient',
    implementation: 'mean(target_confidence - draft_confidence)',
    phase: 'Evaluation',
    icon: '📈'
  }
};

/**
 * Get color with opacity for speculative signals
 */
export function getSpeculativeColorWithOpacity(signal, opacity) {
  const { colorRGB } = SPECULATIVE_SIGNALS[signal];
  return `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, ${opacity})`;
}

/**
 * Get gradient for speculative signal strength
 */
export function getSpeculativeGradient(signal, value) {
  const { colorRGB } = SPECULATIVE_SIGNALS[signal];
  const intensity = Math.min(1, Math.max(0, value));
  return `rgba(${colorRGB[0]}, ${colorRGB[1]}, ${colorRGB[2]}, ${0.3 + intensity * 0.7})`;
}

/**
 * Signal property mapping for each neurotransmitter key
 * Maps neurotransmitter keys to their corresponding signal property names
 */
const SIGNAL_PROPERTY_MAP = {
  dopamine: 'dopamine_peak',
  gaba: 'gaba_mean',
  ne: 'ne_mean',
  ach: 'ach_peak',
  serotonin: 'serotonin_score',
  glutamate: 'glutamate_mean'
};

/**
 * Extract the appropriate signal value for a given neurotransmitter key
 * @param {Object} signals - The signals object from a turn
 * @param {string} ntKey - Neurotransmitter key (dopamine, gaba, ne, ach, serotonin, glutamate)
 * @returns {number} The signal value, or 0 if not found
 */
export function getSignalValue(signals, ntKey) {
  if (!signals) return 0;
  const propertyName = SIGNAL_PROPERTY_MAP[ntKey];
  if (!propertyName) return 0;
  return signals[propertyName] ?? 0;
}
