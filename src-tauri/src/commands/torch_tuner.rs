//! Torch Tuner Commands
//!
//! Tauri commands for the Torch Tuner tab — a GUI equivalent of the
//! `torch-tuner session` REPL. Provides connect, ask, signal inspection,
//! training, steering, adapter loading, and session save.

use std::collections::HashMap;
use std::time::Instant;

use chrono::Local;
use log::info;
use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};

use crate::torch_tuner::{
    self, ChatMessage, DaConfig, ExtractionDepth, SignalConfig, SignalLevel, TorchTunerState,
    TtTurnData, ZoneDef, NUM_LAYERS, ZONES,
};

// ── Response types ───────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct TtConnectResponse {
    pub session_id: String,
    pub model_name: Option<String>,
    pub draft_model: Option<String>,
    pub speculative: bool,
    pub adapter: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TtSignalsTurnSummary {
    pub turn_idx: usize,
    pub da: f64,
    pub da_z: f64,
    pub quality: f64,
    pub novelty: f64,
    pub coherence: f64,
    pub entropy: f64,
    pub confidence: f64,
    pub layer_means: Vec<f64>,
    // Forward pass signal aggregates
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attn_entropy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub residual_drift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_sparsity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_depth: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entropy_profile_slope: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spectral_complexity: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct TtSignalsResponse {
    pub turns: Vec<TtSignalsTurnSummary>,
    pub avg_da: f64,
    pub high_count: usize,
    pub threshold: f64,
}

#[derive(Debug, Serialize)]
pub struct TtLayerEntry {
    pub layer_idx: usize,
    pub zone: String,
    pub mean: f64,
    pub max: f64,
    pub delta_pct: Option<f64>,
    pub bar_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct TtZoneSummary {
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub mean: f64,
    pub max: f64,
}

#[derive(Debug, Serialize)]
pub struct TtLayerReport {
    pub turn_idx: usize,
    pub da: f64,
    pub prompt_preview: String,
    pub layers: Vec<TtLayerEntry>,
    pub zones: Vec<TtZoneSummary>,
}

#[derive(Debug, Serialize)]
pub struct TtZoneTrend {
    pub name: String,
    pub delta_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct TtStatusResponse {
    pub session_id: String,
    pub model_name: Option<String>,
    pub turn_count: usize,
    pub avg_da: f64,
    pub high_count: usize,
    pub threshold: f64,
    pub da_mean: f64,
    pub da_stddev: f64,
    pub k_factor: f64,
    pub avg_tps: f64,
    pub total_time: f64,
    pub trained: bool,
    pub connected: bool,
    pub trend: Option<String>,
    pub trend_delta: Option<f64>,
    pub zone_trends: Vec<TtZoneTrend>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TtTrainResult {
    pub success: bool,
    pub adapter_path: Option<String>,
    pub turns_used: Option<usize>,
    pub before_perplexity: Option<f64>,
    pub after_perplexity: Option<f64>,
    pub improvement: Option<f64>,
    pub final_train_loss: Option<f64>,
    pub training_time_seconds: Option<f64>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TtSteerResult {
    pub success: bool,
    pub vector_path: Option<String>,
    pub source_turns: Option<usize>,
    pub num_layers: Option<usize>,
    pub applied: bool,
    pub scale: Option<f64>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TtLoadResult {
    pub success: bool,
    pub status: Option<String>,
    pub rank: Option<u32>,
    pub num_layers: Option<u32>,
    pub error: Option<String>,
}

// ── Commands ─────────────────────────────────────────────────────────

/// Probe result for a server URL — lightweight check before full connect.
#[derive(Debug, Serialize)]
pub struct TtProbeResult {
    pub url: String,
    /// Server is reachable (TCP connection succeeded or HTTP responded)
    pub online: bool,
    /// /health endpoint responded with valid JSON
    pub has_health: bool,
    /// Model name from /health (if available)
    pub model_name: Option<String>,
    /// HTTP status code from /health (if server responded)
    pub http_status: Option<u16>,
    /// Endpoints that responded vs. missing
    pub endpoints: Vec<TtProbeEndpoint>,
    /// Human-readable error if offline
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TtProbeEndpoint {
    pub path: String,
    pub available: bool,
}

/// Probe a server URL — check reachability, /health, and key endpoints.
/// Returns structured status even when the server is partially available.
#[tauri::command]
pub async fn tt_probe(url: String) -> Result<TtProbeResult, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    let mut result = TtProbeResult {
        url: url.clone(),
        online: false,
        has_health: false,
        model_name: None,
        http_status: None,
        endpoints: Vec::new(),
        error: None,
    };

    // Try /health first (our socratic server endpoint)
    let health_url = format!("{}/health", url);
    match client.get(&health_url).send().await {
        Ok(resp) => {
            result.online = true;
            result.http_status = Some(resp.status().as_u16());
            if resp.status().is_success() {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    result.has_health = true;
                    result.model_name = json.get("model")
                        .and_then(|v| v.as_str())
                        .map(String::from);
                }
            }
        }
        Err(e) => {
            // /health failed — try root or /v1/models to see if server is at least online
            let root_url = format!("{}/", url);
            match client.get(&root_url).send().await {
                Ok(resp) => {
                    result.online = true;
                    result.http_status = Some(resp.status().as_u16());
                }
                Err(_) => {
                    result.error = Some(format!("Server unreachable: {}", e));
                    return Ok(result);
                }
            }
        }
    }

    // If online, probe key endpoints
    if result.online {
        let endpoints_to_check = [
            "/health",
            "/v1/chat/completions",
            "/v1/adapters/current",
            "/internals",
        ];
        for path in endpoints_to_check {
            let ep_url = format!("{}{}", url, path);
            // Use HEAD or GET with a short timeout — we just want to know if it responds
            let available = match client.head(&ep_url).send().await {
                Ok(resp) => {
                    let s = resp.status().as_u16();
                    // 200, 405 (method not allowed for HEAD but route exists), 400 (bad request but route exists)
                    s == 200 || s == 405 || s == 400
                }
                Err(_) => {
                    // Fallback: try GET for servers that don't support HEAD
                    match client.get(&ep_url).send().await {
                        Ok(resp) => {
                            let s = resp.status().as_u16();
                            s != 404
                        }
                        Err(_) => false,
                    }
                }
            };
            result.endpoints.push(TtProbeEndpoint {
                path: path.to_string(),
                available,
            });
        }
    }

    Ok(result)
}

/// Connect to the MLX server, populate session info.
#[tauri::command]
pub async fn tt_connect(
    state: State<'_, TorchTunerState>,
) -> Result<TtConnectResponse, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    let url = format!("{}/health", server_url);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Cannot connect to server at {}: {}", server_url, e))?;

    let health: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse health response: {}", e))?;

    let model_name = health.get("model").and_then(|v| v.as_str()).map(String::from);
    let draft_model = health.get("draft_model").and_then(|v| v.as_str()).map(String::from);
    let speculative = health
        .get("speculative_enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let adapter = health.get("adapter_path").and_then(|v| v.as_str()).map(String::from);

    let mut session = state.session.lock().map_err(|e| e.to_string())?;

    // Auto-save prior session if it has turns, then clear for fresh start
    if !session.turns.is_empty() {
        auto_save_session(&session);
        info!(
            "[Torch Tuner] Auto-saved {} turns from session {}",
            session.turns.len(),
            session.session_id
        );
        session.turns.clear();
        session.messages.clear();
        session.trained = false;
        session.da_stats = torch_tuner::SessionStats::new();
        session.session_id =
            format!("socratic-{}", &uuid::Uuid::new_v4().to_string()[..12]);
    }

    session.model_name = model_name.clone();
    session.connected = true;

    info!(
        "[Torch Tuner] Connected to {} (model: {}), session {}",
        server_url,
        model_name.as_deref().unwrap_or("unknown"),
        session.session_id
    );

    Ok(TtConnectResponse {
        session_id: session.session_id.clone(),
        model_name,
        draft_model,
        speculative,
        adapter,
    })
}

/// Ask a question — POST to server, extract signals, compute DA, return turn data.
/// Supports SSE phase streaming when the server supports `stream_phases`.
#[tauri::command]
pub async fn tt_ask(
    state: State<'_, TorchTunerState>,
    window: tauri::WebviewWindow,
    question: String,
) -> Result<TtTurnData, String> {
    let (session_id, messages, turn_idx, server_url, sig) = {
        let mut session = state.session.lock().map_err(|e| e.to_string())?;
        session.messages.push(ChatMessage {
            role: "user".into(),
            content: question.clone(),
        });
        (
            session.session_id.clone(),
            session.messages.clone(),
            session.turns.len(),
            session.server_url.clone(),
            session.signal_config.clone(),
        )
    };

    // Emit log events to the frontend so the UI can show progress
    macro_rules! tt_log {
        ($window:expr, $($arg:tt)*) => {
            let msg = format!($($arg)*);
            log::info!("[Torch Tuner] {}", msg);
            let _ = $window.emit("tt-log", &msg);
        };
    }

    let enabled_count = [sig.kv_cache, sig.attention, sig.residual, sig.gate,
        sig.rmsnorm, sig.q_proj, sig.logit_lens, sig.entropy_lens, sig.spectral]
        .iter().filter(|&&b| b).count();
    tt_log!(window, "Turn {} — {} signals enabled, sending to {}", turn_idx, enabled_count, server_url);

    // Build request from granular signal config.
    // Unknown fields are ignored by servers that don't support them.
    let mut body = serde_json::json!({
        "messages": messages,
        "max_tokens": 2048,
        "temperature": 0.7,
        "session_id": session_id,
        "stream_phases": true,
    });
    if sig.kv_cache {
        body["return_kv_cache"] = serde_json::json!(true);
        body["signal_level"] = serde_json::json!(sig.signal_mode);
        if sig.layer_step > 1 {
            body["kv_layer_step"] = serde_json::json!(sig.layer_step);
        }
        if sig.tensor_cap > 0 {
            body["kv_sample_cap"] = serde_json::json!(sig.tensor_cap);
        }
    }
    if sig.logprobs && sig.top_logprobs > 0 {
        body["logprobs"] = serde_json::json!(true);
        body["top_logprobs"] = serde_json::json!(sig.top_logprobs);
    }
    // Depth axis — servers that don't recognize this field ignore it
    body["extraction_depth"] = serde_json::json!(sig.depth);
    // Forward pass signal extraction flags
    if sig.attention { body["return_attention"] = serde_json::json!(true); }
    if sig.residual { body["return_residual"] = serde_json::json!(true); }
    if sig.gate { body["return_gate"] = serde_json::json!(true); }
    if sig.rmsnorm { body["return_rmsnorm"] = serde_json::json!(true); }
    if sig.q_proj { body["return_q_proj"] = serde_json::json!(true); }
    if sig.logit_lens { body["return_logit_lens"] = serde_json::json!(true); }
    if sig.entropy_lens { body["return_entropy_lens"] = serde_json::json!(true); }
    if sig.spectral { body["return_spectral"] = serde_json::json!(true); }

    let url = format!("{}/v1/chat/completions", server_url);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    tt_log!(window, "POST {} ({} messages, {} tokens max)", url, messages.len(), 2048);

    let t0 = Instant::now();
    let _ = window.emit("tt-net", serde_json::json!({
        "phase": "connecting", "url": &url, "method": "POST", "elapsed": 0.0
    }));
    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| {
            let elapsed = t0.elapsed().as_secs_f64();
            let _ = window.emit("tt-net", serde_json::json!({
                "phase": "error",
                "url": &url,
                "method": "POST",
                "elapsed": elapsed,
                "error": e.to_string(),
            }));
            if let Ok(mut s) = state.session.lock() {
                s.messages.pop();
            }
            if e.is_timeout() {
                "Request timed out (300s). The model may be overloaded.".to_string()
            } else {
                format!("Request failed: {}", e)
            }
        })?;

    let first_byte_elapsed = t0.elapsed().as_secs_f64();
    let status_code = response.status().as_u16();
    let resp_content_type = response.headers().get("content-type")
        .and_then(|v| v.to_str().ok()).unwrap_or("unknown").to_string();
    let _ = window.emit("tt-net", serde_json::json!({
        "phase": "receiving", "url": &url, "method": "POST",
        "elapsed": first_byte_elapsed, "status": status_code,
        "content_type": &resp_content_type
    }));

    if !response.status().is_success() {
        let status = response.status();
        let body_text = response.text().await.unwrap_or_default();
        let _ = window.emit("tt-net", serde_json::json!({
            "phase": "error",
            "url": &url,
            "method": "POST",
            "elapsed": t0.elapsed().as_secs_f64(),
            "status": status.as_u16(),
            "error": format!("{}: {}", status, &body_text),
        }));
        if let Ok(mut s) = state.session.lock() {
            s.messages.pop();
        }
        return Err(format!("Server error ({}): {}", status, body_text));
    }

    let elapsed = t0.elapsed().as_secs_f64();
    tt_log!(window, "Response received in {:.1}s — parsing", elapsed);

    // Check if server returned SSE (phase streaming) or plain JSON (legacy)
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let raw: torch_tuner::RawResponse = if content_type.contains("text/event-stream") {
        parse_sse_response(response, &window).await.map_err(|e| {
            if let Ok(mut s) = state.session.lock() {
                s.messages.pop();
            }
            e
        })?
    } else {
        // Plain JSON — server doesn't support stream_phases (e.g. gemma.cpp)
        response.json().await.map_err(|e| {
            if let Ok(mut s) = state.session.lock() {
                s.messages.pop();
            }
            format!("Failed to parse response: {}", e)
        })?
    };

    // Save raw response as a lossless signal packet (fire-and-forget)
    if let Some(ref internals) = raw.internals {
        let packet = eigen_packets::SignalPacket {
            version: 1,
            metadata: eigen_packets::PacketMetadata {
                session_id: session_id.clone(),
                turn_idx,
                timestamp: chrono::Local::now().to_rfc3339(),
                server_url: server_url.clone(),
                model: String::new(), // filled after session lock below
                prompt: question.clone(),
                elapsed_secs: elapsed,
            },
            internals: serde_json::to_value(internals).unwrap_or_default(),
        };
        if let Err(e) = eigen_packets::PacketStore::new().save(&packet) {
            log::warn!("[Packets] Failed to save turn {}: {}", turn_idx, e);
        }
    }

    let total_elapsed = t0.elapsed().as_secs_f64();
    let _ = window.emit("tt-net", serde_json::json!({
        "phase": "done",
        "url": &url,
        "method": "POST",
        "elapsed": total_elapsed,
        "status": status_code,
        "first_byte": first_byte_elapsed,
    }));

    let layer_count = raw.internals.as_ref()
        .and_then(|i| i.layer_stats.as_ref())
        .map_or(0, |l| l.len());
    let has_fwd = raw.internals.as_ref()
        .and_then(|i| i.attention_stats.as_ref())
        .map_or(false, |a| !a.is_empty());
    tt_log!(window, "Parsed: {} layers, fwd signals: {}", layer_count, if has_fwd { "yes" } else { "no" });

    tt_log!(window, "Building turn data + aggregates");
    let mut turn = torch_tuner::build_turn_data(turn_idx, &question, &raw, elapsed);

    let mut session = state.session.lock().map_err(|e| e.to_string())?;

    // Update running session stats and compute z-score
    session.da_stats.update(turn.da);
    turn.da_z = session.da_stats.z_score(turn.da);

    session.messages.push(ChatMessage {
        role: "assistant".into(),
        content: turn.response.clone(),
    });
    session.turns.push(turn.clone());

    tt_log!(window, "DA: {:.6} ({:.2}σ), {:.0} tok/s — done",
        turn.da, turn.da_z, turn.tokens_per_second);

    Ok(turn)
}

/// Parse an SSE response stream, emitting `tt-phase` and `tt-token` Tauri events
/// for real-time UI feedback, and returning the final RawResponse from the `complete` event.
async fn parse_sse_response(
    mut response: reqwest::Response,
    window: &tauri::WebviewWindow,
) -> Result<torch_tuner::RawResponse, String> {
    let mut buffer = String::new();
    let mut raw: Option<torch_tuner::RawResponse> = None;
    let mut token_count: u32 = 0;
    let gen_start = std::time::Instant::now();

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| format!("Stream error: {}", e))?
    {
        buffer.push_str(&String::from_utf8_lossy(&chunk));

        // Process complete SSE events (delimited by \n\n)
        while let Some(pos) = buffer.find("\n\n") {
            let event_text = buffer[..pos].to_string();
            buffer = buffer[pos + 2..].to_string();

            for line in event_text.lines() {
                if let Some(data) = line.strip_prefix("data: ") {
                    if let Ok(event) = serde_json::from_str::<serde_json::Value>(data) {
                        match event.get("type").and_then(|t| t.as_str()) {
                            Some("token") => {
                                token_count += 1;
                                let content = event.get("content")
                                    .and_then(|c| c.as_str())
                                    .unwrap_or("");
                                let elapsed = gen_start.elapsed().as_secs_f64();
                                let tps = if elapsed > 0.1 { token_count as f64 / elapsed } else { 0.0 };
                                let payload = serde_json::json!({
                                    "text": content,
                                    "tokens": token_count,
                                    "tps": tps,
                                });
                                let _ = window.emit("tt-token", payload);
                            }
                            Some("phase") => {
                                if let Some(phase) = event.get("phase").and_then(|p| p.as_str()) {
                                    let _ = window.emit("tt-phase", phase);
                                    let _ = window.emit("tt-log", format!("Server phase: {}", phase));
                                }
                            }
                            Some("complete") => {
                                let _ = window.emit("tt-log", "Server: complete — receiving payload");
                                if let Some(data_val) = event.get("data") {
                                    raw = Some(
                                        serde_json::from_value(data_val.clone())
                                            .map_err(|e| format!("Failed to parse complete event: {}", e))?,
                                    );
                                }
                            }
                            Some("error") => {
                                let msg = event
                                    .get("message")
                                    .and_then(|m| m.as_str())
                                    .unwrap_or("Unknown server error");
                                return Err(msg.to_string());
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    raw.ok_or_else(|| "Server did not send complete event".to_string())
}

/// Get signal history across all turns.
#[tauri::command]
pub fn tt_get_signals(
    state: State<'_, TorchTunerState>,
) -> Result<TtSignalsResponse, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;

    let turns: Vec<TtSignalsTurnSummary> = session
        .turns
        .iter()
        .map(|t| {
            let layer_means: Vec<f64> = (0..NUM_LAYERS)
                .map(|i| t.layer_stats.get(&i).map_or(0.0, |s| s.mean))
                .collect();
            TtSignalsTurnSummary {
                turn_idx: t.turn_idx,
                da: t.da,
                da_z: t.da_z,
                quality: t.signals.quality,
                novelty: t.signals.novelty,
                coherence: t.signals.coherence,
                entropy: t.signals.entropy,
                confidence: t.signals.confidence,
                layer_means,
                attn_entropy: t.signals.attn_entropy,
                residual_drift: t.signals.residual_drift,
                gate_sparsity: t.signals.gate_sparsity,
                decision_depth: t.signals.decision_depth,
                entropy_profile_slope: t.signals.entropy_profile_slope,
                spectral_complexity: t.signals.spectral_complexity,
            }
        })
        .collect();

    let avg_da = if session.turns.is_empty() {
        0.0
    } else {
        session.turns.iter().map(|t| t.da).sum::<f64>() / session.turns.len() as f64
    };
    let k = session.da_config.k_factor;
    let high_count = session
        .turns
        .iter()
        .filter(|t| t.da_z > k)
        .count();

    Ok(TtSignalsResponse {
        turns,
        avg_da,
        high_count,
        threshold: session.threshold,
    })
}

/// Get 80-layer report for a specific turn (default: latest). Includes deltas from previous turn.
#[tauri::command]
pub fn tt_get_layers(
    state: State<'_, TorchTunerState>,
    turn_idx: Option<usize>,
) -> Result<TtLayerReport, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    if session.turns.is_empty() {
        return Err("No turns yet".into());
    }

    let idx = turn_idx.unwrap_or(session.turns.len() - 1);
    if idx >= session.turns.len() {
        return Err(format!(
            "Turn {} doesn't exist (have {})",
            idx,
            session.turns.len()
        ));
    }

    let turn = &session.turns[idx];
    let prev_stats = if idx > 0 {
        Some(&session.turns[idx - 1].layer_stats)
    } else {
        None
    };

    // Global max for bar scaling
    let all_means: Vec<f64> = (0..NUM_LAYERS)
        .map(|i| turn.layer_stats.get(&i).map_or(0.0, |s| s.mean))
        .collect();
    let global_max = all_means
        .iter()
        .cloned()
        .fold(0.0f64, f64::max)
        .max(1e-10);

    let layers: Vec<TtLayerEntry> = (0..NUM_LAYERS)
        .map(|i| {
            let ls = turn.layer_stats.get(&i);
            let mean_v = ls.map_or(0.0, |s| s.mean);
            let max_v = ls.map_or(0.0, |s| s.max);

            let delta_pct = prev_stats.and_then(|prev| {
                let prev_mean = prev.get(&i).map_or(0.0, |s| s.mean);
                if prev_mean > 1e-8 {
                    let pct = (mean_v - prev_mean) / prev_mean * 100.0;
                    if pct.abs() > 0.5 {
                        Some(pct)
                    } else {
                        None
                    }
                } else {
                    None
                }
            });

            TtLayerEntry {
                layer_idx: i,
                zone: torch_tuner::zone_for_layer(i).to_string(),
                mean: mean_v,
                max: max_v,
                delta_pct,
                bar_pct: mean_v / global_max,
            }
        })
        .collect();

    let zones: Vec<TtZoneSummary> = ZONES
        .iter()
        .map(|&(name, start, end, _)| {
            let zone_means: Vec<f64> = (start..end)
                .map(|i| turn.layer_stats.get(&i).map_or(0.0, |s| s.mean))
                .collect();
            let zone_maxes: Vec<f64> = (start..end)
                .map(|i| turn.layer_stats.get(&i).map_or(0.0, |s| s.max))
                .collect();
            let z_mean = if zone_means.is_empty() {
                0.0
            } else {
                zone_means.iter().sum::<f64>() / zone_means.len() as f64
            };
            let z_max = zone_maxes.iter().cloned().fold(0.0f64, f64::max);
            TtZoneSummary {
                name: name.to_string(),
                start,
                end,
                mean: z_mean,
                max: z_max,
            }
        })
        .collect();

    let prompt_preview = if turn.prompt.len() > 80 {
        format!("{}...", &turn.prompt[..77])
    } else {
        turn.prompt.clone()
    };

    Ok(TtLayerReport {
        turn_idx: idx,
        da: turn.da,
        prompt_preview,
        layers,
        zones,
    })
}

/// Get session status overview.
#[tauri::command]
pub fn tt_get_status(
    state: State<'_, TorchTunerState>,
) -> Result<TtStatusResponse, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    let n = session.turns.len();

    let avg_da = if n == 0 {
        0.0
    } else {
        session.turns.iter().map(|t| t.da).sum::<f64>() / n as f64
    };
    let k = session.da_config.k_factor;
    let high_count = session
        .turns
        .iter()
        .filter(|t| t.da_z > k)
        .count();
    let avg_tps = if n == 0 {
        0.0
    } else {
        session.turns.iter().map(|t| t.tokens_per_second).sum::<f64>() / n as f64
    };
    let total_time: f64 = session.turns.iter().map(|t| t.elapsed).sum();

    let (trend, trend_delta) = if n >= 4 {
        let half = n / 2;
        let first_half =
            session.turns[..half].iter().map(|t| t.da).sum::<f64>() / half as f64;
        let second_half =
            session.turns[half..].iter().map(|t| t.da).sum::<f64>() / (n - half) as f64;
        let delta = second_half - first_half;
        // Raw DA values are 0.001-0.1, so trend threshold is proportional
        let threshold = avg_da * 0.1; // 10% change is meaningful
        let dir = if delta > threshold {
            "up"
        } else if delta < -threshold {
            "down"
        } else {
            "stable"
        };
        (Some(dir.to_string()), Some(delta))
    } else {
        (None, None)
    };

    let zone_trends = if n >= 2 {
        let first_half_end = (n / 2).max(1);
        ZONES
            .iter()
            .filter_map(|&(name, start, end, _)| {
                let mut first_vals = Vec::new();
                let mut last_vals = Vec::new();
                for t in &session.turns[..first_half_end] {
                    for i in start..end {
                        first_vals.push(t.layer_stats.get(&i).map_or(0.0, |s| s.mean));
                    }
                }
                for t in &session.turns[n / 2..] {
                    for i in start..end {
                        last_vals.push(t.layer_stats.get(&i).map_or(0.0, |s| s.mean));
                    }
                }
                let fm = if first_vals.is_empty() {
                    0.0
                } else {
                    first_vals.iter().sum::<f64>() / first_vals.len() as f64
                };
                let lm = if last_vals.is_empty() {
                    0.0
                } else {
                    last_vals.iter().sum::<f64>() / last_vals.len() as f64
                };
                if fm > 1e-8 {
                    let pct = (lm - fm) / fm * 100.0;
                    Some(TtZoneTrend {
                        name: name.to_string(),
                        delta_pct: pct,
                    })
                } else {
                    None
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    Ok(TtStatusResponse {
        session_id: session.session_id.clone(),
        model_name: session.model_name.clone(),
        turn_count: n,
        avg_da,
        high_count,
        threshold: session.threshold,
        da_mean: session.da_stats.mean,
        da_stddev: session.da_stats.stddev(),
        k_factor: session.da_config.k_factor,
        avg_tps,
        total_time,
        trained: session.trained,
        connected: session.connected,
        trend,
        trend_delta,
        zone_trends,
    })
}

/// Train LoRA adapter from high-DA turns.
#[tauri::command]
pub async fn tt_train(
    state: State<'_, TorchTunerState>,
) -> Result<TtTrainResult, String> {
    let (high_turns_payload, output_path, config, server_url) = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        let k = session.da_config.k_factor;
        let min_turns = session.da_config.min_turns;
        let high_turns: Vec<&TtTurnData> = session
            .turns
            .iter()
            .filter(|t| t.da_z > k)
            .collect();

        if high_turns.is_empty() || session.turns.len() < min_turns {
            let reason = if session.turns.len() < min_turns {
                format!(
                    "Need {} turns for baseline (have {})",
                    min_turns, session.turns.len()
                )
            } else {
                format!(
                    "No turns above {:.1}σ. Best z-score: {:.2}σ",
                    k,
                    session.turns.iter().map(|t| t.da_z).fold(f64::NEG_INFINITY, f64::max)
                )
            };
            return Ok(TtTrainResult {
                success: false,
                error: Some(reason),
                adapter_path: None,
                turns_used: None,
                before_perplexity: None,
                after_perplexity: None,
                improvement: None,
                final_train_loss: None,
                training_time_seconds: None,
            });
        }

        let turns_payload: Vec<serde_json::Value> = high_turns
            .iter()
            .map(|t| {
                let zs = &t.signals.zone_summary;
                serde_json::json!({
                    "prompt": t.prompt,
                    "response": t.response,
                    "signals": {
                        "dopamine_peak": t.signals.quality,
                        "gaba_mean": zs.get("GABA").unwrap_or(&0.0),
                        "ne_mean": zs.get("NE").unwrap_or(&0.0),
                        "ach_peak": t.signals.coherence,
                        "glutamate_mean": zs.get("GLU").unwrap_or(&0.0),
                        "da_mean": zs.get("DA").unwrap_or(&0.0),
                        "consolidation_weight": t.da,
                    }
                })
            })
            .collect();

        let timestamp = Local::now().format("%Y%m%d_%H%M%S");
        let output = format!("adapters/socratic_{}", timestamp);
        let cfg = session.training_config.clone();
        let url = session.server_url.clone();
        (turns_payload, output, cfg, url)
    };

    let mut config_json = serde_json::json!({
        "learning_rate": config.learning_rate,
        "iterations": config.iterations,
        "batch_size": config.batch_size,
        "lora_rank": config.lora_rank,
        "lora_alpha": config.lora_alpha,
        "lora_dropout": config.lora_dropout,
        "lora_layers": config.lora_layers,
        "max_seq_length": config.max_seq_length,
        "weight_decay": config.weight_decay
    });
    if config.use_zone_scaling {
        if let Some(ref zs) = config.zone_scales {
            config_json["use_zone_scaling"] = serde_json::json!(true);
            config_json["zone_scales"] = serde_json::json!({
                "glu": zs.glu, "gaba": zs.gaba, "ach": zs.ach, "ne": zs.ne, "da": zs.da
            });
        }
    }
    let mut body = serde_json::json!({
        "turns": high_turns_payload,
        "output_path": output_path,
        "config": config_json
    });
    if let Some(ref base) = config.base_adapter {
        body["base_adapter"] = serde_json::json!(base);
    }

    info!("[Torch Tuner] Training LoRA from {} turns...", high_turns_payload.len());

    let result: serde_json::Value = crate::mlx::server_post(
        &server_url,
        "/v1/train/socratic",
        &body,
        600,
        "Torch Tuner train",
    )
    .await?;

    let success = result.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
    if success {
        let mut session = state.session.lock().map_err(|e| e.to_string())?;
        session.trained = true;
    }

    Ok(TtTrainResult {
        success,
        adapter_path: result
            .get("adapter_path")
            .and_then(|v| v.as_str())
            .map(String::from)
            .or_else(|| Some(output_path)),
        turns_used: result.get("turns_used").and_then(|v| v.as_u64()).map(|v| v as usize),
        before_perplexity: result.get("before_perplexity").and_then(|v| v.as_f64()),
        after_perplexity: result.get("after_perplexity").and_then(|v| v.as_f64()),
        improvement: result.get("improvement").and_then(|v| v.as_f64()),
        final_train_loss: result.get("final_train_loss").and_then(|v| v.as_f64()),
        training_time_seconds: result
            .get("training_time_seconds")
            .and_then(|v| v.as_f64()),
        error: result.get("error").and_then(|v| v.as_str()).map(String::from),
    })
}

/// Extract and optionally apply a steering vector.
#[tauri::command]
pub async fn tt_steer(
    state: State<'_, TorchTunerState>,
    apply: bool,
    scale: Option<f64>,
) -> Result<TtSteerResult, String> {
    let (steer_turns, server_url) = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        let k = session.da_config.k_factor;
        let high_turns: Vec<&TtTurnData> = session
            .turns
            .iter()
            .filter(|t| t.da_z > k)
            .collect();

        if high_turns.is_empty() {
            return Ok(TtSteerResult {
                success: false,
                error: Some(format!(
                    "No turns above {:.1}σ threshold",
                    k
                )),
                vector_path: None,
                source_turns: None,
                num_layers: None,
                applied: false,
                scale: None,
            });
        }

        let turns: Vec<serde_json::Value> = high_turns
            .iter()
            .map(|t| {
                serde_json::json!({
                    "response": t.response,
                    "signals": {
                        "dopamine_peak": t.signals.quality,
                        "ach_peak": t.signals.coherence,
                        "consolidation_weight": t.da,
                    }
                })
            })
            .collect();

        (serde_json::json!({
            "turns": turns,
            "quality_threshold": session.threshold,
        }), session.server_url.clone())
    };

    info!("[Torch Tuner] Extracting steering vector...");

    let extract_result: serde_json::Value = crate::mlx::server_post(
        &server_url,
        "/v1/steering/extract",
        &steer_turns,
        120,
        "Torch Tuner steer extract",
    )
    .await?;

    let vector_path = extract_result
        .get("vector_path")
        .and_then(|v| v.as_str())
        .map(String::from);
    let source_turns = extract_result
        .get("source_turns")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize);
    let num_layers = extract_result
        .get("num_layers")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize);

    let mut applied = false;
    let actual_scale = scale.unwrap_or(1.0);

    if apply {
        if let Some(ref vp) = vector_path {
            let apply_body = serde_json::json!({
                "vector_path": vp,
                "scale": actual_scale,
            });
            let apply_result: serde_json::Value = crate::mlx::server_post(
                &server_url,
                "/v1/steering/apply",
                &apply_body,
                30,
                "Torch Tuner steer apply",
            )
            .await?;
            applied = apply_result
                .get("active")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
        }
    }

    Ok(TtSteerResult {
        success: true,
        vector_path,
        source_turns,
        num_layers,
        applied,
        scale: if apply { Some(actual_scale) } else { None },
        error: None,
    })
}

/// Load a LoRA adapter by path.
#[tauri::command]
pub async fn tt_load_adapter(
    state: State<'_, TorchTunerState>,
    adapter_path: String,
) -> Result<TtLoadResult, String> {
    info!("[Torch Tuner] Loading adapter: {}", adapter_path);

    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };

    let body = serde_json::json!({ "adapter_path": adapter_path });
    let result: serde_json::Value = crate::mlx::server_post(
        &server_url,
        "/v1/adapters/load",
        &body,
        60,
        "Torch Tuner load adapter",
    )
    .await?;

    let status = result.get("status").and_then(|v| v.as_str()).map(String::from);
    let success = status.as_deref() == Some("loaded");
    let adapter_info = result.get("adapter");
    let error = if !success {
        Some(format!(
            "Load failed: {}",
            status.as_deref().unwrap_or("unknown")
        ))
    } else {
        None
    };

    Ok(TtLoadResult {
        success,
        status,
        rank: adapter_info
            .and_then(|a| a.get("rank"))
            .and_then(|v| v.as_u64())
            .map(|v| v as u32),
        num_layers: adapter_info
            .and_then(|a| a.get("num_layers"))
            .and_then(|v| v.as_u64())
            .map(|v| v as u32),
        error,
    })
}

/// Auto-save session transcript (best-effort, no error propagation).
fn auto_save_session(session: &crate::torch_tuner::TorchTunerSession) {
    let _ = std::fs::create_dir_all("sessions");
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!("sessions/auto_{}.json", timestamp);

    let turns_out: Vec<serde_json::Value> = session
        .turns
        .iter()
        .map(|t| serde_json::to_value(t).unwrap_or_default())
        .collect();

    let avg_da = if session.turns.is_empty() {
        0.0
    } else {
        session.turns.iter().map(|t| t.da).sum::<f64>() / session.turns.len() as f64
    };

    let transcript = serde_json::json!({
        "session_id": session.session_id,
        "model": session.model_name,
        "threshold": session.threshold,
        "created": Local::now().to_rfc3339(),
        "turns": turns_out,
        "summary": {
            "total_turns": session.turns.len(),
            "avg_da": avg_da,
            "high_quality_turns": session.turns.iter().filter(|t| t.da >= session.threshold).count(),
            "trained": session.trained,
        },
        "auto_saved": true,
    });

    if let Ok(json) = serde_json::to_string_pretty(&transcript) {
        let _ = std::fs::write(&filename, json);
    }
}

/// Save session transcript to JSON file.
#[tauri::command]
pub fn tt_save_session(
    state: State<'_, TorchTunerState>,
) -> Result<String, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;

    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!("sessions/socratic_{}.json", timestamp);
    std::fs::create_dir_all("sessions")
        .map_err(|e| format!("Failed to create sessions dir: {}", e))?;

    let turns_out: Vec<serde_json::Value> = session
        .turns
        .iter()
        .map(|t| serde_json::to_value(t).unwrap_or_default())
        .collect();

    let zones_map: HashMap<&str, serde_json::Value> = ZONES
        .iter()
        .map(|&(name, start, end, _)| {
            (name, serde_json::json!({"start": start, "end": end}))
        })
        .collect();

    let avg_da = if session.turns.is_empty() {
        0.0
    } else {
        session.turns.iter().map(|t| t.da).sum::<f64>() / session.turns.len() as f64
    };

    let transcript = serde_json::json!({
        "session_id": session.session_id,
        "model": session.model_name,
        "threshold": session.threshold,
        "num_layers": NUM_LAYERS,
        "zones": zones_map,
        "created": Local::now().to_rfc3339(),
        "turns": turns_out,
        "summary": {
            "total_turns": session.turns.len(),
            "avg_da": avg_da,
            "high_quality_turns": session.turns.iter().filter(|t| t.da >= session.threshold).count(),
            "trained": session.trained,
        },
    });

    std::fs::write(
        &filename,
        serde_json::to_string_pretty(&transcript).unwrap_or_default(),
    )
    .map_err(|e| format!("Save failed: {}", e))?;

    info!("[Torch Tuner] Saved session to {} ({} turns)", filename, session.turns.len());
    Ok(filename)
}

/// Set DA threshold.
#[tauri::command]
pub fn tt_set_threshold(
    state: State<'_, TorchTunerState>,
    threshold: f64,
) -> Result<(), String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    session.threshold = threshold.clamp(0.0, 1.0);
    info!("[Torch Tuner] DA threshold set to {:.2}", session.threshold);
    Ok(())
}

/// Set the server URL. Disconnects so user must reconnect.
#[tauri::command]
pub fn tt_set_server_url(
    state: State<'_, TorchTunerState>,
    url: String,
) -> Result<(), String> {
    let url = url.trim().trim_end_matches('/').to_string();
    if url.is_empty() {
        return Err("URL cannot be empty".into());
    }
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    session.server_url = url.clone();
    session.connected = false;
    info!("[Torch Tuner] Server URL set to {}", url);
    Ok(())
}

/// Get the current server URL.
#[tauri::command]
pub fn tt_get_server_url(
    state: State<'_, TorchTunerState>,
) -> Result<String, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok(session.server_url.clone())
}

/// Response from importing a conduct deployment manifest.
#[derive(Debug, Serialize, Deserialize)]
pub struct ConductDeploymentInfo {
    pub endpoint: String,
    pub model: String,
    pub backend: String,
    pub context_length: i64,
    pub signals_enabled: bool,
    pub signal_types: Vec<String>,
}

/// Import a conduct deployment manifest from ~/.conduct/deployments/active.json.
/// Auto-sets server_url and signal_config to match the deployed server.
#[tauri::command]
pub fn tt_import_conduct_deployment(
    state: State<'_, TorchTunerState>,
) -> Result<ConductDeploymentInfo, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
    let manifest_path = std::path::PathBuf::from(&home)
        .join(".conduct")
        .join("deployments")
        .join("active.json");

    if !manifest_path.exists() {
        return Err(format!(
            "No conduct deployment found at {}. Deploy with: conduct load gemma-3.3-70b --dtype gguf",
            manifest_path.display()
        ));
    }

    let data = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed to read manifest: {}", e))?;
    let manifest: serde_json::Value = serde_json::from_str(&data)
        .map_err(|e| format!("Failed to parse manifest: {}", e))?;

    let endpoint = manifest["endpoint"]
        .as_str()
        .unwrap_or("http://127.0.0.1:8000")
        .to_string();
    let model = manifest["model"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();
    let backend = manifest["backend"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();
    let context_length = manifest["context_length"].as_i64().unwrap_or(0);

    // Check signal capabilities
    let signals_enabled = manifest
        .get("signals")
        .and_then(|s| s.get("enabled"))
        .and_then(|e| e.as_bool())
        .unwrap_or(false);
    let signal_types: Vec<String> = manifest
        .get("signals")
        .and_then(|s| s.get("types"))
        .and_then(|t| t.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    // Update session: set server URL and auto-configure signals
    {
        let mut session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url = endpoint.clone();
        session.connected = false; // force reconnect

        // If server supports signal extraction, set Full preset
        if signals_enabled {
            session.signal_config = SignalConfig::from_preset(&SignalLevel::Full);
            info!(
                "[Torch Tuner] Imported conduct deployment: {} (signals: Full)",
                endpoint
            );
        } else {
            session.signal_config = SignalConfig::from_preset(&SignalLevel::Minimal);
            info!(
                "[Torch Tuner] Imported conduct deployment: {} (signals: Minimal — no extraction support)",
                endpoint
            );
        }
    }

    Ok(ConductDeploymentInfo {
        endpoint,
        model,
        backend,
        context_length,
        signals_enabled,
        signal_types,
    })
}

/// Get the current training config.
#[tauri::command]
pub fn tt_get_training_config(
    state: State<'_, TorchTunerState>,
) -> Result<torch_tuner::TrainingConfig, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok(session.training_config.clone())
}

/// Update training config.
#[tauri::command]
pub fn tt_set_training_config(
    state: State<'_, TorchTunerState>,
    config: torch_tuner::TrainingConfig,
) -> Result<(), String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    session.training_config = config;
    info!("[Torch Tuner] Training config updated");
    Ok(())
}

/// Set auto-train settings.
#[tauri::command]
pub fn tt_set_auto_train(
    state: State<'_, TorchTunerState>,
    enabled: bool,
    turn_threshold: Option<usize>,
) -> Result<(), String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    session.auto_train = enabled;
    if let Some(n) = turn_threshold {
        session.auto_train_threshold = n.max(1);
    }
    info!(
        "[Torch Tuner] Auto-train: {} (trigger at {} high-DA turns)",
        if session.auto_train { "ON" } else { "OFF" },
        session.auto_train_threshold
    );
    Ok(())
}

/// Get auto-train settings.
#[tauri::command]
pub fn tt_get_auto_train(
    state: State<'_, TorchTunerState>,
) -> Result<(bool, usize), String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok((session.auto_train, session.auto_train_threshold))
}

// ── Adapter management ──────────────────────────────────────────────

/// Get current adapter info from the server.
#[tauri::command]
pub async fn tt_get_adapter(
    state: State<'_, TorchTunerState>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;
    let resp = client
        .get(format!("{}/v1/adapters/current", server_url))
        .send()
        .await
        .map_err(|e| format!("Failed to get adapter info: {}", e))?;
    resp.json().await.map_err(|e| format!("Parse error: {}", e))
}

/// Unload the current adapter.
#[tauri::command]
pub async fn tt_unload_adapter(
    state: State<'_, TorchTunerState>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    crate::mlx::server_post::<serde_json::Value, serde_json::Value>(
        &server_url,
        "/v1/adapters/unload",
        &serde_json::json!({}),
        30,
        "Unload adapter",
    )
    .await
}

