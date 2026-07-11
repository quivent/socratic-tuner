//! Deploy commands — wraps gh200-deploy.py for remote GPU server management.
//!
//! Also reads anime config and Lambda Cloud API for server discovery.
//! Resource monitoring command for Torch Tuner state size.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;
use tauri::State;
use crate::torch_tuner::TorchTunerState;

// ── Types ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployServer {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub gpu: String,
    pub source: String, // "anime", "conduct", "manual"
    pub cost_per_hour: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeployResult {
    pub status: String,
    pub endpoint: Option<String>,
    pub signal_count: Option<u32>,
    pub adapter_endpoints: Option<bool>,
    pub message: String,
    pub raw_output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LambdaInstance {
    pub id: String,
    pub name: Option<String>,
    pub ip: Option<String>,
    pub status: String,
    pub instance_type: LambdaInstanceType,
    pub region: LambdaRegion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LambdaInstanceType {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LambdaRegion {
    pub name: String,
    pub description: String,
}

// ── Helpers ────────────────────────────────────────────────────────

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}

fn project_dir() -> PathBuf {
    std::env::var("SOCRATIC_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join("gemma-studio"))
}

fn deploy_script() -> PathBuf {
    project_dir().join("tools/gh200-deploy.py")
}

fn run_deploy(host: &str, extra_args: &[&str]) -> Result<DeployResult, String> {
    let script = deploy_script();
    if !script.exists() {
        return Err(format!("Deploy script not found: {}", script.display()));
    }

    let mut cmd = Command::new("python3");
    cmd.arg(&script);
    cmd.arg(host);
    for arg in extra_args {
        cmd.arg(arg);
    }
    cmd.arg("--json");

    let output = cmd.output().map_err(|e| format!("Failed to run deploy script: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    // The script writes JSON to stdout and human-readable logs to stderr
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&stdout) {
        Ok(DeployResult {
            status: parsed["status"].as_str().unwrap_or("unknown").to_string(),
            endpoint: parsed["endpoint"].as_str().map(|s| s.to_string()),
            signal_count: parsed["signal_count"].as_u64().map(|n| n as u32),
            adapter_endpoints: parsed["adapter_endpoints"].as_bool(),
            message: parsed["message"].as_str().unwrap_or("").to_string(),
            raw_output: stderr,
        })
    } else {
        // Script ran but didn't produce JSON — return stderr as the output
        let status = if output.status.success() { "ok" } else { "error" };
        Ok(DeployResult {
            status: status.to_string(),
            endpoint: None,
            signal_count: None,
            adapter_endpoints: None,
            message: if !stderr.is_empty() { stderr.clone() } else { stdout.clone() },
            raw_output: format!("{}{}", stderr, stdout),
        })
    }
}

// ── Tauri Commands ─────────────────────────────────────────────────

#[tauri::command]
pub fn deploy_status(host: String) -> Result<DeployResult, String> {
    run_deploy(&host, &["--status"])
}

#[tauri::command]
pub fn deploy_run(host: String) -> Result<DeployResult, String> {
    run_deploy(&host, &[])
}

#[tauri::command]
pub fn deploy_init(host: String) -> Result<DeployResult, String> {
    run_deploy(&host, &["--init"])
}

#[tauri::command]
pub fn deploy_verify(host: String) -> Result<DeployResult, String> {
    run_deploy(&host, &["--verify"])
}

#[tauri::command]
pub fn deploy_stop(host: String) -> Result<DeployResult, String> {
    run_deploy(&host, &["--stop"])
}

#[tauri::command]
pub fn deploy_restart(host: String) -> Result<DeployResult, String> {
    run_deploy(&host, &["--restart"])
}

#[tauri::command]
pub fn deploy_list_servers() -> Result<Vec<DeployServer>, String> {
    let mut servers = Vec::new();

    // Source 1: anime config (~/.config/anime/config.yaml)
    let anime_path = home_dir().join(".config/anime/config.yaml");
    if anime_path.exists() {
        if let Ok(contents) = std::fs::read_to_string(&anime_path) {
            // Simple YAML parsing for servers list — avoids adding a yaml dep.
            // Expects format:
            //   servers:
            //     - name: gh200-1
            //       host: 198.51.100.1
            //       port: 8000
            //       gpu: GH200
            //       cost_per_hour: 2.49
            let mut in_servers = false;
            let mut current: Option<DeployServer> = None;

            for line in contents.lines() {
                let trimmed = line.trim();
                if trimmed == "servers:" {
                    in_servers = true;
                    continue;
                }
                if !in_servers {
                    continue;
                }
                // End of servers block if we hit a non-indented line
                if !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty() {
                    break;
                }
                if trimmed.starts_with("- name:") {
                    if let Some(s) = current.take() {
                        servers.push(s);
                    }
                    current = Some(DeployServer {
                        name: trimmed.trim_start_matches("- name:").trim().to_string(),
                        host: String::new(),
                        port: 8000,
                        gpu: String::new(),
                        source: "anime".to_string(),
                        cost_per_hour: None,
                    });
                } else if let Some(ref mut s) = current {
                    if trimmed.starts_with("host:") {
                        s.host = trimmed.trim_start_matches("host:").trim().to_string();
                    } else if trimmed.starts_with("port:") {
                        s.port = trimmed.trim_start_matches("port:").trim().parse().unwrap_or(8000);
                    } else if trimmed.starts_with("gpu:") {
                        s.gpu = trimmed.trim_start_matches("gpu:").trim().to_string();
                    } else if trimmed.starts_with("cost_per_hour:") {
                        s.cost_per_hour = trimmed.trim_start_matches("cost_per_hour:").trim().parse().ok();
                    }
                }
            }
            if let Some(s) = current.take() {
                servers.push(s);
            }
        }
    }

    // Source 2: conduct deployment manifest (~/.conduct/deployments/active.json)
    let manifest_path = home_dir().join(".conduct/deployments/active.json");
    if manifest_path.exists() {
        if let Ok(contents) = std::fs::read_to_string(&manifest_path) {
            if let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&contents) {
                let host = manifest["host"].as_str().unwrap_or("").to_string();
                let port = manifest["port"].as_u64().unwrap_or(8000) as u16;
                // Don't add duplicate if anime already has this host
                if !host.is_empty() && !servers.iter().any(|s| s.host == host) {
                    servers.push(DeployServer {
                        name: format!("conduct-{}", host),
                        host,
                        port,
                        gpu: "GH200".to_string(),
                        source: "conduct".to_string(),
                        cost_per_hour: None,
                    });
                }
            }
        }
    }

    Ok(servers)
}

#[tauri::command]
pub async fn deploy_lambda_instances(api_key: String) -> Result<Vec<LambdaInstance>, String> {
    let client = reqwest::Client::new();
    let resp = client
        .get("https://cloud.lambdalabs.com/api/v1/instances")
        .bearer_auth(&api_key)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("Lambda API request failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        if status == 401 || status == 403 {
            return Err("Invalid API key".to_string());
        }
        return Err(format!("Lambda API {}: {}", status, text));
    }

    #[derive(Deserialize)]
    struct ApiResponse {
        data: Vec<LambdaInstance>,
    }

    let body: ApiResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse Lambda response: {}", e))?;

    Ok(body.data)
}

// ── Fleet Sync ──────────────────────────────────────────────────────

/// Sync fleet: remove servers from anime config whose IPs don't match
/// any active Lambda instance.  Returns list of removed hosts.
#[tauri::command]
pub async fn deploy_sync_fleet() -> Result<Vec<String>, String> {
    // 1. Read Lambda API key
    let api_key = deploy_get_lambda_key()?
        .ok_or_else(|| "No Lambda API key configured".to_string())?;

    // 2. Fetch live instances
    let instances = deploy_lambda_instances(api_key).await?;
    let live_ips: std::collections::HashSet<String> = instances
        .iter()
        .filter_map(|i| i.ip.clone())
        .collect();

    // 3. Read current anime config servers
    let current_servers = deploy_list_servers()?;
    let mut removed = Vec::new();

    for server in &current_servers {
        if server.source == "anime" && !live_ips.contains(&server.host) {
            let _ = deploy_remove_server(server.host.clone());
            removed.push(server.host.clone());
        }
    }

    // 4. Also clean conduct manifest if its host is dead
    let manifest_path = home_dir().join(".conduct/deployments/active.json");
    if manifest_path.exists() {
        if let Ok(contents) = std::fs::read_to_string(&manifest_path) {
            if let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&contents) {
                if let Some(host) = manifest["host"].as_str() {
                    if !live_ips.contains(host) {
                        let _ = std::fs::remove_file(&manifest_path);
                        if !removed.contains(&host.to_string()) {
                            removed.push(host.to_string());
                        }
                    }
                }
            }
        }
    }

    Ok(removed)
}

// ── Fleet Management ─────────────────────────────────────────────────

/// Add a server to the anime config file. Skips if host already exists.
#[tauri::command]
pub fn deploy_add_server(name: String, host: String, _gpu: String) -> Result<(), String> {
    let anime_path = home_dir().join(".config/anime/config.yaml");

    if !anime_path.exists() {
        let dir = anime_path.parent().unwrap();
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Failed to create config dir: {}", e))?;
        let contents = format!(
            "servers:\n    - name: {}\n      host: {}\n      user: ubuntu\n      ssh_key: \"\"\n      cost_per_hour: 0\n",
            name, host
        );
        std::fs::write(&anime_path, contents)
            .map_err(|e| format!("Failed to write anime config: {}", e))?;
        return Ok(());
    }

    let contents = std::fs::read_to_string(&anime_path)
        .map_err(|e| format!("Failed to read anime config: {}", e))?;

    // Check if host already exists
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("host:") {
            let existing = trimmed.trim_start_matches("host:").trim();
            if existing == host {
                return Ok(()); // already exists
            }
        }
    }

    // Insert new entry at end of servers block
    let mut output_lines: Vec<String> = Vec::new();
    let mut in_servers = false;
    let mut inserted = false;

    for line in contents.lines() {
        let trimmed = line.trim();

        if trimmed == "servers:" {
            in_servers = true;
            output_lines.push(line.to_string());
            continue;
        }

        // End of servers block — insert before the next top-level key
        if in_servers && !inserted
            && !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty()
        {
            output_lines.push(format!("    - name: {}", name));
            output_lines.push(format!("      host: {}", host));
            output_lines.push("      user: ubuntu".to_string());
            output_lines.push("      ssh_key: \"\"".to_string());
            output_lines.push("      cost_per_hour: 0".to_string());
            inserted = true;
            in_servers = false;
        }

        output_lines.push(line.to_string());
    }

    // If servers block was at end of file
    if in_servers && !inserted {
        output_lines.push(format!("    - name: {}", name));
        output_lines.push(format!("      host: {}", host));
        output_lines.push("      user: ubuntu".to_string());
        output_lines.push("      ssh_key: \"\"".to_string());
        output_lines.push("      cost_per_hour: 0".to_string());
    }

    let new_contents = output_lines.join("\n") + "\n";
    std::fs::write(&anime_path, new_contents)
        .map_err(|e| format!("Failed to write anime config: {}", e))?;
    Ok(())
}

