//! VMMap Explorer + Mach VM memory read/write for layer multiplier injection.
//!
//! Provides:
//! - `vmmap_scan`: Parse vmmap output for a PID, filter by label/size
//! - `vmmap_read_float`: Read a float32 from a tagged address
//! - `vmmap_write_float`: Write a float32 to a tagged address
//! - `vmmap_inject_multipliers`: Batch inject multipliers to tagged addresses

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;

/// A single memory region from vmmap
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmRegion {
    pub address: String,
    pub end_address: String,
    pub size_mb: f64,
    pub size_str: String,
    pub label: String,
}

/// Size group for analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SizeGroup {
    pub size_mb: f64,
    pub count: usize,
    pub addresses: Vec<String>,
    pub hint: String,
}

/// Result of a vmmap scan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmScanResult {
    pub regions: Vec<VmRegion>,
    pub groups: Vec<SizeGroup>,
    pub total_mb: f64,
}

/// Address mapping: layer/component → address
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AddressMap {
    /// Key: "layer_N.comp" (e.g., "layer_1.gate"), Value: hex address string
    pub mappings: HashMap<String, TaggedRegion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaggedRegion {
    pub address: String,
    pub size_mb: f64,
    pub label: String,
}

/// Result of injection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjectionResult {
    pub success: usize,
    pub failed: usize,
    pub total: usize,
    pub error: Option<String>,
}

// ─── VMMap Scanning ─────────────────────────────────────────────────────

