//! Standalone Axum web server for Gemma Studio.
//!
//! Mirrors the Tauri IPC commands as REST endpoints, enabling headless
//! or browser-based access to the same functionality.
//!
//! Single route: `POST /api/{cmd}` — dispatches by command name.

use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{Path, State as AxumState},
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};

use gemma_studio_lib::db::Database;
use gemma_studio_lib::mlx;
use gemma_studio_lib::torch_tuner::{
    self, build_turn_data, compute_da_raw, zone_mean_from_layers, ChatMessage, DaConfig,
    ExtractionDepth, RawResponse, SessionStats, SignalConfig, SignalLevel, TorchTunerState,
    TrainingConfig, TtTurnData, ZoneDef, NUM_LAYERS, ZONES,
};

// ── Shared state ─────────────────────────────────────────────────────

struct WebState {
    torch_tuner: TorchTunerState,
    db: std::sync::Mutex<Database>,
}

// ── Helpers ──────────────────────────────────────────────────────────

fn to_json<T: serde::Serialize>(val: &T) -> Result<Value, String> {
    serde_json::to_value(val).map_err(|e| e.to_string())
}

fn auto_save_session(session: &torch_tuner::TorchTunerSession) {
    let _ = std::fs::create_dir_all("sessions");
    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!("sessions/auto_{}.json", timestamp);

    let turns_out: Vec<Value> = session
        .turns
        .iter()
        .map(|t| serde_json::to_value(t).unwrap_or_default())
        .collect();

    let avg_da = if session.turns.is_empty() {
        0.0
    } else {
        session.turns.iter().map(|t| t.da).sum::<f64>() / session.turns.len() as f64
    };

    let transcript = json!({
        "session_id": session.session_id,
        "model": session.model_name,
        "threshold": session.threshold,
        "created": chrono::Local::now().to_rfc3339(),
        "turns": turns_out,
        "summary": {
            "total_turns": session.turns.len(),
            "avg_da": avg_da,
            "high_quality_turns": session.turns.iter().filter(|t| t.da >= session.threshold).count(),
            "trained": session.trained,
        },
        "auto_saved": true,
    });

    if let Ok(json_str) = serde_json::to_string_pretty(&transcript) {
        let _ = std::fs::write(&filename, json_str);
    }
}

// ── Dispatch handler ─────────────────────────────────────────────────

async fn dispatch(
    AxumState(state): AxumState<Arc<WebState>>,
    Path(cmd): Path<String>,
    body: String,
) -> impl IntoResponse {
    let args: Value = if body.is_empty() {
        json!({})
    } else {
        serde_json::from_str(&body).unwrap_or(json!({}))
    };
    match dispatch_command(&state, &cmd, args).await {
        Ok(val) => (StatusCode::OK, Json(json!({ "result": val }))).into_response(),
        Err(e) => (StatusCode::OK, Json(json!({ "error": e }))).into_response(),
    }
}

