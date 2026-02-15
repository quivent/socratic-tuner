//! Rust-native inference engine using candle + Metal
//!
//! Replaces the external Python MLX server for inference.
//! Training (LoRA) remains in Python as an optional feature.
//!
//! Architecture:
//!   Frontend → Tauri invoke → InferenceEngine → candle (Metal) → Apple GPU
//!
//! Supports:
//! - GGUF quantized Llama models (1B/3B/70B, 4-bit)
//! - Streaming token generation with sampling
//! - Per-layer activation capture for zone-based signal extraction
//! - LoRA adapter loading from safetensors

use candle_core::{DType, Device, Tensor};
use candle_core::quantized::gguf_file;

use crate::instrumented_llama::ModelWeights;
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use tokenizers::Tokenizer;

/// Result type for inference operations
pub type InferenceResult<T> = Result<T, InferenceError>;

/// Errors specific to inference engine operations
#[derive(Debug, thiserror::Error)]
pub enum InferenceError {
    #[error("Candle error: {0}")]
    Candle(#[from] candle_core::Error),

    #[error("Tokenizer error: {0}")]
    Tokenizer(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("No model loaded")]
    NoModel,

    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Generation failed: {0}")]
    GenerationFailed(String),
}

/// Sampling parameters for text generation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SamplingParams {
    pub temperature: f64,
    pub top_p: f64,
    pub max_tokens: usize,
    pub repetition_penalty: f32,
}

impl Default for SamplingParams {
    fn default() -> Self {
        Self {
            temperature: 0.7,
            top_p: 0.9,
            max_tokens: 2048,
            repetition_penalty: 1.1,
        }
    }
}

/// Chat message for the completion API
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Result of a generation call
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GenerationOutput {
    pub text: String,
    pub token_count: usize,
    pub tokens_per_second: f64,
}

/// A loaded model with its tokenizer and metadata
struct LoadedModel {
    weights: ModelWeights,
    tokenizer: Tokenizer,
    model_id: String,
    num_layers: usize,
    eos_token_id: u32,
    device: Device,
}

/// Core inference engine — owns model + device, provides generation API
pub struct InferenceEngine {
    device: Device,
    model: Option<LoadedModel>,
}

impl InferenceEngine {
    /// Create a new inference engine with Metal acceleration
    pub fn new() -> InferenceResult<Self> {
        let device = Device::new_metal(0).unwrap_or_else(|e| {
            log::warn!("Metal not available ({e}), falling back to CPU");
            Device::Cpu
        });
        log::info!("InferenceEngine initialized on {:?}", device);
        Ok(Self {
            device,
            model: None,
        })
    }

    /// Check if a model is currently loaded
    pub fn is_loaded(&self) -> bool {
        self.model.is_some()
    }

    /// Get info about the currently loaded model
    pub fn model_info(&self) -> Option<ModelInfo> {
        self.model.as_ref().map(|m| ModelInfo {
            model_id: m.model_id.clone(),
            num_layers: m.num_layers,
            device: format!("{:?}", m.device),
        })
    }

    /// Load a GGUF model from a file path
    pub fn load_model(&mut self, model_path: &str, tokenizer_path: &str) -> InferenceResult<()> {
        log::info!("Loading GGUF model from {}", model_path);
        let start = std::time::Instant::now();

        // Parse the GGUF file
        let mut file = std::fs::File::open(model_path)?;
        let content = gguf_file::Content::read(&mut file)
            .map_err(|e| InferenceError::Candle(e))?;

        // Extract model metadata
        let num_layers = content
            .metadata
            .get("llama.block_count")
            .and_then(|v| v.to_u32().ok())
            .unwrap_or(32) as usize;

        let model_id = content
            .metadata
            .get("general.name")
            .and_then(|v| v.to_string().ok())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "unknown".to_string());

        log::info!(
            "Model: {}, layers: {}, loading weights...",
            model_id,
            num_layers
        );

        // Load model weights
        let mut reader = BufReader::new(std::fs::File::open(model_path)?);
        let weights = ModelWeights::from_gguf(content, &mut reader, &self.device)?;

        // Load tokenizer
        let tokenizer = Tokenizer::from_file(tokenizer_path)
            .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;

