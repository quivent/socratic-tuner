//! Signal extraction from inference activations
//!
//! Provides neurotransmitter zone definitions, per-token metrics, and
//! zone-aggregated statistics matching the MLX fork's internals.py output.
//!
//! Two extraction levels:
//!   1. **Logit-level** — entropy, perplexity, confidence from output distribution
//!   2. **Layer-level** — per-layer KV stats aggregated into NT zones
//!      (requires `forward_with_activations` from forked candle-transformers)

use candle_core::{DType, Tensor};
use serde::{Deserialize, Serialize};

// ZONE DEFINITIONS

/// Neurotransmitter zone configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneConfig {
    pub name: String,
    pub start_layer: usize,
    pub end_layer: usize,
    pub neurotransmitter: String,
    pub description: String,
}

/// Get default zone configuration based on model layer count.
///
/// Matches the Python `internals.py` zone mapping exactly:
/// - 80-layer (70B): GLU 0-10, GABA 10-20, ACh 20-50, NE 50-70, DA 70-80
/// - 32-layer (1B/8B): GLU 0-4, GABA 4-8, ACh 8-20, NE 20-28, DA 28-32
/// - Other: proportional scaling from 80-layer layout
pub fn get_default_zones(num_layers: usize) -> Vec<ZoneConfig> {
    if num_layers >= 80 {
        vec![
            ZoneConfig {
                name: "GLU".into(),
                start_layer: 0,
                end_layer: 10,
                neurotransmitter: "glutamate".into(),
                description: "Encoding/activation strength".into(),
            },
            ZoneConfig {
                name: "GABA".into(),
                start_layer: 10,
                end_layer: 20,
                neurotransmitter: "gaba".into(),
                description: "Inhibition/consolidation gate".into(),
            },
            ZoneConfig {
                name: "ACh".into(),
                start_layer: 20,
                end_layer: 50,
                neurotransmitter: "acetylcholine".into(),
                description: "Attention/retrieval focus".into(),
            },
            ZoneConfig {
                name: "NE".into(),
                start_layer: 50,
                end_layer: 70,
                neurotransmitter: "norepinephrine".into(),
                description: "Amplification/focus".into(),
            },
            ZoneConfig {
                name: "DA".into(),
                start_layer: 70,
                end_layer: 80,
                neurotransmitter: "dopamine".into(),
                description: "Reward/improvement signal".into(),
            },
        ]
    } else if num_layers >= 32 {
        vec![
            ZoneConfig {
                name: "GLU".into(),
                start_layer: 0,
                end_layer: 4,
                neurotransmitter: "glutamate".into(),
                description: "Encoding".into(),
            },
            ZoneConfig {
                name: "GABA".into(),
                start_layer: 4,
                end_layer: 8,
                neurotransmitter: "gaba".into(),
                description: "Consolidation".into(),
            },
            ZoneConfig {
                name: "ACh".into(),
                start_layer: 8,
                end_layer: 20,
                neurotransmitter: "acetylcholine".into(),
                description: "Attention".into(),
            },
            ZoneConfig {
                name: "NE".into(),
                start_layer: 20,
                end_layer: 28,
                neurotransmitter: "norepinephrine".into(),
                description: "Amplification".into(),
            },
            ZoneConfig {
                name: "DA".into(),
                start_layer: 28,
                end_layer: 32,
                neurotransmitter: "dopamine".into(),
                description: "Reward".into(),
            },
        ]
    } else {
        // Proportional scaling for smaller models
        let scale = num_layers as f64 / 80.0;
        vec![
            ZoneConfig {
                name: "GLU".into(),
                start_layer: 0,
                end_layer: (10.0 * scale) as usize,
                neurotransmitter: "glutamate".into(),
                description: "Encoding".into(),
            },
            ZoneConfig {
                name: "GABA".into(),
                start_layer: (10.0 * scale) as usize,
                end_layer: (20.0 * scale) as usize,
                neurotransmitter: "gaba".into(),
                description: "Consolidation".into(),
            },
            ZoneConfig {
                name: "ACh".into(),
                start_layer: (20.0 * scale) as usize,
                end_layer: (50.0 * scale) as usize,
                neurotransmitter: "acetylcholine".into(),
                description: "Attention".into(),
            },
            ZoneConfig {
                name: "NE".into(),
                start_layer: (50.0 * scale) as usize,
                end_layer: (70.0 * scale) as usize,
                neurotransmitter: "norepinephrine".into(),
                description: "Amplification".into(),
            },
            ZoneConfig {
                name: "DA".into(),
                start_layer: (70.0 * scale) as usize,
                end_layer: num_layers,
                neurotransmitter: "dopamine".into(),
                description: "Reward".into(),
            },
        ]
    }
}

