//! Emergent Identity Model Commands
//!
//! Tauri commands for interacting with the emergent identity model.
//! Now using NeurotransmitterModel with fixed-size tensors for GPU-friendly operations.

use emergent_mind::{NeurotransmitterModel, NeurotransmitterSteering, TurnLog, STEERING_DIM, MAX_CONCEPTS, MAX_DIMENSIONS, MAX_VOCAB};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// State for the emergent identity model
pub struct EmergentState {
    /// The tensor-based model
    pub model: Mutex<NeurotransmitterModel>,
    /// Turn log for history (JSONL format)
    pub turn_log: Mutex<TurnLog>,
    pub session_id: Mutex<String>,
    /// Path to the model binary file
    pub model_path: String,
}

impl EmergentState {
    /// Create new emergent state
    pub fn new(data_dir: &str) -> Self {
        let model_path = format!("{}/emergent_model.bin", data_dir);
        let log_path = format!("{}/emergent_turns.jsonl", data_dir);

        // Try to load existing model or create new one
        let model = NeurotransmitterModel::load(&model_path).unwrap_or_else(|_| {
            NeurotransmitterModel::new()
        });

        let turn_log = TurnLog::open(&log_path)
            .expect("Failed to open turn log");

        let session_id = format!("session_{}", SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis());

        Self {
            model: Mutex::new(model),
            turn_log: Mutex::new(turn_log),
            session_id: Mutex::new(session_id),
            model_path,
        }
    }
}

/// Response for steering computation
#[derive(Debug, Serialize, Deserialize)]
pub struct SteeringResponse {
    pub values: Vec<f32>,
    pub confidence: f32,
    pub active_concepts: usize,
    pub active_dimensions: usize,
}

impl From<NeurotransmitterSteering> for SteeringResponse {
    fn from(steering: NeurotransmitterSteering) -> Self {
        Self {
            values: steering.values.to_vec(),
            confidence: steering.confidence,
            active_concepts: steering.active_concepts.len(),
            active_dimensions: steering.active_dimensions.len(),
        }
    }
}

/// Response for model statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct StatsResponse {
    pub concept_count: usize,
    pub dimension_count: usize,
    pub connection_count: usize,
    pub turn_count: u64,
    pub steering_size: usize,
}

/// Response for tensor model statistics (includes vocab_size)
#[derive(Debug, Serialize, Deserialize)]
pub struct TensorStatsResponse {
    pub vocab_size: usize,
    pub concept_count: usize,
    pub dimension_count: usize,
    pub connection_count: usize,
    pub turn_count: u64,
    pub steering_size: usize,
    pub max_vocab: usize,
    pub max_concepts: usize,
    pub max_dimensions: usize,
    pub embedding_dim: usize,
}

/// Input for processing a turn
#[derive(Debug, Deserialize)]
pub struct TurnInput {
    pub prompt: String,
    pub quality: f32,
    pub novelty: Option<f32>,
    pub coherence: Option<f32>,
}

/// Compute steering vector for a prompt (forward pass only)
#[tauri::command]
pub fn emergent_steer(
    state: tauri::State<EmergentState>,
    prompt: String,
) -> Result<SteeringResponse, String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;

    // Tokenize and forward pass
    let token_indices = model.tokenize(&prompt);
    let steering = model.forward(&token_indices);

    Ok(steering.into())
}

/// Process a turn (forward + backward pass)
#[tauri::command]
pub fn emergent_turn(
    state: tauri::State<EmergentState>,
    input: TurnInput,
) -> Result<SteeringResponse, String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    let mut turn_log = state.turn_log.lock().map_err(|e| e.to_string())?;
    let session_id = state.session_id.lock().map_err(|e| e.to_string())?;

    // Aggregate quality/novelty/coherence into single feedback value
    // Weighted average: quality=0.5, novelty=0.25, coherence=0.25
    let novelty = input.novelty.unwrap_or(input.quality * 0.8);
    let coherence = input.coherence.unwrap_or(input.quality);
    let feedback = (input.quality * 0.5 + novelty * 0.25 + coherence * 0.25).clamp(0.0, 1.0);

    let steering = model.process_turn(&input.prompt, feedback);

    // Record turn to log
    turn_log.append(&input.prompt, feedback, Some(&session_id))
        .map_err(|e| e.to_string())?;

    Ok(steering.into())
}

