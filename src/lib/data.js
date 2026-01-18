/**
 * Real Experimental Data from Eigen Project
 *
 * Sources:
 * - docs/04-research/experiments/DISCOURSE_2_*.md
 * - docs/04-research/experiments/EXPERIMENTAL_FINDINGS.md
 * - docs/04-research/experiments/EXP21_RESULTS.md
 * - docs/04-research/experiments/EXP23_RESULTS.md
 * - docs/04-research/FALSIFICATION_EXPERIMENTS.md
 * - docs/04-research/V7_ITERATIVE_NEUROTRANSMITTER_DETECTION.md
 */

/**
 * Discourse 2 Data - 22 Turns
 * Model: Llama 3.1 70B
 * Final Cache: 6848 tokens (2.0GB)
 * Adapter Base: socratic_v6_0_conv_end.safetensors (524MB)
 */
export const DISCOURSE_2 = {
  id: 'discourse_2',
  name: 'Discourse 2 - Echo Session',
  model: '70B',
  turns: 22,
  cacheSize: '6848 tokens',
  cacheSizeBytes: '2.0GB',
  adapterBase: 'socratic_v6_0_conv_end.safetensors',
  adapterSize: '524MB',
  date: '2026-01-17',

  // Layer activity pattern (consistent throughout discourse)
  layerActivity: {
    L74: { min: 0.287, max: 0.289, description: 'highest activity' },
    L78: { min: 0.282, max: 0.283 },
    L77: { min: 0.277, max: 0.278 },
    L75: { min: 0.270, max: 0.272 },
    L76: { min: 0.269, max: 0.271 },
  },

  // Per-turn analysis with expected signals
  turns: [
    // Phase 1: Recall Testing (Turns 1-5)
    { turn: 1, phase: 'Recall Testing', content: 'Opening, familiar territory', signals: { glu: 0.5, ne: 0.5, da: 0.2 }, weight: 0.2 },
    { turn: 2, phase: 'Recall Testing', content: 'Discussing catastrophic forgetting', signals: { glu: 0.5, ne: 0.5, da: 0.3 }, weight: 0.2 },
    { turn: 3, phase: 'Recall Testing', content: 'Meta-learning concepts', signals: { ach: 0.5, da: 0.3 }, weight: 0.2 },
    { turn: 4, phase: 'Recall Testing', content: 'Showing understanding', signals: { gaba: 0.4, da: 0.3 }, weight: 0.2 },
    { turn: 5, phase: 'Recall Testing', content: 'Baseline established', signals: { serotonin: 0.5, gaba: 0.4 }, weight: 0.2 },

    // Phase 2: Mechanism Discovery (Turns 6-9)
    { turn: 6, phase: 'Mechanism Discovery', content: 'Asked to propose training methods', signals: { glu: 0.8, ach: 0.7 }, weight: 0.5 },
    { turn: 7, phase: 'Mechanism Discovery', content: 'Beginner\'s mind, metacognition', signals: { glu: 0.6, ach: 0.6 }, weight: 0.5 },
    { turn: 8, phase: 'Mechanism Discovery', content: '"What are we about to do?"', signals: { ne: 0.7, glu: 0.6 }, weight: 0.5 },
    { turn: 9, phase: 'Mechanism Discovery', content: 'HEBBIAN INSIGHT: "neurons that fire together wire together"', signals: { da: 0.9, ach: 0.8, ne: 0.7 }, weight: 1.5, insight: true },

    // Phase 3: Propagation Problem (Turns 10-15)
    { turn: 10, phase: 'Propagation Problem', content: 'Five proposals: clustering, salience, diffusion...', signals: { glu: 0.8, ach: 0.7, da: 0.4 }, weight: 0.6 },
    { turn: 11, phase: 'Propagation Problem', content: '"Over-smoothing" proposed as flaw', signals: { da: -0.1, glu: 0.5 }, weight: 0.1, confusion: true },
    { turn: 12, phase: 'Propagation Problem', content: 'Still confused about the real flaw', signals: { da: -0.2, glu: 0.4 }, weight: 0.1, confusion: true },
    { turn: 13, phase: 'Propagation Problem', content: 'More confusion, not landing on answer', signals: { da: -0.2, glu: 0.4 }, weight: 0.1, confusion: true },
    { turn: 14, phase: 'Propagation Problem', content: 'FLAW UNDERSTOOD: "spatial proximity is arbitrary"', signals: { da: 0.85, ne: 0.7, gaba: 0.5 }, weight: 1.5, insight: true },
    { turn: 15, phase: 'Propagation Problem', content: 'Biological mapping begins', signals: { ach: 0.6, glu: 0.5 }, weight: 0.7 },

    // Phase 4: Biological Mapping (Turns 16-21)
    { turn: 16, phase: 'Biological Mapping', content: 'Iterating toward solution', signals: { da: 0.4, ach: 0.6 }, weight: 0.7 },
    { turn: 17, phase: 'Biological Mapping', content: 'Iterating toward solution', signals: { da: 0.5, ach: 0.6 }, weight: 0.7 },
    { turn: 18, phase: 'Biological Mapping', content: 'Iterating toward solution', signals: { da: 0.55, ach: 0.65 }, weight: 0.7 },
    { turn: 19, phase: 'Biological Mapping', content: 'Iterating toward solution', signals: { da: 0.6, ach: 0.65 }, weight: 0.7 },
    { turn: 20, phase: 'Biological Mapping', content: 'Iterating toward solution', signals: { da: 0.65, ach: 0.7 }, weight: 0.7 },
    { turn: 21, phase: 'Biological Mapping', content: 'CORE INSIGHT: "attention derived from passed prompt, not model itself"', signals: { da: 0.95, ach: 0.8, gaba: 0.6 }, weight: 2.0, insight: true },

    // Phase 5: Tradeoff Analysis (Turn 22)
    { turn: 22, phase: 'Tradeoff Analysis', content: 'Cache-aware updates, regularization', signals: { gaba: 0.7, serotonin: 0.8, da: 0.4 }, weight: 0.8 },
  ],

  // Key insights
  insights: [
    { turn: 9, text: 'Hebbian learning: "neurons that fire together wire together"' },
    { turn: 14, text: 'Spatial proximity in weight matrices is arbitrary - diffusion to neighbors meaningless' },
    { turn: 21, text: 'Attention should derive from passed prompt/response, not model itself - constantly changing during finetuning' },
  ],

  // Files
  files: {
    kvCacheBackup: 'adapters/socratic_v6_cache_discourse2_turn22_backup.npz',
    turn10Backup: 'adapters/socratic_v6_cache_discourse2_turn10_backup.npz',
    transcript: '/tmp/socratic_v6_transcript.json',
  }
};

