//! Generation commands - send_prompt and signal processing
//!
//! This module integrates with the training loop for end-to-end training:
//! 1. Generate response from LLM
//! 2. Extract DA signals from KV cache signals
//! 3. Convert DA to f32 feedback (0.0-1.0)
//! 4. Call NeurotransmitterModel.process_turn() with feedback
//! 5. Collect steering vectors for LoRA generation
//! 6. Log turn to TurnLog for persistence/replay

use log::{info, debug};
use serde::Serialize;
use tauri::State;

use crate::db::{TurnData, TurnSignals};
use crate::generation::{ChatMessage, GenerationClient};
use crate::minds::load_mind_identity_optional;
use crate::python::{
    AggregatedSignals, LayerDistribution, NeurotransmitterSignals,
};
use crate::training_loop::TrainingLoopState;
use emergent_app::EmergentState;
use crate::commands::kv_cache::KVCacheState;
use super::AppState;

/// Response from a generation turn (sent to frontend)
#[derive(Debug, Clone, Serialize)]
pub struct GenerationResponse {
    pub turn_idx: i32,
    pub response: String,
    pub signals: AggregatedSignals,
    pub layer_distribution: LayerDistribution,
    pub delta: f64,
    pub token_signals: Vec<NeurotransmitterSignals>,
    pub deltas: crate::signal_tracker::SignalDeltas,
    pub trajectory_score: f64,
    /// Emergent model data (from NeurotransmitterModel)
    pub emergent: EmergentTurnData,
}

/// Emergent model data from a turn
#[derive(Debug, Clone, Serialize)]
pub struct EmergentTurnData {
    /// DA signal aggregate (0.0-1.0)
    pub da_aggregate: f32,
    /// Whether this turn qualifies for training
    pub qualifies_for_training: bool,
    /// NeurotransmitterModel steering confidence
    pub confidence: f32,
    /// Number of active concepts in steering computation
    pub active_concepts: usize,
    /// Number of active dimensions in steering computation
    pub active_dimensions: usize,
}