/// Merge the current adapter into base weights permanently.
/// Note: merge is only supported by the MLX server, not gemma.cpp.
#[tauri::command]
pub async fn tt_merge_adapter(
    state: State<'_, TorchTunerState>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    crate::mlx::server_post::<serde_json::Value, serde_json::Value>(
        &server_url,
        "/v1/adapters/merge",
        &serde_json::json!({}),
        120,
        "Merge adapter",
    )
    .await
}

// ── Steering management ─────────────────────────────────────────────

/// Get steering status from the server.
#[tauri::command]
pub async fn tt_steering_status(
    state: State<'_, TorchTunerState>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;
    let resp = client
        .get(format!("{}/v1/steering/status", server_url))
        .send()
        .await
        .map_err(|e| format!("Failed to get steering status: {}", e))?;
    resp.json().await.map_err(|e| format!("Parse error: {}", e))
}

/// Remove active steering vector.
#[tauri::command]
pub async fn tt_remove_steering(
    state: State<'_, TorchTunerState>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    crate::mlx::server_post::<serde_json::Value, serde_json::Value>(
        &server_url,
        "/v1/steering/remove",
        &serde_json::json!({}),
        30,
        "Remove steering",
    )
    .await
}

// ── Session management ──────────────────────────────────────────────

/// List active KV cache sessions on the server.
#[tauri::command]
pub async fn tt_list_sessions(
    state: State<'_, TorchTunerState>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    crate::mlx::server_post::<serde_json::Value, serde_json::Value>(
        &server_url,
        "/v1/sessions/list",
        &serde_json::json!({}),
        10,
        "List sessions",
    )
    .await
}