// DATA STRUCTURES (match Python internals.py / frontend expectations)

/// Per-layer activation statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerStatistics {
    pub layer_idx: usize,
    pub mean_abs_k: f64,
    pub mean_abs_v: f64,
    pub max_abs: f64,
    pub std_dev: f64,
    pub sparsity: f64,
}

/// Aggregated statistics for a neurotransmitter zone
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneStatistics {
    pub zone_name: String,
    pub start_layer: usize,
    pub end_layer: usize,
    pub mean_abs: f64,
    pub max_abs: f64,
    pub delta: f64,
    pub sparsity: f64,
}

/// Complete internal state for a single generated token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenInternals {
    pub token_idx: usize,
    pub token_id: u32,
    pub text: String,

    // Logit-derived metrics (always available)
    pub entropy: f64,
    pub perplexity: f64,
    pub confidence: f64,

    // Per-layer stats (requires activation capture)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_stats: Option<Vec<LayerStatistics>>,

    // Zone-aggregated stats (requires activation capture)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_stats: Option<Vec<ZoneStatistics>>,

    // Generation performance
    pub generation_time_ms: f64,
}

/// Summary of neurotransmitter signals for a full generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneSummary {
    pub glu: f64,
    pub gaba: f64,
    pub ach: f64,
    pub ne: f64,
    pub da: f64,
}

/// Complete generation output with signal data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationWithSignals {
    pub text: String,
    pub token_count: usize,
    pub tokens_per_second: f64,
    pub token_internals: Vec<TokenInternals>,
    pub zone_summary: Option<ZoneSummary>,
}

// LOGIT METRICS (works with any model — no activation capture needed)

/// Compute entropy, perplexity, and confidence from logits tensor.
///
/// Matches the Python `compute_logit_metrics()` in internals.py:
///   entropy = -sum(p * log(p))
///   perplexity = exp(entropy)
///   confidence = max(p)
pub fn compute_logit_metrics(logits: &Tensor) -> Result<(f64, f64, f64), candle_core::Error> {
    // Ensure f32 for numerical stability
    let logits = logits.to_dtype(DType::F32)?;
    let logits_vec: Vec<f32> = logits.flatten_all()?.to_vec1()?;

    if logits_vec.is_empty() {
        return Ok((0.0, 1.0, 0.0));
    }

    // Softmax
    let max_logit = logits_vec.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let exp_logits: Vec<f64> = logits_vec.iter().map(|&x| ((x - max_logit) as f64).exp()).collect();
    let sum_exp: f64 = exp_logits.iter().sum();
    let probs: Vec<f64> = exp_logits.iter().map(|&e| e / sum_exp).collect();

    // Entropy: -sum(p * log(p))
    let entropy: f64 = probs
        .iter()
        .filter(|&&p| p > 1e-10)
        .map(|&p| -p * p.ln())
        .sum();

    // Perplexity: exp(entropy)
    let perplexity = entropy.exp();

    // Confidence: max(softmax(logits))
    let confidence = probs.iter().cloned().fold(0.0f64, f64::max);

    Ok((entropy, perplexity, confidence))
}

// LAYER STATISTICS COMPUTATION

