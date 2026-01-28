//! Sophisticated Benchmarking System for Socratic Tuner
//!
//! Integrates concepts from:
//! - portfolio-analysis: Confidence intervals, uncertainty tracking, paradigm potential
//! - benchmark (Go): Statistical validation, weight validation, grade system
//!
//! Adapted for real-time model behavior measurement.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// STATISTICAL VALIDATION (Ported from Go benchmark/internal/models)
// ============================================================================

/// ANOVA-style bias analysis for detecting technology/method bias
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BiasAnalysis {
    /// F-statistic from one-way ANOVA
    pub f_statistic: f64,
    /// p-value for significance
    pub p_value: f64,
    /// Degrees of freedom (between groups)
    pub df_between: usize,
    /// Degrees of freedom (within groups)
    pub df_within: usize,
    /// Whether bias is statistically significant (p < threshold)
    pub is_significant: bool,
    /// Group means for inspection
    pub group_means: HashMap<String, f64>,
}

/// Correlation analysis using Pearson and Spearman coefficients
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CorrelationData {
    /// Pearson correlation coefficient (-1 to 1)
    pub pearson: f64,
    /// Spearman rank correlation coefficient (-1 to 1)
    pub spearman: f64,
    /// p-value for Pearson correlation
    pub pearson_p_value: f64,
    /// p-value for Spearman correlation
    pub spearman_p_value: f64,
    /// Sample size used
    pub n: usize,
}

/// Distribution normality testing
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DistributionData {
    /// Shapiro-Wilk test statistic
    pub shapiro_wilk_w: f64,
    /// Shapiro-Wilk p-value
    pub shapiro_wilk_p: f64,
    /// Whether distribution is approximately normal (p > 0.05)
    pub is_normal: bool,
    /// Skewness of the distribution
    pub skewness: f64,
    /// Kurtosis of the distribution
    pub kurtosis: f64,
    /// Sample mean
    pub mean: f64,
    /// Sample standard deviation
    pub std_dev: f64,
}

/// Outlier detection using IQR method
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OutlierData {
    /// Number of outliers detected
    pub count: usize,
    /// Indices of outliers in original data
    pub indices: Vec<usize>,
    /// Lower fence (Q1 - 1.5*IQR)
    pub lower_fence: f64,
    /// Upper fence (Q3 + 1.5*IQR)
    pub upper_fence: f64,
    /// First quartile
    pub q1: f64,
    /// Third quartile
    pub q3: f64,
    /// Interquartile range
    pub iqr: f64,
}

/// Complete statistical validation suite
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatisticalValidation {
    pub bias: BiasAnalysis,
    pub correlation: CorrelationData,
    pub distribution: DistributionData,
    pub outliers: OutlierData,
    /// Overall statistical confidence (0-1)
    pub confidence: f64,
    /// Warnings about data quality
    pub warnings: Vec<String>,
}

// ============================================================================
// UNCERTAINTY TRACKING (Ported from portfolio-analysis/orchestrator.py)
// ============================================================================

/// Individual uncertainty factor with reason and magnitude
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UncertaintyFactor {
    pub reason: String,
    pub magnitude: f64,
    pub category: UncertaintyCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UncertaintyCategory {
    DataQuality,
    SampleSize,
    Volatility,
    Measurement,
    ModelBehavior,
}

/// Uncertainty tracking with accumulated factors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UncertaintyTracking {
    /// Base uncertainty level (default: 5%)
    pub base_uncertainty: f64,
    /// Accumulated uncertainty factors
    pub factors: Vec<UncertaintyFactor>,
    /// Total confidence interval (capped at 25%)
    pub confidence_interval: f64,
    /// Score range (low, high)
    pub score_range: (f64, f64),
    /// Whether auto-decisions should be blocked due to high uncertainty
    pub block_auto_decisions: bool,
}

impl Default for UncertaintyTracking {
    fn default() -> Self {
        Self {
            base_uncertainty: 5.0,
            factors: Vec::new(),
            confidence_interval: 5.0,
            score_range: (0.0, 100.0),
            block_auto_decisions: false,
        }
    }
}