/// Clear a specific KV cache session.
#[tauri::command]
pub async fn tt_clear_session(
    state: State<'_, TorchTunerState>,
    session_id: Option<String>,
) -> Result<serde_json::Value, String> {
    let (sid, server_url) = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        let id = session_id.clone().unwrap_or_else(|| session.session_id.clone());
        (id, session.server_url.clone())
    };
    crate::mlx::server_post::<serde_json::Value, serde_json::Value>(
        &server_url,
        "/v1/sessions/clear",
        &serde_json::json!({"session_id": sid}),
        10,
        "Clear session",
    )
    .await
}

// ── Embeddings ──────────────────────────────────────────────────────

/// Extract embeddings from a specific layer.
#[tauri::command]
pub async fn tt_embeddings(
    state: State<'_, TorchTunerState>,
    text: String,
    layer: Option<usize>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    crate::mlx::server_post::<serde_json::Value, serde_json::Value>(
        &server_url,
        "/v1/embeddings",
        &serde_json::json!({"text": text, "layer": layer.unwrap_or(40)}),
        60,
        "Extract embeddings",
    )
    .await
}

// ── Generation internals ────────────────────────────────────────────

/// Reset session — clear all turns, messages, start fresh.
#[tauri::command]
pub fn tt_reset(
    state: State<'_, TorchTunerState>,
) -> Result<String, String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    session.turns.clear();
    session.messages.clear();
    session.trained = false;
    session.da_stats = torch_tuner::SessionStats::new();
    let old_id = session.session_id.clone();
    session.session_id = format!("socratic-{}", &uuid::Uuid::new_v4().to_string()[..12]);
    info!("[Torch Tuner] Reset session {} -> {}", old_id, session.session_id);
    Ok(session.session_id.clone())
}

