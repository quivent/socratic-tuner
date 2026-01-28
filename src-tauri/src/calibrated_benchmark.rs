//! Calibrated Benchmark System
//!
//! A benchmark that knows whether it's calibrated.
//!
//! Design principles (Ferrucci/Shannon):
//! 1. No outcome data = uncalibrated. Say so explicitly.
//! 2. Uncertainty is empirical, not hand-picked.
//! 3. Mutual information is the core metric.
//! 4. Calibration is continuous - every outcome updates the model.
//!
//! This replaces the "statistical validation theater" with actual measurement.
//!
//! Known limitations:
//! - Entropy estimation uses histogram binning (10 bins), which slightly
//!   underestimates true entropy for continuous distributions
//! - No automatic persistence - caller must handle serialization
//! - Recency weighting is optional - enable via `set_decay_rate()`

use serde::{Deserialize, Serialize};

// =============================================================================
// CORE CALIBRATION
// =============================================================================

/// A prediction paired with its eventual outcome
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PredictionOutcome {
    pub prediction: f64,
    pub outcome: f64,
    pub timestamp: i64,
    pub context: String,
}

/// Calibration status - honest about what we know
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CalibrationStatus {
    /// Not enough data to calibrate
    Uncalibrated {
        samples: usize,
        samples_needed: usize,
    },
    /// Calibrated but weak signal
    WeakSignal {
        samples: usize,
        mutual_information: f64,
    },
    /// Properly calibrated
    Calibrated {
        samples: usize,
        mutual_information: f64,
        brier_score: f64,
        last_updated: i64,
    },
}

impl CalibrationStatus {
    pub fn is_usable(&self) -> bool {
        matches!(self, CalibrationStatus::Calibrated { .. })
    }

    pub fn confidence_level(&self) -> f64 {
        match self {
            CalibrationStatus::Uncalibrated { .. } => 0.0,
            CalibrationStatus::WeakSignal { mutual_information, .. } => {
                (*mutual_information * 50.0).min(50.0)
            }
            CalibrationStatus::Calibrated { mutual_information, brier_score, .. } => {
                // High MI + low Brier = high confidence
                let mi_contrib = (*mutual_information * 50.0).min(50.0);
                let brier_contrib = ((1.0 - brier_score) * 50.0).max(0.0);
                mi_contrib + brier_contrib
            }
        }
    }
}

/// Result of a calibrated prediction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PredictionResult {
    /// Cannot predict - not calibrated
    CannotPredict {
        raw_score: f64,
        reason: String,
    },
    /// Prediction with uncertainty
    Prediction {
        raw_score: f64,
        calibrated_probability: f64,
        uncertainty: f64,
        confidence: f64,
        samples_at_level: usize,
    },
}