impl UncertaintyTracking {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an uncertainty factor
    pub fn add_factor(&mut self, reason: &str, magnitude: f64, category: UncertaintyCategory) {
        self.factors.push(UncertaintyFactor {
            reason: reason.to_string(),
            magnitude,
            category,
        });
        self.recalculate();
    }

    /// Recalculate confidence interval based on accumulated factors
    fn recalculate(&mut self) {
        let additional: f64 = self.factors.iter().map(|f| f.magnitude).sum();
        self.confidence_interval = (self.base_uncertainty + additional).min(25.0);
        self.block_auto_decisions = self.confidence_interval > 15.0;
    }

    /// Calculate score range given a point estimate
    pub fn calculate_range(&mut self, score: f64) {
        let half_interval = self.confidence_interval / 2.0;
        self.score_range = (
            (score - half_interval).max(0.0),
            (score + half_interval).min(100.0),
        );
    }
}

// ============================================================================
// WEIGHT VALIDATION (Ported from Go benchmark)
// ============================================================================

/// Configurable weights for benchmark dimensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkWeights {
    pub inference_speed: f64,
    pub latency: f64,
    pub memory_efficiency: f64,
    pub learning_rate: f64,
    pub steering_accuracy: f64,
    pub convergence: f64,
}

impl Default for BenchmarkWeights {
    fn default() -> Self {
        Self {
            inference_speed: 0.20,
            latency: 0.15,
            memory_efficiency: 0.15,
            learning_rate: 0.20,
            steering_accuracy: 0.15,
            convergence: 0.15,
        }
    }
}

impl BenchmarkWeights {
    /// Validate that weights sum to 1.0 (within tolerance)
    pub fn validate(&self) -> Result<(), BenchmarkError> {
        let total = self.inference_speed
            + self.latency
            + self.memory_efficiency
            + self.learning_rate
            + self.steering_accuracy
            + self.convergence;

        if (total - 1.0).abs() > 0.01 {
            return Err(BenchmarkError::WeightsSumInvalid {
                actual: total,
                expected: 1.0,
            });
        }

        // Check for negative weights
        if self.inference_speed < 0.0
            || self.latency < 0.0
            || self.memory_efficiency < 0.0
            || self.learning_rate < 0.0
            || self.steering_accuracy < 0.0
            || self.convergence < 0.0
        {
            return Err(BenchmarkError::NegativeWeight);
        }

        Ok(())
    }
}

// ============================================================================
// GRADE SYSTEM (Ported from Go benchmark)
// ============================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Grade {
    A,
    B,
    C,
    D,
    F,
}

impl Grade {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 90.0 => Grade::A,
            s if s >= 80.0 => Grade::B,
            s if s >= 70.0 => Grade::C,
            s if s >= 60.0 => Grade::D,
            _ => Grade::F,
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            Grade::A => "#22c55e", // green
            Grade::B => "#84cc16", // lime
            Grade::C => "#eab308", // yellow
            Grade::D => "#f97316", // orange
            Grade::F => "#ef4444", // red
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Grade::A => "Excellent",
            Grade::B => "Good",
            Grade::C => "Average",
            Grade::D => "Below Average",
            Grade::F => "Poor",
        }
    }
}

// ============================================================================
// SOCRATIC-SPECIFIC METRICS
// ============================================================================

/// Inference performance metrics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InferenceMetrics {
    pub tokens_per_second: f64,
    pub avg_latency_ms: f64,
    pub p50_latency_ms: f64,
    pub p95_latency_ms: f64,
    pub p99_latency_ms: f64,
    pub total_tokens: u64,
    pub total_requests: u64,
    pub error_rate: f64,
}

/// Learning/training metrics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LearningMetrics {
    /// Current learning rate
    pub learning_rate: f64,
    /// Loss trend (negative = improving)
    pub loss_trend: f64,
    /// LoRA magnitude
    pub lora_magnitude: f64,
    /// Gradient norm (for stability)
    pub gradient_norm: f64,
    /// Convergence score (0-100)
    pub convergence_score: f64,
    /// Whether training has plateaued
    pub has_plateaued: bool,
}

