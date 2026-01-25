//! Miscellaneous commands: Documents, Python, Steering, Memory

use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use tauri::State;

use crate::memory::{EmbeddingClient, EpisodicMemory, MemoryRetriever, MemoryStats, RetrievedTurn};
use crate::python::ProcessState;
use super::AppState;

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

/// Compute cosine similarity between two vectors
fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot_product: f64 = a.iter().zip(b.iter()).map(|(x, y)| (*x as f64) * (*y as f64)).sum();

    let magnitude_a: f64 = a.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt();
    let magnitude_b: f64 = b.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt();

    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        return 0.0;
    }

    dot_product / (magnitude_a * magnitude_b)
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
    let research_dir = match std::env::var("RESEARCH_PATH") {
        Ok(path) => PathBuf::from(path),
        Err(_) => return Ok(Vec::new()),
    };

    if !research_dir.exists() {
        return Ok(Vec::new());
    }

    let mut docs = Vec::new();

    for entry in fs::read_dir(&research_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();

        if path.extension().map(|e| e == "md").unwrap_or(false) {
            let name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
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

            let path_str = match path.to_str() {
                Some(s) => s.to_string(),
                None => continue,
            };
            docs.push(DocumentInfo {
                path: path_str,
                name,
                category: category.to_string(),
                size: metadata.len(),
            });
        }
    }

    let identity_dir = research_dir.join("identity");
    if identity_dir.exists() {
        for entry in fs::read_dir(&identity_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();

            if path.extension().map(|e| e == "md").unwrap_or(false) {
                let name = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;

                let path_str = match path.to_str() {
                    Some(s) => s.to_string(),
                    None => continue,
                };
                docs.push(DocumentInfo {
                    path: path_str,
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
pub fn get_python_status(state: State<AppState>) -> Result<String, String> {
    let python = state.python.lock().map_err(|e| format!("Lock error: {}", e))?;
    Ok(match python.get_state() {
        ProcessState::Stopped => "stopped",
        ProcessState::Starting => "starting",
        ProcessState::Ready => "ready",
        ProcessState::Busy => "busy",
        ProcessState::Error(_) => "error",
    }
    .to_string())
}

#[tauri::command]
pub fn start_python_backend(state: State<AppState>) -> Result<(), String> {
    let mut python = state.python.lock().map_err(|e| e.to_string())?;

    let python_path = std::env::var("SOCRATIC_PYTHON").unwrap_or_else(|_| "python3".to_string());

    let mlx_fork_path = std::env::var("MLX_FORK_PATH").unwrap_or_else(|_| {
        std::env::var("HOME")
            .map(|h| format!("{}/mlx-fork/mlx-lm", h))
            .unwrap_or_else(|_| "mlx-fork/mlx-lm".to_string())
    });
    let script_path = PathBuf::from(&mlx_fork_path).join("socratic_server.py");

    let script_path_str = script_path.to_str().ok_or("Invalid script path")?;
    python.start(&python_path, script_path_str)
}

#[tauri::command]
pub fn stop_python_backend(state: State<AppState>) -> Result<(), String> {
    let mut python = state.python.lock().map_err(|e| e.to_string())?;
    python.stop()
}

// =============================================================================
// STEERING VECTOR COMMANDS
// =============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct SteeringVectorResult {
    pub vector_path: String,
    pub turns_used: usize,
    pub avg_quality: f64,
}

#[tauri::command]
pub async fn extract_steering_vector(
    state: State<'_, AppState>,
    discourse_id: String,
    quality_threshold: f64,
) -> Result<SteeringVectorResult, String> {
    let turns = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_turns(&discourse_id).map_err(|e| e.to_string())?
    };

    if turns.is_empty() {
        return Err("No turns in discourse".to_string());
    }

    let steering_turns: Vec<crate::mlx::SteeringTurn> = turns
        .iter()
        .filter_map(|turn| {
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

    let result = crate::mlx::extract_steering(steering_turns, quality_threshold).await?;

    Ok(SteeringVectorResult {
        vector_path: result.vector_path,
        turns_used: result.turns_used,
        avg_quality: result.avg_quality,
    })
}

#[tauri::command]
pub async fn apply_steering_vector(
    _state: State<'_, AppState>,
    vector_path: String,
    scale: f64,
) -> Result<(), String> {
    crate::mlx::apply_steering(&vector_path, scale).await
}

#[tauri::command]
pub async fn remove_steering_vector(_state: State<'_, AppState>) -> Result<(), String> {
    crate::mlx::remove_steering().await
}

#[tauri::command]
pub async fn get_steering_status(_state: State<'_, AppState>) -> Result<crate::mlx::SteeringStatus, String> {
    crate::mlx::get_steering_status().await
}

// =============================================================================
// EPISODIC MEMORY COMMANDS
// =============================================================================

#[tauri::command]
pub async fn store_turn_memory(
    state: State<'_, AppState>,
    turn_id: String,
) -> Result<(), String> {
    let turn = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.get_turn_by_id(&turn_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("Turn not found: {}", turn_id))?
    };

    let quality_score = EpisodicMemory::compute_quality(&turn.signals, turn.delta);

    if quality_score < 0.5 {
        return Ok(());
    }

    let embedding_client = EmbeddingClient::new();
    let text = format!("{}\n\n{}", turn.user_prompt, turn.model_response);
    let embedding = embedding_client
        .get_semantic_embedding(&text)
        .await?;

    // Use existing database connection from state
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.store_turn_embedding(&turn_id, &embedding, 40)
        .map_err(|e| format!("Failed to store embedding: {}", e))?;
    db.update_turn_quality(&turn_id, quality_score)
        .map_err(|e| format!("Failed to update quality: {}", e))?;

    Ok(())
}

#[tauri::command]
pub async fn retrieve_memories(
    state: State<'_, AppState>,
    prompt: String,
    top_k: usize,
) -> Result<Vec<RetrievedTurn>, String> {
    // Get embedding asynchronously first
    let client = EmbeddingClient::new();
    let embedding = client.get_semantic_embedding(&prompt).await?;

    // Then do the synchronous database lookup
    let db = state.db.lock().map_err(|e| e.to_string())?;

    // Get all turns with embeddings above quality threshold
    let turns_with_embeddings = db
        .get_turns_with_embeddings(0.5)
        .map_err(|e| format!("Failed to get turns: {}", e))?;

    if turns_with_embeddings.is_empty() {
        return Ok(Vec::new());
    }

    // Compute cosine similarity for each turn
    let mut similarities: Vec<(crate::db::Turn, f64)> = turns_with_embeddings
        .into_iter()
        .map(|(turn, turn_embedding)| {
            let similarity = cosine_similarity(&embedding, &turn_embedding);
            (turn, similarity)
        })
        .collect();

    // Sort by similarity descending
    similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    // Take top_k results and convert to RetrievedTurn
    let results: Vec<RetrievedTurn> = similarities
        .into_iter()
        .take(top_k)
        .map(|(turn, similarity)| {
            let quality = EpisodicMemory::compute_quality(&turn.signals, turn.delta);
            RetrievedTurn {
                turn_id: turn.id,
                discourse_id: turn.discourse_id,
                turn_idx: turn.turn_idx,
                prompt: turn.user_prompt,
                response: turn.model_response,
                signals: turn.signals,
                quality_score: quality,
                similarity,
                delta: turn.delta,
            }
        })
        .collect();

    Ok(results)
}

#[tauri::command]
pub async fn get_memory_stats(
    _state: State<'_, AppState>,
) -> Result<MemoryStats, String> {
    // Return default stats for now - this would require additional SQL queries
    // to compute actual stats from the database
    Ok(MemoryStats {
        total_memories: 0,
        total_with_embeddings: 0,
        avg_quality: 0.0,
        storage_size_mb: 0.0,
    })
}

#[tauri::command]
pub fn format_memory_context(memories: Vec<RetrievedTurn>, full: bool) -> String {
    if full {
        MemoryRetriever::format_context_full(&memories)
    } else {
        MemoryRetriever::format_context(&memories)
    }
}

#[tauri::command]
pub async fn check_embedding_server() -> bool {
    let client = EmbeddingClient::new();
    client.check_availability().await
}

// =============================================================================
// GENERIC DATABASE COMMANDS
// =============================================================================
//
// These enable the experiment-runs.js API to interact with the database
// for tracking runs, variants, and results.

use serde_json::Value as JsonValue;

#[tauri::command]
pub fn db_execute(
    state: State<AppState>,
    sql: String,
    params: Vec<JsonValue>,
) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.execute_raw(&sql, &params).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_query(
    state: State<AppState>,
    sql: String,
    params: Vec<JsonValue>,
) -> Result<Vec<JsonValue>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.query_raw(&sql, &params).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_query_one(
    state: State<AppState>,
    sql: String,
    params: Vec<JsonValue>,
) -> Result<Option<JsonValue>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let results = db.query_raw(&sql, &params).map_err(|e| e.to_string())?;
    Ok(results.into_iter().next())
}

// =============================================================================
// MINDS COMMANDS
// =============================================================================

/// Mind info for frontend display
#[derive(Debug, Clone, Serialize)]
pub struct MindInfo {
    pub id: String,
    pub name: String,
    pub has_identity: bool,
    pub has_context: bool,
    pub has_activation: bool,
}

/// List all available minds from the minds directory
#[tauri::command]
pub fn list_available_minds() -> Result<Vec<MindInfo>, String> {
    let minds_dir = std::env::var("MINDS_PATH")
        .or_else(|_| {
            std::env::current_dir()
                .map(|p| p.join("minds").to_string_lossy().to_string())
        })
        .unwrap_or_else(|_| "minds".to_string());

    let path = std::path::PathBuf::from(&minds_dir);
    if !path.exists() {
        return Ok(Vec::new());
    }

    let mut minds = Vec::new();

    for entry in fs::read_dir(&path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let mind_path = entry.path();

        if mind_path.is_dir() {
            let id = match mind_path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };

            // Skip hidden directories
            if id.starts_with('.') {
                continue;
            }

            // Check for presence of key files
            let has_identity = mind_path.join("IDENTITY.md").exists();
            let has_context = mind_path.join("CONTEXT.md").exists();
            let has_activation = mind_path.join("ACTIVATION.md").exists();

            // Convert id to display name (e.g., "claude-shannon" -> "Claude Shannon")
            let name = id
                .split('-')
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");

            minds.push(MindInfo {
                id,
                name,
                has_identity,
                has_context,
                has_activation,
            });
        }
    }

    // Sort by name
    minds.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(minds)
}
