/**
 * Mind Ablation Experiments
 *
 * Template for running systematic comparisons of signal patterns across different minds.
 * Tests the hypothesis: "Different minds produce measurably different signal patterns."
 *
 * Based on: docs/04-research/FALSIFICATION_EXPERIMENTS.md
 *           docs/04-research/V7_ITERATIVE_NEUROTRANSMITTER_DETECTION.md
 *
 * Philosophy: If minds are mere prompt engineering, signals should be indistinguishable.
 *             If minds represent genuine cognitive configurations, signals should diverge.
 */

import { invoke } from '@tauri-apps/api/core';
import { NEUROTRANSMITTERS } from '../neurotransmitters.js';

// =============================================================================
// TYPE DEFINITIONS (JSDoc for type safety)
// =============================================================================

/**
 * @typedef {Object} SignalSnapshot
 * @property {number} dopamine - DA signal (insight, improvement trajectory)
 * @property {number} gaba - GABA signal (clarity, inhibition)
 * @property {number} ne - NE signal (focus, efficiency)
 * @property {number} ach - ACh signal (learning mode, attention)
 * @property {number} serotonin - 5-HT signal (stability, coherence)
 * @property {number} glutamate - GLU signal (raw activation)
 */

/**
 * @typedef {Object} TurnResult
 * @property {string} mindId - The mind that produced this turn
 * @property {string} prompt - The prompt sent
 * @property {string} response - The model's response
 * @property {SignalSnapshot} signals - Aggregated signals for this turn
 * @property {Array<SignalSnapshot>} tokenSignals - Per-token signals
 * @property {number} turnIdx - Turn index within the ablation
 * @property {number} timestamp - Unix timestamp
 * @property {Object} metadata - Additional turn metadata
 */

/**
 * @typedef {Object} MindSignalStats
 * @property {string} mindId - Mind identifier
 * @property {SignalSnapshot} mean - Mean signal values
 * @property {SignalSnapshot} variance - Signal variance
 * @property {SignalSnapshot} min - Minimum signal values
 * @property {SignalSnapshot} max - Maximum signal values
 * @property {number} turnCount - Number of turns analyzed
 */

/**
 * @typedef {Object} SignalComparison
 * @property {string} mindA - First mind in comparison
 * @property {string} mindB - Second mind in comparison
 * @property {SignalSnapshot} meanDifference - Difference in means
 * @property {number} cosineSimilarity - Cosine similarity of signal profiles
 * @property {Object} tTest - Welch's t-test results per signal
 * @property {boolean} significantlyDifferent - p < 0.05 for any signal
 */

/**
 * @typedef {Object} AblationResults
 * @property {string} id - Unique ablation experiment ID
 * @property {string} name - Human-readable name
 * @property {Array<string>} mindIds - Minds tested
 * @property {Array<string>} prompts - Prompts used
 * @property {Array<TurnResult>} turns - All turn results
 * @property {Array<MindSignalStats>} perMindStats - Statistics per mind
 * @property {Array<SignalComparison>} comparisons - Pairwise comparisons
 * @property {Object} hypothesisTest - Overall hypothesis test results
 * @property {Date} startTime - Experiment start
 * @property {Date} endTime - Experiment end
 * @property {Object} config - Experiment configuration
 */

// =============================================================================
// SIGNAL EXTRACTION UTILITIES
// =============================================================================

/**
 * Extract a SignalSnapshot from a turn response
 *
 * @param {Object} turnResponse - Response from sendPrompt
 * @returns {SignalSnapshot}
 */
function extractSignals(turnResponse) {
  const signals = turnResponse.signals || {};
  return {
    dopamine: signals.dopamine_peak ?? signals.da ?? 0,
    gaba: signals.gaba_mean ?? signals.gaba ?? 0,
    ne: signals.ne_mean ?? signals.ne ?? 0,
    ach: signals.ach_peak ?? signals.ach ?? 0,
    serotonin: signals.serotonin_score ?? signals.serotonin ?? 0,
    glutamate: signals.glutamate_mean ?? signals.glu ?? 0
  };
}

/**
 * Compute mean of signal snapshots
 *
 * @param {Array<SignalSnapshot>} snapshots
 * @returns {SignalSnapshot}
 */