/// Steering accuracy metrics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SteeringMetrics {
    /// Prediction accuracy of steering vectors
    pub prediction_accuracy: f64,
    /// Divergence from baseline behavior
    pub divergence_from_baseline: f64,
    /// Stability of steering effect
    pub steering_stability: f64,
    /// Number of steering interventions
    pub intervention_count: u64,
}

/// Memory efficiency metrics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoryMetrics {
    /// Current memory usage (bytes)
    pub current_bytes: u64,
    /// Peak memory usage (bytes)
    pub peak_bytes: u64,
    /// Memory efficiency ratio (useful / total)
    pub efficiency_ratio: f64,
    /// KV cache hit rate
    pub kv_cache_hit_rate: f64,
    /// Number of evictions
    pub eviction_count: u64,
}

/// Paradigm potential - separate from current score
/// (What could this become vs what it is now)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ParadigmPotential {
    /// Potential for emergent behavior
    pub emergence_potential: f64,
    /// Potential for generalization
    pub generalization_potential: f64,
    /// Potential for novel capabilities
    pub novelty_potential: f64,
    /// Overall paradigm score
    pub overall: f64,
    /// Reasoning for potential assessment
    pub reasoning: Vec<String>,
}

// ============================================================================
// MAIN BENCHMARK STRUCT
// ============================================================================

/// Complete Socratic benchmark with all metrics and validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocraticBenchmark {
    /// Unique benchmark ID
    pub id: String,
    /// Timestamp of benchmark
    pub timestamp: i64,
    /// Model/mind being benchmarked
    pub model_id: String,

    // Core metrics
    pub inference: InferenceMetrics,
    pub learning: LearningMetrics,
    pub steering: SteeringMetrics,
    pub memory: MemoryMetrics,

    // Analysis
    pub statistics: StatisticalValidation,
    pub uncertainty: UncertaintyTracking,
    pub paradigm_potential: ParadigmPotential,

    // Scoring
    pub weights: BenchmarkWeights,
    pub raw_score: f64,
    pub weighted_score: f64,
    pub grade: Grade,

    // Metadata
    pub tags: Vec<String>,
    pub notes: String,
}

