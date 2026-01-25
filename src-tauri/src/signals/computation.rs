//! Signal computation functions
//!
//! Functions for computing signals from KV cache data.

use super::kv_cache::{KVCache, KVCacheFlat};
use super::layer_signals::{LayerSignals, LayerSignalsSoA};
use super::zones::ZoneSignals;

/// Compute per-layer signal statistics from nested KV cache
pub fn compute_layer_signals(kv: &KVCache) -> Vec<LayerSignals> {
    kv.keys
        .iter()
        .enumerate()
        .map(|(layer_idx, keys)| {
            let values = &kv.values[layer_idx];
            compute_single_layer_stats(layer_idx, keys, values)
        })
        .collect()
}

/// Compute layer signals from flattened KV cache
pub fn compute_layer_signals_flat(kv: &KVCacheFlat) -> Vec<LayerSignals> {
    (0..kv.num_layers)
        .map(|layer_idx| {
            let keys = kv.layer_keys(layer_idx);
            let values = kv.layer_values(layer_idx);
            compute_single_layer_stats(layer_idx, keys, values)
        })
        .collect()
}

/// Compute layer signals directly into SoA layout
pub fn compute_layer_signals_soa(kv: &KVCacheFlat) -> LayerSignalsSoA {
    let mut soa = LayerSignalsSoA::with_capacity(kv.num_layers);
    const THRESHOLD: f32 = 0.01;

    for layer_idx in 0..kv.num_layers {
        let keys = kv.layer_keys(layer_idx);
        let values = kv.layer_values(layer_idx);

        let n = keys.len() as f64;
        let mut sum_abs_k = 0.0f64;
        let mut sum_abs_v = 0.0f64;
        let mut max_abs = 0.0f32;
        let mut sum = 0.0f64;
        let mut sum_sq = 0.0f64;
        let mut near_zero_count = 0usize;

        for &k in keys {
            let abs_k = k.abs();
            sum_abs_k += abs_k as f64;
            if abs_k > max_abs { max_abs = abs_k; }
            if abs_k < THRESHOLD { near_zero_count += 1; }
            sum += k as f64;
            sum_sq += (k as f64) * (k as f64);
        }

        for &v in values {
            let abs_v = v.abs();
            sum_abs_v += abs_v as f64;
            if abs_v > max_abs { max_abs = abs_v; }
            if abs_v < THRESHOLD { near_zero_count += 1; }
            sum += v as f64;
            sum_sq += (v as f64) * (v as f64);
        }

        let total_n = (keys.len() + values.len()) as f64;
        let mean = sum / total_n;
        let variance = (sum_sq / total_n) - (mean * mean);

        soa.mean_abs_k[layer_idx] = sum_abs_k / n;
        soa.mean_abs_v[layer_idx] = sum_abs_v / n;
        soa.max_abs[layer_idx] = max_abs as f64;
        soa.sparsity[layer_idx] = near_zero_count as f64 / total_n;
        soa.std_dev[layer_idx] = variance.max(0.0).sqrt();
    }

    soa
}