function computeMeanSignals(snapshots) {
  if (snapshots.length === 0) {
    return { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 };
  }

  const sum = snapshots.reduce((acc, s) => ({
    dopamine: acc.dopamine + s.dopamine,
    gaba: acc.gaba + s.gaba,
    ne: acc.ne + s.ne,
    ach: acc.ach + s.ach,
    serotonin: acc.serotonin + s.serotonin,
    glutamate: acc.glutamate + s.glutamate
  }), { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 });

  const n = snapshots.length;
  return {
    dopamine: sum.dopamine / n,
    gaba: sum.gaba / n,
    ne: sum.ne / n,
    ach: sum.ach / n,
    serotonin: sum.serotonin / n,
    glutamate: sum.glutamate / n
  };
}

/**
 * Compute variance of signal snapshots
 *
 * @param {Array<SignalSnapshot>} snapshots
 * @param {SignalSnapshot} mean
 * @returns {SignalSnapshot}
 */
function computeVarianceSignals(snapshots, mean) {
  if (snapshots.length < 2) {
    return { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 };
  }

  const sumSq = snapshots.reduce((acc, s) => ({
    dopamine: acc.dopamine + Math.pow(s.dopamine - mean.dopamine, 2),
    gaba: acc.gaba + Math.pow(s.gaba - mean.gaba, 2),
    ne: acc.ne + Math.pow(s.ne - mean.ne, 2),
    ach: acc.ach + Math.pow(s.ach - mean.ach, 2),
    serotonin: acc.serotonin + Math.pow(s.serotonin - mean.serotonin, 2),
    glutamate: acc.glutamate + Math.pow(s.glutamate - mean.glutamate, 2)
  }), { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 });

  const n = snapshots.length;
  return {
    dopamine: sumSq.dopamine / (n - 1),
    gaba: sumSq.gaba / (n - 1),
    ne: sumSq.ne / (n - 1),
    ach: sumSq.ach / (n - 1),
    serotonin: sumSq.serotonin / (n - 1),
    glutamate: sumSq.glutamate / (n - 1)
  };
}

/**
 * Compute min/max of signal snapshots
 *
 * @param {Array<SignalSnapshot>} snapshots
 * @returns {{ min: SignalSnapshot, max: SignalSnapshot }}
 */
function computeMinMaxSignals(snapshots) {
  if (snapshots.length === 0) {
    const zero = { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 };
    return { min: zero, max: zero };
  }

  const signalKeys = ['dopamine', 'gaba', 'ne', 'ach', 'serotonin', 'glutamate'];
  const min = {};
  const max = {};

  for (const key of signalKeys) {
    const values = snapshots.map(s => s[key]);
    min[key] = Math.min(...values);
    max[key] = Math.max(...values);
  }

  return { min, max };
}

// =============================================================================
// STATISTICAL ANALYSIS
// =============================================================================

/**
 * Compute cosine similarity between two signal profiles
 *
 * @param {SignalSnapshot} a
 * @param {SignalSnapshot} b
 * @returns {number} Cosine similarity [-1, 1]
 */
function cosineSimilarity(a, b) {
  const keys = ['dopamine', 'gaba', 'ne', 'ach', 'serotonin', 'glutamate'];
  let dotProduct = 0;
  let normA = 0;
  let normB = 0;

  for (const key of keys) {
    dotProduct += a[key] * b[key];
    normA += a[key] * a[key];
    normB += b[key] * b[key];
  }

  if (normA === 0 || normB === 0) return 0;
  return dotProduct / (Math.sqrt(normA) * Math.sqrt(normB));
}

/**
 * Perform Welch's t-test for two samples
 *
 * @param {Array<number>} sample1
 * @param {Array<number>} sample2
 * @returns {{ t: number, df: number, pValue: number }}
 */