/// Get raw generation internals from the last completion.
#[tauri::command]
pub async fn tt_generation_internals(
    state: State<'_, TorchTunerState>,
) -> Result<serde_json::Value, String> {
    let server_url = {
        let session = state.session.lock().map_err(|e| e.to_string())?;
        session.server_url.clone()
    };
    crate::mlx::server_post::<serde_json::Value, serde_json::Value>(
        &server_url,
        "/v1/generation_internals",
        &serde_json::json!({}),
        30,
        "Generation internals",
    )
    .await
}

// ── DA config commands ──────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct TtDaPreview {
    pub turn_idx: usize,
    pub da: f64,
    pub da_z: f64,
    pub quality: f64,
    pub novelty: f64,
    pub coherence: f64,
}

/// Get the current DA detection config (k_factor, min_turns).
#[tauri::command]
pub fn tt_get_da_config(
    state: State<'_, TorchTunerState>,
) -> Result<DaConfig, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok(session.da_config.clone())
}

/// Update the DA detection config.
#[tauri::command]
pub fn tt_set_da_config(
    state: State<'_, TorchTunerState>,
    config: DaConfig,
) -> Result<(), String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    session.da_config = config;
    info!("[Torch Tuner] DA config updated: k={:.1}, min_turns={}", session.da_config.k_factor, session.da_config.min_turns);
    Ok(())
}

