//! Per-layer signal types - both AoS and SoA layouts
//!
//! Two layouts for different access patterns:
//! - `LayerSignals`: Array of Structures - good for single layer access
//! - `LayerSignalsSoA`: Structure of Arrays - good for iterating one field across all layers

use serde::{Deserialize, Serialize};
use super::zones::{LayerMapping, ZoneSignals};

/// Per-layer signal statistics (Array of Structures layout)
///
/// Good for accessing all fields of a single layer.
/// For iterating one field across all layers, use `LayerSignalsSoA`.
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

/// Structure of Arrays layout for cache-friendly iteration
///
/// When iterating one field (e.g., all mean_abs_v), cache lines are 100% utilized
/// compared to ~17% with the AoS `LayerSignals` layout.
#[derive(Debug, Clone)]
pub struct LayerSignalsSoA {
    pub num_layers: usize,
    pub mean_abs_k: Box<[f64]>,
    pub mean_abs_v: Box<[f64]>,
    pub max_abs: Box<[f64]>,
    pub sparsity: Box<[f64]>,
    pub std_dev: Box<[f64]>,
}

impl LayerSignalsSoA {
    /// Create with given capacity, initialized to zeros
    pub fn with_capacity(num_layers: usize) -> Self {
        Self {
            num_layers,
            mean_abs_k: vec![0.0; num_layers].into_boxed_slice(),
            mean_abs_v: vec![0.0; num_layers].into_boxed_slice(),
            max_abs: vec![0.0; num_layers].into_boxed_slice(),
            sparsity: vec![0.0; num_layers].into_boxed_slice(),
            std_dev: vec![0.0; num_layers].into_boxed_slice(),
        }
    }

    /// Convert from Vec<LayerSignals> (AoS to SoA)
    pub fn from_aos(layers: &[LayerSignals]) -> Self {
        let num_layers = layers.len();
        let mut soa = Self::with_capacity(num_layers);

        for (i, layer) in layers.iter().enumerate() {
            soa.mean_abs_k[i] = layer.mean_abs_k;
            soa.mean_abs_v[i] = layer.mean_abs_v;
            soa.max_abs[i] = layer.max_abs;
            soa.sparsity[i] = layer.sparsity;
            soa.std_dev[i] = layer.std_dev;
        }

        soa
    }

    /// Convert back to Vec<LayerSignals> (SoA to AoS)
    pub fn to_aos(&self) -> Vec<LayerSignals> {
        (0..self.num_layers)
            .map(|i| LayerSignals {
                layer_idx: i,
                mean_abs_k: self.mean_abs_k[i],
                mean_abs_v: self.mean_abs_v[i],
                max_abs: self.max_abs[i],
                sparsity: self.sparsity[i],
                std_dev: self.std_dev[i],
            })
            .collect()
    }

    /// Get LayerSignals for a specific layer
    pub fn get(&self, layer_idx: usize) -> LayerSignals {
        LayerSignals {
            layer_idx,
            mean_abs_k: self.mean_abs_k[layer_idx],
            mean_abs_v: self.mean_abs_v[layer_idx],
            max_abs: self.max_abs[layer_idx],
            sparsity: self.sparsity[layer_idx],
            std_dev: self.std_dev[layer_idx],
        }
    }

    /// Compute zone signals efficiently using SIMD-friendly iteration
    pub fn compute_zone_signals(&self, mapping: &LayerMapping) -> ZoneSignals {
        // GLU: sum of mean_abs_v
        let glu: f64 = self.mean_abs_v[mapping.glu_start..mapping.glu_end]
            .iter()
            .sum();

        // GABA: delta in zone
        let gaba_zone_len = mapping.gaba_end - mapping.gaba_start;
        let gaba_sample_size = 2.min(gaba_zone_len / 2).max(1);

        let gaba_start_mean: f64 = self.mean_abs_v
            [mapping.gaba_start..mapping.gaba_start + gaba_sample_size]
            .iter()
            .sum::<f64>()
            / gaba_sample_size as f64;
        let gaba_end_mean: f64 = self.mean_abs_v
            [mapping.gaba_end - gaba_sample_size..mapping.gaba_end]
            .iter()
            .sum::<f64>()
            / gaba_sample_size as f64;
        let gaba = gaba_start_mean - gaba_end_mean;

        // ACh: inverse sparsity
        let ach_zone_len = mapping.ach_end - mapping.ach_start;
        let ach_sparsity: f64 = self.sparsity[mapping.ach_start..mapping.ach_end]
            .iter()
            .sum::<f64>()
            / ach_zone_len as f64;
        let ach = 1.0 - ach_sparsity;

        // NE: max activation
        let ne = self.max_abs[mapping.ne_start..mapping.ne_end]
            .iter()
            .cloned()
            .fold(0.0f64, f64::max);

        // DA: positive delta
        let da_zone_len = mapping.da_end - mapping.da_start;
        let da_sample_size = 2.min(da_zone_len / 2).max(1);

        let da_start_mean: f64 = self.mean_abs_v
            [mapping.da_start..mapping.da_start + da_sample_size]
            .iter()
            .sum::<f64>()
            / da_sample_size as f64;
        let da_end_mean: f64 = self.mean_abs_v
            [mapping.da_end - da_sample_size..mapping.da_end]
            .iter()
            .sum::<f64>()
            / da_sample_size as f64;
        let da = da_end_mean - da_start_mean;

        ZoneSignals { glu, gaba, ach, ne, da }
    }
}

impl Serialize for LayerSignalsSoA {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_aos().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for LayerSignalsSoA {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let aos = Vec::<LayerSignals>::deserialize(deserializer)?;
        Ok(Self::from_aos(&aos))
    }
}

/// Per-head signal statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerHeadSignals {
    pub layer_idx: usize,
    pub head_idx: usize,
    pub mean_abs: f64,
    pub max_abs: f64,
    pub sparsity: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_layer_signals(n_layers: usize) -> Vec<LayerSignals> {
        (0..n_layers)
            .map(|i| {
                let position = i as f64 / n_layers as f64;
                let activation = 0.5 + position * 0.3;

                LayerSignals {
                    layer_idx: i,
                    mean_abs_k: activation * 0.9,
                    mean_abs_v: activation,
                    max_abs: activation * 2.0,
                    sparsity: 0.3 - position * 0.1,
                    std_dev: 0.1 + position * 0.1,
                }
            })
            .collect()
    }

    #[test]
    fn test_soa_roundtrip() {
        let aos = create_test_layer_signals(80);
        let soa = LayerSignalsSoA::from_aos(&aos);
        let roundtrip = soa.to_aos();

        assert_eq!(roundtrip.len(), aos.len());
        for (orig, rt) in aos.iter().zip(roundtrip.iter()) {
            assert!((orig.mean_abs_k - rt.mean_abs_k).abs() < 1e-10);
        }
    }

    #[test]
    fn test_soa_get() {
        let aos = create_test_layer_signals(80);
        let soa = LayerSignalsSoA::from_aos(&aos);

        for i in 0..80 {
            let layer = soa.get(i);
            assert_eq!(layer.layer_idx, i);
            assert!((layer.mean_abs_k - aos[i].mean_abs_k).abs() < 1e-10);
        }
    }

    #[test]
    fn test_zone_signals() {
        let aos = create_test_layer_signals(80);
        let soa = LayerSignalsSoA::from_aos(&aos);
        let mapping = LayerMapping::llama_70b();
        let zones = soa.compute_zone_signals(&mapping);

        assert!(zones.glu > 0.0);
        assert!(zones.ne > 0.0);
        assert!(zones.ach >= 0.0 && zones.ach <= 1.0);
    }
}