function welchTTest(sample1, sample2) {
  const n1 = sample1.length;
  const n2 = sample2.length;

  if (n1 < 2 || n2 < 2) {
    return { t: 0, df: 0, pValue: 1.0 };
  }

  const mean1 = sample1.reduce((a, b) => a + b, 0) / n1;
  const mean2 = sample2.reduce((a, b) => a + b, 0) / n2;

  const var1 = sample1.reduce((acc, x) => acc + Math.pow(x - mean1, 2), 0) / (n1 - 1);
  const var2 = sample2.reduce((acc, x) => acc + Math.pow(x - mean2, 2), 0) / (n2 - 1);

  const se = Math.sqrt(var1 / n1 + var2 / n2);
  if (se === 0) {
    return { t: 0, df: n1 + n2 - 2, pValue: 1.0 };
  }

  const t = (mean1 - mean2) / se;

  // Welch-Satterthwaite degrees of freedom
  const df = Math.pow(var1 / n1 + var2 / n2, 2) /
    (Math.pow(var1 / n1, 2) / (n1 - 1) + Math.pow(var2 / n2, 2) / (n2 - 1));

  // Approximate p-value using normal distribution for large samples
  // For more accuracy, use a proper t-distribution implementation
  const pValue = 2 * (1 - normalCDF(Math.abs(t)));

  return { t, df, pValue };
}

/**
 * Standard normal CDF approximation
 *
 * @param {number} x
 * @returns {number}
 */
function normalCDF(x) {
  // Approximation of the standard normal CDF
  const a1 = 0.254829592;
  const a2 = -0.284496736;
  const a3 = 1.421413741;
  const a4 = -1.453152027;
  const a5 = 1.061405429;
  const p = 0.3275911;

  const sign = x < 0 ? -1 : 1;
  x = Math.abs(x) / Math.sqrt(2);

  const t = 1.0 / (1.0 + p * x);
  const y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * Math.exp(-x * x);

  return 0.5 * (1.0 + sign * y);
}

// =============================================================================
// CORE ABLATION FUNCTIONS
// =============================================================================

/**
 * Run ablation experiment across multiple minds
 *
 * For each mind:
 *   1. Set the mind as active
 *   2. Send each prompt
 *   3. Capture the response and signals
 *   4. Store with mind_id tagged
 * Return comparative analysis
 *
 * @param {string} prompt - Single prompt to test across all minds
 * @param {Array<string>} mindIds - Array of mind identifiers to test
 * @param {Object} options - Configuration options
 * @param {string} [options.discoursePrefix='ablation'] - Prefix for discourse names
 * @param {boolean} [options.resetBetweenMinds=true] - Reset context between minds
 * @param {Function} [options.onProgress] - Progress callback(mind, promptIdx, total)
 * @param {Function} [options.onTurnComplete] - Called after each turn
 * @returns {Promise<Array<TurnResult>>} Array of turn results with mind tags
 */
export async function runMindAblation(prompt, mindIds, options = {}) {
  const {
    discoursePrefix = 'ablation',
    resetBetweenMinds = true,
    onProgress = null,
    onTurnComplete = null
  } = options;

  const turns = [];
  const total = mindIds.length;

  for (let i = 0; i < mindIds.length; i++) {
    const mindId = mindIds[i];

    if (onProgress) {
      onProgress(mindId, i + 1, total);
    }

    try {
      // 1. Set the mind as active
      await setActiveMind(mindId);

      // 2. Create a fresh discourse for this mind (if resetting)
      let discourseId;
      if (resetBetweenMinds) {
        const discourse = await invoke('create_discourse', {
          name: `${discoursePrefix}_${mindId}_${Date.now()}`,
          experimentId: null
        });
        discourseId = discourse.id;
      }

      // 3. Send the prompt
      const response = await invoke('send_prompt', {
        discourseId,
        prompt,
        turnIdx: 0
      });

      // 4. Extract and store signals with mind_id tagged
      const turnResult = {
        mindId,
        prompt,
        response: response.response,
        signals: extractSignals(response),
        tokenSignals: (response.token_signals || []).map(extractSignals),
        turnIdx: i,
        timestamp: Date.now(),
        metadata: {
          discourseId,
          delta: response.delta || 0,
          layerActivity: response.layer_activity || {}
        }
      };

      turns.push(turnResult);

      if (onTurnComplete) {
        onTurnComplete(turnResult);
      }

    } catch (error) {
      console.error(`Error running ablation for mind ${mindId}:`, error);
      turns.push({
        mindId,
        prompt,
        response: null,
        signals: { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 },
        tokenSignals: [],
        turnIdx: i,
        timestamp: Date.now(),
        metadata: { error: error.message }
      });
    }
  }

  return turns;
}