/// Remove a server from the anime config and/or conduct manifest by host.
#[tauri::command]
pub fn deploy_remove_server(host: String) -> Result<String, String> {
    let mut removed_from = Vec::new();

    // Source 1: anime config — rebuild YAML without the matching server entry
    let anime_path = home_dir().join(".config/anime/config.yaml");
    if anime_path.exists() {
        if let Ok(contents) = std::fs::read_to_string(&anime_path) {
            let mut output_lines: Vec<String> = Vec::new();
            let mut in_servers = false;
            let mut skipping = false;
            let mut found = false;

            for line in contents.lines() {
                let trimmed = line.trim();

                if trimmed == "servers:" {
                    in_servers = true;
                    output_lines.push(line.to_string());
                    continue;
                }

                if in_servers {
                    // Detect end of servers block
                    if !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty() {
                        in_servers = false;
                        skipping = false;
                    }
                }

                if in_servers && trimmed.starts_with("- name:") {
                    // Start of a new server entry — stop skipping previous
                    skipping = false;
                }

                if in_servers && trimmed.starts_with("host:") && !skipping {
                    let entry_host = trimmed.trim_start_matches("host:").trim();
                    if entry_host == host {
                        // Remove this entire entry: walk back to remove the "- name:" line
                        while let Some(last) = output_lines.last() {
                            if last.trim().starts_with("- name:") {
                                output_lines.pop();
                                break;
                            }
                            if in_servers && !last.trim().is_empty() {
                                output_lines.pop();
                            } else {
                                break;
                            }
                        }
                        skipping = true;
                        found = true;
                        continue; // skip this host: line
                    }
                }

                if skipping {
                    // Skip continuation lines of the removed entry
                    if trimmed.starts_with("- name:") {
                        // Start of next entry — stop skipping
                        skipping = false;
                    } else if trimmed.is_empty() || (!trimmed.starts_with('-') && in_servers) {
                        // Continuation field of the removed entry
                        continue;
                    }
                }

                if !skipping {
                    output_lines.push(line.to_string());
                }
            }

            if found {
                let new_contents = output_lines.join("\n") + "\n";
                std::fs::write(&anime_path, new_contents)
                    .map_err(|e| format!("Failed to write anime config: {}", e))?;
                removed_from.push("anime");
            }
        }
    }

    // Source 2: conduct manifest — delete the file if host matches
    let manifest_path = home_dir().join(".conduct/deployments/active.json");
    if manifest_path.exists() {
        if let Ok(contents) = std::fs::read_to_string(&manifest_path) {
            if let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&contents) {
                if manifest["host"].as_str() == Some(&host) {
                    std::fs::remove_file(&manifest_path)
                        .map_err(|e| format!("Failed to remove conduct manifest: {}", e))?;
                    removed_from.push("conduct");
                }
            }
        }
    }

    if removed_from.is_empty() {
        Ok(format!("Server {} not found in any config", host))
    } else {
        Ok(format!("Removed {} from: {}", host, removed_from.join(", ")))
    }
}

