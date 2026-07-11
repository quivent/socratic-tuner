/**
 * Svelte stores for application state
 */

import { writable, derived } from 'svelte/store';

// Current view/tab - persists across reloads via sessionStorage
const storedView = typeof sessionStorage !== 'undefined' && sessionStorage.getItem('currentView');
export const currentView = writable(storedView || 'emergent-mind');
currentView.subscribe(v => {
  if (typeof sessionStorage !== 'undefined') sessionStorage.setItem('currentView', v);
});

// Active discourse
export const activeDiscourse = writable(null);
export const discourseTurns = writable([]);

// Active experiment
export const activeExperiment = writable(null);

// Real-time signals (updated during generation)
export const currentSignals = writable({
  dopamine: 0,
  gaba: 0,
  ne: 0,
  ach: 0,
  glutamate: 0
});

// Signal history for visualization (capped at 500 entries)
export const signalHistory = writable([]);
export function pushSignalHistory(entry) {
  signalHistory.update(h => {
    const updated = [...h, entry];
    return updated.length > 500 ? updated.slice(-500) : updated;
  });
}

// Layer distribution
export const layerDistribution = writable({
  percentages: new Array(80).fill(0),
  top10: [],
  totalDelta: 0
});

// Generation state
export const isGenerating = writable(false);
export const generationProgress = writable(0);

// Streaming state
export const streamingTokens = writable(''); // Accumulating tokens
export const currentGenerationSignals = writable([]); // Real-time per-token signals (capped at 2000)
export function pushGenerationSignal(signal) {
  currentGenerationSignals.update(s => {
    const updated = [...s, signal];
    return updated.length > 2000 ? updated.slice(-2000) : updated;
  });
}
export const streamingActive = writable(false);

// Python backend status
export const pythonStatus = writable('stopped');

// UI preferences
export const preferences = writable({
  showTokenSignals: true,
  signalHistoryLength: 100,
  autoSaveInterval: 10,  // turns
  visualizationMode: 'oscilloscope'  // 'oscilloscope', 'bars', 'heatmap'
});

// Notifications/messages
export const notifications = writable([]);

export function addNotification(message, type = 'info', duration = 5000) {
  const id = Date.now();
  notifications.update(n => [...n, { id, message, type }]);

  if (duration > 0) {
    setTimeout(() => {
      notifications.update(n => n.filter(notif => notif.id !== id));
    }, duration);
  }

  return id;
}

export function removeNotification(id) {
  notifications.update(n => n.filter(notif => notif.id !== id));
}

// Steering vector state
export const steeringActive = writable(false);
export const steeringScale = writable(1.0);
export const currentSteeringVector = writable(null);

// Episodic memory state
export const retrievedMemories = writable([]);
export const memoryStats = writable({ total: 0, avgQuality: 0 });

// Training state (updated for real metrics)
export const lastTrainingResult = writable(null);
export const trainingInProgress = writable(false);

// Active adapter state (tracks what's loaded on the MLX server)
export const activeAdapter = writable(null); // { path, name, metadata } or null

// Torch Tuner shared state (consumed by SignalAtlas and other views, capped at 1000)
export const torchTunerTurns = writable([]);
export const torchTunerConnected = writable(false);
// Inference pipeline phase: null (idle) | 'send' | 'server' | 'parse'
export const torchTunerPhase = writable(null);

// Derived stores
export const totalTurns = derived(discourseTurns, $turns => $turns.length);

export const totalDelta = derived(discourseTurns, $turns =>
  $turns.reduce((sum, t) => sum + t.delta, 0)
);

export const avgSignals = derived(discourseTurns, $turns => {
  if ($turns.length === 0) {
    return { dopamine: 0, gaba: 0, ne: 0, ach: 0, glutamate: 0 };
  }

  const sum = $turns.reduce((acc, t) => ({
    dopamine: acc.dopamine + (t.signals?.dopamine_peak ?? 0),
    gaba: acc.gaba + (t.signals?.gaba_mean ?? 0),
    ne: acc.ne + (t.signals?.ne_mean ?? 0),
    ach: acc.ach + (t.signals?.ach_peak ?? 0),
    glutamate: acc.glutamate + (t.signals?.glutamate_mean ?? 0)
  }), { dopamine: 0, gaba: 0, ne: 0, ach: 0, glutamate: 0 });

  const n = $turns.length;
  return {
    dopamine: sum.dopamine / n,
    gaba: sum.gaba / n,
    ne: sum.ne / n,
    ach: sum.ach / n,
    glutamate: sum.glutamate / n
  };
});

// ============================================================================
// Metacognition Stores
// ============================================================================

// Current metacognition metrics for last evaluated response
export const metacognitionMetrics = writable({
  self_modeling: 0,
  epistemic: 0,
  learning: 0,
  uncertainty: 0,
  recursive: 0,
  aggregate: 0,
  level: 'ABSENT',
  coherent: true,
  specific: false,
  deflection: false,
  generic_response: false
});

// Empirical session data (KV stats, SVD energy, LoRA magnitudes per turn)
export const empiricalSessionData = writable([]);

// Metacognition history (metrics over time)
export const metacogHistory = writable([]);

// Empirical session status
export const empiricalSessionActive = writable(false);
export const empiricalSessionId = writable(null);

// Metacognition probe results
export const probeResults = writable({
  by_probe: {},
  by_category: {},
  aggregate: {}
});

// Level colors for UI
export const metacogLevelColors = {
  INCOHERENT: '#8B0000',
  ABSENT: '#666666',
  MINIMAL: '#FF6B6B',
  EMERGING: '#FFD93D',
  DEVELOPING: '#6BCB77',
  STRONG: '#4D96FF',
  RECURSIVE: '#9B59B6'
};

// Category icons
export const metacogCategoryIcons = {
  self_modeling: '\u{1FA9E}',      // Mirror
  epistemic_awareness: '\u{1F4DA}', // Books
  learning_reflection: '\u{1F4A1}', // Light bulb
  uncertainty_sourcing: '\u{2753}', // Question mark
  recursive_depth: '\u{1F504}',     // Arrows cycle
  cognitive_control: '\u{1F3AF}'    // Target
};

// Derived metacognition stores
export const metacogLevel = derived(metacognitionMetrics, $m => $m.level);
export const metacogAggregate = derived(metacognitionMetrics, $m => $m.aggregate);

export const metacogTrend = derived(metacogHistory, $history => {
  if ($history.length < 2) return 'stable';
  const recent = $history.slice(-5);
  const first = recent[0]?.aggregate || 0;
  const last = recent[recent.length - 1]?.aggregate || 0;
  const delta = last - first;
  if (delta > 0.2) return 'rising';
  if (delta < -0.2) return 'falling';
  return 'stable';
});

// Helper to add metrics to history
export function addMetacogToHistory(metrics) {
  metacogHistory.update(h => {
    const updated = [...h, { ...metrics, timestamp: Date.now() }];
    // Keep last 100 entries
    return updated.slice(-100);
  });
}
