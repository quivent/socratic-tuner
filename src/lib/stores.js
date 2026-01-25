/**
 * Svelte stores for application state
 */

import { writable, derived } from 'svelte/store';

// Current view/tab
export const currentView = writable('emergent-mind');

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
  serotonin: 0,
  glutamate: 0
});

// Signal history for visualization
export const signalHistory = writable([]);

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
export const currentGenerationSignals = writable([]); // Real-time per-token signals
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

// Derived stores
export const totalTurns = derived(discourseTurns, $turns => $turns.length);

export const totalDelta = derived(discourseTurns, $turns =>
  $turns.reduce((sum, t) => sum + t.delta, 0)
);

export const avgSignals = derived(discourseTurns, $turns => {
  if ($turns.length === 0) {
    return { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 };
  }

  const sum = $turns.reduce((acc, t) => ({
    dopamine: acc.dopamine + t.signals.dopamine_peak,
    gaba: acc.gaba + t.signals.gaba_mean,
    ne: acc.ne + t.signals.ne_mean,
    ach: acc.ach + t.signals.ach_peak,
    serotonin: acc.serotonin + t.signals.serotonin_score,
    glutamate: acc.glutamate + t.signals.glutamate_mean
  }), { dopamine: 0, gaba: 0, ne: 0, ach: 0, serotonin: 0, glutamate: 0 });

  const n = $turns.length;
  return {
    dopamine: sum.dopamine / n,
    gaba: sum.gaba / n,
    ne: sum.ne / n,
    ach: sum.ach / n,
    serotonin: sum.serotonin / n,
    glutamate: sum.glutamate / n
  };
});
