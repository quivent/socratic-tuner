//! MLX inference server integration
//!
//! Manages the MLX server process and communicates with it via HTTP.
//! Supports two backends:
//! - Eigen: Fast inference with speculative decoding (~/Eigen/eigen llm serve)
//! - Socratic: Research features with training, steering, and KV cache extraction

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

const EIGEN_SERVER_PORT: u16 = 8000;
const SOCRATIC_SERVER_PORT: u16 = 8081;
const MLX_SERVER_HOST: &str = "127.0.0.1";

/// Backend type for MLX inference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MLXBackend {
    /// Eigen CLI - fast inference with speculative decoding
    Eigen,
    /// Socratic server - research features (training, steering, KV cache)
    #[default]
    Socratic,
}

impl MLXBackend {
    pub fn port(&self) -> u16 {
        match self {
            MLXBackend::Eigen => EIGEN_SERVER_PORT,
            MLXBackend::Socratic => SOCRATIC_SERVER_PORT,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            MLXBackend::Eigen => "Eigen",
            MLXBackend::Socratic => "Socratic",
        }
    }

    pub fn features(&self) -> Vec<&'static str> {
        match self {
            MLXBackend::Eigen => vec!["Speculative decoding", "1.5x faster", "Simple CLI"],
            MLXBackend::Socratic => vec!["Fine-tuning", "Steering vectors", "KV cache", "Embeddings"],
        }
    }
}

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

/// Speculative decoding configuration for server startup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeculativeSettings {
    pub enabled: bool,
    pub draft_model: String,
}

/// Type alias for adapter weights storage
type AdapterWeights = Arc<Mutex<Option<HashMap<String, Vec<f32>>>>>;

impl Default for SpeculativeSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            draft_model: "mlx-community/Llama-3.2-1B-Instruct-4bit".to_string(),
        }
    }
}