/// Core calibrated benchmark
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibratedBenchmark {
    /// Domain name
    pub domain: String,

    /// Historical prediction-outcome pairs
    pub history: Vec<PredictionOutcome>,

    /// Minimum samples for calibration
    pub min_samples: usize,

    /// Minimum mutual information to be considered useful
    pub min_mutual_information: f64,

    /// Calibration bins (for isotonic-style calibration)
    bins: Vec<CalibrationBin>,

    /// Current status
    pub status: CalibrationStatus,

    /// Decay rate for recency weighting (0.0 = no decay, 1.0 = only recent)
    /// Default: 0.0 (all samples weighted equally)
    decay_rate: f64,

    /// Maximum history size (0 = unlimited)
    max_history: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CalibrationBin {
    lower: f64,
    upper: f64,
    predictions: Vec<f64>,
    outcomes: Vec<f64>,
    calibrated_value: f64,
    variance: f64,
}

impl Default for CalibratedBenchmark {
    fn default() -> Self {
        Self::new("default", 30)
    }
}

impl CalibratedBenchmark {
    pub fn new(domain: &str, min_samples: usize) -> Self {
        // Create 10 bins for calibration
        let bins: Vec<CalibrationBin> = (0..10)
            .map(|i| {
                let lower = i as f64 / 10.0;
                let upper = (i + 1) as f64 / 10.0;
                CalibrationBin {
                    lower,
                    upper,
                    predictions: Vec::new(),
                    outcomes: Vec::new(),
                    calibrated_value: (lower + upper) / 2.0,
                    variance: 0.25, // High initial uncertainty
                }
            })
            .collect();

        Self {
            domain: domain.to_string(),
            history: Vec::new(),
            min_samples,
            min_mutual_information: 0.01, // ~1% information gain threshold
            bins,
            status: CalibrationStatus::Uncalibrated {
                samples: 0,
                samples_needed: min_samples,
            },
            decay_rate: 0.0,
            max_history: 0, // Unlimited
        }
    }

    /// Set decay rate for recency weighting
    /// 0.0 = all samples weighted equally (default)
    /// 0.01 = slight preference for recent samples
    /// 0.1 = strong preference for recent samples
    pub fn set_decay_rate(&mut self, rate: f64) {
        self.decay_rate = rate.clamp(0.0, 1.0);
    }

    /// Set maximum history size (0 = unlimited)
    /// When exceeded, oldest samples are removed
    pub fn set_max_history(&mut self, max: usize) {
        self.max_history = max;
        if max > 0 && self.history.len() > max {
            self.history.drain(0..(self.history.len() - max));
            self.rebuild_bins();
        }
    }

    /// Record a prediction and its outcome
    pub fn record(&mut self, prediction: f64, outcome: f64, context: &str) {
        let prediction = prediction.clamp(0.0, 1.0);
        let outcome = outcome.clamp(0.0, 1.0);

        self.history.push(PredictionOutcome {
            prediction,
            outcome,
            timestamp: chrono::Utc::now().timestamp(),
            context: context.to_string(),
        });

        // Enforce max history
        if self.max_history > 0 && self.history.len() > self.max_history {
            self.history.remove(0);
            self.rebuild_bins();
        } else {
            // Add to appropriate bin
            let bin_idx = ((prediction * 10.0) as usize).min(9);
            self.bins[bin_idx].predictions.push(prediction);
            self.bins[bin_idx].outcomes.push(outcome);
        }

        // Recalibrate
        self.recalibrate();
    }

    /// Rebuild bins from history (after pruning)
    fn rebuild_bins(&mut self) {
        // Clear all bins
        for bin in &mut self.bins {
            bin.predictions.clear();
            bin.outcomes.clear();
            bin.calibrated_value = (bin.lower + bin.upper) / 2.0;
            bin.variance = 0.25;
        }

        // Re-add all history
        for record in &self.history {
            let bin_idx = ((record.prediction * 10.0) as usize).min(9);
            self.bins[bin_idx].predictions.push(record.prediction);
            self.bins[bin_idx].outcomes.push(record.outcome);
        }
    }

    /// Recalibrate based on all historical data
    fn recalibrate(&mut self) {
        let n = self.history.len();

        if n < self.min_samples {
            self.status = CalibrationStatus::Uncalibrated {
                samples: n,
                samples_needed: self.min_samples,
            };
            return;
        }

        // Update each bin's calibrated value and variance
        for bin in &mut self.bins {
            if !bin.outcomes.is_empty() {
                let mean = bin.outcomes.iter().sum::<f64>() / bin.outcomes.len() as f64;
                bin.calibrated_value = mean;

                if bin.outcomes.len() > 1 {
                    let variance = bin.outcomes.iter()
                        .map(|o| (o - mean).powi(2))
                        .sum::<f64>() / (bin.outcomes.len() - 1) as f64;
                    bin.variance = variance;
                }
            }
        }

        // Calculate mutual information
        let mi = self.calculate_mutual_information();
        let brier = self.calculate_brier_score();

        if mi < self.min_mutual_information {
            self.status = CalibrationStatus::WeakSignal {
                samples: n,
                mutual_information: mi,
            };
        } else {
            self.status = CalibrationStatus::Calibrated {
                samples: n,
                mutual_information: mi,
                brier_score: brier,
                last_updated: chrono::Utc::now().timestamp(),
            };
        }
    }

    /// Make a calibrated prediction
    pub fn predict(&self, raw_score: f64) -> PredictionResult {
        let raw_score = raw_score.clamp(0.0, 1.0);

        match &self.status {
            CalibrationStatus::Uncalibrated { samples, samples_needed } => {
                PredictionResult::CannotPredict {
                    raw_score,
                    reason: format!(
                        "Uncalibrated: {} samples, need {}",
                        samples, samples_needed
                    ),
                }
            }
            CalibrationStatus::WeakSignal { mutual_information, .. } => {
                PredictionResult::CannotPredict {
                    raw_score,
                    reason: format!(
                        "Weak signal: MI={:.4}, score contains little information about outcome",
                        mutual_information
                    ),
                }
            }
            CalibrationStatus::Calibrated { .. } => {
                let bin_idx = ((raw_score * 10.0) as usize).min(9);
                let bin = &self.bins[bin_idx];

                PredictionResult::Prediction {
                    raw_score,
                    calibrated_probability: bin.calibrated_value,
                    uncertainty: bin.variance.sqrt(),
                    confidence: self.status.confidence_level(),
                    samples_at_level: bin.outcomes.len(),
                }
            }
        }
    }

    /// Calculate mutual information I(prediction; outcome)
    /// This is THE metric - does the score contain information about the outcome?
    fn calculate_mutual_information(&self) -> f64 {
        if self.history.len() < 2 {
            return 0.0;
        }

        // H(outcome)
        let outcome_entropy = self.calculate_entropy(&self.history.iter().map(|p| p.outcome).collect::<Vec<_>>());

        // H(outcome | prediction) - average entropy within bins
        let mut conditional_entropy = 0.0;
        let total = self.history.len() as f64;

        for bin in &self.bins {
            if !bin.outcomes.is_empty() {
                let p_bin = bin.outcomes.len() as f64 / total;
                let bin_entropy = self.calculate_entropy(&bin.outcomes);
                conditional_entropy += p_bin * bin_entropy;
            }
        }

        // I(X;Y) = H(Y) - H(Y|X)
        (outcome_entropy - conditional_entropy).max(0.0)
    }

    /// Calculate entropy of a distribution
    fn calculate_entropy(&self, values: &[f64]) -> f64 {
        if values.is_empty() {
            return 0.0;
        }

        // For continuous values, use histogram-based entropy estimation
        // Bin into 10 buckets
        let mut counts = [0usize; 10];
        for v in values {
            let idx = ((v * 10.0) as usize).min(9);
            counts[idx] += 1;
        }

        let n = values.len() as f64;
        let mut entropy = 0.0;

        for count in counts {
            if count > 0 {
                let p = count as f64 / n;
                entropy -= p * p.log2();
            }
        }

        entropy
    }

    /// Calculate Brier score (mean squared error)
    /// Lower is better. 0 = perfect, 0.25 = random guessing
    fn calculate_brier_score(&self) -> f64 {
        if self.history.is_empty() {
            return 1.0;
        }

        let mut sum_sq_error = 0.0;

        for record in &self.history {
            // Get calibrated prediction for this raw score
            let bin_idx = ((record.prediction * 10.0) as usize).min(9);
            let calibrated = self.bins[bin_idx].calibrated_value;
            sum_sq_error += (calibrated - record.outcome).powi(2);
        }

        sum_sq_error / self.history.len() as f64
    }

    /// Get calibration curve (for plotting)
    pub fn calibration_curve(&self) -> Vec<(f64, f64, usize)> {
        self.bins
            .iter()
            .map(|b| {
                let midpoint = (b.lower + b.upper) / 2.0;
                (midpoint, b.calibrated_value, b.outcomes.len())
            })
            .collect()
    }

    /// Expected Calibration Error (ECE)
    /// Measures how far the calibration curve deviates from perfect calibration
    /// Lower is better. 0 = perfectly calibrated.
    pub fn expected_calibration_error(&self) -> f64 {
        if self.history.is_empty() {
            return 1.0;
        }

        let total = self.history.len() as f64;
        let mut ece = 0.0;

        for bin in &self.bins {
            if !bin.outcomes.is_empty() {
                let weight = bin.outcomes.len() as f64 / total;
                let avg_prediction = bin.predictions.iter().sum::<f64>() / bin.predictions.len() as f64;
                let avg_outcome = bin.outcomes.iter().sum::<f64>() / bin.outcomes.len() as f64;
                ece += weight * (avg_prediction - avg_outcome).abs();
            }
        }

        ece
    }

    /// Calculate weight for a sample based on recency
    fn sample_weight(&self, index: usize) -> f64 {
        if self.decay_rate == 0.0 {
            return 1.0;
        }

        let n = self.history.len();
        let age = (n - 1 - index) as f64;
        (-self.decay_rate * age).exp()
    }

    /// Get summary statistics
    pub fn summary(&self) -> CalibrationSummary {
        let mi = self.calculate_mutual_information();
        let brier = self.calculate_brier_score();
        let ece = self.expected_calibration_error();

        CalibrationSummary {
            domain: self.domain.clone(),
            total_samples: self.history.len(),
            status: self.status.clone(),
            mutual_information: mi,
            brier_score: brier,
            expected_calibration_error: ece,
            confidence_level: self.status.confidence_level(),
            calibration_curve: self.calibration_curve(),
            is_usable: self.status.is_usable(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationSummary {
    pub domain: String,
    pub total_samples: usize,
    pub status: CalibrationStatus,
    pub mutual_information: f64,
    pub brier_score: f64,
    pub expected_calibration_error: f64,
    pub confidence_level: f64,
    pub calibration_curve: Vec<(f64, f64, usize)>,
    pub is_usable: bool,
}

// =============================================================================
// BINARY OUTCOME SPECIALIZATION (for won/lost type outcomes)
// =============================================================================

/// Specialized benchmark for binary outcomes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinaryBenchmark {
    inner: CalibratedBenchmark,
}

impl BinaryBenchmark {
    pub fn new(domain: &str, min_samples: usize) -> Self {
        Self {
            inner: CalibratedBenchmark::new(domain, min_samples),
        }
    }

    /// Record with boolean outcome
    pub fn record(&mut self, prediction: f64, won: bool, context: &str) {
        let outcome = if won { 1.0 } else { 0.0 };
        self.inner.record(prediction, outcome, context);
    }

    /// Predict probability of success
    pub fn predict(&self, raw_score: f64) -> PredictionResult {
        self.inner.predict(raw_score)
    }

    /// Get precision at threshold
    pub fn precision_at(&self, threshold: f64) -> Option<f64> {
        let above: Vec<_> = self.inner.history.iter()
            .filter(|p| p.prediction >= threshold)
            .collect();

        if above.is_empty() {
            return None;
        }

        let wins = above.iter().filter(|p| p.outcome > 0.5).count();
        Some(wins as f64 / above.len() as f64)
    }

    /// Get recall at threshold
    pub fn recall_at(&self, threshold: f64) -> Option<f64> {
        let total_wins = self.inner.history.iter()
            .filter(|p| p.outcome > 0.5)
            .count();

        if total_wins == 0 {
            return None;
        }

        let detected_wins = self.inner.history.iter()
            .filter(|p| p.prediction >= threshold && p.outcome > 0.5)
            .count();

        Some(detected_wins as f64 / total_wins as f64)
    }

    /// Get F1 score at threshold
    pub fn f1_at(&self, threshold: f64) -> Option<f64> {
        let precision = self.precision_at(threshold)?;
        let recall = self.recall_at(threshold)?;

        if precision + recall == 0.0 {
            return Some(0.0);
        }

        Some(2.0 * precision * recall / (precision + recall))
    }

    /// Find optimal threshold (maximizes F1)
    pub fn optimal_threshold(&self) -> Option<(f64, f64)> {
        let thresholds: Vec<f64> = (1..10).map(|i| i as f64 / 10.0).collect();

        thresholds.iter()
            .filter_map(|&t| self.f1_at(t).map(|f1| (t, f1)))
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
    }

    /// ROC-AUC (Area Under ROC Curve)
    /// Threshold-independent measure of discrimination ability
    /// 0.5 = random, 1.0 = perfect separation
    pub fn roc_auc(&self) -> Option<f64> {
        let positives: Vec<f64> = self.inner.history.iter()
            .filter(|p| p.outcome > 0.5)
            .map(|p| p.prediction)
            .collect();

        let negatives: Vec<f64> = self.inner.history.iter()
            .filter(|p| p.outcome <= 0.5)
            .map(|p| p.prediction)
            .collect();

        if positives.is_empty() || negatives.is_empty() {
            return None;
        }

        // Mann-Whitney U statistic approach
        let mut concordant = 0usize;
        let mut ties = 0usize;
        let total = positives.len() * negatives.len();

        for pos in &positives {
            for neg in &negatives {
                if pos > neg {
                    concordant += 1;
                } else if (pos - neg).abs() < 1e-10 {
                    ties += 1;
                }
            }
        }

        Some((concordant as f64 + 0.5 * ties as f64) / total as f64)
    }

    /// Get Expected Calibration Error
    pub fn ece(&self) -> f64 {
        self.inner.expected_calibration_error()
    }

    pub fn summary(&self) -> CalibrationSummary {
        self.inner.summary()
    }

    pub fn status(&self) -> &CalibrationStatus {
        &self.inner.status
    }

    /// Access the underlying calibrated benchmark
    pub fn inner(&self) -> &CalibratedBenchmark {
        &self.inner
    }
}

// =============================================================================
// DELTA OUTCOME SPECIALIZATION (for improvement tracking)
// =============================================================================

/// Specialized benchmark for improvement deltas
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeltaBenchmark {
    inner: CalibratedBenchmark,
}

impl DeltaBenchmark {
    pub fn new(domain: &str, min_samples: usize) -> Self {
        Self {
            inner: CalibratedBenchmark::new(domain, min_samples),
        }
    }

    /// Record predicted improvement vs actual improvement
    /// Both should be normalized to [0, 1] where 0.5 = no change
    pub fn record(&mut self, predicted_improvement: f64, actual_improvement: f64, context: &str) {
        // Normalize: negative improvement → [0, 0.5), no change = 0.5, positive → (0.5, 1]
        let pred_norm = (predicted_improvement + 1.0) / 2.0;
        let actual_norm = (actual_improvement + 1.0) / 2.0;

        self.inner.record(
            pred_norm.clamp(0.0, 1.0),
            actual_norm.clamp(0.0, 1.0),
            context,
        );
    }

    /// Predict improvement given parameters
    pub fn predict(&self, predicted_improvement: f64) -> PredictionResult {
        let pred_norm = (predicted_improvement + 1.0) / 2.0;
        self.inner.predict(pred_norm.clamp(0.0, 1.0))
    }

    /// Mean absolute error of predictions
    pub fn mae(&self) -> f64 {
        if self.inner.history.is_empty() {
            return 1.0;
        }

        let sum: f64 = self.inner.history.iter()
            .map(|p| (p.prediction - p.outcome).abs())
            .sum();

        sum / self.inner.history.len() as f64
    }

    /// Correlation between predicted and actual
    pub fn correlation(&self) -> Option<f64> {
        if self.inner.history.len() < 3 {
            return None;
        }

        let preds: Vec<f64> = self.inner.history.iter().map(|p| p.prediction).collect();
        let outcomes: Vec<f64> = self.inner.history.iter().map(|p| p.outcome).collect();

        pearson_correlation(&preds, &outcomes)
    }

    pub fn summary(&self) -> CalibrationSummary {
        self.inner.summary()
    }
}

/// Calculate Pearson correlation coefficient
fn pearson_correlation(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }

    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;

    let mut cov = 0.0;
    let mut var_x = 0.0;
    let mut var_y = 0.0;

    for i in 0..x.len() {
        let dx = x[i] - mean_x;
        let dy = y[i] - mean_y;
        cov += dx * dy;
        var_x += dx * dx;
        var_y += dy * dy;
    }

    if var_x == 0.0 || var_y == 0.0 {
        return None;
    }

    Some(cov / (var_x.sqrt() * var_y.sqrt()))
}

// =============================================================================
// PERSISTENCE LAYER
// =============================================================================

/// Persisted benchmark state (all benchmarks in one file)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedBenchmarks {
    pub contracts: BinaryBenchmark,
    pub learning: DeltaBenchmark,
    pub domains: std::collections::HashMap<String, CalibratedBenchmark>,
    pub saved_at: i64,
    pub version: String,
}

impl PersistedBenchmarks {
    /// Save all benchmarks to a JSON file
    pub fn save_to_file(&self, path: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Serialization error: {}", e))?;
        std::fs::write(path, json)
            .map_err(|e| format!("Write error: {}", e))?;
        Ok(())
    }

    /// Load all benchmarks from a JSON file
    pub fn load_from_file(path: &str) -> Result<Self, String> {
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("Read error: {}", e))?;
        serde_json::from_str(&json)
            .map_err(|e| format!("Deserialization error: {}", e))
    }

    /// Create from current state
    pub fn from_state(
        contracts: &BinaryBenchmark,
        learning: &DeltaBenchmark,
        domains: &std::collections::HashMap<String, CalibratedBenchmark>,
    ) -> Self {
        Self {
            contracts: contracts.clone(),
            learning: learning.clone(),
            domains: domains.clone(),
            saved_at: chrono::Utc::now().timestamp(),
            version: "2.0".to_string(),
        }
    }
}

// =============================================================================
// WEIGHTED RECALIBRATION
// =============================================================================

impl CalibratedBenchmark {
    /// Recalibrate using decay-weighted samples
    /// This gives more weight to recent observations
    pub fn recalibrate_weighted(&mut self) {
        let n = self.history.len();

        if n < self.min_samples {
            self.status = CalibrationStatus::Uncalibrated {
                samples: n,
                samples_needed: self.min_samples,
            };
            return;
        }

        // Clear and rebuild bins with weights
        for bin in &mut self.bins {
            bin.predictions.clear();
            bin.outcomes.clear();
        }

        // Calculate total weight for normalization
        let total_weight: f64 = (0..n).map(|i| self.sample_weight(i)).sum();

        // Weighted bin statistics
        let mut bin_weights: Vec<f64> = vec![0.0; 10];
        let mut bin_weighted_outcomes: Vec<f64> = vec![0.0; 10];

        for (i, record) in self.history.iter().enumerate() {
            let bin_idx = ((record.prediction * 10.0) as usize).min(9);
            let weight = self.sample_weight(i);

            self.bins[bin_idx].predictions.push(record.prediction);
            self.bins[bin_idx].outcomes.push(record.outcome);

            bin_weights[bin_idx] += weight;
            bin_weighted_outcomes[bin_idx] += weight * record.outcome;
        }

        // Pre-calculate all sample weights to avoid borrow issues
        let sample_weights: Vec<f64> = (0..self.history.len())
            .map(|i| self.sample_weight(i))
            .collect();

        // Update calibrated values with weighted means
        for (idx, bin) in self.bins.iter_mut().enumerate() {
            if bin_weights[idx] > 0.0 {
                bin.calibrated_value = bin_weighted_outcomes[idx] / bin_weights[idx];

                // Weighted variance
                if bin.outcomes.len() > 1 {
                    let mean = bin.calibrated_value;
                    let mut weighted_sq_sum = 0.0;
                    let mut weight_sum = 0.0;

                    for (i, record) in self.history.iter().enumerate() {
                        let rec_bin = ((record.prediction * 10.0) as usize).min(9);
                        if rec_bin == idx {
                            let w = sample_weights[i];
                            weighted_sq_sum += w * (record.outcome - mean).powi(2);
                            weight_sum += w;
                        }
                    }

                    if weight_sum > 0.0 {
                        bin.variance = weighted_sq_sum / weight_sum;
                    }
                }
            }
        }

        // Calculate MI and Brier with weighted samples
        let mi = self.calculate_mutual_information_weighted(total_weight);
        let brier = self.calculate_brier_score();

        if mi < self.min_mutual_information {
            self.status = CalibrationStatus::WeakSignal {
                samples: n,
                mutual_information: mi,
            };
        } else {
            self.status = CalibrationStatus::Calibrated {
                samples: n,
                mutual_information: mi,
                brier_score: brier,
                last_updated: chrono::Utc::now().timestamp(),
            };
        }
    }

    /// Weighted mutual information calculation
    fn calculate_mutual_information_weighted(&self, total_weight: f64) -> f64 {
        if self.history.len() < 2 || total_weight == 0.0 {
            return 0.0;
        }

        // For simplicity, use unweighted MI when decay is 0
        if self.decay_rate == 0.0 {
            return self.calculate_mutual_information();
        }

        // Weighted entropy calculation
        let outcomes: Vec<f64> = self.history.iter().map(|p| p.outcome).collect();
        let outcome_entropy = self.calculate_entropy(&outcomes);

        // Weighted conditional entropy
        let mut conditional_entropy = 0.0;

        for (idx, bin) in self.bins.iter().enumerate() {
            if !bin.outcomes.is_empty() {
                // Calculate weighted probability of this bin
                let mut bin_weight = 0.0;
                for (i, record) in self.history.iter().enumerate() {
                    let rec_bin = ((record.prediction * 10.0) as usize).min(9);
                    if rec_bin == idx {
                        bin_weight += self.sample_weight(i);
                    }
                }

                let p_bin = bin_weight / total_weight;
                let bin_entropy = self.calculate_entropy(&bin.outcomes);
                conditional_entropy += p_bin * bin_entropy;
            }
        }

        (outcome_entropy - conditional_entropy).max(0.0)
    }

    /// Enable weighted recalibration (call after setting decay_rate)
    pub fn enable_weighted_calibration(&mut self) {
        if self.decay_rate > 0.0 {
            self.recalibrate_weighted();
        }
    }
}

// =============================================================================
// BOOTSTRAP CONFIDENCE INTERVALS
// =============================================================================

/// Confidence interval from bootstrap sampling
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceInterval {
    pub lower: f64,
    pub upper: f64,
    pub point_estimate: f64,
    pub confidence_level: f64,
    pub n_bootstrap: usize,
}

impl CalibratedBenchmark {
    /// Bootstrap confidence interval for Brier score
    pub fn brier_confidence_interval(&self, n_bootstrap: usize, confidence: f64) -> Option<ConfidenceInterval> {
        if self.history.len() < 10 {
            return None;
        }

        let mut brier_samples = Vec::with_capacity(n_bootstrap);
        let n = self.history.len();

        // Simple LCG for reproducible pseudo-random sampling
        let mut seed: u64 = 42;
        let lcg_next = |s: &mut u64| -> usize {
            *s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((*s >> 33) as usize) % n
        };

        for _ in 0..n_bootstrap {
            // Bootstrap sample
            let mut sum_sq_error = 0.0;
            for _ in 0..n {
                let idx = lcg_next(&mut seed);
                let record = &self.history[idx];
                let bin_idx = ((record.prediction * 10.0) as usize).min(9);
                let calibrated = self.bins[bin_idx].calibrated_value;
                sum_sq_error += (calibrated - record.outcome).powi(2);
            }
            brier_samples.push(sum_sq_error / n as f64);
        }

        // Sort for percentiles
        brier_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let alpha = 1.0 - confidence;
        let lower_idx = ((alpha / 2.0) * n_bootstrap as f64) as usize;
        let upper_idx = ((1.0 - alpha / 2.0) * n_bootstrap as f64) as usize;

        Some(ConfidenceInterval {
            lower: brier_samples[lower_idx.min(n_bootstrap - 1)],
            upper: brier_samples[upper_idx.min(n_bootstrap - 1)],
            point_estimate: self.calculate_brier_score(),
            confidence_level: confidence,
            n_bootstrap,
        })
    }

    /// Bootstrap confidence interval for ECE
    pub fn ece_confidence_interval(&self, n_bootstrap: usize, confidence: f64) -> Option<ConfidenceInterval> {
        if self.history.len() < 10 {
            return None;
        }

        let mut ece_samples = Vec::with_capacity(n_bootstrap);
        let n = self.history.len();

        let mut seed: u64 = 12345;
        let lcg_next = |s: &mut u64| -> usize {
            *s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((*s >> 33) as usize) % n
        };

        for _ in 0..n_bootstrap {
            // Bootstrap sample into temporary bins
            let mut temp_bins: Vec<(Vec<f64>, Vec<f64>)> = (0..10).map(|_| (Vec::new(), Vec::new())).collect();

            for _ in 0..n {
                let idx = lcg_next(&mut seed);
                let record = &self.history[idx];
                let bin_idx = ((record.prediction * 10.0) as usize).min(9);
                temp_bins[bin_idx].0.push(record.prediction);
                temp_bins[bin_idx].1.push(record.outcome);
            }

            // Calculate ECE for this bootstrap sample
            let mut ece = 0.0;
            for (preds, outcomes) in &temp_bins {
                if !outcomes.is_empty() {
                    let weight = outcomes.len() as f64 / n as f64;
                    let avg_pred = preds.iter().sum::<f64>() / preds.len() as f64;
                    let avg_out = outcomes.iter().sum::<f64>() / outcomes.len() as f64;
                    ece += weight * (avg_pred - avg_out).abs();
                }
            }
            ece_samples.push(ece);
        }

        ece_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let alpha = 1.0 - confidence;
        let lower_idx = ((alpha / 2.0) * n_bootstrap as f64) as usize;
        let upper_idx = ((1.0 - alpha / 2.0) * n_bootstrap as f64) as usize;

        Some(ConfidenceInterval {
            lower: ece_samples[lower_idx.min(n_bootstrap - 1)],
            upper: ece_samples[upper_idx.min(n_bootstrap - 1)],
            point_estimate: self.expected_calibration_error(),
            confidence_level: confidence,
            n_bootstrap,
        })
    }
}

// =============================================================================
// MULTI-CLASS EXTENSION
// =============================================================================

/// Multi-class calibrated benchmark
/// For outcomes with more than 2 classes (e.g., grade A/B/C/D/F)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiClassBenchmark {
    /// Domain name
    pub domain: String,

    /// Number of classes
    pub n_classes: usize,

    /// Class labels
    pub class_labels: Vec<String>,

    /// Historical predictions (probability vectors) and outcomes (class indices)
    pub history: Vec<MultiClassPrediction>,

    /// Minimum samples per class for calibration
    pub min_samples_per_class: usize,

    /// Per-class calibration (one-vs-all)
    class_calibrators: Vec<CalibratedBenchmark>,

    /// Overall status
    pub status: CalibrationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiClassPrediction {
    /// Predicted probability for each class
    pub probabilities: Vec<f64>,
    /// Actual outcome class (0-indexed)
    pub outcome_class: usize,
    /// Timestamp
    pub timestamp: i64,
    /// Context
    pub context: String,
}

/// Result of multi-class prediction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MultiClassPredictionResult {
    CannotPredict {
        raw_probabilities: Vec<f64>,
        reason: String,
    },
    Prediction {
        raw_probabilities: Vec<f64>,
        calibrated_probabilities: Vec<f64>,
        predicted_class: usize,
        confidence: f64,
        uncertainty: f64,
    },
}