#[tauri::command]
pub async fn send_prompt(
    state: State<'_, AppState>,
    training_state: State<'_, TrainingLoopState>,
    emergent_state: State<'_, EmergentState>,
    kv_state: State<'_, KVCacheState>,
    discourse_id: String,
    prompt: String,
    turn_idx: i32,
    mind_id: Option<String>,
    mind_name: Option<String>,
) -> Result<GenerationResponse, String> {
    // Create generation client
    let client = GenerationClient::new();

    // Load mind identity if a mind is specified
    let mind_identity = load_mind_identity_optional(mind_id.as_deref())
        .map_err(|e| format!("Failed to load mind identity: {}", e))?;

    // Build chat messages with optional system prompt from mind identity
    let messages = if let Some(ref identity) = mind_identity {
        vec![
            ChatMessage {
                role: "system".to_string(),
                content: identity.clone(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: prompt.clone(),
            },
        ]
    } else {
        vec![ChatMessage {
            role: "user".to_string(),
            content: prompt.clone(),
        }]
    };

    // Use mind_id as session_id so the server preserves KV cache across turns
    let session_id = mind_id.clone();

    // Generate with streaming (session_id enables server-side KV cache persistence)
    let (response_text, token_signals, signals_real, per_layer_means) = client.generate_stream(messages, turn_idx, session_id).await?;

    // Register mind in KV cache pool so the UI can track it
    if let Some(ref mid) = mind_id {
        let name = mind_name.as_deref().unwrap_or(mid);
        if let Ok(mut manager) = kv_state.manager.lock() {
            manager.register_mind(mid, name);
        }
    }

    // Aggregate signals from real token signals
    let gaba_scores: Vec<f64> = token_signals.iter().map(|s| s.gaba).collect();
    let dopamine_scores: Vec<f64> = token_signals.iter().map(|s| s.dopamine).collect();
    let ne_scores: Vec<f64> = token_signals.iter().map(|s| s.ne).collect();
    let ach_scores: Vec<f64> = token_signals.iter().map(|s| s.ach).collect();
    let glutamate_scores: Vec<f64> = token_signals.iter().map(|s| s.glutamate).collect();

    let gaba_variance: f64 = if !gaba_scores.is_empty() {
        let mean = gaba_scores.iter().sum::<f64>() / gaba_scores.len() as f64;
        gaba_scores.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / gaba_scores.len() as f64
    } else {
        0.0
    };

    let aggregated = AggregatedSignals {
        gaba_mean: if !gaba_scores.is_empty() {
            gaba_scores.iter().sum::<f64>() / gaba_scores.len() as f64
        } else {
            0.0
        },
        dopamine_peak: dopamine_scores
            .iter()
            .cloned()
            .fold(f64::NEG_INFINITY, f64::max),
        ne_mean: if !ne_scores.is_empty() {
            ne_scores.iter().sum::<f64>() / ne_scores.len() as f64
        } else {
            0.0
        },
        ach_peak: ach_scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        glutamate_mean: if !glutamate_scores.is_empty() {
            glutamate_scores.iter().sum::<f64>() / glutamate_scores.len() as f64
        } else {
            0.0
        },
        serotonin_score: 1.0 / (1.0 + gaba_variance),
        consolidation_weight: 0.0,
    };

    // Use real per-layer data when available, fall back to zone aggregates
    let layer_dist = if let Some(ref means) = per_layer_means {
        layer_distribution_from_per_layer(means)
    } else {
        layer_distribution_from_signals(&aggregated)
    };

    // === CLOSED LOOP INTEGRATION ===
    // Feed extracted signals to NeurotransmitterModel and collect training candidates.
    // Skip training integration when signals are placeholders — fake signals produce
    // fake DA scores that would contaminate the training candidate pool.
    let (da_signal, steering, qualifies_for_training) = if signals_real {
        let mut training_loop = training_state.loop_.lock().map_err(|e| e.to_string())?;
        let mut emergent_model = emergent_state.model.lock().map_err(|e| e.to_string())?;
        let mut turn_log = emergent_state.turn_log.lock().map_err(|e| e.to_string())?;

        training_loop.process_turn(
            &mut *emergent_model as &mut dyn emergent_mind_api::FeedbackReceiver,
            &prompt,
            &response_text,
            &aggregated,
            &discourse_id,
            turn_idx,
            Some(&mut turn_log),
        )
    } else {
        log::warn!("[Training Loop] Skipping training integration — signals are placeholders (turn {})", turn_idx);
        (
            eigen_core::DaSignal::new(0.0, 0.0, 0.0),
            emergent_mind_api::FeedbackResult {
                values: vec![0.0f32; emergent_mind_api::STEERING_DIM],
                confidence: 0.0,
                active_concepts: 0,
                active_dimensions: 0,
            },
            false,
        )
    };

    // Persist latest candidate to SQLite (survives crashes)
    if signals_real {
        if let Ok(loop_) = training_state.loop_.lock() {
            if let Some(candidate) = loop_.last_candidate() {
                if let Err(e) = training_state.persist_candidate(candidate) {
                    log::warn!("[Training] Failed to persist candidate: {}", e);
                }
            }
        }
    }

    // Auto-apply steering to MLX server if confidence is meaningful
    if steering.confidence > 0.1 {
        // Feedback loop attenuation: scale = confidence * 0.9^n
        // Resets when discourse changes, prevents self-reinforcing amplification
        let attenuation = if let Ok(mut guard) = training_state.steering_attenuation.lock() {
            if guard.0 != discourse_id {
                *guard = (discourse_id.clone(), 0);
            }
            let count = guard.1;
            guard.1 += 1;
            0.9_f64.powi(count as i32)
        } else {
            1.0
        };

        let scale = steering.confidence as f64 * attenuation;
        let steering_path = format!("/tmp/emergent_steering_{}.json", std::process::id());
        let steering_json = serde_json::json!({
            "values": &steering.values,
            "confidence": steering.confidence,
        });
        match serde_json::to_string_pretty(&steering_json) {
            Ok(json_str) => match tokio::fs::write(&steering_path, json_str).await {
                Ok(_) => {
                    match crate::mlx::socratic_post_ok(
                        "/v1/steering/apply",
                        &serde_json::json!({ "vector_path": steering_path, "scale": scale }),
                        10,
                        "Auto-apply steering",
                    ).await {
                        Ok(_) => debug!(
                            "[Steering] Auto-applied: confidence={:.3} scale={:.3} (attenuation={:.3}) concepts={} dims={}",
                            steering.confidence, scale, attenuation, steering.active_concepts, steering.active_dimensions
                        ),
                        Err(e) => log::warn!("[Steering] Auto-apply failed (non-fatal): {}", e),
                    }
                }
                Err(e) => log::warn!("[Steering] Failed to write steering file: {}", e),
            },
            Err(e) => log::warn!("[Steering] Failed to serialize steering: {}", e),
        }
    }

    // Build emergent data for response
    let emergent_data = EmergentTurnData {
        da_aggregate: da_signal.aggregate(),
        qualifies_for_training,
        confidence: steering.confidence,
        active_concepts: steering.active_concepts,
        active_dimensions: steering.active_dimensions,
    };

    // Log training qualification
    if qualifies_for_training {
        info!(
            "[Training Loop] Turn {} qualifies for training (DA: {:.3}, confidence: {:.3})",
            turn_idx,
            da_signal.aggregate(),
            steering.confidence
        );
    } else {
        debug!(
            "[Training Loop] Turn {} below threshold (DA: {:.3})",
            turn_idx,
            da_signal.aggregate()
        );
    }

    // Save turn to database
    let signals = TurnSignals {
        turn_idx,
        gaba_mean: aggregated.gaba_mean,
        dopamine_peak: aggregated.dopamine_peak,
        ne_mean: aggregated.ne_mean,
        ach_peak: aggregated.ach_peak,
        glutamate_mean: aggregated.glutamate_mean,
        serotonin_score: aggregated.serotonin_score,
        consolidation_weight: aggregated.consolidation_weight,
    };

    // Compute deltas from previous turn
    let deltas = {
        let tracker = state.signal_tracker.lock().map_err(|e| e.to_string())?;
        tracker.compute_deltas(&discourse_id, &aggregated)
    };

    let trajectory_score = deltas.trajectory_score();

    // Store signals for next turn delta computation
    {
        let tracker = state.signal_tracker.lock().map_err(|e| e.to_string())?;
        tracker.store_signals(&discourse_id, aggregated.clone());
    }

    let layer_json = serde_json::to_string(&layer_dist.percentages).unwrap_or_default();

    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let turn_data = TurnData {
            discourse_id: &discourse_id,
            turn_idx,
            user_prompt: &prompt,
            model_response: &response_text,
            signals: &signals,
            layer_distribution: &layer_json,
            delta: layer_dist.total_delta,
            mind_id: mind_id.as_deref(),
            mind_name: mind_name.as_deref(),
        };
        db.add_turn(&turn_data).map_err(|e| e.to_string())?;
    }

    Ok(GenerationResponse {
        turn_idx,
        response: response_text,
        signals: aggregated,
        delta: layer_dist.total_delta,
        layer_distribution: layer_dist,
        token_signals,
        deltas,
        trajectory_score,
        emergent: emergent_data,
    })
}

