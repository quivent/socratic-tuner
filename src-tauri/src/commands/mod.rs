//! Tauri commands for frontend communication
//!
//! All commands exposed to the Svelte frontend.

use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

use crate::adapter::{self, AdapterMetadata, WeightStatistics};
use crate::db::{Adapter, Database, Discourse, Experiment, Turn, TurnSignals};
use crate::generation::{ChatMessage, GenerationClient};
use crate::memory::{EmbeddingClient, EpisodicMemory, MemoryRetriever, MemoryStats, RetrievedTurn};
use crate::mlx::MLXManager;
use crate::python::{
    generate_mock_layer_distribution, AggregatedSignals, LayerDistribution,
    NeurotransmitterSignals, ProcessState, PythonManager,
};
use crate::speculative::{SpeculativeConfig, SpeculativeSignals, SpeculativeStats};
use std::collections::HashMap;
use std::sync::Arc;

/// Application state shared across commands
pub struct AppState {
    pub db: Mutex<Database>,
    pub python: Mutex<PythonManager>,
    pub mlx: Mutex<MLXManager>,
    pub signal_tracker: Mutex<crate::signal_tracker::SignalTracker>,
}

// =============================================================================
// EXPERIMENT COMMANDS
// =============================================================================

/// List of available V7 experiments
#[derive(Debug, Clone, Serialize)]
pub struct ExperimentDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,     // "neurotransmitter", "thermal", "phase-separated"
    pub signals: Vec<String>, // Which neurotransmitters are involved
}