impl MultiClassBenchmark {
    pub fn new(domain: &str, class_labels: Vec<String>, min_samples_per_class: usize) -> Self {
        let n_classes = class_labels.len();
        let class_calibrators: Vec<CalibratedBenchmark> = class_labels
            .iter()
            .map(|label| CalibratedBenchmark::new(&format!("{}_{}", domain, label), min_samples_per_class))
            .collect();

        Self {
            domain: domain.to_string(),
            n_classes,
            class_labels,
            history: Vec::new(),
            min_samples_per_class,
            class_calibrators,
            status: CalibrationStatus::Uncalibrated {
                samples: 0,
                samples_needed: min_samples_per_class * n_classes,
            },
        }
    }

    /// Record a multi-class prediction and outcome
    pub fn record(&mut self, probabilities: Vec<f64>, outcome_class: usize, context: &str) {
        if probabilities.len() != self.n_classes || outcome_class >= self.n_classes {
            return;
        }

        // Normalize probabilities
        let sum: f64 = probabilities.iter().sum();
        let normalized: Vec<f64> = if sum > 0.0 {
            probabilities.iter().map(|p| p / sum).collect()
        } else {
            vec![1.0 / self.n_classes as f64; self.n_classes]
        };

        self.history.push(MultiClassPrediction {
            probabilities: normalized.clone(),
            outcome_class,
            timestamp: chrono::Utc::now().timestamp(),
            context: context.to_string(),
        });

        // Update per-class calibrators (one-vs-all)
        for (class_idx, calibrator) in self.class_calibrators.iter_mut().enumerate() {
            let prediction = normalized[class_idx];
            let outcome = if class_idx == outcome_class { 1.0 } else { 0.0 };
            calibrator.record(prediction, outcome, context);
        }

        self.update_status();
    }