/// Compute statistics for a single layer's activation tensor.
///
/// This takes a residual stream tensor [batch, seq_len, hidden_dim] and computes
/// the same statistics as the Python `compute_layer_statistics()`.
pub fn compute_layer_stats(
    activation: &Tensor,
    layer_idx: usize,
) -> Result<LayerStatistics, candle_core::Error> {
    let activation = activation.to_dtype(DType::F32)?;
    let flat = activation.flatten_all()?;
    let values: Vec<f32> = flat.to_vec1()?;

    if values.is_empty() {
        return Ok(LayerStatistics {
            layer_idx,
            mean_abs_k: 0.0,
            mean_abs_v: 0.0,
            max_abs: 0.0,
            std_dev: 0.0,
            sparsity: 0.0,
        });
    }

    let n = values.len() as f64;

    // Mean absolute value (used for both k and v since we have residual stream)
    let mean_abs: f64 = values.iter().map(|v| v.abs() as f64).sum::<f64>() / n;

    // Max absolute value
    let max_abs: f64 = values
        .iter()
        .map(|v| v.abs() as f64)
        .fold(0.0f64, f64::max);

    // Standard deviation
    let mean: f64 = values.iter().map(|&v| v as f64).sum::<f64>() / n;
    let variance: f64 = values.iter().map(|&v| {
        let d = (v as f64) - mean;
        d * d
    }).sum::<f64>() / n;
    let std_dev = variance.sqrt();

    // Sparsity: fraction of near-zero values (|v| < 0.01)
    let near_zero = values.iter().filter(|v| v.abs() < 0.01).count() as f64;
    let sparsity = near_zero / n;

    Ok(LayerStatistics {
        layer_idx,
        mean_abs_k: mean_abs,
        mean_abs_v: mean_abs,
        max_abs,
        std_dev,
        sparsity,
    })
}

/// Aggregate layer statistics into neurotransmitter zones.
///
/// Matches `compute_zone_statistics()` from Python internals.py.
pub fn compute_zone_statistics(
    layer_stats: &[LayerStatistics],
    zones: &[ZoneConfig],
    prev_zone_stats: Option<&[ZoneStatistics]>,
) -> Vec<ZoneStatistics> {
    zones
        .iter()
        .enumerate()
        .map(|(i, zone)| {
            let zone_layers: Vec<&LayerStatistics> = layer_stats
                .iter()
                .filter(|s| s.layer_idx >= zone.start_layer && s.layer_idx < zone.end_layer)
                .collect();

            if zone_layers.is_empty() {
                return ZoneStatistics {
                    zone_name: zone.name.clone(),
                    start_layer: zone.start_layer,
                    end_layer: zone.end_layer,
                    mean_abs: 0.0,
                    max_abs: 0.0,
                    delta: 0.0,
                    sparsity: 0.0,
                };
            }

            let n = zone_layers.len() as f64;
            let mean_abs =
                zone_layers.iter().map(|s| s.mean_abs_v).sum::<f64>() / n;
            let max_abs = zone_layers
                .iter()
                .map(|s| s.max_abs)
                .fold(0.0f64, f64::max);
            let sparsity =
                zone_layers.iter().map(|s| s.sparsity).sum::<f64>() / n;

            let delta = prev_zone_stats
                .and_then(|prev| prev.get(i))
                .map(|prev| mean_abs - prev.mean_abs)
                .unwrap_or(0.0);

            ZoneStatistics {
                zone_name: zone.name.clone(),
                start_layer: zone.start_layer,
                end_layer: zone.end_layer,
                mean_abs,
                max_abs,
                delta,
                sparsity,
            }
        })
        .collect()
}

/// Build a ZoneSummary from zone statistics (matches frontend expectations)
pub fn zone_summary_from_stats(zone_stats: &[ZoneStatistics]) -> ZoneSummary {
    let get = |name: &str| -> f64 {
        zone_stats
            .iter()
            .find(|z| z.zone_name == name)
            .map(|z| z.mean_abs)
            .unwrap_or(0.0)
    };

    ZoneSummary {
        glu: get("GLU"),
        gaba: get("GABA"),
        ach: get("ACh"),
        ne: get("NE"),
        da: get("DA"),
    }
}

