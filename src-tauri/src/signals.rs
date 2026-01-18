//! Real KV Cache Signal Extraction
//!
//! Extracts neurotransmitter-mapped signals from actual KV cache states
//! during MLX generation, replacing the mock signal generation.
//!
//! V8 Zone Mapping:
//! - GLU (layers 0-10): Glutamate - encoding/activation
//! - GABA (layers 10-20): Inhibition - consolidation gate
//! - ACh (layers 20-50): Acetylcholine - attention/focus
//! - NE (layers 50-70): Norepinephrine - amplification
//! - DA (layers 70-80): Dopamine - reward/improvement

use serde::{Deserialize, Serialize};

/// KV Cache state from MLX
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVCache {
    /// Keys: [layers][seq_len * num_heads * head_dim]
    pub keys: Vec<Vec<f32>>,
    /// Values: [layers][seq_len * num_heads * head_dim]
    pub values: Vec<Vec<f32>>,
    /// Attention weights (optional): [layers][num_heads][seq_len][seq_len]
    pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,
    /// Number of heads per layer
    pub num_heads: usize,
    /// Head dimension
    pub head_dim: usize,
    /// Sequence length
    pub seq_len: usize,
}

/// Per-layer signal statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerSignals {
    pub layer_idx: usize,
    /// Mean absolute value of keys
    pub mean_abs_k: f64,
    /// Mean absolute value of values
    pub mean_abs_v: f64,
    /// Maximum absolute value (peak activation)
    pub max_abs: f64,
    /// Sparsity: fraction of values near zero (|x| < 0.01)
    pub sparsity: f64,
    /// Standard deviation (activation variance)
    pub std_dev: f64,
}

/// Per-head signal statistics (5120 signals: 80 layers × 64 heads)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerHeadSignals {
    pub layer_idx: usize,
    pub head_idx: usize,
    /// Mean absolute activation for this head
    pub mean_abs: f64,
    /// Peak activation for this head
    pub max_abs: f64,
    /// Sparsity for this head
    pub sparsity: f64,
}

/// Neurotransmitter zone signals (V8 mapping)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneSignals {
    /// Glutamate (0-10): encoding/activation - sum of mean_abs
    pub glu: f64,
    /// GABA (10-20): inhibition - delta (negative = good consolidation)
    pub gaba: f64,
    /// Acetylcholine (20-50): attention - entropy-based
    pub ach: f64,
    /// Norepinephrine (50-70): amplification - peak activation
    pub ne: f64,
    /// Dopamine (70-80): reward - delta (positive = improvement)
    pub da: f64,
}

/// Extract KV cache from MLX response
///
/// MLX returns KV cache as nested arrays. We need to parse this into our format.
pub fn extract_kv_cache_from_mlx(response: &crate::mlx::ChatCompletionWithKV) -> Result<KVCache, String> {
    if response.kv_cache.is_none() {
        return Err("No KV cache in response".to_string());
    }

    let kv = response.kv_cache.as_ref().unwrap();

    // Parse dimensions from first layer
    if kv.keys.is_empty() {
        return Err("Empty KV cache".to_string());
    }

    let _num_layers = kv.keys.len();
    let first_layer_size = kv.keys[0].len();

    // Infer dimensions
    // MLX format: [seq_len, num_heads, head_dim] flattened
    let num_heads = response.num_heads.unwrap_or(64);
    let head_dim = response.head_dim.unwrap_or(128);
    let seq_len = first_layer_size / (num_heads * head_dim);

    Ok(KVCache {
        keys: kv.keys.clone(),
        values: kv.values.clone(),
        attention: kv.attention.clone(),
        num_heads,
        head_dim,
        seq_len,
    })
}

