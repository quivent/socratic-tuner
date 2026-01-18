/**
 * Experiment Definitions for Socratic Finetuning
 *
 * Based on: docs/04-research/FALSIFICATION_EXPERIMENTS.md
 *           docs/04-research/V7_ITERATIVE_NEUROTRANSMITTER_DETECTION.md
 *
 * Philosophy: "A theory that can't be falsified isn't useful."
 * These experiments are designed to prove us WRONG.
 */

/**
 * Falsification Experiments (F1-F7)
 * Priority ordered - if F2 fails, stop everything
 */
export const FALSIFICATION_EXPERIMENTS = {
  F2: {
    id: 'F2',
    name: 'Consolidation vs No Consolidation',
    priority: 1,
    estimatedDuration: '2 hours',
    description: 'Does consolidation help at all?',
    claim: 'Wave propagation consolidation produces persistent learning',
    hypothesis: 'With consolidation, recall will exceed no-consolidation baseline',
    conditions: [
      {
        name: 'with_consolidation',
        description: 'Run discourse → consolidate → save adapter → fresh session → test recall'
      },
      {
        name: 'without_consolidation',
        description: 'Run discourse → NO consolidation → save unchanged adapter → fresh session → test recall'
      }
    ],
    falsificationCriteria: [
      { condition: 'recall_without ≈ recall_with', meaning: 'Consolidation does not help' },
      { condition: 'recall_without > recall_with', meaning: 'Consolidation is harmful' }
    ],
    ifFails: 'STOP EVERYTHING. The entire approach is wrong.',
    models: ['1B', '3B', '70B'],
    category: 'core'
  },

  F1: {
    id: 'F1',
    name: 'Random vs DA Weighting',
    priority: 2,
    estimatedDuration: '4 hours',
    description: 'Does DA weighting beat random?',
    claim: 'DA-weighted consolidation produces better retention than random weighting',
    hypothesis: 'DA-weighted recall > random recall > inverted recall',
    conditions: [
      {
        name: 'da_weighted',
        description: 'Consolidate with DA-computed weights'
      },
      {
        name: 'random_weighted',
        description: 'Consolidate with random weights'
      },
      {
        name: 'inverted_weighted',
        description: 'Consolidate with 1.0 - normalized(DA weights)'
      }
    ],
    falsificationCriteria: [
      { condition: 'recall_random ≈ recall_da', meaning: 'Signal detection does not help' },
      { condition: 'recall_inverted ≈ recall_da', meaning: 'Weighting does not matter at all' },
      { condition: 'recall_inverted > recall_da', meaning: 'Our theory is backwards' }
    ],
    ifFails: 'Signal detection is unnecessary. Simplify to uniform consolidation.',
    models: ['1B', '3B', '70B'],
    category: 'core'
  },

  F7: {
    id: 'F7',
    name: 'Effect Size is Noise',
    priority: 3,
    estimatedDuration: '1 day',
    description: 'Is the effect statistically significant?',
    claim: 'Consolidation produces statistically significant effects',
    hypothesis: 'p-value < 0.05 when comparing consolidation vs baseline',
    conditions: [
      {
        name: 'consolidation_trials',
        description: 'Run same protocol 10 times with consolidation'
      },
      {
        name: 'baseline_trials',
        description: 'Run same protocol 10 times without consolidation'
      }
    ],
    falsificationCriteria: [
      { condition: 'p_value > 0.05', meaning: 'Effect is within noise' },
      { condition: 'variance is high', meaning: 'Effect is unreliable' }
    ],
    ifFails: 'Need larger effect size. Try higher learning rate.',
    models: ['3B', '70B'],
    category: 'validation'
  },

  F6: {
    id: 'F6',
    name: 'Signals vs Human Judgment',
    priority: 4,
    estimatedDuration: '4 hours',
    description: 'Do signals correlate with human-identified insights?',
    claim: 'High-DA moments correspond to human-identified insights',
    hypothesis: 'Top 25% DA-ranked turns overlap >50% with top 25% human-ranked turns',
    conditions: [
      {
        name: 'signal_detection',
        description: 'Run discourse, detect signals, rank by DA'
      },
      {
        name: 'human_labeling',
        description: 'Have human label insight moments (blind to signals)'
      }
    ],
    falsificationCriteria: [
      { condition: 'overlap < 0.3', meaning: 'DA does not detect insights' },
      { condition: 'random achieves same overlap', meaning: 'Detection is no better than chance' }
    ],
    ifFails: 'Signal definitions are wrong. Need better measurement approach.',
    models: ['70B'],
    category: 'validation'
  },

  F4: {
    id: 'F4',
    name: 'Layer Zones Don\'t Exist',
    priority: 5,
    estimatedDuration: '2 hours',
    description: 'Do layer zones have functional roles?',
    claim: 'Different layers map to different neurotransmitter-like functions',
    hypothesis: 'Inhibition zone shows negative delta, output layers concentrate >30% of change',
    conditions: [
      {
        name: 'inhibition_test',
        description: 'Check if layers 11-20 (or 2-4 for 1B) show negative delta'
      },
      {
        name: 'concentration_test',
        description: 'Check if top 10% layers have >30% of total delta'
      },
      {
        name: 'consistency_test',
        description: 'Check if pattern correlation >0.8 across multiple discourses'
      }
    ],
    falsificationCriteria: [
      { condition: 'no inhibition zone', meaning: 'GABA mapping is wrong' },
      { condition: 'no output concentration', meaning: 'DA mapping is wrong' },
      { condition: 'patterns inconsistent', meaning: 'Zones are noise, not signal' }
    ],
    ifFails: 'Layer zone theory is wrong. Treat all layers uniformly.',
    models: ['1B', '3B', '70B'],
    category: 'architecture'
  },

  F5: {
    id: 'F5',
    name: '1B ≠ 70B',
    priority: 6,
    estimatedDuration: '4 hours',
    description: 'Does the model apply across scales?',
    claim: 'The neurotransmitter model applies across model scales',
    hypothesis: 'Pattern correlation >0.7 between 1B (normalized) and 70B signals',
    conditions: [
      {
        name: '1b_signals',
        description: 'Run identical discourse on 1B, detect signals'
      },
      {
        name: '70b_signals',
        description: 'Run identical discourse on 70B, detect signals'
      },
      {
        name: 'normalize_and_compare',
        description: 'Normalize 16 layers to 80, compute correlation'
      }
    ],
    falsificationCriteria: [
      { condition: 'correlation < 0.5', meaning: 'Model scale changes phenomenon fundamentally' },
      { condition: 'qualitative differences', meaning: 'Theory is model-specific, not general' }
    ],
    ifFails: 'Theory may only apply to large models.',
    models: ['1B', '70B'],
    category: 'generalization'
  },

  F3: {
    id: 'F3',
    name: 'Timing Doesn\'t Matter',
    priority: 7,
    estimatedDuration: '4 hours',
    description: 'Does consolidation timing affect results?',
    claim: 'Learning during input processing (before response) is better than after',
    hypothesis: 'before_response recall > after_response recall > end_only recall',
    conditions: [
      {
        name: 'before_response',
        description: 'Consolidate BEFORE generating response each turn'
      },
      {
        name: 'after_response',
        description: 'Consolidate AFTER generating response each turn'
      },
      {
        name: 'end_only',
        description: 'Consolidate at END of discourse only (V6 current)'
      }
    ],
    falsificationCriteria: [
      { condition: 'all three produce same recall', meaning: 'Timing does not matter' },
      { condition: 'after_response > before_response', meaning: 'Our timing theory is wrong' }
    ],
    ifFails: 'Timing insight may be conceptually nice but practically irrelevant.',
    models: ['3B', '70B'],
    category: 'timing'
  }
};