/// Preview z-scores for all turns WITHOUT modifying state.
/// The config parameter is accepted for API compatibility but z-scores
/// are determined by the data, not the k_factor (which is just a threshold).
#[tauri::command]
pub fn tt_preview_da(
    state: State<'_, TorchTunerState>,
    _config: DaConfig,
) -> Result<Vec<TtDaPreview>, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    // Rebuild session stats from scratch to simulate the config
    let mut stats = torch_tuner::SessionStats::new();
    let mut previews = Vec::new();
    for t in &session.turns {
        stats.update(t.da);
        let da_z = stats.z_score(t.da);
        previews.push(TtDaPreview {
            turn_idx: t.turn_idx,
            da: t.da,
            da_z,
            quality: t.signals.quality,
            novelty: t.signals.novelty,
            coherence: t.signals.coherence,
        });
    }
    Ok(previews)
}

/// Recompute raw DA from layer_stats + rebuild session stats.
#[tauri::command]
pub fn tt_recompute_da(
    state: State<'_, TorchTunerState>,
) -> Result<Vec<TtDaPreview>, String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    // Recompute raw DA and zone means from layer_stats
    let mut stats = torch_tuner::SessionStats::new();
    let mut previews = Vec::new();
    for turn in &mut session.turns {
        turn.da = torch_tuner::compute_da_raw(&turn.layer_stats);
        turn.signals.quality = turn.da;
        turn.signals.coherence = torch_tuner::zone_mean_from_layers(&turn.layer_stats, 20, 50);
        stats.update(turn.da);
        turn.da_z = stats.z_score(turn.da);
        previews.push(TtDaPreview {
            turn_idx: turn.turn_idx,
            da: turn.da,
            da_z: turn.da_z,
            quality: turn.signals.quality,
            novelty: turn.signals.novelty,
            coherence: turn.signals.coherence,
        });
    }
    session.da_stats = stats;
    info!("[Torch Tuner] Recomputed DA for {} turns (mean: {:.6}, σ: {:.6})",
        previews.len(), session.da_stats.mean, session.da_stats.stddev());
    Ok(previews)
}