#[tauri::command]
pub fn get_experiment_definitions() -> Vec<ExperimentDefinition> {
    vec![
        // V8 Concept-Boundary Experiments
        ExperimentDefinition {
            id: "V8_EXP_1".into(),
            name: "Concept Detection Validation".into(),
            description:
                "Validate concept boundary detection from attention patterns (>80% F1 score)".into(),
            category: "v8-concept".into(),
            signals: vec!["attention".into(), "concept_boundary".into()],
        },
        ExperimentDefinition {
            id: "V8_EXP_2".into(),
            name: "Per-Head vs Per-Layer Comparison".into(),
            description:
                "Compare 5120 per-head signals to V7 80 per-layer signals for credit assignment"
                    .into(),
            category: "v8-concept".into(),
            signals: vec!["per_head_firing".into()],
        },
        ExperimentDefinition {
            id: "V8_EXP_3".into(),
            name: "GABA Gate Validation".into(),
            description:
                "Test negative GABA delta as consolidation gate (2x retention for passed concepts)"
                    .into(),
            category: "v8-concept".into(),
            signals: vec!["gaba".into(), "concept_boundary".into()],
        },
        ExperimentDefinition {
            id: "V8_EXP_4".into(),
            name: "Full Hebbian + Neuromodulation Stack".into(),
            description: "Complete DA × NE × activation with GABA gating at concept boundaries"
                .into(),
            category: "v8-concept".into(),
            signals: vec![
                "dopamine".into(),
                "ne".into(),
                "gaba".into(),
                "hebbian".into(),
            ],
        },
        // V7 Neurotransmitter Experiments (1-10)
        ExperimentDefinition {
            id: "V7_EXP_1".into(),
            name: "Baseline Comparison".into(),
            description: "Establish baseline metrics with V6 10x adapter".into(),
            category: "neurotransmitter".into(),
            signals: vec!["glutamate".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_2".into(),
            name: "GABA Saturation".into(),
            description: "Diminishing returns for high-activity parameters".into(),
            category: "neurotransmitter".into(),
            signals: vec!["gaba".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_3".into(),
            name: "Dopamine Novelty".into(),
            description: "Weight turns by novelty/surprise".into(),
            category: "neurotransmitter".into(),
            signals: vec!["dopamine".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_5".into(),
            name: "Acetylcholine Attention".into(),
            description: "Use attention patterns for connectivity".into(),
            category: "neurotransmitter".into(),
            signals: vec!["ach".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_6".into(),
            name: "Norepinephrine Noise Filter".into(),
            description: "Adaptive threshold for signal clarity".into(),
            category: "neurotransmitter".into(),
            signals: vec!["ne".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_10".into(),
            name: "Full Neurotransmitter Stack".into(),
            description: "All systems working together".into(),
            category: "neurotransmitter".into(),
            signals: vec![
                "glutamate".into(),
                "gaba".into(),
                "dopamine".into(),
                "ne".into(),
                "ach".into(),
                "serotonin".into(),
            ],
        },
        // Thermal Experiments (11-20)
        ExperimentDefinition {
            id: "V7_EXP_11".into(),
            name: "Hot-Cool Phase Separation".into(),
            description: "Separate encoding and consolidation phases".into(),
            category: "thermal".into(),
            signals: vec!["glutamate".into(), "gaba".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_12".into(),
            name: "DA Derivative + NE Amplitude".into(),
            description: "Combine improvement rate with signal strength".into(),
            category: "thermal".into(),
            signals: vec!["dopamine".into(), "ne".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_17".into(),
            name: "Full Thermal Cycle".into(),
            description: "Complete hot->cool cycle with all signals".into(),
            category: "thermal".into(),
            signals: vec![
                "glutamate".into(),
                "gaba".into(),
                "dopamine".into(),
                "ne".into(),
                "ach".into(),
                "serotonin".into(),
            ],
        },
        ExperimentDefinition {
            id: "V7_EXP_18".into(),
            name: "Interference Test".into(),
            description: "Test memory persistence against interference".into(),
            category: "thermal".into(),
            signals: vec!["gaba".into(), "serotonin".into()],
        },
        // Phase-Separated Experiments (21-28)
        ExperimentDefinition {
            id: "V7_EXP_21".into(),
            name: "Three-Phase Learning".into(),
            description: "Encoding -> Evaluation -> Consolidation".into(),
            category: "phase-separated".into(),
            signals: vec!["glutamate".into(), "dopamine".into(), "gaba".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_22".into(),
            name: "Dopamine-Weighted Consolidation".into(),
            description: "Weight by improvement trajectory".into(),
            category: "phase-separated".into(),
            signals: vec!["dopamine".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_26".into(),
            name: "Full Signal Integration".into(),
            description: "Complete model with phase separation".into(),
            category: "phase-separated".into(),
            signals: vec![
                "glutamate".into(),
                "gaba".into(),
                "dopamine".into(),
                "ne".into(),
                "ach".into(),
                "serotonin".into(),
            ],
        },
        ExperimentDefinition {
            id: "V7_EXP_28".into(),
            name: "Dopamine Prediction Error".into(),
            description: "Weight by surprise (actual - expected)".into(),
            category: "phase-separated".into(),
            signals: vec!["dopamine".into()],
        },
    ]
}

#[tauri::command]
pub fn create_experiment(
    state: State<AppState>,
    name: String,
    description: String,
    experiment_type: String,
    config: String,
) -> Result<Experiment, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_experiment(&name, &description, &experiment_type, &config)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_experiments(state: State<AppState>) -> Result<Vec<Experiment>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_experiments().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_experiment(
    state: State<AppState>,
    id: String,
    status: String,
    results: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_experiment_status(&id, &status, results.as_deref())
        .map_err(|e| e.to_string())
}

// =============================================================================
// DISCOURSE COMMANDS
// =============================================================================

#[tauri::command]
pub fn create_discourse(
    state: State<AppState>,
    name: String,
    experiment_id: Option<String>,
) -> Result<Discourse, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_discourse(&name, experiment_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_discourses(state: State<AppState>) -> Result<Vec<Discourse>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_discourses().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_discourse_turns(
    state: State<AppState>,
    discourse_id: String,
) -> Result<Vec<Turn>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_turns(&discourse_id).map_err(|e| e.to_string())
}

// =============================================================================
// GENERATION COMMANDS
// =============================================================================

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
    discourse_id: String,
    prompt: String,
    turn_idx: i32,
) -> Result<GenerationResponse, String> {
    // Create generation client
    let client = GenerationClient::new();

    // Build chat messages (simple user prompt for now)
    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: prompt.clone(),
    }];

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
    // For now, use mock layer distribution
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
        consolidation_weight: 0.0, // Computed later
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
        db.add_turn(
            &discourse_id,
            turn_idx,
            &prompt,
            &response_text,
            &signals,
            &layer_json,
            layer_dist.total_delta,
        )
        .map_err(|e| e.to_string())?;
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

// =============================================================================
// ADAPTER COMMANDS
// =============================================================================

#[tauri::command]
pub fn list_adapters(state: State<AppState>) -> Result<Vec<Adapter>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_adapters().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_adapter(
    state: State<AppState>,
    name: String,
    discourse_id: Option<String>,
    parent_id: Option<String>,
    turn_count: i32,
    total_delta: f64,
    notes: Option<String>,
    base_model: Option<String>,
    rank: Option<usize>,
    alpha: Option<f64>,
) -> Result<Adapter, String> {
    // Use ADAPTERS_PATH env var, default to Lexar location
    let adapters_dir = std::env::var("ADAPTERS_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("$MODELS_DIR/eigen/adapters"));
    fs::create_dir_all(&adapters_dir).map_err(|e| e.to_string())?;

    let filename = format!("{}.safetensors", name.replace(" ", "_").to_lowercase());
    let path = adapters_dir.join(&filename);

    // Get current adapter weights from MLX manager
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    let weights = mlx.get_adapter_weights().unwrap_or_else(|| {
        // If no weights available, create a small mock adapter for testing
        let mut mock_weights = HashMap::new();
        // Create minimal LoRA structure (just a few layers for testing)
        for layer in 0..4 {
            let name_a = format!(
                "base_model.model.layers.{}.self_attn.q_proj.lora_A.weight",
                layer
            );
            let name_b = format!(
                "base_model.model.layers.{}.self_attn.q_proj.lora_B.weight",
                layer
            );
            // Small random weights for demonstration
            mock_weights.insert(name_a, vec![0.001, -0.002, 0.0015]);
            mock_weights.insert(name_b, vec![0.003, -0.001, 0.0025]);
        }
        mock_weights
    });

    // Create metadata with safetensors-compatible fields
    let metadata = AdapterMetadata {
        name: name.clone(),
        turn_count,
        total_delta,
        parent_id: parent_id.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        discourse_id: discourse_id.clone(),
        notes: notes.clone(),
        base_model: base_model.unwrap_or_else(|| "llama-3.2-1B".to_string()),
        rank: rank.unwrap_or(16),
        alpha: alpha.unwrap_or(32.0),
    };

    // Save adapter to safetensors file
    adapter::save_adapter(&path, &weights, &metadata)?;

    // Record in database
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_adapter(
        &name,
        path.to_str().unwrap(),
        discourse_id.as_deref(),
        parent_id.as_deref(),
        turn_count,
        total_delta,
        notes.as_deref(),
    )
    .map_err(|e| e.to_string())
}

/// Load adapter weights into current session
#[tauri::command]
pub fn load_adapter(state: State<AppState>, path: String) -> Result<AdapterMetadata, String> {
    let path_buf = PathBuf::from(&path);

    // Load adapter from file
    let (weights, metadata) = adapter::load_adapter(&path_buf)?;

    // Load weights into MLX manager
    let mut mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    mlx.load_adapter_weights(weights)?;

    Ok(metadata)
}

/// Get adapter statistics without loading full weights
#[tauri::command]
pub fn get_adapter_stats(path: String) -> Result<(AdapterMetadata, WeightStatistics), String> {
    let path_buf = PathBuf::from(&path);
    adapter::get_adapter_stats(&path_buf)
}

/// Export adapter to different format
#[tauri::command]
pub fn export_adapter(
    input_path: String,
    output_path: String,
    format: String,
) -> Result<(), String> {
    let input = PathBuf::from(&input_path);
    let output = PathBuf::from(&output_path);
    let export_format = adapter::ExportFormat::from_str(&format)?;

    adapter::export_adapter(&input, &output, export_format)
}

/// Get adapter lineage chain (adapter → parent → grandparent → ...)
#[tauri::command]
pub fn get_adapter_lineage(
    state: State<AppState>,
    adapter_id: String,
) -> Result<Vec<Adapter>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_adapter_lineage(&adapter_id)
        .map_err(|e| e.to_string())
}

/// Set the parent adapter for an adapter (useful for manual lineage correction)
#[tauri::command]
pub fn set_adapter_parent(
    state: State<AppState>,
    adapter_id: String,
    parent_id: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_adapter_parent(&adapter_id, parent_id.as_deref())
        .map_err(|e| e.to_string())
}

/// Migrate a legacy JSON adapter to safetensors format
#[tauri::command]
pub fn migrate_adapter_to_safetensors(
    json_path: String,
    safetensors_path: String,
) -> Result<(), String> {
    let json = PathBuf::from(&json_path);
    let safetensors = PathBuf::from(&safetensors_path);

    adapter::migrate_to_safetensors(&json, &safetensors)
}

/// Batch migrate all JSON adapters in a directory to safetensors
#[tauri::command]
pub fn batch_migrate_adapters(adapters_dir: Option<String>) -> Result<Vec<String>, String> {
    let dir = adapters_dir.map(PathBuf::from).unwrap_or_else(|| {
        std::env::var("ADAPTERS_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("$MODELS_DIR/eigen/adapters"))
    });

    if !dir.exists() {
        return Err(format!(
            "Adapters directory does not exist: {}",
            dir.display()
        ));
    }

    let mut migrated = Vec::new();

    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();

        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            let safetensors_path = path.with_extension("safetensors");

            match adapter::migrate_to_safetensors(&path, &safetensors_path) {
                Ok(_) => {
                    migrated.push(path.to_str().unwrap().to_string());
                }
                Err(e) => {
                    eprintln!("Failed to migrate {}: {}", path.display(), e);
                }
            }
        }
    }

    Ok(migrated)
}

// =============================================================================
// DOCUMENT COMMANDS
// =============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct DocumentInfo {
    pub path: String,
    pub name: String,
    pub category: String,
    pub size: u64,
}

#[tauri::command]
pub fn list_research_docs(_state: State<AppState>) -> Result<Vec<DocumentInfo>, String> {
    // Use RESEARCH_PATH env var to link to Eigen research docs (optional)
    let research_dir = match std::env::var("RESEARCH_PATH") {
        Ok(path) => PathBuf::from(path),
        Err(_) => return Ok(Vec::new()), // No research path configured, return empty
    };

    if !research_dir.exists() {
        return Ok(Vec::new());
    }

    let mut docs = Vec::new();

    // V7 experiment designs
    for entry in fs::read_dir(&research_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();

        if path.extension().map(|e| e == "md").unwrap_or(false) {
            let name = path.file_name().unwrap().to_str().unwrap().to_string();
            let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;

            let category = if name.starts_with("V7_") {
                "V7 Experiments"
            } else if name.contains("NEUROTRANSMITTER") || name.contains("THERMAL") {
                "Neuroscience"
            } else if name.contains("IDENTITY") {
                "Identity"
            } else {
                "Research"
            };

            docs.push(DocumentInfo {
                path: path.to_str().unwrap().to_string(),
                name,
                category: category.to_string(),
                size: metadata.len(),
            });
        }
    }

    // Identity research
    let identity_dir = research_dir.join("identity");
    if identity_dir.exists() {
        for entry in fs::read_dir(&identity_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();

            if path.extension().map(|e| e == "md").unwrap_or(false) {
                let name = path.file_name().unwrap().to_str().unwrap().to_string();
                let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;

                docs.push(DocumentInfo {
                    path: path.to_str().unwrap().to_string(),
                    name,
                    category: "Identity Research".to_string(),
                    size: metadata.len(),
                });
            }
        }
    }

    Ok(docs)
}

#[tauri::command]
pub fn read_document(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

// =============================================================================
// PYTHON PROCESS COMMANDS
// =============================================================================

#[tauri::command]
pub fn get_python_status(state: State<AppState>) -> String {
    let python = state.python.lock().unwrap();
    match python.get_state() {
        ProcessState::Stopped => "stopped",
        ProcessState::Starting => "starting",
        ProcessState::Ready => "ready",
        ProcessState::Busy => "busy",
        ProcessState::Error(_) => "error",
    }
    .to_string()
}

#[tauri::command]
pub fn start_python_backend(state: State<AppState>) -> Result<(), String> {
    let mut python = state.python.lock().map_err(|e| e.to_string())?;

    let python_path = std::env::var("SOCRATIC_PYTHON").unwrap_or_else(|_| "python3".to_string());

    // Use MLX_FORK_PATH for the socratic server script
    let mlx_fork_path = std::env::var("MLX_FORK_PATH").unwrap_or_else(|_| {
        std::env::var("HOME")
            .map(|h| format!("{}/mlx-fork/mlx-lm", h))
            .unwrap_or_else(|_| "mlx-fork/mlx-lm".to_string())
    });
    let script_path = PathBuf::from(&mlx_fork_path).join("socratic_server.py");

    python.start(&python_path, script_path.to_str().unwrap())
}

#[tauri::command]
pub fn stop_python_backend(state: State<AppState>) -> Result<(), String> {
    let mut python = state.python.lock().map_err(|e| e.to_string())?;
    python.stop()
}

// =============================================================================
// INFERENCE ENGINE COMMANDS
// =============================================================================

/// Response for inference status
#[derive(Debug, Clone, Serialize)]
pub struct InferenceStatus {
    pub server_status: String,        // stopped, starting, running, error
    pub loaded_model: Option<String>, // "1B", "3B", "70B", or None
    pub load_progress: u8,            // 0-100
    pub memory: InferenceMemory,
    pub performance: InferencePerformance,
}

#[derive(Debug, Clone, Serialize)]
pub struct InferenceMemory {
    pub system_total: u64, // MB
    pub system_used: u64,
    pub system_free: u64,
    pub process_memory: u64,
    pub kv_cache_size: u64,
    pub model_weights: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct InferencePerformance {
    pub tokens_per_second: f64,
    pub avg_latency: f64, // ms
    pub total_tokens: u64,
    pub total_requests: u64,
    pub uptime: u64, // seconds
}

#[tauri::command]
pub fn get_inference_status(state: State<AppState>) -> InferenceStatus {
    let mlx = state.mlx.lock().unwrap();

    // Check MLX server status
    let mlx_status = mlx.check_status();

    // Get memory statistics
    let mem_stats = mlx.get_memory_stats();

    // Determine server status
    let server_status = if mlx_status.running {
        if mlx_status.model_loaded.is_some() {
            "running".to_string()
        } else {
            "starting".to_string()
        }
    } else if mlx_status.error.is_some() {
        "error".to_string()
    } else {
        "stopped".to_string()
    };

    InferenceStatus {
        server_status,
        loaded_model: mlx_status.model_loaded,
        load_progress: 0, // MLX doesn't provide granular load progress
        memory: InferenceMemory {
            system_total: mem_stats.system_total,
            system_used: mem_stats.system_used,
            system_free: mem_stats.system_free,
            process_memory: mem_stats.process_memory,
            kv_cache_size: 0, // Would need to parse from MLX server logs
            model_weights: 0, // Would need to parse from MLX server logs
        },
        performance: InferencePerformance {
            tokens_per_second: 0.0, // Would need to track via completion requests
            avg_latency: 0.0,
            total_tokens: 0,
            total_requests: 0,
            uptime: 0,
        },
    }
}

#[tauri::command]
pub fn start_inference_server(state: State<AppState>, model_id: String) -> Result<(), String> {
    // Validate model ID
    if !["1B", "3B", "70B"].contains(&model_id.as_str()) {
        return Err(format!("Invalid model ID: {}", model_id));
    }

    let mlx = state.mlx.lock().unwrap();
    mlx.start_server(&model_id)
}

#[tauri::command]
pub fn stop_inference_server(state: State<AppState>) -> Result<(), String> {
    let mlx = state.mlx.lock().unwrap();
    mlx.stop_server()
}

#[tauri::command]
pub fn load_model(state: State<AppState>, model_id: String) -> Result<(), String> {
    // Validate model ID
    if !["1B", "3B", "70B"].contains(&model_id.as_str()) {
        return Err(format!("Invalid model ID: {}", model_id));
    }

    let mlx = state.mlx.lock().unwrap();
    mlx.load_model(&model_id)
}

#[tauri::command]
pub fn unload_model(state: State<AppState>) -> Result<(), String> {
    let mlx = state.mlx.lock().unwrap();
    mlx.unload_model()
}

// =============================================================================
// SPECULATIVE DECODING COMMANDS
// =============================================================================

/// Enable speculative decoding mode with draft and target models
#[tauri::command]
pub fn enable_speculative_decoding(
    state: State<AppState>,
    draft_model: String,
    target_model: String,
    speculation_length: Option<usize>,
) -> Result<(), String> {
    // Validate model IDs
    if !["1B", "3B"].contains(&draft_model.as_str()) {
        return Err(format!(
            "Invalid draft model: {}. Must be 1B or 3B",
            draft_model
        ));
    }
    if !["3B", "70B"].contains(&target_model.as_str()) {
        return Err(format!(
            "Invalid target model: {}. Must be 3B or 70B",
            target_model
        ));
    }

    // Draft model must be smaller than target
    let draft_size = match draft_model.as_str() {
        "1B" => 1,
        "3B" => 3,
        _ => return Err("Invalid draft model".to_string()),
    };
    let target_size = match target_model.as_str() {
        "3B" => 3,
        "70B" => 70,
        _ => return Err("Invalid target model".to_string()),
    };

    if draft_size >= target_size {
        return Err("Draft model must be smaller than target model".to_string());
    }

    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;

    let config = SpeculativeConfig {
        enabled: true,
        draft_model,
        target_model,
        speculation_length: speculation_length.unwrap_or(5),
        ..Default::default()
    };

    mlx.set_speculative_config(config)
}

/// Disable speculative decoding mode
#[tauri::command]
pub fn disable_speculative_decoding(state: State<AppState>) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;

    let config = SpeculativeConfig {
        enabled: false,
        ..Default::default()
    };

    mlx.set_speculative_config(config)
}

/// Get current speculative decoding configuration
#[tauri::command]
pub fn get_speculative_config(state: State<AppState>) -> Result<SpeculativeConfig, String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    mlx.get_speculative_config()
}

/// Get statistics from the last speculative generation
#[tauri::command]
pub fn get_speculative_stats(state: State<AppState>) -> Result<Option<SpeculativeStats>, String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    mlx.get_speculative_stats()
}

/// Get derived signals from the last speculative generation
#[tauri::command]
pub fn get_speculative_signals(
    state: State<AppState>,
) -> Result<Option<SpeculativeSignals>, String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;

    if let Some(stats) = mlx.get_speculative_stats()? {
        Ok(Some(SpeculativeSignals::from_stats(&stats)))
    } else {
        Ok(None)
    }
}

/// Set speculation length (how many tokens to draft before verification)
#[tauri::command]
pub fn set_speculation_length(state: State<AppState>, length: usize) -> Result<(), String> {
    if length == 0 || length > 20 {
        return Err("Speculation length must be between 1 and 20".to_string());
    }

    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    let mut config = mlx.get_speculative_config()?;
    config.speculation_length = length;
    mlx.set_speculative_config(config)
}

/// Set whether to use KL divergence as dopamine signal in V8
#[tauri::command]
pub fn set_kl_as_dopamine(state: State<AppState>, enabled: bool) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    let mut config = mlx.get_speculative_config()?;
    config.use_kl_as_dopamine = enabled;
    mlx.set_speculative_config(config)
}

// =============================================================================
// TRAINING / CONSOLIDATION COMMANDS
// =============================================================================

/// Neurotransmitter weights for training
#[derive(Debug, Clone, Serialize, serde::Deserialize, Default)]
pub struct NeurotransmitterWeights {
    pub dopamine: f64,
    pub gaba: f64,
    pub ne: f64,
    pub ach: f64,
    pub serotonin: f64,
    pub glutamate: f64,
}

/// Training configuration
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct TrainingConfig {
    pub nt_weights: NeurotransmitterWeights,
    pub consolidation_mode: String, // da_weighted, uniform, gaba_gated, zone_specific, three_phase
    pub consolidation_threshold: f64,
    pub gaba_gate_enabled: bool,
    pub learning_phase: String, // encoding, evaluation, consolidation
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

/// Consolidation progress tracking
#[derive(Debug, Clone, Serialize)]
pub struct ConsolidationProgress {
    pub phase: String, // preparing, filtering, training, saving
    pub progress: u8,  // 0-100
    pub message: String,
    pub turns_processed: usize,
    pub turns_included: usize,
    pub current_loss: f64,
}

/// Consolidation result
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

// In-memory training config storage
use std::sync::atomic::{AtomicBool, Ordering};

lazy_static::lazy_static! {
    static ref TRAINING_CONFIG: Mutex<TrainingConfig> = Mutex::new(TrainingConfig::default());
    static ref CONSOLIDATION_RUNNING: AtomicBool = AtomicBool::new(false);
}

/// Get current training configuration
#[tauri::command]
pub fn get_training_config() -> TrainingConfig {
    TRAINING_CONFIG.lock().unwrap().clone()
}

/// Update training configuration
#[tauri::command]
pub fn set_training_config(config: TrainingConfig) -> Result<(), String> {
    *TRAINING_CONFIG.lock().map_err(|e| e.to_string())? = config;
    Ok(())
}

/// Update only neurotransmitter weights
#[tauri::command]
pub fn set_nt_weights(weights: NeurotransmitterWeights) -> Result<(), String> {
    let mut config = TRAINING_CONFIG.lock().map_err(|e| e.to_string())?;
    config.nt_weights = weights;
    Ok(())
}

/// Update consolidation mode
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

/// Update learning phase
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

/// Trigger consolidation on a discourse
#[tauri::command]
pub async fn trigger_consolidation(
    state: State<'_, AppState>,
    discourse_id: String,
    adapter_name: String,
    parent_adapter_id: Option<String>,
) -> Result<ConsolidationResult, String> {
    // Check if already running
    if CONSOLIDATION_RUNNING.swap(true, Ordering::SeqCst) {
        return Err("Consolidation already in progress".to_string());
    }

    let start_time = std::time::Instant::now();

    // Get current config
    let config = TRAINING_CONFIG.lock().map_err(|e| e.to_string())?.clone();

    // Get turns from discourse
    let turns = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_turns(&discourse_id).map_err(|e| e.to_string())?
    };

    if turns.is_empty() {
        CONSOLIDATION_RUNNING.store(false, Ordering::SeqCst);
        return Err("No turns to consolidate".to_string());
    }

    // Filter turns based on consolidation mode
    let filtered_turns: Vec<_> = turns
        .iter()
        .filter(|turn| {
            match config.consolidation_mode.as_str() {
                "da_weighted" => {
                    // Include if dopamine signal exceeds threshold
                    turn.signals.dopamine_peak >= config.consolidation_threshold
                }
                "gaba_gated" => {
                    // Include if GABA signal is below threshold (clarity)
                    if config.gaba_gate_enabled {
                        turn.signals.gaba_mean < config.consolidation_threshold
                    } else {
                        true
                    }
                }
                "zone_specific" => {
                    // Include based on combined signal strength
                    let signal_strength = turn.signals.dopamine_peak * config.nt_weights.dopamine
                        + turn.signals.ne_mean * config.nt_weights.ne
                        + turn.signals.ach_peak * config.nt_weights.ach;
                    signal_strength > config.consolidation_threshold
                }
                "three_phase" => {
                    // Include based on current phase
                    match config.learning_phase.as_str() {
                        "encoding" => turn.signals.glutamate_mean > 0.3,
                        "evaluation" => turn.signals.dopamine_peak > 0.5,
                        "consolidation" => {
                            turn.signals.gaba_mean < 0.5 && turn.signals.serotonin_score > 0.4
                        }
                        _ => true,
                    }
                }
                _ => true, // uniform - include all
            }
        })
        .collect();

    // Compute weight from signals for each turn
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
            _ => 1.0, // uniform
        }
    }

    // Create weighted turns with signals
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

    // Use ADAPTERS_PATH env var, default to Lexar location
    let adapters_dir = std::env::var("ADAPTERS_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("$MODELS_DIR/eigen/adapters"));
    fs::create_dir_all(&adapters_dir).map_err(|e| e.to_string())?;

    let filename = format!(
        "{}.safetensors",
        adapter_name.replace(" ", "_").to_lowercase()
    );
    let adapter_path = adapters_dir.join(&filename);

    // Prepare training request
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
        output_path: adapter_path.to_str().unwrap().to_string(),
        config: crate::mlx::TrainingConfig {
            learning_rate: config.learning_rate,
            iterations: config.max_iters as i32,
            lora_rank: config.lora_rank as i32,
        },
    };

    // Call MLX training endpoint (standalone async function to avoid Send issues)
    let training_result = crate::mlx::train_socratic(training_request).await?;

    // Store REAL results in database
    let adapter_id = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let adapter = db
            .create_adapter(
                &adapter_name,
                &training_result.adapter_path,
                Some(&discourse_id),
                parent_adapter_id.as_deref(),
                weighted_turns.len() as i32,
                training_result.improvement,
                Some(&format!(
                    "Consolidated with {} mode, before={:.4}, after={:.4}",
                    config.consolidation_mode,
                    training_result.before_perplexity,
                    training_result.after_perplexity
                )),
            )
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

/// Weighted turn for training
#[derive(Debug, Clone)]
struct WeightedTurn {
    prompt: String,
    response: String,
    signals: TurnSignals,
    weight: f64,
}

/// Check if consolidation is running
#[tauri::command]
pub fn is_consolidation_running() -> bool {
    CONSOLIDATION_RUNNING.load(Ordering::SeqCst)
}

// =============================================================================
// STEERING VECTOR COMMANDS
// =============================================================================

/// Extract steering vector from high-quality turns
#[tauri::command]
pub async fn extract_steering_vector(
    state: State<'_, AppState>,
    discourse_id: String,
    quality_threshold: f64,
) -> Result<SteeringVectorResult, String> {
    // Get turns from discourse
    let turns = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_turns(&discourse_id).map_err(|e| e.to_string())?
    };

    if turns.is_empty() {
        return Err("No turns in discourse".to_string());
    }

    // Convert to steering turns with quality scores
    let steering_turns: Vec<crate::mlx::SteeringTurn> = turns
        .iter()
        .filter_map(|turn| {
            // Compute quality score from signals
            let quality = turn.signals.dopamine_peak * 0.4
                + turn.signals.ne_mean * 0.3
                + (1.0 - turn.signals.gaba_mean) * 0.3;

            if quality >= quality_threshold {
                Some(crate::mlx::SteeringTurn {
                    prompt: turn.user_prompt.clone(),
                    response: turn.model_response.clone(),
                    quality_score: quality,
                })
            } else {
                None
            }
        })
        .collect();

    if steering_turns.is_empty() {
        return Err(format!(
            "No turns meet quality threshold of {:.2}",
            quality_threshold
        ));
    }

    // Call MLX steering extraction endpoint
    let result = crate::mlx::extract_steering(steering_turns, quality_threshold).await?;

    Ok(SteeringVectorResult {
        vector_path: result.vector_path,
        turns_used: result.turns_used,
        avg_quality: result.avg_quality,
    })
}

