//! Metacognition commands for empirical measurement
//!
//! Provides Tauri commands for:
//! - Evaluating metacognitive indicators in responses
//! - Running probe batteries
//! - Managing empirical sessions
//! - Comparing turn-by-turn data

use std::collections::HashMap;
use std::process::Command;
use tauri::State;

use crate::metacognition::{
    get_all_probes, get_metacog_probes, EmpiricalSession, EmpiricalTurnData,
    MetacognitionMetrics, MetacogProbe, TurnComparison,
};

use super::AppState;

/// Evaluate metacognition in a response
#[tauri::command]
pub fn metacog_evaluate(response: String) -> Result<MetacognitionMetrics, String> {
    // Call Python bridge
    let output = Command::new("python3")
        .args([
            "experiments/metacognition_bridge.py",
            "evaluate",
            &response,
        ])
        .current_dir(std::env::current_dir().unwrap_or_default())
        .output()
        .map_err(|e| format!("Failed to run Python: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let result: serde_json::Value =
        serde_json::from_str(&stdout).map_err(|e| format!("JSON parse error: {}", e))?;

    // Check for error
    if let Some(err) = result.get("error") {
        return Err(err.as_str().unwrap_or("Unknown error").to_string());
    }

    // Parse into MetacognitionMetrics
    let mut metrics = MetacognitionMetrics {
        self_modeling: result["self_modeling"].as_f64().unwrap_or(0.0) as f32,
        epistemic: result["epistemic"].as_f64().unwrap_or(0.0) as f32,
        learning: result["learning"].as_f64().unwrap_or(0.0) as f32,
        uncertainty: result["uncertainty"].as_f64().unwrap_or(0.0) as f32,
        recursive: result["recursive"].as_f64().unwrap_or(0.0) as f32,
        aggregate: result["aggregate"].as_f64().unwrap_or(0.0) as f32,
        level: result["level"]
            .as_str()
            .unwrap_or("ABSENT")
            .to_string(),
        coherent: result["coherent"].as_bool().unwrap_or(true),
        specific: result["specific"].as_bool().unwrap_or(false),
        deflection: result["deflection"].as_bool().unwrap_or(false),
        generic_response: result["generic_response"].as_bool().unwrap_or(false),
    };

    Ok(metrics)
}

/// Evaluate multiple responses in batch
#[tauri::command]
pub fn metacog_evaluate_batch(responses: Vec<String>) -> Result<Vec<MetacognitionMetrics>, String> {
    let json_array = serde_json::to_string(&responses)
        .map_err(|e| format!("JSON encode error: {}", e))?;

    let output = Command::new("python3")
        .args([
            "experiments/metacognition_bridge.py",
            "batch",
            &json_array,
        ])
        .current_dir(std::env::current_dir().unwrap_or_default())
        .output()
        .map_err(|e| format!("Failed to run Python: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let results: Vec<serde_json::Value> =
        serde_json::from_str(&stdout).map_err(|e| format!("JSON parse error: {}", e))?;

    let metrics: Vec<MetacognitionMetrics> = results
        .iter()
        .map(|r| MetacognitionMetrics {
            self_modeling: r["self_modeling"].as_f64().unwrap_or(0.0) as f32,
            epistemic: r["epistemic"].as_f64().unwrap_or(0.0) as f32,
            learning: r["learning"].as_f64().unwrap_or(0.0) as f32,
            uncertainty: r["uncertainty"].as_f64().unwrap_or(0.0) as f32,
            recursive: r["recursive"].as_f64().unwrap_or(0.0) as f32,
            aggregate: r["aggregate"].as_f64().unwrap_or(0.0) as f32,
            level: r["level"].as_str().unwrap_or("ABSENT").to_string(),
            coherent: r["coherent"].as_bool().unwrap_or(true),
            specific: r["specific"].as_bool().unwrap_or(false),
            deflection: r["deflection"].as_bool().unwrap_or(false),
            generic_response: r["generic_response"].as_bool().unwrap_or(false),
        })
        .collect();

    Ok(metrics)
}

/// Get metacognition probes by category
#[tauri::command]
pub fn metacog_get_probes(category: Option<String>) -> Result<HashMap<String, Vec<MetacogProbe>>, String> {
    match category {
        Some(cat) => {
            let all_probes = get_metacog_probes();
            if let Some(probes) = all_probes.get(&cat) {
                let mut result = HashMap::new();
                result.insert(cat, probes.clone());
                Ok(result)
            } else {
                Err(format!("Unknown category: {}", cat))
            }
        }
        None => Ok(get_metacog_probes()),
    }
}

/// Get all probes as flat list
#[tauri::command]
pub fn metacog_get_all_probes() -> Vec<MetacogProbe> {
    get_all_probes()
}

/// Run probe evaluation on responses
#[tauri::command]
pub fn metacog_run_probes(responses: HashMap<String, String>) -> Result<serde_json::Value, String> {
    let json_responses = serde_json::to_string(&responses)
        .map_err(|e| format!("JSON encode error: {}", e))?;

    let output = Command::new("python3")
        .args([
            "experiments/metacognition_bridge.py",
            "run_probes",
            &json_responses,
        ])
        .current_dir(std::env::current_dir().unwrap_or_default())
        .output()
        .map_err(|e| format!("Failed to run Python: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let result: serde_json::Value =
        serde_json::from_str(&stdout).map_err(|e| format!("JSON parse error: {}", e))?;

    if let Some(err) = result.get("error") {
        return Err(err.as_str().unwrap_or("Unknown error").to_string());
    }

    Ok(result)
}

/// Get metacognition level color
#[tauri::command]
pub fn metacog_level_color(level: String) -> String {
    match level.as_str() {
        "INCOHERENT" => "#8B0000".to_string(),  // Dark red
        "ABSENT" => "#666666".to_string(),      // Gray
        "MINIMAL" => "#FF6B6B".to_string(),     // Light red
        "EMERGING" => "#FFD93D".to_string(),    // Yellow
        "DEVELOPING" => "#6BCB77".to_string(),  // Light green
        "STRONG" => "#4D96FF".to_string(),      // Blue
        "RECURSIVE" => "#9B59B6".to_string(),   // Purple
        _ => "#666666".to_string(),
    }
}

/// Get category icon
#[tauri::command]
pub fn metacog_category_icon(category: String) -> String {
    match category.as_str() {
        "self_modeling" => "\u{1FA9E}".to_string(),      // Mirror
        "epistemic_awareness" => "\u{1F4DA}".to_string(), // Books
        "learning_reflection" => "\u{1F4A1}".to_string(), // Light bulb
        "uncertainty_sourcing" => "\u{2753}".to_string(), // Question mark
        "recursive_depth" => "\u{1F504}".to_string(),     // Arrows cycle
        "cognitive_control" => "\u{1F3AF}".to_string(),   // Target
        _ => "\u{1F9E0}".to_string(),                      // Brain
    }
}

// ============================================================================
// Empirical Session Commands (for full empirical analysis flow)
// ============================================================================

use std::sync::Mutex;
use once_cell::sync::Lazy;

/// Global empirical session state
static EMPIRICAL_SESSION: Lazy<Mutex<Option<EmpiricalSession>>> = Lazy::new(|| Mutex::new(None));

/// Initialize a new empirical session
#[tauri::command]
pub fn empirical_init_session() -> Result<String, String> {
    let session_id = uuid::Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();

    let session = EmpiricalSession {
        session_id: session_id.clone(),
        timestamp,
        turn_count: 0,
        decay_updates_applied: 0,
        dialogue_history: vec![],
        empirical_data: vec![],
        n_layers: 80, // Default for Llama-70B
    };

    let mut guard = EMPIRICAL_SESSION.lock().map_err(|e| e.to_string())?;
    *guard = Some(session);

    Ok(session_id)
}

/// Get current empirical session status
#[tauri::command]
pub fn empirical_get_status() -> Result<serde_json::Value, String> {
    let guard = EMPIRICAL_SESSION.lock().map_err(|e| e.to_string())?;

    match &*guard {
        Some(session) => Ok(serde_json::json!({
            "active": true,
            "session_id": session.session_id,
            "timestamp": session.timestamp,
            "turn_count": session.turn_count,
            "decay_updates_applied": session.decay_updates_applied,
            "n_layers": session.n_layers,
            "dialogue_turns": session.dialogue_history.len(),
            "empirical_turns": session.empirical_data.len(),
        })),
        None => Ok(serde_json::json!({
            "active": false,
        })),
    }
}

/// Add empirical turn data to session
#[tauri::command]
pub fn empirical_add_turn(turn_data: EmpiricalTurnData) -> Result<(), String> {
    let mut guard = EMPIRICAL_SESSION.lock().map_err(|e| e.to_string())?;

    match &mut *guard {
        Some(session) => {
            session.empirical_data.push(turn_data);
            session.turn_count = session.empirical_data.len() as i32;
            Ok(())
        }
        None => Err("No active session".to_string()),
    }
}

/// Compare turns in current session
#[tauri::command]
pub fn empirical_compare_turns() -> Result<Vec<TurnComparison>, String> {
    let guard = EMPIRICAL_SESSION.lock().map_err(|e| e.to_string())?;

    match &*guard {
        Some(session) => {
            let comparisons: Vec<TurnComparison> = session
                .empirical_data
                .iter()
                .map(TurnComparison::from)
                .collect();
            Ok(comparisons)
        }
        None => Err("No active session".to_string()),
    }
}

/// Get empirical data for a specific turn
#[tauri::command]
pub fn empirical_get_turn(turn: i32) -> Result<EmpiricalTurnData, String> {
    let guard = EMPIRICAL_SESSION.lock().map_err(|e| e.to_string())?;

    match &*guard {
        Some(session) => {
            session
                .empirical_data
                .iter()
                .find(|t| t.turn == turn)
                .cloned()
                .ok_or_else(|| format!("Turn {} not found", turn))
        }
        None => Err("No active session".to_string()),
    }
}

/// Clear empirical session
#[tauri::command]
pub fn empirical_clear_session() -> Result<(), String> {
    let mut guard = EMPIRICAL_SESSION.lock().map_err(|e| e.to_string())?;
    *guard = None;
    Ok(())
}

/// Export empirical session as JSON
#[tauri::command]
pub fn empirical_export_session() -> Result<serde_json::Value, String> {
    let guard = EMPIRICAL_SESSION.lock().map_err(|e| e.to_string())?;

    match &*guard {
        Some(session) => {
            serde_json::to_value(session).map_err(|e| format!("Serialize error: {}", e))
        }
        None => Err("No active session".to_string()),
    }
}
