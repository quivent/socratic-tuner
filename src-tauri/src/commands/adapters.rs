//! Adapter management commands

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use serde::Deserialize;
use tauri::State;

use crate::adapter::{self, AdapterMetadata, WeightStatistics};
use crate::db::{Adapter, AdapterParams};
use super::AppState;

/// Configuration for saving an adapter
#[derive(Debug, Clone, Deserialize)]
pub struct SaveAdapterConfig {
    pub name: String,
    pub discourse_id: Option<String>,
    pub parent_id: Option<String>,
    pub turn_count: i32,
    pub total_delta: f64,
    pub notes: Option<String>,
    pub base_model: Option<String>,
    pub rank: Option<usize>,
    pub alpha: Option<f64>,
}

#[tauri::command]
pub fn list_adapters(state: State<AppState>) -> Result<Vec<Adapter>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_adapters().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_adapter(
    state: State<AppState>,
    config: SaveAdapterConfig,
) -> Result<Adapter, String> {
    let adapters_dir = std::env::var("ADAPTERS_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| PathBuf::from(h).join(".socratic-tuner/adapters"))
                .unwrap_or_else(|_| PathBuf::from(".socratic-tuner/adapters"))
        });
    fs::create_dir_all(&adapters_dir).map_err(|e| e.to_string())?;

    let filename = format!("{}.safetensors", config.name.replace(" ", "_").to_lowercase());
    let path = adapters_dir.join(&filename);

    // Get current adapter weights from MLX manager
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    let weights = mlx.get_adapter_weights().unwrap_or_else(|| {
        // If no weights available, create a small mock adapter for testing
        let mut mock_weights = HashMap::new();
        for layer in 0..4 {
            let name_a = format!(
                "base_model.model.layers.{}.self_attn.q_proj.lora_A.weight",
                layer
            );
            let name_b = format!(
                "base_model.model.layers.{}.self_attn.q_proj.lora_B.weight",
                layer
            );
            mock_weights.insert(name_a, vec![0.001, -0.002, 0.0015]);
            mock_weights.insert(name_b, vec![0.003, -0.001, 0.0025]);
        }
        mock_weights
    });

    let metadata = AdapterMetadata {
        name: config.name.clone(),
        turn_count: config.turn_count,
        total_delta: config.total_delta,
        parent_id: config.parent_id.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
        discourse_id: config.discourse_id.clone(),
        notes: config.notes.clone(),
        base_model: config.base_model.unwrap_or_else(|| "llama-3.2-1B".to_string()),
        rank: config.rank.unwrap_or(16),
        alpha: config.alpha.unwrap_or(32.0),
    };

    adapter::save_adapter(&path, &weights, &metadata)?;

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let path_str = path.to_str().ok_or("Invalid path encoding")?;
    let adapter_params = AdapterParams {
        name: &config.name,
        path: path_str,
        discourse_id: config.discourse_id.as_deref(),
        parent_id: config.parent_id.as_deref(),
        turn_count: config.turn_count,
        total_delta: config.total_delta,
        notes: config.notes.as_deref(),
    };
    db.create_adapter(&adapter_params).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn load_adapter(state: State<'_, AppState>, path: String) -> Result<AdapterMetadata, String> {
    let path_buf = PathBuf::from(&path);
    let (weights, metadata) = adapter::load_adapter(&path_buf)?;

    // Store weights in Rust memory
    {
        let mut mlx = state.mlx.lock().map_err(|e| e.to_string())?;
        mlx.load_adapter_weights(weights)?;
    }

    // Send adapter path to MLX server so generation uses it
    // The server expects the adapter directory (parent of the .safetensors file)
    let adapter_dir = path_buf.parent()
        .unwrap_or(&path_buf)
        .to_string_lossy()
        .to_string();

    if let Err(e) = crate::mlx::load_adapter_on_server(adapter_dir).await {
        log::warn!("[Adapter] Failed to load on MLX server (may not be running): {}", e);
        // Don't fail — adapter is still stored locally for when server starts
    }

    Ok(metadata)
}

#[tauri::command]
pub async fn unload_adapter(state: State<'_, AppState>) -> Result<(), String> {
    // Clear local weights
    {
        let mut mlx = state.mlx.lock().map_err(|e| e.to_string())?;
        mlx.clear_adapter_weights()?;
    }

    // Tell MLX server to unload
    if let Err(e) = crate::mlx::unload_adapter_on_server().await {
        log::warn!("[Adapter] Failed to unload on MLX server: {}", e);
    }

    Ok(())
}

#[tauri::command]
pub fn get_adapter_stats(path: String) -> Result<(AdapterMetadata, WeightStatistics), String> {
    let path_buf = PathBuf::from(&path);
    adapter::get_adapter_stats(&path_buf)
}

#[tauri::command]
pub fn export_adapter(
    input_path: String,
    output_path: String,
    format: String,
) -> Result<(), String> {
    let input = PathBuf::from(&input_path);
    let output = PathBuf::from(&output_path);
    let export_format = adapter::ExportFormat::parse(&format)?;

    adapter::export_adapter(&input, &output, export_format)
}

#[tauri::command]
pub fn get_adapter_lineage(
    state: State<AppState>,
    adapter_id: String,
) -> Result<Vec<Adapter>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_adapter_lineage(&adapter_id)
        .map_err(|e| e.to_string())
}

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

#[tauri::command]
pub fn migrate_adapter_to_safetensors(
    json_path: String,
    safetensors_path: String,
) -> Result<(), String> {
    let json = PathBuf::from(&json_path);
    let safetensors = PathBuf::from(&safetensors_path);

    adapter::migrate_to_safetensors(&json, &safetensors)
}

#[tauri::command]
pub fn batch_migrate_adapters(adapters_dir: Option<String>) -> Result<Vec<String>, String> {
    let dir = adapters_dir.map(PathBuf::from).unwrap_or_else(|| {
        std::env::var("ADAPTERS_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                std::env::var("HOME")
                    .map(|h| PathBuf::from(h).join(".socratic-tuner/adapters"))
                    .unwrap_or_else(|_| PathBuf::from(".socratic-tuner/adapters"))
            })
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
                    if let Some(s) = path.to_str() {
                        migrated.push(s.to_string());
                    }
                }
                Err(e) => {
                    eprintln!("Failed to migrate {}: {}", path.display(), e);
                }
            }
        }
    }

    Ok(migrated)
}
