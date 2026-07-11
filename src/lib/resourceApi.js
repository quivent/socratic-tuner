/**
 * Resource API — invoke wrappers for resource monitoring commands.
 */

import { invoke } from './invoke.js';
import { getMemoryStats } from 'macos-memory-monitor';

// System memory (delegates to macos-memory-monitor)
export { getMemoryStats };

// Watchdog
export async function getWatchdogStatus() {
  return invoke('get_watchdog_status');
}

export async function setWatchdogEnabled(enabled) {
  return invoke('set_watchdog_enabled', { enabled });
}

// Process management
export async function terminateProcess(pid) {
  return invoke('terminate_process', { pid });
}

// Torch Tuner state size (legacy — kept for backward compat)
export async function getResourceTtStateSize() {
  return invoke('resource_tt_state_size');
}

// Training loop stats (existing)
export async function getTrainingLoopStats() {
  return invoke('training_loop_stats');
}

// KV cache stats (existing)
export async function getKvStats() {
  return invoke('kv_get_stats');
}

// Inference status (existing)
export async function getInferenceStatus() {
  return invoke('get_inference_status');
}

// Comprehensive snapshot — single IPC call for all backend state
export async function getResourceSnapshot() {
  return invoke('resource_snapshot');
}
