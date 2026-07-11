/**
 * Torch Tuner API — invoke wrappers for all Tauri torch-tuner commands.
 */

import { invoke } from './invoke.js';

export async function ttProbe(url) {
  return invoke('tt_probe', { url });
}

export async function ttConnect() {
  return invoke('tt_connect');
}

export async function ttAsk(question) {
  return invoke('tt_ask', { question });
}

export async function ttGetSignals() {
  return invoke('tt_get_signals');
}

export async function ttGetLayers(turnIdx = null) {
  return invoke('tt_get_layers', { turnIdx });
}

export async function ttGetStatus() {
  return invoke('tt_get_status');
}

export async function ttTrain() {
  return invoke('tt_train');
}

export async function ttSteer(apply = false, scale = null) {
  return invoke('tt_steer', { apply, scale });
}

export async function ttLoadAdapter(adapterPath) {
  return invoke('tt_load_adapter', { adapterPath });
}

export async function ttSaveSession() {
  return invoke('tt_save_session');
}

export async function ttSetThreshold(threshold) {
  return invoke('tt_set_threshold', { threshold });
}

export async function ttSetServerUrl(url) {
  return invoke('tt_set_server_url', { url });
}

export async function ttGetServerUrl() {
  return invoke('tt_get_server_url');
}

export async function ttImportConductDeployment() {
  return invoke('tt_import_conduct_deployment');
}

export async function ttGetTrainingConfig() {
  return invoke('tt_get_training_config');
}

export async function ttSetTrainingConfig(config) {
  return invoke('tt_set_training_config', { config });
}

export async function ttSetAutoTrain(enabled, turnThreshold = null) {
  return invoke('tt_set_auto_train', { enabled, turnThreshold });
}

export async function ttGetAutoTrain() {
  return invoke('tt_get_auto_train');
}

// ── Adapter management ──────────────────────────────────────────────

export async function ttGetAdapter() {
  return invoke('tt_get_adapter');
}

export async function ttUnloadAdapter() {
  return invoke('tt_unload_adapter');
}

export async function ttMergeAdapter() {
  return invoke('tt_merge_adapter');
}

// ── Steering management ─────────────────────────────────────────────

export async function ttSteeringStatus() {
  return invoke('tt_steering_status');
}

export async function ttRemoveSteering() {
  return invoke('tt_remove_steering');
}

// ── Session management ──────────────────────────────────────────────

export async function ttListSessions() {
  return invoke('tt_list_sessions');
}

export async function ttClearSession(sessionId = null) {
  return invoke('tt_clear_session', { sessionId });
}

// ── Session reset ──────────────────────────────────────────────────

export async function ttReset() {
  return invoke('tt_reset');
}

// ── Embeddings & internals ──────────────────────────────────────────

export async function ttEmbeddings(text, layer = null) {
  return invoke('tt_embeddings', { text, layer });
}

export async function ttGenerationInternals() {
  return invoke('tt_generation_internals');
}

// ── DA config (statistical thresholding) ────────────────────────────

export async function ttGetDaConfig() {
  return invoke('tt_get_da_config');
}

export async function ttSetDaConfig(config) {
  return invoke('tt_set_da_config', { config });
}

export async function ttPreviewDa(config) {
  return invoke('tt_preview_da', { config });
}

export async function ttRecomputeDa() {
  return invoke('tt_recompute_da');
}

// ── Zone configuration ───────────────────────────────────────────

export async function ttGetZones() {
  return invoke('tt_get_zones');
}

export async function ttSetZones(zones) {
  return invoke('tt_set_zones', { zones });
}

// Signal extraction config
export async function ttGetSignalConfig() {
  return invoke('tt_get_signal_config');
}

export async function ttSetSignalConfig(config) {
  return invoke('tt_set_signal_config', { config });
}

export async function ttSetSignalLevel(level) {
  return invoke('tt_set_signal_level', { level });
}

// ── Extraction depth (cascade depth axis) ─────────────────────────
export async function ttSetExtractionDepth(depth) { return invoke('tt_set_extraction_depth', { depth }); }
export async function ttGetExtractionDepth() { return invoke('tt_get_extraction_depth'); }

// ── Saved session management ──────────────────────────────────────

export async function ttListSavedSessions() {
  return invoke('tt_list_saved_sessions');
}

export async function ttLoadSavedSession(filename) {
  return invoke('tt_load_saved_session', { filename });
}

export async function ttGetAllTurns() {
  return invoke('tt_get_all_turns');
}

export async function ttDeleteSavedSession(filename) {
  return invoke('tt_delete_saved_session', { filename });
}

// ── Signal packet storage ─────────────────────────────────────────────
export async function ttListPacketSessions() { return invoke('tt_list_packet_sessions'); }
export async function ttListPackets(sessionId) { return invoke('tt_list_packets', { sessionId }); }
export async function ttLoadPacket(sessionId, turnIdx) { return invoke('tt_load_packet', { sessionId, turnIdx }); }
