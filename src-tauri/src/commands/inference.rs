//! Inference engine and speculative decoding commands

use serde::Serialize;
use tauri::State;

use crate::mlx::WiredMemoryAnalysis;
use crate::speculative::{SpeculativeConfig, SpeculativeSignals, SpeculativeStats};
use super::AppState;

#[derive(Debug, Clone, Serialize)]
pub struct InferenceStatus {
    pub server_status: String,
    pub loaded_model: Option<String>,
    pub load_progress: u8,
    pub memory: InferenceMemory,
    pub performance: InferencePerformance,
    pub backend: String,
    pub speculative_enabled: bool,
    pub speculative_draft_model: Option<String>,
    pub server_port: u16,
}

#[derive(Debug, Clone, Serialize)]
pub struct InferenceMemory {
    pub system_total: u64,
    pub system_used: u64,
    pub system_free: u64,
    pub process_memory: u64,
    pub kv_cache_size: u64,
    pub model_weights: u64,
    // Detailed breakdown (macOS)
    pub wired: u64,
    pub active: u64,
    pub inactive: u64,
    pub compressed: u64,
    // ML process detection
    pub ml_processes: Vec<crate::mlx::MLProcess>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InferencePerformance {
    pub tokens_per_second: f64,
    pub avg_latency: f64,
    pub total_tokens: u64,
    pub total_requests: u64,
    pub uptime: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackendInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub port: u16,
    pub features: Vec<String>,
    pub supports_training: bool,
    pub supports_steering: bool,
    pub supports_kv_cache: bool,
}

#[tauri::command]
pub fn get_inference_status(state: State<AppState>) -> Result<InferenceStatus, String> {
    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;

    let mlx_status = mlx.check_status();
    let mem_stats = mlx.get_memory_stats();
    let backend = mlx.get_backend();
    let spec_settings = mlx.get_speculative_settings();

    let server_status = if mlx_status.running {
        if mlx_status.model_loaded.is_some() {
            "running".to_string()
        } else {
            "starting".to_string()
        }
    } else if mlx_status.error.is_some() {
        "error".to_string()
    } else {
        "stopped".to_string()
    };

    Ok(InferenceStatus {
        server_status,
        loaded_model: mlx_status.model_loaded,
        load_progress: 0,
        memory: InferenceMemory {
            system_total: mem_stats.system_total,
            system_used: mem_stats.system_used,
            system_free: mem_stats.system_free,
            process_memory: mem_stats.process_memory,
            kv_cache_size: 0,
            model_weights: 0,
            wired: mem_stats.wired,
            active: mem_stats.active,
            inactive: mem_stats.inactive,
            compressed: mem_stats.compressed,
            ml_processes: mem_stats.ml_processes,
        },
        performance: InferencePerformance {
            tokens_per_second: 0.0,
            avg_latency: 0.0,
            total_tokens: 0,
            total_requests: 0,
            uptime: 0,
        },
        backend: match backend {
            crate::mlx::MLXBackend::Eigen => "eigen".to_string(),
            crate::mlx::MLXBackend::Socratic => "socratic".to_string(),
        },
        speculative_enabled: spec_settings.enabled,
        speculative_draft_model: if spec_settings.enabled {
            Some(spec_settings.draft_model)
        } else {
            None
        },
        server_port: backend.port(),
    })
}

#[tauri::command]
pub fn start_inference_server(state: State<AppState>, model_id: String) -> Result<(), String> {
    if !["1B", "3B", "70B"].contains(&model_id.as_str()) {
        return Err(format!("Invalid model ID: {}", model_id));
    }

    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;
    mlx.start_server(&model_id)
}

#[tauri::command]
pub fn stop_inference_server(state: State<AppState>) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;
    mlx.stop_server()
}

#[tauri::command]
pub fn load_model(state: State<AppState>, model_id: String) -> Result<(), String> {
    if !["1B", "3B", "70B"].contains(&model_id.as_str()) {
        return Err(format!("Invalid model ID: {}", model_id));
    }

    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;
    mlx.load_model(&model_id)
}

#[tauri::command]
pub fn unload_model(state: State<AppState>) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;
    mlx.unload_model()
}

#[tauri::command]
pub fn set_inference_backend(state: State<AppState>, backend: String) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;

    let backend_enum = match backend.to_lowercase().as_str() {
        "eigen" => crate::mlx::MLXBackend::Eigen,
        "socratic" => crate::mlx::MLXBackend::Socratic,
        _ => return Err(format!("Invalid backend: {}. Must be 'eigen' or 'socratic'", backend)),
    };

    mlx.set_backend(backend_enum);
    Ok(())
}