impl SocraticBenchmark {
    /// Create a new benchmark with default weights
    pub fn new(model_id: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: chrono::Utc::now().timestamp(),
            model_id: model_id.to_string(),
            inference: InferenceMetrics::default(),
            learning: LearningMetrics::default(),
            steering: SteeringMetrics::default(),
            memory: MemoryMetrics::default(),
            statistics: StatisticalValidation::default(),
            uncertainty: UncertaintyTracking::new(),
            paradigm_potential: ParadigmPotential::default(),
            weights: BenchmarkWeights::default(),
            raw_score: 0.0,
            weighted_score: 0.0,
            grade: Grade::F,
            tags: Vec::new(),
            notes: String::new(),
        }
    }

    /// Calculate weighted score from metrics
    pub fn calculate_score(&mut self) -> Result<(), BenchmarkError> {
        self.weights.validate()?;

        // Normalize each metric to 0-100 scale
        let inference_score = self.normalize_inference();
        let latency_score = self.normalize_latency();
        let memory_score = self.normalize_memory();
        let learning_score = self.normalize_learning();
        let steering_score = self.normalize_steering();
        let convergence_score = self.learning.convergence_score;

        // Calculate weighted score
        self.weighted_score = inference_score * self.weights.inference_speed
            + latency_score * self.weights.latency
            + memory_score * self.weights.memory_efficiency
            + learning_score * self.weights.learning_rate
            + steering_score * self.weights.steering_accuracy
            + convergence_score * self.weights.convergence;

        // Raw score is average of all components
        self.raw_score = (inference_score
            + latency_score
            + memory_score
            + learning_score
            + steering_score
            + convergence_score)
            / 6.0;

        // Calculate grade
        self.grade = Grade::from_score(self.weighted_score);

        // Update uncertainty with score range
        self.uncertainty.calculate_range(self.weighted_score);

        Ok(())
    }

    fn normalize_inference(&self) -> f64 {
        // Assume 100 tok/s = 100 score, linear scaling
        (self.inference.tokens_per_second / 100.0 * 100.0).min(100.0)
    }

    fn normalize_latency(&self) -> f64 {
        // Lower latency = higher score
        // 0ms = 100, 1000ms = 0
        (100.0 - self.inference.avg_latency_ms / 10.0).max(0.0).min(100.0)
    }

    fn normalize_memory(&self) -> f64 {
        self.memory.efficiency_ratio * 100.0
    }

    fn normalize_learning(&self) -> f64 {
        // Negative loss trend = good, positive = bad
        let trend_score = (-self.learning.loss_trend * 100.0 + 50.0)
            .max(0.0)
            .min(100.0);
        trend_score
    }

    fn normalize_steering(&self) -> f64 {
        self.steering.prediction_accuracy * 100.0
    }

    /// Add uncertainty factor based on data quality
    pub fn assess_data_quality(&mut self) {
        // Small sample size
        if self.inference.total_requests < 100 {
            self.uncertainty.add_factor(
                "Small sample size (< 100 requests)",
                3.0,
                UncertaintyCategory::SampleSize,
            );
        }

        // High error rate
        if self.inference.error_rate > 0.05 {
            self.uncertainty.add_factor(
                "High error rate (> 5%)",
                5.0,
                UncertaintyCategory::DataQuality,
            );
        }

        // High latency variance
        if self.inference.p99_latency_ms > self.inference.p50_latency_ms * 10.0 {
            self.uncertainty.add_factor(
                "High latency variance (p99 > 10x p50)",
                4.0,
                UncertaintyCategory::Volatility,
            );
        }

        // Training instability
        if self.learning.gradient_norm > 10.0 {
            self.uncertainty.add_factor(
                "High gradient norm (> 10)",
                6.0,
                UncertaintyCategory::ModelBehavior,
            );
        }
    }
}

// ============================================================================
// BENCHMARK COMPARISON
// ============================================================================

/// Result of comparing two benchmarks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkComparison {
    pub baseline_id: String,
    pub current_id: String,
    pub score_delta: f64,
    pub grade_change: (Grade, Grade),
    pub improvements: Vec<String>,
    pub regressions: Vec<String>,
    pub is_significant: bool,
    pub confidence: f64,
}

impl BenchmarkComparison {
    pub fn compare(baseline: &SocraticBenchmark, current: &SocraticBenchmark) -> Self {
        let score_delta = current.weighted_score - baseline.weighted_score;
        let mut improvements = Vec::new();
        let mut regressions = Vec::new();

        // Compare inference
        if current.inference.tokens_per_second > baseline.inference.tokens_per_second * 1.1 {
            improvements.push(format!(
                "Inference speed: {:.1} → {:.1} tok/s (+{:.1}%)",
                baseline.inference.tokens_per_second,
                current.inference.tokens_per_second,
                (current.inference.tokens_per_second / baseline.inference.tokens_per_second - 1.0)
                    * 100.0
            ));
        } else if current.inference.tokens_per_second < baseline.inference.tokens_per_second * 0.9 {
            regressions.push(format!(
                "Inference speed: {:.1} → {:.1} tok/s ({:.1}%)",
                baseline.inference.tokens_per_second,
                current.inference.tokens_per_second,
                (current.inference.tokens_per_second / baseline.inference.tokens_per_second - 1.0)
                    * 100.0
            ));
        }

        // Compare latency
        if current.inference.avg_latency_ms < baseline.inference.avg_latency_ms * 0.9 {
            improvements.push(format!(
                "Latency: {:.1}ms → {:.1}ms (-{:.1}%)",
                baseline.inference.avg_latency_ms,
                current.inference.avg_latency_ms,
                (1.0 - current.inference.avg_latency_ms / baseline.inference.avg_latency_ms) * 100.0
            ));
        } else if current.inference.avg_latency_ms > baseline.inference.avg_latency_ms * 1.1 {
            regressions.push(format!(
                "Latency: {:.1}ms → {:.1}ms (+{:.1}%)",
                baseline.inference.avg_latency_ms,
                current.inference.avg_latency_ms,
                (current.inference.avg_latency_ms / baseline.inference.avg_latency_ms - 1.0) * 100.0
            ));
        }

        // Compare learning convergence
        if current.learning.convergence_score > baseline.learning.convergence_score + 5.0 {
            improvements.push(format!(
                "Convergence: {:.1} → {:.1}",
                baseline.learning.convergence_score, current.learning.convergence_score
            ));
        } else if current.learning.convergence_score < baseline.learning.convergence_score - 5.0 {
            regressions.push(format!(
                "Convergence: {:.1} → {:.1}",
                baseline.learning.convergence_score, current.learning.convergence_score
            ));
        }

        // Determine significance (> 5 point change with low uncertainty)
        let combined_uncertainty =
            (current.uncertainty.confidence_interval + baseline.uncertainty.confidence_interval)
                / 2.0;
        let is_significant = score_delta.abs() > combined_uncertainty;

        Self {
            baseline_id: baseline.id.clone(),
            current_id: current.id.clone(),
            score_delta,
            grade_change: (baseline.grade, current.grade),
            improvements,
            regressions,
            is_significant,
            confidence: 100.0 - combined_uncertainty,
        }
    }
}

