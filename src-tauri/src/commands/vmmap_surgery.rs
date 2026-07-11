//! Tauri commands for VMMap Model Surgery Suite
//!
//! Core logic now lives in the standalone `model-surgery` crate
//! (crates/model-surgery) so it can never be broken by unrelated changes
//! elsewhere in this workspace. This file only holds thin Tauri command
//! wrappers and app-side state (`SurgeryState`).

use model_surgery::*;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

/// Persistent surgery state
pub struct SurgeryState {
    pub address_map: Mutex<AddressMap>,
    pub history: Mutex<InjectionHistory>,
    pub monitoring: Mutex<MonitoringState>,
    pub discovery: Mutex<DiscoveryState>,
    pub safety: Mutex<SafetyBounds>,
    pub last_pid: Mutex<Option<u32>>,
}

impl Default for SurgeryState {
    fn default() -> Self {
        Self {
            address_map: Mutex::new(AddressMap::default()),
            history: Mutex::new(InjectionHistory::new()),
            monitoring: Mutex::new(MonitoringState::new()),
            discovery: Mutex::new(DiscoveryState::new()),
            safety: Mutex::new(SafetyBounds::default()),
            last_pid: Mutex::new(None),
        }
    }
}

// ============================================================================
// SCANNING & DISCOVERY
// ============================================================================

#[tauri::command]
pub fn surgery_find_pid(port: u16) -> Option<u32> {
    find_pid_by_port(port)
}

#[tauri::command]
pub fn surgery_scan(
    state: State<'_, SurgeryState>,
    pid: u32,
    filter_label: String,
    min_size_mb: f64,
) -> Result<VmScanResult, String> {
    // Store PID for later use
    if let Ok(mut last) = state.last_pid.lock() {
        *last = Some(pid);
    }

    let result = scan_vmmap(pid, &filter_label, min_size_mb)?;

    // Run discovery analysis
    if let Ok(mut discovery) = state.discovery.lock() {
        discovery.analyze(&result.groups);
    }

    Ok(result)
}

#[tauri::command]
pub fn surgery_get_suggestions(
    state: State<'_, SurgeryState>,
) -> Result<Vec<RegionSuggestion>, String> {
    let discovery = state.discovery.lock().map_err(|e| e.to_string())?;
    Ok(discovery.last_suggestions.clone())
}

/// Accept a batch of suggestions in one call — tags each suggested address
/// under its suggested layer/component without requiring the user to click
/// through 180 individual "Tag" buttons. This is the primary Discover-tab
/// tagging path; manual single tagging remains available as a fallback for
/// anything the confidence-scored suggestions missed.
#[tauri::command]
pub fn surgery_accept_suggestions(
    state: State<'_, SurgeryState>,
    suggestions: Vec<RegionSuggestion>,
) -> Result<usize, String> {
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    let mut discovery = state.discovery.lock().map_err(|e| e.to_string())?;
    let mut count = 0;
    for s in &suggestions {
        let key = format!("layer_{}.{}", s.layer, s.component);
        map.mappings.insert(key, TaggedRegion {
            address: s.address.clone(),
            size_mb: 0.0,
            label: "auto-tagged".to_string(),
            component_hint: Some(s.component.clone()),
            baseline_value: None,
        });
        discovery.learn(&s.address, &s.component, 0.0);
        count += 1;
    }
    Ok(count)
}

// ============================================================================
// TAGGING
// ============================================================================

#[tauri::command]
pub fn surgery_tag_region(
    state: State<'_, SurgeryState>,
    layer: u32,
    component: String,
    address: String,
    size_mb: f64,
    label: String,
) -> Result<(), String> {
    let key = format!("layer_{}.{}", layer, component);

    // Learn from this tagging
    if let Ok(mut discovery) = state.discovery.lock() {
        discovery.learn(&address, &component, size_mb);
    }

    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    map.mappings.insert(key, TaggedRegion {
        address,
        size_mb,
        label,
        component_hint: Some(component),
        baseline_value: None,
    });

    Ok(())
}

#[tauri::command]
pub fn surgery_batch_tag(
    state: State<'_, SurgeryState>,
    component: String,
    start_layer: u32,
    addresses: Vec<String>,
    size_mb: f64,
    label: String,
) -> Result<usize, String> {
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    let mut discovery = state.discovery.lock().map_err(|e| e.to_string())?;

    let mut count = 0;
    for (i, addr) in addresses.iter().enumerate() {
        let layer = start_layer + i as u32;
        if layer > 60 {
            break;
        }

        let key = format!("layer_{}.{}", layer, component);
        map.mappings.insert(key.clone(), TaggedRegion {
            address: addr.clone(),
            size_mb,
            label: label.clone(),
            component_hint: Some(component.clone()),
            baseline_value: None,
        });

        discovery.learn(addr, &component, size_mb);
        count += 1;
    }

    Ok(count)
}