/// Apply steering vector to current model
#[tauri::command]
pub async fn apply_steering_vector(
    _state: State<'_, AppState>,
    vector_path: String,
    scale: f64,
) -> Result<(), String> {
    crate::mlx::apply_steering(&vector_path, scale).await
}

/// Remove steering vector from current model
#[tauri::command]
pub async fn remove_steering_vector(_state: State<'_, AppState>) -> Result<(), String> {
    crate::mlx::remove_steering().await
}

/// Steering vector result
#[derive(Debug, Clone, Serialize)]
pub struct SteeringVectorResult {
    pub vector_path: String,
    pub turns_used: usize,
    pub avg_quality: f64,
}

// =============================================================================
// EPISODIC MEMORY COMMANDS
// =============================================================================

/// Store a turn in episodic memory with embedding and quality score
#[tauri::command]
pub async fn store_turn_memory(
    state: State<'_, AppState>,
    turn_id: String,
) -> Result<(), String> {
    // 1. Get turn from database
    let turn = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_turn_by_id(&turn_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Turn not found: {}", turn_id))?
    };

    // 2. Compute quality score from signals
    let quality_score = EpisodicMemory::compute_quality(&turn.signals, turn.delta);

    // Only store high-quality turns (quality > 0.5)
    if quality_score < 0.5 {
        return Ok(()); // Skip low-quality turns
    }

    // 3. Compute embedding via MLX
    let embedding_client = EmbeddingClient::new();

    // Combine prompt and response for semantic embedding
    let text = format!("{}\n\n{}", turn.user_prompt, turn.model_response);
    let embedding = embedding_client
        .get_semantic_embedding(&text)
        .await?;

    // 4. Store in episodic memory
    let db_path = std::env::var("SOCRATIC_DATA_PATH")
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| format!("{}/.socratic-tuner/socratic_tuner.db", h))
                .unwrap_or_else(|_| ".socratic-tuner/socratic_tuner.db".to_string())
        });

    let db_arc = Arc::new(Database::new(&db_path).map_err(|e| e.to_string())?);
    let episodic = EpisodicMemory::new(db_arc);
    episodic.store_turn(&turn_id, &embedding, quality_score, 40)?;

    Ok(())
}

