//! Calibrated Benchmark Commands
//!
//! Tauri commands for the honest benchmarking system.
//! No theater. Just measurement.

use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

use crate::calibrated_benchmark::{
    BinaryBenchmark, CalibrationStatus, CalibrationSummary,
    CalibratedBenchmark, DeltaBenchmark, PredictionResult,
};
use serde::{Deserialize, Serialize};

// =============================================================================
// STATE
// =============================================================================

/// State for calibrated benchmarks
pub struct CalibratedBenchmarkState {
    /// Contract outcome benchmark (Mercenary)
    pub contracts: Mutex<BinaryBenchmark>,

    /// Learning improvement benchmark (Socratic)
    pub learning: Mutex<DeltaBenchmark>,

    /// Generic benchmarks by domain
    pub domains: Mutex<HashMap<String, CalibratedBenchmark>>,
}

impl CalibratedBenchmarkState {
    pub fn new() -> Self {
        Self {
            contracts: Mutex::new(BinaryBenchmark::new("contracts", 30)),
            learning: Mutex::new(DeltaBenchmark::new("learning", 20)),
            domains: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for CalibratedBenchmarkState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// CONTRACT BENCHMARK COMMANDS (Mercenary)
// =============================================================================

/// Record a contract prediction and outcome
#[tauri::command]
pub fn cal_contract_record(
    prediction: f64,
    won: bool,
    context: String,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<CalibrationSummary, String> {
    let mut bench = state.contracts.lock().map_err(|e| e.to_string())?;
    bench.record(prediction, won, &context);
    Ok(bench.summary())
}

/// Predict contract success probability
#[tauri::command]
pub fn cal_contract_predict(
    raw_score: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<PredictionResult, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.predict(raw_score))
}

/// Get contract benchmark status
#[tauri::command]
pub fn cal_contract_status(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<CalibrationSummary, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.summary())
}

/// Get precision at threshold
#[tauri::command]
pub fn cal_contract_precision(
    threshold: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<f64>, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.precision_at(threshold))
}

/// Get recall at threshold
#[tauri::command]
pub fn cal_contract_recall(
    threshold: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<f64>, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.recall_at(threshold))
}

/// Get F1 at threshold
#[tauri::command]
pub fn cal_contract_f1(
    threshold: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<f64>, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.f1_at(threshold))
}

/// Find optimal threshold
#[tauri::command]
pub fn cal_contract_optimal_threshold(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<(f64, f64)>, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.optimal_threshold())
}

/// Get ROC-AUC (threshold-independent discrimination metric)
#[tauri::command]
pub fn cal_contract_roc_auc(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<f64>, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.roc_auc())
}

/// Get Expected Calibration Error
#[tauri::command]
pub fn cal_contract_ece(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<f64, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.ece())
}

// =============================================================================
// LEARNING BENCHMARK COMMANDS (Socratic)
// =============================================================================