/// Build layer distribution from real per-layer KV cache measurements.
/// Each layer gets its actual measured value — no zone flattening.
fn layer_distribution_from_per_layer(means: &[f64]) -> LayerDistribution {
    let num_layers = means.len().min(80);
    let mut percentages = vec![0.0; 80];

    // Copy real per-layer values
    for (i, &val) in means.iter().take(80).enumerate() {
        percentages[i] = val;
    }

    // Normalize to 100%
    let total: f64 = percentages.iter().sum();
    if total > 0.0 {
        for p in &mut percentages {
            *p = *p / total * 100.0;
        }
    }

    let mut indexed: Vec<(i32, f64)> = percentages
        .iter()
        .enumerate()
        .map(|(i, &p)| (i as i32, p))
        .collect();
    indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let top_10 = indexed.into_iter().take(10).collect();

    let total_delta = means.iter().take(num_layers).sum::<f64>().abs() * 0.001;

    LayerDistribution {
        percentages,
        top_10_layers: top_10,
        total_delta,
    }
}

/// Derive per-layer activity distribution from aggregated neurotransmitter signals.
/// Fallback: maps zone values to their corresponding layer ranges (80 layers for 70B model).
fn layer_distribution_from_signals(signals: &AggregatedSignals) -> LayerDistribution {
    let mut percentages = vec![0.0; 80];

    // Zone → layer range mapping (V8 zones)
    let zones: [(std::ops::Range<usize>, f64); 5] = [
        (0..10, signals.glutamate_mean.abs()),
        (10..20, signals.gaba_mean.abs()),
        (20..50, signals.glutamate_mean.abs().max(signals.ach_peak.abs()) * 0.5),
        (50..70, signals.ne_mean.abs()),
        (70..80, signals.dopamine_peak.abs()),
    ];

    for (range, value) in &zones {
        for i in range.clone() {
            percentages[i] = *value;
        }
    }

    // Normalize to 100%
    let total: f64 = percentages.iter().sum();
    if total > 0.0 {
        for p in &mut percentages {
            *p = *p / total * 100.0;
        }
    }

    let mut indexed: Vec<(i32, f64)> = percentages
        .iter()
        .enumerate()
        .map(|(i, &p)| (i as i32, p))
        .collect();
    indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let top_10 = indexed.into_iter().take(10).collect();

    LayerDistribution {
        percentages,
        top_10_layers: top_10,
        total_delta: signals.dopamine_peak.abs() * 0.001,
    }
}