/// Compute per-layer signal statistics
pub fn compute_layer_signals(kv: &KVCache) -> Vec<LayerSignals> {
    kv.keys.iter().enumerate().map(|(layer_idx, keys)| {
        let values = &kv.values[layer_idx];

        // Compute statistics
        let n = keys.len() as f64;
        let mean_abs_k = keys.iter().map(|&x| x.abs() as f64).sum::<f64>() / n;
        let mean_abs_v = values.iter().map(|&x| x.abs() as f64).sum::<f64>() / n;

        let max_abs = keys.iter()
            .chain(values.iter())
            .map(|&x| x.abs())
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(0.0) as f64;

        // Sparsity: fraction near zero
        let threshold = 0.01;
        let near_zero = keys.iter()
            .chain(values.iter())
            .filter(|&&x| x.abs() < threshold)
            .count();
        let sparsity = near_zero as f64 / (keys.len() + values.len()) as f64;

        // Standard deviation
        let combined: Vec<f64> = keys.iter()
            .chain(values.iter())
            .map(|&x| x as f64)
            .collect();
        let mean = combined.iter().sum::<f64>() / combined.len() as f64;
        let variance = combined.iter()
            .map(|&x| (x - mean).powi(2))
            .sum::<f64>() / combined.len() as f64;
        let std_dev = variance.sqrt();

        LayerSignals {
            layer_idx,
            mean_abs_k,
            mean_abs_v,
            max_abs,
            sparsity,
            std_dev,
        }
    }).collect()
}

/// Compute neurotransmitter zone signals (V8 mapping)
pub fn compute_zone_signals(
    layer_signals: &[LayerSignals],
    prev_signals: Option<&[LayerSignals]>,
) -> ZoneSignals {
    // GLU (0-10): Sum of mean_abs (encoding strength)
    let glu = layer_signals[0..10.min(layer_signals.len())]
        .iter()
        .map(|s| s.mean_abs_v)
        .sum::<f64>();

    // GABA (10-20): Delta from previous (negative = consolidation)
    let gaba = if let Some(prev) = prev_signals {
        if prev.len() >= 20 && layer_signals.len() >= 20 {
            let curr_mean = layer_signals[10..20]
                .iter()
                .map(|s| s.mean_abs_v)
                .sum::<f64>() / 10.0;
            let prev_mean = prev[10..20]
                .iter()
                .map(|s| s.mean_abs_v)
                .sum::<f64>() / 10.0;
            curr_mean - prev_mean
        } else {
            0.0
        }
    } else {
        // First turn: use inverse of variance (low variance = stable)
        let mean = layer_signals[10..20.min(layer_signals.len())]
            .iter()
            .map(|s| s.mean_abs_v)
            .sum::<f64>() / 10.0;
        -mean.abs() // Negative to indicate initial state
    };

    // ACh (20-50): Attention entropy (higher = more focused)
    let ach = if layer_signals.len() >= 50 {
        // Use sparsity as proxy: higher sparsity = more focused attention
        let avg_sparsity = layer_signals[20..50]
            .iter()
            .map(|s| s.sparsity)
            .sum::<f64>() / 30.0;
        1.0 - avg_sparsity // Invert: low sparsity = high activation = high ACh
    } else {
        0.5
    };

    // NE (50-70): Peak activation (amplification)
    let ne = if layer_signals.len() >= 70 {
        layer_signals[50..70]
            .iter()
            .map(|s| s.max_abs)
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(0.0)
    } else {
        0.0
    };

    // DA (70-80): Delta from previous (positive = improvement)
    let da = if let Some(prev) = prev_signals {
        if prev.len() >= 80 && layer_signals.len() >= 80 {
            let curr_mean = layer_signals[70..80]
                .iter()
                .map(|s| s.mean_abs_v)
                .sum::<f64>() / 10.0;
            let prev_mean = prev[70..80]
                .iter()
                .map(|s| s.mean_abs_v)
                .sum::<f64>() / 10.0;
            curr_mean - prev_mean
        } else {
            0.0
        }
    } else {
        // First turn: use activation level
        if layer_signals.len() >= 80 {
            layer_signals[70..80]
                .iter()
                .map(|s| s.mean_abs_v)
                .sum::<f64>() / 10.0
        } else {
            0.0
        }
    };

    ZoneSignals { glu, gaba, ach, ne, da }
}

/// Compute per-head signals (5120 signals: 80 layers × 64 heads)
pub fn compute_per_head_signals(kv: &KVCache) -> Vec<Vec<PerHeadSignals>> {
    kv.values.iter().enumerate().map(|(layer_idx, values)| {
        let mut head_signals = Vec::with_capacity(kv.num_heads);

        for head_idx in 0..kv.num_heads {
            // Extract this head's values
            // Format: [seq_len, num_heads, head_dim] flattened
            let head_values: Vec<f32> = (0..kv.seq_len)
                .flat_map(|seq_idx| {
                    let start = seq_idx * kv.num_heads * kv.head_dim + head_idx * kv.head_dim;
                    let end = start + kv.head_dim;
                    values[start..end].iter().copied()
                })
                .collect();

            // Compute statistics
            let n = head_values.len() as f64;
            let mean_abs = head_values.iter().map(|&x| x.abs() as f64).sum::<f64>() / n;
            let max_abs = head_values.iter()
                .map(|&x| x.abs())
                .max_by(|a, b| a.partial_cmp(b).unwrap())
                .unwrap_or(0.0) as f64;

            let threshold = 0.01;
            let near_zero = head_values.iter().filter(|&&x| x.abs() < threshold).count();
            let sparsity = near_zero as f64 / n;

            head_signals.push(PerHeadSignals {
                layer_idx,
                head_idx,
                mean_abs,
                max_abs,
                sparsity,
            });
        }

        head_signals
    }).collect()
}

