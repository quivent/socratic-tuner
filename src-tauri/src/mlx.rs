//! MLX inference server integration
//!
//! Manages the MLX server process and communicates with it via HTTP.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

const MLX_SERVER_PORT: u16 = 8080;
const MLX_SERVER_HOST: &str = "127.0.0.1";

/// Model ID to HuggingFace path mapping
pub fn get_model_path(model_id: &str) -> Result<String, String> {
    match model_id {
        "1B" => Ok("mlx-community/Llama-3.2-1B-Instruct-4bit".to_string()),
        "3B" => Ok("mlx-community/Llama-3.2-3B-Instruct-4bit".to_string()),
        "70B" => Ok("mlx-community/Llama-3.3-70B-Instruct-4bit".to_string()),
        _ => Err(format!("Unknown model ID: {}", model_id)),
    }
}

/// MLX server status response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLXServerStatus {
    pub running: bool,
    pub model_loaded: Option<String>,
    pub error: Option<String>,
}

/// MLX model info from /v1/models endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLXModelInfo {
    pub id: String,
    pub object: String,
    pub created: i64,
    pub owned_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLXModelsResponse {
    pub object: String,
    pub data: Vec<MLXModelInfo>,
}

/// Memory statistics
#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub system_total: u64,   // MB
    pub system_used: u64,    // MB
    pub system_free: u64,    // MB
    pub process_memory: u64, // MB (MLX server process)
}

/// MLX server manager
pub struct MLXManager {
    process: Arc<Mutex<Option<Child>>>,
    http_client: reqwest::blocking::Client,
    current_model: Arc<Mutex<Option<String>>>,
    adapter_weights: Arc<Mutex<Option<HashMap<String, Vec<f32>>>>>,
    speculative_config: Arc<Mutex<crate::speculative::SpeculativeConfig>>,
    speculative_stats: Arc<Mutex<Option<crate::speculative::SpeculativeStats>>>,
}

impl MLXManager {
    pub fn new() -> Self {
        MLXManager {
            process: Arc::new(Mutex::new(None)),
            http_client: reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("Failed to create HTTP client"),
            current_model: Arc::new(Mutex::new(None)),
            adapter_weights: Arc::new(Mutex::new(None)),
            speculative_config: Arc::new(Mutex::new(
                crate::speculative::SpeculativeConfig::default(),
            )),
            speculative_stats: Arc::new(Mutex::new(None)),
        }
    }

    /// Check if MLX server is running by querying /v1/models
    pub fn check_status(&self) -> MLXServerStatus {
        let url = format!("http://{}:{}/v1/models", MLX_SERVER_HOST, MLX_SERVER_PORT);

        match self.http_client.get(&url).send() {
            Ok(response) => {
                if response.status().is_success() {
                    // Try to parse the response to get model info
                    match response.json::<MLXModelsResponse>() {
                        Ok(models_response) => {
                            let model_loaded = if !models_response.data.is_empty() {
                                Some(models_response.data[0].id.clone())
                            } else {
                                None
                            };

                            // Update current model cache
                            *self.current_model.lock().unwrap() = model_loaded.clone();

                            MLXServerStatus {
                                running: true,
                                model_loaded,
                                error: None,
                            }
                        }
                        Err(e) => MLXServerStatus {
                            running: true,
                            model_loaded: None,
                            error: Some(format!("Failed to parse models response: {}", e)),
                        },
                    }
                } else {
                    MLXServerStatus {
                        running: false,
                        model_loaded: None,
                        error: Some(format!("Server returned status: {}", response.status())),
                    }
                }
            }
            Err(_) => {
                // Server not responding - check if process exists
                let process_alive = self.process.lock().unwrap().is_some();
                MLXServerStatus {
                    running: false,
                    model_loaded: None,
                    error: if process_alive {
                        Some("Process exists but not responding".to_string())
                    } else {
                        None
                    },
                }
            }
        }
    }

    /// Start MLX server with a specific model
    pub fn start_server(&self, model_id: &str) -> Result<(), String> {
        // Check if already running
        if self.check_status().running {
            return Err("MLX server already running".to_string());
        }

        // Get model path
        let model_path = get_model_path(model_id)?;

        // Start the Socratic server (custom fork with internal state extraction)
        // Set MLX_FORK_PATH env var to override, otherwise defaults to ~/mlx-fork/mlx-lm
        let socratic_server = std::env::var("MLX_FORK_PATH")
            .map(|p| std::path::PathBuf::from(p).join("socratic_server.py"))
            .unwrap_or_else(|_| {
                std::env::var("HOME")
                    .map(|h| std::path::PathBuf::from(h).join("mlx-fork/mlx-lm/socratic_server.py"))
                    .unwrap_or_else(|_| std::path::PathBuf::from("socratic_server.py"))
            });

        let child = Command::new("python3")
            .arg(&socratic_server)
            .arg("--model")
            .arg(&model_path)
            .arg("--port")
            .arg(MLX_SERVER_PORT.to_string())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to start Socratic MLX server: {}", e))?;

        // Store process handle
        *self.process.lock().unwrap() = Some(child);

        // Store model ID
        *self.current_model.lock().unwrap() = Some(model_id.to_string());

        // Wait a moment for server to start
        std::thread::sleep(std::time::Duration::from_secs(2));

        Ok(())
    }

