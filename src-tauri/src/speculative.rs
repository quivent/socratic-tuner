//! Speculative decoding support for dopamine-like learning signals
//!
//! Uses a small draft model and large target model to generate:
//! - Rejection patterns as surprise signals
//! - KL divergence as dopamine analog
//! - Acceptance rate as stability/confidence measure
//!
//! Based on the principle that the mismatch between draft and target predictions
//! represents a learning opportunity - the model was "wrong" and needs to adjust.

use serde::{Deserialize, Serialize};

/// Statistics from a single speculative decoding generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeculativeStats {
    /// Token IDs drafted by the small model
    pub draft_tokens: Vec<u32>,

    /// Token IDs accepted by the target model
    pub accepted_tokens: Vec<u32>,

    /// Positions where draft was rejected (0-indexed)
    pub rejection_positions: Vec<usize>,

    /// Overall acceptance rate (0.0 to 1.0)
    pub acceptance_rate: f64,

    /// KL divergence D_KL(draft || target) at each position
    /// High KL = draft was very wrong = high surprise = high DA
    pub kl_divergences: Vec<f64>,

    /// Maximum probability assigned by draft model at each position
    pub draft_confidences: Vec<f64>,

    /// Maximum probability assigned by target model at each position
    pub target_confidences: Vec<f64>,

    /// Number of tokens drafted before verification
    pub speculation_length: usize,

    /// Total tokens generated (draft + target)
    pub total_tokens: usize,
}

impl SpeculativeStats {
    /// Create empty stats
    pub fn empty() -> Self {
        Self {
            draft_tokens: Vec::new(),
            accepted_tokens: Vec::new(),
            rejection_positions: Vec::new(),
            acceptance_rate: 0.0,
            kl_divergences: Vec::new(),
            draft_confidences: Vec::new(),
            target_confidences: Vec::new(),
            speculation_length: 0,
            total_tokens: 0,
        }
    }

    /// Create from raw data
    pub fn new(
        draft_tokens: Vec<u32>,
        accepted_tokens: Vec<u32>,
        kl_divergences: Vec<f64>,
        draft_confidences: Vec<f64>,
        target_confidences: Vec<f64>,
        speculation_length: usize,
    ) -> Self {
        // Find rejection positions
        let mut rejection_positions = Vec::new();
        for (i, (&draft, &accepted)) in draft_tokens.iter().zip(accepted_tokens.iter()).enumerate()
        {
            if draft != accepted {
                rejection_positions.push(i);
            }
        }

        let acceptance_rate = if draft_tokens.is_empty() {
            0.0
        } else {
            1.0 - (rejection_positions.len() as f64 / draft_tokens.len() as f64)
        };

        let total_tokens = accepted_tokens.len();

        Self {
            draft_tokens,
            accepted_tokens,
            rejection_positions,
            acceptance_rate,
            kl_divergences,
            draft_confidences,
            target_confidences,
            speculation_length,
            total_tokens,
        }
    }
}

/// Derived learning signals from speculative decoding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeculativeSignals {
    /// Mean KL divergence across all positions (dopamine analog)
    /// High = draft model was surprised by target = learning opportunity
    pub mean_kl_divergence: f64,

    /// Peak KL divergence (maximum surprise)
    pub peak_kl_divergence: f64,

    /// Rejection rate (1 - acceptance_rate)
    /// High = many corrections needed = high learning signal
    pub rejection_rate: f64,

    /// Longest streak of accepted tokens (confidence/stability measure)
    /// High = model is stable/confident
    pub max_acceptance_streak: usize,

    /// Mean acceptance streak
    pub mean_acceptance_streak: f64,

    /// Confidence delta: mean(target_conf - draft_conf)
    /// Positive = target was more confident than draft
    pub confidence_delta: f64,

    /// Per-position learning weights (KL divergence normalized)
    /// Use these to weight gradient updates
    pub position_weights: Vec<f64>,

    /// Binary mask: 1 at rejection positions, 0 at acceptance
    /// Use this to focus learning on failed predictions
    pub rejection_mask: Vec<f64>,
}

