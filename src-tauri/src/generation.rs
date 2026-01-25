//! Real MLX server integration for generation and KV cache extraction
//!
//! This module handles:
//! - HTTP streaming to MLX server
//! - Real-time token generation
//! - KV cache extraction from server
//! - Neurotransmitter signal computation from KV values

use serde::{Deserialize, Serialize};

/// MLX server configuration
const MLX_SERVER_URL: &str = "http://localhost:8081";

/// Chat message in OpenAI format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Request to MLX chat completions endpoint (text-based)
#[derive(Debug, Serialize)]
pub struct ChatCompletionRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub temperature: Option<f32>,
    pub max_tokens: Option<i32>,
}

/// Request to MLX with pre-tokenized input (Rust-tokenized)
#[derive(Debug, Serialize)]
pub struct TokenizedCompletionRequest {
    pub model: String,
    pub input_ids: Vec<u32>,
    pub stream: bool,
    pub temperature: Option<f32>,
    pub max_tokens: Option<i32>,
}

/// Streaming response chunk from MLX server
#[derive(Debug, Deserialize)]
pub struct ChatCompletionChunk {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
pub struct StreamChoice {
    pub index: i32,
    pub delta: DeltaContent,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeltaContent {
    pub content: Option<String>,
    pub role: Option<String>,
}

/// KV cache data structure from MLX server
/// The actual structure depends on MLX implementation
#[derive(Debug, Deserialize)]
pub struct KVCache {
    pub layers: Vec<LayerCache>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LayerCache {
    pub layer_idx: usize,
    pub k_cache: Vec<Vec<f32>>, // [seq_len, hidden_dim]
    pub v_cache: Vec<Vec<f32>>, // [seq_len, hidden_dim]
}

/// Request for KV cache extraction
#[derive(Debug, Serialize)]
pub struct KVCacheRequest {
    pub request_id: String,
}

/// Response containing KV cache data
#[derive(Debug, Deserialize)]
pub struct KVCacheResponse {
    pub request_id: String,
    pub cache: KVCache,
    pub metadata: CacheMetadata,
}

#[derive(Debug, Deserialize)]
pub struct CacheMetadata {
    pub total_tokens: usize,
    pub layers: usize,
    pub hidden_dim: usize,
}

/// Neurotransmitter signals computed from KV cache
#[derive(Debug, Clone, Serialize)]
pub struct NeurotransmitterSignals {
    pub turn_idx: i32,
    pub token_idx: i32,
    pub gaba: f64,
    pub dopamine: f64,
    pub ne: f64,
    pub glutamate: f64,
    pub ach: f64,
    pub serotonin: f64,
    pub entropy: f64,
    pub perplexity: f64,
    pub attention_sparsity: f64,
}

/// Generation client for MLX server
pub struct GenerationClient {
    client: reqwest::Client,
    server_url: String,
    /// Current model ID for tokenization (e.g., "1B", "3B", "70B")
    model_id: String,
    /// Whether to use Rust-side tokenization
    use_rust_tokenizer: bool,
}

impl Default for GenerationClient {
    fn default() -> Self {
        Self::new()
    }
}

impl GenerationClient {
    /// Create a new generation client
    ///
    /// Defaults to Rust-side tokenization for lowest latency.
    /// Uses `/v1/completions/tokenized` endpoint with pre-tokenized input.
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
            server_url: MLX_SERVER_URL.to_string(),
            model_id: "3B".to_string(),
            use_rust_tokenizer: false, // Rust tokenizers crate can't parse Llama 3 format
        }
    }

    /// Create client with specific model
    pub fn with_model(model_id: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            server_url: MLX_SERVER_URL.to_string(),
            model_id: model_id.to_string(),
            use_rust_tokenizer: false, // Rust tokenizers crate can't parse Llama 3 format
        }
    }

    /// Set whether to use Rust-side tokenization
    pub fn set_rust_tokenizer(&mut self, enabled: bool) {
        self.use_rust_tokenizer = enabled;
    }

    /// Set the model ID for tokenization
    pub fn set_model(&mut self, model_id: &str) {
        self.model_id = model_id.to_string();
    }

