//! Emergent Identity Model Commands
//!
//! Tauri commands for interacting with the emergent identity model.

use crate::emergent::model::{DaSignal, EmergentIdentityModel};
use crate::emergent::storage::{EmergentStorage, TurnRecord};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// State for the emergent identity model
pub struct EmergentState {
    /// The model
    pub model: Mutex<EmergentIdentityModel>,
    /// Storage backend
    pub storage: Mutex<EmergentStorage>,
    /// Current session ID
    pub session_id: Mutex<String>,
}

impl EmergentState {
    /// Create new emergent state
    pub fn new(data_dir: &str) -> Self {
        let db_path = format!("{}/emergent_identity.db", data_dir);
        let storage = EmergentStorage::open(&db_path)
            .expect("Failed to open emergent storage");

        // Try to load existing model or create new one
        let model = storage.load_model().unwrap_or_else(|_| {
            EmergentIdentityModel::new(64) // Default steering size
        });

        let session_id = format!("session_{}", SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis());

        Self {
            model: Mutex::new(model),
            storage: Mutex::new(storage),
            session_id: Mutex::new(session_id),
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

/// Response for model statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct StatsResponse {
    pub concept_count: usize,
    pub dimension_count: usize,
    pub connection_count: usize,
    pub interaction_count: usize,
    pub turn_count: u64,
    pub steering_size: usize,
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
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let steering = model.forward(&prompt);

    Ok(SteeringResponse {
        values: steering.values,
        confidence: steering.confidence,
        active_concepts: steering.active_concepts.len(),
        active_dimensions: steering.active_dimensions.len(),
    })
}

/// Process a turn (forward + backward pass)
#[tauri::command]
pub fn emergent_turn(
    state: tauri::State<EmergentState>,
    input: TurnInput,
) -> Result<SteeringResponse, String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    let storage = state.storage.lock().map_err(|e| e.to_string())?;
    let session_id = state.session_id.lock().map_err(|e| e.to_string())?;

    let da = DaSignal::new(
        input.quality,
        input.novelty.unwrap_or(input.quality * 0.8),
        input.coherence.unwrap_or(input.quality),
    );

    let steering = model.process_turn(&input.prompt, da);

    // Record turn
    let turn_record = TurnRecord {
        id: model.turn_count,
        prompt: input.prompt,
        da_signal: da,
        steering: steering.values.clone(),
        active_concepts: steering.active_concepts.iter().map(|c| c.0).collect(),
        active_dimensions: steering.active_dimensions.iter().map(|d| d.0).collect(),
        timestamp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64,
        session_id: session_id.clone(),
    };

    storage.save_turn(&turn_record).map_err(|e| e.to_string())?;

    Ok(SteeringResponse {
        values: steering.values,
        confidence: steering.confidence,
        active_concepts: steering.active_concepts.len(),
        active_dimensions: steering.active_dimensions.len(),
    })
}

/// Process a turn with binary feedback (thumbs up/down)
#[tauri::command]
pub fn emergent_turn_binary(
    state: tauri::State<EmergentState>,
    prompt: String,
    positive: bool,
) -> Result<SteeringResponse, String> {
    let da = DaSignal::from_binary(positive);

    emergent_turn(state, TurnInput {
        prompt,
        quality: da.quality,
        novelty: Some(da.novelty),
        coherence: Some(da.coherence),
    })
}

/// Process a turn with 1-5 rating
#[tauri::command]
pub fn emergent_turn_rated(
    state: tauri::State<EmergentState>,
    prompt: String,
    rating: u8,
) -> Result<SteeringResponse, String> {
    let da = DaSignal::from_rating(rating);

    emergent_turn(state, TurnInput {
        prompt,
        quality: da.quality,
        novelty: Some(da.novelty),
        coherence: Some(da.coherence),
    })
}

/// Get model statistics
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
        interaction_count: stats.interaction_count,
        turn_count: stats.turn_count,
        steering_size: stats.steering_size,
    })
}

