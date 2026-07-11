//! Tauri commands for VMMap explorer and memory manipulation.

use crate::vmmap::{
    scan_vmmap, find_pid_by_port, inject_multipliers,
    read_float, write_float, AddressMap, InjectionResult, TaggedRegion, VmScanResult,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

/// Persistent address map state (survives across command calls)
pub struct VmMapState {
    pub address_map: Mutex<AddressMap>,
    pub last_pid: Mutex<Option<u32>>,
}

impl Default for VmMapState {
    fn default() -> Self {
        Self {
            address_map: Mutex::new(AddressMap::default()),
            last_pid: Mutex::new(None),
        }
    }
}

// ─── Commands ───────────────────────────────────────────────────────────

#[tauri::command]
pub fn vmmap_find_pid(port: u16) -> Option<u32> {
    find_pid_by_port(port)
}

#[tauri::command]
pub fn vmmap_scan_regions(pid: u32, filter_label: String, min_size_mb: f64) -> Result<VmScanResult, String> {
    scan_vmmap(pid, &filter_label, min_size_mb)
}

#[tauri::command]
pub fn vmmap_tag_region(
    state: State<'_, VmMapState>,
    layer: u32,
    component: String,
    address: String,
    size_mb: f64,
    label: String,
) -> Result<(), String> {
    let key = format!("layer_{}.{}", layer, component);
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    map.mappings.insert(key, TaggedRegion { address, size_mb, label });
    Ok(())
}

#[tauri::command]
pub fn vmmap_batch_tag(
    state: State<'_, VmMapState>,
    component: String,
    start_layer: u32,
    addresses: Vec<String>,
    size_mb: f64,
    label: String,
) -> Result<usize, String> {
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    let mut count = 0;
    for (i, addr) in addresses.iter().enumerate() {
        let layer = start_layer + i as u32;
        if layer > 60 {
            break;
        }
        let key = format!("layer_{}.{}", layer, component);
        map.mappings.insert(key, TaggedRegion {
            address: addr.clone(),
            size_mb,
            label: label.clone(),
        });
        count += 1;
    }
    Ok(count)
}

#[tauri::command]
pub fn vmmap_untag_region(
    state: State<'_, VmMapState>,
    layer: u32,
    component: String,
) -> Result<(), String> {
    let key = format!("layer_{}.{}", layer, component);
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    map.mappings.remove(&key);
    Ok(())
}

#[tauri::command]
pub fn vmmap_clear_tags(state: State<'_, VmMapState>) -> Result<(), String> {
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    map.mappings.clear();
    Ok(())
}

#[tauri::command]
pub fn vmmap_get_tags(state: State<'_, VmMapState>) -> Result<HashMap<String, TaggedRegion>, String> {
    let map = state.address_map.lock().map_err(|e| e.to_string())?;
    Ok(map.mappings.clone())
}

#[tauri::command]
pub fn vmmap_inject(
    state: State<'_, VmMapState>,
    pid: u32,
    multipliers: HashMap<String, HashMap<String, f64>>,
) -> Result<InjectionResult, String> {
    let map = state.address_map.lock().map_err(|e| e.to_string())?;
    Ok(inject_multipliers(pid, &map, &multipliers))
}

#[tauri::command]
pub fn vmmap_read_value(pid: u32, address: String) -> Result<f32, String> {
    let addr = u64::from_str_radix(address.trim_start_matches("0x"), 16)
        .map_err(|e| format!("Invalid address: {}", e))?;
    read_float(pid, addr)
}

#[tauri::command]
pub fn vmmap_extract_tagged(
    state: State<'_, VmMapState>,
    pid: u32,
) -> Result<HashMap<String, f32>, String> {
    let map = state.address_map.lock().map_err(|e| e.to_string())?;
    let mut values = HashMap::new();

    for (slot, tagged) in &map.mappings {
        let addr = u64::from_str_radix(tagged.address.trim_start_matches("0x"), 16)
            .unwrap_or(0);
        if addr == 0 {
            continue;
        }
        if let Ok(val) = read_float(pid, addr) {
            values.insert(slot.clone(), val);
        }
    }

    Ok(values)
}

/// Write one exact float32 to an address (verbatim, no multiply).
#[tauri::command]
pub fn vmmap_write_value(pid: u32, address: String, value: f32) -> Result<(), String> {
    let addr = u64::from_str_radix(address.trim_start_matches("0x"), 16)
        .map_err(|e| format!("Invalid address: {}", e))?;
    write_float(pid, addr, value)
}

/// Restore many exact float32 values by address (verbatim snapshot restore).
/// `values` maps hex address -> original value. Returns success/failed counts.
#[tauri::command]
pub fn vmmap_restore_values(pid: u32, values: HashMap<String, f32>) -> Result<InjectionResult, String> {
    let total = values.len();
    let mut success = 0usize;
    let mut failed = 0usize;
    for (address, value) in &values {
        let addr = match u64::from_str_radix(address.trim_start_matches("0x"), 16) {
            Ok(a) => a,
            Err(_) => { failed += 1; continue; }
        };
        match write_float(pid, addr, *value) {
            Ok(_) => success += 1,
            Err(_) => failed += 1,
        }
    }
    Ok(InjectionResult { success, failed, total, error: None })
}