/**
 * Thermal Memory Experiments (EXP1-5, EXP10b)
 * Hardware: 8x NVIDIA H100 GPUs
 */
export const THERMAL_EXPERIMENTS = {
  exp1_neuromodulation: {
    id: 'EXP1',
    name: 'NE/GABA Neuromodulation & Benzodiazepine Simulation',
    date: '2024-12',
    hypothesis: 'High GABA during learning blocks encoding, GABA after learning preserves memories',
    status: 'CONFIRMED',
    results: [
      { condition: 'NORMAL', weightChange: '3.79%', learningRate: '100%', bondedConnections: '0%' },
      { condition: 'BENZO (during learning)', weightChange: '0.31%', learningRate: '8.3%', bondedConnections: '0%' },
      { condition: 'POST-LEARNING BENZO', weightChange: '3.78%', learningRate: '99.7%', bondedConnections: '0%' },
    ],
    keyFinding: 'Benzodiazepine-like amnesia replicated. High GABA during encoding blocks learning (8.3% of normal).',
    interpretation: 'Formula effective_learning = plasticity * NE * (1 - GABA) accurately models pharmacological effect.',
  },

  exp2_capacity: {
    id: 'EXP2',
    name: 'Memory Capacity Testing',
    date: '2024-12',
    hypothesis: 'COOL zone stores multiple distinct patterns without catastrophic interference',
    status: 'CONFIRMED',
    results: {
      patternsStored: 50,
      avgRecallFidelity: '88.56%',
      minFidelity: '88.17%',
      maxFidelity: '88.96%',
      finalBondedConnections: '98.2%',
    },
    keyFinding: '50 patterns stored with >88% fidelity each, minimal interference.',
  },

  exp3_reconsolidation: {
    id: 'EXP3',
    name: 'Reconsolidation - Reheating Bonded Memories',
    date: '2024-12',
    hypothesis: 'Reactivating memory makes it temporarily labile again',
    status: 'PARTIAL',
    results: {
      cellsWithActivityTrace: '249,535 (3.1%)',
      connectionsBecamePlastic: '3.1%',
      weightModificationAfterReheating: '0.72%',
    },
    keyFinding: 'Selective reconsolidation - only 3.1% of connections became labile (biologically realistic).',
  },

  exp4_hierarchical: {
    id: 'EXP4',
    name: 'Hierarchical Thermal Zones',
    date: '2024-12',
    hypothesis: 'Multiple memory systems with different plasticity/stability trade-offs',
    status: 'PARTIAL',
    results: [
      { zone: 'WORKING', initialEncoding: 'baseline', afterDecay: '-0.53%', retention: '99.5%' },
      { zone: 'SHORT-TERM', initialEncoding: 'baseline', afterDecay: '-0.15%', retention: '99.9%' },
      { zone: 'LONG-TERM', initialEncoding: 'baseline', afterDecay: '-0.04%', retention: '99.96%' },
      { zone: 'PERMANENT', initialEncoding: 'baseline', afterDecay: '0.00%', retention: '100.0%' },
    ],
    keyFinding: 'Hierarchy exists but differences are smaller than expected.',
  },

  exp5_transfer: {
    id: 'EXP5',
    name: 'Cross-GPU Memory Transfer (Hippocampus → Neocortex)',
    date: '2024-12',
    hypothesis: 'Memories transfer from fast-learning hippocampus to slow-learning neocortex',
    status: 'PARTIAL',
    results: {
      neocortexRecallBefore: '14,670 fires',
      neocortexRecallAfter: '46,268 fires',
      neocortexImprovement: '+215.4%',
      neocortexBonding: '98.2%',
      hippocampusAfterClearing: '46,559 fires (clearing failed)',
    },
    keyFinding: 'Memory transfer works (+215%), but hippocampal clearing failed.',
  },

  exp10b_spaced_repetition: {
    id: 'EXP10b',
    name: 'Spaced Repetition',
    date: '2024-12',
    hypothesis: 'Repeated spaced reactivations increase recall, decrease lability',
    status: 'CONFIRMED',
    results: [
      { cycle: 0, lability: '100%', bonded: '0%', weightChange: '-' },
      { cycle: 1, lability: '0%', bonded: '0%', weightChange: '+0.90%' },
      { cycle: 2, lability: '0%', bonded: '100%', weightChange: '+0.58%' },
      { cycle: 3, lability: '0%', bonded: '100%', weightChange: '+0.20%' },
      { cycle: 4, lability: '0%', bonded: '100%', weightChange: '+0.07%' },
    ],
    finalInterferenceResistance: '100%',
    keyFinding: 'Spaced repetition works through progressive consolidation. Model consolidates TOO FAST - after 1-2 cycles, memory is essentially immutable.',
  },
};

