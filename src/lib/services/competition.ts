/**
 * Competition Service - TypeScript wrapper for Tauri signal competition commands
 *
 * Provides a common interface for different signal extraction approaches
 * to compete on predicting learning outcomes.
 *
 * The question: Which signal framing best predicts learning?
 * - Linear parameterization (biological, info-theoretic, thermodynamic, topological)
 * - Architectural (per-head, attention vs MLP, residual stream)
 */

import { invoke } from '@tauri-apps/api/core';

// =============================================================================
// TYPE DEFINITIONS (matching Rust structs)
// =============================================================================

/**
 * How the learning label was determined
 */
export type LabelSource =
  | { type: 'PerplexityDelta'; before: number; after: number; threshold: number }
  | { type: 'CapabilityGain'; test_name: string }
  | { type: 'HumanLabel'; annotator: string }
  | { type: 'BehavioralChange'; metric: string; delta: number }
  | { type: 'Composite'; sources: string[] };

/**
 * What we're trying to predict: Did learning happen on this turn?
 */
export interface LearningOutcome {
  /** Turn identifier */
  turn_id: string;
  /** Ground truth: Was this a learning moment? */
  is_learning_moment: boolean;
  /** Confidence in the label (0-1) */
  label_confidence: number;
  /** How the label was determined */
  label_source: LabelSource;
  /** Quantitative measure of learning magnitude (optional) */
  learning_magnitude?: number;
}

/**
 * A prediction from a signal extractor
 */
export interface LearningPrediction {
  /** Predicted probability of learning (0-1) */
  score: number;
  /** Confidence in the prediction (0-1) */
  confidence: number;
  /** Which features contributed most: [feature_name, value] */
  top_features: [string, number][];
  /** Raw feature values */
  features: number[];
}

/**
 * Results from evaluating a predictor
 */
export interface PredictorEvaluation {
  /** Name of the predictor (e.g., 'biological', 'information', 'thermodynamic') */
  predictor_name: string;
  /** Area under ROC curve (0-1, higher is better) */
  auc_roc: number;
  /** Classification accuracy at threshold 0.5 */
  accuracy: number;
  /** Precision: TP / (TP + FP) */
  precision: number;
  /** Recall: TP / (TP + FN) */
  recall: number;
  /** F1 score: harmonic mean of precision and recall */
  f1: number;
  /** Calibration error: mean absolute difference between predicted prob and actual frequency */
  calibration_error: number;
  /** Individual predictions: [turn_id, score, actual_label] */
  predictions: [string, number, boolean][];
}

/**
 * KV cache data structure for signal extraction
 * This is a simplified representation; actual structure depends on model
 */
export interface KVCache {
  /** Number of layers */
  num_layers: number;
  /** Number of attention heads */
  num_heads: number;
  /** Key cache values (flattened) */
  keys: number[];
  /** Value cache values (flattened) */
  values: number[];
  /** Sequence length */
  seq_len: number;
  /** Hidden dimension */
  hidden_dim: number;
}

/**
 * Competition statistics
 */
export interface CompetitionStats {
  /** Number of recorded outcomes */
  num_samples: number;
  /** Number of predictors in competition */
  num_predictors: number;
  /** Names of predictors */
  predictor_names: string[];
}

// =============================================================================
// SERVICE FUNCTIONS
// =============================================================================

/**
 * Create a new signal competition with all default predictors.
 *
 * Initializes a competition with the following predictors:
 * - biological: Neurotransmitter-based (dopamine, GABA, NE)
 * - information: Information-theoretic (novelty, compression)
 * - thermodynamic: Energy-based (work output, cooling rate)
 * - topological: Manifold-based (attractor shift, basin stability)
 * - architectural: First-principles (induction heads, MLP balance)
 *
 * @returns Promise that resolves when competition is created
 * @throws Error if competition creation fails
 */
export async function createCompetition(): Promise<void> {
  return await invoke('create_competition');
}

/**
 * Record a turn with predictions from all predictors.
 *
 * This function:
 * 1. Passes the KV cache to each predictor
 * 2. Collects predictions from all predictors
 * 3. Stores the predictions alongside the ground truth outcome
 *
 * @param kvCache - Current KV cache state
 * @param prevKv - Previous KV cache state (for delta computation), or null
 * @param outcome - Ground truth learning outcome for this turn
 * @returns Promise that resolves when recording is complete
 * @throws Error if recording fails
 */