/// Retrieve memories relevant to a prompt
#[tauri::command]
pub async fn retrieve_memories(
    _state: State<'_, AppState>,
    prompt: String,
    top_k: usize,
) -> Result<Vec<RetrievedTurn>, String> {
    // Clone database path first
    let db_path = std::env::var("SOCRATIC_DATA_PATH")
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| format!("{}/.socratic-tuner/socratic_tuner.db", h))
                .unwrap_or_else(|_| ".socratic-tuner/socratic_tuner.db".to_string())
        });

    // Spawn blocking task for database operations
    let memories = tokio::task::spawn_blocking(move || {
        let db = Database::new(&db_path).map_err(|e| e.to_string())?;
        let db_arc = Arc::new(db);
        let memory = EpisodicMemory::new(db_arc.clone());

        // Get embedding first
        let client = EmbeddingClient::new();
        let embedding = tokio::runtime::Handle::current()
            .block_on(client.get_semantic_embedding(&prompt))?;

        // Then search in memory
        memory.retrieve_similar(&embedding, top_k, 0.5)
    }).await.map_err(|e| e.to_string())??;

    Ok(memories)
}

/// Get episodic memory statistics
#[tauri::command]
pub async fn get_memory_stats(
    _state: State<'_, AppState>,
) -> Result<MemoryStats, String> {
    let db_path = std::env::var("SOCRATIC_DATA_PATH")
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| format!("{}/.socratic-tuner/socratic_tuner.db", h))
                .unwrap_or_else(|_| ".socratic-tuner/socratic_tuner.db".to_string())
        });

    // Spawn blocking task for database operations
    let stats = tokio::task::spawn_blocking(move || {
        let db = Database::new(&db_path).map_err(|e| e.to_string())?;
        let db_arc = Arc::new(db);
        let episodic = EpisodicMemory::new(db_arc);
        episodic.get_stats()
    }).await.map_err(|e| e.to_string())??;

    Ok(stats)
}

/// Format retrieved memories as context string
#[tauri::command]
pub fn format_memory_context(memories: Vec<RetrievedTurn>, full: bool) -> String {
    if full {
        MemoryRetriever::format_context_full(&memories)
    } else {
        MemoryRetriever::format_context(&memories)
    }
}

/// Check if MLX embedding server is available
#[tauri::command]
pub async fn check_embedding_server() -> bool {
    let client = EmbeddingClient::new();
    client.check_availability().await
}
