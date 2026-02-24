//! Training Loop Commands
//!
//! Tauri commands for the closed-loop training system that connects
//! KV cache signals → NeurotransmitterModel → training data collection → LoRA training.
//!
//! The NeurotransmitterModel provides:
//! - Fixed-size tensor architecture for GPU-friendly operations
//! - Concepts and dimensions that emerge from feedback
//! - Steering vectors for LoRA generation

use crate::mlx::{TrainingResult, ProjectionConfig};
use crate::training_loop::{TrainingCandidate, TrainingLoopState, TrainingLoopStats, TrainingMetrics};
use super::calibrated_benchmark::CalibratedBenchmarkState;
use log::info;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

/// Generate a Tauri command that locks TrainingLoopState, calls a setter, and logs.
macro_rules! training_loop_setter {
    ($fn_name:ident, $param:ident: $ty:ty, $method:ident, $label:expr) => {
        #[tauri::command]
        pub fn $fn_name(state: State<TrainingLoopState>, $param: $ty) -> Result<(), String> {
            let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
            loop_.$method($param);
            info!("[Training Loop] {}: {}", $label, $param);
            Ok(())
        }
    };
}

training_loop_setter!(training_loop_set_threshold, threshold: f32, set_da_threshold, "DA threshold");
training_loop_setter!(training_loop_set_batch_size, size: usize, set_batch_size, "Batch size");

/// Get training loop statistics
#[tauri::command]
pub fn training_loop_stats(
    state: State<TrainingLoopState>,
) -> Result<TrainingLoopStats, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.stats())
}

/// Check if training batch is ready
#[tauri::command]
pub fn training_loop_has_batch(
    state: State<TrainingLoopState>,
) -> Result<bool, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.has_training_batch())
}

/// Get next training batch
#[tauri::command]
pub fn training_loop_get_batch(
    state: State<TrainingLoopState>,
) -> Result<Vec<TrainingCandidate>, String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.get_training_batch())
}

/// Export all training candidates
#[tauri::command]
pub fn training_loop_export(
    state: State<TrainingLoopState>,
) -> Result<Vec<TrainingCandidate>, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.export_candidates())
}

/// Clear all training candidates
#[tauri::command]
pub fn training_loop_clear(
    state: State<TrainingLoopState>,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.clear();
    Ok(())
}

/// LoRA training request
#[derive(Debug, Deserialize)]
pub struct LoraTrainRequest {
    pub output_path: String,
    pub base_adapter: Option<String>,
}