/**
 * V7 Iterative Experiments (from V7_ITERATIVE_NEUROTRANSMITTER_DETECTION.md)
 */
export const V7_EXPERIMENTS = {
  iter1_basic_detection: {
    id: 'iter1_basic_detection',
    name: 'Basic Signal Detection',
    iteration: 1,
    description: 'Establish baseline signal detection',
    objectives: [
      'Measure raw signals without consolidation',
      'Establish signal baselines and ranges',
      'Validate measurement code works'
    ],
    protocol: [
      'Run 5-turn discourse without consolidation',
      'Record all 6 signals per token',
      'Compute statistics and distributions'
    ],
    successCriteria: [
      'All signals produce non-zero values',
      'Distributions are reasonable (not degenerate)',
      'Can identify high/low signal moments'
    ],
    models: ['1B', '3B']
  },

  iter2_da_weighting: {
    id: 'iter2_da_weighting',
    name: 'DA-Weighted Consolidation',
    iteration: 2,
    description: 'Test dopamine-weighted consolidation',
    objectives: [
      'Apply DA weights during consolidation',
      'Compare to uniform weighting',
      'Measure retention difference'
    ],
    protocol: [
      'Run discourse, detect DA per turn',
      'Consolidate with DA weights',
      'Test recall vs uniform consolidation'
    ],
    successCriteria: [
      'DA-weighted recall > uniform recall',
      'Effect is reproducible (3+ runs)'
    ],
    models: ['3B', '70B']
  },

  iter3_gaba_gate: {
    id: 'iter3_gaba_gate',
    name: 'GABA as Consolidation Gate',
    iteration: 3,
    description: 'Test GABA-gated consolidation',
    objectives: [
      'Only consolidate when GABA is high (clarity)',
      'Compare to always-consolidate',
      'Test benzodiazepine insight: learning during high-GABA = amnesia?'
    ],
    protocol: [
      'Run discourse, detect GABA state',
      'Gate consolidation on GABA threshold',
      'Compare retention patterns'
    ],
    successCriteria: [
      'GABA-gated produces different (hopefully better) retention',
      'Can identify optimal GABA threshold'
    ],
    models: ['3B', '70B']
  },

  iter4_zone_specific: {
    id: 'iter4_zone_specific',
    name: 'Zone-Specific Consolidation',
    iteration: 4,
    description: 'Apply different weights to different layer zones',
    objectives: [
      'Weight consolidation by layer zone',
      'Focus on output layers (70-80)',
      'Minimal weight on early layers (0-10)'
    ],
    protocol: [
      'Compute zone-specific weights from signals',
      'Apply weighted consolidation',
      'Compare to uniform layer weighting'
    ],
    successCriteria: [
      'Zone-weighted outperforms uniform',
      'Output layers show expected concentration'
    ],
    models: ['70B']
  },

  iter5_three_phase: {
    id: 'iter5_three_phase',
    name: 'Three-Phase Learning',
    iteration: 5,
    description: 'Implement Encoding → Evaluation → Consolidation cycle',
    objectives: [
      'Separate the three phases',
      'Apply phase-appropriate signals',
      'Test timing hypothesis'
    ],
    protocol: [
      'Phase 1: Process input (GLU, ACh active)',
      'Phase 2: Evaluate (DA marks insights)',
      'Phase 3: Consolidate (GABA gates)'
    ],
    successCriteria: [
      'Three-phase outperforms single-phase',
      'Timing matters measurably'
    ],
    models: ['70B']
  },

  iter6_full_validation: {
    id: 'iter6_full_validation',
    name: 'Full Protocol Validation',
    iteration: 6,
    description: 'Complete validation with all falsification tests',
    objectives: [
      'Run all falsification experiments',
      'Compile statistical evidence',
      'Document what works and what doesn\'t'
    ],
    protocol: [
      'Run F1-F7 in priority order',
      'Stop if any core experiment fails',
      'Document all results'
    ],
    successCriteria: [
      'Core experiments (F1, F2, F7) pass',
      'Effect size is statistically significant',
      'Theory survives falsification attempts'
    ],
    models: ['70B']
  }
};

