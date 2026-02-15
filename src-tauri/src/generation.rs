//! MLX server integration: streaming generation, KV cache extraction, signal computation.

use serde::{Deserialize, Serialize};

pub use mlx_server::Message as ChatMessage;
use crate::mlx::{SOCRATIC_SERVER_PORT, MLX_SERVER_HOST};

const MLX_SERVER_PORT: u16 = SOCRATIC_SERVER_PORT;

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

pub struct GenerationClient {
    mlx_client: mlx_server::MlxClient,
    model_id: String,
}

impl Default for GenerationClient {
    fn default() -> Self {
        Self::new()
    }
}

fn mlx_config() -> mlx_server::MlxConfig {
    mlx_server::MlxConfig {
        port: MLX_SERVER_PORT,
        host: MLX_SERVER_HOST.to_string(),
        timeout_secs: 120,
        ..Default::default()
    }
}

impl GenerationClient {
    pub fn new() -> Self {
        Self {
            mlx_client: mlx_server::MlxClient::new(mlx_config()),
            model_id: "3B".to_string(),
        }
    }

    pub fn with_model(model_id: &str) -> Self {
        Self {
            mlx_client: mlx_server::MlxClient::new(mlx_config()),
            model_id: model_id.to_string(),
        }
    }

    pub fn set_model(&mut self, model_id: &str) {
        self.model_id = model_id.to_string();
    }

    /// Stream tokens from MLX, computing per-token neurotransmitter signals.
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
        let mut text = String::new();
        let mut token_idx = 0;
        let mut signals = Vec::new();

        while let Some(chunk_result) = stream.next().await {
            match chunk_result {
                Ok(chunk) => {
                    if chunk.done { break; }
                    if !chunk.content.is_empty() {
                        text.push_str(&chunk.content);
                        token_idx += 1;
                        // TODO: Replace with real KV-based computation
                        signals.push(placeholder_signals(turn_idx, token_idx, &text));
                    }
                }
                Err(e) => return Err(format!("MLX stream error: {}", e)),
            }
        }

        Ok((text, signals))
    }

    pub async fn get_kv_cache(&self, request_id: &str) -> Result<KVCache, String> {
        let url = format!("http://{}:{}/v1/kv_cache", MLX_SERVER_HOST, MLX_SERVER_PORT);

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

        #[derive(serde::Serialize)]
        struct Req { request_id: String }

        #[derive(serde::Deserialize)]
        struct Resp {
            #[allow(dead_code)]
            request_id: String,
            cache: KVCache,
        }

        let response = client
            .post(&url)
            .json(&Req { request_id: request_id.to_string() })
            .send()
            .await
            .map_err(|e| format!("Failed to request KV cache: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("KV cache request failed: {}", response.status()));
        }

        response.json::<Resp>().await
            .map(|r| r.cache)
            .map_err(|e| format!("Failed to parse KV cache response: {}", e))
    }

    pub fn compute_signals_from_kv(&self, kv_cache: &KVCache, turn_idx: i32) -> Vec<NeurotransmitterSignals> {
        let num_tokens = match kv_cache.layers.first() {
            Some(layer) => layer.k_cache.len(),
            None => return Vec::new(),
        };
        (0..num_tokens)
            .map(|i| self.compute_kv_signals(kv_cache, turn_idx, i as i32))
            .collect()
    }

    fn compute_kv_signals(&self, kv_cache: &KVCache, turn_idx: i32, token_idx: i32) -> NeurotransmitterSignals {
        let pos = token_idx as usize;

        let glu = zone_activation(kv_cache, 0, 10, pos);
        let gaba_act = zone_activation(kv_cache, 10, 20, pos);
        let ach_act = zone_activation(kv_cache, 20, 50, pos);
        let ne_act = zone_activation(kv_cache, 50, 70, pos);
        let da_act = zone_activation(kv_cache, 70, 80, pos);

        let gaba = if gaba_act.values.len() >= 2 {
            let start = gaba_act.values.first().unwrap_or(&0.0);
            let end = gaba_act.values.last().unwrap_or(&0.0);
            -((end - start).abs())
        } else {
            gaba_act.mean()
        };

        let all_activations: Vec<f64> = kv_cache.layers.iter()
            .filter_map(|layer| {
                layer.k_cache.get(pos).map(|k| k.iter().map(|&v| v.abs() as f64).sum::<f64>() / k.len() as f64)
            })
            .collect();

        let entropy = compute_entropy(&all_activations);
        let threshold = all_activations.iter().sum::<f64>() / all_activations.len() as f64;
        let active = all_activations.iter().filter(|&&v| v > threshold).count();

        NeurotransmitterSignals {
            turn_idx,
            token_idx,
            gaba,
            dopamine: if token_idx > 0 { da_act.mean() - ne_act.mean() } else { 0.0 },
            ne: ne_act.max(),
            glutamate: glu.mean(),
            ach: compute_entropy(&ach_act.values),
            serotonin: 1.0 / (1.0 + gaba_act.variance()),
            entropy,
            perplexity: entropy.exp(),
            attention_sparsity: active as f64 / all_activations.len() as f64,
        }
    }
}