/// Process a turn with binary feedback (thumbs up/down)
#[tauri::command]
pub fn emergent_turn_binary(
    state: tauri::State<EmergentState>,
    prompt: String,
    positive: bool,
) -> Result<SteeringResponse, String> {
    // Binary: positive = 0.85, negative = 0.15
    let quality = if positive { 0.85 } else { 0.15 };

    emergent_turn(state, TurnInput {
        prompt,
        quality,
        novelty: None,
        coherence: None,
    })
}

/// Process a turn with 1-5 rating
#[tauri::command]
pub fn emergent_turn_rated(
    state: tauri::State<EmergentState>,
    prompt: String,
    rating: u8,
) -> Result<SteeringResponse, String> {
    // Map 1-5 to 0.1-0.9 range
    let quality = ((rating.clamp(1, 5) - 1) as f32 * 0.2 + 0.1).clamp(0.0, 1.0);

    emergent_turn(state, TurnInput {
        prompt,
        quality,
        novelty: None,
        coherence: None,
    })
}

/// Get model statistics (backward compatible)
#[tauri::command]
pub fn emergent_stats(
    state: tauri::State<EmergentState>,
) -> Result<StatsResponse, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let stats = model.stats();

    Ok(StatsResponse {
        concept_count: stats.concept_count,
        dimension_count: stats.dimension_count,
        connection_count: stats.connection_count,
        // Backward compat: no interaction_count in NeurotransmitterModel
        turn_count: stats.turn_count,
        steering_size: STEERING_DIM,
    })
}

/// Get tensor model statistics (includes vocab_size and capacity info)
#[tauri::command]
pub fn get_emergent_tensor_stats(
    state: tauri::State<EmergentState>,
) -> Result<TensorStatsResponse, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let stats = model.stats();

    Ok(TensorStatsResponse {
        vocab_size: stats.vocab_size,
        concept_count: stats.concept_count,
        dimension_count: stats.dimension_count,
        connection_count: stats.connection_count,
        turn_count: stats.turn_count,
        steering_size: STEERING_DIM,
        max_vocab: MAX_VOCAB,
        max_concepts: MAX_CONCEPTS,
        max_dimensions: MAX_DIMENSIONS,
        embedding_dim: emergent_mind::EMBED_DIM,
    })
}

/// Save model state to binary file
#[tauri::command]
pub fn emergent_save(
    state: tauri::State<EmergentState>,
) -> Result<(), String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    model.save(&state.model_path).map_err(|e| e.to_string())
}

/// Replay all turns through fresh model to reconstruct state
#[tauri::command]
pub fn emergent_replay(
    state: tauri::State<EmergentState>,
) -> Result<StatsResponse, String> {
    let turn_log = state.turn_log.lock().map_err(|e| e.to_string())?;
    let turns = turn_log.load_all().map_err(|e| e.to_string())?;

    // Create fresh model and replay all turns
    let mut new_model = NeurotransmitterModel::new();
    for turn in &turns {
        new_model.process_turn(&turn.prompt, turn.feedback);
    }

    let stats = new_model.stats();

    // Replace model
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    *model = new_model;

    Ok(StatsResponse {
        concept_count: stats.concept_count,
        dimension_count: stats.dimension_count,
        connection_count: stats.connection_count,
        turn_count: stats.turn_count,
        steering_size: STEERING_DIM,
    })
}

/// Reset model to empty state
#[tauri::command]
pub fn emergent_reset(
    state: tauri::State<EmergentState>,
    _steering_size: Option<usize>,  // Ignored - NeurotransmitterModel has fixed STEERING_DIM
) -> Result<(), String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    *model = NeurotransmitterModel::new();
    Ok(())
}

/// Seed model with example data for visualization testing
/// This trains the model with sample turns so there's actual data to see
#[tauri::command]
pub fn emergent_seed(
    state: tauri::State<EmergentState>,
) -> Result<StatsResponse, String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;

    // Sample prompts to seed the model with
    let sample_turns = [
        ("what is consciousness", 0.8),
        ("explain neural networks", 0.7),
        ("how do transformers work", 0.9),
        ("describe attention mechanism", 0.85),
        ("what makes language models powerful", 0.75),
        ("explain backpropagation", 0.8),
        ("how does memory consolidation work", 0.7),
        ("what is emergent behavior", 0.9),
        ("describe the socratic method", 0.85),
        ("how do biological neurons learn", 0.8),
        ("explain hebbian learning", 0.75),
        ("what is reinforcement learning", 0.8),
        ("describe gradient descent", 0.7),
        ("how do embeddings represent meaning", 0.85),
        ("what is representation learning", 0.8),
        ("explain the manifold hypothesis", 0.75),
    ];

    // Process each turn to build up the model
    for (prompt, feedback) in &sample_turns {
        model.process_turn(prompt, *feedback);
    }

    let stats = model.stats();

    Ok(StatsResponse {
        concept_count: stats.concept_count,
        dimension_count: stats.dimension_count,
        connection_count: stats.connection_count,
        turn_count: stats.turn_count,
        steering_size: STEERING_DIM,
    })
}