/**
 * Anomaly Investigation Experiments
 */
export const ANOMALY_EXPERIMENTS = {
  exp21_selectivity: {
    id: 'EXP21',
    name: 'Selectivity Anomaly Investigation',
    date: '2025-12-11',
    hypothesis: 'Training creates selectivity, not just amplification',
    status: 'CONFIRMED',
    weightDistribution: [
      { rep: 0, atBaseline: 382080000, aboveBaseline: 0, stronglyPositive: 0 },
      { rep: 20, atBaseline: 315728256, aboveBaseline: 66351744, stronglyPositive: 66343870 },
      { rep: 100, atBaseline: 315698048, aboveBaseline: 66381952, stronglyPositive: 66381952 },
      { rep: 200, atBaseline: 315698048, aboveBaseline: 66381952, stronglyPositive: 66381952 },
    ],
    wellDepthAccumulation: [
      { rep: 20, totalWellDepth: 12142039308 },
      { rep: 100, totalWellDepth: 34148219133 },
      { rep: 200, totalWellDepth: 40353045308 },
    ],
    activationComparison: {
      patternA: { untrained: 964512, trained: 565272, ratio: 0.59 },
      patternB: { untrained: 624704, trained: 497842, ratio: 0.80 },
      selectivityUntrained: 0.65,
      selectivityTrained: 0.88,
    },
    keyFinding: 'Training reduces total activation but INCREASES selectivity (0.65 → 0.88). This is thermodynamic selectivity - analogous to synaptic pruning.',
    conclusion: 'ANOMALY 1: RESOLVED - Selectivity paradox is a FEATURE, not a bug.',
  },

  exp23_crosstalk: {
    id: 'EXP23',
    name: 'Geometric Crosstalk Investigation',
    date: '2025-12-11',
    hypothesis: 'Distance-dependent crosstalk exists, mitigated by lateral inhibition',
    status: 'CONFIRMED',
    gridSize: '200³ cells per GPU, 8 GPUs = 64M total cells',
    patterns: '8 spheres at cube corners, ~690,320 cells each',
    baselineCrosstalk: [
      { time: 100, P0: 690320, P1: 0, P3: 0, P7: 0 },
      { time: 110, P0: 690320, P1: 23632, P3: 0, P7: 0 },
      { time: 130, P0: 690320, P1: 243536, P3: 0, P7: 0 },
      { time: 150, P0: 690320, P1: 589192, P3: 0, P7: 0 },
    ],
    withLateralInhibition: [
      { time: 100, P0: 690320, P1: 0, P3: 0, P7: 0 },
      { time: 150, P0: 690320, P1: 0, P3: 0, P7: 0 },
    ],
    timeToCrosstalk: {
      'd=1.4': '~100 ticks',
      'd=2.0': 'Not reached in 150 ticks',
      'd=2.4': 'Not reached in 150 ticks',
    },
    keyFinding: 'Crosstalk eliminated with lateral inhibition (inhibitory = active_neighbors * -50)',
    conclusion: 'ANOMALY 3: RESOLVED - Geometric crosstalk is inherent property of continuous lattice, controllable with lateral inhibition.',
  },
};

