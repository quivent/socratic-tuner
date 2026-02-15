//! Tauri commands for the Rust-native candle inference engine
//!
//! These commands provide a standalone inference path that requires
//! no external Python server. Uses candle + Metal for Apple Silicon.

use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};

use crate::inference_engine::{
    ChatMessage, GenerationOutput, InferenceEngineState, ModelInfo, SamplingParams,
};

/// Status of the candle inference engine
#[derive(Debug, Clone, Serialize)]
pub struct CandleStatus {
    pub available: bool,
    pub model_loaded: bool,
    pub model_info: Option<ModelInfo>,
    pub device: String,
    pub adapter_loaded: bool,
}

/// Request shape for generate command
#[derive(Debug, Clone, Deserialize)]
pub struct GenerateRequest {
    pub messages: Vec<ChatMessage>,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: usize,
    #[serde(default = "default_temperature")]
    pub temperature: f64,
    #[serde(default = "default_top_p")]
    pub top_p: f64,
    #[serde(default = "default_repetition_penalty")]
    pub repetition_penalty: f32,
}

fn default_max_tokens() -> usize { 2048 }
fn default_temperature() -> f64 { 0.7 }
fn default_top_p() -> f64 { 0.9 }
fn default_repetition_penalty() -> f32 { 1.1 }

// Commands

/// Get the status of the candle inference engine
#[tauri::command]
pub fn candle_status(state: State<InferenceEngineState>) -> Result<CandleStatus, String> {
    let engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    let info = engine.model_info();
    Ok(CandleStatus {
        available: true,
        model_loaded: engine.is_loaded(),
        model_info: info.clone(),
        device: info
            .map(|i| i.device)
            .unwrap_or_else(|| "not loaded".to_string()),
        adapter_loaded: engine.has_adapter(),
    })
}

/// Load a GGUF model into the candle engine
///
/// `model_path`: absolute path to a .gguf file
/// `tokenizer_path`: absolute path to tokenizer.json (HuggingFace format)
#[tauri::command]
pub fn candle_load_model(
    state: State<InferenceEngineState>,
    model_path: String,
    tokenizer_path: String,
) -> Result<ModelInfo, String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    engine
        .load_model(&model_path, &tokenizer_path)
        .map_err(|e| format!("Failed to load model: {}", e))?;
    engine.model_info().ok_or_else(|| "Model loaded but info unavailable".into())
}

/// Load a model by size ID (1B, 3B, 70B) — resolves paths from HuggingFace cache
#[tauri::command]
pub fn candle_load_model_by_id(
    state: State<InferenceEngineState>,
    model_id: String,
) -> Result<ModelInfo, String> {
    let (model_path, tokenizer_path) = resolve_model_paths(&model_id)?;
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    engine
        .load_model(&model_path, &tokenizer_path)
        .map_err(|e| format!("Failed to load model: {}", e))?;
    engine.model_info().ok_or_else(|| "Model loaded but info unavailable".into())
}

/// Unload the current model, freeing GPU memory
#[tauri::command]
pub fn candle_unload_model(state: State<InferenceEngineState>) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    engine.unload_model();
    Ok(())
}

/// Generate a chat completion (non-streaming)
#[tauri::command]
pub fn candle_generate(
    state: State<InferenceEngineState>,
    messages: Vec<ChatMessage>,
    max_tokens: Option<usize>,
    temperature: Option<f64>,
    top_p: Option<f64>,
) -> Result<GenerationOutput, String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    let params = SamplingParams {
        max_tokens: max_tokens.unwrap_or(2048),
        temperature: temperature.unwrap_or(0.7),
        top_p: top_p.unwrap_or(0.9),
        ..Default::default()
    };
    engine
        .generate(&messages, &params)
        .map_err(|e| format!("Generation failed: {}", e))
}

/// Generate a streaming chat completion via Tauri events
///
/// Emits `candle_token` events with `{ token_id, text }` payload for each token.
/// Returns the final GenerationOutput when complete.
#[tauri::command]
pub fn candle_generate_stream(
    state: State<InferenceEngineState>,
    window: tauri::WebviewWindow,
    messages: Vec<ChatMessage>,
    max_tokens: Option<usize>,
    temperature: Option<f64>,
    top_p: Option<f64>,
) -> Result<GenerationOutput, String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    let params = SamplingParams {
        max_tokens: max_tokens.unwrap_or(2048),
        temperature: temperature.unwrap_or(0.7),
        top_p: top_p.unwrap_or(0.9),
        ..Default::default()
    };

    engine
        .generate_streaming(&messages, &params, |token_id, text| {
            let _ = window.emit(
                "candle_token",
                serde_json::json!({
                    "token_id": token_id,
                    "text": text,
                }),
            );
        })
        .map_err(|e| format!("Streaming generation failed: {}", e))
}