/// Set learning rate
#[tauri::command]
pub fn emergent_set_learning_rate(
    state: tauri::State<EmergentState>,
    rate: f32,
) -> Result<(), String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    model.learning_rate = rate.clamp(0.0001, 1.0);
    Ok(())
}

/// Set temperature for attention scaling
#[tauri::command]
pub fn emergent_set_temperature(
    state: tauri::State<EmergentState>,
    temperature: f32,
) -> Result<(), String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    model.temperature = temperature.clamp(0.1, 10.0);
    Ok(())
}

/// Start a new session
#[tauri::command]
pub fn emergent_new_session(
    state: tauri::State<EmergentState>,
    session_name: Option<String>,
) -> Result<String, String> {
    let mut session_id = state.session_id.lock().map_err(|e| e.to_string())?;

    let new_id = session_name.unwrap_or_else(|| {
        format!("session_{}", SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis())
    });

    *session_id = new_id.clone();
    Ok(new_id)
}

/// Get current session ID
#[tauri::command]
pub fn emergent_session_id(
    state: tauri::State<EmergentState>,
) -> Result<String, String> {
    let session_id = state.session_id.lock().map_err(|e| e.to_string())?;
    Ok(session_id.clone())
}

/// List all sessions
#[tauri::command]
pub fn emergent_list_sessions(
    state: tauri::State<EmergentState>,
) -> Result<Vec<String>, String> {
    let turn_log = state.turn_log.lock().map_err(|e| e.to_string())?;
    turn_log.list_sessions().map_err(|e| e.to_string())
}

/// Get turn count
#[tauri::command]
pub fn emergent_turn_count(
    state: tauri::State<EmergentState>,
) -> Result<u64, String> {
    let turn_log = state.turn_log.lock().map_err(|e| e.to_string())?;
    Ok(turn_log.count())
}

/// Get list of active concept indices with their token info
#[tauri::command]
pub fn emergent_list_concepts(
    state: tauri::State<EmergentState>,
) -> Result<Vec<ConceptInfo>, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;

    let mut concepts = Vec::new();
    for c in 0..model.next_concept_idx {
        if model.concept_active[c] {
            // Get token strings from indices
            let token_indices = &model.concept_tokens[c];
            let tokens: Vec<String> = token_indices.iter()
                .filter_map(|&idx| {
                    model.vocab.iter()
                        .find(|(_, &v)| v == idx)
                        .map(|(k, _)| k.clone())
                })
                .collect();

            concepts.push(ConceptInfo {
                id: c as u64,
                tokens,
                occurrence_count: 0,  // NeurotransmitterModel doesn't track per-concept occurrence
                embedding_size: emergent_mind::EMBED_DIM,
            });
        }
    }

    Ok(concepts)
}

/// Info about a concept
#[derive(Debug, Serialize, Deserialize)]
pub struct ConceptInfo {
    pub id: u64,
    pub tokens: Vec<String>,
    pub occurrence_count: u64,
    pub embedding_size: usize,
}

/// Get list of active dimensions
#[tauri::command]
pub fn emergent_list_dimensions(
    state: tauri::State<EmergentState>,
) -> Result<Vec<DimensionInfo>, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;

    let mut dimensions = Vec::new();
    for d in 0..model.next_dimension_idx {
        if model.dimension_active[d] {
            dimensions.push(DimensionInfo {
                id: d as u64,
                confidence: 1.0,  // NeurotransmitterModel doesn't track per-dimension confidence
                average_feedback: 0.0,  // NeurotransmitterModel doesn't track this
                usage_count: 0,  // NeurotransmitterModel doesn't track this
                direction_size: STEERING_DIM,
            });
        }
    }

    Ok(dimensions)
}