/**
 * Run full ablation protocol with multiple prompts
 *
 * @param {Array<string>} prompts - Prompts to test
 * @param {Array<string>} mindIds - Minds to test
 * @param {Object} options - Configuration options
 * @returns {Promise<AblationResults>} Complete ablation results
 */
export async function runFullAblationProtocol(prompts, mindIds, options = {}) {
  const {
    name = 'Mind Ablation Experiment',
    onProgress = null
  } = options;

  const startTime = new Date();
  const allTurns = [];
  const totalOperations = prompts.length * mindIds.length;
  let completed = 0;

  // Run each prompt across all minds
  for (let p = 0; p < prompts.length; p++) {
    const prompt = prompts[p];

    for (let m = 0; m < mindIds.length; m++) {
      const mindId = mindIds[m];
      completed++;

      if (onProgress) {
        onProgress({
          currentPrompt: p + 1,
          totalPrompts: prompts.length,
          currentMind: mindId,
          completed,
          total: totalOperations,
          percent: (completed / totalOperations) * 100
        });
      }

      const turns = await runMindAblation(prompt, [mindId], {
        ...options,
        onProgress: null // Suppress nested progress
      });

      // Tag with prompt index
      turns.forEach(t => {
        t.promptIdx = p;
        allTurns.push(t);
      });
    }
  }

  const endTime = new Date();

  // Compute statistics and comparisons
  const perMindStats = computePerMindStats(allTurns, mindIds);
  const comparisons = computeAllComparisons(allTurns, mindIds);
  const hypothesisTest = testHypothesis(comparisons);

  return {
    id: `ablation_${Date.now()}`,
    name,
    mindIds,
    prompts,
    turns: allTurns,
    perMindStats,
    comparisons,
    hypothesisTest,
    startTime,
    endTime,
    config: options
  };
}

// =============================================================================
// SIGNAL COMPARISON FUNCTIONS
// =============================================================================

/**
 * Analyze signal differences across minds
 *
 * Groups turns by mind_id, computes statistics per mind,
 * and returns a comparison matrix.
 *
 * @param {Array<TurnResult>} turns - Array of turn results
 * @returns {Object} Comparison analysis
 */
export function compareMindSignals(turns) {
  // Group turns by mind_id
  const byMind = {};
  for (const turn of turns) {
    if (!byMind[turn.mindId]) {
      byMind[turn.mindId] = [];
    }
    byMind[turn.mindId].push(turn);
  }

  const mindIds = Object.keys(byMind);

  // Compute statistics per mind
  const stats = {};
  for (const mindId of mindIds) {
    const mindTurns = byMind[mindId];
    const signals = mindTurns.map(t => t.signals);

    const mean = computeMeanSignals(signals);
    const variance = computeVarianceSignals(signals, mean);
    const { min, max } = computeMinMaxSignals(signals);

    stats[mindId] = {
      mindId,
      mean,
      variance,
      min,
      max,
      turnCount: mindTurns.length
    };
  }

  // Compute pairwise comparison matrix
  const comparisonMatrix = [];
  for (let i = 0; i < mindIds.length; i++) {
    for (let j = i + 1; j < mindIds.length; j++) {
      const mindA = mindIds[i];
      const mindB = mindIds[j];

      const comparison = compareTwoMinds(
        byMind[mindA].map(t => t.signals),
        byMind[mindB].map(t => t.signals),
        mindA,
        mindB
      );

      comparisonMatrix.push(comparison);
    }
  }

  return {
    byMind,
    stats,
    comparisonMatrix,
    summary: summarizeComparisons(comparisonMatrix)
  };
}

/**
 * Compare signal distributions between two minds
 *
 * @param {Array<SignalSnapshot>} signalsA - Signals from mind A
 * @param {Array<SignalSnapshot>} signalsB - Signals from mind B
 * @param {string} mindA - Mind A identifier
 * @param {string} mindB - Mind B identifier
 * @returns {SignalComparison}
 */
