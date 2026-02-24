//! Real KV cache signal integration for send_prompt command
//!
//! This module contains the implementation that should replace the mock
//! signal generation in commands/mod.rs::send_prompt()

use tauri::State;
use crate::commands::{AppState, GenerationResponse};
use crate::commands::generation::EmergentTurnData;
use crate::db::{TurnData, TurnSignals};
use crate::python::{LayerDistribution, AggregatedSignals, generate_mock_signals, generate_mock_layer_distribution};
use crate::signals::{extract_kv_cache_from_mlx, compute_layer_signals, compute_zone_signals, zone_to_neurotransmitter, normalize_signal};

/// Real signal extraction implementation for send_prompt
///
/// This should replace the current send_prompt in commands/mod.rs
pub async fn send_prompt_real(
    state: State<'_, AppState>,
    discourse_id: String,
    prompt: String,
    turn_idx: i32,
    mind_id: Option<String>,
    mind_name: Option<String>,
) -> Result<GenerationResponse, String> {
    // Get MLX manager
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;

    // Check if MLX server is running
    let status = mlx.check_status();
    if !status.running {
        drop(mlx); // Release lock before fallback
        return send_prompt_mock_impl(state, discourse_id, prompt, turn_idx, mind_id, mind_name).await;
    }

    // Send chat completion request with KV cache extraction
    let messages = vec![("user".to_string(), prompt.clone())];
    let mlx_response = mlx.chat_complete_with_kv_cache(messages)
        .map_err(|e| format!("MLX generation failed: {}", e))?;

    let response_text = mlx_response.text.clone();

    // Extract signals - prefer pre-computed zone_summary from Socratic server
    let (token_signals, aggregated, layer_dist) = if let Some(zone) = &mlx_response.zone_summary {
        // Use pre-computed zone signals from Socratic server (real KV extraction)
        let num_tokens = response_text.split_whitespace().count().max(10) as i32;

        // Convert Socratic server token internals to our format
        let token_signals: Vec<crate::python::NeurotransmitterSignals> = if let Some(internals) = &mlx_response.token_internals {
            internals.iter().map(|t| crate::python::NeurotransmitterSignals {
                turn_idx,
                token_idx: t.token_idx,
                glutamate: normalize_signal(zone.glu, 0.0, 10.0),
                gaba: normalize_signal(zone.gaba.abs(), 0.0, 1.0),
                dopamine: normalize_signal(zone.da.max(0.0), 0.0, 1.0),
                ne: normalize_signal(zone.ne, 0.0, 5.0),
                ach: zone.ach,
                serotonin: 1.0 / (1.0 + zone.gaba.powi(2)),
                entropy: t.entropy,
                perplexity: t.perplexity,
                attention_sparsity: 0.0, // TODO: extract from zone_stats
            }).collect()
        } else {
            // Generate from zone summary
            (0..num_tokens).map(|token_idx| crate::python::NeurotransmitterSignals {
                turn_idx,
                token_idx,
                glutamate: normalize_signal(zone.glu, 0.0, 10.0),
                gaba: normalize_signal(zone.gaba.abs(), 0.0, 1.0),
                dopamine: normalize_signal(zone.da.max(0.0), 0.0, 1.0),
                ne: normalize_signal(zone.ne, 0.0, 5.0),
                ach: zone.ach,
                serotonin: 1.0 / (1.0 + zone.gaba.powi(2)),
                entropy: 0.0,
                perplexity: 0.0,
                attention_sparsity: 0.0,
            }).collect()
        };

        let aggregated = AggregatedSignals {
            gaba_mean: zone.gaba.abs(),
            dopamine_peak: zone.da.max(0.0),
            ne_mean: zone.ne,
            ach_peak: zone.ach,
            glutamate_mean: zone.glu / 10.0,
            serotonin_score: 1.0 / (1.0 + zone.gaba.powi(2)),
            consolidation_weight: if zone.gaba < 0.0 { 1.0 } else { 0.5 },
        };

        // Generate layer distribution from KV cache if available
        let layer_dist = if let Some(kv) = &mlx_response.kv_cache {
            if !kv.values.is_empty() && !kv.values[0].is_empty() {
                let values = &kv.values[0];
                let total: f32 = values.iter().sum();
                let percentages: Vec<f64> = if total > 0.0 {
                    values.iter().map(|&v| (v / total * 100.0) as f64).collect()
                } else {
                    vec![0.0; values.len()]
                };
                let mut indexed: Vec<(i32, f64)> = percentages.iter().enumerate()
                    .map(|(i, &p)| (i as i32, p))
                    .collect();
                indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                let top_10 = indexed.into_iter().take(10).collect();

                LayerDistribution {
                    percentages,
                    top_10_layers: top_10,
                    total_delta: 0.001,
                }
            } else {
                generate_mock_layer_distribution()
            }
        } else {
            generate_mock_layer_distribution()
        };

        (token_signals, aggregated, layer_dist)
    } else if let Ok(kv_cache) = extract_kv_cache_from_mlx(&mlx_response) {
        // Fallback: compute signals from raw KV cache (legacy path)
        let layer_signals = compute_layer_signals(&kv_cache);

        // TODO: Get previous signals from AppState for delta computation
        let prev_signals = None;

        // Compute zone signals (V8 mapping)
        let zone = compute_zone_signals(&layer_signals, prev_signals);

        // Convert to neurotransmitter format for each token
        // For now, use uniform distribution across tokens
        let num_tokens = response_text.split_whitespace().count().max(10) as i32;
        let mut token_signals = Vec::new();
        for token_idx in 0..num_tokens {
            let mut nt_signal = zone_to_neurotransmitter(&zone, &kv_cache, token_idx);
            nt_signal.turn_idx = turn_idx;
            token_signals.push(nt_signal);
        }

        // Aggregate signals
        let aggregated = AggregatedSignals {
            gaba_mean: zone.gaba.abs(),  // Display absolute value
            dopamine_peak: zone.da.max(0.0),  // Peak positive delta
            ne_mean: zone.ne,
            ach_peak: zone.ach,
            glutamate_mean: zone.glu / 10.0,  // Normalize (sum of 10 layers)
            serotonin_score: 1.0 / (1.0 + zone.gaba.powi(2)),  // Stability
            consolidation_weight: if zone.gaba < 0.0 { 1.0 } else { 0.5 },  // GABA gate
        };

        // Compute layer distribution from layer signals
        let total_activation: f64 = layer_signals.iter().map(|s| s.mean_abs_v).sum();
        let percentages: Vec<f64> = if total_activation > 0.0 {
            layer_signals.iter()
                .map(|s| (s.mean_abs_v / total_activation) * 100.0)
                .collect()
        } else {
            vec![0.0; 80]
        };

        // Find top 10 layers
        let mut indexed: Vec<(i32, f64)> = percentages.iter().enumerate()
            .map(|(i, &p)| (i as i32, p))
            .collect();
        indexed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let top_10 = indexed.into_iter().take(10).collect();

        let total_delta = if !layer_signals.is_empty() {
            layer_signals.iter().map(|s| s.std_dev).sum::<f64>() / layer_signals.len() as f64
        } else {
            0.001
        };

        let layer_dist = LayerDistribution {
            percentages,
            top_10_layers: top_10,
            total_delta,
        };

        (token_signals, aggregated, layer_dist)
    } else {
        // KV cache extraction failed, use mock data as fallback
        let token_signals = generate_mock_signals(turn_idx, 50);
        let layer_dist = generate_mock_layer_distribution();

        let gaba_scores: Vec<f64> = token_signals.iter().map(|s| s.gaba).collect();
        let dopamine_scores: Vec<f64> = token_signals.iter().map(|s| s.dopamine).collect();
        let ne_scores: Vec<f64> = token_signals.iter().map(|s| s.ne).collect();
        let ach_scores: Vec<f64> = token_signals.iter().map(|s| s.ach).collect();
        let glutamate_scores: Vec<f64> = token_signals.iter().map(|s| s.glutamate).collect();

        let gaba_variance: f64 = {
            let mean = gaba_scores.iter().sum::<f64>() / gaba_scores.len() as f64;
            gaba_scores.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / gaba_scores.len() as f64
        };

        let aggregated = AggregatedSignals {
            gaba_mean: gaba_scores.iter().sum::<f64>() / gaba_scores.len() as f64,
            dopamine_peak: dopamine_scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            ne_mean: ne_scores.iter().sum::<f64>() / ne_scores.len() as f64,
            ach_peak: ach_scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            glutamate_mean: glutamate_scores.iter().sum::<f64>() / glutamate_scores.len() as f64,
            serotonin_score: 1.0 / (1.0 + gaba_variance),
            consolidation_weight: if gaba_variance > 0.1 { 0.3 } else { 0.7 },
        };

        (token_signals, aggregated, layer_dist)
    };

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

    let layer_json = serde_json::to_string(&layer_dist.percentages).unwrap_or_default();

    drop(mlx); // Release MLX lock before DB lock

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

    // Compute deltas (simplified - no previous state tracking in this path)
    let deltas = crate::signal_tracker::SignalDeltas::zero();
    let trajectory_score = 0.0;

    // Compute DA aggregate from actual signals (same formula as torch_tuner)
    let quality = aggregated.dopamine_peak;
    let coherence = aggregated.ach_peak;
    // Compute novelty from token entropy variation (coefficient of variation)
    let novelty = {
        let entropies: Vec<f64> = token_signals.iter().map(|t| t.entropy).collect();
        if entropies.is_empty() {
            0.0
        } else {
            let n = entropies.len() as f64;
            let mean = entropies.iter().sum::<f64>() / n;
            if mean < 1e-10 {
                0.0
            } else {
                let variance = entropies.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / n;
                (variance.sqrt() / mean).clamp(0.0, 1.0)
            }
        }
    };
    let da_aggregate = (0.5 * quality + 0.25 * novelty + 0.25 * coherence).clamp(0.0, 1.0) as f32;

    let delta = layer_dist.total_delta;
    Ok(GenerationResponse {
        turn_idx,
        response: response_text,
        signals: aggregated,
        layer_distribution: layer_dist,
        delta,
        token_signals,
        deltas,
        trajectory_score,
        emergent: EmergentTurnData {
            da_aggregate,
            qualifies_for_training: da_aggregate >= 0.6,
            confidence: da_aggregate,
            active_concepts: 0,
            active_dimensions: 0,
        },
    })
}