/// Generate a chat completion with per-token signal extraction (non-streaming)
///
/// Returns both text and per-token metrics (entropy, perplexity, confidence).
#[tauri::command]
pub fn candle_generate_with_signals(
    state: State<InferenceEngineState>,
    messages: Vec<ChatMessage>,
    max_tokens: Option<usize>,
    temperature: Option<f64>,
    top_p: Option<f64>,
) -> Result<crate::kv_extraction::GenerationWithSignals, String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    let params = SamplingParams {
        max_tokens: max_tokens.unwrap_or(2048),
        temperature: temperature.unwrap_or(0.7),
        top_p: top_p.unwrap_or(0.9),
        ..Default::default()
    };
    engine
        .generate_with_signals(&messages, &params)
        .map_err(|e| format!("Generation with signals failed: {}", e))
}

/// Generate a streaming chat completion with per-token signals via Tauri events
///
/// Emits `candle_token_signal` events with full token internals for each token.
/// Returns the final GenerationWithSignals when complete.
#[tauri::command]
pub fn candle_generate_stream_with_signals(
    state: State<InferenceEngineState>,
    window: tauri::WebviewWindow,
    messages: Vec<ChatMessage>,
    max_tokens: Option<usize>,
    temperature: Option<f64>,
    top_p: Option<f64>,
) -> Result<crate::kv_extraction::GenerationWithSignals, String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    let params = SamplingParams {
        max_tokens: max_tokens.unwrap_or(2048),
        temperature: temperature.unwrap_or(0.7),
        top_p: top_p.unwrap_or(0.9),
        ..Default::default()
    };

    engine
        .generate_streaming_with_signals(&messages, &params, |token_id, text, internals| {
            let _ = window.emit(
                "candle_token_signal",
                serde_json::json!({
                    "token_id": token_id,
                    "text": text,
                    "entropy": internals.entropy,
                    "perplexity": internals.perplexity,
                    "confidence": internals.confidence,
                    "token_idx": internals.token_idx,
                }),
            );
        })
        .map_err(|e| format!("Streaming generation with signals failed: {}", e))
}

/// Get the neurotransmitter zone configuration for the loaded model
#[tauri::command]
pub fn candle_get_zones(
    state: State<InferenceEngineState>,
) -> Result<Vec<crate::kv_extraction::ZoneConfig>, String> {
    let engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    let info = engine.model_info().ok_or("No model loaded")?;
    Ok(crate::kv_extraction::get_default_zones(info.num_layers))
}

/// List GGUF models available in the HuggingFace cache
#[tauri::command]
pub fn candle_list_models() -> Result<Vec<AvailableModel>, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
    let cache_dir = std::path::PathBuf::from(&home).join(".cache/huggingface/hub");

    let mut models = Vec::new();

    // Check known model locations
    for (id, repo, filename, size_label) in KNOWN_MODELS.iter() {
        let model_dir = cache_dir.join(format!("models--{}", repo.replace('/', "--")));
        if model_dir.exists() {
            // Search for the GGUF file in snapshots
            let gguf_path = find_gguf_in_repo(&model_dir, filename);
            let tokenizer_path = find_tokenizer_in_repo(&model_dir);
            models.push(AvailableModel {
                id: id.to_string(),
                name: format!("Llama {}", size_label),
                repo: repo.to_string(),
                gguf_path: gguf_path.map(|p| p.to_string_lossy().to_string()),
                tokenizer_path: tokenizer_path.map(|p| p.to_string_lossy().to_string()),
                size_label: size_label.to_string(),
                ready: false, // set below
            });
        }
    }

    // Mark as ready if both files found
    for m in &mut models {
        m.ready = m.gguf_path.is_some() && m.tokenizer_path.is_some();
    }

    Ok(models)
}

// Model path resolution

#[derive(Debug, Clone, Serialize)]
pub struct AvailableModel {
    pub id: String,
    pub name: String,
    pub repo: String,
    pub gguf_path: Option<String>,
    pub tokenizer_path: Option<String>,
    pub size_label: String,
    pub ready: bool,
}

