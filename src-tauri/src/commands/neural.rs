//! Tauri commands for the Neural Learnings Engine
//!
//! Exposes neural recall, reinforcement, consolidation, and health to the frontend.

use crate::commands::AppState;
use crate::neural;

#[tauri::command]
pub async fn neural_recall(
    state: tauri::State<'_, AppState>,
    query: String,
    session_id: String,
    limit: usize,
    temperature: f64,
) -> Result<Vec<neural::RecalledTurn>, String> {
    let db = state.db.lock().map_err(|e| format!("DB lock: {}", e))?;
    // Access the underlying rusqlite connection via the raw_conn() method
    // or use db's connection directly
    neural::neural_recall(db.conn(), &query, &session_id, limit, temperature)
        .map_err(|e| format!("neural_recall: {}", e))
}

#[tauri::command]
pub async fn neural_reinforce(
    state: tauri::State<'_, AppState>,
    recalled_ids: Vec<i64>,
    domain: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| format!("DB lock: {}", e))?;
    neural::reinforce(db.conn(), &recalled_ids, &domain)
        .map_err(|e| format!("neural_reinforce: {}", e))
}

#[tauri::command]
pub async fn neural_consolidate(
    state: tauri::State<'_, AppState>,
) -> Result<neural::ConsolidationReport, String> {
    let db = state.db.lock().map_err(|e| format!("DB lock: {}", e))?;
    neural::consolidate(db.conn())
        .map_err(|e| format!("neural_consolidate: {}", e))
}

#[tauri::command]
pub async fn neural_health(
    state: tauri::State<'_, AppState>,
) -> Result<neural::NetworkHealth, String> {
    let db = state.db.lock().map_err(|e| format!("DB lock: {}", e))?;
    neural::compute_network_health(db.conn())
        .map_err(|e| format!("neural_health: {}", e))
}
