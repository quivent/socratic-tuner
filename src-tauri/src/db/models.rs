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