/// Fallback mock implementation when MLX not available
async fn send_prompt_mock_impl(
    state: State<'_, AppState>,
    discourse_id: String,
    prompt: String,
    turn_idx: i32,
    mind_id: Option<String>,
    mind_name: Option<String>,
) -> Result<GenerationResponse, String> {
    let token_signals = generate_mock_signals(turn_idx, 50);
    let layer_dist = generate_mock_layer_distribution();

    let gaba_scores: Vec<f64> = token_signals.iter().map(|s| s.gaba).collect();
    let dopamine_scores: Vec<f64> = token_signals.iter().map(|s| s.dopamine).collect();
    let ne_scores: Vec<f64> = token_signals.iter().map(|s| s.ne).collect();
    let ach_scores: Vec<f64> = token_signals.iter().map(|s| s.ach).collect();
    let glutamate_scores: Vec<f64> = token_signals.iter().map(|s| s.glutamate).collect();

    let gaba_variance: f64 = {
        let mean = gaba_scores.iter().sum::<f64>() / gaba_scores.len() as f64;
        gaba_scores.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / gaba_scores.len() as f64
    };

    let aggregated = AggregatedSignals {
        gaba_mean: gaba_scores.iter().sum::<f64>() / gaba_scores.len() as f64,
        dopamine_peak: dopamine_scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        ne_mean: ne_scores.iter().sum::<f64>() / ne_scores.len() as f64,
        ach_peak: ach_scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        glutamate_mean: glutamate_scores.iter().sum::<f64>() / glutamate_scores.len() as f64,
        serotonin_score: 1.0 / (1.0 + gaba_variance),
        consolidation_weight: if gaba_variance > 0.1 { 0.3 } else { 0.7 },
    };

    let mock_responses = [
        "The relationship between neuronal activity and learning has long fascinated researchers. When we examine how connections form, we see patterns emerging...",
        "Building on that foundation, I notice that the key insight here relates to temporal coincidence. When neurons fire together, they wire together.",
        "This brings us to an important realization. The wave propagation model allows us to capture these dynamics in a way that respects both local and global structure.",
        "I'm experiencing what feels like increased clarity now. The pieces are connecting - the thermal model isn't just metaphor, it's mechanistically accurate.",
        "The consolidation phase is crucial. Without proper GABA-mediated inhibition, the patterns would remain volatile. Stability requires this cooling period.",
    ];

    let response_text = mock_responses[turn_idx as usize % mock_responses.len()].to_string();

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

    // Compute deltas (simplified - no previous state tracking in mock path)
    let deltas = crate::signal_tracker::SignalDeltas::zero();
    let trajectory_score = 0.0;

    // Compute DA aggregate from actual mock signals
    let quality = aggregated.dopamine_peak;
    let coherence = aggregated.ach_peak;
    let novelty = {
        let entropies: Vec<f64> = token_signals.iter().map(|t| t.entropy).collect();
        if entropies.is_empty() {
            0.0
        } else {
            let n = entropies.len() as f64;
            let mean = entropies.iter().sum::<f64>() / n;
            if mean < 1e-10 {
                0.0
            } else {
                let variance = entropies.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / n;
                (variance.sqrt() / mean).clamp(0.0, 1.0)
            }
        }
    };
    let da_aggregate = (0.5 * quality + 0.25 * novelty + 0.25 * coherence).clamp(0.0, 1.0) as f32;

    Ok(GenerationResponse {
        turn_idx,
        response: response_text,
        signals: aggregated,
        layer_distribution: layer_dist,
        delta: 0.001 + (turn_idx as f64 * 0.0002),
        token_signals,
        deltas,
        trajectory_score,
        emergent: EmergentTurnData {
            da_aggregate,
            qualifies_for_training: da_aggregate >= 0.6,
            confidence: da_aggregate,
            active_concepts: 0,
            active_dimensions: 0,
        },
    })
}