        // Find EOS token
        let eos_token_id = tokenizer
            .token_to_id("<|eot_id|>")          // Llama 3.x
            .or_else(|| tokenizer.token_to_id("</s>"))  // Llama 2
            .unwrap_or(2);

        let elapsed = start.elapsed();
        log::info!(
            "Model loaded in {:.1}s: {} ({} layers)",
            elapsed.as_secs_f64(),
            model_id,
            num_layers
        );

        self.model = Some(LoadedModel {
            weights,
            tokenizer,
            model_id: model_id.to_string(),
            num_layers,
            eos_token_id,
            device: self.device.clone(),
        });

        Ok(())
    }

    /// Unload the current model, freeing GPU memory
    pub fn unload_model(&mut self) {
        if let Some(m) = self.model.take() {
            log::info!("Unloaded model: {}", m.model_id);
        }
    }

    /// Load a LoRA adapter from a safetensors file.
    ///
    /// The adapter is applied on-the-fly during inference — no dequantization needed.
    pub fn load_adapter(&mut self, adapter_path: &str) -> InferenceResult<usize> {
        let model = self.model.as_mut().ok_or(InferenceError::NoModel)?;
        let path = std::path::Path::new(adapter_path);

        // Load weights + metadata using existing adapter infrastructure
        let (weights, metadata) = crate::adapter::load_adapter(path)
            .map_err(|e| InferenceError::GenerationFailed(e))?;

        // Load metadata from sidecar if available
        let meta_path = path.with_extension("meta.json");
        let alpha = if meta_path.exists() {
            let meta_json = std::fs::read_to_string(&meta_path)
                .map_err(|e| InferenceError::Io(e))?;
            serde_json::from_str::<crate::adapter::AdapterMetadata>(&meta_json)
                .map(|m| m.alpha)
                .unwrap_or(metadata.alpha)
        } else {
            metadata.alpha
        };

        log::info!(
            "Loading LoRA adapter '{}' (alpha={}, {} tensors)",
            metadata.name,
            alpha,
            weights.len()
        );

        let applied = model.weights.load_lora_adapter(&weights, alpha, &model.device)?;
        Ok(applied)
    }

    /// Unload the current LoRA adapter, restoring base model weights.
    pub fn unload_adapter(&mut self) -> InferenceResult<()> {
        let model = self.model.as_mut().ok_or(InferenceError::NoModel)?;
        model.weights.unload_lora_adapter();
        Ok(())
    }

    /// Check if a LoRA adapter is currently loaded
    pub fn has_adapter(&self) -> bool {
        self.model
            .as_ref()
            .map(|m| m.weights.has_lora())
            .unwrap_or(false)
    }

    /// Apply Llama 3.x chat template to messages
    fn apply_chat_template(messages: &[ChatMessage]) -> String {
        let mut prompt = String::from("<|begin_of_text|>");
        for msg in messages {
            prompt.push_str(&format!(
                "<|start_header_id|>{}<|end_header_id|>\n\n{}<|eot_id|>",
                msg.role, msg.content
            ));
        }
        // Add assistant header to prompt generation
        prompt.push_str("<|start_header_id|>assistant<|end_header_id|>\n\n");
        prompt
    }

    /// Generate a completion for chat messages
    pub fn generate(
        &mut self,
        messages: &[ChatMessage],
        params: &SamplingParams,
    ) -> InferenceResult<GenerationOutput> {
        let model = self.model.as_mut().ok_or(InferenceError::NoModel)?;
        let start = std::time::Instant::now();

        // Tokenize
        let prompt = Self::apply_chat_template(messages);
        let encoding = model
            .tokenizer
            .encode(prompt.as_str(), true)
            .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;
        let input_ids = encoding.get_ids();

        // Build input tensor
        let input = Tensor::new(input_ids, &model.device)?
            .unsqueeze(0)?; // batch dim

        // Process prompt (prefill)
        let mut logits = model.weights.forward(&input, 0)?;
        let seq_len = input_ids.len();

        // Auto-regressive generation
        let mut output_tokens: Vec<u32> = Vec::with_capacity(params.max_tokens);

        for i in 0..params.max_tokens {
            let next_token = sample_token(&logits, params)?;

            if next_token == model.eos_token_id {
                break;
            }

            output_tokens.push(next_token);

            // Forward single token
            let next_input = Tensor::new(&[next_token], &model.device)?
                .unsqueeze(0)?;
            logits = model.weights.forward(&next_input, seq_len + i)?;
        }

        // Decode
        let text = model
            .tokenizer
            .decode(&output_tokens, true)
            .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;

        let elapsed = start.elapsed().as_secs_f64();
        let tps = output_tokens.len() as f64 / elapsed;

        Ok(GenerationOutput {
            text,
            token_count: output_tokens.len(),
            tokens_per_second: tps,
        })
    }

    /// Generate tokens one at a time, calling the callback for each
    pub fn generate_streaming<F>(
        &mut self,
        messages: &[ChatMessage],
        params: &SamplingParams,
        mut on_token: F,
    ) -> InferenceResult<GenerationOutput>
    where
        F: FnMut(u32, &str),
    {
        let model = self.model.as_mut().ok_or(InferenceError::NoModel)?;
        let start = std::time::Instant::now();

        // Tokenize
        let prompt = Self::apply_chat_template(messages);
        let encoding = model
            .tokenizer
            .encode(prompt.as_str(), true)
            .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;
        let input_ids = encoding.get_ids();

        // Build input tensor
        let input = Tensor::new(input_ids, &model.device)?
            .unsqueeze(0)?;

        // Prefill
        let mut logits = model.weights.forward(&input, 0)?;
        let seq_len = input_ids.len();

        // Generate token by token
        let mut output_tokens: Vec<u32> = Vec::with_capacity(params.max_tokens);
        let mut full_text = String::new();

        for i in 0..params.max_tokens {
            let next_token = sample_token(&logits, params)?;

            if next_token == model.eos_token_id {
                break;
            }

            output_tokens.push(next_token);

            // Decode this token
            let token_text = model
                .tokenizer
                .decode(&[next_token], false)
                .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;

            full_text.push_str(&token_text);
            on_token(next_token, &token_text);

            // Forward
            let next_input = Tensor::new(&[next_token], &model.device)?
                .unsqueeze(0)?;
            logits = model.weights.forward(&next_input, seq_len + i)?;
        }

        let elapsed = start.elapsed().as_secs_f64();
        let tps = output_tokens.len() as f64 / elapsed;

        Ok(GenerationOutput {
            text: full_text,
            token_count: output_tokens.len(),
            tokens_per_second: tps,
        })
    }

    /// Generate a completion with per-token signal extraction.
    ///
    /// Uses `forward_with_activations()` to capture per-layer residual stream
    /// tensors, then computes layer-level and zone-level statistics alongside
    /// logit-level metrics (entropy, perplexity, confidence).
    pub fn generate_with_signals(
        &mut self,
        messages: &[ChatMessage],
        params: &SamplingParams,
    ) -> InferenceResult<crate::kv_extraction::GenerationWithSignals> {
        use crate::kv_extraction::{
            GenerationWithSignals, SignalExtractor, TokenInternals,
            zone_summary_from_stats,
        };

        let model = self.model.as_mut().ok_or(InferenceError::NoModel)?;
        let start = std::time::Instant::now();

        let mut extractor = SignalExtractor::new(model.num_layers);

        // Tokenize
        let prompt = Self::apply_chat_template(messages);
        let encoding = model
            .tokenizer
            .encode(prompt.as_str(), true)
            .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;
        let input_ids = encoding.get_ids();

        // Build input tensor
        let input = Tensor::new(input_ids, &model.device)?
            .unsqueeze(0)?;

        // Prefill — use standard forward (no need for activations on prompt)
        let mut logits = model.weights.forward(&input, 0)?;
        let seq_len = input_ids.len();

        // Generate token by token with full signal extraction
        let mut output_tokens: Vec<u32> = Vec::with_capacity(params.max_tokens);
        let mut full_text = String::new();
        let mut token_internals: Vec<TokenInternals> = Vec::with_capacity(params.max_tokens);

        for i in 0..params.max_tokens {
            let next_token = sample_token(&logits, params)?;

            if next_token == model.eos_token_id {
                break;
            }

            output_tokens.push(next_token);

            // Decode this token
            let token_text = model
                .tokenizer
                .decode(&[next_token], false)
                .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;

            // Extract full metrics including per-layer activations
            // We use the logits from the PREVIOUS forward pass (which produced this token)
            // and the activations from the NEXT forward pass (which processes this token)
            full_text.push_str(&token_text);

            // Forward single token WITH activation capture
            let next_input = Tensor::new(&[next_token], &model.device)?
                .unsqueeze(0)?;
            let (next_logits, activations) = model.weights.forward_with_activations(
                &next_input,
                seq_len + i,
            )?;

            // Extract full internals using both logits and layer activations
            let internals = extractor
                .extract_full(i, next_token, &token_text, &logits, &activations)
                .map_err(|e| InferenceError::Candle(e))?;
            token_internals.push(internals);

            logits = next_logits;
        }

        let elapsed = start.elapsed().as_secs_f64();
        let tps = output_tokens.len() as f64 / elapsed;

        // Compute zone summary from the last token's zone stats
        let zone_summary = token_internals
            .last()
            .and_then(|t| t.zone_stats.as_ref())
            .map(|zs| zone_summary_from_stats(zs));

        Ok(GenerationWithSignals {
            text: full_text,
            token_count: output_tokens.len(),
            tokens_per_second: tps,
            token_internals,
            zone_summary,
        })
    }

    /// Generate streaming with per-token signal extraction and event emission.
    ///
    /// Uses `forward_with_activations()` for full layer-level signal extraction.
    pub fn generate_streaming_with_signals<F>(
        &mut self,
        messages: &[ChatMessage],
        params: &SamplingParams,
        mut on_token: F,
    ) -> InferenceResult<crate::kv_extraction::GenerationWithSignals>
    where
        F: FnMut(u32, &str, &crate::kv_extraction::TokenInternals),
    {
        use crate::kv_extraction::{
            GenerationWithSignals, SignalExtractor, TokenInternals,
            zone_summary_from_stats,
        };

        let model = self.model.as_mut().ok_or(InferenceError::NoModel)?;
        let start = std::time::Instant::now();

        let mut extractor = SignalExtractor::new(model.num_layers);

        // Tokenize
        let prompt = Self::apply_chat_template(messages);
        let encoding = model
            .tokenizer
            .encode(prompt.as_str(), true)
            .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;
        let input_ids = encoding.get_ids();

        // Build input tensor
        let input = Tensor::new(input_ids, &model.device)?
            .unsqueeze(0)?;

        // Prefill — standard forward (no activation capture on prompt)
        let mut logits = model.weights.forward(&input, 0)?;
        let seq_len = input_ids.len();

        // Generate with full signal extraction
        let mut output_tokens: Vec<u32> = Vec::with_capacity(params.max_tokens);
        let mut full_text = String::new();
        let mut token_internals: Vec<TokenInternals> = Vec::with_capacity(params.max_tokens);

        for i in 0..params.max_tokens {
            let next_token = sample_token(&logits, params)?;

            if next_token == model.eos_token_id {
                break;
            }

            output_tokens.push(next_token);

            let token_text = model
                .tokenizer
                .decode(&[next_token], false)
                .map_err(|e| InferenceError::Tokenizer(e.to_string()))?;

            full_text.push_str(&token_text);

            // Forward WITH activation capture
            let next_input = Tensor::new(&[next_token], &model.device)?
                .unsqueeze(0)?;
            let (next_logits, activations) = model.weights.forward_with_activations(
                &next_input,
                seq_len + i,
            )?;

            // Extract full signals
            let internals = extractor
                .extract_full(i, next_token, &token_text, &logits, &activations)
                .map_err(|e| InferenceError::Candle(e))?;

            on_token(next_token, &token_text, &internals);
            token_internals.push(internals);

            logits = next_logits;
        }

        let elapsed = start.elapsed().as_secs_f64();
        let tps = output_tokens.len() as f64 / elapsed;

        // Compute zone summary from last token
        let zone_summary = token_internals
            .last()
            .and_then(|t| t.zone_stats.as_ref())
            .map(|zs| zone_summary_from_stats(zs));

        Ok(GenerationWithSignals {
            text: full_text,
            token_count: output_tokens.len(),
            tokens_per_second: tps,
            token_internals,
            zone_summary,
        })
    }
}

