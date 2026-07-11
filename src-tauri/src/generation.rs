//! MLX server integration: streaming generation, KV cache extraction, signal computation.
//!
//! Signal computation logic lives in `eigen_pipeline` crate.
//! This module keeps the HTTP-dependent GenerationClient.

pub use mlx_server::Message as ChatMessage;
use crate::mlx::{SOCRATIC_SERVER_PORT, MLX_SERVER_HOST};

// Re-export signal computation from the crate
pub use eigen_pipeline::generation::{
    KVCache, LayerCache, ZoneSummary,
    GenerationInternalsResponse, InternalsPayload, PerTokenSignal, TokenMetrics,
    ActivationStats, zone_activation, compute_entropy, placeholder_signals,
    compute_signals_from_kv, compute_kv_signals, map_internals_to_signals,
};

pub use crate::python::NeurotransmitterSignals;

const MLX_SERVER_PORT: u16 = SOCRATIC_SERVER_PORT;

pub struct GenerationClient {
    mlx_client: mlx_server::MlxClient,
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
        }
    }

    /// Stream tokens from MLX, computing per-token neurotransmitter signals.
    ///
    /// If `session_id` is provided, the server preserves the KV cache across turns
    /// for that session, enabling multi-turn conversation without recomputation.
    /// Result of generate_stream including optional per-layer measurements.
    pub async fn generate_stream(
        &self,
        messages: Vec<ChatMessage>,
        turn_idx: i32,
        session_id: Option<String>,
    ) -> Result<(String, Vec<NeurotransmitterSignals>, bool, Option<Vec<f64>>), String> {
        use futures::StreamExt;

        let req = mlx_server::CompletionRequest {
            model: "default".to_string(),
            messages,
            max_tokens: Some(2048),
            temperature: Some(0.7),
            stream: true,
            session_id,
        };

        let stream = self.mlx_client.stream(&req);
        tokio::pin!(stream);
        let mut text = String::new();
        let mut token_idx = 0;

        while let Some(chunk_result) = stream.next().await {
            match chunk_result {
                Ok(chunk) => {
                    if chunk.done { break; }
                    if !chunk.content.is_empty() {
                        text.push_str(&chunk.content);
                        token_idx += 1;
                    }
                }
                Err(e) => return Err(format!("MLX stream error: {}", e)),
            }
        }

        // Fetch real signals from server (server stores last generation's internals)
        let (signals, signals_real, per_layer_means) = match self.fetch_generation_internals().await {
            Ok(internals) => {
                log::info!("[Signals] Fetched real signals: {} tokens", internals.internals.per_token_signals.len());
                let sigs = map_internals_to_signals(&internals, turn_idx);

                // Extract real per-layer means from keys/values arrays
                let layer_means = if !internals.internals.keys.is_empty() {
                    // Use last token's per-layer data (most representative of final state)
                    let keys = internals.internals.keys.last().unwrap();
                    let values = internals.internals.values.last().unwrap_or(keys);
                    let means: Vec<f64> = keys.iter().zip(values.iter())
                        .map(|(k, v)| (k.abs() + v.abs()) / 2.0)
                        .collect();
                    log::info!("[Signals] Real per-layer data: {} layers", means.len());
                    Some(means)
                } else {
                    log::warn!("[Signals] No per-layer keys/values in generation_internals");
                    None
                };

                (sigs, true, layer_means)
            }
            Err(e) => {
                log::warn!("[Signals] Failed to fetch real signals, using placeholders: {}", e);
                ((0..token_idx).map(|i| placeholder_signals(turn_idx, i, &text)).collect(), false, None)
            }
        };

        Ok((text, signals, signals_real, per_layer_means))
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

    pub fn compute_signals_from_kv_cache(&self, kv_cache: &KVCache, turn_idx: i32) -> Vec<NeurotransmitterSignals> {
        compute_signals_from_kv(kv_cache, turn_idx)
    }

    /// Fetch real signal data from the server after generation completes.
    async fn fetch_generation_internals(&self) -> Result<GenerationInternalsResponse, String> {
        let url = format!("http://{}:{}/v1/generation_internals", MLX_SERVER_HOST, MLX_SERVER_PORT);
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| format!("HTTP client: {}", e))?;

        let resp = client.post(&url)
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|e| format!("generation_internals request failed: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("generation_internals failed: {}", resp.status()));
        }

        resp.json().await
            .map_err(|e| format!("Failed to parse generation_internals: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generation_client_creation() {
        let _client = GenerationClient::new();
    }

    #[test]
    fn test_chat_message_compat() {
        let msg = ChatMessage { role: "user".to_string(), content: "hello".to_string() };
        assert_eq!(msg.role, "user");
        assert_eq!(ChatMessage::system("You are helpful").role, "system");
    }
}