/// Run vmmap on a PID and parse regions
pub fn scan_vmmap(pid: u32, filter_label: &str, min_size_mb: f64) -> Result<VmScanResult, String> {
    let output = Command::new("vmmap")
        .args(["-wide", &pid.to_string()])
        .output()
        .map_err(|e| format!("Failed to run vmmap: {}", e))?;

    if !output.status.success() {
        return Err(format!("vmmap exited with status {}", output.status));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut regions = Vec::new();

    // Parse vmmap output lines
    // Format: "Label    ADDR_START-ADDR_END [SIZE] ..."
    let re_pattern = regex_lite::Regex::new(
        r"^(\S.*?)\s+([0-9a-fA-F]+)-([0-9a-fA-F]+)\s+\[\s*([0-9.]+)([KMG])"
    ).map_err(|e| format!("Regex error: {}", e))?;

    for line in stdout.lines() {
        if let Some(caps) = re_pattern.captures(line) {
            let label = caps.get(1).unwrap().as_str().trim().to_string();
            let addr_start = caps.get(2).unwrap().as_str().to_string();
            let addr_end = caps.get(3).unwrap().as_str().to_string();
            let size_val: f64 = caps.get(4).unwrap().as_str().parse().unwrap_or(0.0);
            let size_unit = caps.get(5).unwrap().as_str();

            let size_mb = match size_unit {
                "K" => size_val / 1024.0,
                "G" => size_val * 1024.0,
                _ => size_val,
            };

            // Apply filters
            if !filter_label.is_empty() && !label.to_lowercase().contains(&filter_label.to_lowercase()) {
                continue;
            }
            if size_mb < min_size_mb {
                continue;
            }

            regions.push(VmRegion {
                address: addr_start,
                end_address: addr_end,
                size_mb: (size_mb * 100.0).round() / 100.0,
                size_str: format!("{}{}", size_val, size_unit),
                label,
            });
        }
    }

    let total_mb: f64 = regions.iter().map(|r| r.size_mb).sum();
    let groups = group_by_size(&regions, 5.0);

    Ok(VmScanResult {
        regions,
        groups,
        total_mb: (total_mb * 10.0).round() / 10.0,
    })
}

/// Group regions by similar size (within tolerance %)
fn group_by_size(regions: &[VmRegion], tolerance_pct: f64) -> Vec<SizeGroup> {
    if regions.is_empty() {
        return Vec::new();
    }

    let mut sorted: Vec<&VmRegion> = regions.iter().collect();
    sorted.sort_by(|a, b| b.size_mb.partial_cmp(&a.size_mb).unwrap_or(std::cmp::Ordering::Equal));

    let mut groups: Vec<SizeGroup> = Vec::new();
    let mut used = vec![false; sorted.len()];

    for i in 0..sorted.len() {
        if used[i] {
            continue;
        }
        let mut addresses = vec![sorted[i].address.clone()];
        used[i] = true;

        for j in (i + 1)..sorted.len() {
            if used[j] {
                continue;
            }
            if sorted[i].size_mb > 0.0 {
                let diff_pct = ((sorted[i].size_mb - sorted[j].size_mb).abs() / sorted[i].size_mb) * 100.0;
                if diff_pct <= tolerance_pct {
                    addresses.push(sorted[j].address.clone());
                    used[j] = true;
                }
            }
        }

        let avg_size = if !addresses.is_empty() {
            sorted.iter()
                .filter(|r| addresses.contains(&r.address))
                .map(|r| r.size_mb)
                .sum::<f64>() / addresses.len() as f64
        } else {
            0.0
        };

        let count = addresses.len();
        let hint = guess_component(avg_size, count);

        groups.push(SizeGroup {
            size_mb: (avg_size * 10.0).round() / 10.0,
            count,
            addresses,
            hint,
        });
    }

    groups
}

/// Heuristic guess based on Gemma 4 31B expected sizes
fn guess_component(size_mb: f64, count: usize) -> String {
    if count >= 55 && size_mb >= 250.0 {
        "likely gate/up/down proj".to_string()
    } else if count >= 55 && size_mb >= 30.0 && size_mb <= 80.0 {
        "likely q/k/v/o proj".to_string()
    } else if count <= 5 && size_mb >= 500.0 {
        "likely embedding/lm_head".to_string()
    } else if count == 60 {
        "one per layer".to_string()
    } else if count == 10 {
        "full attention layers only?".to_string()
    } else {
        String::new()
    }
}

// ─── PID Discovery ──────────────────────────────────────────────────────

/// Find PID listening on a port
pub fn find_pid_by_port(port: u16) -> Option<u32> {
    let output = Command::new("lsof")
        .args(["-t", &format!("-i:{}", port), "-sTCP:LISTEN"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .trim()
        .parse()
        .ok()
}

// ─── Mach VM Read/Write ─────────────────────────────────────────────────

#[cfg(target_os = "macos")]
mod mach {
    use std::os::raw::c_int;

    extern "C" {
        pub fn mach_task_self() -> u32;
        pub fn task_for_pid(target: u32, pid: c_int, task: *mut u32) -> i32;
        pub fn mach_vm_read(
            task: u32, address: u64, size: u64,
            data: *mut *mut u8, data_cnt: *mut u32,
        ) -> i32;
        pub fn mach_vm_write(
            task: u32, address: u64, data: *const u8, data_cnt: u32,
        ) -> i32;
    }
}

#[cfg(target_os = "macos")]
pub fn read_float(pid: u32, address: u64) -> Result<f32, String> {
    unsafe {
        let mut task: u32 = 0;
        let kr = mach::task_for_pid(mach::mach_task_self(), pid as c_int, &mut task);
        if kr != 0 {
            return Err("Permission denied (task_for_pid). Run with sudo.".to_string());
        }

        let mut data_ptr: *mut u8 = std::ptr::null_mut();
        let mut data_cnt: u32 = 0;
        let kr = mach::mach_vm_read(task, address, 4, &mut data_ptr, &mut data_cnt);
        if kr != 0 || data_cnt != 4 {
            return Err(format!("mach_vm_read failed (kr={})", kr));
        }

        let bytes: [u8; 4] = std::slice::from_raw_parts(data_ptr, 4).try_into().unwrap();
        let val = f32::from_le_bytes(bytes);

        if val.is_nan() {
            return Err("Read NaN value".to_string());
        }

        Ok(val)
    }
}

#[cfg(target_os = "macos")]
pub fn write_float(pid: u32, address: u64, value: f32) -> Result<(), String> {
    unsafe {
        let mut task: u32 = 0;
        let kr = mach::task_for_pid(mach::mach_task_self(), pid as c_int, &mut task);
        if kr != 0 {
            return Err("Permission denied (task_for_pid). Run with sudo.".to_string());
        }

        let bytes = value.to_le_bytes();
        let kr = mach::mach_vm_write(task, address, bytes.as_ptr(), 4);
        if kr != 0 {
            return Err(format!("mach_vm_write failed (kr={})", kr));
        }

        Ok(())
    }
}

#[cfg(target_os = "macos")]
use std::os::raw::c_int;

#[cfg(not(target_os = "macos"))]
pub fn read_float(_pid: u32, _address: u64) -> Result<f32, String> {
    Err("Mach VM only available on macOS".to_string())
}

#[cfg(not(target_os = "macos"))]
pub fn write_float(_pid: u32, _address: u64, _value: f32) -> Result<(), String> {
    Err("Mach VM only available on macOS".to_string())
}

/// Batch inject multipliers into tagged addresses
pub fn inject_multipliers(
    pid: u32,
    address_map: &AddressMap,
    multipliers: &HashMap<String, HashMap<String, f64>>,
) -> InjectionResult {
    let mut success = 0;
    let mut failed = 0;
    let total = address_map.mappings.len();

    for (slot, tagged) in &address_map.mappings {
        // Parse slot: "layer_N.comp"
        let parts: Vec<&str> = slot.split('.').collect();
        if parts.len() != 2 {
            failed += 1;
            continue;
        }

        let layer_key = parts[0]; // "layer_N"
        let comp = parts[1]; // "gate" / "up" / "down"

        let multiplier = multipliers
            .get(layer_key)
            .and_then(|l| l.get(comp))
            .copied()
            .unwrap_or(1.0);

        if multiplier == 1.0 {
            // No change needed
            success += 1;
            continue;
        }

        let address = match u64::from_str_radix(&tagged.address, 16) {
            Ok(a) => a,
            Err(_) => {
                // Try stripping 0x prefix
                match u64::from_str_radix(tagged.address.trim_start_matches("0x"), 16) {
                    Ok(a) => a,
                    Err(_) => { failed += 1; continue; }
                }
            }
        };

        // Read current value
        match read_float(pid, address) {
            Ok(current) => {
                let new_val = current * multiplier as f32;
                match write_float(pid, address, new_val) {
                    Ok(_) => success += 1,
                    Err(_) => failed += 1,
                }
            }
            Err(_) => failed += 1,
        }
    }

    InjectionResult {
        success,
        failed,
        total,
        error: if failed == total && total > 0 {
            Some("All writes failed. Run with sudo for task_for_pid access.".to_string())
        } else {
            None
        },
    }
}