#[tauri::command]
pub fn set_speculative_settings(
    state: State<AppState>,
    enabled: bool,
    draft_model: Option<String>,
) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;

    mlx.set_speculative_settings(crate::mlx::SpeculativeSettings {
        enabled,
        draft_model: draft_model.unwrap_or_else(|| {
            "mlx-community/Llama-3.2-1B-Instruct-4bit".to_string()
        }),
    });

    Ok(())
}

#[tauri::command]
pub fn start_inference_server_with_options(
    state: State<AppState>,
    model_id: String,
    backend: String,
    speculative_enabled: bool,
    draft_model: Option<String>,
) -> Result<(), String> {
    if !["1B", "3B", "70B"].contains(&model_id.as_str()) {
        return Err(format!("Invalid model ID: {}", model_id));
    }

    let backend_enum = match backend.to_lowercase().as_str() {
        "eigen" => crate::mlx::MLXBackend::Eigen,
        "socratic" => crate::mlx::MLXBackend::Socratic,
        _ => return Err(format!("Invalid backend: {}. Must be 'eigen' or 'socratic'", backend)),
    };

    let mlx = state.mlx.lock().map_err(|e| format!("Lock error: {}", e))?;
    mlx.start_server_with_options(&model_id, backend_enum, speculative_enabled, draft_model)
}

#[tauri::command]
pub fn get_available_backends() -> Vec<BackendInfo> {
    vec![
        BackendInfo {
            id: "eigen".to_string(),
            name: "Eigen".to_string(),
            description: "Fast inference with speculative decoding".to_string(),
            port: 8000,
            features: vec![
                "Speculative decoding".to_string(),
                "1.5x faster".to_string(),
                "Simple CLI".to_string(),
            ],
            supports_training: false,
            supports_steering: false,
            supports_kv_cache: false,
        },
        BackendInfo {
            id: "socratic".to_string(),
            name: "Socratic".to_string(),
            description: "Research features with training and analysis".to_string(),
            port: 8081,
            features: vec![
                "Fine-tuning".to_string(),
                "Steering vectors".to_string(),
                "KV cache extraction".to_string(),
                "Embeddings".to_string(),
            ],
            supports_training: true,
            supports_steering: true,
            supports_kv_cache: true,
        },
    ]
}

// Speculative decoding commands

#[tauri::command]
pub fn enable_speculative_decoding(
    state: State<AppState>,
    draft_model: String,
    target_model: String,
    speculation_length: Option<usize>,
) -> Result<(), String> {
    if !["1B", "3B"].contains(&draft_model.as_str()) {
        return Err(format!(
            "Invalid draft model: {}. Must be 1B or 3B",
            draft_model
        ));
    }
    if !["3B", "70B"].contains(&target_model.as_str()) {
        return Err(format!(
            "Invalid target model: {}. Must be 3B or 70B",
            target_model
        ));
    }

    let draft_size = match draft_model.as_str() {
        "1B" => 1,
        "3B" => 3,
        _ => return Err("Invalid draft model".to_string()),
    };
    let target_size = match target_model.as_str() {
        "3B" => 3,
        "70B" => 70,
        _ => return Err("Invalid target model".to_string()),
    };

    if draft_size >= target_size {
        return Err("Draft model must be smaller than target model".to_string());
    }

    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;

    let config = SpeculativeConfig {
        enabled: true,
        draft_model,
        target_model,
        speculation_length: speculation_length.unwrap_or(5),
        ..Default::default()
    };

    mlx.set_speculative_config(config)
}

#[tauri::command]
pub fn disable_speculative_decoding(state: State<AppState>) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;

    let config = SpeculativeConfig {
        enabled: false,
        ..Default::default()
    };

    mlx.set_speculative_config(config)
}

#[tauri::command]
pub fn get_speculative_config(state: State<AppState>) -> Result<SpeculativeConfig, String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    mlx.get_speculative_config()
}

#[tauri::command]
pub fn get_speculative_stats(state: State<AppState>) -> Result<Option<SpeculativeStats>, String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    mlx.get_speculative_stats()
}