/// Remove all servers from the anime config except those with specific hosts.
#[tauri::command]
pub fn deploy_clear_fleet(keep_hosts: Vec<String>) -> Result<String, String> {
    let anime_path = home_dir().join(".config/anime/config.yaml");
    if !anime_path.exists() {
        return Ok("No anime config found".to_string());
    }

    let contents = std::fs::read_to_string(&anime_path)
        .map_err(|e| format!("Failed to read anime config: {}", e))?;

    // Parse servers to find which ones to remove
    let mut hosts_to_remove = Vec::new();
    let mut current_host: Option<String> = None;
    let mut in_servers = false;

    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed == "servers:" {
            in_servers = true;
            continue;
        }
        if in_servers && !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty() {
            break;
        }
        if in_servers && trimmed.starts_with("- name:") {
            // Push previous if not kept
            if let Some(h) = current_host.take() {
                if !keep_hosts.contains(&h) {
                    hosts_to_remove.push(h);
                }
            }
        }
        if in_servers && trimmed.starts_with("host:") {
            current_host = Some(trimmed.trim_start_matches("host:").trim().to_string());
        }
    }
    if let Some(h) = current_host.take() {
        if !keep_hosts.contains(&h) {
            hosts_to_remove.push(h);
        }
    }

    // Remove each one
    let count = hosts_to_remove.len();
    for host in &hosts_to_remove {
        let _ = deploy_remove_server(host.clone());
    }

    Ok(format!("Removed {} servers, kept {}", count, keep_hosts.len()))
}

/// Read the Lambda API key from the anime config file.
#[tauri::command]
pub fn deploy_get_lambda_key() -> Result<Option<String>, String> {
    let anime_path = home_dir().join(".config/anime/config.yaml");
    if !anime_path.exists() {
        return Ok(None);
    }
    let contents = std::fs::read_to_string(&anime_path)
        .map_err(|e| format!("Failed to read anime config: {}", e))?;

    // Look for api_keys.lambda_labs in the YAML
    let mut in_api_keys = false;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed == "api_keys:" {
            in_api_keys = true;
            continue;
        }
        if in_api_keys {
            if !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty() {
                break;
            }
            if trimmed.starts_with("lambda_labs:") {
                let key = trimmed.trim_start_matches("lambda_labs:").trim().to_string();
                if key.is_empty() {
                    return Ok(None);
                }
                return Ok(Some(key));
            }
        }
    }
    Ok(None)
}