/// Model status info (serializable for frontend)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModelInfo {
    pub model_id: String,
    pub num_layers: usize,
    pub device: String,
}

/// Sample a token from logits using temperature + top-p (nucleus) sampling
fn sample_token(logits: &Tensor, params: &SamplingParams) -> InferenceResult<u32> {
    let logits = logits.squeeze(0)?; // Remove batch dim
    let logits = logits.to_dtype(DType::F32)?;
    let logits_vec: Vec<f32> = logits.to_vec1()?;

    if params.temperature <= 0.0 {
        // Greedy: argmax
        let (max_idx, _) = logits_vec
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .ok_or(InferenceError::GenerationFailed("empty logits".into()))?;
        return Ok(max_idx as u32);
    }

    // Apply temperature
    let scaled: Vec<f64> = logits_vec
        .iter()
        .map(|&x| (x as f64) / params.temperature)
        .collect();

    // Softmax
    let max_logit = scaled.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exp_logits: Vec<f64> = scaled.iter().map(|&x| (x - max_logit).exp()).collect();
    let sum_exp: f64 = exp_logits.iter().sum();
    let mut probs: Vec<(usize, f64)> = exp_logits
        .iter()
        .enumerate()
        .map(|(i, &e)| (i, e / sum_exp))
        .collect();

    // Top-p (nucleus) filtering
    probs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut cumulative = 0.0;
    let mut cutoff_idx = probs.len();
    for (i, &(_, p)) in probs.iter().enumerate() {
        cumulative += p;
        if cumulative >= params.top_p {
            cutoff_idx = i + 1;
            break;
        }
    }
    probs.truncate(cutoff_idx);

    // Renormalize
    let sum_p: f64 = probs.iter().map(|(_, p)| p).sum();
    let normalized: Vec<(usize, f64)> = probs.iter().map(|&(i, p)| (i, p / sum_p)).collect();

    // Sample from distribution
    let r: f64 = rand_f64();
    let mut acc = 0.0;
    for &(idx, p) in &normalized {
        acc += p;
        if r <= acc {
            return Ok(idx as u32);
        }
    }

    // Fallback to highest prob
    Ok(normalized[0].0 as u32)
}