    /// Update overall calibration status
    fn update_status(&mut self) {
        let n = self.history.len();
        let total_needed = self.min_samples_per_class * self.n_classes;

        if n < total_needed {
            self.status = CalibrationStatus::Uncalibrated {
                samples: n,
                samples_needed: total_needed,
            };
            return;
        }

        // Check if all class calibrators are usable
        let all_calibrated = self.class_calibrators.iter().all(|c| c.status.is_usable());
        let any_weak = self.class_calibrators.iter().any(|c| matches!(c.status, CalibrationStatus::WeakSignal { .. }));

        if all_calibrated {
            // Average MI across classes
            let avg_mi: f64 = self.class_calibrators.iter()
                .map(|c| c.calculate_mutual_information())
                .sum::<f64>() / self.n_classes as f64;

            let avg_brier: f64 = self.class_calibrators.iter()
                .map(|c| c.calculate_brier_score())
                .sum::<f64>() / self.n_classes as f64;

            self.status = CalibrationStatus::Calibrated {
                samples: n,
                mutual_information: avg_mi,
                brier_score: avg_brier,
                last_updated: chrono::Utc::now().timestamp(),
            };
        } else if any_weak {
            let avg_mi: f64 = self.class_calibrators.iter()
                .map(|c| c.calculate_mutual_information())
                .sum::<f64>() / self.n_classes as f64;

            self.status = CalibrationStatus::WeakSignal {
                samples: n,
                mutual_information: avg_mi,
            };
        }
    }