    /// Stop the MLX server
    pub fn stop_server(&self) -> Result<(), String> {
        let mut process_guard = self.process.lock().unwrap();

        if let Some(mut child) = process_guard.take() {
            // Try graceful shutdown first
            if let Err(e) = child.kill() {
                return Err(format!("Failed to kill MLX server: {}", e));
            }

            // Wait for process to exit
            let _ = child.wait();

            // Clear current model
            *self.current_model.lock().unwrap() = None;

            Ok(())
        } else {
            Err("No MLX server process running".to_string())
        }
    }

    /// Load a model (requires server restart in MLX)
    pub fn load_model(&self, model_id: &str) -> Result<(), String> {
        // MLX server loads model on startup, so we need to restart
        if self.check_status().running {
            self.stop_server()?;
            std::thread::sleep(std::time::Duration::from_millis(500));
        }

        self.start_server(model_id)
    }

    /// Unload current model (stop server)
    pub fn unload_model(&self) -> Result<(), String> {
        self.stop_server()
    }

    /// Get system memory statistics
    pub fn get_memory_stats(&self) -> MemoryStats {
        use sysinfo::{Pid, ProcessesToUpdate, System};

        let mut sys = System::new_all();
        sys.refresh_all();

        // Get system memory
        let total_mem = sys.total_memory() / 1024 / 1024; // Convert to MB
        let used_mem = sys.used_memory() / 1024 / 1024;
        let free_mem = sys.available_memory() / 1024 / 1024;

        // Get MLX server process memory if running
        let process_mem = if let Some(child) = self.process.lock().unwrap().as_ref() {
            if let Some(pid) = child.id().try_into().ok() {
                let pid = Pid::from_u32(pid);
                sys.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                if let Some(process) = sys.process(pid) {
                    process.memory() / 1024 / 1024
                } else {
                    0
                }
            } else {
                0
            }
        } else {
            0
        };

        MemoryStats {
            system_total: total_mem,
            system_used: used_mem,
            system_free: free_mem,
            process_memory: process_mem,
        }
    }

    /// Get current loaded model ID
    pub fn get_current_model(&self) -> Option<String> {
        self.current_model.lock().unwrap().clone()
    }

    /// Get speculative decoding configuration
    pub fn get_speculative_config(&self) -> Result<crate::speculative::SpeculativeConfig, String> {
        Ok(self.speculative_config.lock().unwrap().clone())
    }

    /// Set speculative decoding configuration
    pub fn set_speculative_config(
        &self,
        config: crate::speculative::SpeculativeConfig,
    ) -> Result<(), String> {
        *self.speculative_config.lock().unwrap() = config;
        Ok(())
    }

    /// Get speculative decoding statistics from last generation
    pub fn get_speculative_stats(
        &self,
    ) -> Result<Option<crate::speculative::SpeculativeStats>, String> {
        Ok(self.speculative_stats.lock().unwrap().clone())
    }

    /// Set speculative decoding statistics (called after generation)
    pub fn set_speculative_stats(
        &self,
        stats: crate::speculative::SpeculativeStats,
    ) -> Result<(), String> {
        *self.speculative_stats.lock().unwrap() = Some(stats);
        Ok(())
    }

    /// Send a completion request to MLX server
    #[allow(dead_code)]
    pub fn complete(&self, prompt: &str, max_tokens: u32) -> Result<String, String> {
        let url = format!(
            "http://{}:{}/v1/completions",
            MLX_SERVER_HOST, MLX_SERVER_PORT
        );

        let request_body = serde_json::json!({
            "prompt": prompt,
            "max_tokens": max_tokens,
            "temperature": 0.7,
        });

        let response = self
            .http_client
            .post(&url)
            .json(&request_body)
            .send()
            .map_err(|e| format!("Failed to send completion request: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Server returned error: {}", response.status()));
        }

        let response_json: Value = response
            .json()
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let text = response_json["choices"][0]["text"]
            .as_str()
            .unwrap_or("")
            .to_string();