/// Execute LoRA training on collected high-DA candidates
/// Automatically applies variance-weighted frontier-zone boosting when
/// specialty variance data is available in the database.
#[tauri::command]
pub async fn training_loop_train_lora(
    state: State<'_, TrainingLoopState>,
    app_state: State<'_, super::AppState>,
    benchmark_state: State<'_, CalibratedBenchmarkState>,
    request: LoraTrainRequest,
) -> Result<TrainingResult, String> {
    // Query variance data from DB for frontier-zone weighting
    let (specialty_weights, mind_specialties) = {
        let db = app_state.db.lock().map_err(|e| e.to_string())?;

        let variances: Vec<(String, f64)> = db.get_specialty_variances()
            .unwrap_or_default()
            .iter()
            .map(|sv| (sv.specialty_id.clone(), sv.variance))
            .collect();

        let mind_specs = db.get_mind_primary_specialties().unwrap_or_default();

        if !variances.is_empty() {
            let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
            let weights = loop_.compute_specialty_weights(&variances);
            info!(
                "[Training] Applying variance-weighted training: {} specialties, factor={}",
                weights.len(),
                loop_.variance_factor()
            );
            (Some(weights), Some(mind_specs))
        } else {
            info!("[Training] No variance data available — using uniform weights");
            (None, None)
        }
    };

    // Get training batch and calculate predicted improvement (avg DA)
    let (training_request, predicted_improvement) = {
        let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;

        let batch = loop_.get_training_batch();
        if batch.is_empty() {
            return Err("No training candidates available. Run more discourse with high DA scores.".to_string());
        }

        // Calculate average DA aggregate as predicted improvement
        let avg_da = if batch.is_empty() {
            0.0
        } else {
            batch.iter().map(|c| c.da_signal.aggregate as f64).sum::<f64>() / batch.len() as f64
        };

        let request = loop_.to_training_request_weighted(
            &batch,
            &request.output_path,
            request.base_adapter,
            specialty_weights.as_ref(),
            mind_specialties.as_ref(),
        );

        (request, avg_da)
    };

    // Get the server URL for routing (use the default Socratic server for training_loop)
    // Note: training_loop doesn't have access to TorchTunerState, so we use the default.
    // If the user has configured a different server via TorchTuner, those commands use session.server_url.
    let default_server_url = format!("http://{}:{}", crate::mlx::MLX_SERVER_HOST, crate::mlx::SOCRATIC_SERVER_PORT);

    // Execute training (async, outside lock)
    let result: crate::mlx::TrainingResult = crate::mlx::server_post(&default_server_url, "/v1/train/socratic", &training_request, 300, "Training request").await?;

    // Auto-load the trained adapter for next-turn inference (fire-and-forget)
    if result.success {
        let adapter_path = result.adapter_path.clone();
        let adapter_tracker = {
            let mlx = app_state.mlx.lock().map_err(|e| e.to_string())?;
            mlx.current_adapter_arc()
        };
        let load_url = default_server_url.clone();
        tokio::spawn(async move {
            match crate::mlx::server_post::<_, serde_json::Value>(
                &load_url,
                "/v1/adapters/load",
                &serde_json::json!({ "adapter_path": &adapter_path }),
                30,
                "Auto-load adapter",
            ).await {
                Ok(_) => {
                    info!("[Training] Auto-loaded adapter: {}", adapter_path);
                    if let Ok(mut guard) = adapter_tracker.lock() {
                        *guard = Some(adapter_path);
                    }
                }
                Err(e) => log::warn!("[Training] Auto-load adapter failed (non-fatal): {}", e),
            }
        });
    }

    // Record to calibrated learning benchmark
    // DA signal (0-1) → predicted improvement
    // Perplexity improvement → actual improvement
    {
        let mut learning = benchmark_state.learning.lock().map_err(|e| e.to_string())?;

        // Context includes adapter path and turns used
        let context = format!(
            "adapter={} turns={} before_ppl={:.2} after_ppl={:.2}",
            result.adapter_path,
            result.turns_used,
            result.before_perplexity,
            result.after_perplexity
        );

        // Record: predicted DA aggregate vs actual perplexity improvement
        // Both normalized to [-1, 1] where positive = improvement
        learning.record(predicted_improvement, result.improvement, &context);

        let summary = learning.summary();
        info!(
            "[Calibrated Benchmark] Recorded learning: predicted={:.3} actual={:.3} (samples={}, usable={})",
            predicted_improvement, result.improvement, summary.total_samples, summary.is_usable
        );
    }

    info!(
        "[Training Loop] LoRA training complete: {} turns, improvement: {:.2}%",
        result.turns_used,
        result.improvement * 100.0
    );

    Ok(result)
}

/// Get training readiness status
#[derive(Debug, Serialize)]
pub struct TrainingReadiness {
    pub ready: bool,
    pub candidates_available: usize,
    pub batch_size: usize,
    pub da_threshold: f32,
    pub message: String,
}

#[tauri::command]
pub fn training_loop_readiness(
    state: State<TrainingLoopState>,
) -> Result<TrainingReadiness, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    let stats = loop_.stats();

    let ready = stats.candidates_pending >= stats.batch_size as u64;
    let message = if ready {
        format!(
            "Ready to train: {} candidates available (batch size: {})",
            stats.candidates_pending, stats.batch_size
        )
    } else {
        format!(
            "Need {} more turns (have {}, need {})",
            stats.batch_size as u64 - stats.candidates_pending,
            stats.candidates_pending,
            stats.batch_size
        )
    };

    Ok(TrainingReadiness {
        ready,
        candidates_available: stats.candidates_pending as usize,
        batch_size: stats.batch_size,
        da_threshold: stats.da_threshold,
        message,
    })
}

