/**
 * API wrapper for Tauri commands
 */

import { invoke, listen } from './invoke.js';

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
 * @param {string|null} mindId - Optional mind directory name (e.g., "claude-shannon")
 * @param {string|null} mindName - Optional human-readable mind name (e.g., "Claude Shannon")
 */
export async function sendPromptStreaming(
  discourseId,
  prompt,
  turnIdx,
  onToken,
  onComplete,
  onError,
  mindId = null,
  mindName = null
) {
  try {
    // Call backend to get complete response
    const response = await invoke('send_prompt', {
      discourseId,
      prompt,
      turnIdx,
      mindId,
      mindName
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

/**
 * Send a prompt and receive generation response with signals
 * @param {string} discourseId - The discourse ID
 * @param {string} prompt - User prompt
 * @param {number} turnIdx - Turn index
 * @param {string|null} mindId - Optional mind directory name (e.g., "claude-shannon")
 * @param {string|null} mindName - Optional human-readable mind name (e.g., "Claude Shannon")
 */
export async function sendPrompt(discourseId, prompt, turnIdx, mindId = null, mindName = null) {
  return await invoke('send_prompt', { discourseId, prompt, turnIdx, mindId, mindName });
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

export async function loadModel(modelId) {
  return await invoke('load_model', { modelId });
}

// =============================================================================
// BACKEND SELECTION
// =============================================================================

export async function setInferenceBackend(backend) {
  return await invoke('set_inference_backend', { backend });
}

export async function setSpeculativeSettings(enabled, draftModel = null) {
  return await invoke('set_speculative_settings', {
    enabled,
    draftModel
  });
}

export async function startInferenceServerWithOptions(modelId, backend, speculativeEnabled, draftModel = null) {
  return await invoke('start_inference_server_with_options', {
    modelId,
    backend,
    speculativeEnabled,
    draftModel
  });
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

// =============================================================================
// EMERGENT IDENTITY MODEL
// =============================================================================

/**
 * Compute steering vector for a prompt (forward pass only, no learning)
 * @param {string} prompt - The prompt to get steering for
 * @returns {Promise<{values: number[], confidence: number, active_concepts: number, active_dimensions: number}>}
 */
export async function emergentSteer(prompt) {
  return await invoke('emergent_steer', { prompt });
}

/**
 * Process a turn with full DA signal (forward + backward pass)
 * @param {string} prompt - The prompt
 * @param {number} quality - Quality rating (0-1)
 * @param {number|null} novelty - Novelty rating (0-1), optional
 * @param {number|null} coherence - Coherence rating (0-1), optional
 */
export async function emergentTurn(prompt, quality, novelty = null, coherence = null) {
  return await invoke('emergent_turn', {
    input: { prompt, quality, novelty, coherence }
  });
}

/**
 * Process a turn with binary feedback (thumbs up/down)
 */
export async function emergentTurnBinary(prompt, positive) {
  return await invoke('emergent_turn_binary', { prompt, positive });
}

/**
 * Process a turn with 1-5 rating
 */
export async function emergentTurnRated(prompt, rating) {
  return await invoke('emergent_turn_rated', { prompt, rating });
}

/**
 * Get model statistics
 */
export async function emergentStats() {
  return await invoke('emergent_stats');
}

/**
 * Save model state to storage
 */
export async function emergentSave() {
  return await invoke('emergent_save');
}

/**
 * Replay all turns through fresh model
 */
export async function emergentReplay() {
  return await invoke('emergent_replay');
}

/**
 * Reset model to empty state
 */
export async function emergentReset(steeringSize = null) {
  return await invoke('emergent_reset', { steeringSize });
}

/**
 * Prune low-utility dimensions
 */
export async function emergentPrune() {
  return await invoke('emergent_prune');
}

/**
 * Orthogonalize dimensions
 */
export async function emergentOrthogonalize() {
  return await invoke('emergent_orthogonalize');
}

/**
 * Set learning rate
 */
export async function emergentSetLearningRate(rate) {
  return await invoke('emergent_set_learning_rate', { rate });
}

/**
 * Set exploration rate
 */
export async function emergentSetExplorationRate(rate) {
  return await invoke('emergent_set_exploration_rate', { rate });
}

/**
 * Start a new session
 */
export async function emergentNewSession(sessionName = null) {
  return await invoke('emergent_new_session', { sessionName });
}

/**
 * Get current session ID
 */
export async function emergentSessionId() {
  return await invoke('emergent_session_id');
}

/**
 * List all sessions
 */
export async function emergentListSessions() {
  return await invoke('emergent_list_sessions');
}

/**
 * Get turn count
 */
export async function emergentTurnCount() {
  return await invoke('emergent_turn_count');
}

/**
 * List emerged concepts
 */
export async function emergentListConcepts() {
  return await invoke('emergent_list_concepts');
}

/**
 * List emerged dimensions
 */
export async function emergentListDimensions() {
  return await invoke('emergent_list_dimensions');
}

// ============================================
// Training Loop API (Closed-Loop Training)
// ============================================

/**
 * Get training loop statistics
 */
export async function trainingLoopStats() {
  return await invoke('training_loop_stats');
}

/**
 * Set minimum weight floor for signal-modulated training
 * Higher floor = more uniform; lower = more signal-driven
 */
export async function trainingLoopSetThreshold(threshold) {
  return await invoke('training_loop_set_threshold', { threshold });
}

/**
 * Set training batch size
 */
export async function trainingLoopSetBatchSize(size) {
  return await invoke('training_loop_set_batch_size', { size });
}

/**
 * Check if training batch is ready
 */
export async function trainingLoopHasBatch() {
  return await invoke('training_loop_has_batch');
}

/**
 * Get next training batch
 */
export async function trainingLoopGetBatch() {
  return await invoke('training_loop_get_batch');
}

/**
 * Export all training candidates
 */
export async function trainingLoopExport() {
  return await invoke('training_loop_export');
}

/**
 * Clear all training candidates
 */
export async function trainingLoopClear() {
  return await invoke('training_loop_clear');
}

/**
 * Execute LoRA training on collected candidates
 */
export async function trainingLoopTrainLora(outputPath, baseAdapter = null) {
  return await invoke('training_loop_train_lora', {
    request: { output_path: outputPath, base_adapter: baseAdapter }
  });
}

/**
 * Get training readiness status
 */
export async function trainingLoopReadiness() {
  return await invoke('training_loop_readiness');
}

/**
 * Apply emergent model steering to MLX server
 */
export async function trainingLoopApplySteering(prompt, scale = null) {
  return await invoke('training_loop_apply_steering', { prompt, scale });
}

/**
 * Remove steering from MLX server
 */
export async function trainingLoopRemoveSteering() {
  return await invoke('training_loop_remove_steering');
}

/**
 * Get complete closed-loop status
 */
export async function trainingLoopStatus() {
  return await invoke('training_loop_status');
}

// ============================================
// Minds API
// ============================================

/**
 * List available minds from filesystem
 */
export async function listAvailableMinds() {
  return await invoke('list_available_minds');
}

// ============================================
// Genius Matrix API (64 minds × 64 dimensions)
// ============================================

/**
 * Get genius matrix statistics
 */
export async function geniusStats() {
  return await invoke('genius_stats');
}

/**
 * Get all 64 dimensions with descriptions
 */
export async function geniusGetDimensions() {
  return await invoke('genius_get_dimensions');
}

/**
 * Get all 64 minds with their embeddings
 */
export async function geniusGetMinds() {
  return await invoke('genius_get_minds');
}

/**
 * Get the full matrix (minds × dimensions)
 */
export async function geniusGetMatrix() {
  return await invoke('genius_get_matrix');
}

/**
 * Query the matrix with dimension weights
 * @param {Object} weights - Map of dimension name to weight
 * @param {number} topK - Number of results to return
 */
export async function geniusQuery(weights, topK = 5) {
  return await invoke('genius_query', { weights, topK });
}

/**
 * Query with a raw vector
 * @param {number[]} query - 64-dimensional query vector
 * @param {number} topK - Number of results to return
 */
export async function geniusQueryVector(query, topK = 5) {
  return await invoke('genius_query_vector', { query, topK });
}

/**
 * Get a specific mind by slug
 * @param {string} slug - Mind identifier (e.g., "richard-feynman")
 */
export async function geniusGetMind(slug) {
  return await invoke('genius_get_mind', { slug });
}

/**
 * Update a mind's embedding (for calibration)
 * @param {string} slug - Mind identifier
 * @param {number[]} embedding - 64-dimensional embedding
 */
export async function geniusUpdateMind(slug, embedding) {
  return await invoke('genius_update_mind', { slug, embedding });
}

/**
 * Get transposed matrix (dimensions × minds) for different visualizations
 */
export async function geniusGetMatrixTransposed() {
  return await invoke('genius_get_matrix_transposed');
}

/**
 * Get mind categories, assignments, sub-specialties, and scores from database
 * Returns { categories, assignments, specialties, scores }
 */
export async function geniusGetCategories() {
  return await invoke('genius_get_categories');
}

/**
 * Get the emergent identity state for Strange Loops visualization
 * Returns { identity, specialties, dimensions, frontier_zones, settled_knowledge }
 */
export async function geniusGetEmergentState() {
  return await invoke('genius_get_emergent_state');
}

// ============================================
// Calibrated Benchmark API (Ferrucci/Shannon)
// ============================================

/**
 * Record a contract prediction and outcome
 * @param {number} prediction - Predicted probability of success (0-1)
 * @param {boolean} won - Whether the contract was successful
 * @param {string} context - Context/description of the contract
 */
export async function calContractRecord(prediction, won, context) {
  return await invoke('cal_contract_record', { prediction, won, context });
}

/**
 * Get calibrated contract prediction
 * @param {number} rawScore - Raw confidence score (0-1)
 */
export async function calContractPredict(rawScore) {
  return await invoke('cal_contract_predict', { rawScore });
}

/**
 * Get contract benchmark status
 */
export async function calContractStatus() {
  return await invoke('cal_contract_status');
}

/**
 * Get ROC-AUC for contract benchmark
 */
export async function calContractRocAuc() {
  return await invoke('cal_contract_roc_auc');
}

/**
 * Get ECE for contract benchmark
 */
export async function calContractEce() {
  return await invoke('cal_contract_ece');
}

/**
 * Record a learning prediction and outcome
 * @param {number} predictedImprovement - Predicted improvement (-1 to 1)
 * @param {number} actualImprovement - Actual improvement (-1 to 1)
 * @param {string} context - Context/description
 */
export async function calLearningRecord(predictedImprovement, actualImprovement, context) {
  return await invoke('cal_learning_record', { predictedImprovement, actualImprovement, context });
}

/**
 * Get learning benchmark status
 */
export async function calLearningStatus() {
  return await invoke('cal_learning_status');
}

/**
 * Get correlation for learning benchmark
 */
export async function calLearningCorrelation() {
  return await invoke('cal_learning_correlation');
}

/**
 * Get all benchmark summaries
 */
export async function calAllSummaries() {
  return await invoke('cal_all_summaries');
}

/**
 * Check if any benchmark is usable
 */
export async function calAnyUsable() {
  return await invoke('cal_any_usable');
}

/**
 * Get readiness report
 */
export async function calReadinessReport() {
  return await invoke('cal_readiness_report');
}

/**
 * Save all benchmarks to file
 * @param {string} path - File path
 */
export async function calSave(path) {
  return await invoke('cal_save', { path });
}

/**
 * Load all benchmarks from file
 * @param {string} path - File path
 */
export async function calLoad(path) {
  return await invoke('cal_load', { path });
}

/**
 * Export all benchmark data as JSON
 */
export async function calExport() {
  return await invoke('cal_export');
}

// =============================================================================
// GENOTYPE DATA (65th Mind feature matrix)
// =============================================================================

/**
 * Read a genotype JSON file from docs/65th-mind/
 * @param {string} filename - One of the whitelisted filenames
 * @returns {Promise<any>} Parsed JSON
 */
export async function readGenotypeJson(filename) {
  const raw = await invoke('read_genotype_json', { filename });
  return JSON.parse(raw);
}

// =============================================================================
// EMERGENT MIND VISUALIZATION DATA
// =============================================================================

/**
 * Get concept embeddings for visualization
 * Returns array of { id, bigram, embedding: number[64], strength, active }
 */
export async function emergentGetConceptEmbeddings() {
  try {
    return await invoke('emergent_get_concept_embeddings');
  } catch (e) {
    // Fallback: build from list concepts if detailed endpoint unavailable
    console.log('emergent_get_concept_embeddings not available, using fallback');
    return null;
  }
}

/**
 * Get dimension vectors for visualization
 * Returns array of { id, vector: number[256], utility, active }
 */
export async function emergentGetDimensionVectors() {
  try {
    return await invoke('emergent_get_dimension_vectors');
  } catch (e) {
    console.log('emergent_get_dimension_vectors not available, using fallback');
    return null;
  }
}

/**
 * Get connection weights matrix
 * Returns sparse representation: array of { concept_id, dimension_id, weight }
 */
export async function emergentGetConnectionWeights() {
  try {
    return await invoke('emergent_get_connection_weights');
  } catch (e) {
    console.log('emergent_get_connection_weights not available, using fallback');
    return null;
  }
}

/**
 * Get current steering vector
 * Returns { values: number[256], confidence, source }
 */
export async function emergentGetSteeringVector() {
  try {
    return await invoke('emergent_get_steering_vector');
  } catch (e) {
    console.log('emergent_get_steering_vector not available, using fallback');
    return null;
  }
}

/**
 * Subscribe to model updates (returns unlisten function)
 * @param {function} callback - Called with update event data
 */
export async function emergentSubscribeUpdates(callback) {
  try {
    return await listen('emergent-model-update', (event) => {
      callback(event.payload);
    });
  } catch (e) {
    console.log('Event subscription not available');
    return null;
  }
}

// =============================================================================
// CANDLE INFERENCE ENGINE (Rust-native, no Python required)
// =============================================================================

/**
 * Get candle inference engine status
 * @returns {Promise<{available: boolean, model_loaded: boolean, model_info: object|null, device: string}>}
 */
export async function candleStatus() {
  return await invoke('candle_status');
}

/**
 * Load a GGUF model by explicit file paths
 * @param {string} modelPath - Absolute path to .gguf file
 * @param {string} tokenizerPath - Absolute path to tokenizer.json
 * @returns {Promise<{model_id: string, num_layers: number, device: string}>}
 */
export async function candleLoadModel(modelPath, tokenizerPath) {
  return await invoke('candle_load_model', { modelPath, tokenizerPath });
}

/**
 * Load a model by size ID — resolves paths from HuggingFace cache
 * @param {string} modelId - Size ID: "1B", "3B", or "70B"
 * @returns {Promise<{model_id: string, num_layers: number, device: string}>}
 */
export async function candleLoadModelById(modelId) {
  return await invoke('candle_load_model_by_id', { modelId });
}

/**
 * Unload the current model, freeing GPU memory
 */
export async function candleUnloadModel() {
  return await invoke('candle_unload_model');
}

/**
 * Generate a chat completion (non-streaming)
 * @param {Array<{role: string, content: string}>} messages - Chat messages
 * @param {number|null} maxTokens - Max tokens to generate (default 2048)
 * @param {number|null} temperature - Sampling temperature (default 0.7)
 * @param {number|null} topP - Nucleus sampling threshold (default 0.9)
 * @returns {Promise<{text: string, token_count: number, tokens_per_second: number}>}
 */
export async function candleGenerate(messages, maxTokens = null, temperature = null, topP = null) {
  return await invoke('candle_generate', { messages, maxTokens, temperature, topP });
}

/**
 * Generate a streaming chat completion via Tauri events
 *
 * Emits `candle_token` events with { token_id, text } payload for each token.
 * Returns the final GenerationOutput when complete.
 *
 * @param {Array<{role: string, content: string}>} messages - Chat messages
 * @param {function} onToken - Callback({token_id, text}) for each token
 * @param {number|null} maxTokens - Max tokens (default 2048)
 * @param {number|null} temperature - Temperature (default 0.7)
 * @param {number|null} topP - Top-p (default 0.9)
 * @returns {Promise<{text: string, token_count: number, tokens_per_second: number}>}
 */
export async function candleGenerateStream(messages, onToken, maxTokens = null, temperature = null, topP = null) {
  // Set up token listener before invoking
  const unlisten = await listen('candle_token', (event) => {
    if (onToken) onToken(event.payload);
  });

  try {
    const result = await invoke('candle_generate_stream', { messages, maxTokens, temperature, topP });
    return result;
  } finally {
    unlisten();
  }
}

/**
 * List GGUF models available in the HuggingFace cache
 * @returns {Promise<Array<{id: string, name: string, repo: string, gguf_path: string|null, tokenizer_path: string|null, size_label: string, ready: boolean}>>}
 */
export async function candleListModels() {
  return await invoke('candle_list_models');
}

/**
 * Generate a chat completion with per-token signal extraction (non-streaming)
 *
 * Returns text + per-token metrics (entropy, perplexity, confidence).
 *
 * @param {Array<{role: string, content: string}>} messages - Chat messages
 * @param {number|null} maxTokens - Max tokens (default 2048)
 * @param {number|null} temperature - Temperature (default 0.7)
 * @param {number|null} topP - Top-p (default 0.9)
 * @returns {Promise<{text: string, token_count: number, tokens_per_second: number, token_internals: Array, zone_summary: object|null}>}
 */
export async function candleGenerateWithSignals(messages, maxTokens = null, temperature = null, topP = null) {
  return await invoke('candle_generate_with_signals', { messages, maxTokens, temperature, topP });
}

/**
 * Generate streaming with per-token signal extraction via Tauri events
 *
 * Emits `candle_token_signal` events with { token_id, text, entropy, perplexity, confidence, token_idx }.
 * Returns full GenerationWithSignals when complete.
 *
 * @param {Array<{role: string, content: string}>} messages - Chat messages
 * @param {function} onTokenSignal - Callback({token_id, text, entropy, perplexity, confidence, token_idx})
 * @param {number|null} maxTokens - Max tokens (default 2048)
 * @param {number|null} temperature - Temperature (default 0.7)
 * @param {number|null} topP - Top-p (default 0.9)
 * @returns {Promise<{text: string, token_count: number, tokens_per_second: number, token_internals: Array, zone_summary: object|null}>}
 */
export async function candleGenerateStreamWithSignals(messages, onTokenSignal, maxTokens = null, temperature = null, topP = null) {
  const unlisten = await listen('candle_token_signal', (event) => {
    if (onTokenSignal) onTokenSignal(event.payload);
  });

  try {
    const result = await invoke('candle_generate_stream_with_signals', { messages, maxTokens, temperature, topP });
    return result;
  } finally {
    unlisten();
  }
}

// =============================================================================
// KV CACHE
// =============================================================================

export async function kvSystemStatus() {
  return await invoke('kv_system_status');
}

export async function kvLoadMind(mindId) {
  return await invoke('kv_load_mind', { mindId });
}

export async function kvEvictMind(mindId) {
  return await invoke('kv_evict_mind', { mindId });
}

export async function kvListHot() {
  return await invoke('kv_list_hot');
}

export async function kvListWarm() {
  return await invoke('kv_list_warm');
}

export async function kvGetMindInfo(mindId) {
  return await invoke('kv_get_mind_info', { mindId });
}

export async function kvSetBudget(budgetGb) {
  return await invoke('kv_set_budget', { budgetGb });
}

export async function kvSetMaxHot(maxHot) {
  return await invoke('kv_set_max_hot', { maxHot });
}

export async function kvRouterInfo() {
  return await invoke('kv_router_info');
}

export async function kvRouterSave() {
  return await invoke('kv_router_save');
}

export async function kvRouterClear() {
  return await invoke('kv_router_clear');
}

export async function kvClearAll() {
  return await invoke('kv_clear_all');
}

/**
 * Get the neurotransmitter zone configuration for the loaded model
 * @returns {Promise<Array<{name: string, start_layer: number, end_layer: number, neurotransmitter: string, description: string}>>}
 */
export async function candleGetZones() {
  return await invoke('candle_get_zones');
}

/**
 * Load a LoRA adapter onto the candle model (applied on-the-fly, no dequantization)
 * @param {string} adapterPath - Absolute path to .safetensors adapter file
 * @returns {Promise<number>} Number of LoRA pairs applied
 */
export async function candleLoadAdapter(adapterPath) {
  return await invoke('candle_load_adapter', { adapterPath });
}

/**
 * Unload the current LoRA adapter, restoring base model weights
 */
export async function candleUnloadAdapter() {
  return await invoke('candle_unload_adapter');
}

// =============================================================================
// COMPETITION (Signal Predictor Competition)
// =============================================================================

export async function competitionCreate() {
  return await invoke('competition_create');
}

export async function competitionRecord(signalName, predicted, actual, context) {
  return await invoke('competition_record', { signalName, predicted, actual, context });
}

export async function competitionEvaluate() {
  return await invoke('competition_evaluate');
}

export async function competitionReport() {
  return await invoke('competition_report');
}

export async function competitionBest() {
  return await invoke('competition_best');
}

export async function competitionClear() {
  return await invoke('competition_clear');
}

export async function competitionStatus() {
  return await invoke('competition_status');
}

// =============================================================================
// BENCHMARKING (Statistical Benchmarks)
// =============================================================================

export async function benchmarkCreate(name, description = null) {
  return await invoke('benchmark_create', { name, description });
}

export async function benchmarkUpdateInference(id, tokensPerSecond, latencyMs, memoryMb) {
  return await invoke('benchmark_update_inference', { id, tokensPerSecond, latencyMs, memoryMb });
}

export async function benchmarkUpdateLearning(id, daScore, candidateRate, adaptationSpeed) {
  return await invoke('benchmark_update_learning', { id, daScore, candidateRate, adaptationSpeed });
}

export async function benchmarkUpdateSteering(id, coherence, identityStrength) {
  return await invoke('benchmark_update_steering', { id, coherence, identityStrength });
}

export async function benchmarkUpdateMemory(id, kvHitRate, contextRetention, retrievalAccuracy) {
  return await invoke('benchmark_update_memory', { id, kvHitRate, contextRetention, retrievalAccuracy });
}

export async function benchmarkSetWeights(id, weights) {
  return await invoke('benchmark_set_weights', { id, weights });
}

export async function benchmarkFinalize(id) {
  return await invoke('benchmark_finalize', { id });
}

export async function benchmarkGet(id) {
  return await invoke('benchmark_get', { id });
}

export async function benchmarkList(limit = null) {
  return await invoke('benchmark_list', { limit });
}

export async function benchmarkSetBaseline(id) {
  return await invoke('benchmark_set_baseline', { id });
}

export async function benchmarkCompare(currentId, baselineId) {
  return await invoke('benchmark_compare', { currentId, baselineId });
}

export async function benchmarkStats(category = null) {
  return await invoke('benchmark_stats', { category });
}

export async function benchmarkCalculatePercentiles(values) {
  return await invoke('benchmark_calculate_percentiles', { values });
}

export async function benchmarkDetectOutliers(values) {
  return await invoke('benchmark_detect_outliers', { values });
}

export async function benchmarkDelete(id) {
  return await invoke('benchmark_delete', { id });
}

export async function benchmarkClear(beforeDate = null) {
  return await invoke('benchmark_clear', { beforeDate });
}

export async function benchmarkExport() {
  return await invoke('benchmark_export');
}

export async function benchmarkImport(data) {
  return await invoke('benchmark_import', { data });
}

// =============================================================================
// METACOGNITION (Self-Modeling & Epistemic Awareness)
// =============================================================================

export async function metacogEvaluate(response) {
  return await invoke('metacog_evaluate', { response });
}

export async function metacogEvaluateBatch(responses) {
  return await invoke('metacog_evaluate_batch', { responses });
}

export async function metacogGetProbes(category = null) {
  return await invoke('metacog_get_probes', { category });
}

export async function metacogGetAllProbes() {
  return await invoke('metacog_get_all_probes');
}

export async function metacogRunProbes(responses) {
  return await invoke('metacog_run_probes', { responses });
}

export async function metacogLevelColor(level) {
  return await invoke('metacog_level_color', { level });
}

export async function metacogCategoryIcon(category) {
  return await invoke('metacog_category_icon', { category });
}

export async function empiricalInitSession() {
  return await invoke('empirical_init_session');
}

export async function empiricalGetStatus() {
  return await invoke('empirical_get_status');
}

export async function empiricalAddTurn(turnData) {
  return await invoke('empirical_add_turn', { turnData });
}

export async function empiricalCompareTurns() {
  return await invoke('empirical_compare_turns');
}

export async function empiricalGetTurn(turn) {
  return await invoke('empirical_get_turn', { turn });
}

export async function empiricalClearSession() {
  return await invoke('empirical_clear_session');
}

export async function empiricalExportSession() {
  return await invoke('empirical_export_session');
}

// =============================================================================
// CALIBRATED BENCHMARK — Advanced (Contract, Domain, Multiclass, Learning)
// =============================================================================

export async function calContractPrecision(threshold = 0.5) {
  return await invoke('cal_contract_precision', { threshold });
}

export async function calContractRecall(threshold = 0.5) {
  return await invoke('cal_contract_recall', { threshold });
}

export async function calContractF1(threshold = 0.5) {
  return await invoke('cal_contract_f1', { threshold });
}

export async function calContractOptimalThreshold() {
  return await invoke('cal_contract_optimal_threshold');
}

export async function calContractBrierCi() {
  return await invoke('cal_contract_brier_ci');
}

export async function calContractEceCi() {
  return await invoke('cal_contract_ece_ci');
}

export async function calLearningPredict(rawScore) {
  return await invoke('cal_learning_predict', { rawScore });
}

export async function calLearningMae() {
  return await invoke('cal_learning_mae');
}

export async function calDomainCreate(name, classes) {
  return await invoke('cal_domain_create', { name, classes });
}

export async function calDomainList() {
  return await invoke('cal_domain_list');
}

export async function calDomainRecord(name, prediction, won, context) {
  return await invoke('cal_domain_record', { name, prediction, won, context });
}

export async function calDomainPredict(name, rawScore) {
  return await invoke('cal_domain_predict', { name, rawScore });
}

export async function calDomainStatus(name) {
  return await invoke('cal_domain_status', { name });
}

export async function calDomainSetDecay(name, decay) {
  return await invoke('cal_domain_set_decay', { name, decay });
}

export async function calDomainSetMaxHistory(name, maxHistory) {
  return await invoke('cal_domain_set_max_history', { name, maxHistory });
}

export async function calDomainBrierCi(name) {
  return await invoke('cal_domain_brier_ci', { name });
}

export async function calDomainEceCi(name) {
  return await invoke('cal_domain_ece_ci', { name });
}

export async function calMulticlassCreate(name, classes) {
  return await invoke('cal_multiclass_create', { name, classes });
}

export async function calMulticlassList() {
  return await invoke('cal_multiclass_list');
}

export async function calMulticlassRecord(name, probabilities, actual) {
  return await invoke('cal_multiclass_record', { name, probabilities, actual });
}

export async function calMulticlassPredict(name, probabilities) {
  return await invoke('cal_multiclass_predict', { name, probabilities });
}

export async function calMulticlassStatus(name) {
  return await invoke('cal_multiclass_status', { name });
}

export async function calMulticlassLogLoss(name) {
  return await invoke('cal_multiclass_log_loss', { name });
}

export async function calMulticlassAccuracy(name) {
  return await invoke('cal_multiclass_accuracy', { name });
}

// =============================================================================
// TRAINING LOOP — Advanced
// =============================================================================

export async function trainingLoopMetrics() {
  return await invoke('training_loop_metrics');
}

export async function trainingLoopGetProjectionConfig() {
  return await invoke('training_loop_get_projection_config');
}

export async function trainingLoopSetProjectionConfig(config) {
  return await invoke('training_loop_set_projection_config', { config });
}

export async function trainingLoopGetSteering() {
  return await invoke('training_loop_get_steering');
}

export async function trainingLoopGetVarianceFactor() {
  return await invoke('training_loop_get_variance_factor');
}

export async function trainingLoopSetVarianceFactor(factor) {
  return await invoke('training_loop_set_variance_factor', { factor });
}

export async function trainingLoopNewSession(sessionName = null) {
  return await invoke('training_loop_new_session', { sessionName });
}

export async function trainingLoopSessionId() {
  return await invoke('training_loop_session_id');
}

export async function trainingLoopSaveModel() {
  return await invoke('training_loop_save_model');
}

export async function getTrainingWeights() {
  return await invoke('get_training_weights');
}