export async function recordTurn(
  kvCache: KVCache,
  prevKv: KVCache | null,
  outcome: LearningOutcome
): Promise<void> {
  return await invoke('record_competition_turn', {
    kvCache,
    prevKv,
    outcome,
  });
}

/**
 * Evaluate all predictors and return rankings.
 *
 * Computes metrics for each predictor:
 * - AUC-ROC: Area under the receiver operating characteristic curve
 * - Accuracy: Fraction of correct predictions at threshold 0.5
 * - Precision: True positives / (True positives + False positives)
 * - Recall: True positives / (True positives + False negatives)
 * - F1: Harmonic mean of precision and recall
 * - Calibration error: How well predicted probabilities match actual frequencies
 *
 * @returns Array of evaluations, one per predictor
 * @throws Error if evaluation fails or no samples recorded
 */
export async function evaluate(): Promise<PredictorEvaluation[]> {
  return await invoke('evaluate_competition');
}

/**
 * Generate a human-readable comparison report.
 *
 * Returns a markdown-formatted table with:
 * - Rank by AUC-ROC
 * - Predictor name
 * - All metrics
 *
 * @returns Formatted report string
 * @throws Error if report generation fails
 */
export async function getReport(): Promise<string> {
  return await invoke('get_competition_report');
}

/**
 * Get the name of the best predictor by AUC-ROC.
 *
 * @returns Name of the best predictor, or null if no samples recorded
 * @throws Error if evaluation fails
 */
export async function getBestPredictor(): Promise<string | null> {
  return await invoke('get_best_predictor');
}

/**
 * Clear all recorded outcomes and predictions.
 *
 * Resets the competition to initial state while keeping predictors.
 *
 * @returns Promise that resolves when cleared
 * @throws Error if clearing fails
 */
export async function clearCompetition(): Promise<void> {
  return await invoke('clear_competition');
}

/**
 * Get current competition statistics.
 *
 * @returns Statistics about the current competition state
 * @throws Error if stats retrieval fails
 */
export async function getCompetitionStats(): Promise<CompetitionStats> {
  return await invoke('get_competition_stats');
}

/**
 * Get prediction for a single turn from all predictors (without recording).
 *
 * Useful for live visualization of predictions during generation.
 *
 * @param kvCache - Current KV cache state
 * @param prevKv - Previous KV cache state, or null
 * @returns Array of predictions, one per predictor
 * @throws Error if prediction fails
 */
export async function getPredictions(
  kvCache: KVCache,
  prevKv: KVCache | null
): Promise<{ predictor_name: string; prediction: LearningPrediction }[]> {
  return await invoke('get_competition_predictions', {
    kvCache,
    prevKv,
  });
}

/**
 * Export competition results to JSON.
 *
 * @param path - File path to export to
 * @returns Promise that resolves when export is complete
 * @throws Error if export fails
 */
export async function exportResults(path: string): Promise<void> {
  return await invoke('export_competition_results', { path });
}

/**
 * Import competition results from JSON.
 *
 * @param path - File path to import from
 * @returns Promise that resolves when import is complete
 * @throws Error if import fails
 */
export async function importResults(path: string): Promise<void> {
  return await invoke('import_competition_results', { path });
}

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/**
 * Create a LearningOutcome from perplexity delta.
 *
 * @param turnId - Turn identifier
 * @param before - Perplexity before this turn
 * @param after - Perplexity after this turn
 * @param threshold - Delta threshold for learning (default 0.1)
 * @returns LearningOutcome object
 */
export function outcomeFromPerplexityDelta(
  turnId: string,
  before: number,
  after: number,
  threshold: number = 0.1
): LearningOutcome {
  const delta = before - after;
  const isLearning = delta > threshold;
  const magnitude = Math.max(0, delta);

  return {
    turn_id: turnId,
    is_learning_moment: isLearning,
    label_confidence: Math.min(1, Math.abs(delta) / threshold),
    label_source: {
      type: 'PerplexityDelta',
      before,
      after,
      threshold,
    },
    learning_magnitude: magnitude,
  };
}