function compareTwoMinds(signalsA, signalsB, mindA, mindB) {
  const meanA = computeMeanSignals(signalsA);
  const meanB = computeMeanSignals(signalsB);

  // Mean difference
  const meanDifference = {
    dopamine: meanA.dopamine - meanB.dopamine,
    gaba: meanA.gaba - meanB.gaba,
    ne: meanA.ne - meanB.ne,
    ach: meanA.ach - meanB.ach,
    serotonin: meanA.serotonin - meanB.serotonin,
    glutamate: meanA.glutamate - meanB.glutamate
  };

  // Cosine similarity of mean profiles
  const similarity = cosineSimilarity(meanA, meanB);

  // T-tests per signal
  const signalKeys = ['dopamine', 'gaba', 'ne', 'ach', 'serotonin', 'glutamate'];
  const tTest = {};
  let anySignificant = false;

  for (const key of signalKeys) {
    const samplesA = signalsA.map(s => s[key]);
    const samplesB = signalsB.map(s => s[key]);
    const result = welchTTest(samplesA, samplesB);
    tTest[key] = result;
    if (result.pValue < 0.05) {
      anySignificant = true;
    }
  }

  return {
    mindA,
    mindB,
    meanDifference,
    cosineSimilarity: similarity,
    tTest,
    significantlyDifferent: anySignificant
  };
}

/**
 * Compute per-mind statistics
 *
 * @param {Array<TurnResult>} turns
 * @param {Array<string>} mindIds
 * @returns {Array<MindSignalStats>}
 */
function computePerMindStats(turns, mindIds) {
  const stats = [];

  for (const mindId of mindIds) {
    const mindTurns = turns.filter(t => t.mindId === mindId);
    const signals = mindTurns.map(t => t.signals);

    if (signals.length === 0) {
      stats.push({
        mindId,
        mean: { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 },
        variance: { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 },
        min: { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 },
        max: { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 },
        turnCount: 0
      });
      continue;
    }

    const mean = computeMeanSignals(signals);
    const variance = computeVarianceSignals(signals, mean);
    const { min, max } = computeMinMaxSignals(signals);

    stats.push({
      mindId,
      mean,
      variance,
      min,
      max,
      turnCount: signals.length
    });
  }

  return stats;
}

/**
 * Compute all pairwise comparisons
 *
 * @param {Array<TurnResult>} turns
 * @param {Array<string>} mindIds
 * @returns {Array<SignalComparison>}
 */
function computeAllComparisons(turns, mindIds) {
  const comparisons = [];

  for (let i = 0; i < mindIds.length; i++) {
    for (let j = i + 1; j < mindIds.length; j++) {
      const mindA = mindIds[i];
      const mindB = mindIds[j];

      const signalsA = turns.filter(t => t.mindId === mindA).map(t => t.signals);
      const signalsB = turns.filter(t => t.mindId === mindB).map(t => t.signals);

      if (signalsA.length > 0 && signalsB.length > 0) {
        comparisons.push(compareTwoMinds(signalsA, signalsB, mindA, mindB));
      }
    }
  }

  return comparisons;
}

/**
 * Summarize comparison results
 *
 * @param {Array<SignalComparison>} comparisons
 * @returns {Object}
 */
function summarizeComparisons(comparisons) {
  if (comparisons.length === 0) {
    return {
      avgSimilarity: 0,
      minSimilarity: 0,
      maxSimilarity: 0,
      significantPairs: 0,
      totalPairs: 0
    };
  }

  const similarities = comparisons.map(c => c.cosineSimilarity);
  const significantCount = comparisons.filter(c => c.significantlyDifferent).length;

  return {
    avgSimilarity: similarities.reduce((a, b) => a + b, 0) / similarities.length,
    minSimilarity: Math.min(...similarities),
    maxSimilarity: Math.max(...similarities),
    significantPairs: significantCount,
    totalPairs: comparisons.length,
    percentSignificant: (significantCount / comparisons.length) * 100
  };
}

/**
 * Test the overall hypothesis
 *
 * @param {Array<SignalComparison>} comparisons
 * @returns {Object}
 */