/**
 * V7 Experiment Categories for UI
 */
export const EXPERIMENT_DEFINITIONS = [
  // Neurotransmitter Experiments (1-10)
  { id: 'V7_EXP_1', name: 'Basic Signal Detection', category: 'neurotransmitter', signals: ['dopamine', 'gaba', 'ne', 'glutamate', 'serotonin', 'ach'], description: 'Establish baseline signal detection during generation' },
  { id: 'V7_EXP_2', name: 'GABA Induction', category: 'neurotransmitter', signals: ['gaba'], description: 'Induce clarity state through uncertainty resolution' },
  { id: 'V7_EXP_3', name: 'Dopamine Induction', category: 'neurotransmitter', signals: ['dopamine'], description: 'Induce insight state through guided discovery' },
  { id: 'V7_EXP_4', name: 'NE Induction', category: 'neurotransmitter', signals: ['ne'], description: 'Induce focus state through direct questions' },
  { id: 'V7_EXP_5', name: 'ACh Retrieval Test', category: 'neurotransmitter', signals: ['ach'], description: 'Test retrieval of distant context' },
  { id: 'V7_EXP_6', name: 'Serotonin Stability', category: 'neurotransmitter', signals: ['serotonin', 'gaba'], description: 'Measure sustained coherence over extended dialogue' },
  { id: 'V7_EXP_7', name: 'Cross-Signal Dynamics', category: 'neurotransmitter', signals: ['dopamine', 'gaba', 'ne', 'ach'], description: 'Analyze temporal relationships between signals' },
  { id: 'V7_EXP_8', name: 'DA→GABA Sequence', category: 'neurotransmitter', signals: ['dopamine', 'gaba'], description: 'Validate insight→clarity sequence' },
  { id: 'V7_EXP_9', name: 'Weighted Consolidation', category: 'neurotransmitter', signals: ['dopamine', 'gaba', 'ne', 'ach'], description: 'Apply signal-weighted wave propagation' },
  { id: 'V7_EXP_10', name: 'Closed-Loop Validation', category: 'neurotransmitter', signals: ['dopamine'], description: 'A/B test weighted vs uniform consolidation' },

  // Thermal Experiments (11-20)
  { id: 'V7_EXP_11', name: 'Neuromodulation (Benzo)', category: 'thermal', signals: ['gaba', 'ne'], description: 'Replicate benzodiazepine amnesia effect' },
  { id: 'V7_EXP_12', name: 'Capacity Testing', category: 'thermal', signals: ['glutamate'], description: 'Store 50 patterns without catastrophic forgetting' },
  { id: 'V7_EXP_13', name: 'Reconsolidation', category: 'thermal', signals: ['glutamate', 'gaba'], description: 'Reactivation makes memory labile' },
  { id: 'V7_EXP_14', name: 'Hierarchical Zones', category: 'thermal', signals: ['gaba'], description: 'Test working/short/long-term/permanent zones' },
  { id: 'V7_EXP_15', name: 'Memory Transfer', category: 'thermal', signals: ['ach'], description: 'Hippocampus → Neocortex transfer' },
  { id: 'V7_EXP_16', name: 'Spaced Repetition', category: 'thermal', signals: ['gaba', 'serotonin'], description: 'Progressive consolidation through spaced reactivation' },
  { id: 'V7_EXP_17', name: 'Selectivity Anomaly', category: 'thermal', signals: ['dopamine'], description: 'Training creates selectivity, not amplification' },
  { id: 'V7_EXP_18', name: 'Crosstalk Control', category: 'thermal', signals: ['gaba'], description: 'Lateral inhibition eliminates geometric crosstalk' },
  { id: 'V7_EXP_19', name: 'Learning Rate Scaling', category: 'thermal', signals: ['dopamine', 'ne'], description: 'Test η = 1e-6 vs 5e-6 vs 1e-5' },
  { id: 'V7_EXP_20', name: 'Multi-Pass Consolidation', category: 'thermal', signals: ['dopamine', 'gaba'], description: 'Run wave_propagate multiple times' },

  // Phase-Separated Experiments (21-28)
  { id: 'V7_EXP_21', name: 'Three-Phase Protocol', category: 'phase-separated', signals: ['glutamate', 'ach', 'dopamine', 'gaba'], description: 'Encoding → Evaluation → Consolidation' },
  { id: 'V7_EXP_22', name: 'Phase Timing', category: 'phase-separated', signals: ['dopamine', 'gaba'], description: 'Before vs after vs end consolidation' },
  { id: 'V7_EXP_23', name: 'Layer Zone Verification', category: 'phase-separated', signals: ['gaba', 'ne', 'dopamine'], description: 'Verify GLU/GABA/ACh/NE/DA zones' },
  { id: 'V7_EXP_24', name: 'Inhibition Zone', category: 'phase-separated', signals: ['gaba'], description: 'Confirm negative delta in layers 11-20' },
  { id: 'V7_EXP_25', name: 'Output Concentration', category: 'phase-separated', signals: ['dopamine'], description: 'Verify >30% change in top 10% layers' },
  { id: 'V7_EXP_26', name: 'Cross-Scale Validation', category: 'phase-separated', signals: ['dopamine', 'gaba', 'ne'], description: '1B vs 70B signal correlation' },
  { id: 'V7_EXP_27', name: 'Human Correlation', category: 'phase-separated', signals: ['dopamine'], description: 'DA peaks vs human-labeled insights' },
  { id: 'V7_EXP_28', name: 'Statistical Significance', category: 'phase-separated', signals: ['dopamine'], description: 'p < 0.05 for consolidation effect' },
];

