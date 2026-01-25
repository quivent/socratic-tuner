//! Tauri commands for Signal Competition framework
//!
//! Exposes the signal competition system to the frontend for:
//! - Creating competitions with all predictors
//! - Recording turns with KV cache and outcomes
//! - Running evaluation across all predictors
//! - Generating comparison reports

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

use crate::signals::KVCache;
use crate::signals_competition::{
    LabelSource, LearningOutcome, PredictorEvaluation, SignalCompetition,
};

/// State for signal competition management
pub struct CompetitionState {
    pub competition: Mutex<SignalCompetition>,
}

impl CompetitionState {
    /// Create a new CompetitionState with all predictors
    pub fn new() -> Self {
        Self {
            competition: Mutex::new(SignalCompetition::new().with_all_predictors()),
        }
    }
}

impl Default for CompetitionState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// REQUEST/RESPONSE TYPES
// =============================================================================

/// Input for recording a competition turn
#[derive(Debug, Clone, Deserialize)]
pub struct RecordTurnInput {
    /// Current KV cache state
    pub kv_cache: KVCache,
    /// Previous KV cache state (optional, for delta computation)
    pub prev_kv_cache: Option<KVCache>,
    /// Learning outcome for this turn
    pub outcome: LearningOutcomeInput,
}

/// Input format for learning outcome (frontend-friendly)
#[derive(Debug, Clone, Deserialize)]
pub struct LearningOutcomeInput {
    /// Turn identifier
    pub turn_id: String,
    /// Was this a learning moment?
    pub is_learning_moment: bool,
    /// Confidence in the label (0-1)
    pub label_confidence: f64,
    /// How the label was determined
    pub label_source: LabelSourceInput,
    /// Optional quantitative learning magnitude
    pub learning_magnitude: Option<f64>,
}

/// Input format for label source (frontend-friendly)
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum LabelSourceInput {
    #[serde(rename = "perplexity_delta")]
    PerplexityDelta {
        before: f64,
        after: f64,
        threshold: f64,
    },
    #[serde(rename = "capability_gain")]
    CapabilityGain { test_name: String },
    #[serde(rename = "human_label")]
    HumanLabel { annotator: String },
    #[serde(rename = "behavioral_change")]
    BehavioralChange { metric: String, delta: f64 },
    #[serde(rename = "composite")]
    Composite { sources: Vec<String> },
}

impl From<LabelSourceInput> for LabelSource {
    fn from(input: LabelSourceInput) -> Self {
        match input {
            LabelSourceInput::PerplexityDelta {
                before,
                after,
                threshold,
            } => LabelSource::PerplexityDelta {
                before,
                after,
                threshold,
            },
            LabelSourceInput::CapabilityGain { test_name } => {
                LabelSource::CapabilityGain { test_name }
            }
            LabelSourceInput::HumanLabel { annotator } => LabelSource::HumanLabel { annotator },
            LabelSourceInput::BehavioralChange { metric, delta } => {
                LabelSource::BehavioralChange { metric, delta }
            }
            LabelSourceInput::Composite { sources } => LabelSource::Composite { sources },
        }
    }
}

impl From<LearningOutcomeInput> for LearningOutcome {
    fn from(input: LearningOutcomeInput) -> Self {
        Self {
            turn_id: input.turn_id,
            is_learning_moment: input.is_learning_moment,
            label_confidence: input.label_confidence,
            label_source: input.label_source.into(),
            learning_magnitude: input.learning_magnitude,
        }
    }
}

/// Competition status response
#[derive(Debug, Clone, Serialize)]
pub struct CompetitionStatus {
    /// Number of predictors in competition
    pub predictor_count: usize,
    /// Number of recorded turns
    pub turn_count: usize,
    /// Predictor names
    pub predictor_names: Vec<String>,
}

/// Evaluation results response
#[derive(Debug, Clone, Serialize)]
pub struct EvaluationResults {
    /// Results for each predictor, sorted by AUC-ROC descending
    pub evaluations: Vec<PredictorEvaluation>,
    /// Total number of turns evaluated
    pub turn_count: usize,
}

// =============================================================================
// TAURI COMMANDS
// =============================================================================