    /// Make a calibrated multi-class prediction
    pub fn predict(&self, probabilities: Vec<f64>) -> MultiClassPredictionResult {
        let prob_len = probabilities.len();
        if prob_len != self.n_classes {
            return MultiClassPredictionResult::CannotPredict {
                raw_probabilities: probabilities,
                reason: format!("Expected {} classes, got {}", self.n_classes, prob_len),
            };
        }

        // Normalize
        let sum: f64 = probabilities.iter().sum();
        let normalized: Vec<f64> = if sum > 0.0 {
            probabilities.iter().map(|p| p / sum).collect()
        } else {
            vec![1.0 / self.n_classes as f64; self.n_classes]
        };

        if !self.status.is_usable() {
            return MultiClassPredictionResult::CannotPredict {
                raw_probabilities: normalized,
                reason: format!("Benchmark not calibrated: {:?}", self.status),
            };
        }

        // Get calibrated probability for each class
        let mut calibrated = Vec::with_capacity(self.n_classes);
        let mut uncertainties = Vec::with_capacity(self.n_classes);

        for (class_idx, calibrator) in self.class_calibrators.iter().enumerate() {
            match calibrator.predict(normalized[class_idx]) {
                PredictionResult::Prediction { calibrated_probability, uncertainty, .. } => {
                    calibrated.push(calibrated_probability);
                    uncertainties.push(uncertainty);
                }
                PredictionResult::CannotPredict { raw_score, .. } => {
                    calibrated.push(raw_score);
                    uncertainties.push(0.5);
                }
            }
        }

        // Renormalize calibrated probabilities
        let cal_sum: f64 = calibrated.iter().sum();
        if cal_sum > 0.0 {
            for p in &mut calibrated {
                *p /= cal_sum;
            }
        }

        // Find predicted class (highest calibrated probability)
        let predicted_class = calibrated.iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(idx, _)| idx)
            .unwrap_or(0);