async fn dispatch_command(
    state: &WebState,
    cmd: &str,
    args: Value,
) -> Result<Value, String> {
    match cmd {
        // ─── Torch Tuner: Simple Getters ─────────────────────────────

        "tt_get_server_url" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            to_json(&session.server_url)
        }

        "tt_get_status" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            let n = session.turns.len();
            let avg_da = if n == 0 {
                0.0
            } else {
                session.turns.iter().map(|t| t.da).sum::<f64>() / n as f64
            };
            let k = session.da_config.k_factor;
            let high_count = session.turns.iter().filter(|t| t.da_z > k).count();
            let avg_tps = if n == 0 {
                0.0
            } else {
                session
                    .turns
                    .iter()
                    .map(|t| t.tokens_per_second)
                    .sum::<f64>()
                    / n as f64
            };
            let total_time: f64 = session.turns.iter().map(|t| t.elapsed).sum();
            let (trend, trend_delta) = if n >= 4 {
                let half = n / 2;
                let first_half =
                    session.turns[..half].iter().map(|t| t.da).sum::<f64>() / half as f64;
                let second_half = session.turns[half..].iter().map(|t| t.da).sum::<f64>()
                    / (n - half) as f64;
                let delta = second_half - first_half;
                let threshold = avg_da * 0.1;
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
            let zone_trends: Vec<Value> = if n >= 2 {
                let first_half_end = (n / 2).max(1);
                ZONES
                    .iter()
                    .filter_map(|&(name, start, end, _)| {
                        let mut first_vals = Vec::new();
                        let mut last_vals = Vec::new();
                        for t in &session.turns[..first_half_end] {
                            for i in start..end {
                                first_vals
                                    .push(t.layer_stats.get(&i).map_or(0.0, |s| s.mean));
                            }
                        }
                        for t in &session.turns[n / 2..] {
                            for i in start..end {
                                last_vals
                                    .push(t.layer_stats.get(&i).map_or(0.0, |s| s.mean));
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
                            Some(json!({"name": name, "delta_pct": pct}))
                        } else {
                            None
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            };
            Ok(json!({
                "session_id": session.session_id,
                "model_name": session.model_name,
                "turn_count": n,
                "avg_da": avg_da,
                "high_count": high_count,
                "threshold": session.threshold,
                "da_mean": session.da_stats.mean,
                "da_stddev": session.da_stats.stddev(),
                "k_factor": session.da_config.k_factor,
                "avg_tps": avg_tps,
                "total_time": total_time,
                "trained": session.trained,
                "connected": session.connected,
                "trend": trend,
                "trend_delta": trend_delta,
                "zone_trends": zone_trends,
            }))
        }

        "tt_get_da_config" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            to_json(&session.da_config)
        }

        "tt_get_zones" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            to_json(&session.zones)
        }

        "tt_get_signal_config" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            to_json(&session.signal_config)
        }

        "tt_get_extraction_depth" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            to_json(&session.signal_config.depth)
        }

        "tt_get_training_config" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            to_json(&session.training_config)
        }

        "tt_get_auto_train" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            Ok(json!([session.auto_train, session.auto_train_threshold]))
        }

        // ─── Torch Tuner: Simple Setters ─────────────────────────────

        "tt_set_server_url" => {
            let url = args
                .get("url")
                .and_then(|v| v.as_str())
                .ok_or("Missing url")?
                .trim()
                .trim_end_matches('/')
                .to_string();
            if url.is_empty() {
                return Err("URL cannot be empty".into());
            }
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.server_url = url;
            session.connected = false;
            Ok(json!(null))
        }

        "tt_set_threshold" => {
            let threshold = args
                .get("threshold")
                .and_then(|v| v.as_f64())
                .ok_or("Missing threshold")?;
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.threshold = threshold.clamp(0.0, 1.0);
            Ok(json!(null))
        }

        "tt_set_da_config" => {
            let config: DaConfig = serde_json::from_value(
                args.get("config").cloned().ok_or("Missing config")?,
            )
            .map_err(|e| e.to_string())?;
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.da_config = config;
            Ok(json!(null))
        }

        "tt_set_zones" => {
            let zones: Vec<ZoneDef> = serde_json::from_value(
                args.get("zones").cloned().ok_or("Missing zones")?,
            )
            .map_err(|e| e.to_string())?;
            if zones.is_empty() {
                return Err("Zones cannot be empty".into());
            }
            let mut sorted = zones.clone();
            sorted.sort_by_key(|z| z.start);
            if sorted[0].start != 0 {
                return Err(format!(
                    "First zone must start at 0, got {}",
                    sorted[0].start
                ));
            }
            let last = sorted.last().unwrap();
            if last.end != NUM_LAYERS {
                return Err(format!(
                    "Last zone must end at {}, got {}",
                    NUM_LAYERS, last.end
                ));
            }
            for i in 1..sorted.len() {
                if sorted[i].start != sorted[i - 1].end {
                    return Err(format!(
                        "Gap/overlap between {} and {}",
                        sorted[i - 1].name, sorted[i].name
                    ));
                }
            }
            for z in &sorted {
                if z.end <= z.start {
                    return Err(format!("Zone {} has invalid range", z.name));
                }
            }
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.zones = sorted;
            Ok(json!(null))
        }

        "tt_set_signal_config" => {
            let config: SignalConfig = serde_json::from_value(
                args.get("config").cloned().ok_or("Missing config")?,
            )
            .map_err(|e| e.to_string())?;
            let preset = config.matching_preset();
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.signal_config = config;
            to_json(&preset)
        }

        "tt_set_signal_level" => {
            let level: SignalLevel = serde_json::from_value(
                args.get("level").cloned().ok_or("Missing level")?,
            )
            .map_err(|e| e.to_string())?;
            let config = SignalConfig::from_preset(&level);
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.signal_config = config.clone();
            to_json(&config)
        }

        "tt_set_extraction_depth" => {
            let depth: ExtractionDepth = serde_json::from_value(
                args.get("depth").cloned().ok_or("Missing depth")?,
            )
            .map_err(|e| e.to_string())?;
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.signal_config.depth = depth;
            Ok(json!(null))
        }

        "tt_set_training_config" => {
            let config: TrainingConfig = serde_json::from_value(
                args.get("config").cloned().ok_or("Missing config")?,
            )
            .map_err(|e| e.to_string())?;
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.training_config = config;
            Ok(json!(null))
        }

        "tt_set_auto_train" => {
            let enabled = args
                .get("enabled")
                .and_then(|v| v.as_bool())
                .ok_or("Missing enabled")?;
            let turn_threshold = args
                .get("turnThreshold")
                .or(args.get("turn_threshold"))
                .and_then(|v| v.as_u64())
                .map(|v| v as usize);
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.auto_train = enabled;
            if let Some(n) = turn_threshold {
                session.auto_train_threshold = n.max(1);
            }
            Ok(json!(null))
        }

        // ─── Torch Tuner: Computation ────────────────────────────────

        "tt_get_signals" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            let turns: Vec<Value> = session
                .turns
                .iter()
                .map(|t| {
                    let layer_means: Vec<f64> = (0..NUM_LAYERS)
                        .map(|i| t.layer_stats.get(&i).map_or(0.0, |s| s.mean))
                        .collect();
                    json!({
                        "turn_idx": t.turn_idx,
                        "da": t.da,
                        "da_z": t.da_z,
                        "quality": t.signals.quality,
                        "novelty": t.signals.novelty,
                        "coherence": t.signals.coherence,
                        "entropy": t.signals.entropy,
                        "confidence": t.signals.confidence,
                        "layer_means": layer_means,
                        "attn_entropy": t.signals.attn_entropy,
                        "residual_drift": t.signals.residual_drift,
                        "gate_sparsity": t.signals.gate_sparsity,
                        "decision_depth": t.signals.decision_depth,
                        "entropy_profile_slope": t.signals.entropy_profile_slope,
                        "spectral_complexity": t.signals.spectral_complexity,
                    })
                })
                .collect();
            let avg_da = if session.turns.is_empty() {
                0.0
            } else {
                session.turns.iter().map(|t| t.da).sum::<f64>() / session.turns.len() as f64
            };
            let k = session.da_config.k_factor;
            let high_count = session.turns.iter().filter(|t| t.da_z > k).count();
            Ok(json!({
                "turns": turns,
                "avg_da": avg_da,
                "high_count": high_count,
                "threshold": session.threshold,
            }))
        }

        "tt_get_layers" => {
            let turn_idx = args
                .get("turnIdx")
                .or(args.get("turn_idx"))
                .and_then(|v| v.as_u64())
                .map(|v| v as usize);
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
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
            let all_means: Vec<f64> = (0..NUM_LAYERS)
                .map(|i| turn.layer_stats.get(&i).map_or(0.0, |s| s.mean))
                .collect();
            let global_max = all_means.iter().cloned().fold(0.0f64, f64::max).max(1e-10);
            let layers: Vec<Value> = (0..NUM_LAYERS)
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
                    json!({
                        "layer_idx": i,
                        "zone": torch_tuner::zone_for_layer(i),
                        "mean": mean_v,
                        "max": max_v,
                        "delta_pct": delta_pct,
                        "bar_pct": mean_v / global_max,
                    })
                })
                .collect();
            let zones: Vec<Value> = ZONES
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
                    json!({
                        "name": name,
                        "start": start,
                        "end": end,
                        "mean": z_mean,
                        "max": z_max,
                    })
                })
                .collect();
            let prompt_preview = if turn.prompt.len() > 80 {
                format!("{}...", &turn.prompt[..77])
            } else {
                turn.prompt.clone()
            };
            Ok(json!({
                "turn_idx": idx,
                "da": turn.da,
                "prompt_preview": prompt_preview,
                "layers": layers,
                "zones": zones,
            }))
        }

        "tt_preview_da" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            let mut stats = SessionStats::new();
            let previews: Vec<Value> = session
                .turns
                .iter()
                .map(|t| {
                    stats.update(t.da);
                    let da_z = stats.z_score(t.da);
                    json!({
                        "turn_idx": t.turn_idx,
                        "da": t.da,
                        "da_z": da_z,
                        "quality": t.signals.quality,
                        "novelty": t.signals.novelty,
                        "coherence": t.signals.coherence,
                    })
                })
                .collect();
            Ok(json!(previews))
        }

        "tt_recompute_da" => {
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            let mut stats = SessionStats::new();
            let mut previews = Vec::new();
            for turn in &mut session.turns {
                turn.da = compute_da_raw(&turn.layer_stats);
                turn.signals.quality = turn.da;
                turn.signals.coherence = zone_mean_from_layers(&turn.layer_stats, 20, 50);
                stats.update(turn.da);
                turn.da_z = stats.z_score(turn.da);
                previews.push(json!({
                    "turn_idx": turn.turn_idx,
                    "da": turn.da,
                    "da_z": turn.da_z,
                    "quality": turn.signals.quality,
                    "novelty": turn.signals.novelty,
                    "coherence": turn.signals.coherence,
                }));
            }
            session.da_stats = stats;
            Ok(json!(previews))
        }

        "tt_get_all_turns" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            to_json(&session.turns)
        }

        // ─── Torch Tuner: Async HTTP (server proxy) ─────────────────

        "tt_probe" => {
            let url = args
                .get("url")
                .and_then(|v| v.as_str())
                .ok_or("Missing url")?
                .to_string();
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .map_err(|e| e.to_string())?;
            let mut result = json!({
                "url": url,
                "online": false,
                "has_health": false,
                "model_name": null,
                "http_status": null,
                "endpoints": [],
                "error": null,
            });
            let health_url = format!("{}/health", url);
            match client.get(&health_url).send().await {
                Ok(resp) => {
                    result["online"] = json!(true);
                    result["http_status"] = json!(resp.status().as_u16());
                    if resp.status().is_success() {
                        if let Ok(json_val) = resp.json::<Value>().await {
                            result["has_health"] = json!(true);
                            result["model_name"] =
                                json_val.get("model").cloned().unwrap_or(json!(null));
                        }
                    }
                }
                Err(e) => {
                    match client.get(format!("{}/", url)).send().await {
                        Ok(resp) => {
                            result["online"] = json!(true);
                            result["http_status"] = json!(resp.status().as_u16());
                        }
                        Err(_) => {
                            result["error"] =
                                json!(format!("Server unreachable: {}", e));
                            return Ok(result);
                        }
                    }
                }
            }
            if result["online"].as_bool().unwrap_or(false) {
                let mut endpoints = Vec::new();
                for path in [
                    "/health",
                    "/v1/chat/completions",
                    "/v1/adapters/current",
                    "/internals",
                ] {
                    let ep_url = format!("{}{}", url, path);
                    let available = match client.head(&ep_url).send().await {
                        Ok(resp) => {
                            let s = resp.status().as_u16();
                            s == 200 || s == 405 || s == 400
                        }
                        Err(_) => match client.get(&ep_url).send().await {
                            Ok(resp) => resp.status().as_u16() != 404,
                            Err(_) => false,
                        },
                    };
                    endpoints.push(json!({"path": path, "available": available}));
                }
                result["endpoints"] = json!(endpoints);
            }
            Ok(result)
        }

        "tt_connect" => {
            let server_url = {
                let session =
                    state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
                session.server_url.clone()
            };
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .map_err(|e| e.to_string())?;
            let resp = client
                .get(format!("{}/health", server_url))
                .send()
                .await
                .map_err(|e| format!("Cannot connect: {}", e))?;
            let health: Value = resp
                .json()
                .await
                .map_err(|e| format!("Parse error: {}", e))?;
            let model_name = health
                .get("model")
                .and_then(|v| v.as_str())
                .map(String::from);
            let draft_model = health
                .get("draft_model")
                .and_then(|v| v.as_str())
                .map(String::from);
            let speculative = health
                .get("speculative_enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let adapter = health
                .get("adapter_path")
                .and_then(|v| v.as_str())
                .map(String::from);
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            if !session.turns.is_empty() {
                auto_save_session(&session);
                session.turns.clear();
                session.messages.clear();
                session.trained = false;
                session.da_stats = SessionStats::new();
                session.session_id =
                    format!("socratic-{}", &uuid::Uuid::new_v4().to_string()[..12]);
            }
            session.model_name = model_name.clone();
            session.connected = true;
            Ok(json!({
                "session_id": session.session_id,
                "model_name": model_name,
                "draft_model": draft_model,
                "speculative": speculative,
                "adapter": adapter,
            }))
        }

        "tt_ask" => {
            let question = args
                .get("question")
                .and_then(|v| v.as_str())
                .ok_or("Missing question")?
                .to_string();
            let (session_id, messages, turn_idx, server_url, sig) = {
                let mut session =
                    state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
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

            // Build request body
            let mut body = json!({
                "messages": messages,
                "max_tokens": 2048,
                "temperature": 0.7,
                "session_id": session_id,
            });
            if sig.kv_cache {
                body["return_kv_cache"] = json!(true);
                body["signal_level"] = json!(sig.signal_mode);
                if sig.layer_step > 1 {
                    body["kv_layer_step"] = json!(sig.layer_step);
                }
                if sig.tensor_cap > 0 {
                    body["kv_sample_cap"] = json!(sig.tensor_cap);
                }
            }
            if sig.logprobs && sig.top_logprobs > 0 {
                body["logprobs"] = json!(true);
                body["top_logprobs"] = json!(sig.top_logprobs);
            }
            body["extraction_depth"] =
                serde_json::to_value(&sig.depth).unwrap_or(json!("standard"));
            if sig.attention {
                body["return_attention"] = json!(true);
            }
            if sig.residual {
                body["return_residual"] = json!(true);
            }
            if sig.gate {
                body["return_gate"] = json!(true);
            }
            if sig.rmsnorm {
                body["return_rmsnorm"] = json!(true);
            }
            if sig.q_proj {
                body["return_q_proj"] = json!(true);
            }
            if sig.logit_lens {
                body["return_logit_lens"] = json!(true);
            }
            if sig.entropy_lens {
                body["return_entropy_lens"] = json!(true);
            }
            if sig.spectral {
                body["return_spectral"] = json!(true);
            }

            let url = format!("{}/v1/chat/completions", server_url);
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(300))
                .build()
                .map_err(|e| e.to_string())?;
            let t0 = std::time::Instant::now();
            let response = client.post(&url).json(&body).send().await.map_err(|e| {
                if let Ok(mut s) = state.torch_tuner.session.lock() {
                    s.messages.pop();
                }
                if e.is_timeout() {
                    "Request timed out (300s)".to_string()
                } else {
                    format!("Request failed: {}", e)
                }
            })?;
            if !response.status().is_success() {
                let status = response.status();
                let body_text = response.text().await.unwrap_or_default();
                if let Ok(mut s) = state.torch_tuner.session.lock() {
                    s.messages.pop();
                }
                return Err(format!("Server error ({}): {}", status, body_text));
            }
            let elapsed = t0.elapsed().as_secs_f64();

            // Parse response — handle both plain JSON and SSE
            let content_type = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            let raw: RawResponse = if content_type.contains("text/event-stream") {
                let text = response.text().await.map_err(|e| {
                    if let Ok(mut s) = state.torch_tuner.session.lock() {
                        s.messages.pop();
                    }
                    format!("Stream error: {}", e)
                })?;
                let mut final_raw: Option<RawResponse> = None;
                for block in text.split("\n\n") {
                    for line in block.lines() {
                        if let Some(data) = line.strip_prefix("data: ") {
                            if let Ok(event) = serde_json::from_str::<Value>(data) {
                                if event.get("type").and_then(|t| t.as_str())
                                    == Some("complete")
                                {
                                    if let Some(data_val) = event.get("data") {
                                        final_raw =
                                            serde_json::from_value(data_val.clone()).ok();
                                    }
                                }
                            }
                        }
                    }
                }
                final_raw.ok_or_else(|| {
                    if let Ok(mut s) = state.torch_tuner.session.lock() {
                        s.messages.pop();
                    }
                    "No complete event in SSE stream".to_string()
                })?
            } else {
                response.json().await.map_err(|e| {
                    if let Ok(mut s) = state.torch_tuner.session.lock() {
                        s.messages.pop();
                    }
                    format!("Parse error: {}", e)
                })?
            };

            let mut turn = build_turn_data(turn_idx, &question, &raw, elapsed);
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.da_stats.update(turn.da);
            turn.da_z = session.da_stats.z_score(turn.da);
            session.messages.push(ChatMessage {
                role: "assistant".into(),
                content: turn.response.clone(),
            });
            session.turns.push(turn.clone());
            to_json(&turn)
        }

        "tt_train" => {
            let (high_turns_payload, output_path, config, server_url) = {
                let session =
                    state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
                let k = session.da_config.k_factor;
                let min_turns = session.da_config.min_turns;
                let high_turns: Vec<&TtTurnData> =
                    session.turns.iter().filter(|t| t.da_z > k).collect();
                if high_turns.is_empty() || session.turns.len() < min_turns {
                    let reason = if session.turns.len() < min_turns {
                        format!(
                            "Need {} turns for baseline (have {})",
                            min_turns,
                            session.turns.len()
                        )
                    } else {
                        format!("No turns above {:.1}\u{03c3}", k)
                    };
                    return Ok(json!({"success": false, "error": reason}));
                }
                let turns_payload: Vec<Value> = high_turns
                    .iter()
                    .map(|t| {
                        let zs = &t.signals.zone_summary;
                        json!({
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
                let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
                let output = format!("adapters/socratic_{}", timestamp);
                (
                    turns_payload,
                    output,
                    session.training_config.clone(),
                    session.server_url.clone(),
                )
            };
            let mut config_json = json!({
                "learning_rate": config.learning_rate,
                "iterations": config.iterations,
                "batch_size": config.batch_size,
                "lora_rank": config.lora_rank,
                "lora_alpha": config.lora_alpha,
                "lora_dropout": config.lora_dropout,
                "lora_layers": config.lora_layers,
                "max_seq_length": config.max_seq_length,
                "weight_decay": config.weight_decay,
            });
            if config.use_zone_scaling {
                if let Some(ref zs) = config.zone_scales {
                    config_json["use_zone_scaling"] = json!(true);
                    config_json["zone_scales"] = json!({
                        "glu": zs.glu,
                        "gaba": zs.gaba,
                        "ach": zs.ach,
                        "ne": zs.ne,
                        "da": zs.da,
                    });
                }
            }
            let mut req_body = json!({
                "turns": high_turns_payload,
                "output_path": output_path,
                "config": config_json,
            });
            if let Some(ref base) = config.base_adapter {
                req_body["base_adapter"] = json!(base);
            }
            let result: Value =
                mlx::server_post(&server_url, "/v1/train/socratic", &req_body, 600, "train")
                    .await?;
            let success = result
                .get("success")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if success {
                let mut session =
                    state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
                session.trained = true;
            }
            Ok(json!({
                "success": success,
                "adapter_path": result.get("adapter_path").and_then(|v| v.as_str()),
                "turns_used": result.get("turns_used").and_then(|v| v.as_u64()),
                "before_perplexity": result.get("before_perplexity").and_then(|v| v.as_f64()),
                "after_perplexity": result.get("after_perplexity").and_then(|v| v.as_f64()),
                "improvement": result.get("improvement").and_then(|v| v.as_f64()),
                "final_train_loss": result.get("final_train_loss").and_then(|v| v.as_f64()),
                "training_time_seconds": result.get("training_time_seconds").and_then(|v| v.as_f64()),
                "error": result.get("error").and_then(|v| v.as_str()),
            }))
        }

        // ─── Torch Tuner: Server proxy (adapter/steering/session) ────

        "tt_load_adapter" => {
            let adapter_path = args
                .get("adapterPath")
                .or(args.get("adapter_path"))
                .and_then(|v| v.as_str())
                .ok_or("Missing adapterPath")?
                .to_string();
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            let result: Value = mlx::server_post(
                &server_url,
                "/v1/adapters/load",
                &json!({"adapter_path": adapter_path}),
                60,
                "load adapter",
            )
            .await?;
            let status = result
                .get("status")
                .and_then(|v| v.as_str())
                .map(String::from);
            let success = status.as_deref() == Some("loaded");
            Ok(json!({
                "success": success,
                "status": status,
                "rank": result.get("adapter").and_then(|a| a.get("rank")).and_then(|v| v.as_u64()),
                "num_layers": result.get("adapter").and_then(|a| a.get("num_layers")).and_then(|v| v.as_u64()),
                "error": if !success {
                    Some(format!("Load failed: {}", status.as_deref().unwrap_or("unknown")))
                } else {
                    None
                },
            }))
        }

        "tt_get_adapter" => {
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .map_err(|e| e.to_string())?;
            let resp = client
                .get(format!("{}/v1/adapters/current", server_url))
                .send()
                .await
                .map_err(|e| format!("Failed: {}", e))?;
            resp.json::<Value>()
                .await
                .map_err(|e| format!("Parse error: {}", e))
        }

        "tt_unload_adapter" => {
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            mlx::server_post::<Value, Value>(
                &server_url,
                "/v1/adapters/unload",
                &json!({}),
                30,
                "unload adapter",
            )
            .await
        }

        "tt_merge_adapter" => {
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            mlx::server_post::<Value, Value>(
                &server_url,
                "/v1/adapters/merge",
                &json!({}),
                120,
                "merge adapter",
            )
            .await
        }

        "tt_steer" => {
            let apply = args
                .get("apply")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let scale = args.get("scale").and_then(|v| v.as_f64());
            let (steer_turns, server_url) = {
                let session =
                    state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
                let k = session.da_config.k_factor;
                let high_turns: Vec<&TtTurnData> =
                    session.turns.iter().filter(|t| t.da_z > k).collect();
                if high_turns.is_empty() {
                    return Ok(json!({
                        "success": false,
                        "error": format!("No turns above {:.1}\u{03c3}", k),
                    }));
                }
                let turns: Vec<Value> = high_turns
                    .iter()
                    .map(|t| {
                        json!({
                            "response": t.response,
                            "signals": {
                                "dopamine_peak": t.signals.quality,
                                "ach_peak": t.signals.coherence,
                                "consolidation_weight": t.da,
                            }
                        })
                    })
                    .collect();
                (
                    json!({"turns": turns, "quality_threshold": session.threshold}),
                    session.server_url.clone(),
                )
            };
            let extract_result: Value = mlx::server_post(
                &server_url,
                "/v1/steering/extract",
                &steer_turns,
                120,
                "steer extract",
            )
            .await?;
            let vector_path = extract_result
                .get("vector_path")
                .and_then(|v| v.as_str())
                .map(String::from);
            let source_turns = extract_result
                .get("source_turns")
                .and_then(|v| v.as_u64());
            let num_layers = extract_result
                .get("num_layers")
                .and_then(|v| v.as_u64());
            let mut applied = false;
            let actual_scale = scale.unwrap_or(1.0);
            if apply {
                if let Some(ref vp) = vector_path {
                    let apply_result: Value = mlx::server_post(
                        &server_url,
                        "/v1/steering/apply",
                        &json!({"vector_path": vp, "scale": actual_scale}),
                        30,
                        "steer apply",
                    )
                    .await?;
                    applied = apply_result
                        .get("active")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                }
            }
            Ok(json!({
                "success": true,
                "vector_path": vector_path,
                "source_turns": source_turns,
                "num_layers": num_layers,
                "applied": applied,
                "scale": if apply { Some(actual_scale) } else { None },
                "error": null,
            }))
        }

        "tt_steering_status" => {
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .map_err(|e| e.to_string())?;
            let resp = client
                .get(format!("{}/v1/steering/status", server_url))
                .send()
                .await
                .map_err(|e| format!("Failed: {}", e))?;
            resp.json::<Value>()
                .await
                .map_err(|e| format!("Parse error: {}", e))
        }

        "tt_remove_steering" => {
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            mlx::server_post::<Value, Value>(
                &server_url,
                "/v1/steering/remove",
                &json!({}),
                30,
                "remove steering",
            )
            .await
        }

        "tt_list_sessions" => {
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            mlx::server_post::<Value, Value>(
                &server_url,
                "/v1/sessions/list",
                &json!({}),
                10,
                "list sessions",
            )
            .await
        }

        "tt_clear_session" => {
            let session_id = args
                .get("session_id")
                .or(args.get("sessionId"))
                .and_then(|v| v.as_str())
                .map(String::from);
            let (sid, server_url) = {
                let session =
                    state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
                let id = session_id.unwrap_or_else(|| session.session_id.clone());
                (id, session.server_url.clone())
            };
            mlx::server_post::<Value, Value>(
                &server_url,
                "/v1/sessions/clear",
                &json!({"session_id": sid}),
                10,
                "clear session",
            )
            .await
        }

        "tt_embeddings" => {
            let text = args
                .get("text")
                .and_then(|v| v.as_str())
                .ok_or("Missing text")?
                .to_string();
            let layer = args
                .get("layer")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(40);
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            mlx::server_post::<Value, Value>(
                &server_url,
                "/v1/embeddings",
                &json!({"text": text, "layer": layer}),
                60,
                "embeddings",
            )
            .await
        }

        "tt_generation_internals" => {
            let server_url = {
                state
                    .torch_tuner
                    .session
                    .lock()
                    .map_err(|e| e.to_string())?
                    .server_url
                    .clone()
            };
            mlx::server_post::<Value, Value>(
                &server_url,
                "/v1/generation_internals",
                &json!({}),
                30,
                "generation internals",
            )
            .await
        }

        // ─── Torch Tuner: Session management (local state) ──────────

        "tt_reset" => {
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            session.turns.clear();
            session.messages.clear();
            session.trained = false;
            session.da_stats = SessionStats::new();
            session.session_id =
                format!("socratic-{}", &uuid::Uuid::new_v4().to_string()[..12]);
            Ok(json!(session.session_id))
        }

        "tt_save_session" => {
            let session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
            let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
            let filename = format!("sessions/socratic_{}.json", timestamp);
            std::fs::create_dir_all("sessions")
                .map_err(|e| format!("Failed to create sessions dir: {}", e))?;
            let turns_out: Vec<Value> = session
                .turns
                .iter()
                .map(|t| serde_json::to_value(t).unwrap_or_default())
                .collect();
            let avg_da = if session.turns.is_empty() {
                0.0
            } else {
                session.turns.iter().map(|t| t.da).sum::<f64>() / session.turns.len() as f64
            };
            let zones_map: HashMap<&str, Value> = ZONES
                .iter()
                .map(|&(name, start, end, _)| (name, json!({"start": start, "end": end})))
                .collect();
            let transcript = json!({
                "session_id": session.session_id,
                "model": session.model_name,
                "threshold": session.threshold,
                "num_layers": NUM_LAYERS,
                "zones": zones_map,
                "created": chrono::Local::now().to_rfc3339(),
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
            Ok(json!(filename))
        }

        "tt_import_conduct_deployment" => {
            let home =
                std::env::var("HOME").map_err(|_| "HOME not set".to_string())?;
            let manifest_path = std::path::PathBuf::from(&home)
                .join(".conduct")
                .join("deployments")
                .join("active.json");
            if !manifest_path.exists() {
                return Err(format!(
                    "No conduct deployment found at {}",
                    manifest_path.display()
                ));
            }
            let data = std::fs::read_to_string(&manifest_path)
                .map_err(|e| format!("Read error: {}", e))?;
            let manifest: Value =
                serde_json::from_str(&data).map_err(|e| format!("Parse error: {}", e))?;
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
            {
                let mut session =
                    state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
                session.server_url = endpoint.clone();
                session.connected = false;
                session.signal_config = if signals_enabled {
                    SignalConfig::from_preset(&SignalLevel::Full)
                } else {
                    SignalConfig::from_preset(&SignalLevel::Minimal)
                };
            }
            Ok(json!({
                "endpoint": endpoint,
                "model": model,
                "backend": backend,
                "context_length": context_length,
                "signals_enabled": signals_enabled,
                "signal_types": signal_types,
            }))
        }

        // ─── Torch Tuner: Saved session / packet filesystem ─────────

        "tt_list_saved_sessions" => {
            let dir = std::path::Path::new("sessions");
            if !dir.exists() {
                return Ok(json!([]));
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
                let filename = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let content = match std::fs::read_to_string(&path) {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                let file_json: Value = match serde_json::from_str(&content) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let session_id = file_json
                    .get("session_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                let model = file_json
                    .get("model")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let created = file_json
                    .get("created")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let auto_saved = file_json
                    .get("auto_saved")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let summary = file_json.get("summary");
                let total_turns = summary
                    .and_then(|s| s.get("total_turns"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                let avg_da = summary
                    .and_then(|s| s.get("avg_da"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                sessions.push(json!({
                    "filename": filename,
                    "session_id": session_id,
                    "model": model,
                    "created": created,
                    "total_turns": total_turns,
                    "avg_da": avg_da,
                    "size_bytes": size_bytes,
                    "auto_saved": auto_saved,
                }));
            }
            // Sort by created date descending (newest first)
            sessions.sort_by(|a, b| {
                let ac = a.get("created").and_then(|v| v.as_str()).unwrap_or("");
                let bc = b.get("created").and_then(|v| v.as_str()).unwrap_or("");
                bc.cmp(ac)
            });
            Ok(json!(sessions))
        }

        "tt_load_saved_session" => {
            let filename = args
                .get("filename")
                .and_then(|v| v.as_str())
                .ok_or("Missing filename")?
                .to_string();
            if filename.contains("..") || filename.contains('/') || filename.contains('\\')
            {
                return Err("Invalid filename".into());
            }
            let path = std::path::Path::new("sessions").join(&filename);
            if !path.exists() {
                return Err(format!("Session file not found: {}", filename));
            }
            let content = std::fs::read_to_string(&path)
                .map_err(|e| format!("Failed to read {}: {}", filename, e))?;
            let file_json: Value = serde_json::from_str(&content)
                .map_err(|e| format!("Invalid JSON in {}: {}", filename, e))?;
            let turns_json = file_json
                .get("turns")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "No turns array in session file".to_string())?;
            let mut turns: Vec<TtTurnData> = Vec::with_capacity(turns_json.len());
            for (i, t) in turns_json.iter().enumerate() {
                let turn: TtTurnData = serde_json::from_value(t.clone())
                    .map_err(|e| format!("Failed to parse turn {}: {}", i, e))?;
                turns.push(turn);
            }
            let model = file_json
                .get("model")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let threshold = file_json
                .get("threshold")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.10);
            let session_id = file_json
                .get("session_id")
                .and_then(|v| v.as_str())
                .unwrap_or("loaded")
                .to_string();
            let turn_count = turns.len();
            let mut session = state.torch_tuner.session.lock().map_err(|e| e.to_string())?;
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
            session.da_stats = SessionStats::new();
            for da in &da_values {
                session.da_stats.update(*da);
            }
            Ok(json!({
                "session_id": session_id,
                "model": model,
                "turns": turn_count,
                "filename": filename,
            }))
        }

        "tt_delete_saved_session" => {
            let filename = args
                .get("filename")
                .and_then(|v| v.as_str())
                .ok_or("Missing filename")?
                .to_string();
            if filename.contains("..") || filename.contains('/') || filename.contains('\\')
            {
                return Err("Invalid filename".into());
            }
            let path = std::path::Path::new("sessions").join(&filename);
            if !path.exists() {
                return Err(format!("Not found: {}", filename));
            }
            std::fs::remove_file(&path)
                .map_err(|e| format!("Delete failed: {}", e))?;
            Ok(json!(null))
        }

        "tt_list_packets" => {
            let session_id = args
                .get("session_id")
                .or(args.get("sessionId"))
                .and_then(|v| v.as_str())
                .ok_or("Missing session_id")?
                .to_string();
            to_json(&eigen_packets::PacketStore::new().list_turns(&session_id)?)
        }

        "tt_load_packet" => {
            let session_id = args
                .get("session_id")
                .or(args.get("sessionId"))
                .and_then(|v| v.as_str())
                .ok_or("Missing session_id")?
                .to_string();
            let turn_idx = args
                .get("turn_idx")
                .or(args.get("turnIdx"))
                .and_then(|v| v.as_u64())
                .ok_or("Missing turn_idx")? as usize;
            let packet = eigen_packets::PacketStore::new().load(&session_id, turn_idx)?;
            Ok(packet.internals)
        }

        "tt_list_packet_sessions" => {
            to_json(&eigen_packets::PacketStore::new().list_sessions()?)
        }

        // ─── Experiment / Discourse commands (database) ──────────────

        "get_experiment_definitions" => {
            // Return empty list — full definitions live in the Tauri commands module
            Ok(json!([]))
        }

        "list_experiments" => {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            to_json(&db.get_experiments().map_err(|e| e.to_string())?)
        }

        "create_experiment" => {
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or("Missing name")?
                .to_string();
            let description = args
                .get("description")
                .and_then(|v| v.as_str())
                .ok_or("Missing description")?
                .to_string();
            let experiment_type = args
                .get("experiment_type")
                .or(args.get("experimentType"))
                .and_then(|v| v.as_str())
                .ok_or("Missing experiment_type")?
                .to_string();
            let config = args
                .get("config")
                .and_then(|v| v.as_str())
                .unwrap_or("{}")
                .to_string();
            let db = state.db.lock().map_err(|e| e.to_string())?;
            to_json(
                &db.create_experiment(&name, &description, &experiment_type, &config)
                    .map_err(|e| e.to_string())?,
            )
        }

        "update_experiment" => {
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or("Missing id")?
                .to_string();
            let status = args
                .get("status")
                .and_then(|v| v.as_str())
                .ok_or("Missing status")?
                .to_string();
            let results = args
                .get("results")
                .and_then(|v| v.as_str())
                .map(String::from);
            let db = state.db.lock().map_err(|e| e.to_string())?;
            db.update_experiment_status(&id, &status, results.as_deref())
                .map_err(|e| e.to_string())?;
            Ok(json!(null))
        }

        "create_discourse" => {
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or("Missing name")?
                .to_string();
            let experiment_id = args
                .get("experiment_id")
                .or(args.get("experimentId"))
                .and_then(|v| v.as_str())
                .map(String::from);
            let db = state.db.lock().map_err(|e| e.to_string())?;
            to_json(
                &db.create_discourse(&name, experiment_id.as_deref())
                    .map_err(|e| e.to_string())?,
            )
        }

        "list_discourses" => {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            to_json(&db.get_discourses().map_err(|e| e.to_string())?)
        }

        "get_discourse_turns" => {
            let discourse_id = args
                .get("discourse_id")
                .or(args.get("discourseId"))
                .and_then(|v| v.as_str())
                .ok_or("Missing discourse_id")?
                .to_string();
            let db = state.db.lock().map_err(|e| e.to_string())?;
            to_json(&db.get_turns(&discourse_id).map_err(|e| e.to_string())?)
        }

        // ─── Catch-all ───────────────────────────────────────────────

        _ => Err(format!("Command '{}' not available in web mode", cmd)),
    }
}

// ── Main ─────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .init();

    // Data directory
    let data_dir = std::env::var("SOCRATIC_DATA_PATH").unwrap_or_else(|_| {
        std::env::var("HOME")
            .map(|h| format!("{}/.gemma-studio", h))
            .unwrap_or_else(|_| ".gemma-studio".to_string())
    });
    std::fs::create_dir_all(&data_dir).expect("Failed to create data directory");

    // Database
    let db_path = format!("{}/gemma_studio.db", data_dir);
    let db = Database::new(&db_path).expect("Failed to initialize database");

    // Shared state
    let state = Arc::new(WebState {
        torch_tuner: TorchTunerState::new(),
        db: std::sync::Mutex::new(db),
    });

    // CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Router
    let app = Router::new()
        .route("/api/{cmd}", post(dispatch))
        .layer(cors)
        .with_state(state);

    let addr = "0.0.0.0:3001";
    log::info!("Socratic Server listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to port 3001");
    axum::serve(listener, app)
        .await
        .expect("Server error");
}