// ============================================================================
// ERRORS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BenchmarkError {
    WeightsSumInvalid { actual: f64, expected: f64 },
    NegativeWeight,
    InsufficientData { required: usize, actual: usize },
    CalculationError(String),
}

impl std::fmt::Display for BenchmarkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BenchmarkError::WeightsSumInvalid { actual, expected } => {
                write!(f, "Weights sum to {} but should be {}", actual, expected)
            }
            BenchmarkError::NegativeWeight => write!(f, "Weights cannot be negative"),
            BenchmarkError::InsufficientData { required, actual } => {
                write!(f, "Need {} data points but only have {}", required, actual)
            }
            BenchmarkError::CalculationError(msg) => write!(f, "Calculation error: {}", msg),
        }
    }
}

impl std::error::Error for BenchmarkError {}

// ============================================================================
// STATISTICAL COMPUTATION HELPERS
// ============================================================================

/// Calculate percentiles safely (handles empty input)
pub fn calculate_percentiles(values: &[f64], percentiles: &[f64]) -> HashMap<String, f64> {
    let mut results = HashMap::new();

    if values.is_empty() {
        return results;
    }

    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    if sorted.len() == 1 {
        for &p in percentiles {
            results.insert(format!("p{}", p as i32), sorted[0]);
        }
        return results;
    }

    for &p in percentiles {
        let index = ((p / 100.0) * (sorted.len() - 1) as f64).round() as usize;
        let index = index.min(sorted.len() - 1);
        results.insert(format!("p{}", p as i32), sorted[index]);
    }

    results
}

/// Calculate mean and standard deviation
pub fn calculate_mean_std(values: &[f64]) -> (f64, f64) {
    if values.is_empty() {
        return (0.0, 0.0);
    }

    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;

    if values.len() == 1 {
        return (mean, 0.0);
    }

    let variance = values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    let std_dev = variance.sqrt();

    (mean, std_dev)
}

/// Detect outliers using IQR method
pub fn detect_outliers(values: &[f64]) -> OutlierData {
    if values.len() < 4 {
        return OutlierData::default();
    }

    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let n = sorted.len();
    let q1_idx = n / 4;
    let q3_idx = (3 * n) / 4;

    let q1 = sorted[q1_idx];
    let q3 = sorted[q3_idx];
    let iqr = q3 - q1;

    let lower_fence = q1 - 1.5 * iqr;
    let upper_fence = q3 + 1.5 * iqr;

    let mut indices = Vec::new();
    for (i, &v) in values.iter().enumerate() {
        if v < lower_fence || v > upper_fence {
            indices.push(i);
        }
    }

    OutlierData {
        count: indices.len(),
        indices,
        lower_fence,
        upper_fence,
        q1,
        q3,
        iqr,
    }
}

