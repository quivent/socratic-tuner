/**
 * API wrapper for Tauri commands
 */

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// =============================================================================
// STREAMING GENERATION
// =============================================================================

/**
 * Send prompt with simulated streaming token updates
 *
 * Since the backend returns complete responses with per-token signals,
 * we simulate streaming by replaying the tokens with timing.
 *
 * @param {string} discourseId - The discourse ID
 * @param {string} prompt - User prompt
 * @param {number} turnIdx - Turn index
 * @param {function} onToken - Callback(token, signals) for each token
 * @param {function} onComplete - Callback(response) when generation completes
 * @param {function} onError - Callback(error) on failure
 */
export async function sendPromptStreaming(
  discourseId,
  prompt,
  turnIdx,
  onToken,
  onComplete,
  onError
) {
  try {
    // Call backend to get complete response
    const response = await invoke('send_prompt', {
      discourseId,
      prompt,
      turnIdx
    });

    // Simulate streaming by replaying tokens with signals
    const text = response.response;
    const tokenSignals = response.token_signals || [];

    // Split text into words/tokens for streaming simulation
    const words = text.split(' ');
    let accumulatedText = '';

    // Stream tokens with realistic timing
    for (let i = 0; i < words.length; i++) {
      const word = i < words.length - 1 ? words[i] + ' ' : words[i];
      accumulatedText += word;

      // Get corresponding signal if available
      const signal = tokenSignals[i] || null;

      // Call token callback
      if (onToken) {
        onToken(word, signal);
      }

      // Wait a bit to simulate streaming (20-50ms per token)
      await new Promise(resolve => setTimeout(resolve, 20 + Math.random() * 30));
    }

    // Call completion callback
    if (onComplete) {
      onComplete(response);
    }

    return response;
  } catch (error) {
    if (onError) {
      onError(error);
    }
    throw error;
  }
}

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

export async function triggerConsolidation(discourseId, adapterName, parentAdapterId = null) {
  return await invoke('trigger_consolidation', {
    discourseId,
    adapterName,
    parentAdapterId
  });
}

export async function isConsolidationRunning() {
  return await invoke('is_consolidation_running');
}

// =============================================================================
// STEERING VECTORS
// =============================================================================

export async function extractSteeringVector(discourseId, qualityThreshold = 0.6) {
  return await invoke('extract_steering_vector', {
    discourseId,
    qualityThreshold
  });
}

export async function applySteeringVector(vectorPath, scale = 1.0) {
  return await invoke('apply_steering_vector', {
    vectorPath,
    scale
  });
}

export async function removeSteeringVector() {
  return await invoke('remove_steering_vector');
}

export async function getSteeringStatus() {
  return await invoke('get_steering_status');
}

// =============================================================================
// EPISODIC MEMORY
// =============================================================================

export async function storeTurnMemory(turnId) {
  return await invoke('store_turn_memory', { turnId });
}

export async function retrieveMemories(prompt, topK = 5) {
  return await invoke('retrieve_memories', { prompt, topK });
}

export async function getMemoryStats() {
  return await invoke('get_memory_stats');
}