// ── Zone configuration commands ──────────────────────────────────

/// Get current zone definitions.
#[tauri::command]
pub fn tt_get_zones(
    state: State<'_, TorchTunerState>,
) -> Result<Vec<ZoneDef>, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok(session.zones.clone())
}

/// Set zone definitions. Validates no gaps/overlaps and full coverage of 0-80.
#[tauri::command]
pub fn tt_set_zones(
    state: State<'_, TorchTunerState>,
    zones: Vec<ZoneDef>,
) -> Result<(), String> {
    if zones.is_empty() {
        return Err("Zones cannot be empty".into());
    }

    // Sort by start
    let mut sorted = zones.clone();
    sorted.sort_by_key(|z| z.start);

    // Validate: starts at 0
    if sorted[0].start != 0 {
        return Err(format!("First zone must start at 0, got {}", sorted[0].start));
    }

    // Validate: ends at NUM_LAYERS
    let last = sorted.last().unwrap();
    if last.end != NUM_LAYERS {
        return Err(format!("Last zone must end at {}, got {}", NUM_LAYERS, last.end));
    }

    // Validate: no gaps or overlaps
    for i in 1..sorted.len() {
        if sorted[i].start != sorted[i - 1].end {
            return Err(format!(
                "Gap/overlap between {} (end={}) and {} (start={})",
                sorted[i - 1].name, sorted[i - 1].end,
                sorted[i].name, sorted[i].start
            ));
        }
    }

    // Validate: each zone has positive width
    for z in &sorted {
        if z.end <= z.start {
            return Err(format!("Zone {} has invalid range [{}, {})", z.name, z.start, z.end));
        }
    }

    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    session.zones = sorted;
    info!("[Torch Tuner] Zone definitions updated ({} zones)", session.zones.len());
    Ok(())
}