/// Info about a dimension
#[derive(Debug, Serialize, Deserialize)]
pub struct DimensionInfo {
    pub id: u64,
    pub confidence: f32,
    pub average_feedback: f32,
    pub usage_count: u64,
    pub direction_size: usize,
}

// REMOVED COMMANDS (not supported by NeurotransmitterModel):
// - emergent_prune: NeurotransmitterModel uses fixed-size tensors with masks
// - emergent_orthogonalize: Not implemented in NeurotransmitterModel
// - emergent_set_exploration_rate: NeurotransmitterModel uses temperature instead

/// Get model hyperparameters
#[tauri::command]
pub fn emergent_get_hyperparameters(
    state: tauri::State<EmergentState>,
) -> Result<HyperparametersResponse, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;

    Ok(HyperparametersResponse {
        learning_rate: model.learning_rate,
        temperature: model.temperature,
    })
}

/// Hyperparameters response
#[derive(Debug, Serialize, Deserialize)]
pub struct HyperparametersResponse {
    pub learning_rate: f32,
    pub temperature: f32,
}

/// Get vocabulary info
#[tauri::command]
pub fn emergent_vocab_info(
    state: tauri::State<EmergentState>,
) -> Result<VocabInfo, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;

    Ok(VocabInfo {
        size: model.vocab.len(),
        max_size: MAX_VOCAB,
        utilization: model.vocab.len() as f32 / MAX_VOCAB as f32,
    })
}

/// Vocabulary info
#[derive(Debug, Serialize, Deserialize)]
pub struct VocabInfo {
    pub size: usize,
    pub max_size: usize,
    pub utilization: f32,
}

/// Forward pass with raw token indices (for advanced use)
#[tauri::command]
pub fn emergent_forward_tokens(
    state: tauri::State<EmergentState>,
    token_indices: Vec<usize>,
) -> Result<SteeringResponse, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let steering = model.forward(&token_indices);
    Ok(steering.into())
}

// DETAILED EMBEDDING RETRIEVAL FOR VISUALIZATION

/// Concept embedding data for visualization
#[derive(Clone, serde::Serialize)]
pub struct ConceptEmbeddingData {
    pub id: usize,
    pub bigram: String,
    pub embedding: Vec<f32>,
    pub strength: f32,
    pub active: bool,
}

/// Dimension vector data for visualization
#[derive(Clone, serde::Serialize)]
pub struct DimensionVectorData {
    pub id: usize,
    pub vector: Vec<f32>,
    pub utility: f32,
    pub active: bool,
}

/// Connection weight data for visualization (sparse representation)
#[derive(Clone, serde::Serialize)]
pub struct ConnectionWeightData {
    pub concept_id: usize,
    pub dimension_id: usize,
    pub weight: f32,
}

/// Steering vector data for visualization
#[derive(Clone, serde::Serialize)]
pub struct SteeringVectorData {
    pub values: Vec<f32>,
    pub confidence: f32,
    pub source: String,
}

/// Get concept embeddings for visualization
/// If show_all is true, shows first N slots (even zeros). Otherwise shows only active.
#[tauri::command]
pub fn emergent_get_concept_embeddings(
    state: tauri::State<EmergentState>,
    show_all: Option<bool>,
) -> Result<Vec<ConceptEmbeddingData>, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let stats = model.stats();

    let mut result = Vec::new();

    // If show_all, show first 64 concept slots to see the structure
    // Otherwise show only active concepts
    let count = if show_all.unwrap_or(false) {
        std::cmp::min(64, emergent_mind::MAX_CONCEPTS)
    } else if stats.concept_count > 0 {
        stats.concept_count
    } else {
        // Even if no concepts learned, show first 8 slots so user sees the structure
        8
    };

    for c in 0..count {
        // Get bigram from vocab (if available)
        let bigram = model.vocab.iter()
            .find(|(_, &idx)| idx == c)
            .map(|(word, _)| word.clone())
            .unwrap_or_else(|| format!("C{}", c));

        // Get embedding values
        let mut embedding = Vec::with_capacity(emergent_mind::EMBED_DIM);
        for d in 0..emergent_mind::EMBED_DIM {
            embedding.push(model.concept_embeddings[[c, d]]);
        }

        // Calculate strength as L2 norm
        let strength: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();

        result.push(ConceptEmbeddingData {
            id: c,
            bigram,
            embedding,
            strength,
            active: c < stats.concept_count && model.concept_active[c],
        });
    }

    Ok(result)
}