/// Create a new competition with all predictors
///
/// Resets any existing competition state.
#[tauri::command]
pub fn competition_create(state: State<CompetitionState>) -> Result<CompetitionStatus, String> {
    let mut competition = state
        .competition
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    // Reset to a new competition with all predictors
    *competition = SignalCompetition::new().with_all_predictors();

    // Get predictor names by evaluating empty competition
    let predictor_names = vec![
        "biological".to_string(),
        "information".to_string(),
        "thermodynamic".to_string(),
        "topological".to_string(),
        "architectural".to_string(),
    ];

    Ok(CompetitionStatus {
        predictor_count: 5,
        turn_count: 0,
        predictor_names,
    })
}

/// Record a turn with KV cache and learning outcome
///
/// All predictors will generate predictions from the KV cache state.
#[tauri::command]
pub fn competition_record(
    state: State<CompetitionState>,
    kv_cache: KVCache,
    prev_kv_cache: Option<KVCache>,
    outcome: LearningOutcomeInput,
) -> Result<CompetitionStatus, String> {
    let mut competition = state
        .competition
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    // Convert input to domain types and record
    let learning_outcome: LearningOutcome = outcome.into();
    competition.record(&kv_cache, prev_kv_cache.as_ref(), learning_outcome);

    // Return updated status
    let evals = competition.evaluate();
    let predictor_names: Vec<String> = evals.iter().map(|e| e.predictor_name.clone()).collect();
    let turn_count = if !evals.is_empty() {
        evals[0].predictions.len()
    } else {
        0
    };

    Ok(CompetitionStatus {
        predictor_count: evals.len(),
        turn_count,
        predictor_names,
    })
}

/// Run evaluation across all predictors
///
/// Returns metrics for each predictor including AUC-ROC, accuracy, precision, recall, F1.
#[tauri::command]
pub fn competition_evaluate(state: State<CompetitionState>) -> Result<EvaluationResults, String> {
    let competition = state
        .competition
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    let mut evaluations = competition.evaluate();

    // Sort by AUC-ROC descending
    evaluations.sort_by(|a, b| {
        b.auc_roc
            .partial_cmp(&a.auc_roc)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let turn_count = if !evaluations.is_empty() {
        evaluations[0].predictions.len()
    } else {
        0
    };

    Ok(EvaluationResults {
        evaluations,
        turn_count,
    })
}

/// Generate text report comparing all predictors
///
/// Returns a formatted markdown table with rankings.
#[tauri::command]
pub fn competition_report(state: State<CompetitionState>) -> Result<String, String> {
    let competition = state
        .competition
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    Ok(competition.report())
}

/// Get the name of the best predictor by AUC-ROC
///
/// Returns None if no turns have been recorded.
#[tauri::command]
pub fn competition_best(state: State<CompetitionState>) -> Result<Option<String>, String> {
    let competition = state
        .competition
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    Ok(competition.best_by_auc())
}

/// Clear competition state and start fresh
///
/// Keeps the same predictors but removes all recorded turns.
#[tauri::command]
pub fn competition_clear(state: State<CompetitionState>) -> Result<CompetitionStatus, String> {
    let mut competition = state
        .competition
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    // Reset to a new competition with all predictors
    *competition = SignalCompetition::new().with_all_predictors();

    let predictor_names = vec![
        "biological".to_string(),
        "information".to_string(),
        "thermodynamic".to_string(),
        "topological".to_string(),
        "architectural".to_string(),
    ];

    Ok(CompetitionStatus {
        predictor_count: 5,
        turn_count: 0,
        predictor_names,
    })
}

/// Get current competition status without running evaluation
#[tauri::command]
pub fn competition_status(state: State<CompetitionState>) -> Result<CompetitionStatus, String> {
    let competition = state
        .competition
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    let evals = competition.evaluate();
    let predictor_names: Vec<String> = if !evals.is_empty() {
        evals.iter().map(|e| e.predictor_name.clone()).collect()
    } else {
        vec![
            "biological".to_string(),
            "information".to_string(),
            "thermodynamic".to_string(),
            "topological".to_string(),
            "architectural".to_string(),
        ]
    };

    let turn_count = if !evals.is_empty() {
        evals[0].predictions.len()
    } else {
        0
    };

    Ok(CompetitionStatus {
        predictor_count: predictor_names.len(),
        turn_count,
        predictor_names,
    })
}