// SIGNAL EXTRACTOR (stateful, tracks deltas across tokens)

/// Stateful signal extractor that tracks zone deltas across tokens.
pub struct SignalExtractor {
    zones: Vec<ZoneConfig>,
    prev_zone_stats: Option<Vec<ZoneStatistics>>,
}

impl SignalExtractor {
    /// Create a new extractor for a model with the given number of layers.
    pub fn new(num_layers: usize) -> Self {
        Self {
            zones: get_default_zones(num_layers),
            prev_zone_stats: None,
        }
    }

    /// Extract logit-level metrics for a single token.
    ///
    /// This works with ANY candle model — doesn't need activation capture.
    pub fn extract_logit_metrics(
        &self,
        token_idx: usize,
        token_id: u32,
        text: &str,
        logits: &Tensor,
    ) -> Result<TokenInternals, candle_core::Error> {
        let start = std::time::Instant::now();
        let (entropy, perplexity, confidence) = compute_logit_metrics(logits)?;

        Ok(TokenInternals {
            token_idx,
            token_id,
            text: text.to_string(),
            entropy,
            perplexity,
            confidence,
            layer_stats: None,
            zone_stats: None,
            generation_time_ms: start.elapsed().as_secs_f64() * 1000.0,
        })
    }

    /// Extract full metrics including per-layer activation stats.
    ///
    /// `activations` is a Vec of per-layer residual stream tensors,
    /// one per transformer layer, shape [batch, seq_len, hidden_dim].
    pub fn extract_full(
        &mut self,
        token_idx: usize,
        token_id: u32,
        text: &str,
        logits: &Tensor,
        activations: &[Tensor],
    ) -> Result<TokenInternals, candle_core::Error> {
        let start = std::time::Instant::now();
        let (entropy, perplexity, confidence) = compute_logit_metrics(logits)?;

        // Compute per-layer stats
        let layer_stats: Vec<LayerStatistics> = activations
            .iter()
            .enumerate()
            .map(|(i, act)| compute_layer_stats(act, i))
            .collect::<Result<Vec<_>, _>>()?;

        // Compute zone stats with delta tracking
        let zone_stats = compute_zone_statistics(
            &layer_stats,
            &self.zones,
            self.prev_zone_stats.as_deref(),
        );

        // Update state for next token's delta computation
        self.prev_zone_stats = Some(zone_stats.clone());

        Ok(TokenInternals {
            token_idx,
            token_id,
            text: text.to_string(),
            entropy,
            perplexity,
            confidence,
            layer_stats: Some(layer_stats),
            zone_stats: Some(zone_stats),
            generation_time_ms: start.elapsed().as_secs_f64() * 1000.0,
        })
    }

