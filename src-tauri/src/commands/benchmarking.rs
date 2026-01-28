//! Tauri commands for the sophisticated benchmarking system

use crate::benchmarking::{
    BenchmarkComparison, BenchmarkError, BenchmarkWeights, Grade, SocraticBenchmark,
    UncertaintyTracking, calculate_percentiles, calculate_mean_std, detect_outliers,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

/// Benchmark storage state
pub struct BenchmarkState {
    /// All benchmarks indexed by ID
    pub benchmarks: Mutex<HashMap<String, SocraticBenchmark>>,
    /// Current active benchmark being built
    pub current: Mutex<Option<SocraticBenchmark>>,
    /// Baseline benchmark for comparison
    pub baseline_id: Mutex<Option<String>>,
}

impl BenchmarkState {
    pub fn new() -> Self {
        Self {
            benchmarks: Mutex::new(HashMap::new()),
            current: Mutex::new(None),
            baseline_id: Mutex::new(None),
        }
    }
}

impl Default for BenchmarkState {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// TAURI COMMANDS
// ============================================================================

/// Create a new benchmark for a model
#[tauri::command]
pub fn benchmark_create(
    model_id: String,
    state: State<BenchmarkState>,
) -> Result<String, String> {
    let benchmark = SocraticBenchmark::new(&model_id);
    let id = benchmark.id.clone();

    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    *current = Some(benchmark);

    Ok(id)
}

/// Update inference metrics for current benchmark
#[tauri::command]
pub fn benchmark_update_inference(
    tokens_per_second: f64,
    avg_latency_ms: f64,
    p50_latency_ms: f64,
    p95_latency_ms: f64,
    p99_latency_ms: f64,
    total_tokens: u64,
    total_requests: u64,
    error_rate: f64,
    state: State<BenchmarkState>,
) -> Result<(), String> {
    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    let benchmark = current.as_mut().ok_or("No active benchmark")?;

    benchmark.inference.tokens_per_second = tokens_per_second;
    benchmark.inference.avg_latency_ms = avg_latency_ms;
    benchmark.inference.p50_latency_ms = p50_latency_ms;
    benchmark.inference.p95_latency_ms = p95_latency_ms;
    benchmark.inference.p99_latency_ms = p99_latency_ms;
    benchmark.inference.total_tokens = total_tokens;
    benchmark.inference.total_requests = total_requests;
    benchmark.inference.error_rate = error_rate;

    Ok(())
}

/// Update learning metrics for current benchmark
#[tauri::command]
pub fn benchmark_update_learning(
    learning_rate: f64,
    loss_trend: f64,
    lora_magnitude: f64,
    gradient_norm: f64,
    convergence_score: f64,
    has_plateaued: bool,
    state: State<BenchmarkState>,
) -> Result<(), String> {
    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    let benchmark = current.as_mut().ok_or("No active benchmark")?;

    benchmark.learning.learning_rate = learning_rate;
    benchmark.learning.loss_trend = loss_trend;
    benchmark.learning.lora_magnitude = lora_magnitude;
    benchmark.learning.gradient_norm = gradient_norm;
    benchmark.learning.convergence_score = convergence_score;
    benchmark.learning.has_plateaued = has_plateaued;

    Ok(())
}

/// Update steering metrics for current benchmark
#[tauri::command]
pub fn benchmark_update_steering(
    prediction_accuracy: f64,
    divergence_from_baseline: f64,
    steering_stability: f64,
    intervention_count: u64,
    state: State<BenchmarkState>,
) -> Result<(), String> {
    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    let benchmark = current.as_mut().ok_or("No active benchmark")?;

    benchmark.steering.prediction_accuracy = prediction_accuracy;
    benchmark.steering.divergence_from_baseline = divergence_from_baseline;
    benchmark.steering.steering_stability = steering_stability;
    benchmark.steering.intervention_count = intervention_count;

    Ok(())
}

/// Update memory metrics for current benchmark
#[tauri::command]
pub fn benchmark_update_memory(
    current_bytes: u64,
    peak_bytes: u64,
    efficiency_ratio: f64,
    kv_cache_hit_rate: f64,
    eviction_count: u64,
    state: State<BenchmarkState>,
) -> Result<(), String> {
    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    let benchmark = current.as_mut().ok_or("No active benchmark")?;

    benchmark.memory.current_bytes = current_bytes;
    benchmark.memory.peak_bytes = peak_bytes;
    benchmark.memory.efficiency_ratio = efficiency_ratio;
    benchmark.memory.kv_cache_hit_rate = kv_cache_hit_rate;
    benchmark.memory.eviction_count = eviction_count;

    Ok(())
}

/// Set custom weights for scoring
#[tauri::command]
pub fn benchmark_set_weights(
    inference_speed: f64,
    latency: f64,
    memory_efficiency: f64,
    learning_rate: f64,
    steering_accuracy: f64,
    convergence: f64,
    state: State<BenchmarkState>,
) -> Result<(), String> {
    let weights = BenchmarkWeights {
        inference_speed,
        latency,
        memory_efficiency,
        learning_rate,
        steering_accuracy,
        convergence,
    };

    weights.validate().map_err(|e| e.to_string())?;

    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    let benchmark = current.as_mut().ok_or("No active benchmark")?;
    benchmark.weights = weights;

    Ok(())
}

/// Finalize and store the current benchmark
#[tauri::command]
pub fn benchmark_finalize(
    state: State<BenchmarkState>,
) -> Result<SocraticBenchmark, String> {
    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    let mut benchmark = current.take().ok_or("No active benchmark")?;

    // Assess data quality and add uncertainty factors
    benchmark.assess_data_quality();

    // Calculate final score
    benchmark.calculate_score().map_err(|e| e.to_string())?;

    // Store benchmark
    let id = benchmark.id.clone();
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    benchmarks.insert(id, benchmark.clone());

    Ok(benchmark)
}

/// Get a benchmark by ID
#[tauri::command]
pub fn benchmark_get(
    id: String,
    state: State<BenchmarkState>,
) -> Result<SocraticBenchmark, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    benchmarks.get(&id).cloned().ok_or_else(|| format!("Benchmark {} not found", id))
}

/// List all benchmarks
#[tauri::command]
pub fn benchmark_list(
    state: State<BenchmarkState>,
) -> Result<Vec<SocraticBenchmark>, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let mut list: Vec<_> = benchmarks.values().cloned().collect();
    list.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(list)
}