/// Save the Lambda API key to the anime config file.
#[tauri::command]
pub fn deploy_set_lambda_key(key: String) -> Result<(), String> {
    let anime_path = home_dir().join(".config/anime/config.yaml");

    if !anime_path.exists() {
        // Create minimal config
        let dir = anime_path.parent().unwrap();
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Failed to create config dir: {}", e))?;
        let contents = format!("api_keys:\n    lambda_labs: {}\n", key);
        std::fs::write(&anime_path, contents)
            .map_err(|e| format!("Failed to write anime config: {}", e))?;
        return Ok(());
    }

    let contents = std::fs::read_to_string(&anime_path)
        .map_err(|e| format!("Failed to read anime config: {}", e))?;

    let mut output_lines: Vec<String> = Vec::new();
    let mut found_api_keys = false;
    let mut replaced = false;

    for line in contents.lines() {
        let trimmed = line.trim();

        if trimmed == "api_keys:" {
            found_api_keys = true;
            output_lines.push(line.to_string());
            continue;
        }

        if found_api_keys && trimmed.starts_with("lambda_labs:") {
            output_lines.push(format!("    lambda_labs: {}", key));
            replaced = true;
            found_api_keys = false;
            continue;
        }

        // End of api_keys block
        if found_api_keys && !line.starts_with(' ') && !line.starts_with('\t') && !trimmed.is_empty() {
            if !replaced {
                output_lines.push(format!("    lambda_labs: {}", key));
                replaced = true;
            }
            found_api_keys = false;
        }

        output_lines.push(line.to_string());
    }

    // If api_keys block exists but we haven't replaced yet (reached EOF while in block)
    if found_api_keys && !replaced {
        output_lines.push(format!("    lambda_labs: {}", key));
        replaced = true;
    }

    // If there was no api_keys section at all
    if !replaced {
        output_lines.push("api_keys:".to_string());
        output_lines.push(format!("    lambda_labs: {}", key));
    }

    let new_contents = output_lines.join("\n") + "\n";
    std::fs::write(&anime_path, new_contents)
        .map_err(|e| format!("Failed to write anime config: {}", e))?;
    Ok(())
}

// ── GPU Control Panel ────────────────────────────────────────────────