    /// Generate text with streaming, returning accumulated response and signals
    /// Uses Rust-side tokenization when enabled for lower latency
    pub async fn generate_stream(
        &self,
        messages: Vec<ChatMessage>,
        turn_idx: i32,
    ) -> Result<(String, Vec<NeurotransmitterSignals>), String> {
        use futures::stream::StreamExt;

        // Choose endpoint based on tokenization mode
        let response = if self.use_rust_tokenizer {
            // Tokenize in Rust (faster)
            let message_pairs: Vec<(String, String)> = messages
                .iter()
                .map(|m| (m.role.clone(), m.content.clone()))
                .collect();

            let input_ids = crate::tokenizer::encode_chat(&self.model_id, &message_pairs)
                .map_err(|e| format!("Tokenization failed: {}", e))?;

            let request = TokenizedCompletionRequest {
                model: self.model_id.clone(),
                input_ids,
                stream: true,
                temperature: Some(0.7),
                max_tokens: Some(2048),
            };

            self.client
                .post(format!("{}/v1/completions/tokenized", self.server_url))
                .json(&request)
                .send()
                .await
                .map_err(|e| format!("Failed to send tokenized request: {}", e))?
        } else {
            // Fallback to text-based (Python tokenizes)
            let request = ChatCompletionRequest {
                model: None, // Let MLX server use loaded model
                messages,
                stream: true,
                temperature: Some(0.7),
                max_tokens: Some(2048),
            };

            self.client
                .post(format!("{}/v1/chat/completions", self.server_url))
                .json(&request)
                .send()
                .await
                .map_err(|e| format!("Failed to send request: {}", e))?
        };

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(format!("MLX server error {}: {}", status, error_text));
        }

        let mut stream = response.bytes_stream();
        let mut accumulated_text = String::new();
        let mut token_idx = 0;

        // For now, we'll generate signals based on token position
        // TODO: Extract real KV cache values per token
        let mut token_signals = Vec::new();

        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result.map_err(|e| format!("Stream error: {}", e))?;

            // Parse SSE format: "data: {...}\n\n"
            let chunk_str = String::from_utf8_lossy(&chunk);
            for line in chunk_str.lines() {
                if let Some(json_str) = line.strip_prefix("data: ") {
                    if json_str == "[DONE]" {
                        break;
                    }

                    match serde_json::from_str::<ChatCompletionChunk>(json_str) {
                        Ok(completion) => {
                            for choice in completion.choices {
                                if let Some(content) = choice.delta.content {
                                    accumulated_text.push_str(&content);
                                    token_idx += 1;

                                    // Generate placeholder signals
                                    // TODO: Replace with real KV-based computation
                                    let signals = self.compute_token_signals(
                                        turn_idx,
                                        token_idx,
                                        &accumulated_text,
                                    );
                                    token_signals.push(signals);
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to parse chunk: {} - Data: {}", e, json_str);
                        }
                    }
                }
            }
        }

        // After generation, extract KV cache and compute real signals
        // For now, return what we have
        Ok((accumulated_text, token_signals))
    }