/// Simple random f64 in [0, 1) using time-based seed
/// (Avoids adding rand crate — we have it in dev-dependencies if needed)
fn rand_f64() -> f64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::SystemTime;

    let mut hasher = DefaultHasher::new();
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
        .hash(&mut hasher);
    // Mix in thread-local counter for rapid calls
    thread_local! {
        static COUNTER: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    COUNTER.with(|c| {
        let v = c.get().wrapping_add(1);
        c.set(v);
        v.hash(&mut hasher);
    });

    let hash = hasher.finish();
    (hash as f64) / (u64::MAX as f64)
}

/// Thread-safe wrapper for use as Tauri managed state
pub struct InferenceEngineState {
    pub engine: Arc<Mutex<InferenceEngine>>,
}

impl InferenceEngineState {
    pub fn new() -> InferenceResult<Self> {
        Ok(Self {
            engine: Arc::new(Mutex::new(InferenceEngine::new()?)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metal_device_init() {
        let engine = InferenceEngine::new().expect("Failed to create engine");
        // Should succeed on Apple Silicon, fall back to CPU otherwise
        assert!(!engine.is_loaded());
    }

    #[test]
    fn test_chat_template() {
        let messages = vec![
            ChatMessage {
                role: "user".into(),
                content: "What is 2+2?".into(),
            },
        ];
        let template = InferenceEngine::apply_chat_template(&messages);
        assert!(template.contains("<|begin_of_text|>"));
        assert!(template.contains("What is 2+2?"));
        assert!(template.ends_with("assistant<|end_header_id|>\n\n"));
    }

    #[test]
    fn test_sampling_greedy() {
        // Create a simple logits tensor [0.1, 0.2, 0.9, 0.3]
        let logits = Tensor::new(&[0.1f32, 0.2, 0.9, 0.3], &Device::Cpu)
            .unwrap()
            .unsqueeze(0)
            .unwrap();
        let params = SamplingParams {
            temperature: 0.0, // greedy
            ..Default::default()
        };
        let token = sample_token(&logits, &params).unwrap();
        assert_eq!(token, 2); // index of max value (0.9)
    }
}