// ── Signal extraction config ─────────────────────────────────────

/// Get the full granular signal config.
#[tauri::command]
pub fn tt_get_signal_config(
    state: State<'_, TorchTunerState>,
) -> Result<SignalConfig, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok(session.signal_config.clone())
}

/// Set the full granular signal config.
#[tauri::command]
pub fn tt_set_signal_config(
    state: State<'_, TorchTunerState>,
    config: SignalConfig,
) -> Result<SignalLevel, String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    let preset = config.matching_preset();
    info!(
        "[Torch Tuner] Signal config: kv={} mode={} logprobs={} top={} step={} cap={} (preset: {:?})",
        config.kv_cache, config.signal_mode, config.logprobs,
        config.top_logprobs, config.layer_step, config.tensor_cap, preset
    );
    session.signal_config = config;
    Ok(preset)
}

/// Apply a preset signal level (convenience wrapper).
#[tauri::command]
pub fn tt_set_signal_level(
    state: State<'_, TorchTunerState>,
    level: SignalLevel,
) -> Result<SignalConfig, String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    let config = SignalConfig::from_preset(&level);
    info!("[Torch Tuner] Signal preset: {:?}", level);
    session.signal_config = config.clone();
    Ok(config)
}

/// Set extraction depth (how much data per signal).
#[tauri::command]
pub fn tt_set_extraction_depth(
    state: State<'_, TorchTunerState>,
    depth: ExtractionDepth,
) -> Result<(), String> {
    let mut session = state.session.lock().map_err(|e| e.to_string())?;
    info!("[Torch Tuner] Extraction depth: {:?}", depth);
    session.signal_config.depth = depth;
    Ok(())
}