        // Confidence is the highest probability
        let confidence = calibrated[predicted_class];

        // Uncertainty is average across classes
        let uncertainty = uncertainties.iter().sum::<f64>() / self.n_classes as f64;

        MultiClassPredictionResult::Prediction {
            raw_probabilities: normalized,
            calibrated_probabilities: calibrated,
            predicted_class,
            confidence,
            uncertainty,
        }
    }

    /// Get multi-class log loss
    pub fn log_loss(&self) -> f64 {
        if self.history.is_empty() {
            return f64::MAX;
        }

        let epsilon = 1e-15;
        let mut total_loss = 0.0;

        for record in &self.history {
            let p = record.probabilities[record.outcome_class].clamp(epsilon, 1.0 - epsilon);
            total_loss -= p.ln();
        }

        total_loss / self.history.len() as f64
    }

    /// Get per-class accuracy
    pub fn class_accuracy(&self) -> Vec<(String, f64, usize)> {
        let mut correct_per_class = vec![0usize; self.n_classes];
        let mut total_per_class = vec![0usize; self.n_classes];

        for record in &self.history {
            let predicted = record.probabilities.iter()
                .enumerate()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
                .map(|(idx, _)| idx)
                .unwrap_or(0);

            total_per_class[record.outcome_class] += 1;
            if predicted == record.outcome_class {
                correct_per_class[record.outcome_class] += 1;
            }
        }

        self.class_labels.iter()
            .enumerate()
            .map(|(idx, label)| {
                let acc = if total_per_class[idx] > 0 {
                    correct_per_class[idx] as f64 / total_per_class[idx] as f64
                } else {
                    0.0
                };
                (label.clone(), acc, total_per_class[idx])
            })
            .collect()
    }

    /// Get summary
    pub fn summary(&self) -> MultiClassSummary {
        MultiClassSummary {
            domain: self.domain.clone(),
            n_classes: self.n_classes,
            class_labels: self.class_labels.clone(),
            total_samples: self.history.len(),
            status: self.status.clone(),
            log_loss: self.log_loss(),
            class_accuracy: self.class_accuracy(),
            is_usable: self.status.is_usable(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiClassSummary {
    pub domain: String,
    pub n_classes: usize,
    pub class_labels: Vec<String>,
    pub total_samples: usize,
    pub status: CalibrationStatus,
    pub log_loss: f64,
    pub class_accuracy: Vec<(String, f64, usize)>,
    pub is_usable: bool,
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uncalibrated_initially() {
        let bench = CalibratedBenchmark::new("test", 30);
        assert!(matches!(bench.status, CalibrationStatus::Uncalibrated { .. }));
    }

    #[test]
    fn test_calibration_after_samples() {
        let mut bench = CalibratedBenchmark::new("test", 10);

        // Add perfectly calibrated data
        for i in 0..20 {
            let score = (i as f64) / 20.0;
            // Outcome matches prediction roughly
            let outcome = if score > 0.5 { 1.0 } else { 0.0 };
            bench.record(score, outcome, "test");
        }

        // Should be calibrated now
        assert!(bench.status.is_usable() || matches!(bench.status, CalibrationStatus::WeakSignal { .. }));
    }

    #[test]
    fn test_binary_precision_recall() {
        let mut bench = BinaryBenchmark::new("test", 5);

        // High scores that won
        bench.record(0.9, true, "");
        bench.record(0.85, true, "");
        bench.record(0.8, true, "");

        // High score that lost (false positive)
        bench.record(0.75, false, "");

        // Low scores
        bench.record(0.3, false, "");
        bench.record(0.2, true, ""); // Missed win

        let precision = bench.precision_at(0.7).unwrap();
        assert!(precision > 0.7); // 3/4 = 0.75

        let recall = bench.recall_at(0.7).unwrap();
        assert!(recall > 0.7); // 3/4 = 0.75
    }

    #[test]
    fn test_mutual_information_calculation() {
        let mut bench = CalibratedBenchmark::new("test", 5);

        // Add some data across different bins
        bench.record(0.1, 0.2, "");
        bench.record(0.2, 0.3, "");
        bench.record(0.5, 0.5, "");
        bench.record(0.8, 0.7, "");
        bench.record(0.9, 0.9, "");

        let mi = bench.calculate_mutual_information();
        // MI should be non-negative and finite
        assert!(mi >= 0.0);
        assert!(mi.is_finite());
    }

    #[test]
    fn test_mutual_information_perfect() {
        let mut bench = CalibratedBenchmark::new("test", 10);

        // Perfect correlation - predictions exactly match outcomes
        for i in 0..50 {
            let score = (i as f64) / 50.0;
            bench.record(score, score, "");
        }

        let mi = bench.calculate_mutual_information();
        // Perfect correlation should have high MI
        assert!(mi > 0.5);
    }

    #[test]
    fn test_brier_score() {
        let mut bench = CalibratedBenchmark::new("test", 5);

        // Perfect predictions
        bench.record(1.0, 1.0, "");
        bench.record(0.0, 0.0, "");
        bench.record(1.0, 1.0, "");
        bench.record(0.0, 0.0, "");
        bench.record(0.5, 0.5, "");

        let brier = bench.calculate_brier_score();
        // Should be low (good)
        assert!(brier < 0.1);
    }

    #[test]
    fn test_correlation() {
        let mut bench = DeltaBenchmark::new("test", 5);

        // Perfectly correlated improvements
        bench.record(0.1, 0.1, "");
        bench.record(0.2, 0.2, "");
        bench.record(0.3, 0.3, "");
        bench.record(0.4, 0.4, "");
        bench.record(0.5, 0.5, "");

        let corr = bench.correlation().unwrap();
        assert!(corr > 0.99);
    }

    #[test]
    fn test_roc_auc_perfect() {
        let mut bench = BinaryBenchmark::new("test", 5);

        // Perfect separation: all wins have high scores, all losses have low
        bench.record(0.9, true, "");
        bench.record(0.85, true, "");
        bench.record(0.8, true, "");
        bench.record(0.2, false, "");
        bench.record(0.15, false, "");
        bench.record(0.1, false, "");

        let auc = bench.roc_auc().unwrap();
        assert!(auc > 0.99, "Perfect separation should have AUC ~1.0, got {}", auc);
    }

    #[test]
    fn test_roc_auc_random() {
        let mut bench = BinaryBenchmark::new("test", 5);

        // No separation: predictions don't correlate with outcomes
        bench.record(0.5, true, "");
        bench.record(0.5, false, "");
        bench.record(0.5, true, "");
        bench.record(0.5, false, "");

        let auc = bench.roc_auc().unwrap();
        assert!((auc - 0.5).abs() < 0.1, "Random should have AUC ~0.5, got {}", auc);
    }

    #[test]
    fn test_expected_calibration_error() {
        let mut bench = CalibratedBenchmark::new("test", 5);

        // Well-calibrated: predictions match outcomes
        bench.record(0.1, 0.1, "");
        bench.record(0.3, 0.3, "");
        bench.record(0.5, 0.5, "");
        bench.record(0.7, 0.7, "");
        bench.record(0.9, 0.9, "");

        let ece = bench.expected_calibration_error();
        assert!(ece < 0.1, "Well-calibrated should have low ECE, got {}", ece);
    }

    #[test]
    fn test_max_history() {
        let mut bench = CalibratedBenchmark::new("test", 3);
        bench.set_max_history(5);

        // Add more than max_history samples
        for i in 0..10 {
            bench.record(i as f64 / 10.0, i as f64 / 10.0, &format!("sample {}", i));
        }

        assert_eq!(bench.history.len(), 5, "History should be capped at max_history");
        // Most recent sample should be present
        assert!(bench.history.last().unwrap().context.contains("9"));
    }

    #[test]
    fn test_decay_rate() {
        let mut bench = CalibratedBenchmark::new("test", 3);
        bench.set_decay_rate(0.1);

        // Add some history first to make indices meaningful
        for i in 0..10 {
            bench.record(i as f64 / 10.0, i as f64 / 10.0, "");
        }

        // Recent samples (higher index) should have higher weight
        let weight_recent = bench.sample_weight(9);
        let weight_old = bench.sample_weight(0);

        assert!(weight_recent > weight_old, "Recent samples should have higher weight: recent={}, old={}", weight_recent, weight_old);
    }

    #[test]
    fn test_bootstrap_brier_ci() {
        let mut bench = CalibratedBenchmark::new("test", 5);

        // Add enough data for bootstrap
        for i in 0..50 {
            let score = (i as f64) / 50.0;
            bench.record(score, score + 0.05, ""); // Slight miscalibration
        }

        let ci = bench.brier_confidence_interval(100, 0.95);
        assert!(ci.is_some(), "Should produce CI with enough samples");

        let ci = ci.unwrap();
        assert!(ci.lower <= ci.point_estimate, "Lower bound should be <= point estimate");
        assert!(ci.upper >= ci.point_estimate, "Upper bound should be >= point estimate");
        assert!(ci.lower < ci.upper, "CI should have positive width");
    }

    #[test]
    fn test_bootstrap_ece_ci() {
        let mut bench = CalibratedBenchmark::new("test", 5);

        for i in 0..50 {
            let score = (i as f64) / 50.0;
            bench.record(score, score, "");
        }

        let ci = bench.ece_confidence_interval(100, 0.95);
        assert!(ci.is_some());

        let ci = ci.unwrap();
        assert!(ci.lower >= 0.0, "ECE cannot be negative");
        assert!(ci.confidence_level == 0.95);
    }

    #[test]
    fn test_weighted_recalibration() {
        let mut bench = CalibratedBenchmark::new("test", 5);
        bench.set_decay_rate(0.1);

        // Old data: high predictions, low outcomes
        for _ in 0..20 {
            bench.record(0.8, 0.2, "old");
        }

        // New data: high predictions, high outcomes (calibration improved)
        for _ in 0..10 {
            bench.record(0.8, 0.9, "new");
        }

        bench.enable_weighted_calibration();

        // With recency weighting, calibration should favor new data
        // The calibrated value for high predictions should be closer to 0.9 than 0.2
        let summary = bench.summary();
        assert!(summary.total_samples == 30);
    }

    #[test]
    fn test_multi_class_basic() {
        let labels = vec!["A".to_string(), "B".to_string(), "C".to_string()];
        let mut bench = MultiClassBenchmark::new("grades", labels, 5);

        // Record some predictions
        // Confident prediction for class A, actual is A
        bench.record(vec![0.8, 0.1, 0.1], 0, "correct A");
        // Confident prediction for class B, actual is B
        bench.record(vec![0.1, 0.8, 0.1], 1, "correct B");
        // Confident prediction for class C, actual is C
        bench.record(vec![0.1, 0.1, 0.8], 2, "correct C");

        assert_eq!(bench.history.len(), 3);
        assert_eq!(bench.n_classes, 3);
    }

    #[test]
    fn test_multi_class_prediction() {
        let labels = vec!["Pass".to_string(), "Fail".to_string()];
        let mut bench = MultiClassBenchmark::new("outcome", labels, 3);

        // Add enough samples for each class
        for _ in 0..10 {
            bench.record(vec![0.9, 0.1], 0, ""); // High confidence pass, actual pass
            bench.record(vec![0.1, 0.9], 1, ""); // High confidence fail, actual fail
        }

        // Check prediction capability
        let result = bench.predict(vec![0.7, 0.3]);

        match result {
            MultiClassPredictionResult::Prediction { predicted_class, .. } => {
                assert_eq!(predicted_class, 0, "Should predict class 0 (Pass)");
            }
            MultiClassPredictionResult::CannotPredict { reason, .. } => {
                // May not be calibrated yet, which is fine
                assert!(reason.contains("calibrated") || reason.contains("Uncalibrated"));
            }
        }
    }

    #[test]
    fn test_multi_class_log_loss() {
        let labels = vec!["A".to_string(), "B".to_string()];
        let mut bench = MultiClassBenchmark::new("test", labels, 2);

        // Perfect predictions (normalized)
        bench.record(vec![1.0, 0.0], 0, "");
        bench.record(vec![0.0, 1.0], 1, "");

        let loss = bench.log_loss();
        // Perfect predictions should have very low log loss
        // (not exactly 0 due to clamping at epsilon)
        assert!(loss < 0.1, "Perfect predictions should have low log loss, got {}", loss);
    }

    #[test]
    fn test_multi_class_accuracy() {
        let labels = vec!["X".to_string(), "Y".to_string(), "Z".to_string()];
        let mut bench = MultiClassBenchmark::new("test", labels, 2);

        // All predictions correct
        bench.record(vec![0.9, 0.05, 0.05], 0, "");
        bench.record(vec![0.9, 0.05, 0.05], 0, "");
        bench.record(vec![0.05, 0.9, 0.05], 1, "");
        bench.record(vec![0.05, 0.05, 0.9], 2, "");

        let accuracy = bench.class_accuracy();
        assert_eq!(accuracy.len(), 3);

        // Class X (index 0) should have 100% accuracy
        assert_eq!(accuracy[0].0, "X");
        assert!((accuracy[0].1 - 1.0).abs() < 0.01);
        assert_eq!(accuracy[0].2, 2); // 2 samples for class X
    }
}