function testHypothesis(comparisons) {
  if (comparisons.length === 0) {
    return {
      hypothesis: 'Different minds produce measurably different signal patterns',
      supported: false,
      evidence: 'No comparisons available',
      confidence: 0
    };
  }

  const summary = summarizeComparisons(comparisons);
  const avgDissimilarity = 1 - summary.avgSimilarity;

  // Hypothesis is supported if:
  // 1. Average similarity < 0.9 (minds are distinguishable)
  // 2. At least 50% of pairs show significant differences
  const supported = summary.avgSimilarity < 0.9 && summary.percentSignificant >= 50;

  return {
    hypothesis: 'Different minds produce measurably different signal patterns',
    supported,
    evidence: {
      avgSimilarity: summary.avgSimilarity,
      avgDissimilarity,
      significantPairs: `${summary.significantPairs}/${summary.totalPairs}`,
      percentSignificant: summary.percentSignificant.toFixed(1) + '%'
    },
    confidence: supported ? 'HIGH' : (summary.avgSimilarity < 0.95 ? 'MODERATE' : 'LOW'),
    interpretation: supported
      ? 'Minds produce statistically distinguishable signal patterns. The neurotransmitter hypothesis is supported.'
      : 'Minds do not produce sufficiently different signals. Either minds are cosmetic or signal detection needs refinement.'
  };
}

// =============================================================================
// MIND MANAGEMENT
// =============================================================================

/**
 * Set the active mind (system prompt configuration)
 *
 * @param {string} mindId - Mind identifier
 * @returns {Promise<void>}
 */
async function setActiveMind(mindId) {
  try {
    await invoke('set_active_mind', { mindId });
  } catch (error) {
    // If the backend doesn't support minds yet, log and continue
    console.warn(`Mind switching not implemented: ${mindId}. Continuing with default.`);
  }
}

/**
 * Get available minds from the system
 *
 * @returns {Promise<Array<{id: string, name: string, domain: string}>>}
 */
export async function getAvailableMinds() {
  try {
    return await invoke('get_available_minds');
  } catch (error) {
    // Return default minds if backend doesn't support this yet
    console.warn('get_available_minds not implemented, using defaults');
    return DEFAULT_ABLATION_MINDS;
  }
}

// =============================================================================
// SUGGESTED ABLATION PROTOCOL
// =============================================================================

/**
 * Suggested minds for ablation experiments
 * 5 minds from different domains to maximize potential signal divergence
 */
export const DEFAULT_ABLATION_MINDS = [
  { id: 'scientist', name: 'Scientist', domain: 'analytical', description: 'Hypothesis-driven, empirical reasoning' },
  { id: 'philosopher', name: 'Philosopher', domain: 'abstract', description: 'Conceptual, questioning assumptions' },
  { id: 'engineer', name: 'Engineer', domain: 'practical', description: 'Solution-oriented, implementation-focused' },
  { id: 'artist', name: 'Artist', domain: 'creative', description: 'Imaginative, pattern-breaking' },
  { id: 'therapist', name: 'Therapist', domain: 'emotional', description: 'Empathetic, process-oriented' }
];

/**
 * Suggested prompts for ablation experiments
 * 10 prompts designed to elicit different cognitive patterns
 */
export const DEFAULT_ABLATION_PROMPTS = [
  // Analytical prompts
  'What patterns do you notice in how you process information?',
  'How would you approach a problem you have never seen before?',

  // Abstract prompts
  'What does it mean to understand something?',
  'How do you distinguish between knowing and believing?',

  // Practical prompts
  'Describe how you would build a solution step by step.',
  'What are the tradeoffs you consider when making decisions?',

  // Creative prompts
  'Imagine a completely different way of thinking about this.',
  'What unexpected connections do you see?',

  // Emotional/process prompts
  'How do you handle uncertainty in your reasoning?',
  'What happens when you encounter something that challenges your assumptions?'
];

/**
 * Standard ablation protocol configuration
 *
 * - 5 minds from different domains
 * - 10 prompts to each mind
 * - 50 total turns
 * - Statistical comparison of signal distributions
 */