/**
 * Create a LearningOutcome from human label.
 *
 * @param turnId - Turn identifier
 * @param isLearning - Whether this was a learning moment
 * @param annotator - Name of the annotator
 * @param confidence - Confidence in the label (0-1)
 * @param magnitude - Optional learning magnitude
 * @returns LearningOutcome object
 */
export function outcomeFromHumanLabel(
  turnId: string,
  isLearning: boolean,
  annotator: string,
  confidence: number = 1.0,
  magnitude?: number
): LearningOutcome {
  return {
    turn_id: turnId,
    is_learning_moment: isLearning,
    label_confidence: confidence,
    label_source: {
      type: 'HumanLabel',
      annotator,
    },
    learning_magnitude: magnitude,
  };
}

/**
 * Create a LearningOutcome from behavioral change.
 *
 * @param turnId - Turn identifier
 * @param metric - Name of the behavioral metric
 * @param delta - Change in the metric
 * @param threshold - Threshold for considering it learning
 * @returns LearningOutcome object
 */
export function outcomeFromBehavioralChange(
  turnId: string,
  metric: string,
  delta: number,
  threshold: number = 0.05
): LearningOutcome {
  const isLearning = Math.abs(delta) > threshold;

  return {
    turn_id: turnId,
    is_learning_moment: isLearning,
    label_confidence: Math.min(1, Math.abs(delta) / threshold),
    label_source: {
      type: 'BehavioralChange',
      metric,
      delta,
    },
    learning_magnitude: Math.abs(delta),
  };
}

/**
 * Create a LearningOutcome from capability gain.
 *
 * @param turnId - Turn identifier
 * @param testName - Name of the capability test
 * @param passed - Whether the test passed
 * @returns LearningOutcome object
 */
export function outcomeFromCapabilityGain(
  turnId: string,
  testName: string,
  passed: boolean
): LearningOutcome {
  return {
    turn_id: turnId,
    is_learning_moment: passed,
    label_confidence: 1.0, // Capability tests are binary and definitive
    label_source: {
      type: 'CapabilityGain',
      test_name: testName,
    },
    learning_magnitude: passed ? 1.0 : 0.0,
  };
}

/**
 * Format evaluation results for display.
 *
 * @param evaluations - Array of predictor evaluations
 * @returns Formatted string suitable for display
 */
export function formatEvaluations(evaluations: PredictorEvaluation[]): string {
  // Sort by AUC-ROC descending
  const sorted = [...evaluations].sort((a, b) => b.auc_roc - a.auc_roc);

  let output = 'Signal Competition Results\n';
  output += '==========================\n\n';
  output += '| Rank | Predictor      | AUC-ROC | Accuracy | F1    | Calibration |\n';
  output += '|------|----------------|---------|----------|-------|-------------|\n';

  sorted.forEach((eval_, index) => {
    output += `| ${(index + 1).toString().padEnd(4)} | ${eval_.predictor_name.padEnd(14)} | ${eval_.auc_roc.toFixed(3)}   | ${eval_.accuracy.toFixed(3)}    | ${eval_.f1.toFixed(3)} | ${eval_.calibration_error.toFixed(3)}       |\n`;
  });

  return output;
}

/**
 * Get the predictor with the best performance for a specific metric.
 *
 * @param evaluations - Array of predictor evaluations
 * @param metric - Metric to optimize ('auc_roc', 'accuracy', 'f1', 'precision', 'recall')
 * @returns Best predictor evaluation or null if empty
 */
export function getBestByMetric(
  evaluations: PredictorEvaluation[],
  metric: 'auc_roc' | 'accuracy' | 'f1' | 'precision' | 'recall' | 'calibration_error'
): PredictorEvaluation | null {
  if (evaluations.length === 0) return null;

  // For calibration_error, lower is better
  if (metric === 'calibration_error') {
    return evaluations.reduce((best, curr) =>
      curr[metric] < best[metric] ? curr : best
    );
  }

  // For other metrics, higher is better
  return evaluations.reduce((best, curr) =>
    curr[metric] > best[metric] ? curr : best
  );
}