        Ok(text)
    }

    /// Send a chat completion request to MLX server
    #[allow(dead_code)]
    pub fn chat_complete(&self, messages: Vec<(String, String)>) -> Result<String, String> {
        let url = format!(
            "http://{}:{}/v1/chat/completions",
            MLX_SERVER_HOST, MLX_SERVER_PORT
        );

        let messages_json: Vec<Value> = messages
            .into_iter()
            .map(|(role, content)| {
                serde_json::json!({
                    "role": role,
                    "content": content,
                })
            })
            .collect();

        let request_body = serde_json::json!({
            "messages": messages_json,
            "max_tokens": 1024,
            "temperature": 0.7,
        });

        let response = self
            .http_client
            .post(&url)
            .json(&request_body)
            .send()
            .map_err(|e| format!("Failed to send chat request: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Server returned error: {}", response.status()));
        }

        let response_json: Value = response
            .json()
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let text = response_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        Ok(text)
    }

    /// Send a chat completion request with KV cache extraction
    pub fn chat_complete_with_kv_cache(
        &self,
        messages: Vec<(String, String)>,
    ) -> Result<ChatCompletionWithKV, String> {
        let url = format!(
            "http://{}:{}/v1/chat/completions",
            MLX_SERVER_HOST, MLX_SERVER_PORT
        );

        let messages_json: Vec<Value> = messages
            .into_iter()
            .map(|(role, content)| {
                serde_json::json!({
                    "role": role,
                    "content": content,
                })
            })
            .collect();

        let request_body = serde_json::json!({
            "messages": messages_json,
            "max_tokens": 1024,
            "temperature": 0.7,
            "return_kv_cache": true, // Request KV cache
        });

        let response = self
            .http_client
            .post(&url)
            .json(&request_body)
            .send()
            .map_err(|e| format!("Failed to send chat request: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Server returned error: {}", response.status()));
        }

        let response_json: Value = response
            .json()
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let text = response_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        // Parse KV cache if available
        let kv_cache = if let Some(kv_data) = response_json.get("kv_cache") {
            serde_json::from_value(kv_data.clone()).ok()
        } else {
            None
        };

        // Parse pre-computed zone summary from Socratic server
        let zone_summary = response_json
            .get("internals")
            .and_then(|i| i.get("zone_summary"))
            .and_then(|z| serde_json::from_value(z.clone()).ok());

        // Parse per-token internals from Socratic server
        let token_internals = response_json
            .get("internals")
            .and_then(|i| i.get("tokens"))
            .and_then(|t| serde_json::from_value(t.clone()).ok());

        Ok(ChatCompletionWithKV {
            text,
            kv_cache,
            num_heads: response_json
                .get("num_heads")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize),
            head_dim: response_json
                .get("head_dim")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize),
            zone_summary,
            token_internals,
        })
    }

    /// Get current adapter weights (for saving)
    pub fn get_adapter_weights(&self) -> Option<HashMap<String, Vec<f32>>> {
        self.adapter_weights.lock().unwrap().clone()
    }

    /// Load adapter weights into session
    pub fn load_adapter_weights(
        &mut self,
        weights: HashMap<String, Vec<f32>>,
    ) -> Result<(), String> {
        // Store weights in memory
        *self.adapter_weights.lock().unwrap() = Some(weights.clone());

        // In a full implementation, this would send weights to MLX server
        // For now, just store them locally
        // TODO: Implement MLX server adapter loading via HTTP API

        Ok(())
    }

    /// Clear loaded adapter weights
    pub fn clear_adapter_weights(&mut self) -> Result<(), String> {
        *self.adapter_weights.lock().unwrap() = None;
        Ok(())
    }

}