/// Apply emergent model steering to the MLX server
/// This makes the model behave according to learned patterns
#[tauri::command]
pub async fn training_loop_apply_steering(
    emergent_state: State<'_, crate::commands::emergent::EmergentState>,
    prompt: String,
    scale: Option<f64>,
) -> Result<SteeringApplyResult, String> {
    // Get steering from emergent model
    let steering = {
        let mut model = emergent_state.model.lock().map_err(|e| e.to_string())?;
        let token_indices = model.tokenize(&prompt);
        model.forward(&token_indices)
    };

    // Check if we have meaningful steering
    if steering.confidence < 0.1 {
        return Ok(SteeringApplyResult {
            applied: false,
            confidence: steering.confidence,
            active_concepts: steering.active_concepts.len(),
            active_dimensions: steering.active_dimensions.len(),
            message: "Steering confidence too low - model needs more training".to_string(),
        });
    }

    // Save steering to temp file (PID-scoped to avoid races with auto-apply)
    let steering_path = format!("/tmp/emergent_steering_{}.json", std::process::id());
    let steering_json = serde_json::json!({
        "values": steering.values.to_vec(),
        "confidence": steering.confidence,
    });
    std::fs::write(&steering_path, serde_json::to_string_pretty(&steering_json).unwrap())
        .map_err(|e| format!("Failed to save steering: {}", e))?;

    // Apply to MLX server
    let scale = scale.unwrap_or(steering.confidence as f64);
    crate::mlx::socratic_post_ok(
        "/v1/steering/apply",
        &serde_json::json!({ "vector_path": steering_path, "scale": scale }),
        10,
        "Apply steering",
    ).await?;

    Ok(SteeringApplyResult {
        applied: true,
        confidence: steering.confidence,
        active_concepts: steering.active_concepts.len(),
        active_dimensions: steering.active_dimensions.len(),
        message: format!(
            "Applied steering with {} concepts, {} dimensions (scale: {:.2})",
            steering.active_concepts.len(),
            steering.active_dimensions.len(),
            scale
        ),
    })
}

#[derive(Debug, Serialize)]
pub struct SteeringApplyResult {
    pub applied: bool,
    pub confidence: f32,
    pub active_concepts: usize,
    pub active_dimensions: usize,
    pub message: String,
}

/// Remove steering from MLX server
#[tauri::command]
pub async fn training_loop_remove_steering() -> Result<(), String> {
    crate::mlx::socratic_post_ok("/v1/steering/remove", &serde_json::json!({}), 10, "Remove steering").await
}

/// Get complete closed-loop status
#[derive(Debug, Serialize)]
pub struct ClosedLoopStatus {
    pub training_stats: crate::training_loop::TrainingLoopStats,
    pub ready_for_training: bool,
    pub emergent_concepts: usize,
    pub emergent_dimensions: usize,
    pub loop_complete: bool,
}

#[tauri::command]
pub fn training_loop_status(
    state: State<TrainingLoopState>,
    emergent_state: State<crate::commands::emergent::EmergentState>,
) -> Result<ClosedLoopStatus, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    let model = emergent_state.model.lock().map_err(|e| e.to_string())?;

    let stats = loop_.stats();
    let model_stats = model.stats();

    // Loop is complete when we have:
    // - Trained turns (signals → emergent model)
    // - Emerged concepts and dimensions
    // - Pending training candidates
    let loop_complete = stats.turns_processed > 0
        && model_stats.concept_count > 0
        && model_stats.dimension_count > 0;

    Ok(ClosedLoopStatus {
        training_stats: stats.clone(),
        ready_for_training: stats.candidates_pending >= stats.batch_size as u64,
        emergent_concepts: model_stats.concept_count,
        emergent_dimensions: model_stats.dimension_count,
        loop_complete,
    })
}

// Projection Config Commands (Jeff Dean's safe training parameters)

/// Get current projection configuration
#[tauri::command]
pub fn training_loop_get_projection_config(
    state: State<TrainingLoopState>,
) -> Result<Value, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.get_projection_config_json())
}

/// Set projection configuration from JSON
#[tauri::command]
pub fn training_loop_set_projection_config(
    state: State<TrainingLoopState>,
    config: ProjectionConfig,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_projection_config(config);
    info!("[Training Loop] Updated projection config: rank={}, lr={}, clip={}",
        loop_.projection_config().rank,
        loop_.projection_config().learning_rate,
        loop_.projection_config().clip_updates
    );
    Ok(())
}