/// Known GGUF model repos: (id, repo, gguf_filename, size_label)
const KNOWN_MODELS: &[(&str, &str, &str, &str)] = &[
    (
        "1B",
        "bartowski/Llama-3.2-1B-Instruct-GGUF",
        "Llama-3.2-1B-Instruct-Q4_K_M.gguf",
        "3.2 1B",
    ),
    (
        "3B",
        "bartowski/Llama-3.2-3B-Instruct-GGUF",
        "Llama-3.2-3B-Instruct-Q4_K_M.gguf",
        "3.2 3B",
    ),
    (
        "70B",
        "bartowski/Llama-3.3-70B-Instruct-GGUF",
        "Llama-3.3-70B-Instruct-Q4_K_M.gguf",
        "3.3 70B",
    ),
];

/// Resolve model + tokenizer paths from a size ID
fn resolve_model_paths(model_id: &str) -> Result<(String, String), String> {
    let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
    let cache_dir = std::path::PathBuf::from(&home).join(".cache/huggingface/hub");

    let (_, repo, filename, _) = KNOWN_MODELS
        .iter()
        .find(|(id, _, _, _)| *id == model_id)
        .ok_or_else(|| {
            format!(
                "Unknown model ID: {}. Valid: 1B, 3B, 70B",
                model_id
            )
        })?;

    let model_dir = cache_dir.join(format!("models--{}", repo.replace('/', "--")));
    if !model_dir.exists() {
        return Err(format!(
            "Model not found in cache. Download with:\n  huggingface-cli download {} {}",
            repo, filename
        ));
    }

    let gguf_path = find_gguf_in_repo(&model_dir, filename).ok_or_else(|| {
        format!(
            "GGUF file '{}' not found in {}. Download with:\n  huggingface-cli download {} {}",
            filename,
            model_dir.display(),
            repo,
            filename
        )
    })?;

    // For tokenizer, first check same repo, then check the non-GGUF instruct repo
    let tokenizer_path = find_tokenizer_in_repo(&model_dir)
        .or_else(|| {
            // Try the base instruct model (non-GGUF) which often has tokenizer.json
            let base_repo = repo.replace("bartowski/", "meta-llama/").replace("-GGUF", "");
            let base_dir = cache_dir.join(format!("models--{}", base_repo.replace('/', "--")));
            find_tokenizer_in_repo(&base_dir)
        })
        .ok_or_else(|| {
            format!(
                "tokenizer.json not found. Download the base model repo or provide tokenizer path.\n  huggingface-cli download meta-llama/Llama-3.2-1B-Instruct tokenizer.json"
            )
        })?;

    Ok((
        gguf_path.to_string_lossy().to_string(),
        tokenizer_path.to_string_lossy().to_string(),
    ))
}

/// Find a GGUF file within a HuggingFace cache repo directory
fn find_gguf_in_repo(repo_dir: &std::path::Path, filename: &str) -> Option<std::path::PathBuf> {
    let snapshots_dir = repo_dir.join("snapshots");
    if !snapshots_dir.exists() {
        return None;
    }

    // Search through snapshot directories (each is a commit hash)
    if let Ok(entries) = std::fs::read_dir(&snapshots_dir) {
        for entry in entries.flatten() {
            let candidate = entry.path().join(filename);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }

    // Also check blobs (files may be symlinked)
    let blobs_dir = repo_dir.join("blobs");
    if blobs_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(&blobs_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("gguf") {
                    return Some(path);
                }
            }
        }
    }

    None
}

/// Find tokenizer.json within a HuggingFace cache repo directory
fn find_tokenizer_in_repo(repo_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let snapshots_dir = repo_dir.join("snapshots");
    if !snapshots_dir.exists() {
        return None;
    }

    if let Ok(entries) = std::fs::read_dir(&snapshots_dir) {
        for entry in entries.flatten() {
            let candidate = entry.path().join("tokenizer.json");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }

    None
}

// LoRA adapter commands

/// Load a LoRA adapter onto the currently loaded model
///
/// `adapter_path`: absolute path to a .safetensors adapter file
#[tauri::command]
pub fn candle_load_adapter(
    state: State<InferenceEngineState>,
    adapter_path: String,
) -> Result<usize, String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    engine
        .load_adapter(&adapter_path)
        .map_err(|e| format!("Failed to load adapter: {}", e))
}

/// Unload the current LoRA adapter, restoring base model weights
#[tauri::command]
pub fn candle_unload_adapter(
    state: State<InferenceEngineState>,
) -> Result<(), String> {
    let mut engine = state.engine.lock().map_err(|e| format!("Lock error: {}", e))?;
    engine
        .unload_adapter()
        .map_err(|e| format!("Failed to unload adapter: {}", e))
}