/// Call the /v1/train/socratic endpoint for real training
/// Standalone async function to avoid Send issues with MutexGuard
pub async fn train_socratic(
    request: SocraticTrainingRequest,
) -> Result<TrainingResult, String> {
    let url = format!(
        "http://{}:{}/v1/train/socratic",
        MLX_SERVER_HOST, MLX_SERVER_PORT
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Training request failed: {}", e))?;

    if !response.status().is_success() {
        let error = response.text().await.unwrap_or_default();
        return Err(format!("Training failed: {}", error));
    }

    let result: TrainingResult = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse training result: {}", e))?;

    Ok(result)
}

/// Extract steering vector from high-quality turns
/// Standalone async function to avoid Send issues with MutexGuard
pub async fn extract_steering(
    turns: Vec<SteeringTurn>,
    quality_threshold: f64,
) -> Result<SteeringVectorResult, String> {
    let url = format!(
        "http://{}:{}/v1/steering/extract",
        MLX_SERVER_HOST, MLX_SERVER_PORT
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let request_body = serde_json::json!({
        "turns": turns,
        "quality_threshold": quality_threshold,
    });

    let response = client
        .post(&url)
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("Steering extraction failed: {}", e))?;

    if !response.status().is_success() {
        let error = response.text().await.unwrap_or_default();
        return Err(format!("Steering extraction failed: {}", error));
    }

    let result: SteeringVectorResult = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse steering result: {}", e))?;

    Ok(result)
}

/// Apply steering vector to current model
/// Standalone async function to avoid Send issues with MutexGuard
pub async fn apply_steering(vector_path: &str, scale: f64) -> Result<(), String> {
    let url = format!(
        "http://{}:{}/v1/steering/apply",
        MLX_SERVER_HOST, MLX_SERVER_PORT
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let request_body = serde_json::json!({
        "vector_path": vector_path,
        "scale": scale,
    });

    let response = client
        .post(&url)
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("Apply steering failed: {}", e))?;

    if !response.status().is_success() {
        let error = response.text().await.unwrap_or_default();
        return Err(format!("Apply steering failed: {}", error));
    }

    Ok(())
}

/// Remove steering vector from current model
/// Standalone async function to avoid Send issues with MutexGuard
pub async fn remove_steering() -> Result<(), String> {
    let url = format!(
        "http://{}:{}/v1/steering/remove",
        MLX_SERVER_HOST, MLX_SERVER_PORT
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let response = client
        .post(&url)
        .send()
        .await
        .map_err(|e| format!("Remove steering failed: {}", e))?;

    if !response.status().is_success() {
        let error = response.text().await.unwrap_or_default();
        return Err(format!("Remove steering failed: {}", error));
    }

    Ok(())
}

/// Chat completion response with KV cache
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionWithKV {
    pub text: String,
    pub kv_cache: Option<KVCacheData>,
    pub num_heads: Option<usize>,
    pub head_dim: Option<usize>,
    /// Pre-computed zone signals from Socratic server
    pub zone_summary: Option<ZoneSummary>,
    /// Per-token internal state from Socratic server
    pub token_internals: Option<Vec<TokenInternals>>,
}

/// KV cache data structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVCacheData {
    pub keys: Vec<Vec<f32>>,
    pub values: Vec<Vec<f32>>,
    pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,
}

/// Pre-computed zone signals from Socratic server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneSummary {
    pub glu: f64,  // Glutamate (encoding)
    pub gaba: f64, // GABA (consolidation delta)
    pub ach: f64,  // Acetylcholine (attention)
    pub ne: f64,   // Norepinephrine (amplification)
    pub da: f64,   // Dopamine (improvement delta)
}

/// Per-token internal state from Socratic server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenInternals {
    pub token_idx: i32,
    pub token_id: i32,
    pub token_text: Option<String>,
    pub entropy: f64,
    pub perplexity: f64,
    pub confidence: f64,
    pub zone_stats: Option<Vec<ZoneStats>>,
}

/// Zone statistics for a single zone
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneStats {
    pub zone_name: String,
    pub mean_abs: f64,
    pub max_abs: f64,
    pub sparsity: f64,
    pub std_dev: f64,
    pub delta: f64,
}

impl Default for MLXManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for MLXManager {
    fn drop(&mut self) {
        // Clean up: stop server on drop
        let _ = self.stop_server();
    }
}

/// Socratic training request structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocraticTrainingRequest {
    pub turns: Vec<TrainingTurn>,
    pub base_adapter: Option<String>,
    pub output_path: String,
    pub config: TrainingConfig,
}

/// Individual training turn with signals and weight
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingTurn {
    pub prompt: String,
    pub response: String,
    pub signals: SignalsJson,
    pub weight: f64,
}

/// Signals in JSON format for API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalsJson {
    pub dopamine_peak: f64,
    pub gaba_mean: f64,
    pub ne_mean: f64,
    pub total_delta: f64,
}

/// Training configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingConfig {
    pub learning_rate: f64,
    pub iterations: i32,
    pub lora_rank: i32,
}

/// Training result from MLX server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingResult {
    pub success: bool,
    pub adapter_path: String,
    pub before_perplexity: f64,
    pub after_perplexity: f64,
    pub improvement: f64,
    pub turns_used: usize,
}

/// Steering vector extraction turn
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteeringTurn {
    pub prompt: String,
    pub response: String,
    pub quality_score: f64,
}

/// Steering vector extraction result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteeringVectorResult {
    pub vector_path: String,
    pub turns_used: usize,
    pub avg_quality: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_path_mapping() {
        assert_eq!(
            get_model_path("1B").unwrap(),
            "mlx-community/Llama-3.2-1B-Instruct-4bit"
        );
        assert_eq!(
            get_model_path("3B").unwrap(),
            "mlx-community/Llama-3.2-3B-Instruct-4bit"
        );
        assert_eq!(
            get_model_path("70B").unwrap(),
            "mlx-community/Llama-3.3-70B-Instruct-4bit"
        );
        assert!(get_model_path("invalid").is_err());
    }
}