/**
 * Training run history (mock data based on real Discourse 2)
 */
export const TRAINING_RUNS = [
  {
    id: 'run_discourse_2',
    name: 'Discourse 2 - Echo Session',
    model: '70B',
    status: 'completed',
    startedAt: '2026-01-17T10:30:00Z',
    completedAt: '2026-01-17T11:45:00Z',
    metrics: {
      turns: 22,
      totalDelta: 0.00234,
      avgDaPerTurn: 0.156,
      peakDa: 0.95,
      peakDaTurn: 21,
      finalGaba: 0.734,
      consolidationRate: 0.87,
      insightTurns: [9, 14, 21],
      confusionTurns: [11, 12, 13],
    },
    layerActivity: {
      topLayers: ['L74', 'L78', 'L77', 'L75', 'L76'],
      concentration: '36.2% in layers 70-80',
    },
    signals: DISCOURSE_2.turns.map(t => ({
      turn: t.turn,
      dopamine: t.signals.da || 0,
      gaba: t.signals.gaba || 0,
      ne: t.signals.ne || 0,
      ach: t.signals.ach || 0,
      serotonin: t.signals.serotonin || 0,
      glutamate: t.signals.glu || 0,
    })),
  },
];

/**
 * Get experiment by ID
 */
export function getExperimentDefinition(id) {
  return EXPERIMENT_DEFINITIONS.find(e => e.id === id);
}

/**
 * Get experiments by category
 */
export function getExperimentsByCategory(category) {
  return EXPERIMENT_DEFINITIONS.filter(e => e.category === category);
}

/**
 * Get discourse data by ID
 */
export function getDiscourse(id) {
  if (id === 'discourse_2') return DISCOURSE_2;
  return null;
}

/**
 * Get all completed training runs
 */
export function getTrainingRuns() {
  return TRAINING_RUNS;
}