impl SpeculativeSignals {
    /// Compute from raw statistics
    pub fn from_stats(stats: &SpeculativeStats) -> Self {
        if stats.kl_divergences.is_empty() {
            return Self::empty();
        }

        // KL divergence metrics
        let mean_kl_divergence =
            stats.kl_divergences.iter().sum::<f64>() / stats.kl_divergences.len() as f64;
        let peak_kl_divergence = stats
            .kl_divergences
            .iter()
            .cloned()
            .fold(f64::NEG_INFINITY, f64::max);

        // Rejection rate
        let rejection_rate = 1.0 - stats.acceptance_rate;

        // Acceptance streaks
        let (max_streak, mean_streak) =
            compute_acceptance_streaks(&stats.rejection_positions, stats.draft_tokens.len());

        // Confidence delta
        let confidence_delta = if stats.draft_confidences.len() == stats.target_confidences.len() {
            let sum: f64 = stats
                .draft_confidences
                .iter()
                .zip(stats.target_confidences.iter())
                .map(|(d, t)| t - d)
                .sum();
            sum / stats.draft_confidences.len() as f64
        } else {
            0.0
        };

        // Position weights (normalized KL divergences)
        let max_kl = peak_kl_divergence.max(1e-8); // Avoid division by zero
        let position_weights: Vec<f64> =
            stats.kl_divergences.iter().map(|&kl| kl / max_kl).collect();

        // Rejection mask
        let mut rejection_mask = vec![0.0; stats.draft_tokens.len()];
        for &pos in &stats.rejection_positions {
            if pos < rejection_mask.len() {
                rejection_mask[pos] = 1.0;
            }
        }

        Self {
            mean_kl_divergence,
            peak_kl_divergence,
            rejection_rate,
            max_acceptance_streak: max_streak,
            mean_acceptance_streak: mean_streak,
            confidence_delta,
            position_weights,
            rejection_mask,
        }
    }

    /// Create empty signals
    pub fn empty() -> Self {
        Self {
            mean_kl_divergence: 0.0,
            peak_kl_divergence: 0.0,
            rejection_rate: 0.0,
            max_acceptance_streak: 0,
            mean_acceptance_streak: 0.0,
            confidence_delta: 0.0,
            position_weights: Vec::new(),
            rejection_mask: Vec::new(),
        }
    }
}

/// Compute acceptance streak statistics
fn compute_acceptance_streaks(rejection_positions: &[usize], total_len: usize) -> (usize, f64) {
    if rejection_positions.is_empty() {
        return (total_len, total_len as f64);
    }

    let mut streaks = Vec::new();
    let mut last_rejection = 0;

    for &pos in rejection_positions {
        if pos > last_rejection {
            streaks.push(pos - last_rejection);
        }
        last_rejection = pos + 1;
    }

    // Final streak
    if last_rejection < total_len {
        streaks.push(total_len - last_rejection);
    }

    if streaks.is_empty() {
        return (0, 0.0);
    }

    let max_streak = streaks.iter().max().copied().unwrap_or(0);
    let mean_streak = streaks.iter().sum::<usize>() as f64 / streaks.len() as f64;

    (max_streak, mean_streak)
}

/// Configuration for speculative decoding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeculativeConfig {
    /// Whether speculative decoding is enabled
    pub enabled: bool,

    /// Draft model identifier ("1B", "3B")
    pub draft_model: String,

    /// Target model identifier ("3B", "70B")
    pub target_model: String,

    /// Number of tokens to draft before verification
    pub speculation_length: usize,

    /// Minimum KL divergence to consider as "learning signal"
    /// Below this threshold, no learning weight is applied
    pub kl_threshold: f64,

    /// Whether to use KL divergence as DA signal in V8
    pub use_kl_as_dopamine: bool,

    /// Whether to mask learning to rejection positions only
    pub focus_on_rejections: bool,
}

impl Default for SpeculativeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            draft_model: "1B".to_string(),
            target_model: "3B".to_string(),
            speculation_length: 5,
            kl_threshold: 0.01,
            use_kl_as_dopamine: true,
            focus_on_rejections: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_acceptance_streaks() {
        let rejections = vec![2, 5, 6];
        let (max, mean) = compute_acceptance_streaks(&rejections, 10);

        // Streaks: [2, 2, 3] -> positions 0-1, 3-4, 7-9
        // Mean: 7/3 ≈ 2.333
        assert_eq!(max, 3);
        assert!((mean - 2.333).abs() < 0.01);
    }

    #[test]
    fn test_speculative_stats() {
        let draft = vec![1, 2, 3, 4, 5];
        let accepted = vec![1, 2, 99, 4, 5]; // Position 2 rejected
        let kl = vec![0.01, 0.02, 0.8, 0.03, 0.01];
        let draft_conf = vec![0.9, 0.8, 0.7, 0.85, 0.9];
        let target_conf = vec![0.95, 0.85, 0.95, 0.9, 0.92];

        let stats = SpeculativeStats::new(draft, accepted, kl, draft_conf, target_conf, 5);

        assert_eq!(stats.rejection_positions, vec![2]);
        assert_eq!(stats.acceptance_rate, 0.8);

        let signals = SpeculativeSignals::from_stats(&stats);
        assert!((signals.rejection_rate - 0.2).abs() < 0.0001);
        assert!(signals.mean_kl_divergence > 0.0);
        assert_eq!(signals.rejection_mask[2], 1.0);
        assert_eq!(signals.rejection_mask[0], 0.0);
    }

    #[test]
    fn test_empty_stats() {
        let stats = SpeculativeStats::empty();
        let signals = SpeculativeSignals::from_stats(&stats);

        assert_eq!(signals.mean_kl_divergence, 0.0);
        assert_eq!(signals.rejection_rate, 0.0);
    }
}