#[tauri::command]
pub fn surgery_untag_region(
    state: State<'_, SurgeryState>,
    layer: u32,
    component: String,
) -> Result<(), String> {
    let key = format!("layer_{}.{}", layer, component);
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    map.mappings.remove(&key);
    Ok(())
}

#[tauri::command]
pub fn surgery_clear_tags(state: State<'_, SurgeryState>) -> Result<(), String> {
    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    map.mappings.clear();
    Ok(())
}

#[tauri::command]
pub fn surgery_get_tags(
    state: State<'_, SurgeryState>,
) -> Result<HashMap<String, TaggedRegion>, String> {
    let map = state.address_map.lock().map_err(|e| e.to_string())?;
    Ok(map.mappings.clone())
}

// ============================================================================
// INJECTION WITH HISTORY
// ============================================================================

#[tauri::command]
pub fn surgery_inject(
    state: State<'_, SurgeryState>,
    pid: u32,
    multipliers: HashMap<String, HashMap<String, f64>>,
    profile_name: Option<String>,
) -> Result<SurgeryResult, String> {
    inject_multipliers_impl(&state, pid, multipliers, profile_name)
}

/// Shared baseline-aware injection logic used by both `surgery_inject`
/// (arbitrary/Plan multipliers) and `surgery_apply_profile` (builtin
/// presets) so there is exactly one place that implements the idempotency
/// contract: writes are always `baseline * multiplier`, never
/// `current * multiplier`, and every successful write is appended to the
/// durable cross-restart injection log.
fn inject_multipliers_impl(
    state: &State<'_, SurgeryState>,
    pid: u32,
    multipliers: HashMap<String, HashMap<String, f64>>,
    profile_name: Option<String>,
) -> Result<SurgeryResult, String> {
    let start = std::time::Instant::now();
    let mut success = 0;
    let mut failed = 0;
    let mut injection_ids = Vec::new();
    let mut errors = Vec::new();

    let mut map = state.address_map.lock().map_err(|e| e.to_string())?;
    let safety = state.safety.lock().map_err(|e| e.to_string())?;
    let mut history = state.history.lock().map_err(|e| e.to_string())?;
    let mut monitoring = state.monitoring.lock().map_err(|e| e.to_string())?;

    let total = map.mappings.len();
    let slots: Vec<String> = map.mappings.keys().cloned().collect();

    for slot in slots {
        let parts: Vec<&str> = slot.split('.').collect();
        if parts.len() != 2 {
            failed += 1;
            continue;
        }

        let layer_key = parts[0].to_string();
        let comp = parts[1].to_string();

        let multiplier = multipliers
            .get(&layer_key)
            .and_then(|l| l.get(&comp))
            .copied()
            .unwrap_or(1.0);

        let address_str = map.mappings.get(&slot).unwrap().address.clone();
        let address = match u64::from_str_radix(address_str.trim_start_matches("0x"), 16) {
            Ok(a) => a,
            Err(e) => {
                errors.push(format!("Invalid address for {}: {}", slot, e));
                failed += 1;
                continue;
            }
        };

        // Baseline is captured once, on first injection touching this slot
        // this attach — never overwritten afterward. Every multiplier is
        // computed against this baseline, not against whatever the memory
        // currently holds, so re-applying the same Plan is idempotent: the
        // second application computes the same target and writes the same
        // value, instead of compounding baseline*m*m.
        let baseline = match map.mappings.get(&slot).and_then(|t| t.baseline_value) {
            Some(b) => b,
            None => match read_float(pid, address) {
                Ok(v) => {
                    if let Some(tagged) = map.mappings.get_mut(&slot) {
                        tagged.baseline_value = Some(v);
                    }
                    v
                }
                Err(e) => {
                    errors.push(format!("Read failed for {}: {}", slot, e));
                    failed += 1;
                    continue;
                }
            },
        };

        if multiplier == 1.0 {
            success += 1;
            continue;
        }

        // Validate against baseline, not current — the value we're actually
        // computing the write from.
        let validation = safety.validate(multiplier, baseline, &slot);
        if !validation.valid {
            errors.extend(validation.errors);
            failed += 1;
            continue;
        }

        // Read current value only for the history record's "before" field —
        // informational, not used to compute the target.
        let value_before = read_float(pid, address).unwrap_or(baseline);
        let new_val = baseline * multiplier as f32;

        match write_float(pid, address, new_val) {
            Ok(_) => {
                let id = history.record(
                    slot.clone(),
                    address_str.clone(),
                    value_before,
                    new_val,
                    multiplier,
                    profile_name.clone(),
                );
                injection_ids.push(id);
                monitoring.add_region(slot.clone(), address_str.clone(), new_val);

                // Best-effort append to the durable, cross-restart log.
                // Failure to log doesn't fail the injection itself.
                let _ = append_log(&LogEntry {
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                    plan_name: profile_name.clone(),
                    pid,
                    slot: slot.clone(),
                    baseline_value: baseline,
                    value_before,
                    value_after: new_val,
                    multiplier,
                });

                success += 1;
            }
            Err(e) => {
                errors.push(format!("Write failed for {}: {}", slot, e));
                failed += 1;
            }
        }
    }

    Ok(SurgeryResult {
        success,
        failed,
        total,
        injection_ids,
        errors,
        duration_ms: start.elapsed().as_millis() as u64,
    })
}