/// Convert zone signals to legacy neurotransmitter format
pub fn zone_to_neurotransmitter(zone: &ZoneSignals) -> crate::python::NeurotransmitterSignals {
    crate::python::NeurotransmitterSignals {
        turn_idx: 0, // Set externally
        token_idx: 0, // Set externally
        glutamate: normalize_signal(zone.glu, 0.0, 10.0),
        gaba: normalize_signal(zone.gaba.abs(), 0.0, 1.0), // Abs for display
        dopamine: normalize_signal(zone.da.max(0.0), 0.0, 1.0), // Positive only
        ne: normalize_signal(zone.ne, 0.0, 5.0),
        ach: zone.ach, // Already normalized
        serotonin: compute_serotonin(zone), // Stability metric
        entropy: 0.0, // TODO: compute from attention
        perplexity: 0.0, // TODO: compute from logits
        attention_sparsity: 0.0, // TODO: compute from attention
    }
}

/// Normalize signal to 0-1 range
pub fn normalize_signal(value: f64, min: f64, max: f64) -> f64 {
    ((value - min) / (max - min)).max(0.0).min(1.0)
}

/// Compute serotonin as stability metric
/// Low variance in GABA zone = high stability = high serotonin
fn compute_serotonin(zone: &ZoneSignals) -> f64 {
    // Use inverse of GABA variance as stability
    // If GABA is near zero (stable), serotonin is high
    1.0 / (1.0 + zone.gaba.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layer_signals_computation() {
        let kv = KVCache {
            keys: vec![
                vec![0.1, 0.2, 0.3, 0.4],
                vec![0.5, 0.6, 0.7, 0.8],
            ],
            values: vec![
                vec![0.15, 0.25, 0.35, 0.45],
                vec![0.55, 0.65, 0.75, 0.85],
            ],
            attention: None,
            num_heads: 1,
            head_dim: 4,
            seq_len: 1,
        };

        let signals = compute_layer_signals(&kv);
        assert_eq!(signals.len(), 2);
        assert!(signals[0].mean_abs_k > 0.0);
        assert!(signals[1].max_abs > signals[0].max_abs);
    }

    #[test]
    fn test_zone_signals() {
        let mut layer_signals = Vec::new();
        for i in 0..80 {
            layer_signals.push(LayerSignals {
                layer_idx: i,
                mean_abs_k: 0.5 + (i as f64 / 100.0),
                mean_abs_v: 0.5 + (i as f64 / 100.0),
                max_abs: 1.0 + (i as f64 / 50.0),
                sparsity: 0.3,
                std_dev: 0.2,
            });
        }

        let zone = compute_zone_signals(&layer_signals, None);
        assert!(zone.glu > 0.0);
        assert!(zone.ne > 0.0);
        assert!(zone.da > 0.0);
    }

    #[test]
    fn test_gaba_delta() {
        let curr_signals: Vec<LayerSignals> = (0..80).map(|i| LayerSignals {
            layer_idx: i,
            mean_abs_k: 0.5,
            mean_abs_v: if i >= 10 && i < 20 { 0.3 } else { 0.5 },
            max_abs: 1.0,
            sparsity: 0.3,
            std_dev: 0.2,
        }).collect();

        let prev_signals: Vec<LayerSignals> = (0..80).map(|i| LayerSignals {
            layer_idx: i,
            mean_abs_k: 0.5,
            mean_abs_v: if i >= 10 && i < 20 { 0.5 } else { 0.5 },
            max_abs: 1.0,
            sparsity: 0.3,
            std_dev: 0.2,
        }).collect();

        let zone = compute_zone_signals(&curr_signals, Some(&prev_signals));
        // GABA should be negative (consolidation: activity decreased)
        assert!(zone.gaba < 0.0);
    }
}