/// Save model state to storage
#[tauri::command]
pub fn emergent_save(
    state: tauri::State<EmergentState>,
) -> Result<(), String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;
    let storage = state.storage.lock().map_err(|e| e.to_string())?;

    storage.save_model(&model).map_err(|e| e.to_string())
}

/// Reset model (replay all turns through fresh model)
#[tauri::command]
pub fn emergent_replay(
    state: tauri::State<EmergentState>,
) -> Result<StatsResponse, String> {
    let storage = state.storage.lock().map_err(|e| e.to_string())?;
    let new_model = storage.replay_all().map_err(|e| e.to_string())?;

    let stats = new_model.stats();

    // Replace model
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    *model = new_model;

    Ok(StatsResponse {
        concept_count: stats.concept_count,
        dimension_count: stats.dimension_count,
        connection_count: stats.connection_count,
        interaction_count: stats.interaction_count,
        turn_count: stats.turn_count,
        steering_size: stats.steering_size,
    })
}

/// Reset model to empty state
#[tauri::command]
pub fn emergent_reset(
    state: tauri::State<EmergentState>,
    steering_size: Option<usize>,
) -> Result<(), String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    let size = steering_size.unwrap_or(model.steering_size);
    *model = EmergentIdentityModel::new(size);
    Ok(())
}

/// Prune low-utility dimensions
#[tauri::command]
pub fn emergent_prune(
    state: tauri::State<EmergentState>,
) -> Result<usize, String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    let before = model.dimensions.len();
    model.prune_dimensions();
    let after = model.dimensions.len();
    Ok(before - after)
}

/// Orthogonalize dimensions to reduce redundancy
#[tauri::command]
pub fn emergent_orthogonalize(
    state: tauri::State<EmergentState>,
) -> Result<(), String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    model.orthogonalize();
    Ok(())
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

/// Set exploration rate
#[tauri::command]
pub fn emergent_set_exploration_rate(
    state: tauri::State<EmergentState>,
    rate: f32,
) -> Result<(), String> {
    let mut model = state.model.lock().map_err(|e| e.to_string())?;
    model.exploration_rate = rate.clamp(0.0, 1.0);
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
    let storage = state.storage.lock().map_err(|e| e.to_string())?;
    storage.list_sessions().map_err(|e| e.to_string())
}

/// Get turn count
#[tauri::command]
pub fn emergent_turn_count(
    state: tauri::State<EmergentState>,
) -> Result<u64, String> {
    let storage = state.storage.lock().map_err(|e| e.to_string())?;
    storage.turn_count().map_err(|e| e.to_string())
}

/// Get list of emerged concepts
#[tauri::command]
pub fn emergent_list_concepts(
    state: tauri::State<EmergentState>,
) -> Result<Vec<ConceptInfo>, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;

    let concepts: Vec<ConceptInfo> = model.concepts
        .values()
        .map(|c| ConceptInfo {
            id: c.id.0,
            tokens: c.core_tokens.clone(),
            occurrence_count: c.occurrence_count,
            embedding_size: c.embedding.len(),
        })
        .collect();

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

/// Get list of emerged dimensions
#[tauri::command]
pub fn emergent_list_dimensions(
    state: tauri::State<EmergentState>,
) -> Result<Vec<DimensionInfo>, String> {
    let model = state.model.lock().map_err(|e| e.to_string())?;

    let dimensions: Vec<DimensionInfo> = model.dimensions
        .values()
        .map(|d| DimensionInfo {
            id: d.id.0,
            confidence: d.confidence,
            average_da: d.average_da,
            usage_count: d.usage_count,
            direction_size: d.direction.len(),
        })
        .collect();

    Ok(dimensions)
}

/// Info about a dimension
#[derive(Debug, Serialize, Deserialize)]
pub struct DimensionInfo {
    pub id: u64,
    pub confidence: f32,
    pub average_da: f32,
    pub usage_count: u64,
    pub direction_size: usize,
}
