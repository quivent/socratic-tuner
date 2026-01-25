//! Generation commands - send_prompt and signal processing
//!
//! This module now integrates with the training loop to automatically:
//! 1. Extract DA signals from KV cache after generation
//! 2. Update the emergent identity model with extracted DA
//! 3. Collect high-DA turns as training candidates

use serde::Serialize;
use tauri::State;

use crate::db::{TurnData, TurnSignals};
use crate::generation::{ChatMessage, GenerationClient};
use crate::minds::load_mind_identity_optional;
use crate::python::{
    generate_mock_layer_distribution, AggregatedSignals, LayerDistribution,
    NeurotransmitterSignals,
};
use crate::training_loop::TrainingLoopState;
use crate::commands::emergent::EmergentState;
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
}

#[tauri::command]
pub async fn send_prompt(
    state: State<'_, AppState>,
    training_state: State<'_, TrainingLoopState>,
    emergent_state: State<'_, EmergentState>,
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

    // Generate with streaming
    let (response_text, gen_signals) = client.generate_stream(messages, turn_idx).await?;

    // Convert generation::NeurotransmitterSignals to python::NeurotransmitterSignals
    let token_signals: Vec<NeurotransmitterSignals> = gen_signals
        .iter()
        .map(|s| NeurotransmitterSignals {
            turn_idx: s.turn_idx,
            token_idx: s.token_idx,
            gaba: s.gaba,
            dopamine: s.dopamine,
            ne: s.ne,
            glutamate: s.glutamate,
            ach: s.ach,
            serotonin: s.serotonin,
            entropy: s.entropy,
            perplexity: s.perplexity,
            attention_sparsity: s.attention_sparsity,
        })
        .collect();

    // TODO: Get actual layer distribution from KV cache
    let layer_dist = generate_mock_layer_distribution();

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

    // === CLOSED LOOP INTEGRATION ===
    // Feed extracted signals to emergent model and collect training candidates
    let (da_signal, qualifies_for_training) = {
        let mut training_loop = training_state.loop_.lock().map_err(|e| e.to_string())?;
        let mut emergent_model = emergent_state.model.lock().map_err(|e| e.to_string())?;

        training_loop.process_turn(
            &mut emergent_model,
            &prompt,
            &response_text,
            &aggregated,
            None, // Steering will come from emergent model in future
            &discourse_id,
            turn_idx,
        )
    };

    // Log training qualification (will be visible in Tauri console)
    if qualifies_for_training {
        eprintln!(
            "[Training Loop] Turn {} qualifies for training (DA: {:.3})",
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
    })
}