/// Compute zone signals from layer signals
pub fn compute_zone_signals(
    layer_signals: &[LayerSignals],
    prev_signals: Option<&[LayerSignals]>,
) -> ZoneSignals {
    let len = layer_signals.len();

    // GLU (0-10): Sum of mean_abs
    let glu = layer_signals[0..10.min(len)]
        .iter()
        .map(|s| s.mean_abs_v)
        .sum::<f64>();

    // GABA (10-20): Delta from previous
    let gaba = if let Some(prev) = prev_signals {
        if prev.len() >= 20 && len >= 20 {
            let curr_mean = layer_signals[10..20].iter().map(|s| s.mean_abs_v).sum::<f64>() / 10.0;
            let prev_mean = prev[10..20].iter().map(|s| s.mean_abs_v).sum::<f64>() / 10.0;
            curr_mean - prev_mean
        } else {
            0.0
        }
    } else {
        let mean = layer_signals[10..20.min(len)].iter().map(|s| s.mean_abs_v).sum::<f64>() / 10.0;
        -mean.abs()
    };

    // ACh (20-50): Inverse sparsity
    let ach = if len >= 50 {
        let avg_sparsity = layer_signals[20..50].iter().map(|s| s.sparsity).sum::<f64>() / 30.0;
        1.0 - avg_sparsity
    } else {
        0.5
    };

    // NE (50-70): Peak activation
    let ne = if len >= 70 {
        layer_signals[50..70].iter().map(|s| s.max_abs).fold(0.0f64, f64::max)
    } else {
        0.0
    };

    // DA (70-80): Positive delta
    let da = if len >= 80 {
        let start_mean = layer_signals[70..72].iter().map(|s| s.mean_abs_v).sum::<f64>() / 2.0;
        let end_mean = layer_signals[78..80].iter().map(|s| s.mean_abs_v).sum::<f64>() / 2.0;
        end_mean - start_mean
    } else {
        0.0
    };

    ZoneSignals { glu, gaba, ach, ne, da }
}

/// Compute stats for a single layer (shared logic)
fn compute_single_layer_stats(layer_idx: usize, keys: &[f32], values: &[f32]) -> LayerSignals {
    const THRESHOLD: f32 = 0.01;

    let n = keys.len() as f64;
    let mut sum_abs_k = 0.0f64;
    let mut sum_abs_v = 0.0f64;
    let mut max_abs = 0.0f32;
    let mut sum = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut near_zero_count = 0usize;

    for &k in keys {
        let abs_k = k.abs();
        sum_abs_k += abs_k as f64;
        if abs_k > max_abs { max_abs = abs_k; }
        if abs_k < THRESHOLD { near_zero_count += 1; }
        sum += k as f64;
        sum_sq += (k as f64) * (k as f64);
    }

    for &v in values {
        let abs_v = v.abs();
        sum_abs_v += abs_v as f64;
        if abs_v > max_abs { max_abs = abs_v; }
        if abs_v < THRESHOLD { near_zero_count += 1; }
        sum += v as f64;
        sum_sq += (v as f64) * (v as f64);
    }

    let total_n = (keys.len() + values.len()) as f64;
    let mean = sum / total_n;
    let variance = (sum_sq / total_n) - (mean * mean);

    LayerSignals {
        layer_idx,
        mean_abs_k: sum_abs_k / n,
        mean_abs_v: sum_abs_v / n,
        max_abs: max_abs as f64,
        sparsity: near_zero_count as f64 / total_n,
        std_dev: variance.max(0.0).sqrt(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_kv_cache() -> KVCache {
        KVCache {
            keys: vec![vec![0.1, 0.2, 0.3, 0.4], vec![0.5, 0.6, 0.7, 0.8]],
            values: vec![vec![0.15, 0.25, 0.35, 0.45], vec![0.55, 0.65, 0.75, 0.85]],
            attention: None,
            num_heads: 1,
            head_dim: 4,
            seq_len: 1,
        }
    }

    #[test]
    fn test_compute_layer_signals() {
        let kv = create_test_kv_cache();
        let signals = compute_layer_signals(&kv);

        assert_eq!(signals.len(), 2);
        assert!(signals[0].mean_abs_k > 0.0);
        assert!(signals[1].max_abs > signals[0].max_abs);
    }

    #[test]
    fn test_flat_matches_nested() {
        let kv = create_test_kv_cache();
        let flat = kv.to_flat();

        let signals_nested = compute_layer_signals(&kv);
        let signals_flat = compute_layer_signals_flat(&flat);

        assert_eq!(signals_nested.len(), signals_flat.len());
        for (n, f) in signals_nested.iter().zip(signals_flat.iter()) {
            assert!((n.mean_abs_k - f.mean_abs_k).abs() < 1e-10);
            assert!((n.mean_abs_v - f.mean_abs_v).abs() < 1e-10);
        }
    }
}