/// v3 manifest with dual-model support. Falls back from v2 single-model format.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuManifest {
    pub version: String,
    pub backend: String,
    pub fork: String,
    pub host: String,
    pub precision: String,
    pub dual_model: bool,
    pub models: std::collections::HashMap<String, GpuModelConfig>,
    pub memory_budget: Option<GpuMemoryBudget>,
    pub signals: GpuSignalsConfig,
    pub capabilities: GpuCapabilities,
    pub last_deploy: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuModelConfig {
    pub name: String,
    pub id: String,
    pub gguf: String,
    pub port: u16,
    pub context_length: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuMemoryBudget {
    pub hbm3_total_gb: u64,
    pub estimated_usage_gb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuSignalsConfig {
    pub enabled: bool,
    pub types: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuCapabilities {
    pub adapters: bool,
    pub training: bool,
    pub lora_hot_load: Option<bool>,
    pub steering: Option<bool>,
    pub sessions: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuHardwareStats {
    pub gpu_name: String,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub temperature_c: u64,
    pub utilization_pct: u64,
    pub hostname: String,
    pub arch: String,
    pub uptime: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuModelStatus {
    pub port: u16,
    pub online: bool,
    pub latency_ms: Option<u64>,
    pub adapter_loaded: Option<String>,
}

/// Read the v3 deployment manifest (falls back from v2 single-model format).
#[tauri::command]
pub fn gpu_read_manifest() -> Result<Option<GpuManifest>, String> {
    let manifest_path = home_dir().join(".conduct/deployments/active.json");
    if !manifest_path.exists() {
        return Ok(None);
    }

    let contents = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed to read manifest: {}", e))?;
    let raw: serde_json::Value = serde_json::from_str(&contents)
        .map_err(|e| format!("Invalid manifest JSON: {}", e))?;

    // Get file mtime as last_deploy timestamp
    let last_deploy = std::fs::metadata(&manifest_path)
        .ok()
        .and_then(|m| m.modified().ok())
        .map(|t| {
            let duration = t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
            chrono::DateTime::from_timestamp(duration.as_secs() as i64, 0)
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
                .unwrap_or_default()
        });

    let version = raw["version"].as_str().unwrap_or("2").to_string();
    let host = raw["host"].as_str().unwrap_or("").to_string();
    let backend = raw["backend"].as_str().unwrap_or("gemma.cpp").to_string();
    let fork = raw["fork"].as_str().unwrap_or("").to_string();
    let precision = raw["precision"].as_str().unwrap_or("Q4_K_M").to_string();

    // Parse signals
    let signals = GpuSignalsConfig {
        enabled: raw["signals"]["enabled"].as_bool().unwrap_or(false),
        types: raw["signals"]["types"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default(),
    };

    // Parse capabilities
    let capabilities = GpuCapabilities {
        adapters: raw["capabilities"]["adapters"].as_bool().unwrap_or(false),
        training: raw["capabilities"]["training"].as_bool().unwrap_or(false),
        lora_hot_load: raw["capabilities"]["lora_hot_load"].as_bool(),
        steering: raw["capabilities"]["steering"].as_bool(),
        sessions: raw["capabilities"]["sessions"].as_bool(),
    };

    // Parse models — v3 has "models" object, v2 has single top-level model
    let (dual_model, models) = if let Some(models_obj) = raw["models"].as_object() {
        let dual = raw["dual_model"].as_bool().unwrap_or(models_obj.len() > 1);
        let mut map = std::collections::HashMap::new();
        for (key, val) in models_obj {
            map.insert(key.clone(), GpuModelConfig {
                name: val["name"].as_str().unwrap_or("").to_string(),
                id: val["id"].as_str().unwrap_or("").to_string(),
                gguf: val["gguf"].as_str().unwrap_or("").to_string(),
                port: val["port"].as_u64().unwrap_or(8000) as u16,
                context_length: val["context_length"].as_u64().unwrap_or(0),
            });
        }
        (dual, map)
    } else {
        // v2 fallback: synthesize single-model entry
        let mut map = std::collections::HashMap::new();
        let model_name = raw["model"].as_str().unwrap_or("Unknown").to_string();
        let model_id = raw["model_id"].as_str().unwrap_or("unknown").to_string();
        let gguf = raw["gguf_file"].as_str().unwrap_or("").to_string();
        let port = raw["port"].as_u64().unwrap_or(8000) as u16;
        let ctx = raw["context_length"].as_u64().unwrap_or(0);
        map.insert("primary".to_string(), GpuModelConfig {
            name: model_name,
            id: model_id,
            gguf,
            port,
            context_length: ctx,
        });
        (false, map)
    };

    // Parse memory budget (v3 only)
    let memory_budget = raw["memory_budget"].as_object().map(|mb| GpuMemoryBudget {
        hbm3_total_gb: mb.get("hbm3_total_gb").and_then(|v| v.as_u64()).unwrap_or(96),
        estimated_usage_gb: mb.get("estimated_usage_gb").and_then(|v| v.as_u64()).unwrap_or(0),
    });

    Ok(Some(GpuManifest {
        version,
        backend,
        fork,
        host,
        precision,
        dual_model,
        models,
        memory_budget,
        signals,
        capabilities,
        last_deploy,
    }))
}

/// SSH to the GPU host and query nvidia-smi for hardware stats.
#[tauri::command]
pub async fn gpu_query_hardware(host: String) -> Result<GpuHardwareStats, String> {
    let ssh_key = std::env::var("GH200_SSH_KEY")
        .unwrap_or_else(|_| {
            home_dir().join(".ssh/Gemma.pem").to_string_lossy().to_string()
        });

    // Run nvidia-smi + hostname + uname + uptime in a single SSH session
    let cmd = "nvidia-smi --query-gpu=name,memory.used,memory.total,temperature.gpu,utilization.gpu --format=csv,noheader,nounits 2>/dev/null; echo '---'; hostname; uname -m; ps -p $(pgrep -o gemma-server 2>/dev/null || echo 1) -o etime= 2>/dev/null || echo 'N/A'";

    let output = tokio::process::Command::new("ssh")
        .args([
            "-i", &ssh_key,
            "-o", "StrictHostKeyChecking=no",
            "-o", "ConnectTimeout=10",
            &format!("ubuntu@{}", host),
            cmd,
        ])
        .output()
        .await
        .map_err(|e| format!("SSH failed: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("SSH error: {}", stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = stdout.split("---").collect();
    if parts.len() < 2 {
        return Err("Unexpected nvidia-smi output format".to_string());
    }

    // Parse nvidia-smi CSV: name, memory.used, memory.total, temperature, utilization
    let gpu_line = parts[0].trim();
    let gpu_fields: Vec<&str> = gpu_line.split(", ").collect();
    if gpu_fields.len() < 5 {
        return Err(format!("Unexpected GPU fields: {}", gpu_line));
    }

    // Parse the metadata section after '---'
    let meta_lines: Vec<&str> = parts[1].trim().lines().collect();

    Ok(GpuHardwareStats {
        gpu_name: gpu_fields[0].trim().to_string(),
        memory_used_mb: gpu_fields[1].trim().parse().unwrap_or(0),
        memory_total_mb: gpu_fields[2].trim().parse().unwrap_or(0),
        temperature_c: gpu_fields[3].trim().parse().unwrap_or(0),
        utilization_pct: gpu_fields[4].trim().parse().unwrap_or(0),
        hostname: meta_lines.first().unwrap_or(&"").trim().to_string(),
        arch: meta_lines.get(1).unwrap_or(&"").trim().to_string(),
        uptime: meta_lines.get(2).unwrap_or(&"N/A").trim().to_string(),
    })
}

/// HTTP health probe for model servers on given ports.
#[tauri::command]
pub async fn gpu_probe_models(host: String, ports: Vec<u16>) -> Result<Vec<GpuModelStatus>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|e| format!("HTTP client error: {}", e))?;

    let mut futures = Vec::new();
    for &port in &ports {
        let client = client.clone();
        let host = host.clone();
        futures.push(tokio::spawn(async move {
            let health_url = format!("http://{}:{}/health", host, port);
            let adapter_url = format!("http://{}:{}/v1/adapters/current", host, port);

            let start = std::time::Instant::now();
            let health_ok = client.get(&health_url).send().await
                .map(|r| r.status().is_success())
                .unwrap_or(false);
            let latency = start.elapsed().as_millis() as u64;

            let adapter_loaded = if health_ok {
                match client.get(&adapter_url).send().await {
                    Ok(resp) => {
                        resp.json::<serde_json::Value>().await.ok().and_then(|v| {
                            v["adapters"].as_array().and_then(|arr| {
                                if arr.is_empty() { None }
                                else { arr[0]["path"].as_str().map(|s| s.to_string()) }
                            })
                        })
                    }
                    Err(_) => None,
                }
            } else {
                None
            };

            GpuModelStatus {
                port,
                online: health_ok,
                latency_ms: if health_ok { Some(latency) } else { None },
                adapter_loaded,
            }
        }));
    }

    let mut results = Vec::new();
    for future in futures {
        match future.await {
            Ok(status) => results.push(status),
            Err(e) => return Err(format!("Probe task failed: {}", e)),
        }
    }

    Ok(results)
}

// ── Resource Monitoring ──────────────────────────────────────────────

use crate::commands::AppState;
use crate::commands::competition::CompetitionState;
use crate::commands::kv_cache::KVCacheState;
use crate::inference_engine::InferenceEngineState;
use crate::training_loop::TrainingLoopState;

// Legacy compat
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtStateSize {
    pub turns_count: usize,
    pub messages_count: usize,
    pub turns_memory_kb: usize,
    pub messages_memory_kb: usize,
}

#[tauri::command]
pub fn resource_tt_state_size(state: State<TorchTunerState>) -> Result<TtStateSize, String> {
    let session = state.session.lock().map_err(|e| e.to_string())?;
    let turns_count = session.turns.len();
    let messages_count = session.messages.len();
    let turns_memory_kb = turns_count * 12;
    let messages_memory_kb: usize = session.messages.iter()
        .map(|m| m.content.len() / 1024 + 1).sum();
    Ok(TtStateSize { turns_count, messages_count, turns_memory_kb, messages_memory_kb })
}

// ── Process & GPU types ──────────────────────────────────────────────

/// Per-process detail for the frontend process table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub rss_bytes: u64,
    pub cpu_pct: f64,
    pub category: String, // rust, webkit-content, webkit-gpu, webkit-network, child
}

/// GPU stats from IOAccelerator (Apple Silicon).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuStats {
    pub in_use_bytes: u64,
    pub alloc_bytes: u64,
    pub utilization_pct: u32,
    pub renderer_pct: u32,
    pub tiler_pct: u32,
}

// ── Comprehensive resource snapshot ──────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSnapshot {
    pub pid: u32,

    // Torch Tuner
    pub tt_turns: usize,
    pub tt_messages: usize,
    pub tt_message_bytes: usize,
    pub tt_turn_prompt_bytes: usize,
    pub tt_turn_response_bytes: usize,
    pub tt_layer_stats_count: usize,
    pub tt_server_url: String,
    pub tt_connected: bool,
    pub tt_total_bytes: usize,

    // Training Loop
    pub tl_candidates: usize,
    pub tl_turns_processed: u64,
    pub tl_batches_trained: u64,
    pub tl_total_bytes: usize,

    // KV Cache
    pub kv_hot_minds: usize,
    pub kv_warm_minds: usize,
    pub kv_used_bytes: usize,
    pub kv_budget_bytes: usize,
    pub kv_router_bytes: usize,
    pub kv_total_bytes: usize,

    // Signal Tracker
    pub st_discourses: usize,
    pub st_total_bytes: usize,

    // Competition
    pub comp_predictors: usize,
    pub comp_outcomes: usize,
    pub comp_total_bytes: usize,

    // Inference Engine
    pub ie_model_loaded: bool,

    // Process tree — full app (elapsed-time matched)
    pub rust_rss_bytes: u64,
    pub rust_cpu_pct: f64,
    pub rust_threads: usize,
    pub rust_fds: usize,
    pub webkit_rss_bytes: u64,
    pub webkit_cpu_pct: f64,
    pub total_rss_bytes: u64,
    pub total_cpu_pct: f64,
    pub process_count: usize,
    pub processes: Vec<ProcessInfo>,

    // GPU (Apple Silicon / IOAccelerator)
    pub gpu: GpuStats,

    // Grand totals
    pub managed_data_bytes: usize,
}

#[tauri::command]
pub fn resource_snapshot(
    tt: State<TorchTunerState>,
    tl: State<TrainingLoopState>,
    kv: State<KVCacheState>,
    app: State<AppState>,
    comp: State<CompetitionState>,
    ie: State<InferenceEngineState>,
) -> Result<ResourceSnapshot, String> {
    let pid = std::process::id();

    // ── Process tree (elapsed-time matched WebKit detection) ──
    let app_procs = get_app_processes(pid);
    let mut rust_rss: u64 = 0;
    let mut rust_cpu: f64 = 0.0;
    let mut webkit_rss: u64 = 0;
    let mut webkit_cpu: f64 = 0.0;
    let mut total_rss: u64 = 0;
    let mut total_cpu: f64 = 0.0;
    for p in &app_procs {
        total_rss += p.rss_bytes;
        total_cpu += p.cpu_pct;
        match p.category.as_str() {
            "rust" => { rust_rss = p.rss_bytes; rust_cpu = p.cpu_pct; }
            c if c.starts_with("webkit") => { webkit_rss += p.rss_bytes; webkit_cpu += p.cpu_pct; }
            _ => {}
        }
    }
    let rust_threads = get_process_threads(pid);
    let rust_fds = get_process_fds(pid);
    let gpu = get_gpu_stats();

    // ── Torch Tuner ──
    let layer_stat_size = std::mem::size_of::<crate::torch_tuner::TtLayerStat>();
    let turn_struct_size = std::mem::size_of::<crate::torch_tuner::TtTurnData>();
    let msg_struct_size = std::mem::size_of::<crate::torch_tuner::ChatMessage>();

    let (tt_turns, tt_messages, tt_message_bytes, tt_turn_prompt_bytes,
         tt_turn_response_bytes, tt_layer_stats_count, tt_server_url, tt_connected, tt_total_bytes) = {
        let s = tt.session.lock().map_err(|e| e.to_string())?;
        let msg_bytes: usize = s.messages.iter().map(|m| m.content.len()).sum();
        let prompt_bytes: usize = s.turns.iter().map(|t| t.prompt.len()).sum();
        let resp_bytes: usize = s.turns.iter().map(|t| t.response.len()).sum();
        let layer_count: usize = s.turns.iter().map(|t| t.layer_stats.len()).sum();
        // Memory estimate: struct overhead + string content + layer stats (+ 64 bytes HashMap entry overhead each)
        let total = s.turns.capacity() * turn_struct_size
            + s.messages.capacity() * msg_struct_size
            + msg_bytes + prompt_bytes + resp_bytes
            + layer_count * (layer_stat_size + 64)
            + std::mem::size_of_val(&*s); // session struct itself
        (s.turns.len(), s.messages.len(), msg_bytes, prompt_bytes,
         resp_bytes, layer_count, s.server_url.clone(), s.connected, total)
    };

    // ── Training Loop ──
    let (tl_candidates, tl_turns_processed, tl_batches_trained, tl_total_bytes) = {
        let l = tl.loop_.lock().map_err(|e| e.to_string())?;
        let stats = l.stats();
        let est = stats.candidates_collected as usize * 5000 + std::mem::size_of_val(&*l);
        (stats.candidates_collected as usize, stats.turns_processed, stats.batches_trained, est)
    };

    // ── KV Cache ──
    let (kv_hot_minds, kv_warm_minds, kv_used_bytes, kv_budget_bytes) = {
        let m = kv.manager.lock().map_err(|e| e.to_string())?;
        let stats = m.get_stats();
        (stats.hot_minds, stats.warm_minds, stats.used_bytes, stats.budget_bytes)
    };
    let kv_router_bytes = {
        let r = kv.router.lock().map_err(|e| e.to_string())?;
        r.byte_size()
    };
    let kv_total_bytes = kv_used_bytes + kv_router_bytes;

    // ── Signal Tracker ──
    let (st_discourses, st_total_bytes) = {
        let t = app.signal_tracker.lock().map_err(|e| e.to_string())?;
        let d = t.discourse_count();
        (d, d * 500 + std::mem::size_of_val(&*t))
    };

    // ── Competition ──
    let (comp_predictors, comp_outcomes, comp_total_bytes) = {
        let c = comp.competition.lock().map_err(|e| e.to_string())?;
        let p = c.predictor_count();
        let o = c.outcome_count();
        (p, o, p * 500 + o * 200 + std::mem::size_of_val(&*c))
    };

    // ── Inference Engine ──
    let ie_model_loaded = {
        let e = ie.engine.lock().map_err(|e| e.to_string())?;
        e.is_loaded()
    };

    // ── Grand total of managed data ──
    let managed_data_bytes = tt_total_bytes + tl_total_bytes + kv_total_bytes
        + st_total_bytes + comp_total_bytes;

    Ok(ResourceSnapshot {
        pid,
        tt_turns, tt_messages, tt_message_bytes, tt_turn_prompt_bytes,
        tt_turn_response_bytes, tt_layer_stats_count, tt_server_url, tt_connected, tt_total_bytes,
        tl_candidates, tl_turns_processed, tl_batches_trained, tl_total_bytes,
        kv_hot_minds, kv_warm_minds, kv_used_bytes, kv_budget_bytes, kv_router_bytes, kv_total_bytes,
        st_discourses, st_total_bytes,
        comp_predictors, comp_outcomes, comp_total_bytes,
        ie_model_loaded,
        rust_rss_bytes: rust_rss, rust_cpu_pct: rust_cpu,
        rust_threads, rust_fds,
        webkit_rss_bytes: webkit_rss, webkit_cpu_pct: webkit_cpu,
        total_rss_bytes: total_rss, total_cpu_pct: total_cpu,
        process_count: app_procs.len(), processes: app_procs,
        gpu,
        managed_data_bytes,
    })
}

// ── Process detection (elapsed-time matching) ────────────────────────

/// Parse macOS `etime` format to seconds.
/// Formats: `MM:SS`, `HH:MM:SS`, `DD-HH:MM:SS`
fn parse_etime(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Some(dash_pos) = s.find('-') {
        let days: u64 = s[..dash_pos].parse().ok()?;
        let rest = &s[dash_pos + 1..];
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() != 3 { return None; }
        let h: u64 = parts[0].parse().ok()?;
        let m: u64 = parts[1].parse().ok()?;
        let sec: u64 = parts[2].parse().ok()?;
        Some(days * 86400 + h * 3600 + m * 60 + sec)
    } else {
        let parts: Vec<&str> = s.split(':').collect();
        match parts.len() {
            2 => {
                let m: u64 = parts[0].parse().ok()?;
                let sec: u64 = parts[1].parse().ok()?;
                Some(m * 60 + sec)
            }
            3 => {
                let h: u64 = parts[0].parse().ok()?;
                let m: u64 = parts[1].parse().ok()?;
                let sec: u64 = parts[2].parse().ok()?;
                Some(h * 3600 + m * 60 + sec)
            }
            _ => None,
        }
    }
}

/// Categorize a WebKit process by its binary name.
fn webkit_category(comm: &str) -> &'static str {
    if comm.contains("WebKit.GPU") { "webkit-gpu" }
    else if comm.contains("WebKit.Networking") { "webkit-network" }
    else if comm.contains("WebKit.WebContent") { "webkit-content" }
    else { "webkit-other" }
}

/// Short display name from full path.
fn short_name(comm: &str) -> String {
    if let Some(last) = comm.rsplit('/').next() {
        if last.starts_with("com.apple.WebKit.") {
            return last.trim_start_matches("com.apple.WebKit.").to_string();
        }
        last.to_string()
    } else {
        comm.to_string()
    }
}

/// Find all processes belonging to our Tauri app.
///
/// Strategy: macOS reparents WebKit XPC services to launchd (PID 1),
/// so parent-chain walking doesn't work. Instead, match WebKit processes
/// whose elapsed time is within 120 seconds of our Rust process.
/// Also includes direct children (ppid == rust_pid).
fn get_app_processes(rust_pid: u32) -> Vec<ProcessInfo> {
    let output = match Command::new("ps")
        .args(["-eo", "pid,ppid,rss,pcpu,etime,comm"])
        .output()
    {
        Ok(o) => o,
        Err(_) => return vec![],
    };
    let text = String::from_utf8_lossy(&output.stdout);

    // First pass: find our Rust process and its etime
    let mut rust_etime: Option<u64> = None;
    for line in text.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 { continue; }
        if let Ok(pid) = parts[0].parse::<u32>() {
            if pid == rust_pid {
                rust_etime = parse_etime(parts[4]);
                break;
            }
        }
    }

    let rust_etime = match rust_etime {
        Some(e) => e,
        None => return vec![],
    };

    // Second pass: collect our process + matched WebKit + direct children
    let mut procs = Vec::new();

    for line in text.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 { continue; }
        let pid: u32 = match parts[0].parse() { Ok(p) => p, Err(_) => continue };
        let ppid: u32 = match parts[1].parse() { Ok(p) => p, Err(_) => continue };
        let rss_kb: u64 = match parts[2].parse() { Ok(r) => r, Err(_) => continue };
        let cpu_pct: f64 = match parts[3].parse() { Ok(c) => c, Err(_) => continue };
        let etime_str = parts[4];
        let comm = parts[5..].join(" ");

        let is_us = pid == rust_pid;
        let is_child = ppid == rust_pid;
        let is_webkit = comm.contains("WebKit");

        if is_us {
            procs.push(ProcessInfo {
                pid, name: short_name(&comm),
                rss_bytes: rss_kb * 1024, cpu_pct,
                category: "rust".to_string(),
            });
        } else if is_webkit {
            // Match WebKit by elapsed time proximity (within 120 seconds of Rust process)
            if let Some(wk_etime) = parse_etime(etime_str) {
                let delta = if rust_etime > wk_etime { rust_etime - wk_etime } else { wk_etime - rust_etime };
                if delta < 120 {
                    procs.push(ProcessInfo {
                        pid, name: short_name(&comm),
                        rss_bytes: rss_kb * 1024, cpu_pct,
                        category: webkit_category(&comm).to_string(),
                    });
                }
            }
        } else if is_child {
            procs.push(ProcessInfo {
                pid, name: short_name(&comm),
                rss_bytes: rss_kb * 1024, cpu_pct,
                category: "child".to_string(),
            });
        }
    }

    procs
}