// ============================================================================
// UNDO/REDO
// ============================================================================

#[tauri::command]
pub fn surgery_undo(
    state: State<'_, SurgeryState>,
    pid: u32,
) -> Result<Option<InjectionRecord>, String> {
    let mut history = state.history.lock().map_err(|e| e.to_string())?;
    let map = state.address_map.lock().map_err(|e| e.to_string())?;

    if let Some(record) = history.last_undoable() {
        let address = u64::from_str_radix(record.address.trim_start_matches("0x"), 16)
            .map_err(|e| format!("Invalid address: {}", e))?;

        // Revert to before value
        write_float(pid, address, record.value_before)?;

        let id = record.id;
        history.mark_undone(id);
        return Ok(history.records.iter().find(|r| r.id == id).cloned());
    }

    Ok(None)
}

#[tauri::command]
pub fn surgery_get_history(
    state: State<'_, SurgeryState>,
) -> Result<Vec<InjectionRecord>, String> {
    let history = state.history.lock().map_err(|e| e.to_string())?;
    Ok(history.records.clone())
}

#[tauri::command]
pub fn surgery_get_summary(
    state: State<'_, SurgeryState>,
) -> Result<InjectionSummary, String> {
    let history = state.history.lock().map_err(|e| e.to_string())?;
    Ok(history.summary())
}

// ============================================================================
// MONITORING
// ============================================================================

#[tauri::command]
pub fn surgery_read_values(
    state: State<'_, SurgeryState>,
    pid: u32,
) -> Result<HashMap<String, f32>, String> {
    let map = state.address_map.lock().map_err(|e| e.to_string())?;
    let safety = state.safety.lock().map_err(|e| e.to_string())?;
    let mut monitoring = state.monitoring.lock().map_err(|e| e.to_string())?;

    let mut values = HashMap::new();

    for (slot, tagged) in &map.mappings {
        let addr = u64::from_str_radix(tagged.address.trim_start_matches("0x"), 16)
            .unwrap_or(0);

        if addr == 0 {
            continue;
        }

        if let Ok(val) = read_float(pid, addr) {
            values.insert(slot.clone(), val);
            monitoring.update(slot, val, &safety);
        }
    }

    Ok(values)
}

#[tauri::command]
pub fn surgery_get_monitoring(
    state: State<'_, SurgeryState>,
) -> Result<MonitoringState, String> {
    let monitoring = state.monitoring.lock().map_err(|e| e.to_string())?;
    Ok(monitoring.clone())
}

#[tauri::command]
pub fn surgery_get_trend(
    state: State<'_, SurgeryState>,
    slot: String,
) -> Result<Option<ValueTrend>, String> {
    let monitoring = state.monitoring.lock().map_err(|e| e.to_string())?;
    Ok(monitoring.get_trend(&slot))
}

// ============================================================================
// SAFETY & CONFIGURATION
// ============================================================================

#[tauri::command]
pub fn surgery_get_safety(
    state: State<'_, SurgeryState>,
) -> Result<SafetyBounds, String> {
    let safety = state.safety.lock().map_err(|e| e.to_string())?;
    Ok(safety.clone())
}

#[tauri::command]
pub fn surgery_set_safety(
    state: State<'_, SurgeryState>,
    bounds: SafetyBounds,
) -> Result<(), String> {
    let mut safety = state.safety.lock().map_err(|e| e.to_string())?;
    *safety = bounds;
    Ok(())
}

