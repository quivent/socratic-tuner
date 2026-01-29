//! Training Loop Commands
//!
//! Tauri commands for the closed-loop training system that connects
//! KV cache signals → TensorModel → training data collection → LoRA training.
//!
//! The TensorModel provides:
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

/// Get training loop statistics
#[tauri::command]
pub fn training_loop_stats(
    state: State<TrainingLoopState>,
) -> Result<TrainingLoopStats, String> {
    let loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    Ok(loop_.stats())
}

/// Set DA threshold for training inclusion
#[tauri::command]
pub fn training_loop_set_threshold(
    state: State<TrainingLoopState>,
    threshold: f32,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_da_threshold(threshold);
    Ok(())
}

/// Set training batch size
#[tauri::command]
pub fn training_loop_set_batch_size(
    state: State<TrainingLoopState>,
    size: usize,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_batch_size(size);
    Ok(())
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
#[tauri::command]
pub async fn training_loop_train_lora(
    state: State<'_, TrainingLoopState>,
    benchmark_state: State<'_, CalibratedBenchmarkState>,
    request: LoraTrainRequest,
) -> Result<TrainingResult, String> {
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

        (loop_.to_training_request(&batch, &request.output_path, request.base_adapter), avg_da)
    };

    // Execute training (async, outside lock)
    let result = crate::mlx::train_socratic(training_request).await?;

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
        eprintln!(
            "[Calibrated Benchmark] Recorded learning: predicted={:.3} actual={:.3} (samples={}, usable={})",
            predicted_improvement, result.improvement, summary.total_samples, summary.is_usable
        );
    }

    eprintln!(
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
            "Need {} more high-DA turns (have {}, need {})",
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

    // Save steering to temp file
    let steering_path = "/tmp/emergent_steering.json";
    let steering_json = serde_json::json!({
        "values": steering.values.to_vec(),
        "confidence": steering.confidence,
    });
    std::fs::write(steering_path, serde_json::to_string_pretty(&steering_json).unwrap())
        .map_err(|e| format!("Failed to save steering: {}", e))?;

    // Apply to MLX server
    let scale = scale.unwrap_or(steering.confidence as f64);
    crate::mlx::apply_steering(steering_path, scale).await?;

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
    crate::mlx::remove_steering().await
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

// ============================================================================
// Projection Config Commands (Jeff Dean's safe training parameters)
// ============================================================================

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
    eprintln!("[Training Loop] Updated projection config: rank={}, lr={}, clip={}",
        loop_.projection_config().rank,
        loop_.projection_config().learning_rate,
        loop_.projection_config().clip_updates
    );
    Ok(())
}

/// Set individual projection parameters (convenience methods)
#[tauri::command]
pub fn training_loop_set_clip_updates(
    state: State<TrainingLoopState>,
    clip: f64,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_clip_updates(clip);
    eprintln!("[Training Loop] Clip updates set to: {}", clip);
    Ok(())
}

#[tauri::command]
pub fn training_loop_set_normalize(
    state: State<TrainingLoopState>,
    normalize: bool,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_normalize_updates(normalize);
    eprintln!("[Training Loop] Normalize updates: {}", normalize);
    Ok(())
}

#[tauri::command]
pub fn training_loop_set_learning_rate(
    state: State<TrainingLoopState>,
    learning_rate: f64,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_learning_rate(learning_rate);
    eprintln!("[Training Loop] Learning rate set to: {}", learning_rate);
    Ok(())
}

#[tauri::command]
pub fn training_loop_set_zone_scaling(
    state: State<TrainingLoopState>,
    use_zones: bool,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_use_zone_scaling(use_zones);
    eprintln!("[Training Loop] Zone scaling: {}", use_zones);
    Ok(())
}

#[tauri::command]
pub fn training_loop_set_lora_rank(
    state: State<TrainingLoopState>,
    rank: i32,
) -> Result<(), String> {
    let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;
    loop_.set_lora_rank(rank);
    eprintln!("[Training Loop] LoRA rank set to: {}", rank);
    Ok(())
}

// ============================================================================
// Training Metrics Commands (new for TensorModel integration)
// ============================================================================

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

/// Save the emergent TensorModel to disk
#[tauri::command]
pub fn training_loop_save_model(
    emergent_state: State<crate::commands::emergent::EmergentState>,
) -> Result<(), String> {
    let model = emergent_state.model.lock().map_err(|e| e.to_string())?;
    model.save(&emergent_state.model_path).map_err(|e| e.to_string())?;

    let stats = model.stats();
    info!(
        "[Training Loop] Saved TensorModel: {} concepts, {} dimensions, {} turns",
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
