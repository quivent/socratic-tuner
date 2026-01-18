/**
 * API wrapper for Tauri commands
 */

import { invoke } from '@tauri-apps/api/core';

// =============================================================================
// EXPERIMENTS
// =============================================================================

export async function getExperimentDefinitions() {
  return await invoke('get_experiment_definitions');
}

export async function createExperiment(name, description, experimentType, config) {
  return await invoke('create_experiment', {
    name,
    description,
    experimentType,
    config: JSON.stringify(config)
  });
}

export async function listExperiments() {
  return await invoke('list_experiments');
}

export async function updateExperiment(id, status, results = null) {
  return await invoke('update_experiment', {
    id,
    status,
    results: results ? JSON.stringify(results) : null
  });
}

// =============================================================================
// DISCOURSES
// =============================================================================

export async function createDiscourse(name, experimentId = null) {
  return await invoke('create_discourse', { name, experimentId });
}

export async function listDiscourses() {
  return await invoke('list_discourses');
}

export async function getDiscourseTurns(discourseId) {
  return await invoke('get_discourse_turns', { discourseId });
}

// =============================================================================
// GENERATION
// =============================================================================

export async function sendPrompt(discourseId, prompt, turnIdx) {
  return await invoke('send_prompt', { discourseId, prompt, turnIdx });
}

// =============================================================================
// ADAPTERS
// =============================================================================

export async function listAdapters() {
  return await invoke('list_adapters');
}

export async function saveAdapter(name, discourseId, turnCount, totalDelta, notes = null) {
  return await invoke('save_adapter', {
    name,
    discourseId,
    turnCount,
    totalDelta,
    notes
  });
}

export async function loadAdapter(path) {
  return await invoke('load_adapter', { path });
}

export async function getAdapterStats(path) {
  return await invoke('get_adapter_stats', { path });
}

export async function exportAdapter(inputPath, outputPath, format) {
  return await invoke('export_adapter', {
    inputPath,
    outputPath,
    format
  });
}

// =============================================================================
// DOCUMENTS
// =============================================================================

export async function listResearchDocs() {
  return await invoke('list_research_docs');
}

export async function readDocument(path) {
  return await invoke('read_document', { path });
}

// =============================================================================
// PYTHON BACKEND
// =============================================================================

export async function getPythonStatus() {
  return await invoke('get_python_status');
}

export async function startPythonBackend() {
  return await invoke('start_python_backend');
}

export async function stopPythonBackend() {
  return await invoke('stop_python_backend');
}

// =============================================================================
// INFERENCE SERVER
// =============================================================================

export async function getInferenceStatus() {
  return await invoke('get_inference_status');
}

export async function startInferenceServer(modelId) {
  return await invoke('start_inference_server', { modelId });
}

export async function stopInferenceServer() {
  return await invoke('stop_inference_server');
}

export async function loadModel(modelId) {
  return await invoke('load_model', { modelId });
}

export async function unloadModel() {
  return await invoke('unload_model');
}

// =============================================================================
// SPECULATIVE DECODING
// =============================================================================

export async function enableSpeculativeDecoding(draftModel, targetModel, speculationLength = 5) {
  return await invoke('enable_speculative_decoding', {
    draftModel,
    targetModel,
    speculationLength
  });
}

export async function disableSpeculativeDecoding() {
  return await invoke('disable_speculative_decoding');
}

export async function getSpeculativeConfig() {
  return await invoke('get_speculative_config');
}

export async function getSpeculativeStats() {
  return await invoke('get_speculative_stats');
}

export async function getSpeculativeSignals() {
  return await invoke('get_speculative_signals');
}

export async function setSpeculationLength(length) {
  return await invoke('set_speculation_length', { length });
}

export async function setKlAsDopamine(enabled) {
  return await invoke('set_kl_as_dopamine', { enabled });
}

// =============================================================================
// TRAINING / CONSOLIDATION
// =============================================================================

export async function getTrainingConfig() {
  return await invoke('get_training_config');
}

export async function setTrainingConfig(config) {
  return await invoke('set_training_config', { config });
}

export async function setNtWeights(weights) {
  return await invoke('set_nt_weights', { weights });
}

export async function setConsolidationMode(mode, threshold, gabaGate) {
  return await invoke('set_consolidation_mode', {
    mode,
    threshold,
    gabaGate
  });
}

export async function setLearningPhase(phase, autoTransition) {
  return await invoke('set_learning_phase', {
    phase,
    autoTransition
  });
}

export async function triggerConsolidation(discourseId, adapterName) {
  return await invoke('trigger_consolidation', {
    discourseId,
    adapterName
  });
}

export async function isConsolidationRunning() {
  return await invoke('is_consolidation_running');
}