/// MLX server manager
pub struct MLXManager {
    process: Arc<Mutex<Option<Child>>>,
    http_client: reqwest::blocking::Client,
    current_model: Arc<Mutex<Option<String>>>,
    current_backend: Arc<Mutex<MLXBackend>>,
    speculative_settings: Arc<Mutex<SpeculativeSettings>>,
    adapter_weights: AdapterWeights,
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
            current_backend: Arc::new(Mutex::new(MLXBackend::default())),
            speculative_settings: Arc::new(Mutex::new(SpeculativeSettings::default())),
            adapter_weights: Arc::new(Mutex::new(None)),
            speculative_config: Arc::new(Mutex::new(
                crate::speculative::SpeculativeConfig::default(),
            )),
            speculative_stats: Arc::new(Mutex::new(None)),
        }
    }

    /// Get current backend
    pub fn get_backend(&self) -> MLXBackend {
        self.current_backend.lock().map(|g| *g).unwrap_or_default()
    }

    /// Set backend (requires server restart)
    pub fn set_backend(&self, backend: MLXBackend) {
        if let Ok(mut guard) = self.current_backend.lock() {
            *guard = backend;
        }
    }

    /// Get speculative settings
    pub fn get_speculative_settings(&self) -> SpeculativeSettings {
        self.speculative_settings.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// Set speculative settings
    pub fn set_speculative_settings(&self, settings: SpeculativeSettings) {
        if let Ok(mut guard) = self.speculative_settings.lock() {
            *guard = settings;
        }
    }

    /// Get current server port based on backend
    pub fn get_current_port(&self) -> u16 {
        self.get_backend().port()
    }

    /// Check if MLX server is running by querying /v1/models
    pub fn check_status(&self) -> MLXServerStatus {
        let port = self.get_current_port();
        let url = format!("http://{}:{}/v1/models", MLX_SERVER_HOST, port);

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
                            if let Ok(mut guard) = self.current_model.lock() {
                                *guard = model_loaded.clone();
                            }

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
                let process_alive = self.process.lock().map(|g| g.is_some()).unwrap_or(false);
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

    /// Start MLX server with a specific model using current backend settings
    pub fn start_server(&self, model_id: &str) -> Result<(), String> {
        // Check if already running
        if self.check_status().running {
            return Err("MLX server already running".to_string());
        }

        // Get model path
        let model_path = get_model_path(model_id)?;
        let backend = self.get_backend();
        let spec_settings = self.get_speculative_settings();

        let child = match backend {
            MLXBackend::Eigen => {
                // Use Eigen CLI: ~/Eigen/eigen llm serve
                let eigen_path = std::env::var("EIGEN_PATH")
                    .unwrap_or_else(|_| {
                        std::env::var("HOME")
                            .map(|h| format!("{}/Eigen/eigen", h))
                            .unwrap_or_else(|_| "eigen".to_string())
                    });

                let mut cmd = Command::new(&eigen_path);
                cmd.arg("llm")
                    .arg("serve")
                    .arg("--model")
                    .arg(&model_path)
                    .arg("--port")
                    .arg(EIGEN_SERVER_PORT.to_string());

                // Eigen has speculative decoding built-in by default
                // Use --no-draft to disable
                if !spec_settings.enabled {
                    cmd.arg("--no-draft");
                } else {
                    // Use custom draft model if specified
                    cmd.arg("--draft-model").arg(&spec_settings.draft_model);
                }

                cmd.stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|e| format!("Failed to start Eigen server: {}", e))?
            }
            MLXBackend::Socratic => {
                // Use Socratic server (custom fork with research features)
                let socratic_server = std::env::var("MLX_FORK_PATH")
                    .map(|p| std::path::PathBuf::from(p).join("socratic_server.py"))
                    .unwrap_or_else(|_| {
                        std::env::var("HOME")
                            .map(|h| std::path::PathBuf::from(h).join("mlx-fork/mlx-lm/socratic_server.py"))
                            .unwrap_or_else(|_| std::path::PathBuf::from("socratic_server.py"))
                    });

                let mut cmd = Command::new("python3");
                cmd.arg(&socratic_server)
                    .arg("--model")
                    .arg(&model_path)
                    .arg("--port")
                    .arg(SOCRATIC_SERVER_PORT.to_string());

                // Add speculative decoding to Socratic if enabled
                if spec_settings.enabled {
                    cmd.arg("--draft-model").arg(&spec_settings.draft_model);
                }

                cmd.stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|e| format!("Failed to start Socratic server: {}", e))?
            }
        };

        // Store process handle
        let mut process_guard = self.process.lock().map_err(|e| format!("Lock error: {}", e))?;
        *process_guard = Some(child);
        drop(process_guard);

        // Store model ID
        if let Ok(mut guard) = self.current_model.lock() {
            *guard = Some(model_id.to_string());
        }

        // Wait for server to start (Eigen is faster, Socratic needs more time)
        let wait_secs = match backend {
            MLXBackend::Eigen => 3,
            MLXBackend::Socratic => 5,
        };
        std::thread::sleep(std::time::Duration::from_secs(wait_secs));

        Ok(())
    }

    /// Start server with explicit backend and speculative settings
    pub fn start_server_with_options(
        &self,
        model_id: &str,
        backend: MLXBackend,
        speculative_enabled: bool,
        draft_model: Option<String>,
    ) -> Result<(), String> {
        // Update settings before starting
        self.set_backend(backend);
        self.set_speculative_settings(SpeculativeSettings {
            enabled: speculative_enabled,
            draft_model: draft_model.unwrap_or_else(|| {
                "mlx-community/Llama-3.2-1B-Instruct-4bit".to_string()
            }),
        });

        self.start_server(model_id)
    }

    /// Stop the MLX server
    pub fn stop_server(&self) -> Result<(), String> {
        let mut process_guard = self.process.lock().map_err(|e| format!("Lock error: {}", e))?;

        if let Some(mut child) = process_guard.take() {
            // Try graceful shutdown first
            if let Err(e) = child.kill() {
                return Err(format!("Failed to kill MLX server: {}", e));
            }

            // Wait for process to exit
            let _ = child.wait();

            // Clear current model
            if let Ok(mut guard) = self.current_model.lock() {
                *guard = None;
            }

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

    /// Unload current model (graceful unload via server, then stop)
    pub fn unload_model(&self) -> Result<(), String> {
        // First, tell the server to unload the model and purge file cache
        // This gives the server a chance to clean up properly before we kill it
        let port = self.get_current_port();
        let url = format!("http://{}:{}/v1/models/unload", MLX_SERVER_HOST, port);

        // Ignore errors - server might already be stopped
        let _ = self.http_client
            .post(&url)
            .json(&serde_json::json!({}))
            .send();

        // Now stop the server process
        self.stop_server()?;

        Ok(())
    }

    /// Get current loaded model ID
    pub fn get_current_model(&self) -> Option<String> {
        self.current_model.lock().ok().and_then(|g| g.clone())
    }

    /// Get speculative decoding configuration
    pub fn get_speculative_config(&self) -> Result<crate::speculative::SpeculativeConfig, String> {
        let guard = self.speculative_config.lock().map_err(|e| format!("Lock error: {}", e))?;
        Ok(guard.clone())
    }

    /// Set speculative decoding configuration
    pub fn set_speculative_config(
        &self,
        config: crate::speculative::SpeculativeConfig,
    ) -> Result<(), String> {
        let mut guard = self.speculative_config.lock().map_err(|e| format!("Lock error: {}", e))?;
        *guard = config;
        Ok(())
    }

    /// Get speculative decoding statistics from last generation
    pub fn get_speculative_stats(
        &self,
    ) -> Result<Option<crate::speculative::SpeculativeStats>, String> {
        let guard = self.speculative_stats.lock().map_err(|e| format!("Lock error: {}", e))?;
        Ok(guard.clone())
    }

    /// Set speculative decoding statistics (called after generation)
    pub fn set_speculative_stats(
        &self,
        stats: crate::speculative::SpeculativeStats,
    ) -> Result<(), String> {
        let mut guard = self.speculative_stats.lock().map_err(|e| format!("Lock error: {}", e))?;
        *guard = Some(stats);
        Ok(())
    }

    /// Send a completion request to MLX server
    #[allow(dead_code)]
    pub fn complete(&self, prompt: &str, max_tokens: u32) -> Result<String, String> {
        let port = self.get_current_port();
        let url = format!(
            "http://{}:{}/v1/completions",
            MLX_SERVER_HOST, port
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
        let port = self.get_current_port();
        let url = format!(
            "http://{}:{}/v1/chat/completions",
            MLX_SERVER_HOST, port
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
        let port = self.get_current_port();
        let url = format!(
            "http://{}:{}/v1/chat/completions",
            MLX_SERVER_HOST, port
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
        self.adapter_weights.lock().ok().and_then(|g| g.clone())
    }

    /// Load adapter weights into session and apply on MLX server
    pub fn load_adapter_weights(
        &mut self,
        weights: HashMap<String, Vec<f32>>,
    ) -> Result<(), String> {
        // Store weights in memory
        let mut guard = self.adapter_weights.lock().map_err(|e| format!("Lock error: {}", e))?;
        *guard = Some(weights.clone());
        Ok(())
    }

    /// Clear loaded adapter weights
    pub fn clear_adapter_weights(&mut self) -> Result<(), String> {
        let mut guard = self.adapter_weights.lock().map_err(|e| format!("Lock error: {}", e))?;
        *guard = None;
        Ok(())
    }
}


// =============================================================================
// MLXManagerV2: Unified Locking Design
// =============================================================================
//
// The design below consolidates the 7 Arc<Mutex<>> wrappers in MLXManager into
// a single RwLock. This provides:
// - Atomic reads of multiple fields
// - Clear locking hierarchy (no deadlocks)
// - Reduced lock overhead
//
// FUTURE: Unified AppState pattern
//
// The entire app should use a single state struct:
//
// pub struct AppStateInner {
//     pub db: Database,
//     pub python: PythonManager,
//     pub mlx: MLXManagerV2,
//     pub kv_cache: KVCacheState,
//     pub competition: CompetitionState,
//     pub emergent: EmergentState,
//     pub signals: SignalTracker,
// }
//
// pub struct AppState {
//     inner: RwLock<AppStateInner>,
// }
//
// This eliminates the possibility of deadlocks from inconsistent
// lock ordering across multiple managed states.

/// Consolidated state for MLX manager (unified locking design)
///
/// This struct uses a single RwLock instead of 7 separate Arc<Mutex<>>
/// wrappers. This provides:
/// - Atomic reads of multiple fields
/// - Clear locking hierarchy (no deadlocks)
/// - Reduced lock overhead
#[derive(Default)]
pub struct MLXManagerState {
    /// Server process handle
    pub process: Option<Child>,
    /// Currently loaded model
    pub current_model: Option<String>,
    /// Current backend type
    pub current_backend: MLXBackend,
    /// Speculative decoding settings
    pub speculative_settings: SpeculativeSettings,
    /// Adapter weights (loaded adapters)
    pub adapter_weights: Option<HashMap<String, Vec<f32>>>,
    /// Speculative decoding configuration
    pub speculative_config: crate::speculative::SpeculativeConfig,
    /// Speculative decoding statistics
    pub speculative_stats: Option<crate::speculative::SpeculativeStats>,
}

/// MLX manager with unified locking (v2)
///
/// Future replacement for MLXManager. Uses a single RwLock for all mutable
/// state, while keeping immutable fields (http_client) outside the lock.
pub struct MLXManagerV2 {
    /// All mutable state under one lock
    state: std::sync::RwLock<MLXManagerState>,
    /// HTTP client is immutable, no lock needed
    http_client: reqwest::blocking::Client,
}

impl MLXManagerV2 {
    /// Create a new MLXManagerV2
    pub fn new() -> Self {
        Self {
            state: std::sync::RwLock::new(MLXManagerState::default()),
            http_client: reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("Failed to create HTTP client"),
        }
    }

    /// Read-only access to state
    pub fn read(&self) -> std::sync::RwLockReadGuard<MLXManagerState> {
        self.state.read().expect("RwLock poisoned")
    }

    /// Write access to state
    pub fn write(&self) -> std::sync::RwLockWriteGuard<MLXManagerState> {
        self.state.write().expect("RwLock poisoned")
    }

    /// Get current backend (convenience method)
    pub fn get_backend(&self) -> MLXBackend {
        self.read().current_backend
    }

    /// Get current model (convenience method)
    pub fn get_model(&self) -> Option<String> {
        self.read().current_model.clone()
    }

    /// Check if server is running (convenience method)
    pub fn is_running(&self) -> bool {
        self.read().process.is_some()
    }

    /// Get HTTP client (no lock needed)
    pub fn client(&self) -> &reqwest::blocking::Client {
        &self.http_client
    }
}

impl Default for MLXManagerV2 {
    fn default() -> Self {
        Self::new()
    }
}

/// Provide conversion from old to new
impl From<&MLXManager> for MLXManagerV2 {
    fn from(old: &MLXManager) -> Self {
        let new = Self::new();
        {
            let mut state = new.write();
            // Copy state from old manager
            state.current_model = old.current_model.lock().ok().and_then(|g| g.clone());
            state.current_backend = old.current_backend.lock().map(|g| *g).unwrap_or_default();
            state.speculative_settings = old
                .speculative_settings
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            state.speculative_config = old
                .speculative_config
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            state.speculative_stats = old.speculative_stats.lock().ok().and_then(|g| g.clone());
            // Note: process and adapter_weights not copied - new manager starts fresh
        }
        new
    }
}

/// Call the /v1/train/socratic endpoint for real training
/// Standalone async function to avoid Send issues with MutexGuard
/// NOTE: Training only works with Socratic backend
pub async fn train_socratic(
    request: SocraticTrainingRequest,
) -> Result<TrainingResult, String> {
    // Training only available on Socratic backend
    let url = format!(
        "http://{}:{}/v1/train/socratic",
        MLX_SERVER_HOST, SOCRATIC_SERVER_PORT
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

/// Load a trained LoRA adapter on the MLX server
/// Sends the adapter directory path to the Socratic server's /v1/adapters/load
pub async fn load_adapter_on_server(adapter_path: String) -> Result<serde_json::Value, String> {
    let url = format!(
        "http://{}:{}/v1/adapters/load",
        MLX_SERVER_HOST, SOCRATIC_SERVER_PORT
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let response = client
        .post(&url)
        .json(&serde_json::json!({ "adapter_path": adapter_path }))
        .send()
        .await
        .map_err(|e| format!("Adapter load request failed: {}", e))?;

    if !response.status().is_success() {
        let error = response.text().await.unwrap_or_default();
        return Err(format!("Failed to load adapter on server: {}", error));
    }

    response
        .json()
        .await
        .map_err(|e| format!("Failed to parse adapter load response: {}", e))
}

/// Unload the current adapter from the MLX server
pub async fn unload_adapter_on_server() -> Result<serde_json::Value, String> {
    let url = format!(
        "http://{}:{}/v1/adapters/unload",
        MLX_SERVER_HOST, SOCRATIC_SERVER_PORT
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let response = client
        .post(&url)
        .json(&serde_json::json!({}))
        .send()
        .await
        .map_err(|e| format!("Adapter unload request failed: {}", e))?;

    if !response.status().is_success() {
        let error = response.text().await.unwrap_or_default();
        return Err(format!("Failed to unload adapter: {}", error));
    }

    response
        .json()
        .await
        .map_err(|e| format!("Failed to parse adapter unload response: {}", e))
}

/// Extract steering vector from high-quality turns
/// Standalone async function to avoid Send issues with MutexGuard
/// NOTE: Steering only works with Socratic backend
pub async fn extract_steering(
    turns: Vec<SteeringTurn>,
    quality_threshold: f64,
) -> Result<SteeringVectorResult, String> {
    // Steering only available on Socratic backend
    let url = format!(
        "http://{}:{}/v1/steering/extract",
        MLX_SERVER_HOST, SOCRATIC_SERVER_PORT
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
/// NOTE: Steering only works with Socratic backend
pub async fn apply_steering(vector_path: &str, scale: f64) -> Result<(), String> {
    // Steering only available on Socratic backend
    let url = format!(
        "http://{}:{}/v1/steering/apply",
        MLX_SERVER_HOST, SOCRATIC_SERVER_PORT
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
/// NOTE: Steering only works with Socratic backend
pub async fn remove_steering() -> Result<(), String> {
    // Steering only available on Socratic backend
    let url = format!(
        "http://{}:{}/v1/steering/remove",
        MLX_SERVER_HOST, SOCRATIC_SERVER_PORT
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

/// Status of currently applied steering vector
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteeringStatus {
    /// Whether a steering vector is currently applied
    pub applied: bool,
    /// Path to the applied vector file (if any)
    pub vector_path: Option<String>,
    /// Scale factor being used (if any)
    pub scale: Option<f64>,
    /// Error message if status check failed
    pub error: Option<String>,
}

/// Get current steering vector status from the Socratic server
/// Standalone async function to avoid Send issues with MutexGuard
/// NOTE: Steering only works with Socratic backend
pub async fn get_steering_status() -> Result<SteeringStatus, String> {
    // Steering only available on Socratic backend
    let url = format!(
        "http://{}:{}/v1/steering/status",
        MLX_SERVER_HOST, SOCRATIC_SERVER_PORT
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let response = client
        .get(&url)
        .send()
        .await;

    match response {
        Ok(resp) => {
            if resp.status().is_success() {
                // Try to parse the server response
                match resp.json::<SteeringStatus>().await {
                    Ok(status) => Ok(status),
                    Err(e) => {
                        // Server responded but format unexpected - assume no steering applied
                        Ok(SteeringStatus {
                            applied: false,
                            vector_path: None,
                            scale: None,
                            error: Some(format!("Failed to parse status: {}", e)),
                        })
                    }
                }
            } else {
                // Server returned error - steering feature may not be available
                Ok(SteeringStatus {
                    applied: false,
                    vector_path: None,
                    scale: None,
                    error: Some(format!("Server returned status: {}", resp.status())),
                })
            }
        }
        Err(_) => {
            // Server not responding - return default status
            // This is not necessarily an error, server might just be down
            Ok(SteeringStatus {
                applied: false,
                vector_path: None,
                scale: None,
                error: None,
            })
        }
    }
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

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            learning_rate: 1e-4,  // Jeff's safe default
            iterations: 100,
            lora_rank: 32,        // Jeff uses rank=32
        }
    }
}

/// Neurotransmitter zone for layer-aware scaling (80 layers for 70B model)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NTZone {
    GLU,   // Glutamate - layers 0-9 (input processing)
    GABA,  // GABA - layers 10-19 (inhibition/gating)
    ACh,   // Acetylcholine - layers 20-49 (attention/context)
    NE,    // Norepinephrine - layers 50-69 (arousal/novelty)
    DA,    // Dopamine - layers 70-79 (reward/learning)
}

impl NTZone {
    /// Get zone for a layer index (80 layers for 70B model)
    pub fn from_layer(layer_idx: usize) -> Self {
        match layer_idx {
            0..=9 => NTZone::GLU,
            10..=19 => NTZone::GABA,
            20..=49 => NTZone::ACh,
            50..=69 => NTZone::NE,
            _ => NTZone::DA,
        }
    }

    /// Get the layer range for this zone
    pub fn layer_range(&self) -> std::ops::Range<usize> {
        match self {
            NTZone::GLU => 0..10,
            NTZone::GABA => 10..20,
            NTZone::ACh => 20..50,
            NTZone::NE => 50..70,
            NTZone::DA => 70..80,
        }
    }
}

/// Configuration for KV cache to LoRA projection
/// Based on Jeff Dean's experiments - includes safety parameters to prevent model corruption
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectionConfig {
    // LoRA parameters
    pub rank: i32,        // Target LoRA rank (default: 32)
    pub alpha: f64,       // LoRA scaling factor (default: 64.0)

    // Safety parameters - CRITICAL for preventing corruption
    pub learning_rate: f64,      // Very conservative (default: 1e-4)
    pub normalize_updates: bool, // Normalize updates by layer (default: true)
    pub clip_updates: f64,       // Max update magnitude per element (default: 0.1)

    // Filtering thresholds
    pub min_delta_norm: f64,           // Minimum delta to process (default: 1e-6)
    pub min_singular_value_ratio: f64, // Filter weak singular values (default: 0.01)
    pub momentum: f64,                 // For accumulated updates (default: 0.9)

    // Ebbinghaus decay (recency weighting) - recent tokens contribute more
    // Higher stability = slower decay, longer memory
    // Half-life ≈ 0.693 * decay_stability (~350 tokens at 500)
    pub use_ebbinghaus_decay: bool,
    pub decay_stability: f64,    // S parameter in R = e^(-t/S) (default: 500)

    // LTP weight decay - existing weights fade unless reinforced
    // 1.0 = no decay, 0.9 = 10% decay per update
    pub weight_decay: f64,       // Decay factor for existing LoRA weights (default: 0.9)

    // SVD update scale - CRITICAL: 3.0 is optimal, 4.0 causes coherence collapse
    pub svd_scale: f64,          // Scale for SVD updates (default: 3.0)

    // Zone-aware scaling (different zones get different scaling)
    pub use_zone_scaling: bool,
    pub zone_scale_glu: f64,   // Early layers: conservative (0.8)
    pub zone_scale_gaba: f64,  // Inhibitory: more conservative (0.6)
    pub zone_scale_ach: f64,   // Attention: normal (1.0)
    pub zone_scale_ne: f64,    // Arousal: slightly enhanced (1.2)
    pub zone_scale_da: f64,    // Reward/learning: enhanced (1.5)
}

impl Default for ProjectionConfig {
    fn default() -> Self {
        Self {
            // LoRA parameters (from Jeff's experiments)
            rank: 32,
            alpha: 64.0,

            // Safety parameters - these PREVENT corruption
            learning_rate: 1e-4,
            normalize_updates: true,
            clip_updates: 0.1,  // CRITICAL: clips updates to ±0.1

            // Filtering thresholds
            min_delta_norm: 1e-6,
            min_singular_value_ratio: 0.01,
            momentum: 0.9,

            // Ebbinghaus decay (from presence_experiment.py)
            // Addresses primacy bias - recent tokens contribute more
            use_ebbinghaus_decay: true,
            decay_stability: 500.0,  // ~350 token half-life (~1 turn)

            // LTP weight decay (from presence_experiment.py)
            // Old learning fades unless reinforced
            weight_decay: 0.9,  // 10% decay per update

            // SVD scale - CRITICAL: 3.0 is optimal
            // Scale 4.0 causes coherence collapse (20% coherent)
            svd_scale: 3.0,

            // Zone-aware scaling (Jeff's zone_scales)
            use_zone_scaling: true,
            zone_scale_glu: 0.8,   // Conservative for early layers
            zone_scale_gaba: 0.6,  // Very conservative for inhibitory
            zone_scale_ach: 1.0,   // Normal for attention
            zone_scale_ne: 1.2,    // Enhanced for arousal
            zone_scale_da: 1.5,    // Most enhanced for learning/reward
        }
    }
}

impl ProjectionConfig {
    /// Get the scale factor for a given layer
    pub fn get_layer_scale(&self, layer_idx: usize) -> f64 {
        if !self.use_zone_scaling {
            return 1.0;
        }

        let zone = NTZone::from_layer(layer_idx);
        match zone {
            NTZone::GLU => self.zone_scale_glu,
            NTZone::GABA => self.zone_scale_gaba,
            NTZone::ACh => self.zone_scale_ach,
            NTZone::NE => self.zone_scale_ne,
            NTZone::DA => self.zone_scale_da,
        }
    }

    /// Apply safety constraints to a delta value
    pub fn apply_safety(&self, delta: f64, layer_idx: usize) -> f64 {
        let zone_scale = self.get_layer_scale(layer_idx);
        let scaled = delta * self.learning_rate * zone_scale;

        // Clip to safe range
        scaled.clamp(-self.clip_updates, self.clip_updates)
    }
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
