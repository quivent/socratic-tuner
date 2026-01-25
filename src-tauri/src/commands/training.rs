//! Training and consolidation commands

use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::State;

use crate::db::{AdapterParams, TurnSignals};
use super::AppState;

#[derive(Debug, Clone, Serialize, serde::Deserialize, Default)]
pub struct NeurotransmitterWeights {
    pub dopamine: f64,
    pub gaba: f64,
    pub ne: f64,
    pub ach: f64,
    pub serotonin: f64,
    pub glutamate: f64,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct TrainingConfig {
    pub nt_weights: NeurotransmitterWeights,
    pub consolidation_mode: String,
    pub consolidation_threshold: f64,
    pub gaba_gate_enabled: bool,
    pub learning_phase: String,
    pub auto_phase_transition: bool,
    pub learning_rate: f64,
    pub batch_size: usize,
    pub max_iters: usize,
    pub lora_rank: usize,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            nt_weights: NeurotransmitterWeights {
                dopamine: 1.0,
                gaba: 0.8,
                ne: 0.6,
                ach: 0.5,
                serotonin: 0.4,
                glutamate: 0.3,
            },
            consolidation_mode: "da_weighted".to_string(),
            consolidation_threshold: 0.5,
            gaba_gate_enabled: true,
            learning_phase: "encoding".to_string(),
            auto_phase_transition: true,
            learning_rate: 1e-5,
            batch_size: 4,
            max_iters: 100,
            lora_rank: 8,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConsolidationProgress {
    pub phase: String,
    pub progress: u8,
    pub message: String,
    pub turns_processed: usize,
    pub turns_included: usize,
    pub current_loss: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConsolidationResult {
    pub success: bool,
    pub adapter_id: String,
    pub adapter_path: String,
    pub turns_used: usize,
    pub before_perplexity: f64,
    pub after_perplexity: f64,
    pub improvement: f64,
    pub parent_adapter: Option<String>,
    pub training_time_ms: u64,
}

lazy_static::lazy_static! {
    static ref TRAINING_CONFIG: Mutex<TrainingConfig> = Mutex::new(TrainingConfig::default());
    static ref CONSOLIDATION_RUNNING: AtomicBool = AtomicBool::new(false);
}

#[tauri::command]
pub fn get_training_config() -> Result<TrainingConfig, String> {
    Ok(TRAINING_CONFIG.lock().map_err(|e| e.to_string())?.clone())
}

#[tauri::command]
pub fn set_training_config(config: TrainingConfig) -> Result<(), String> {
    *TRAINING_CONFIG.lock().map_err(|e| e.to_string())? = config;
    Ok(())
}

#[tauri::command]
pub fn set_nt_weights(weights: NeurotransmitterWeights) -> Result<(), String> {
    let mut config = TRAINING_CONFIG.lock().map_err(|e| e.to_string())?;
    config.nt_weights = weights;
    Ok(())
}

#[tauri::command]
pub fn set_consolidation_mode(mode: String, threshold: f64, gaba_gate: bool) -> Result<(), String> {
    let valid_modes = [
        "da_weighted",
        "uniform",
        "gaba_gated",
        "zone_specific",
        "three_phase",
    ];
    if !valid_modes.contains(&mode.as_str()) {
        return Err(format!("Invalid consolidation mode: {}", mode));
    }

    let mut config = TRAINING_CONFIG.lock().map_err(|e| e.to_string())?;
    config.consolidation_mode = mode;
    config.consolidation_threshold = threshold;
    config.gaba_gate_enabled = gaba_gate;
    Ok(())
}

#[tauri::command]
pub fn set_learning_phase(phase: String, auto_transition: bool) -> Result<(), String> {
    let valid_phases = ["encoding", "evaluation", "consolidation"];
    if !valid_phases.contains(&phase.as_str()) {
        return Err(format!("Invalid learning phase: {}", phase));
    }

    let mut config = TRAINING_CONFIG.lock().map_err(|e| e.to_string())?;
    config.learning_phase = phase;
    config.auto_phase_transition = auto_transition;
    Ok(())
}

#[derive(Debug, Clone)]
struct WeightedTurn {
    prompt: String,
    response: String,
    signals: TurnSignals,
    weight: f64,
}

fn compute_weight_from_signals(signals: &TurnSignals, config: &TrainingConfig) -> f64 {
    match config.consolidation_mode.as_str() {
        "da_weighted" => signals.dopamine_peak * config.nt_weights.dopamine,
        "gaba_gated" => (1.0 - signals.gaba_mean) * config.nt_weights.gaba,
        "zone_specific" | "three_phase" => {
            signals.dopamine_peak * config.nt_weights.dopamine
                + signals.ne_mean * config.nt_weights.ne
                + signals.ach_peak * config.nt_weights.ach
                + signals.glutamate_mean * config.nt_weights.glutamate
                - signals.gaba_mean * config.nt_weights.gaba * 0.5
        }
        _ => 1.0,
    }
}

#[tauri::command]
pub async fn trigger_consolidation(
    state: State<'_, AppState>,
    discourse_id: String,
    adapter_name: String,
    parent_adapter_id: Option<String>,
) -> Result<ConsolidationResult, String> {
    if CONSOLIDATION_RUNNING.swap(true, Ordering::SeqCst) {
        return Err("Consolidation already in progress".to_string());
    }

    let start_time = std::time::Instant::now();
    let config = TRAINING_CONFIG.lock().map_err(|e| e.to_string())?.clone();

    let turns = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_turns(&discourse_id).map_err(|e| e.to_string())?
    };

    if turns.is_empty() {
        CONSOLIDATION_RUNNING.store(false, Ordering::SeqCst);
        return Err("No turns to consolidate".to_string());
    }

    let filtered_turns: Vec<_> = turns
        .iter()
        .filter(|turn| {
            match config.consolidation_mode.as_str() {
                "da_weighted" => turn.signals.dopamine_peak >= config.consolidation_threshold,
                "gaba_gated" => {
                    if config.gaba_gate_enabled {
                        turn.signals.gaba_mean < config.consolidation_threshold
                    } else {
                        true
                    }
                }
                "zone_specific" => {
                    let signal_strength = turn.signals.dopamine_peak * config.nt_weights.dopamine
                        + turn.signals.ne_mean * config.nt_weights.ne
                        + turn.signals.ach_peak * config.nt_weights.ach;
                    signal_strength > config.consolidation_threshold
                }
                "three_phase" => {
                    match config.learning_phase.as_str() {
                        "encoding" => turn.signals.glutamate_mean > 0.3,
                        "evaluation" => turn.signals.dopamine_peak > 0.5,
                        "consolidation" => {
                            turn.signals.gaba_mean < 0.5 && turn.signals.serotonin_score > 0.4
                        }
                        _ => true,
                    }
                }
                _ => true,
            }
        })
        .collect();

    let weighted_turns: Vec<WeightedTurn> = filtered_turns
        .iter()
        .map(|turn| {
            let weight = compute_weight_from_signals(&turn.signals, &config);
            WeightedTurn {
                prompt: turn.user_prompt.clone(),
                response: turn.model_response.clone(),
                signals: turn.signals.clone(),
                weight,
            }
        })
        .collect();

    let adapters_dir = std::env::var("ADAPTERS_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| PathBuf::from(h).join(".socratic-tuner/adapters"))
                .unwrap_or_else(|_| PathBuf::from(".socratic-tuner/adapters"))
        });
    fs::create_dir_all(&adapters_dir).map_err(|e| e.to_string())?;

    let filename = format!(
        "{}.safetensors",
        adapter_name.replace(" ", "_").to_lowercase()
    );
    let adapter_path = adapters_dir.join(&filename);

    let training_request = crate::mlx::SocraticTrainingRequest {
        turns: weighted_turns
            .iter()
            .map(|t| crate::mlx::TrainingTurn {
                prompt: t.prompt.clone(),
                response: t.response.clone(),
                signals: crate::mlx::SignalsJson {
                    dopamine_peak: t.signals.dopamine_peak,
                    gaba_mean: t.signals.gaba_mean,
                    ne_mean: t.signals.ne_mean,
                    total_delta: t.signals.consolidation_weight,
                },
                weight: t.weight,
            })
            .collect(),
        base_adapter: parent_adapter_id.clone(),
        output_path: adapter_path.to_str().ok_or("Invalid adapter path")?.to_string(),
        config: crate::mlx::TrainingConfig {
            learning_rate: config.learning_rate,
            iterations: config.max_iters as i32,
            lora_rank: config.lora_rank as i32,
        },
    };

    let training_result = crate::mlx::train_socratic(training_request).await?;

    let adapter_id = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let notes_str = format!(
            "Consolidated with {} mode, before={:.4}, after={:.4}",
            config.consolidation_mode,
            training_result.before_perplexity,
            training_result.after_perplexity
        );
        let adapter_params = AdapterParams {
            name: &adapter_name,
            path: &training_result.adapter_path,
            discourse_id: Some(&discourse_id),
            parent_id: parent_adapter_id.as_deref(),
            turn_count: weighted_turns.len() as i32,
            total_delta: training_result.improvement,
            notes: Some(&notes_str),
        };
        let adapter = db
            .create_adapter(&adapter_params)
            .map_err(|e| e.to_string())?;
        adapter.id
    };

    let training_time = start_time.elapsed().as_millis() as u64;

    CONSOLIDATION_RUNNING.store(false, Ordering::SeqCst);

    Ok(ConsolidationResult {
        success: true,
        adapter_id,
        adapter_path: training_result.adapter_path,
        turns_used: weighted_turns.len(),
        before_perplexity: training_result.before_perplexity,
        after_perplexity: training_result.after_perplexity,
        improvement: training_result.improvement,
        parent_adapter: parent_adapter_id,
        training_time_ms: training_time,
    })
}

#[tauri::command]
pub fn is_consolidation_running() -> bool {
    CONSOLIDATION_RUNNING.load(Ordering::SeqCst)
}