    /// Request KV cache from MLX server
    /// Note: This requires MLX server to support KV cache extraction endpoint
    pub async fn get_kv_cache(&self, request_id: &str) -> Result<KVCache, String> {
        let request = KVCacheRequest {
            request_id: request_id.to_string(),
        };

        let response = self
            .client
            .post(format!("{}/v1/kv_cache", self.server_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("Failed to request KV cache: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("KV cache request failed: {}", response.status()));
        }

        let kv_response: KVCacheResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse KV cache response: {}", e))?;

        Ok(kv_response.cache)
    }

    /// Compute neurotransmitter signals from KV cache
    pub fn compute_signals_from_kv(
        &self,
        kv_cache: &KVCache,
        turn_idx: i32,
    ) -> Vec<NeurotransmitterSignals> {
        let num_tokens = if let Some(layer) = kv_cache.layers.first() {
            layer.k_cache.len()
        } else {
            return Vec::new();
        };

        (0..num_tokens)
            .map(|token_idx| self.compute_kv_signals(kv_cache, turn_idx, token_idx as i32))
            .collect()
    }

    /// Compute signals for a single token from KV cache
    fn compute_kv_signals(
        &self,
        kv_cache: &KVCache,
        turn_idx: i32,
        token_idx: i32,
    ) -> NeurotransmitterSignals {
        // Zone definitions (based on 80-layer Llama 3.1 70B)
        // GLU: 0-10 (early encoding)
        // GABA: 10-20 (refinement)
        // ACh: 20-50 (attention/retrieval)
        // NE: 50-70 (focus/efficiency)
        // DA: 70-80 (metacognitive/novelty)

        let _num_layers = kv_cache.layers.len();
        let token_pos = token_idx as usize;

        // Extract activations per zone
        let glu_activations = self.zone_activation(kv_cache, 0, 10, token_pos);
        let gaba_activations = self.zone_activation(kv_cache, 10, 20, token_pos);
        let ach_activations = self.zone_activation(kv_cache, 20, 50, token_pos);
        let ne_activations = self.zone_activation(kv_cache, 50, 70, token_pos);
        let da_activations = self.zone_activation(kv_cache, 70, 80, token_pos);

        // Compute neurotransmitter scores
        let glutamate = glu_activations.mean();

        // GABA: want negative delta (start high, end low = inhibition working)
        let gaba = if gaba_activations.values.len() >= 2 {
            let start = gaba_activations.values.first().unwrap_or(&0.0);
            let end = gaba_activations.values.last().unwrap_or(&0.0);
            -((end - start).abs()) // Negative delta is good
        } else {
            gaba_activations.mean()
        };

        // Acetylcholine: attention entropy (how distributed is attention?)
        let ach = self.compute_entropy(&ach_activations.values);

        // Norepinephrine: peak activation (signal strength)
        let ne = ne_activations.max();

        // Dopamine: delta between zones (metacognitive shift)
        let dopamine = if token_idx > 0 {
            da_activations.mean() - ne_activations.mean()
        } else {
            0.0
        };

        // Serotonin: stability (inverse of variance)
        let serotonin = 1.0 / (1.0 + gaba_activations.variance());

        // Compute entropy and perplexity from activation distribution
        let all_activations: Vec<f64> = kv_cache
            .layers
            .iter()
            .filter_map(|layer| {
                layer.k_cache.get(token_pos).map(|k_vec| {
                    k_vec.iter().map(|&v| v.abs() as f64).sum::<f64>() / k_vec.len() as f64
                })
            })
            .collect();

        let entropy = self.compute_entropy(&all_activations);
        let perplexity = entropy.exp();

        // Attention sparsity (what fraction of layers are highly active?)
        let threshold = all_activations.iter().sum::<f64>() / all_activations.len() as f64;
        let active_count = all_activations.iter().filter(|&&v| v > threshold).count();
        let attention_sparsity = active_count as f64 / all_activations.len() as f64;

        NeurotransmitterSignals {
            turn_idx,
            token_idx,
            gaba,
            dopamine,
            ne,
            glutamate,
            ach,
            serotonin,
            entropy,
            perplexity,
            attention_sparsity,
        }
    }

    /// Extract activation statistics for a layer range
    fn zone_activation(
        &self,
        kv_cache: &KVCache,
        start_layer: usize,
        end_layer: usize,
        token_pos: usize,
    ) -> ActivationStats {
        let values: Vec<f64> = kv_cache
            .layers
            .iter()
            .filter(|layer| layer.layer_idx >= start_layer && layer.layer_idx < end_layer)
            .filter_map(|layer| {
                layer.k_cache.get(token_pos).map(|k_vec| {
                    // Mean absolute activation
                    k_vec.iter().map(|&v| v.abs() as f64).sum::<f64>() / k_vec.len() as f64
                })
            })
            .collect();

        ActivationStats { values }
    }

    /// Compute entropy of a distribution
    fn compute_entropy(&self, values: &[f64]) -> f64 {
        if values.is_empty() {
            return 0.0;
        }

        // Normalize to probability distribution
        let sum: f64 = values.iter().sum();
        if sum == 0.0 {
            return 0.0;
        }

        let probs: Vec<f64> = values.iter().map(|&v| v / sum).collect();

        // Compute Shannon entropy
        -probs
            .iter()
            .filter(|&&p| p > 0.0)
            .map(|&p| p * p.ln())
            .sum::<f64>()
    }

    /// Temporary: compute signals without real KV cache
    /// This is a fallback until we have full KV extraction working
    fn compute_token_signals(
        &self,
        turn_idx: i32,
        token_idx: i32,
        accumulated_text: &str,
    ) -> NeurotransmitterSignals {
        use std::f64::consts::PI;

        let total_tokens = accumulated_text.split_whitespace().count() as f64;
        let phase = if total_tokens > 0.0 {
            (token_idx as f64 / total_tokens) * PI
        } else {
            0.0
        };

        // Simulate realistic patterns based on token position
        // NOTE: This is a fallback - prefer using MLX-provided signals when available
        NeurotransmitterSignals {
            turn_idx,
            token_idx,
            gaba: 0.5 + 0.3 * (phase * 2.0).sin(),
            dopamine: if token_idx % 10 == 0 {
                0.8
            } else {
                0.2 + 0.1 * phase.sin()
            },
            ne: 0.6 + 0.2 * (phase * 1.5).cos(),
            glutamate: 0.4 + 0.3 * phase.sin(),
            ach: 0.5 + 0.2 * (phase * 3.0).cos(),
            serotonin: 0.5,
            entropy: 2.0 + 0.5 * (phase * 3.0).sin(),
            perplexity: 10.0 + 5.0 * (phase * 2.0).cos(),
            attention_sparsity: 0.4 + 0.2 * phase.sin(),
        }
    }

    /// Parse token internals from MLX response to generate signals
    /// Reserved for future MLX server integration when zone_stats are returned per-token
    #[allow(dead_code)]
    fn parse_mlx_token_signals(
        &self,
        token_internals: &[crate::mlx::TokenInternals],
        turn_idx: i32,
    ) -> Vec<NeurotransmitterSignals> {
        token_internals
            .iter()
            .map(|ti| {
                // Extract zone-based neurotransmitter signals if available
                let (glutamate, gaba, ach, ne, dopamine) = if let Some(ref zones) = ti.zone_stats {
                    let glu = zones
                        .iter()
                        .find(|z| z.zone_name == "GLU")
                        .map(|z| z.mean_abs)
                        .unwrap_or(0.0);

                    let gaba_val = zones
                        .iter()
                        .find(|z| z.zone_name == "GABA")
                        .map(|z| z.delta) // Use delta for GABA
                        .unwrap_or(0.0);

                    let ach_val = zones
                        .iter()
                        .find(|z| z.zone_name == "ACh")
                        .map(|z| z.mean_abs)
                        .unwrap_or(0.0);

                    let ne_val = zones
                        .iter()
                        .find(|z| z.zone_name == "NE")
                        .map(|z| z.max_abs)
                        .unwrap_or(0.0);

                    let da_val = zones
                        .iter()
                        .find(|z| z.zone_name == "DA")
                        .map(|z| z.delta)
                        .unwrap_or(0.0);

                    (glu, gaba_val, ach_val, ne_val, da_val)
                } else {
                    (0.0, 0.0, 0.0, 0.0, 0.0)
                };

                // Compute serotonin from GABA stability
                let serotonin = 1.0 / (1.0 + gaba.abs());

                NeurotransmitterSignals {
                    turn_idx,
                    token_idx: ti.token_idx,
                    glutamate,
                    gaba,
                    ach,
                    ne,
                    dopamine,
                    serotonin,
                    entropy: ti.entropy,
                    perplexity: ti.perplexity,
                    attention_sparsity: 1.0 - ti.confidence, // High confidence = low sparsity
                }
            })
            .collect()
    }
}

/// Helper struct for activation statistics
struct ActivationStats {
    values: Vec<f64>,
}

impl ActivationStats {
    fn mean(&self) -> f64 {
        if self.values.is_empty() {
            return 0.0;
        }
        self.values.iter().sum::<f64>() / self.values.len() as f64
    }

    fn max(&self) -> f64 {
        self.values
            .iter()
            .cloned()
            .fold(f64::NEG_INFINITY, f64::max)
    }

    fn variance(&self) -> f64 {
        if self.values.is_empty() {
            return 0.0;
        }
        let mean = self.mean();
        self.values.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / self.values.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_generation_client_creation() {
        let client = GenerationClient::new();
        assert_eq!(client.server_url, MLX_SERVER_URL);
    }

    #[test]
    fn test_activation_stats() {
        let stats = ActivationStats {
            values: vec![1.0, 2.0, 3.0, 4.0, 5.0],
        };
        assert_eq!(stats.mean(), 3.0);
        assert_eq!(stats.max(), 5.0);
        assert!(stats.variance() > 0.0);
    }

    #[test]
    fn test_entropy_computation() {
        let client = GenerationClient::new();
        let values = vec![0.5, 0.3, 0.2];
        let entropy = client.compute_entropy(&values);
        assert!(entropy > 0.0);
    }
}
