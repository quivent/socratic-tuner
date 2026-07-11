/**
 * GPU Control Panel API — invoke wrappers for GPU Tauri commands.
 */

import { invoke } from './invoke.js';

export async function gpuReadManifest() {
  return invoke('gpu_read_manifest');
}

export async function gpuQueryHardware(host) {
  return invoke('gpu_query_hardware', { host });
}

export async function gpuProbeModels(host, ports) {
  return invoke('gpu_probe_models', { host, ports });
}
