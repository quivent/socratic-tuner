//! Training Loop Commands
//!
//! Tauri commands for the closed-loop training system that connects
//! KV cache signals → emergent model → training data collection → LoRA training.

use crate::mlx::TrainingResult;
use crate::training_loop::{TrainingCandidate, TrainingLoopState, TrainingLoopStats};
use serde::{Deserialize, Serialize};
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
    request: LoraTrainRequest,
) -> Result<TrainingResult, String> {
    // Get training batch
    let training_request = {
        let mut loop_ = state.loop_.lock().map_err(|e| e.to_string())?;

        let batch = loop_.get_training_batch();
        if batch.is_empty() {
            return Err("No training candidates available. Run more discourse with high DA scores.".to_string());
        }

        loop_.to_training_request(&batch, &request.output_path, request.base_adapter)
    };

    // Execute training (async, outside lock)
    let result = crate::mlx::train_socratic(training_request).await?;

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
        let model = emergent_state.model.lock().map_err(|e| e.to_string())?;
        model.forward(&prompt)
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
        "values": steering.values,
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