/// Set baseline benchmark for comparison
#[tauri::command]
pub fn benchmark_set_baseline(
    id: String,
    state: State<BenchmarkState>,
) -> Result<(), String> {
    // Verify benchmark exists
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    if !benchmarks.contains_key(&id) {
        return Err(format!("Benchmark {} not found", id));
    }
    drop(benchmarks);

    let mut baseline = state.baseline_id.lock().map_err(|e| e.to_string())?;
    *baseline = Some(id);

    Ok(())
}

/// Compare current or specified benchmark against baseline
#[tauri::command]
pub fn benchmark_compare(
    current_id: Option<String>,
    state: State<BenchmarkState>,
) -> Result<BenchmarkComparison, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let baseline_id = state.baseline_id.lock().map_err(|e| e.to_string())?;

    let baseline_id = baseline_id.as_ref().ok_or("No baseline set")?;
    let baseline = benchmarks.get(baseline_id).ok_or("Baseline benchmark not found")?;

    let current_id = current_id.ok_or("No current benchmark ID provided")?;
    let current = benchmarks.get(&current_id).ok_or("Current benchmark not found")?;

    Ok(BenchmarkComparison::compare(baseline, current))
}

/// Get benchmark statistics summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkStats {
    pub total_benchmarks: usize,
    pub average_score: f64,
    pub best_score: f64,
    pub worst_score: f64,
    pub grade_distribution: HashMap<String, usize>,
    pub score_trend: Vec<f64>,
}

#[tauri::command]
pub fn benchmark_stats(
    state: State<BenchmarkState>,
) -> Result<BenchmarkStats, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    if benchmarks.is_empty() {
        return Ok(BenchmarkStats {
            total_benchmarks: 0,
            average_score: 0.0,
            best_score: 0.0,
            worst_score: 0.0,
            grade_distribution: HashMap::new(),
            score_trend: Vec::new(),
        });
    }

    let scores: Vec<f64> = benchmarks.values().map(|b| b.weighted_score).collect();
    let (mean, _) = calculate_mean_std(&scores);

    let mut grade_dist: HashMap<String, usize> = HashMap::new();
    for b in benchmarks.values() {
        let grade_str = format!("{:?}", b.grade);
        *grade_dist.entry(grade_str).or_insert(0) += 1;
    }

    // Sort by timestamp for trend
    let mut sorted: Vec<_> = benchmarks.values().collect();
    sorted.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    let trend: Vec<f64> = sorted.iter().map(|b| b.weighted_score).collect();

    Ok(BenchmarkStats {
        total_benchmarks: benchmarks.len(),
        average_score: mean,
        best_score: scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        worst_score: scores.iter().cloned().fold(f64::INFINITY, f64::min),
        grade_distribution: grade_dist,
        score_trend: trend,
    })
}

/// Calculate percentiles from raw latency data
#[tauri::command]
pub fn benchmark_calculate_percentiles(
    values: Vec<f64>,
    percentiles: Vec<f64>,
) -> Result<HashMap<String, f64>, String> {
    Ok(calculate_percentiles(&values, &percentiles))
}

/// Detect outliers in data
#[tauri::command]
pub fn benchmark_detect_outliers(
    values: Vec<f64>,
) -> Result<crate::benchmarking::OutlierData, String> {
    Ok(detect_outliers(&values))
}

/// Delete a benchmark
#[tauri::command]
pub fn benchmark_delete(
    id: String,
    state: State<BenchmarkState>,
) -> Result<(), String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    benchmarks.remove(&id).ok_or_else(|| format!("Benchmark {} not found", id))?;

    // Clear baseline if it was the deleted benchmark
    let mut baseline = state.baseline_id.lock().map_err(|e| e.to_string())?;
    if baseline.as_ref() == Some(&id) {
        *baseline = None;
    }

    Ok(())
}

/// Clear all benchmarks
#[tauri::command]
pub fn benchmark_clear(
    state: State<BenchmarkState>,
) -> Result<(), String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    benchmarks.clear();

    let mut baseline = state.baseline_id.lock().map_err(|e| e.to_string())?;
    *baseline = None;

    let mut current = state.current.lock().map_err(|e| e.to_string())?;
    *current = None;

    Ok(())
}

/// Export benchmarks to JSON
#[tauri::command]
pub fn benchmark_export(
    state: State<BenchmarkState>,
) -> Result<String, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let list: Vec<_> = benchmarks.values().collect();
    serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
}

/// Import benchmarks from JSON
#[tauri::command]
pub fn benchmark_import(
    json: String,
    state: State<BenchmarkState>,
) -> Result<usize, String> {
    let imported: Vec<SocraticBenchmark> = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let count = imported.len();

    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    for b in imported {
        benchmarks.insert(b.id.clone(), b);
    }

    Ok(count)
}