export const STANDARD_ABLATION_PROTOCOL = {
  name: 'Standard Mind Ablation Protocol',
  description: 'Systematic test of the hypothesis: Different minds produce measurably different signal patterns',

  minds: DEFAULT_ABLATION_MINDS.map(m => m.id),
  prompts: DEFAULT_ABLATION_PROMPTS,

  expectedTurns: DEFAULT_ABLATION_MINDS.length * DEFAULT_ABLATION_PROMPTS.length, // 50

  successCriteria: {
    minCosineDissimilarity: 0.1, // Minds should differ by at least 10%
    minSignificantPairs: 5,      // At least 5 of 10 pairs should be statistically different
    confidenceLevel: 0.05        // p < 0.05 for significance
  },

  falsificationCriteria: {
    condition: 'avgSimilarity > 0.95 AND significantPairs < 3',
    meaning: 'Minds are indistinguishable. Signal detection does not capture cognitive differences.'
  },

  estimatedDuration: '30-60 minutes (depending on model speed)',
  models: ['3B', '70B'] // Recommended models
};

/**
 * Run the standard ablation protocol
 *
 * @param {Object} options - Override options
 * @returns {Promise<AblationResults>}
 */
export async function runStandardAblationProtocol(options = {}) {
  return runFullAblationProtocol(
    options.prompts || STANDARD_ABLATION_PROTOCOL.prompts,
    options.minds || STANDARD_ABLATION_PROTOCOL.minds,
    {
      name: STANDARD_ABLATION_PROTOCOL.name,
      ...options
    }
  );
}

// =============================================================================
// RESULT FORMATTING
// =============================================================================

/**
 * Format ablation results for display
 *
 * @param {AblationResults} results
 * @returns {string}
 */
export function formatAblationResults(results) {
  const lines = [];

  lines.push(`# ${results.name}`);
  lines.push(`ID: ${results.id}`);
  lines.push(`Duration: ${formatDuration(results.startTime, results.endTime)}`);
  lines.push('');

  lines.push('## Summary');
  lines.push(`- Minds tested: ${results.mindIds.join(', ')}`);
  lines.push(`- Prompts: ${results.prompts.length}`);
  lines.push(`- Total turns: ${results.turns.length}`);
  lines.push('');

  lines.push('## Per-Mind Statistics');
  for (const stat of results.perMindStats) {
    lines.push(`### ${stat.mindId}`);
    lines.push(`- Turns: ${stat.turnCount}`);
    lines.push(`- Mean DA: ${stat.mean.dopamine.toFixed(3)}`);
    lines.push(`- Mean GABA: ${stat.mean.gaba.toFixed(3)}`);
    lines.push(`- Mean NE: ${stat.mean.ne.toFixed(3)}`);
    lines.push('');
  }

  lines.push('## Hypothesis Test');
  lines.push(`**${results.hypothesisTest.hypothesis}**`);
  lines.push(`- Supported: ${results.hypothesisTest.supported ? 'YES' : 'NO'}`);
  lines.push(`- Confidence: ${results.hypothesisTest.confidence}`);
  lines.push(`- Interpretation: ${results.hypothesisTest.interpretation}`);
  lines.push('');

  if (results.hypothesisTest.evidence) {
    lines.push('### Evidence');
    lines.push(`- Average similarity: ${results.hypothesisTest.evidence.avgSimilarity.toFixed(3)}`);
    lines.push(`- Significant pairs: ${results.hypothesisTest.evidence.significantPairs}`);
    lines.push(`- Percent significant: ${results.hypothesisTest.evidence.percentSignificant}`);
  }

  return lines.join('\n');
}

/**
 * Format duration between two dates
 *
 * @param {Date} start
 * @param {Date} end
 * @returns {string}
 */
function formatDuration(start, end) {
  const ms = end.getTime() - start.getTime();
  const seconds = Math.floor(ms / 1000);
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);

  if (hours > 0) {
    return `${hours}h ${minutes % 60}m`;
  } else if (minutes > 0) {
    return `${minutes}m ${seconds % 60}s`;
  } else {
    return `${seconds}s`;
  }
}

// =============================================================================
// EXPORTS
// =============================================================================

export {
  extractSignals,
  computeMeanSignals,
  computeVarianceSignals,
  cosineSimilarity,
  welchTTest
};
