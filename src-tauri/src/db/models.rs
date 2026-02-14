//! Database model types
//!
//! All data structures stored in the experiment tracking database.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Signal data for a single token during generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenSignal {
    pub token_idx: i32,
    pub gaba_score: f64,
    pub dopamine_score: f64,
    pub ne_score: f64,
    pub glutamate_score: f64,
    pub ach_score: f64,
}

/// Aggregated signals for a turn
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnSignals {
    pub turn_idx: i32,
    pub gaba_mean: f64,
    pub dopamine_peak: f64,
    pub ne_mean: f64,
    pub ach_peak: f64,
    pub glutamate_mean: f64,
    pub serotonin_score: f64,
    pub consolidation_weight: f64,
}

/// Experiment record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub id: String,
    pub name: String,
    pub description: String,
    pub experiment_type: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub config: String,
    pub results: Option<String>,
}

/// Discourse (conversation session)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Discourse {
    pub id: String,
    pub experiment_id: Option<String>,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub total_turns: i32,
    pub total_delta: f64,
    pub adapter_path: Option<String>,
    pub cache_path: Option<String>,
}

/// Turn within a discourse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Turn {
    pub id: String,
    pub discourse_id: String,
    pub turn_idx: i32,
    pub user_prompt: String,
    pub model_response: String,
    pub signals: TurnSignals,
    pub layer_distribution: String,
    pub delta: f64,
    pub created_at: DateTime<Utc>,
    pub mind_id: Option<String>,
    pub mind_name: Option<String>,
}

/// LoRA adapter record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Adapter {
    pub id: String,
    pub name: String,
    pub path: String,
    pub discourse_id: Option<String>,
    pub parent_id: Option<String>,
    pub turn_count: i32,
    pub total_delta: f64,
    pub created_at: DateTime<Utc>,
    pub notes: Option<String>,
}

/// Experiment statistics aggregate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentStats {
    pub discourse_count: i32,
    pub total_turns: i32,
    pub total_delta: f64,
}

/// Parameters for adding a turn to a discourse
#[derive(Debug, Clone)]
pub struct TurnData<'a> {
    pub discourse_id: &'a str,
    pub turn_idx: i32,
    pub user_prompt: &'a str,
    pub model_response: &'a str,
    pub signals: &'a TurnSignals,
    pub layer_distribution: &'a str,
    pub delta: f64,
    pub mind_id: Option<&'a str>,
    pub mind_name: Option<&'a str>,
}

/// Parameters for creating an adapter
#[derive(Debug, Clone)]
pub struct AdapterParams<'a> {
    pub name: &'a str,
    pub path: &'a str,
    pub discourse_id: Option<&'a str>,
    pub parent_id: Option<&'a str>,
    pub turn_count: i32,
    pub total_delta: f64,
    pub notes: Option<&'a str>,
}

/// Routing history record for mind routing learning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingRecord {
    pub id: String,
    pub query: String,
    pub query_embedding: Option<[f32; 32]>,
    pub selected_minds: Vec<String>,
    pub da_signal: Option<f64>,
    pub user_rating: Option<i32>,
    pub created_at: DateTime<Utc>,
}

/// Mind category for grouping minds in the UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindCategory {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i32,
}

/// Sub-specialty within a category
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindSubSpecialty {
    pub id: String,
    pub category_id: String,
    pub name: String,
    pub description: String,
    pub sort_order: i32,
}

/// Score for a mind on a sub-specialty
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindSpecialtyScore {
    pub mind_slug: String,
    pub specialty_id: String,
    pub score: f64,
}

// ============================================================================
// Epistemological Tensions: Cross-Evaluation and Frontier Detection
// ============================================================================

/// A single cross-evaluation: one mind scoring another on a specialty
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossEvaluation {
    pub evaluator_slug: String,
    pub evaluated_slug: String,
    pub specialty_id: String,
    pub score: f64,
    pub confidence: f64,
}

/// Aggregated variance statistics for a specialty across all evaluators
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialtyVariance {
    pub specialty_id: String,
    pub mean_score: f64,
    pub variance: f64,
    pub min_score: f64,
    pub max_score: f64,
    pub evaluator_count: i32,
}

/// A frontier zone: high-variance specialty with the top evaluators who disagree most
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontierZone {
    pub specialty_id: String,
    pub variance: f64,
    pub top_evaluators: Vec<(String, f64)>,
}

// ============================================================================
// Strange Loops: Emergent Identity (The 65th Mind)
// ============================================================================

/// The 65th Mind - emergent identity state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentIdentity {
    pub training_progress: f64,
    pub total_sessions: i32,
    pub active_dimensions: i32,
    pub novel_dimensions: i32,
    pub cross_talk_score: f64,
    pub last_updated: String,
    pub created_at: String,
}

/// Emergent specialty score - what the 65th mind is becoming
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentSpecialtyScore {
    pub specialty_id: String,
    pub score: f64,
    pub delta: f64,
    pub is_novel: bool,
    pub first_emerged_at: Option<String>,
    pub last_updated: String,
}

/// Historical snapshot for progress visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentHistorySnapshot {
    pub id: i64,
    pub session_number: i32,
    pub training_progress: f64,
    pub active_dimensions: i32,
    pub cross_talk_score: f64,
    pub snapshot_at: String,
}

/// Dimensional activation state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentDimensionalState {
    pub dimension_id: String,
    pub activation: f64,
    pub expected_activation: f64,
    pub is_surprising: bool,
    pub last_updated: String,
}

/// Frontier zone - high-variance specialty = training opportunity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentFrontierZone {
    pub specialty_id: String,
    pub variance: f64,
    pub is_frontier: bool,
    pub last_calculated: String,
}

/// Complete emergent state for the Strange Loops UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentState {
    pub identity: EmergentIdentity,
    pub specialties: Vec<EmergentSpecialtyScore>,
    pub dimensions: Vec<EmergentDimensionalState>,
    pub frontier_zones: Vec<EmergentFrontierZone>,
    pub settled_knowledge: Vec<String>,
}