training_loop_setter!(training_loop_set_clip_updates, clip: f64, set_clip_updates, "Clip updates");
training_loop_setter!(training_loop_set_normalize, normalize: bool, set_normalize_updates, "Normalize updates");
training_loop_setter!(training_loop_set_learning_rate, learning_rate: f64, set_learning_rate, "Learning rate");
training_loop_setter!(training_loop_set_zone_scaling, use_zones: bool, set_use_zone_scaling, "Zone scaling");
training_loop_setter!(training_loop_set_lora_rank, rank: i32, set_lora_rank, "LoRA rank");
training_loop_setter!(training_loop_set_variance_factor, factor: f64, set_variance_factor, "Variance factor");

// Training Metrics Commands (new for NeurotransmitterModel integration)

/// Get comprehensive training metrics
#[tauri::command]
pub fn training_loop_metrics(
    state: State<TrainingLoopState>,
    emergent_state: State<crate::commands::emergent::EmergentState>,
) -> Result<TrainingMetrics, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    let model = emergent_state.model.lock().map_err(|e| e.to_string())?;

    Ok(loop_.compute_metrics(&model))
}

/// Save the emergent NeurotransmitterModel to disk
#[tauri::command]
pub fn training_loop_save_model(
    emergent_state: State<crate::commands::emergent::EmergentState>,
) -> Result<(), String> {
    let model = emergent_state.model.lock().map_err(|e| e.to_string())?;
    model.save(&emergent_state.model_path).map_err(|e| e.to_string())?;

    let stats = model.stats();
    info!(
        "[Training Loop] Saved NeurotransmitterModel: {} concepts, {} dimensions, {} turns",
        stats.concept_count, stats.dimension_count, stats.turn_count
    );
    Ok(())
}

/// Start a new training session
#[tauri::command]
pub fn training_loop_new_session(
    state: State<TrainingLoopState>,
) -> Result<String, String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    let session_id = loop_.new_session();
    info!("[Training Loop] Started new session: {}", session_id);
    Ok(session_id)
}

/// Get current session ID
#[tauri::command]
pub fn training_loop_session_id(
    state: State<TrainingLoopState>,
) -> Result<String, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.session_id().to_string())
}

/// Get steering vector for a prompt (without updating the model)
/// This can be used to preview what steering would be applied
#[tauri::command]
pub fn training_loop_get_steering(
    emergent_state: State<crate::commands::emergent::EmergentState>,
    prompt: String,
) -> Result<SteeringPreview, String> {
    let mut model = emergent_state.model.lock().map_err(|e| e.to_string())?;

    let token_indices = model.tokenize(&prompt);
    let steering = model.forward(&token_indices);

    Ok(SteeringPreview {
        values: steering.values.to_vec(),
        confidence: steering.confidence,
        active_concepts: steering.active_concepts.len(),
        active_dimensions: steering.active_dimensions.len(),
        norm: steering.values.iter().map(|x| x * x).sum::<f32>().sqrt(),
    })
}

/// Preview of steering vector (without applying)
#[derive(Debug, Serialize)]
pub struct SteeringPreview {
    pub values: Vec<f32>,
    pub confidence: f32,
    pub active_concepts: usize,
    pub active_dimensions: usize,
    pub norm: f32,
}

// Variance-Weighted Training Commands (frontier-zone attention)

/// Get current training weights per specialty, incorporating variance-based
/// frontier-zone boosting. Returns (specialty_id, weight) pairs sorted by
/// weight descending. High-variance specialties (where minds disagree) get
/// higher training weights.
///
/// Formula: weight(specialty) = 1.0 * (1.0 + variance_factor * variance)
#[tauri::command]
pub fn get_training_weights(
    state: State<TrainingLoopState>,
    app_state: State<super::AppState>,
) -> Result<Vec<(String, f64)>, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    let db = app_state.db.lock().map_err(|e| e.to_string())?;

    // Query specialty variances from the DB
    let specialty_variances_result = db.get_specialty_variances();
    let variances: Vec<(String, f64)> = match specialty_variances_result {
        Ok(sv) => sv.iter().map(|s| (s.specialty_id.clone(), s.variance)).collect(),
        Err(e) => {
            info!("[Training] No specialty variances available: {}", e);
            Vec::new()
        }
    };

    if variances.is_empty() {
        return Ok(Vec::new()); // No variance data — UI shows "uniform weights"
    }

    Ok(loop_.get_training_weights_from_variances(&variances))
}

/// Get the current variance factor
#[tauri::command]
pub fn training_loop_get_variance_factor(
    state: State<TrainingLoopState>,
) -> Result<f64, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.variance_factor())
}
