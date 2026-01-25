//! Signal Competition Framework
//!
//! Provides a common interface for different signal extraction approaches
//! to compete on predicting learning outcomes.
//!
//! The question: Which signal framing best predicts learning?
//! - Linear parameterization (biological, info-theoretic, thermodynamic, topological)
//! - Architectural (per-head, attention vs MLP, residual stream)
//!
//! This module provides:
//! 1. A common prediction target (LearningSignal)
//! 2. A trait that all signal extractors implement (LearningPredictor)
//! 3. An evaluation framework (SignalCompetition)
//! 4. Metrics for comparison (AUC-ROC, correlation, calibration)

// Allow deprecated types - this module intentionally uses the legacy signal frames
// for competition/comparison purposes. Will migrate to SignalSnapshot in future.
#![allow(deprecated)]

use serde::{Deserialize, Serialize};
use crate::signals::{
    KVCache, LayerSignals, MultiFrameSignals, ArchitecturalSignals,
    compute_layer_signals, compute_multi_frame_from_layers, compute_architectural_signals,
};

// ============================================================================
// PREDICTION TARGET
// ============================================================================

/// What we're trying to predict: Did learning happen on this turn?
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningOutcome {
    /// Turn identifier
    pub turn_id: String,

    /// Ground truth: Was this a learning moment?
    /// Determined by: perplexity delta, capability gain, human label, or behavioral change
    pub is_learning_moment: bool,

    /// Confidence in the label (0-1)
    pub label_confidence: f64,

    /// How the label was determined
    pub label_source: LabelSource,

    /// Quantitative measure of learning magnitude (optional)
    pub learning_magnitude: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LabelSource {
    /// Perplexity decreased significantly
    PerplexityDelta { before: f64, after: f64, threshold: f64 },
    /// Capability test passed that previously failed
    CapabilityGain { test_name: String },
    /// Human annotator labeled this as a breakthrough
    HumanLabel { annotator: String },
    /// Behavioral change detected (output pattern shift)
    BehavioralChange { metric: String, delta: f64 },
    /// Composite of multiple signals
    Composite { sources: Vec<String> },
}

// ============================================================================
// PREDICTOR TRAIT
// ============================================================================

/// A signal extractor that can predict learning outcomes
pub trait LearningPredictor: Send + Sync {
    /// Name of this predictor (for reporting)
    fn name(&self) -> &str;

    /// Extract a learning prediction from KV cache
    /// Returns: (prediction score 0-1, confidence 0-1)
    fn predict(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> LearningPrediction;

    /// Extract features for downstream analysis
    fn extract_features(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> Vec<f64>;

    /// Feature names (for interpretability)
    fn feature_names(&self) -> Vec<&str>;
}

/// A prediction from a signal extractor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningPrediction {
    /// Predicted probability of learning (0-1)
    pub score: f64,
    /// Confidence in the prediction (0-1)
    pub confidence: f64,
    /// Which features contributed most
    pub top_features: Vec<(String, f64)>,
    /// Raw feature values
    pub features: Vec<f64>,
}

// ============================================================================
// PREDICTOR IMPLEMENTATIONS
// ============================================================================

/// Linear parameterization predictor (biological frame)
pub struct BiologicalPredictor {
    /// Weight for dopamine signal
    pub da_weight: f64,
    /// Weight for GABA signal (negative = consolidation)
    pub gaba_weight: f64,
    /// Weight for norepinephrine
    pub ne_weight: f64,
}

impl Default for BiologicalPredictor {
    fn default() -> Self {
        Self {
            da_weight: 0.5,
            gaba_weight: -0.3,
            ne_weight: 0.2,
        }
    }
}

impl LearningPredictor for BiologicalPredictor {
    fn name(&self) -> &str {
        "biological"
    }

    fn predict(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> LearningPrediction {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        let bio = &multi.biological;

        // Weighted combination
        let raw_score = bio.da * self.da_weight
            + bio.gaba * self.gaba_weight
            + bio.ne * self.ne_weight;

        // Sigmoid to get probability
        let score = 1.0 / (1.0 + (-raw_score).exp());

        // Confidence based on signal magnitude
        let magnitude = bio.da.abs() + bio.gaba.abs() + bio.ne.abs();
        let confidence = (magnitude / 3.0).min(1.0);

        let features = self.extract_features(kv, prev_kv);

        LearningPrediction {
            score,
            confidence,
            top_features: vec![
                ("dopamine".to_string(), bio.da),
                ("gaba".to_string(), bio.gaba),
                ("norepinephrine".to_string(), bio.ne),
            ],
            features,
        }
    }

    fn extract_features(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> Vec<f64> {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        vec![
            multi.biological.glu,
            multi.biological.gaba,
            multi.biological.ach,
            multi.biological.ne,
            multi.biological.da,
        ]
    }

    fn feature_names(&self) -> Vec<&str> {
        vec!["glu", "gaba", "ach", "ne", "da"]
    }
}

/// Information-theoretic predictor
pub struct InformationPredictor {
    pub novelty_weight: f64,
    pub compression_weight: f64,
}

impl Default for InformationPredictor {
    fn default() -> Self {
        Self {
            novelty_weight: 0.6,
            compression_weight: 0.4,
        }
    }
}

impl LearningPredictor for InformationPredictor {
    fn name(&self) -> &str {
        "information"
    }

    fn predict(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> LearningPrediction {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        let info = &multi.information;

        // Learning = novelty + efficient compression
        let raw_score = info.novelty * self.novelty_weight
            + info.compression * self.compression_weight;

        let score = raw_score.min(1.0).max(0.0);
        let confidence = info.channel_utilization;

        let features = self.extract_features(kv, prev_kv);

        LearningPrediction {
            score,
            confidence,
            top_features: vec![
                ("novelty".to_string(), info.novelty),
                ("compression".to_string(), info.compression),
            ],
            features,
        }
    }

    fn extract_features(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> Vec<f64> {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        vec![
            multi.information.bandwidth,
            multi.information.compression,
            multi.information.channel_utilization,
            multi.information.snr,
            multi.information.novelty,
            multi.information.redundancy,
        ]
    }

    fn feature_names(&self) -> Vec<&str> {
        vec!["bandwidth", "compression", "channel_util", "snr", "novelty", "redundancy"]
    }
}

/// Thermodynamic predictor
pub struct ThermodynamicPredictor {
    pub work_weight: f64,
    pub cooling_weight: f64,
}

impl Default for ThermodynamicPredictor {
    fn default() -> Self {
        Self {
            work_weight: 0.5,
            cooling_weight: 0.3,
        }
    }
}

impl LearningPredictor for ThermodynamicPredictor {
    fn name(&self) -> &str {
        "thermodynamic"
    }

    fn predict(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> LearningPrediction {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        let thermo = &multi.thermodynamic;

        // Learning = work output + cooling (consolidation)
        let work_normalized = thermo.work_output / (thermo.heat_input.max(0.01));
        let raw_score = work_normalized * self.work_weight
            + thermo.cooling_rate.max(0.0) * self.cooling_weight;

        let score = 1.0 / (1.0 + (-raw_score * 2.0).exp());
        let confidence = 1.0 / (1.0 + thermo.equilibrium_distance);

        let features = self.extract_features(kv, prev_kv);

        LearningPrediction {
            score,
            confidence,
            top_features: vec![
                ("work_output".to_string(), thermo.work_output),
                ("cooling_rate".to_string(), thermo.cooling_rate),
            ],
            features,
        }
    }

    fn extract_features(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> Vec<f64> {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        vec![
            multi.thermodynamic.heat_input,
            multi.thermodynamic.cooling_rate,
            multi.thermodynamic.temperature,
            multi.thermodynamic.pressure,
            multi.thermodynamic.work_output,
            multi.thermodynamic.equilibrium_distance,
        ]
    }

    fn feature_names(&self) -> Vec<&str> {
        vec!["heat_input", "cooling_rate", "temperature", "pressure", "work_output", "equilibrium"]
    }
}

/// Topological predictor
pub struct TopologicalPredictor {
    pub attractor_shift_weight: f64,
    pub stability_weight: f64,
}

impl Default for TopologicalPredictor {
    fn default() -> Self {
        Self {
            attractor_shift_weight: 0.6,
            stability_weight: 0.4,
        }
    }
}

impl LearningPredictor for TopologicalPredictor {
    fn name(&self) -> &str {
        "topological"
    }

    fn predict(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> LearningPrediction {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        let topo = &multi.topological;

        // Learning = attractor shift (change) + basin stability (consolidation)
        let shift_normalized = topo.attractor_shift / (topo.active_dims.max(1.0));
        let raw_score = shift_normalized * self.attractor_shift_weight
            + topo.basin_stability * self.stability_weight;

        let score = raw_score.min(1.0).max(0.0);
        let confidence = topo.basin_stability;

        let features = self.extract_features(kv, prev_kv);

        LearningPrediction {
            score,
            confidence,
            top_features: vec![
                ("attractor_shift".to_string(), topo.attractor_shift),
                ("basin_stability".to_string(), topo.basin_stability),
            ],
            features,
        }
    }

    fn extract_features(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> Vec<f64> {
        let layer_signals = compute_layer_signals(kv);
        let prev_signals = prev_kv.map(|pk| compute_layer_signals(pk));
        let multi = compute_multi_frame_from_layers(&layer_signals, prev_signals.as_deref());

        vec![
            multi.topological.expansion,
            multi.topological.contraction,
            multi.topological.active_dims,
            multi.topological.curvature,
            multi.topological.attractor_shift,
            multi.topological.basin_stability,
        ]
    }

    fn feature_names(&self) -> Vec<&str> {
        vec!["expansion", "contraction", "active_dims", "curvature", "attractor_shift", "basin_stability"]
    }
}

/// Architectural predictor (first principles)
pub struct ArchitecturalPredictor {
    pub induction_weight: f64,
    pub mlp_balance_weight: f64,
    pub phase_transition_weight: f64,
}

impl Default for ArchitecturalPredictor {
    fn default() -> Self {
        Self {
            induction_weight: 0.4,
            mlp_balance_weight: 0.3,
            phase_transition_weight: 0.3,
        }
    }
}

impl LearningPredictor for ArchitecturalPredictor {
    fn name(&self) -> &str {
        "architectural"
    }

    fn predict(&self, kv: &KVCache, _prev_kv: Option<&KVCache>) -> LearningPrediction {
        let arch = compute_architectural_signals(kv, None);

        let total_heads = arch.num_layers * arch.num_heads;

        // Induction heads indicate pattern learning
        let induction_fraction = arch.global.total_archetype_counts.induction as f64 / total_heads as f64;

        // MLP balance indicates reasoning vs retrieval
        let mlp_balance = arch.global.attn_mlp_balance;

        // Phase transitions indicate structural changes
        let phase_count = arch.global.phase_transitions.len() as f64;
        let phase_signal = (phase_count / 5.0).min(1.0);  // Normalize

        let raw_score = induction_fraction * self.induction_weight
            + mlp_balance * self.mlp_balance_weight
            + phase_signal * self.phase_transition_weight;

        let score = raw_score.min(1.0).max(0.0);

        // Confidence based on how clear the archetype classification is
        let classified_clearly = (arch.global.total_archetype_counts.induction
            + arch.global.total_archetype_counts.previous_token
            + arch.global.total_archetype_counts.focused) as f64;
        let confidence = classified_clearly / total_heads as f64;

        let features = self.extract_features(kv, _prev_kv);

        LearningPrediction {
            score,
            confidence,
            top_features: vec![
                ("induction_heads".to_string(), induction_fraction),
                ("mlp_balance".to_string(), mlp_balance),
                ("phase_transitions".to_string(), phase_signal),
            ],
            features,
        }
    }

    fn extract_features(&self, kv: &KVCache, _prev_kv: Option<&KVCache>) -> Vec<f64> {
        let arch = compute_architectural_signals(kv, None);
        let total_heads = (arch.num_layers * arch.num_heads) as f64;

        vec![
            arch.global.total_archetype_counts.previous_token as f64 / total_heads,
            arch.global.total_archetype_counts.induction as f64 / total_heads,
            arch.global.total_archetype_counts.bos_attender as f64 / total_heads,
            arch.global.total_archetype_counts.broadcast as f64 / total_heads,
            arch.global.total_archetype_counts.focused as f64 / total_heads,
            arch.global.attn_mlp_balance,
            arch.global.residual_growth_rate,
            arch.global.phase_transitions.len() as f64,
        ]
    }

    fn feature_names(&self) -> Vec<&str> {
        vec![
            "prev_token_heads", "induction_heads", "bos_attenders",
            "broadcast_heads", "focused_heads", "attn_mlp_balance",
            "residual_growth", "phase_transitions"
        ]
    }
}

// ============================================================================
// COMPETITION FRAMEWORK
// ============================================================================

/// Results from evaluating a predictor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictorEvaluation {
    pub predictor_name: String,
    pub auc_roc: f64,
    pub accuracy: f64,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
    pub calibration_error: f64,
    pub predictions: Vec<(String, f64, bool)>,  // (turn_id, score, actual)
}

/// Competition between multiple predictors
pub struct SignalCompetition {
    predictors: Vec<Box<dyn LearningPredictor>>,
    outcomes: Vec<LearningOutcome>,
    predictions: Vec<Vec<LearningPrediction>>,
}

impl SignalCompetition {
    pub fn new() -> Self {
        Self {
            predictors: Vec::new(),
            outcomes: Vec::new(),
            predictions: Vec::new(),
        }
    }

    /// Add all default predictors
    pub fn with_all_predictors(mut self) -> Self {
        self.predictors.push(Box::new(BiologicalPredictor::default()));
        self.predictors.push(Box::new(InformationPredictor::default()));
        self.predictors.push(Box::new(ThermodynamicPredictor::default()));
        self.predictors.push(Box::new(TopologicalPredictor::default()));
        self.predictors.push(Box::new(ArchitecturalPredictor::default()));
        self
    }

    /// Add a custom predictor
    pub fn add_predictor(&mut self, predictor: Box<dyn LearningPredictor>) {
        self.predictors.push(predictor);
    }

    /// Record an outcome with predictions from all predictors
    pub fn record(&mut self, kv: &KVCache, prev_kv: Option<&KVCache>, outcome: LearningOutcome) {
        let preds: Vec<LearningPrediction> = self.predictors
            .iter()
            .map(|p| p.predict(kv, prev_kv))
            .collect();

        self.predictions.push(preds);
        self.outcomes.push(outcome);
    }

    /// Evaluate all predictors and return rankings
    pub fn evaluate(&self) -> Vec<PredictorEvaluation> {
        self.predictors
            .iter()
            .enumerate()
            .map(|(i, predictor)| {
                let preds: Vec<(String, f64, bool)> = self.outcomes
                    .iter()
                    .zip(self.predictions.iter())
                    .map(|(outcome, pred_vec)| {
                        (outcome.turn_id.clone(), pred_vec[i].score, outcome.is_learning_moment)
                    })
                    .collect();

                let (auc_roc, accuracy, precision, recall, f1, calibration_error) =
                    compute_metrics(&preds);

                PredictorEvaluation {
                    predictor_name: predictor.name().to_string(),
                    auc_roc,
                    accuracy,
                    precision,
                    recall,
                    f1,
                    calibration_error,
                    predictions: preds,
                }
            })
            .collect()
    }

    /// Get the best predictor by AUC-ROC
    pub fn best_by_auc(&self) -> Option<String> {
        let evals = self.evaluate();
        evals.into_iter()
            .max_by(|a, b| a.auc_roc.partial_cmp(&b.auc_roc).unwrap_or(std::cmp::Ordering::Equal))
            .map(|e| e.predictor_name)
    }

    /// Generate comparison report
    pub fn report(&self) -> String {
        let mut evals = self.evaluate();
        evals.sort_by(|a, b| b.auc_roc.partial_cmp(&a.auc_roc).unwrap_or(std::cmp::Ordering::Equal));

        let mut report = String::new();
        report.push_str("Signal Competition Results\n");
        report.push_str("==========================\n\n");
        report.push_str(&format!("Samples: {}\n\n", self.outcomes.len()));
        report.push_str("| Rank | Predictor      | AUC-ROC | Accuracy | F1    | Calibration |\n");
        report.push_str("|------|----------------|---------|----------|-------|-------------|\n");

        for (rank, eval) in evals.iter().enumerate() {
            report.push_str(&format!(
                "| {:<4} | {:<14} | {:.3}   | {:.3}    | {:.3} | {:.3}       |\n",
                rank + 1,
                eval.predictor_name,
                eval.auc_roc,
                eval.accuracy,
                eval.f1,
                eval.calibration_error,
            ));
        }

        report
    }
}

impl Default for SignalCompetition {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// METRICS
// ============================================================================

fn compute_metrics(predictions: &[(String, f64, bool)]) -> (f64, f64, f64, f64, f64, f64) {
    if predictions.is_empty() {
        return (0.5, 0.0, 0.0, 0.0, 0.0, 1.0);
    }

    // AUC-ROC (simplified: use trapezoidal approximation)
    let mut sorted: Vec<_> = predictions.iter().collect();
    sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let total_pos = predictions.iter().filter(|(_, _, actual)| *actual).count() as f64;
    let total_neg = predictions.len() as f64 - total_pos;

    let mut auc = 0.0;
    let mut tp = 0.0;
    let mut fp = 0.0;
    let mut prev_tpr = 0.0;
    let mut prev_fpr = 0.0;

    for (_, _, actual) in &sorted {
        if *actual {
            tp += 1.0;
        } else {
            fp += 1.0;
        }
        let tpr = if total_pos > 0.0 { tp / total_pos } else { 0.0 };
        let fpr = if total_neg > 0.0 { fp / total_neg } else { 0.0 };
        auc += (fpr - prev_fpr) * (tpr + prev_tpr) / 2.0;
        prev_tpr = tpr;
        prev_fpr = fpr;
    }

    // Binary metrics at threshold 0.5
    let threshold = 0.5;
    let mut tp_count = 0;
    let mut fp_count = 0;
    let mut tn_count = 0;
    let mut fn_count = 0;

    for (_, score, actual) in predictions {
        let predicted = *score >= threshold;
        match (predicted, actual) {
            (true, true) => tp_count += 1,
            (true, false) => fp_count += 1,
            (false, true) => fn_count += 1,
            (false, false) => tn_count += 1,
        }
    }

    let accuracy = (tp_count + tn_count) as f64 / predictions.len() as f64;
    let precision = if tp_count + fp_count > 0 {
        tp_count as f64 / (tp_count + fp_count) as f64
    } else {
        0.0
    };
    let recall = if tp_count + fn_count > 0 {
        tp_count as f64 / (tp_count + fn_count) as f64
    } else {
        0.0
    };
    let f1 = if precision + recall > 0.0 {
        2.0 * precision * recall / (precision + recall)
    } else {
        0.0
    };

    // Calibration error (mean absolute difference between predicted prob and actual frequency)
    let mut bins: Vec<(f64, usize, usize)> = vec![(0.0, 0, 0); 10];  // (sum of probs, count, positives)
    for (_, score, actual) in predictions {
        let bin = ((*score * 10.0) as usize).min(9);
        bins[bin].0 += score;
        bins[bin].1 += 1;
        if *actual {
            bins[bin].2 += 1;
        }
    }

    let calibration_error: f64 = bins.iter()
        .filter(|(_, count, _)| *count > 0)
        .map(|(sum, count, pos)| {
            let mean_pred = sum / *count as f64;
            let actual_freq = *pos as f64 / *count as f64;
            (mean_pred - actual_freq).abs()
        })
        .sum::<f64>() / 10.0;

    (auc, accuracy, precision, recall, f1, calibration_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_competition_creation() {
        let comp = SignalCompetition::new().with_all_predictors();
        assert_eq!(comp.predictors.len(), 5);
    }

    #[test]
    fn test_predictor_names() {
        let comp = SignalCompetition::new().with_all_predictors();
        let names: Vec<_> = comp.predictors.iter().map(|p| p.name()).collect();
        assert!(names.contains(&"biological"));
        assert!(names.contains(&"information"));
        assert!(names.contains(&"thermodynamic"));
        assert!(names.contains(&"topological"));
        assert!(names.contains(&"architectural"));
    }
}
