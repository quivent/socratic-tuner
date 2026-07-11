//! Signal tracking across turns for delta computation
//!
//! Stores previous turn signals and computes deltas between consecutive turns.

use crate::python::AggregatedSignals;
use std::collections::HashMap;
use std::sync::Mutex;

/// Per-discourse signal tracking
pub struct SignalTracker {
    /// Map from discourse_id to previous aggregated signals
    previous_signals: Mutex<HashMap<String, AggregatedSignals>>,
}

impl SignalTracker {
    pub fn new() -> Self {
        Self {
            previous_signals: Mutex::new(HashMap::new()),
        }
    }

    /// Store signals for a discourse
    pub fn store_signals(&self, discourse_id: &str, signals: AggregatedSignals) {
        if let Ok(mut guard) = self.previous_signals.lock() {
            guard.insert(discourse_id.to_string(), signals);
        }
    }

    /// Get previous signals for a discourse
    pub fn get_previous(&self, discourse_id: &str) -> Option<AggregatedSignals> {
        self.previous_signals
            .lock()
            .ok()
            .and_then(|guard| guard.get(discourse_id).cloned())
    }

    /// Compute deltas between current and previous signals
    pub fn compute_deltas(&self, discourse_id: &str, current: &AggregatedSignals) -> SignalDeltas {
        if let Some(prev) = self.get_previous(discourse_id) {
            SignalDeltas {
                gaba_delta: current.gaba_mean - prev.gaba_mean,
                dopamine_delta: current.dopamine_peak - prev.dopamine_peak,
                ne_delta: current.ne_mean - prev.ne_mean,
                ach_delta: current.ach_peak - prev.ach_peak,
                glutamate_delta: current.glutamate_mean - prev.glutamate_mean,
                serotonin_delta: current.serotonin_score - prev.serotonin_score,
                consolidation_weight_delta: current.consolidation_weight
                    - prev.consolidation_weight,
            }
        } else {
            // First turn - no deltas
            SignalDeltas::zero()
        }
    }

    /// Clear signals for a discourse
    pub fn clear_discourse(&self, discourse_id: &str) {
        if let Ok(mut guard) = self.previous_signals.lock() {
            guard.remove(discourse_id);
        }
    }

    /// Number of tracked discourses
    pub fn discourse_count(&self) -> usize {
        self.previous_signals.lock().map(|g| g.len()).unwrap_or(0)
    }

    /// Clear all signals
    pub fn clear_all(&self) {
        if let Ok(mut guard) = self.previous_signals.lock() {
            guard.clear();
        }
    }
}

impl Default for SignalTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Signal deltas between consecutive turns
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SignalDeltas {
    pub gaba_delta: f64,
    pub dopamine_delta: f64,
    pub ne_delta: f64,
    pub ach_delta: f64,
    pub glutamate_delta: f64,
    pub serotonin_delta: f64,
    pub consolidation_weight_delta: f64,
}

impl SignalDeltas {
    pub fn zero() -> Self {
        Self {
            gaba_delta: 0.0,
            dopamine_delta: 0.0,
            ne_delta: 0.0,
            ach_delta: 0.0,
            glutamate_delta: 0.0,
            serotonin_delta: 0.0,
            consolidation_weight_delta: 0.0,
        }
    }

    /// Compute improvement/degradation trajectory
    /// Positive = improving, Negative = degrading
    pub fn trajectory_score(&self) -> f64 {
        // Dopamine increase and GABA decrease (consolidation) are good
        // NE and ACh increase are good
        // Serotonin increase (stability) is good
        self.dopamine_delta + self.ne_delta + self.ach_delta + self.serotonin_delta
            - self.gaba_delta.abs() // GABA decrease is good
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signal_tracker() {
        let tracker = SignalTracker::new();

        let signals1 = AggregatedSignals {
            gaba_mean: 0.5,
            dopamine_peak: 0.3,
            ne_mean: 0.4,
            ach_peak: 0.6,
            glutamate_mean: 0.7,
            serotonin_score: 0.5,
            consolidation_weight: 0.8,
        };

        let signals2 = AggregatedSignals {
            gaba_mean: 0.3,
            dopamine_peak: 0.6,
            ne_mean: 0.5,
            ach_peak: 0.7,
            glutamate_mean: 0.8,
            serotonin_score: 0.6,
            consolidation_weight: 0.9,
        };

        tracker.store_signals("discourse1", signals1.clone());
        let deltas = tracker.compute_deltas("discourse1", &signals2);

        assert_eq!(deltas.gaba_delta, -0.2);
        assert_eq!(deltas.dopamine_delta, 0.3);
        assert!(deltas.trajectory_score() > 0.0); // Improving
    }

    #[test]
    fn test_first_turn_zero_deltas() {
        let tracker = SignalTracker::new();

        let signals = AggregatedSignals {
            gaba_mean: 0.5,
            dopamine_peak: 0.3,
            ne_mean: 0.4,
            ach_peak: 0.6,
            glutamate_mean: 0.7,
            serotonin_score: 0.5,
            consolidation_weight: 0.8,
        };

        let deltas = tracker.compute_deltas("discourse1", &signals);
        assert_eq!(deltas.gaba_delta, 0.0);
        assert_eq!(deltas.trajectory_score(), 0.0);
    }
}