/// Calculate skewness of distribution
pub fn calculate_skewness(values: &[f64]) -> f64 {
    if values.len() < 3 {
        return 0.0;
    }

    let (mean, std_dev) = calculate_mean_std(values);
    if std_dev == 0.0 {
        return 0.0;
    }

    let n = values.len() as f64;
    let m3: f64 = values.iter().map(|x| ((x - mean) / std_dev).powi(3)).sum::<f64>() / n;

    m3
}

/// Calculate kurtosis of distribution
pub fn calculate_kurtosis(values: &[f64]) -> f64 {
    if values.len() < 4 {
        return 0.0;
    }

    let (mean, std_dev) = calculate_mean_std(values);
    if std_dev == 0.0 {
        return 0.0;
    }

    let n = values.len() as f64;
    let m4: f64 = values.iter().map(|x| ((x - mean) / std_dev).powi(4)).sum::<f64>() / n;

    m4 - 3.0 // Excess kurtosis (normal = 0)
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weights_validation() {
        let weights = BenchmarkWeights::default();
        assert!(weights.validate().is_ok());

        let bad_weights = BenchmarkWeights {
            inference_speed: 0.5,
            latency: 0.5,
            memory_efficiency: 0.5,
            learning_rate: 0.5,
            steering_accuracy: 0.5,
            convergence: 0.5,
        };
        assert!(bad_weights.validate().is_err());
    }

    #[test]
    fn test_grade_from_score() {
        assert_eq!(Grade::from_score(95.0), Grade::A);
        assert_eq!(Grade::from_score(85.0), Grade::B);
        assert_eq!(Grade::from_score(75.0), Grade::C);
        assert_eq!(Grade::from_score(65.0), Grade::D);
        assert_eq!(Grade::from_score(55.0), Grade::F);
    }

    #[test]
    fn test_uncertainty_tracking() {
        let mut uncertainty = UncertaintyTracking::new();
        assert_eq!(uncertainty.confidence_interval, 5.0);

        uncertainty.add_factor("Test factor", 5.0, UncertaintyCategory::DataQuality);
        assert_eq!(uncertainty.confidence_interval, 10.0);

        // Test cap at 25%
        uncertainty.add_factor("Big factor", 20.0, UncertaintyCategory::Volatility);
        assert_eq!(uncertainty.confidence_interval, 25.0);
        assert!(uncertainty.block_auto_decisions);
    }

    #[test]
    fn test_percentiles_empty() {
        let result = calculate_percentiles(&[], &[50.0, 95.0]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_percentiles_single() {
        let result = calculate_percentiles(&[42.0], &[50.0, 95.0]);
        assert_eq!(result.get("p50"), Some(&42.0));
        assert_eq!(result.get("p95"), Some(&42.0));
    }

    #[test]
    fn test_percentiles_normal() {
        let values: Vec<f64> = (1..=100).map(|x| x as f64).collect();
        let result = calculate_percentiles(&values, &[50.0, 95.0, 99.0]);
        assert_eq!(result.get("p50"), Some(&50.0));
        assert_eq!(result.get("p95"), Some(&95.0));
        assert_eq!(result.get("p99"), Some(&99.0));
    }

    #[test]
    fn test_outlier_detection() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0, 100.0]; // 100 is outlier
        let outliers = detect_outliers(&values);
        assert_eq!(outliers.count, 1);
        assert!(outliers.indices.contains(&5));
    }

    #[test]
    fn test_benchmark_score_calculation() {
        let mut benchmark = SocraticBenchmark::new("test-model");
        benchmark.inference.tokens_per_second = 50.0;
        benchmark.inference.avg_latency_ms = 100.0;
        benchmark.memory.efficiency_ratio = 0.8;
        benchmark.learning.convergence_score = 70.0;
        benchmark.steering.prediction_accuracy = 0.75;

        assert!(benchmark.calculate_score().is_ok());
        assert!(benchmark.weighted_score > 0.0);
        assert!(benchmark.grade != Grade::F || benchmark.weighted_score < 60.0);
    }
}
