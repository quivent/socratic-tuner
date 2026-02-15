//! Tauri commands for KV cache memory management
//!
//! Exposes the tiered KV cache system to the frontend for:
//! - Loading/evicting minds
//! - Saving KV cache snapshots
//! - Monitoring memory usage
//! - Managing the router cache

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

use crate::kv_cache::{
    MemoryManager, MemoryStats, MindPoolInfo, RouterCache,
    DEFAULT_BUDGET_BYTES, DEFAULT_MAX_HOT_MINDS,
};

/// State for KV cache management
pub struct KVCacheState {
    pub manager: Mutex<MemoryManager>,
    pub router: Mutex<RouterCache>,
}

impl KVCacheState {
    pub fn new(data_dir: &str) -> Self {
        Self::with_config(data_dir, DEFAULT_BUDGET_BYTES, DEFAULT_MAX_HOT_MINDS, 8192)
    }

    pub fn with_config(data_dir: &str, budget_bytes: usize, max_hot_minds: usize, router_max_tokens: usize) -> Self {
        let storage_dir = PathBuf::from(data_dir).join("kv_cache");
        let router_path = PathBuf::from(data_dir).join("router.kv");
        let manager = MemoryManager::new(storage_dir, Some(budget_bytes), Some(max_hot_minds));
        let mut router = RouterCache::new(router_path, Some(router_max_tokens));
        let _ = router.load_from_backup();
        Self { manager: Mutex::new(manager), router: Mutex::new(router) }
    }
}

// MIND POOL COMMANDS

/// Load a mind's KV cache into hot tier
///
/// If memory budget would be exceeded, performs LRU eviction first.
#[tauri::command]
pub fn kv_load_mind(
    state: State<KVCacheState>,
    mind_id: String,
) -> Result<MindPoolInfo, String> {
    let mut manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    manager.load_mind(&mind_id).map_err(|e| e.to_string())
}

/// Evict a specific mind to disk
#[tauri::command]
pub fn kv_evict_mind(
    state: State<KVCacheState>,
    mind_id: String,
) -> Result<String, String> {
    let mut manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    manager.evict_mind(&mind_id).map_err(|e| e.to_string())
}

/// Save a KV cache snapshot for a mind
///
/// Creates or updates the mind's KV cache with new data.
#[tauri::command]
pub fn kv_save_snapshot(
    state: State<KVCacheState>,
    mind_id: String,
    kv_data: Vec<u8>,
    token_count: usize,
) -> Result<MindPoolInfo, String> {
    let mut manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    manager.save_snapshot(&mind_id, kv_data, token_count).map_err(|e| e.to_string())
}

/// Get memory usage statistics
#[tauri::command]
pub fn kv_get_stats(state: State<KVCacheState>) -> Result<MemoryStats, String> {
    let manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    Ok(manager.get_stats())
}

/// Get list of currently hot (in-memory) minds
#[tauri::command]
pub fn kv_list_hot(state: State<KVCacheState>) -> Result<Vec<MindPoolInfo>, String> {
    let manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    Ok(manager.get_hot_minds())
}

/// Get list of warm (on-disk) minds
#[tauri::command]
pub fn kv_list_warm(state: State<KVCacheState>) -> Result<Vec<String>, String> {
    let manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    Ok(manager.get_warm_minds())
}

/// Get info for a specific mind
#[tauri::command]
pub fn kv_get_mind_info(
    state: State<KVCacheState>,
    mind_id: String,
) -> Result<Option<MindPoolInfo>, String> {
    let manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    Ok(manager.get_mind_info(&mind_id))
}

/// Check if a mind is currently hot
#[tauri::command]
pub fn kv_is_hot(
    state: State<KVCacheState>,
    mind_id: String,
) -> Result<bool, String> {
    let manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    Ok(manager.is_hot(&mind_id))
}

/// Register a new mind with the manager
#[tauri::command]
pub fn kv_register_mind(
    state: State<KVCacheState>,
    mind_id: String,
    name: String,
) -> Result<(), String> {
    let mut manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    manager.register_mind(&mind_id, &name);
    Ok(())
}

/// Clear all KV caches
#[tauri::command]
pub fn kv_clear_all(state: State<KVCacheState>) -> Result<(), String> {
    let mut manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    manager.clear_all().map_err(|e| e.to_string())
}

/// Set memory budget
#[tauri::command]
pub fn kv_set_budget(
    state: State<KVCacheState>,
    budget_gb: f64,
) -> Result<(), String> {
    let budget_bytes = (budget_gb * 1024.0 * 1024.0 * 1024.0) as usize;
    let mut manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    manager.set_budget(budget_bytes);
    Ok(())
}

/// Set maximum number of hot minds
#[tauri::command]
pub fn kv_set_max_hot(
    state: State<KVCacheState>,
    max_hot: usize,
) -> Result<(), String> {
    let mut manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    manager.set_max_hot_minds(max_hot);
    Ok(())
}

// ROUTER CACHE COMMANDS

/// Router cache info for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouterInfo {
    pub token_count: usize,
    pub byte_size: usize,
    pub access_count: u64,
    pub idle_time_secs: f64,
    pub max_tokens: usize,
    pub utilization_percent: f64,
    pub is_dirty: bool,
}

impl From<crate::kv_cache::RouterCacheInfo> for RouterInfo {
    fn from(i: crate::kv_cache::RouterCacheInfo) -> Self {
        Self { token_count: i.token_count, byte_size: i.byte_size, access_count: i.access_count,
            idle_time_secs: i.idle_time_secs, max_tokens: i.max_tokens,
            utilization_percent: i.utilization_percent, is_dirty: i.is_dirty }
    }
}

/// Get router cache info
#[tauri::command]
pub fn kv_router_info(state: State<KVCacheState>) -> Result<RouterInfo, String> {
    let router = state.router.lock().map_err(|e| format!("Lock error: {}", e))?;
    Ok(router.get_info().into())
}

/// Update router cache
#[tauri::command]
pub fn kv_router_update(
    state: State<KVCacheState>,
    kv_data: Vec<u8>,
    token_count: usize,
) -> Result<(), String> {
    let mut router = state.router.lock().map_err(|e| format!("Lock error: {}", e))?;
    router.update(kv_data, token_count);
    Ok(())
}

/// Save router cache to disk
#[tauri::command]
pub fn kv_router_save(state: State<KVCacheState>) -> Result<(), String> {
    let mut router = state.router.lock().map_err(|e| format!("Lock error: {}", e))?;
    router.save_to_backup().map_err(|e| e.to_string())
}

/// Clear router cache
#[tauri::command]
pub fn kv_router_clear(state: State<KVCacheState>) -> Result<(), String> {
    let mut router = state.router.lock().map_err(|e| format!("Lock error: {}", e))?;
    router.clear();
    Ok(())
}

// COMBINED STATUS

/// Combined KV cache system status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVCacheSystemStatus {
    pub memory: MemoryStats,
    pub router: RouterInfo,
    pub hot_minds: Vec<MindPoolInfo>,
    pub warm_mind_count: usize,
}

/// Get complete system status
#[tauri::command]
pub fn kv_system_status(state: State<KVCacheState>) -> Result<KVCacheSystemStatus, String> {
    let manager = state.manager.lock().map_err(|e| format!("Lock error: {}", e))?;
    let router = state.router.lock().map_err(|e| format!("Lock error: {}", e))?;

    let router_info = router.get_info();

    Ok(KVCacheSystemStatus {
        memory: manager.get_stats(),
        router: router_info.into(),
        hot_minds: manager.get_hot_minds(),
        warm_mind_count: manager.get_warm_minds().len(),
    })
}