/**
 * All experiments indexed by category
 */
export const EXPERIMENT_CATEGORIES = {
  falsification: {
    name: 'Falsification Tests',
    description: 'Experiments designed to prove us wrong',
    experiments: Object.values(FALSIFICATION_EXPERIMENTS),
    philosophy: 'If it survives, we can build with confidence. If it fails, we learn something important.'
  },
  iterative: {
    name: 'V7 Iterative Development',
    description: 'Progressive experiments building on each success',
    experiments: Object.values(V7_EXPERIMENTS),
    philosophy: 'Each iteration adds one capability and validates it works.'
  }
};

/**
 * Get experiment by ID
 */
export function getExperiment(id) {
  return FALSIFICATION_EXPERIMENTS[id] || V7_EXPERIMENTS[id];
}

/**
 * Get experiments suitable for a model
 */
export function getExperimentsForModel(modelId) {
  const experiments = [];

  for (const exp of Object.values(FALSIFICATION_EXPERIMENTS)) {
    if (exp.models.includes(modelId)) {
      experiments.push({ ...exp, category: 'falsification' });
    }
  }

  for (const exp of Object.values(V7_EXPERIMENTS)) {
    if (exp.models.includes(modelId)) {
      experiments.push({ ...exp, category: 'iterative' });
    }
  }

  return experiments;
}

/**
 * Get recommended experiment order for a model
 */
export function getRecommendedOrder(modelId) {
  const experiments = getExperimentsForModel(modelId);

  // Sort by priority for falsification, by iteration for V7
  return experiments.sort((a, b) => {
    if (a.category === 'falsification' && b.category === 'falsification') {
      return a.priority - b.priority;
    }
    if (a.category === 'iterative' && b.category === 'iterative') {
      return a.iteration - b.iteration;
    }
    // Falsification first
    return a.category === 'falsification' ? -1 : 1;
  });
}