/// Get the current extraction depth.
#[tauri::command]
pub fn tt_get_extraction_depth(
    state: State<'_, TorchTunerState>,
) -> Result<ExtractionDepth, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok(session.signal_config.depth.clone())
}

// ── Saved session management ────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct SavedSessionInfo {
    pub filename: String,
    pub session_id: String,
    pub model: Option<String>,
    pub created: String,
    pub total_turns: usize,
    pub avg_da: f64,
    pub size_bytes: u64,
    pub auto_saved: bool,
}

/// List all saved session files in the sessions/ directory.
#[tauri::command]
pub fn tt_list_saved_sessions() -> Result<Vec<SavedSessionInfo>, String> {
    let dir = std::path::Path::new("sessions");
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut sessions = Vec::new();
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed to read sessions dir: {}", e))?;

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let filename = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);

        // Parse just the metadata (not full turns) for listing
        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let json: serde_json::Value = match serde_json::from_str(&content) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let session_id = json.get("session_id")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        let model = json.get("model")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let created = json.get("created")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let auto_saved = json.get("auto_saved")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let summary = json.get("summary");
        let total_turns = summary
            .and_then(|s| s.get("total_turns"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        let avg_da = summary
            .and_then(|s| s.get("avg_da"))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);

        sessions.push(SavedSessionInfo {
            filename,
            session_id,
            model,
            created,
            total_turns,
            avg_da,
            size_bytes,
            auto_saved,
        });
    }

    // Sort by created date descending (newest first)
    sessions.sort_by(|a, b| b.created.cmp(&a.created));
    Ok(sessions)
}

/// Load a saved session from a JSON file, restoring turns into the active session.
#[tauri::command]
pub fn tt_load_saved_session(
    state: State<'_, TorchTunerState>,
    filename: String,
) -> Result<TtLoadSavedResult, String> {
    // Validate filename (no path traversal)
    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return Err("Invalid filename".to_string());
    }

    let path = std::path::Path::new("sessions").join(&filename);
    if !path.exists() {
        return Err(format!("Session file not found: {}", filename));
    }

    let content = std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read {}: {}", filename, e))?;

    let json: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| format!("Invalid JSON in {}: {}", filename, e))?;

    // Parse turns
    let turns_json = json.get("turns")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "No turns array in session file".to_string())?;

    let mut turns: Vec<TtTurnData> = Vec::with_capacity(turns_json.len());
    for (i, t) in turns_json.iter().enumerate() {
        let turn: TtTurnData = serde_json::from_value(t.clone())
            .map_err(|e| format!("Failed to parse turn {}: {}", i, e))?;
        turns.push(turn);
    }

    let model = json.get("model")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let threshold = json.get("threshold")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.10);
    let session_id = json.get("session_id")
        .and_then(|v| v.as_str())
        .unwrap_or("loaded")
        .to_string();

    let turn_count = turns.len();

    // Replace active session turns
    let mut session = state.session.lock().map_err(|e| e.to_string())?;

    // Auto-save current session if it has data
    if !session.turns.is_empty() {
        auto_save_session(&session);
    }

    session.turns = turns;
    session.model_name = model.clone();
    session.threshold = threshold;
    session.session_id = session_id.clone();
    session.trained = false;

    // Recompute DA stats from loaded turns
    let da_values: Vec<f64> = session.turns.iter().map(|t| t.da).collect();
    session.da_stats = torch_tuner::SessionStats::new();
    for da in &da_values {
        session.da_stats.update(*da);
    }

    info!(
        "[Torch Tuner] Loaded session {} from {} ({} turns)",
        session_id, filename, turn_count
    );

    Ok(TtLoadSavedResult {
        session_id,
        model,
        turns: turn_count,
        filename,
    })
}

#[derive(Debug, Serialize)]
pub struct TtLoadSavedResult {
    pub session_id: String,
    pub model: Option<String>,
    pub turns: usize,
    pub filename: String,
}

/// Get all turns from the current active session.
#[tauri::command]
pub fn tt_get_all_turns(
    state: State<'_, TorchTunerState>,
) -> Result<Vec<TtTurnData>, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    Ok(session.turns.clone())
}

/// Delete a saved session file.
#[tauri::command]
pub fn tt_delete_saved_session(filename: String) -> Result<(), String> {
    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return Err("Invalid filename".to_string());
    }
    let path = std::path::Path::new("sessions").join(&filename);
    if !path.exists() {
        return Err(format!("Session file not found: {}", filename));
    }
    std::fs::remove_file(&path)
        .map_err(|e| format!("Failed to delete {}: {}", filename, e))?;
    info!("[Torch Tuner] Deleted saved session: {}", filename);
    Ok(())
}

// ── Signal packet commands ───────────────────────────────────────────

/// List stored turns for a session's signal packets.
#[tauri::command]
pub fn tt_list_packets(session_id: String) -> Result<Vec<eigen_packets::TurnEntry>, String> {
    eigen_packets::PacketStore::new().list_turns(&session_id)
}

/// Load a single raw signal packet (lossless internals JSON).
#[tauri::command]
pub fn tt_load_packet(
    session_id: String,
    turn_idx: usize,
) -> Result<serde_json::Value, String> {
    let packet = eigen_packets::PacketStore::new().load(&session_id, turn_idx)?;
    Ok(packet.internals)
}

/// List all sessions that have stored signal packets.
#[tauri::command]
pub fn tt_list_packet_sessions() -> Result<Vec<eigen_packets::SessionSummary>, String> {
    eigen_packets::PacketStore::new().list_sessions()
}