// --- Pure functions ---

fn zone_activation(kv_cache: &KVCache, start: usize, end: usize, pos: usize) -> ActivationStats {
    let values: Vec<f64> = kv_cache.layers.iter()
        .filter(|l| l.layer_idx >= start && l.layer_idx < end)
        .filter_map(|l| l.k_cache.get(pos).map(|k| k.iter().map(|&v| v.abs() as f64).sum::<f64>() / k.len() as f64))
        .collect();
    ActivationStats { values }
}

fn compute_entropy(values: &[f64]) -> f64 {
    if values.is_empty() { return 0.0; }
    let sum: f64 = values.iter().sum();
    if sum == 0.0 { return 0.0; }
    -values.iter().map(|&v| v / sum).filter(|&p| p > 0.0).map(|p| p * p.ln()).sum::<f64>()
}

/// Placeholder signals until real KV extraction is wired.
fn placeholder_signals(turn_idx: i32, token_idx: i32, text: &str) -> NeurotransmitterSignals {
    use std::f64::consts::PI;
    let total = text.split_whitespace().count() as f64;
    let phase = if total > 0.0 { (token_idx as f64 / total) * PI } else { 0.0 };

    NeurotransmitterSignals {
        turn_idx,
        token_idx,
        gaba: 0.5 + 0.3 * (phase * 2.0).sin(),
        dopamine: if token_idx % 10 == 0 { 0.8 } else { 0.2 + 0.1 * phase.sin() },
        ne: 0.6 + 0.2 * (phase * 1.5).cos(),
        glutamate: 0.4 + 0.3 * phase.sin(),
        ach: 0.5 + 0.2 * (phase * 3.0).cos(),
        serotonin: 0.5,
        entropy: 2.0 + 0.5 * (phase * 3.0).sin(),
        perplexity: 10.0 + 5.0 * (phase * 2.0).cos(),
        attention_sparsity: 0.4 + 0.2 * phase.sin(),
    }
}

struct ActivationStats {
    values: Vec<f64>,
}

impl ActivationStats {
    fn mean(&self) -> f64 {
        if self.values.is_empty() { return 0.0; }
        self.values.iter().sum::<f64>() / self.values.len() as f64
    }

    fn max(&self) -> f64 {
        self.values.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
    }

    fn variance(&self) -> f64 {
        if self.values.is_empty() { return 0.0; }
        let m = self.mean();
        self.values.iter().map(|&x| (x - m).powi(2)).sum::<f64>() / self.values.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_generation_client_creation() {
        assert_eq!(GenerationClient::new().model_id, "3B");
    }

    #[test]
    fn test_activation_stats() {
        let s = ActivationStats { values: vec![1.0, 2.0, 3.0, 4.0, 5.0] };
        assert_eq!(s.mean(), 3.0);
        assert_eq!(s.max(), 5.0);
        assert!(s.variance() > 0.0);
    }

    #[test]
    fn test_entropy_computation() {
        assert!(compute_entropy(&[0.5, 0.3, 0.2]) > 0.0);
    }

    #[test]
    fn test_chat_message_compat() {
        let msg = ChatMessage { role: "user".to_string(), content: "hello".to_string() };
        assert_eq!(msg.role, "user");
        assert_eq!(ChatMessage::system("You are helpful").role, "system");
    }
}