/// Record a learning prediction and outcome
#[tauri::command]
pub fn cal_learning_record(
    predicted_improvement: f64,
    actual_improvement: f64,
    context: String,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<CalibrationSummary, String> {
    let mut bench = state.learning.lock().map_err(|e| e.to_string())?;
    bench.record(predicted_improvement, actual_improvement, &context);
    Ok(bench.summary())
}

/// Predict learning improvement
#[tauri::command]
pub fn cal_learning_predict(
    predicted_improvement: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<PredictionResult, String> {
    let bench = state.learning.lock().map_err(|e| e.to_string())?;
    Ok(bench.predict(predicted_improvement))
}

/// Get learning benchmark status
#[tauri::command]
pub fn cal_learning_status(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<CalibrationSummary, String> {
    let bench = state.learning.lock().map_err(|e| e.to_string())?;
    Ok(bench.summary())
}

/// Get correlation between predicted and actual improvement
#[tauri::command]
pub fn cal_learning_correlation(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<f64>, String> {
    let bench = state.learning.lock().map_err(|e| e.to_string())?;
    Ok(bench.correlation())
}

/// Get mean absolute error
#[tauri::command]
pub fn cal_learning_mae(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<f64, String> {
    let bench = state.learning.lock().map_err(|e| e.to_string())?;
    Ok(bench.mae())
}

// =============================================================================
// GENERIC DOMAIN COMMANDS
// =============================================================================

/// Create a new calibrated benchmark for a domain
#[tauri::command]
pub fn cal_domain_create(
    domain: String,
    min_samples: usize,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<CalibrationSummary, String> {
    let mut domains = state.domains.lock().map_err(|e| e.to_string())?;

    let min_samples = min_samples.max(5); // At least 5 samples
    let bench = CalibratedBenchmark::new(&domain, min_samples);
    let summary = bench.summary();

    domains.insert(domain, bench);
    Ok(summary)
}

/// Record prediction-outcome pair for a domain
#[tauri::command]
pub fn cal_domain_record(
    domain: String,
    prediction: f64,
    outcome: f64,
    context: String,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<CalibrationSummary, String> {
    let mut domains = state.domains.lock().map_err(|e| e.to_string())?;

    let bench = domains.get_mut(&domain)
        .ok_or_else(|| format!("Domain '{}' not found", domain))?;

    bench.record(prediction, outcome, &context);
    Ok(bench.summary())
}

/// Get prediction for a domain
#[tauri::command]
pub fn cal_domain_predict(
    domain: String,
    raw_score: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<PredictionResult, String> {
    let domains = state.domains.lock().map_err(|e| e.to_string())?;

    let bench = domains.get(&domain)
        .ok_or_else(|| format!("Domain '{}' not found", domain))?;

    Ok(bench.predict(raw_score))
}

/// Get domain benchmark status
#[tauri::command]
pub fn cal_domain_status(
    domain: String,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<CalibrationSummary, String> {
    let domains = state.domains.lock().map_err(|e| e.to_string())?;

    let bench = domains.get(&domain)
        .ok_or_else(|| format!("Domain '{}' not found", domain))?;

    Ok(bench.summary())
}

/// List all domains
#[tauri::command]
pub fn cal_domain_list(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Vec<String>, String> {
    let domains = state.domains.lock().map_err(|e| e.to_string())?;
    Ok(domains.keys().cloned().collect())
}

/// Get all domain summaries
#[tauri::command]
pub fn cal_all_summaries(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<AllBenchmarkSummaries, String> {
    let contracts = state.contracts.lock().map_err(|e| e.to_string())?;
    let learning = state.learning.lock().map_err(|e| e.to_string())?;
    let domains = state.domains.lock().map_err(|e| e.to_string())?;

    let domain_summaries: HashMap<String, CalibrationSummary> = domains
        .iter()
        .map(|(k, v)| (k.clone(), v.summary()))
        .collect();

    Ok(AllBenchmarkSummaries {
        contracts: contracts.summary(),
        learning: learning.summary(),
        domains: domain_summaries,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllBenchmarkSummaries {
    pub contracts: CalibrationSummary,
    pub learning: CalibrationSummary,
    pub domains: HashMap<String, CalibrationSummary>,
}

// =============================================================================
// EXPORT/IMPORT
// =============================================================================

/// Export all benchmark data
#[tauri::command]
pub fn cal_export(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<String, String> {
    let contracts = state.contracts.lock().map_err(|e| e.to_string())?;
    let learning = state.learning.lock().map_err(|e| e.to_string())?;
    let domains = state.domains.lock().map_err(|e| e.to_string())?;

    let export = serde_json::json!({
        "contracts": *contracts,
        "learning": *learning,
        "domains": *domains,
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "version": "1.0"
    });

    serde_json::to_string_pretty(&export).map_err(|e| e.to_string())
}

/// Set decay rate for a domain (recency weighting)
#[tauri::command]
pub fn cal_domain_set_decay(
    domain: String,
    decay_rate: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<(), String> {
    let mut domains = state.domains.lock().map_err(|e| e.to_string())?;

    let bench = domains.get_mut(&domain)
        .ok_or_else(|| format!("Domain '{}' not found", domain))?;

    bench.set_decay_rate(decay_rate);
    Ok(())
}

/// Set max history for a domain
#[tauri::command]
pub fn cal_domain_set_max_history(
    domain: String,
    max_history: usize,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<(), String> {
    let mut domains = state.domains.lock().map_err(|e| e.to_string())?;

    let bench = domains.get_mut(&domain)
        .ok_or_else(|| format!("Domain '{}' not found", domain))?;

    bench.set_max_history(max_history);
    Ok(())
}

/// Check if any benchmark is usable
#[tauri::command]
pub fn cal_any_usable(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<bool, String> {
    let contracts = state.contracts.lock().map_err(|e| e.to_string())?;
    let learning = state.learning.lock().map_err(|e| e.to_string())?;
    let domains = state.domains.lock().map_err(|e| e.to_string())?;

    if contracts.status().is_usable() {
        return Ok(true);
    }

    if matches!(learning.summary().status, CalibrationStatus::Calibrated { .. }) {
        return Ok(true);
    }

    for bench in domains.values() {
        if bench.status.is_usable() {
            return Ok(true);
        }
    }

    Ok(false)
}

/// Get honest assessment of benchmark readiness
#[tauri::command]
pub fn cal_readiness_report(
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<ReadinessReport, String> {
    let contracts = state.contracts.lock().map_err(|e| e.to_string())?;
    let learning = state.learning.lock().map_err(|e| e.to_string())?;

    let contracts_summary = contracts.summary();
    let learning_summary = learning.summary();

    let contracts_ready = contracts_summary.is_usable;
    let learning_ready = learning_summary.is_usable;

    let mut messages = Vec::new();

    if !contracts_ready {
        messages.push(format!(
            "Contracts: {} - need {} more samples with outcomes",
            status_message(&contracts_summary.status),
            samples_needed(&contracts_summary.status)
        ));
    }

    if !learning_ready {
        messages.push(format!(
            "Learning: {} - need {} more training runs with measured improvement",
            status_message(&learning_summary.status),
            samples_needed(&learning_summary.status)
        ));
    }

    Ok(ReadinessReport {
        contracts_usable: contracts_ready,
        learning_usable: learning_ready,
        overall_usable: contracts_ready || learning_ready,
        messages,
        contracts_mi: contracts_summary.mutual_information,
        learning_mi: learning_summary.mutual_information,
    })
}

fn status_message(status: &CalibrationStatus) -> &'static str {
    match status {
        CalibrationStatus::Uncalibrated { .. } => "Uncalibrated",
        CalibrationStatus::WeakSignal { .. } => "Weak signal",
        CalibrationStatus::Calibrated { .. } => "Ready",
    }
}

fn samples_needed(status: &CalibrationStatus) -> usize {
    match status {
        CalibrationStatus::Uncalibrated { samples, samples_needed } => {
            samples_needed.saturating_sub(*samples)
        }
        CalibrationStatus::WeakSignal { samples, .. } => {
            // Suggest doubling samples to strengthen signal
            *samples
        }
        CalibrationStatus::Calibrated { .. } => 0,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadinessReport {
    pub contracts_usable: bool,
    pub learning_usable: bool,
    pub overall_usable: bool,
    pub messages: Vec<String>,
    pub contracts_mi: f64,
    pub learning_mi: f64,
}

// =============================================================================
// PERSISTENCE COMMANDS
// =============================================================================

use crate::calibrated_benchmark::PersistedBenchmarks;

/// Save all benchmarks to a file
#[tauri::command]
pub fn cal_save(
    path: String,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<(), String> {
    let contracts = state.contracts.lock().map_err(|e| e.to_string())?;
    let learning = state.learning.lock().map_err(|e| e.to_string())?;
    let domains = state.domains.lock().map_err(|e| e.to_string())?;

    let persisted = PersistedBenchmarks::from_state(&contracts, &learning, &domains);
    persisted.save_to_file(&path)
}

/// Load all benchmarks from a file
#[tauri::command]
pub fn cal_load(
    path: String,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<(), String> {
    let persisted = PersistedBenchmarks::load_from_file(&path)?;

    let mut contracts = state.contracts.lock().map_err(|e| e.to_string())?;
    let mut learning = state.learning.lock().map_err(|e| e.to_string())?;
    let mut domains = state.domains.lock().map_err(|e| e.to_string())?;

    *contracts = persisted.contracts;
    *learning = persisted.learning;
    *domains = persisted.domains;

    Ok(())
}

// =============================================================================
// BOOTSTRAP CONFIDENCE INTERVAL COMMANDS
// =============================================================================

use crate::calibrated_benchmark::ConfidenceInterval;

/// Get bootstrap confidence interval for contract Brier score
#[tauri::command]
pub fn cal_contract_brier_ci(
    n_bootstrap: usize,
    confidence: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<ConfidenceInterval>, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.inner().brier_confidence_interval(n_bootstrap, confidence))
}

/// Get bootstrap confidence interval for contract ECE
#[tauri::command]
pub fn cal_contract_ece_ci(
    n_bootstrap: usize,
    confidence: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<ConfidenceInterval>, String> {
    let bench = state.contracts.lock().map_err(|e| e.to_string())?;
    Ok(bench.inner().ece_confidence_interval(n_bootstrap, confidence))
}

/// Get bootstrap confidence interval for domain Brier score
#[tauri::command]
pub fn cal_domain_brier_ci(
    domain: String,
    n_bootstrap: usize,
    confidence: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<ConfidenceInterval>, String> {
    let domains = state.domains.lock().map_err(|e| e.to_string())?;
    let bench = domains.get(&domain)
        .ok_or_else(|| format!("Domain '{}' not found", domain))?;
    Ok(bench.brier_confidence_interval(n_bootstrap, confidence))
}

/// Get bootstrap confidence interval for domain ECE
#[tauri::command]
pub fn cal_domain_ece_ci(
    domain: String,
    n_bootstrap: usize,
    confidence: f64,
    state: State<'_, CalibratedBenchmarkState>,
) -> Result<Option<ConfidenceInterval>, String> {
    let domains = state.domains.lock().map_err(|e| e.to_string())?;
    let bench = domains.get(&domain)
        .ok_or_else(|| format!("Domain '{}' not found", domain))?;
    Ok(bench.ece_confidence_interval(n_bootstrap, confidence))
}

// =============================================================================
// MULTI-CLASS BENCHMARK COMMANDS
// =============================================================================

use crate::calibrated_benchmark::{MultiClassBenchmark, MultiClassPredictionResult, MultiClassSummary};

/// State extension for multi-class benchmarks
pub struct MultiClassBenchmarkState {
    pub benchmarks: Mutex<HashMap<String, MultiClassBenchmark>>,
}

impl MultiClassBenchmarkState {
    pub fn new() -> Self {
        Self {
            benchmarks: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for MultiClassBenchmarkState {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a multi-class benchmark
#[tauri::command]
pub fn cal_multiclass_create(
    domain: String,
    class_labels: Vec<String>,
    min_samples_per_class: usize,
    state: State<'_, MultiClassBenchmarkState>,
) -> Result<MultiClassSummary, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let min_samples = min_samples_per_class.max(3);
    let bench = MultiClassBenchmark::new(&domain, class_labels, min_samples);
    let summary = bench.summary();

    benchmarks.insert(domain, bench);
    Ok(summary)
}

/// Record a multi-class prediction and outcome
#[tauri::command]
pub fn cal_multiclass_record(
    domain: String,
    probabilities: Vec<f64>,
    outcome_class: usize,
    context: String,
    state: State<'_, MultiClassBenchmarkState>,
) -> Result<MultiClassSummary, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let bench = benchmarks.get_mut(&domain)
        .ok_or_else(|| format!("Multi-class domain '{}' not found", domain))?;

    bench.record(probabilities, outcome_class, &context);
    Ok(bench.summary())
}

/// Make a multi-class prediction
#[tauri::command]
pub fn cal_multiclass_predict(
    domain: String,
    probabilities: Vec<f64>,
    state: State<'_, MultiClassBenchmarkState>,
) -> Result<MultiClassPredictionResult, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let bench = benchmarks.get(&domain)
        .ok_or_else(|| format!("Multi-class domain '{}' not found", domain))?;

    Ok(bench.predict(probabilities))
}

/// Get multi-class benchmark status
#[tauri::command]
pub fn cal_multiclass_status(
    domain: String,
    state: State<'_, MultiClassBenchmarkState>,
) -> Result<MultiClassSummary, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let bench = benchmarks.get(&domain)
        .ok_or_else(|| format!("Multi-class domain '{}' not found", domain))?;

    Ok(bench.summary())
}

/// List all multi-class domains
#[tauri::command]
pub fn cal_multiclass_list(
    state: State<'_, MultiClassBenchmarkState>,
) -> Result<Vec<String>, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    Ok(benchmarks.keys().cloned().collect())
}

/// Get log loss for multi-class benchmark
#[tauri::command]
pub fn cal_multiclass_log_loss(
    domain: String,
    state: State<'_, MultiClassBenchmarkState>,
) -> Result<f64, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let bench = benchmarks.get(&domain)
        .ok_or_else(|| format!("Multi-class domain '{}' not found", domain))?;

    Ok(bench.log_loss())
}

/// Get per-class accuracy for multi-class benchmark
#[tauri::command]
pub fn cal_multiclass_accuracy(
    domain: String,
    state: State<'_, MultiClassBenchmarkState>,
) -> Result<Vec<(String, f64, usize)>, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let bench = benchmarks.get(&domain)
        .ok_or_else(|| format!("Multi-class domain '{}' not found", domain))?;

    Ok(bench.class_accuracy())
}
