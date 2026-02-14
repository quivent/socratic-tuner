//! Real MLX server integration for generation and KV cache extraction
//!
//! This module handles:
//! - HTTP streaming to MLX server via mlx_server::MlxClient
//! - Real-time token generation
//! - KV cache extraction from server
//! - Neurotransmitter signal computation from KV values
//!
//! The HTTP client and streaming SSE parsing are delegated to the shared
//! `mlx-server` crate, eliminating duplicated HTTP/SSE code.

use serde::{Deserialize, Serialize};

/// Re-export mlx_server::Message as ChatMessage for backward compatibility.
/// All consumers use `ChatMessage { role, content }` struct literals which
/// work identically since both types have the same fields.
pub use mlx_server::Message as ChatMessage;

/// MLX server configuration
const MLX_SERVER_PORT: u16 = 8081;
const MLX_SERVER_HOST: &str = "127.0.0.1";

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

/// Generation client for MLX server.
///
/// Uses `mlx_server::MlxClient` for HTTP communication (streaming completions),
/// while keeping Socratic-specific signal computation in this module.
pub struct GenerationClient {
    mlx_client: mlx_server::MlxClient,
    /// Current model ID for tokenization (e.g., "1B", "3B", "70B")
    model_id: String,
}

impl Default for GenerationClient {
    fn default() -> Self {
        Self::new()
    }
}

impl GenerationClient {
    /// Create a new generation client pointing at the Socratic server (port 8081).
    pub fn new() -> Self {
        let config = mlx_server::MlxConfig {
            port: MLX_SERVER_PORT,
            host: MLX_SERVER_HOST.to_string(),
            timeout_secs: 120,
            ..Default::default()
        };

        Self {
            mlx_client: mlx_server::MlxClient::new(config),
            model_id: "3B".to_string(),
        }
    }

    /// Create client with specific model
    pub fn with_model(model_id: &str) -> Self {
        let config = mlx_server::MlxConfig {
            port: MLX_SERVER_PORT,
            host: MLX_SERVER_HOST.to_string(),
            timeout_secs: 120,
            ..Default::default()
        };

        Self {
            mlx_client: mlx_server::MlxClient::new(config),
            model_id: model_id.to_string(),
        }
    }

    /// Set the model ID for tokenization
    pub fn set_model(&mut self, model_id: &str) {
        self.model_id = model_id.to_string();
    }

    /// Generate text with streaming, returning accumulated response and signals.
    ///
    /// Uses `mlx_server::MlxClient::stream()` for the HTTP/SSE layer, then
    /// computes per-token neurotransmitter signals on top of the text stream.
    pub async fn generate_stream(
        &self,
        messages: Vec<ChatMessage>,
        turn_idx: i32,
    ) -> Result<(String, Vec<NeurotransmitterSignals>), String> {
        use futures::StreamExt;

        let req = mlx_server::CompletionRequest {
            model: "default".to_string(),
            messages,
            max_tokens: Some(2048),
            temperature: Some(0.7),
            stream: true,
        };

        let stream = self.mlx_client.stream(&req);
        tokio::pin!(stream);
        let mut accumulated_text = String::new();
        let mut token_idx = 0;
        let mut token_signals = Vec::new();

        while let Some(chunk_result) = stream.next().await {
            match chunk_result {
                Ok(chunk) => {
                    if chunk.done {
                        break;
                    }
                    if !chunk.content.is_empty() {
                        accumulated_text.push_str(&chunk.content);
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
                Err(e) => {
                    return Err(format!("MLX stream error: {}", e));
                }
            }
        }

        Ok((accumulated_text, token_signals))
    }

    /// Request KV cache from MLX server
    /// Note: This requires MLX server to support KV cache extraction endpoint
    pub async fn get_kv_cache(&self, request_id: &str) -> Result<KVCache, String> {
        // KV cache endpoint is Socratic-specific, use raw reqwest
        let url = format!(
            "http://{}:{}/v1/kv_cache",
            MLX_SERVER_HOST, MLX_SERVER_PORT
        );

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

        #[derive(serde::Serialize)]
        struct KVCacheRequest {
            request_id: String,
        }

        #[derive(serde::Deserialize)]
        struct KVCacheResponse {
            #[allow(dead_code)]
            request_id: String,
            cache: KVCache,
        }

        let response = client
            .post(&url)
            .json(&KVCacheRequest {
                request_id: request_id.to_string(),
            })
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
        let token_pos = token_idx as usize;

        // Extract activations per zone
        let glu_activations = self.zone_activation(kv_cache, 0, 10, token_pos);
        let gaba_activations = self.zone_activation(kv_cache, 10, 20, token_pos);
        let ach_activations = self.zone_activation(kv_cache, 20, 50, token_pos);
        let ne_activations = self.zone_activation(kv_cache, 50, 70, token_pos);
        let da_activations = self.zone_activation(kv_cache, 70, 80, token_pos);

        let glutamate = glu_activations.mean();

        let gaba = if gaba_activations.values.len() >= 2 {
            let start = gaba_activations.values.first().unwrap_or(&0.0);
            let end = gaba_activations.values.last().unwrap_or(&0.0);
            -((end - start).abs())
        } else {
            gaba_activations.mean()
        };

        let ach = self.compute_entropy(&ach_activations.values);
        let ne = ne_activations.max();

        let dopamine = if token_idx > 0 {
            da_activations.mean() - ne_activations.mean()
        } else {
            0.0
        };

        let serotonin = 1.0 / (1.0 + gaba_activations.variance());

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

        let sum: f64 = values.iter().sum();
        if sum == 0.0 {
            return 0.0;
        }

        let probs: Vec<f64> = values.iter().map(|&v| v / sum).collect();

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
        // Verify client was created with correct model_id
        assert_eq!(client.model_id, "3B");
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

    #[test]
    fn test_chat_message_compat() {
        // Verify ChatMessage (re-export of mlx_server::Message) works with struct literal syntax
        let msg = ChatMessage {
            role: "user".to_string(),
            content: "hello".to_string(),
        };
        assert_eq!(msg.role, "user");
        assert_eq!(msg.content, "hello");

        // Verify convenience constructors from mlx_server::Message
        let sys = ChatMessage::system("You are helpful");
        assert_eq!(sys.role, "system");
    }
}