/// Get dimension vectors for visualization
/// If show_all is true, shows first N slots. Otherwise shows only active.
#[tauri::command]
pub fn emergent_get_dimension_vectors(
    state: tauri::State<EmergentState>,
    show_all: Option<bool>,
) -> Result<Vec<DimensionVectorData>, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let stats = model.stats();

    let mut result = Vec::new();

    // If show_all, show first 32 dimension slots
    // Otherwise show only active dimensions (min 4 to see structure)
    let count = if show_all.unwrap_or(false) {
        std::cmp::min(32, emergent_mind::MAX_DIMENSIONS)
    } else if stats.dimension_count > 0 {
        stats.dimension_count
    } else {
        // Show at least 4 slots so user sees the structure
        4
    };

    for d in 0..count {
        let mut vector = Vec::with_capacity(emergent_mind::STEERING_DIM);
        for s in 0..emergent_mind::STEERING_DIM {
            vector.push(model.dimension_vectors[[d, s]]);
        }

        // Calculate utility as L2 norm
        let utility: f32 = vector.iter().map(|x| x * x).sum::<f32>().sqrt();

        result.push(DimensionVectorData {
            id: d,
            vector,
            utility,
            active: d < stats.dimension_count && model.dimension_active[d],
        });
    }

    Ok(result)
}

/// Get connection weights for visualization
/// Returns ALL connections in the visible range (not just non-zero) so user sees structure
#[tauri::command]
pub fn emergent_get_connection_weights(
    state: tauri::State<EmergentState>,
    show_all: Option<bool>,
) -> Result<Vec<ConnectionWeightData>, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let stats = model.stats();

    let mut result = Vec::new();

    // Determine range to show
    let concept_count = if show_all.unwrap_or(false) {
        std::cmp::min(64, emergent_mind::MAX_CONCEPTS)
    } else if stats.concept_count > 0 {
        stats.concept_count
    } else {
        8
    };

    let dim_count = if show_all.unwrap_or(false) {
        std::cmp::min(32, emergent_mind::MAX_DIMENSIONS)
    } else if stats.dimension_count > 0 {
        stats.dimension_count
    } else {
        4
    };

    // Return ALL connections in range so the user sees the full matrix structure
    for c in 0..concept_count {
        for d in 0..dim_count {
            let weight = model.connections[[c, d]];
            result.push(ConnectionWeightData {
                concept_id: c,
                dimension_id: d,
                weight,
            });
        }
    }

    Ok(result)
}

/// Read a genotype JSON file from docs/65th-mind/
/// Whitelisted filenames only to prevent path traversal
#[tauri::command]
pub fn read_genotype_json(filename: String) -> Result<String, String> {
    const ALLOWED: &[&str] = &[
        "GENOTYPE_AUDIT.json",
        "GENOTYPE_AUDIT_V2.json",
        "GENOTYPE_AUDIT_V3.json",
        "GENOTYPE_AUDIT_FINAL.json",
        "GENOTYPE_FEATURES.json",
        "GENOTYPE_MATRIX.json",
    ];
    if !ALLOWED.contains(&filename.as_str()) {
        return Err(format!("File not allowed: {}", filename));
    }
    // Resolve relative to the project root (where Cargo.toml lives)
    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop(); // src-tauri -> project root
    path.push("docs/65th-mind");
    path.push(&filename);
    std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read {}: {}", filename, e))
}

/// Get current steering vector for visualization
/// Computes a forward pass with a test prompt to show the current state
#[tauri::command]
pub fn emergent_get_steering_vector(
    state: tauri::State<EmergentState>,
) -> Result<SteeringVectorData, String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    let stats = model.stats();

    // If model has learned something, compute a forward pass with test prompt
    if stats.concept_count > 0 {
        let token_indices = model.tokenize("test query");
        let steering = model.forward(&token_indices);
        Ok(SteeringVectorData {
            values: steering.values.to_vec(),
            confidence: steering.confidence,
            source: format!("forward_pass ({}c, {}d active)",
                steering.active_concepts.len(),
                steering.active_dimensions.len()),
        })
    } else {
        // Fresh model - return zeros but still show the 256-dim structure
        Ok(SteeringVectorData {
            values: vec![0.0f32; emergent_mind::STEERING_DIM],
            confidence: 0.0,
            source: "empty_model".to_string(),
        })
    }
}