#[tauri::command]
pub fn get_speculative_signals(
    state: State<AppState>,
) -> Result<Option<SpeculativeSignals>, String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;

    if let Some(stats) = mlx.get_speculative_stats()? {
        Ok(Some(SpeculativeSignals::from_stats(&stats)))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn set_speculation_length(state: State<AppState>, length: usize) -> Result<(), String> {
    if length == 0 || length > 20 {
        return Err("Speculation length must be between 1 and 20".to_string());
    }

    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    let mut config = mlx.get_speculative_config()?;
    config.speculation_length = length;
    mlx.set_speculative_config(config)
}

#[tauri::command]
pub fn set_kl_as_dopamine(state: State<AppState>, enabled: bool) -> Result<(), String> {
    let mlx = state.mlx.lock().map_err(|e| e.to_string())?;
    let mut config = mlx.get_speculative_config()?;
    config.use_kl_as_dopamine = enabled;
    mlx.set_speculative_config(config)
}

/// Analyze what's contributing to wired memory
#[tauri::command]
pub fn analyze_wired_memory() -> WiredMemoryAnalysis {
    crate::mlx::MLXManager::analyze_wired_memory()
}

/// Analyze active memory (non-ML processes)
#[tauri::command]
pub fn analyze_active_memory() -> Vec<crate::mlx::WiredContributor> {
    crate::mlx::MLXManager::analyze_active_memory()
}

/// Terminate a process by PID
#[tauri::command]
pub fn terminate_process(pid: u32) -> Result<String, String> {
    use std::process::Command;

    // Safety check - don't allow killing system processes
    if pid <= 1 {
        return Err("Cannot terminate system processes".to_string());
    }

    // Get process name first for confirmation
    let name = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    // Don't kill critical processes
    let protected = ["kernel_task", "launchd", "WindowServer", "loginwindow", "Finder"];
    if protected.iter().any(|p| name.contains(p)) {
        return Err(format!("Cannot terminate protected process: {}", name));
    }

    // Send SIGTERM (graceful)
    let result = Command::new("kill")
        .args(["-15", &pid.to_string()])
        .output();

    match result {
        Ok(output) => {
            if output.status.success() {
                Ok(format!("Terminated {} (PID {})", name, pid))
            } else {
                let err = String::from_utf8_lossy(&output.stderr);
                Err(format!("Failed to terminate: {}", err))
            }
        }
        Err(e) => Err(format!("Failed to execute kill: {}", e))
    }
}

/// Enable or disable memory watchdog auto-kill
#[tauri::command]
pub fn set_watchdog_enabled(enabled: bool) -> Result<String, String> {
    crate::memory_watchdog::set_watchdog_enabled(enabled);
    Ok(format!("Memory watchdog auto-kill: {}", if enabled { "enabled" } else { "disabled" }))
}

/// Get current memory watchdog status
#[tauri::command]
pub fn get_watchdog_status() -> Result<serde_json::Value, String> {
    // Get current memory stats
    use std::process::Command;

    // Get total memory
    let total_output = Command::new("sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .map_err(|e| format!("Failed to get total memory: {}", e))?;

    let total_bytes: u64 = String::from_utf8_lossy(&total_output.stdout)
        .trim()
        .parse()
        .unwrap_or(0);

    let total_gb = total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);

    // Get vm_stat
    let vm_output = Command::new("vm_stat")
        .output()
        .map_err(|e| format!("Failed to run vm_stat: {}", e))?;

    let vm_stat = String::from_utf8_lossy(&vm_output.stdout);

    let page_size: u64 = vm_stat
        .lines()
        .next()
        .and_then(|line| {
            line.split("page size of ")
                .nth(1)
                .and_then(|s| s.split(' ').next())
                .and_then(|s| s.parse().ok())
        })
        .unwrap_or(16384);

    let parse_pages = |key: &str| -> u64 {
        vm_stat
            .lines()
            .find(|line| line.starts_with(key))
            .and_then(|line| {
                line.split(':')
                    .nth(1)
                    .map(|s| s.trim().trim_end_matches('.'))
                    .and_then(|s| s.parse::<u64>().ok())
            })
            .unwrap_or(0)
    };

    let pages_to_gb = |pages: u64| -> f64 {
        (pages * page_size) as f64 / (1024.0 * 1024.0 * 1024.0)
    };

    let free_gb = pages_to_gb(parse_pages("Pages free"));
    let inactive_gb = pages_to_gb(parse_pages("Pages inactive"));
    let wired_gb = pages_to_gb(parse_pages("Pages wired down"));
    let active_gb = pages_to_gb(parse_pages("Pages active"));

    let effective_used = total_gb - free_gb - inactive_gb;
    let used_percent = (effective_used / total_gb) * 100.0;

    // Determine level
    let level = if used_percent >= 96.0 {
        "critical"
    } else if used_percent >= 92.0 {
        "danger"
    } else if used_percent >= 85.0 {
        "warn"
    } else {
        "ok"
    };

    Ok(serde_json::json!({
        "enabled": true,  // Watchdog is always running
        "thresholds": {
            "warn": 85,
            "danger": 92,
            "critical": 96
        },
        "current": {
            "total_gb": total_gb,
            "free_gb": free_gb,
            "inactive_gb": inactive_gb,
            "wired_gb": wired_gb,
            "active_gb": active_gb,
            "used_percent": used_percent,
            "level": level
        }
    }))
}