    /// Reset state between generations
    pub fn reset(&mut self) {
        self.prev_zone_stats = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use candle_core::Device;

    #[test]
    fn test_zone_config_80_layers() {
        let zones = get_default_zones(80);
        assert_eq!(zones.len(), 5);
        assert_eq!(zones[0].name, "GLU");
        assert_eq!(zones[0].start_layer, 0);
        assert_eq!(zones[0].end_layer, 10);
        assert_eq!(zones[4].name, "DA");
        assert_eq!(zones[4].start_layer, 70);
        assert_eq!(zones[4].end_layer, 80);
    }

    #[test]
    fn test_zone_config_32_layers() {
        let zones = get_default_zones(32);
        assert_eq!(zones.len(), 5);
        assert_eq!(zones[0].end_layer, 4);
        assert_eq!(zones[4].start_layer, 28);
        assert_eq!(zones[4].end_layer, 32);
    }

    #[test]
    fn test_zone_config_16_layers() {
        let zones = get_default_zones(16);
        assert_eq!(zones.len(), 5);
        // Proportional: 16/80 = 0.2 scale
        assert_eq!(zones[0].end_layer, 2);   // 10 * 0.2
        assert_eq!(zones[4].start_layer, 14); // 70 * 0.2
        assert_eq!(zones[4].end_layer, 16);
    }

    #[test]
    fn test_logit_metrics() {
        // Uniform distribution over 4 tokens → entropy = ln(4) ≈ 1.386
        let logits = Tensor::new(&[0.0f32, 0.0, 0.0, 0.0], &Device::Cpu).unwrap();
        let (entropy, perplexity, confidence) = compute_logit_metrics(&logits).unwrap();
        assert!((entropy - 4.0f64.ln()).abs() < 0.01);
        assert!((perplexity - 4.0).abs() < 0.1);
        assert!((confidence - 0.25).abs() < 0.01);
    }

    #[test]
    fn test_logit_metrics_peaked() {
        // Very peaked distribution → low entropy, high confidence
        let logits = Tensor::new(&[10.0f32, 0.0, 0.0, 0.0], &Device::Cpu).unwrap();
        let (entropy, _perplexity, confidence) = compute_logit_metrics(&logits).unwrap();
        assert!(entropy < 0.1);
        assert!(confidence > 0.99);
    }

    #[test]
    fn test_layer_stats() {
        let activation = Tensor::new(
            &[0.5f32, -0.3, 0.0, 0.001, 0.8, -0.2],
            &Device::Cpu,
        )
        .unwrap()
        .reshape((1, 1, 6))
        .unwrap();
        let stats = compute_layer_stats(&activation, 0).unwrap();
        assert!(stats.mean_abs_v > 0.0);
        assert!(stats.max_abs > 0.7);
        assert!(stats.sparsity > 0.0); // 0.001 is near-zero
    }

    #[test]
    fn test_zone_aggregation() {
        let layer_stats: Vec<LayerStatistics> = (0..32)
            .map(|i| LayerStatistics {
                layer_idx: i,
                mean_abs_k: 0.1 * (i as f64 + 1.0),
                mean_abs_v: 0.1 * (i as f64 + 1.0),
                max_abs: 0.5 + 0.01 * i as f64,
                std_dev: 0.05,
                sparsity: 0.3,
            })
            .collect();

        let zones = get_default_zones(32);
        let zone_stats = compute_zone_statistics(&layer_stats, &zones, None);
        assert_eq!(zone_stats.len(), 5);
        // DA zone (layers 28-31) should have highest mean_abs
        assert!(zone_stats[4].mean_abs > zone_stats[0].mean_abs);
        // All deltas should be 0 (no previous)
        assert_eq!(zone_stats[0].delta, 0.0);
    }

    #[test]
    fn test_zone_summary() {
        let zone_stats = vec![
            ZoneStatistics {
                zone_name: "GLU".into(),
                start_layer: 0,
                end_layer: 4,
                mean_abs: 0.3,
                max_abs: 0.5,
                delta: 0.0,
                sparsity: 0.2,
            },
            ZoneStatistics {
                zone_name: "GABA".into(),
                start_layer: 4,
                end_layer: 8,
                mean_abs: 0.4,
                max_abs: 0.6,
                delta: 0.0,
                sparsity: 0.3,
            },
            ZoneStatistics {
                zone_name: "ACh".into(),
                start_layer: 8,
                end_layer: 20,
                mean_abs: 0.5,
                max_abs: 0.7,
                delta: 0.0,
                sparsity: 0.25,
            },
            ZoneStatistics {
                zone_name: "NE".into(),
                start_layer: 20,
                end_layer: 28,
                mean_abs: 0.6,
                max_abs: 0.8,
                delta: 0.0,
                sparsity: 0.2,
            },
            ZoneStatistics {
                zone_name: "DA".into(),
                start_layer: 28,
                end_layer: 32,
                mean_abs: 0.7,
                max_abs: 0.9,
                delta: 0.0,
                sparsity: 0.15,
            },
        ];

        let summary = zone_summary_from_stats(&zone_stats);
        assert!((summary.glu - 0.3).abs() < 0.001);
        assert!((summary.da - 0.7).abs() < 0.001);
    }
}