#[tauri::command]
pub fn surgery_validate(
    state: State<'_, SurgeryState>,
    multiplier: f64,
    current_value: f32,
    slot: String,
) -> Result<ValidationResult, String> {
    let safety = state.safety.lock().map_err(|e| e.to_string())?;
    Ok(safety.validate(multiplier, current_value, &slot))
}

// ============================================================================
// PROFILES
// ============================================================================

#[tauri::command]
pub fn surgery_list_profiles() -> Result<Vec<SurgeryProfile>, String> {
    Ok(builtin_profiles())
}

/// Apply a builtin preset directly to a live process. Internally this is
/// identical to injecting a Plan built `from_preset()` — presets are a Plan
/// *source*, not a separate injection code path — so it delegates to the
/// same baseline-aware `inject_multipliers` helper `surgery_inject` uses,
/// rather than duplicating (and risking re-diverging) the injection logic.
#[tauri::command]
pub fn surgery_apply_profile(
    state: State<'_, SurgeryState>,
    pid: u32,
    profile_name: String,
) -> Result<SurgeryResult, String> {
    let profiles = builtin_profiles();
    let profile = profiles
        .iter()
        .find(|p| p.name == profile_name)
        .ok_or_else(|| format!("Profile not found: {}", profile_name))?;

    inject_multipliers_impl(&state, pid, profile.multipliers.clone(), Some(profile_name))
}

// ============================================================================
// SINGLE VALUE OPERATIONS
// ============================================================================

#[tauri::command]
pub fn surgery_read_single(pid: u32, address: String) -> Result<f32, String> {
    let addr = u64::from_str_radix(address.trim_start_matches("0x"), 16)
        .map_err(|e| format!("Invalid address: {}", e))?;
    read_float(pid, addr)
}

#[tauri::command]
pub fn surgery_write_single(
    state: State<'_, SurgeryState>,
    pid: u32,
    address: String,
    value: f32,
) -> Result<(), String> {
    let safety = state.safety.lock().map_err(|e| e.to_string())?;

    // Read current for validation
    let addr = u64::from_str_radix(address.trim_start_matches("0x"), 16)
        .map_err(|e| format!("Invalid address: {}", e))?;

    let current = read_float(pid, addr)?;

    // Validate
    let validation = safety.validate((value / current) as f64, current, "manual");
    if !validation.valid {
        return Err(validation.errors.join("; "));
    }

    write_float(pid, addr, value)
}

// ============================================================================
// PLAN (disk-persisted matrix — the "what should the model become" spec)
// ============================================================================

#[tauri::command]
pub fn surgery_save_plan(mut plan: Plan) -> Result<String, String> {
    save_plan(&mut plan)
}

#[tauri::command]
pub fn surgery_load_plan(slug: String) -> Result<Plan, String> {
    load_plan(&slug)
}

#[tauri::command]
pub fn surgery_list_plans() -> Result<Vec<Plan>, String> {
    list_plans()
}

#[tauri::command]
pub fn surgery_delete_plan(slug: String) -> Result<(), String> {
    delete_plan(&slug)
}

#[tauri::command]
pub fn surgery_new_plan(name: String) -> Result<Plan, String> {
    Ok(Plan::blank(&name))
}

#[tauri::command]
pub fn surgery_new_plan_from_preset(preset_name: String) -> Result<Plan, String> {
    let profiles = builtin_profiles();
    let profile = profiles
        .iter()
        .find(|p| p.name == preset_name)
        .ok_or_else(|| format!("Profile not found: {}", preset_name))?;
    Ok(Plan::from_preset(profile))
}

#[tauri::command]
pub fn surgery_export_plan(plan: Plan, dest_path: String) -> Result<(), String> {
    export_plan_to_path(&plan, std::path::Path::new(&dest_path))
}

/// Apply an entire Plan's matrix to the currently attached process in one
/// call — this is the action that actually produces Log entries, so it
/// lives conceptually alongside injection rather than Plan editing.
#[tauri::command]
pub fn surgery_apply_plan(
    state: State<'_, SurgeryState>,
    pid: u32,
    plan: Plan,
) -> Result<SurgeryResult, String> {
    inject_multipliers_impl(&state, pid, plan.to_multiplier_map(), Some(plan.name))
}

// ============================================================================
// INJECTION LOG (disk-persisted, append-only, spans process restarts)
// ============================================================================

#[tauri::command]
pub fn surgery_read_log(limit: usize) -> Result<Vec<LogEntry>, String> {
    read_log(limit)
}

/// Check whether a PID already has prior injections logged against it —
/// used to warn on re-attach that memory may not be in factory state.
#[tauri::command]
pub fn surgery_check_prior_injections(pid: u32) -> Result<usize, String> {
    pid_has_prior_injections(pid)
}