/// Get thread count for a process (macOS `ps -M`).
fn get_process_threads(pid: u32) -> usize {
    let output = match Command::new("ps")
        .args(["-M", "-p", &pid.to_string()])
        .output()
    {
        Ok(o) => o,
        Err(_) => return 0,
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let lines = text.lines().count();
    if lines > 1 { lines - 1 } else { 0 }
}

/// Get open file descriptor count for a process.
fn get_process_fds(pid: u32) -> usize {
    let output = match Command::new("lsof")
        .args(["-p", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .output()
    {
        Ok(o) => o,
        Err(_) => return 0,
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let lines = text.lines().count();
    if lines > 1 { lines - 1 } else { 0 }
}

/// Get GPU stats from IOAccelerator (Apple Silicon).
fn get_gpu_stats() -> GpuStats {
    let output = match Command::new("ioreg")
        .args(["-r", "-c", "IOAccelerator", "-d", "1"])
        .output()
    {
        Ok(o) => o,
        Err(_) => return GpuStats::default(),
    };
    let text = String::from_utf8_lossy(&output.stdout);

    let mut stats = GpuStats::default();

    for line in text.lines() {
        let trimmed = line.trim();
        // "In use system memory"=2167193600
        if trimmed.contains("\"In use system memory\"=") && !trimmed.contains("driver") {
            if let Some(val) = extract_ioreg_u64(trimmed, "\"In use system memory\"=") {
                stats.in_use_bytes = val;
            }
        }
        // "Alloc system memory"=63079563264
        if trimmed.contains("\"Alloc system memory\"=") {
            if let Some(val) = extract_ioreg_u64(trimmed, "\"Alloc system memory\"=") {
                stats.alloc_bytes = val;
            }
        }
        // "Device Utilization %"=11
        if trimmed.contains("\"Device Utilization %\"=") {
            if let Some(val) = extract_ioreg_u32(trimmed, "\"Device Utilization %\"=") {
                stats.utilization_pct = val;
            }
        }
        // "Renderer Utilization %"=10
        if trimmed.contains("\"Renderer Utilization %\"=") {
            if let Some(val) = extract_ioreg_u32(trimmed, "\"Renderer Utilization %\"=") {
                stats.renderer_pct = val;
            }
        }
        // "Tiler Utilization %"=8
        if trimmed.contains("\"Tiler Utilization %\"=") {
            if let Some(val) = extract_ioreg_u32(trimmed, "\"Tiler Utilization %\"=") {
                stats.tiler_pct = val;
            }
        }
    }
    stats
}

fn extract_ioreg_u64(line: &str, key: &str) -> Option<u64> {
    let pos = line.find(key)?;
    let rest = &line[pos + key.len()..];
    // Take digits until non-digit
    let num_str: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    num_str.parse().ok()
}

fn extract_ioreg_u32(line: &str, key: &str) -> Option<u32> {
    extract_ioreg_u64(line, key).map(|v| v as u32)
}
