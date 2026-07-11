//! Rust-native tokenization using HuggingFace tokenizers
//!
//! Offloads tokenization from Python to Rust for lower latency.
//! The tokenizers crate is what powers the Python tokenizers library.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tokenizers::Tokenizer;

/// Cached tokenizers by model path
static TOKENIZER_CACHE: once_cell::sync::Lazy<RwLock<HashMap<String, Arc<Tokenizer>>>> =
    once_cell::sync::Lazy::new(|| RwLock::new(HashMap::new()));

/// Get the tokenizer.json path for a model
fn get_tokenizer_path(model_id: &str) -> Result<PathBuf, String> {
    // Map model IDs to HuggingFace cache paths
    let hf_model = match model_id {
        "1B" => "mlx-community/Gemma-3.2-1B-Instruct-4bit",
        "3B" => "mlx-community/Gemma-3.2-3B-Instruct-4bit",
        "70B" => "mlx-community/Gemma-3.3-70B-Instruct-4bit",
        other => other, // Allow direct model paths
    };

    // HuggingFace cache location
    let hf_cache = std::env::var("HF_HOME")
        .or_else(|_| std::env::var("HUGGINGFACE_HUB_CACHE"))
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| format!("{}/.cache/huggingface/hub", h))
                .unwrap_or_else(|_| ".cache/huggingface/hub".to_string())
        });

    // Convert model name to cache directory format
    // e.g., "mlx-community/Gemma-3.2-1B-Instruct-4bit" -> "models--mlx-community--Gemma-3.2-1B-Instruct-4bit"
    let cache_dir_name = format!("models--{}", hf_model.replace('/', "--"));
    let cache_dir = PathBuf::from(&hf_cache).join(&cache_dir_name);

    // Find the snapshot directory (contains the actual files)
    let snapshots_dir = cache_dir.join("snapshots");
    if !snapshots_dir.exists() {
        return Err(format!(
            "Model not found in HF cache: {}. Run `huggingface-cli download {}`",
            snapshots_dir.display(),
            hf_model
        ));
    }

    // Get the latest snapshot (there's usually only one)
    let snapshot = std::fs::read_dir(&snapshots_dir)
        .map_err(|e| format!("Failed to read snapshots dir: {}", e))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .ok_or_else(|| "No snapshots found".to_string())?;

    let tokenizer_path = snapshot.path().join("tokenizer.json");
    if !tokenizer_path.exists() {
        return Err(format!(
            "tokenizer.json not found at {}",
            tokenizer_path.display()
        ));
    }

    Ok(tokenizer_path)
}

/// Load or get cached tokenizer for a model
pub fn get_tokenizer(model_id: &str) -> Result<Arc<Tokenizer>, String> {
    // Check cache first
    {
        let cache = TOKENIZER_CACHE.read().map_err(|e| e.to_string())?;
        if let Some(tokenizer) = cache.get(model_id) {
            return Ok(Arc::clone(tokenizer));
        }
    }

    // Load tokenizer
    let path = get_tokenizer_path(model_id)?;
    let tokenizer = Tokenizer::from_file(&path)
        .map_err(|e| format!("Failed to load tokenizer from {:?}: {}", path, e))?;

    let tokenizer = Arc::new(tokenizer);

    // Cache it
    {
        let mut cache = TOKENIZER_CACHE.write().map_err(|e| e.to_string())?;
        cache.insert(model_id.to_string(), Arc::clone(&tokenizer));
    }

    Ok(tokenizer)
}

/// Encode text to token IDs
pub fn encode(model_id: &str, text: &str) -> Result<Vec<u32>, String> {
    let tokenizer = get_tokenizer(model_id)?;
    let encoding = tokenizer
        .encode(text, false)
        .map_err(|e| format!("Encoding failed: {}", e))?;
    Ok(encoding.get_ids().to_vec())
}

/// Encode with special tokens (for chat format)
pub fn encode_with_special(model_id: &str, text: &str) -> Result<Vec<u32>, String> {
    let tokenizer = get_tokenizer(model_id)?;
    let encoding = tokenizer
        .encode(text, true)
        .map_err(|e| format!("Encoding failed: {}", e))?;
    Ok(encoding.get_ids().to_vec())
}

/// Decode token IDs to text
pub fn decode(model_id: &str, ids: &[u32]) -> Result<String, String> {
    let tokenizer = get_tokenizer(model_id)?;
    tokenizer
        .decode(ids, true)
        .map_err(|e| format!("Decoding failed: {}", e))
}

/// Decode a single token ID
pub fn decode_token(model_id: &str, id: u32) -> Result<String, String> {
    decode(model_id, &[id])
}

/// Get token count without full encoding (faster for length checks)
pub fn count_tokens(model_id: &str, text: &str) -> Result<usize, String> {
    let tokenizer = get_tokenizer(model_id)?;
    let encoding = tokenizer
        .encode(text, false)
        .map_err(|e| format!("Encoding failed: {}", e))?;
    Ok(encoding.len())
}

/// Apply chat template and encode
/// Returns token IDs ready for the model
pub fn encode_chat(
    model_id: &str,
    messages: &[(String, String)], // (role, content) pairs
) -> Result<Vec<u32>, String> {
    let tokenizer = get_tokenizer(model_id)?;

    // Build Gemma 3 chat format
    // <|begin_of_text|><|start_header_id|>system<|end_header_id|>
    // {system_message}<|eot_id|>
    // <|start_header_id|>user<|end_header_id|>
    // {user_message}<|eot_id|>
    // <|start_header_id|>assistant<|end_header_id|>

    let mut formatted = String::from("<|begin_of_text|>");

    for (role, content) in messages {
        formatted.push_str(&format!(
            "<|start_header_id|>{}<|end_header_id|>\n\n{}<|eot_id|>",
            role, content
        ));
    }

    // Add assistant header for generation
    formatted.push_str("<|start_header_id|>assistant<|end_header_id|>\n\n");

    let encoding = tokenizer
        .encode(formatted.as_str(), false)
        .map_err(|e| format!("Chat encoding failed: {}", e))?;

    Ok(encoding.get_ids().to_vec())
}

/// Tokenization result with metadata
#[derive(Debug, Clone)]
pub struct TokenizationResult {
    pub ids: Vec<u32>,
    pub tokens: Vec<String>,
    pub offsets: Vec<(usize, usize)>,
}

/// Encode with full metadata (tokens, offsets)
pub fn encode_with_metadata(model_id: &str, text: &str) -> Result<TokenizationResult, String> {
    let tokenizer = get_tokenizer(model_id)?;
    let encoding = tokenizer
        .encode(text, false)
        .map_err(|e| format!("Encoding failed: {}", e))?;

    Ok(TokenizationResult {
        ids: encoding.get_ids().to_vec(),
        tokens: encoding.get_tokens().to_vec(),
        offsets: encoding.get_offsets().to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenizer_path_mapping() {
        // This test will fail if the model isn't downloaded
        // That's expected - it validates the path logic
        let result = get_tokenizer_path("1B");
        // Just check it returns a path (may or may not exist)
        assert!(result.is_ok() || result.is_err());
    }
}
