// Legacy module: allow internal use of own deprecated types.
// External callers still see deprecation warnings — this only silences self-references.
#![allow(deprecated)]

//! Real KV Cache Signal Extraction
//!
//! Extracts multi-frame signals from actual KV cache states during MLX generation.
//! The same raw measurements are interpreted through multiple theoretical lenses.
//!
//! ## Framing Philosophy
//!
//! The same KV cache statistics can be interpreted through different frames:
//! - **Biological**: Neurotransmitter analogs (GLU, GABA, ACh, NE, DA, 5-HT)
//! - **Information-Theoretic**: Bandwidth, compression, novelty, redundancy
//! - **Thermodynamic**: Heat, cooling, temperature, pressure, work, equilibrium
//! - **Topological**: Expansion, contraction, dimensionality, curvature, attractors
//!
//! Each framing suggests different interventions and predictions. Let the data
//! decide which framing best predicts learning.
//!
//! ## V8 Zone Mapping (Biological Frame)
//! - GLU (layers 0-10): Glutamate - encoding/activation
//! - GABA (layers 10-20): Inhibition - consolidation gate
//! - ACh (layers 20-50): Acetylcholine - attention/focus
//! - NE (layers 50-70): Norepinephrine - amplification
//! - DA (layers 70-80): Dopamine - reward/improvement

use serde::{Deserialize, Serialize};

// ============================================================================
// LAYER MAPPING CONFIGURATION
// ============================================================================

/// Layer ranges for signal extraction (configurable per model size)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerMapping {
    pub total_layers: usize,

    // Biological frame zones
    pub glu_start: usize,    pub glu_end: usize,    // Glutamate
    pub gaba_start: usize,   pub gaba_end: usize,   // GABA
    pub ach_start: usize,    pub ach_end: usize,    // Acetylcholine
    pub ne_start: usize,     pub ne_end: usize,     // Norepinephrine
    pub da_start: usize,     pub da_end: usize,     // Dopamine

    // Thermodynamic frame zones
    pub hot_start: usize,    pub hot_end: usize,    // Heat input zone
    pub warm_start: usize,   pub warm_end: usize,   // Cooling zone
    pub cool_start: usize,   pub cool_end: usize,   // Work output zone

    // Topological frame zones
    pub expand_start: usize, pub expand_end: usize, // Expansion zone
    pub contract_start: usize, pub contract_end: usize, // Contraction zone
}

impl LayerMapping {
    /// Create layer mapping for Llama 3.3 70B (80 layers)
    pub fn llama_70b() -> Self {
        Self {
            total_layers: 80,
            // Biological: V8 mapping
            glu_start: 0,    glu_end: 10,
            gaba_start: 10,  gaba_end: 20,
            ach_start: 20,   ach_end: 50,
            ne_start: 50,    ne_end: 70,
            da_start: 70,    da_end: 80,
            // Thermodynamic: 25/50/25 split
            hot_start: 0,    hot_end: 20,
            warm_start: 20,  warm_end: 60,
            cool_start: 60,  cool_end: 80,
            // Topological: 33/33/33 split
            expand_start: 0,     expand_end: 27,
            contract_start: 53,  contract_end: 80,
        }
    }

    /// Create layer mapping for Llama 3.2 8B (32 layers)
    pub fn llama_8b() -> Self {
        Self {
            total_layers: 32,
            // Biological: scaled V8 mapping
            glu_start: 0,    glu_end: 4,
            gaba_start: 4,   gaba_end: 8,
            ach_start: 8,    ach_end: 20,
            ne_start: 20,    ne_end: 28,
            da_start: 28,    da_end: 32,
            // Thermodynamic: 25/50/25 split
            hot_start: 0,    hot_end: 8,
            warm_start: 8,   warm_end: 24,
            cool_start: 24,  cool_end: 32,
            // Topological: 33/33/33 split
            expand_start: 0,     expand_end: 11,
            contract_start: 21,  contract_end: 32,
        }
    }

    /// Create layer mapping for any model size using proportional scaling
    pub fn from_layer_count(n: usize) -> Self {
        Self {
            total_layers: n,
            // Biological: 12.5% / 12.5% / 37.5% / 25% / 12.5%
            glu_start: 0,                    glu_end: n / 8,
            gaba_start: n / 8,               gaba_end: n / 4,
            ach_start: n / 4,                ach_end: (5 * n) / 8,
            ne_start: (5 * n) / 8,           ne_end: (7 * n) / 8,
            da_start: (7 * n) / 8,           da_end: n,
            // Thermodynamic: 25% / 50% / 25%
            hot_start: 0,                    hot_end: n / 4,
            warm_start: n / 4,               warm_end: (3 * n) / 4,
            cool_start: (3 * n) / 4,         cool_end: n,
            // Topological: 33% / 33%
            expand_start: 0,                 expand_end: n / 3,
            contract_start: (2 * n) / 3,     contract_end: n,
        }
    }

    /// Print layer mapping as a table
    pub fn to_table(&self) -> String {
        format!(
            r#"Layer Mapping ({} layers)
=====================================
BIOLOGICAL FRAME (Neurotransmitter):
  GLU  (Glutamate):     {:>3}-{:<3}
  GABA (Inhibition):    {:>3}-{:<3}
  ACh  (Acetylcholine): {:>3}-{:<3}
  NE   (Norepinephrine):{:>3}-{:<3}
  DA   (Dopamine):      {:>3}-{:<3}

THERMODYNAMIC FRAME (Energy):
  HOT  (Heat input):    {:>3}-{:<3}
  WARM (Cooling):       {:>3}-{:<3}
  COOL (Work output):   {:>3}-{:<3}

TOPOLOGICAL FRAME (Manifold):
  EXPAND   (Spreading):   {:>3}-{:<3}
  CONTRACT (Reduction):   {:>3}-{:<3}
"#,
            self.total_layers,
            self.glu_start, self.glu_end,
            self.gaba_start, self.gaba_end,
            self.ach_start, self.ach_end,
            self.ne_start, self.ne_end,
            self.da_start, self.da_end,
            self.hot_start, self.hot_end,
            self.warm_start, self.warm_end,
            self.cool_start, self.cool_end,
            self.expand_start, self.expand_end,
            self.contract_start, self.contract_end,
        )
    }
}

/// KV Cache state from MLX (nested Vec layout)
///
/// This is the original format for compatibility with existing code.
/// For memory-efficient processing, convert to `KVCacheFlat` using `to_flat()`.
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

impl KVCache {
    /// Convert to flattened contiguous memory layout
    ///
    /// Returns `KVCacheFlat` with a single contiguous allocation for keys/values.
    /// This is more cache-friendly for signal extraction.
    pub fn to_flat(&self) -> KVCacheFlat {
        KVCacheFlat::from_nested(self)
    }

    /// Get number of layers
    pub fn num_layers(&self) -> usize {
        self.keys.len()
    }

    /// Get layer stride (elements per layer)
    pub fn layer_stride(&self) -> usize {
        self.seq_len * self.num_heads * self.head_dim
    }
}

// ============================================================================
// FLATTENED KV CACHE (Contiguous Memory Layout)
// ============================================================================

/// KV Cache with contiguous memory layout
///
/// Instead of `Vec<Vec<f32>>` (one allocation per layer), this uses a single
/// `Box<[f32]>` for all layers. Benefits:
///
/// - **Cache locality**: Sequential access patterns hit L1/L2 cache
/// - **Reduced allocations**: 2 allocations total vs 2*num_layers
/// - **Prefetch-friendly**: Hardware prefetcher works optimally
/// - **SIMD-ready**: Contiguous data enables vectorized operations
///
/// Memory layout: `[layer0_data | layer1_data | ... | layerN_data]`
/// where each layer_data is `[seq_len * num_heads * head_dim]` f32 values.
///
/// # Example
/// ```rust,ignore
/// let kv_flat = KVCacheFlat::from_nested(&kv_cache);
/// let layer_5_keys = kv_flat.layer_keys(5);
/// let signals = compute_layer_signals_flat(&kv_flat);
/// ```
///
/// # Serialization
/// Serializes to the nested `KVCache` format for JSON compatibility.
/// Use `from_nested` after deserializing to get back to flat format.
#[derive(Debug, Clone)]
pub struct KVCacheFlat {
    /// Contiguous keys: [num_layers * layer_stride] where layer_stride = seq_len * num_heads * head_dim
    pub keys: Box<[f32]>,
    /// Contiguous values: same layout as keys
    pub values: Box<[f32]>,
    /// Number of layers
    pub num_layers: usize,
    /// Number of attention heads per layer
    pub num_heads: usize,
    /// Dimension per head
    pub head_dim: usize,
    /// Sequence length
    pub seq_len: usize,
}

impl KVCacheFlat {
    /// Create from nested Vec<Vec<f32>> format
    pub fn from_nested(kv: &KVCache) -> Self {
        let num_layers = kv.keys.len();
        let layer_stride = kv.seq_len * kv.num_heads * kv.head_dim;
        let total_size = num_layers * layer_stride;

        // Allocate contiguous buffers
        let mut keys = Vec::with_capacity(total_size);
        let mut values = Vec::with_capacity(total_size);

        // Copy data layer by layer
        for layer_idx in 0..num_layers {
            keys.extend_from_slice(&kv.keys[layer_idx]);
            values.extend_from_slice(&kv.values[layer_idx]);
        }

        Self {
            keys: keys.into_boxed_slice(),
            values: values.into_boxed_slice(),
            num_layers,
            num_heads: kv.num_heads,
            head_dim: kv.head_dim,
            seq_len: kv.seq_len,
        }
    }

    /// Create with uninitialized data (for reuse)
    pub fn with_capacity(num_layers: usize, num_heads: usize, head_dim: usize, seq_len: usize) -> Self {
        let layer_stride = seq_len * num_heads * head_dim;
        let total_size = num_layers * layer_stride;

        Self {
            keys: vec![0.0f32; total_size].into_boxed_slice(),
            values: vec![0.0f32; total_size].into_boxed_slice(),
            num_layers,
            num_heads,
            head_dim,
            seq_len,
        }
    }

    /// Elements per layer
    #[inline]
    pub fn layer_stride(&self) -> usize {
        self.seq_len * self.num_heads * self.head_dim
    }

    /// Get keys for a specific layer (zero-copy slice)
    #[inline]
    pub fn layer_keys(&self, layer_idx: usize) -> &[f32] {
        let stride = self.layer_stride();
        let start = layer_idx * stride;
        &self.keys[start..start + stride]
    }

    /// Get values for a specific layer (zero-copy slice)
    #[inline]
    pub fn layer_values(&self, layer_idx: usize) -> &[f32] {
        let stride = self.layer_stride();
        let start = layer_idx * stride;
        &self.values[start..start + stride]
    }

    /// Get mutable keys for a specific layer
    #[inline]
    pub fn layer_keys_mut(&mut self, layer_idx: usize) -> &mut [f32] {
        let stride = self.layer_stride();
        let start = layer_idx * stride;
        &mut self.keys[start..start + stride]
    }

    /// Get mutable values for a specific layer
    #[inline]
    pub fn layer_values_mut(&mut self, layer_idx: usize) -> &mut [f32] {
        let stride = self.layer_stride();
        let start = layer_idx * stride;
        &mut self.values[start..start + stride]
    }

    /// Convert back to nested format (for serialization/compatibility)
    pub fn to_nested(&self) -> KVCache {
        let mut keys = Vec::with_capacity(self.num_layers);
        let mut values = Vec::with_capacity(self.num_layers);

        for layer_idx in 0..self.num_layers {
            keys.push(self.layer_keys(layer_idx).to_vec());
            values.push(self.layer_values(layer_idx).to_vec());
        }

        KVCache {
            keys,
            values,
            attention: None, // Attention not preserved in flat format
            num_heads: self.num_heads,
            head_dim: self.head_dim,
            seq_len: self.seq_len,
        }
    }

    /// Total memory size in bytes
    pub fn memory_size(&self) -> usize {
        (self.keys.len() + self.values.len()) * std::mem::size_of::<f32>()
    }
}

impl Serialize for KVCacheFlat {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Serialize as nested KVCache for JSON compatibility
        self.to_nested().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for KVCacheFlat {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let nested = KVCache::deserialize(deserializer)?;
        Ok(Self::from_nested(&nested))
    }
}

/// Compute layer signals from flattened KV cache (more cache-friendly)
///
/// This is the optimized version of `compute_layer_signals` that works
/// with contiguous memory layout.
pub fn compute_layer_signals_flat(kv: &KVCacheFlat) -> Vec<LayerSignals> {
    (0..kv.num_layers)
        .map(|layer_idx| {
            let keys = kv.layer_keys(layer_idx);
            let values = kv.layer_values(layer_idx);

            // Compute statistics with single-pass where possible
            let n = keys.len() as f64;
            let mut sum_abs_k = 0.0f64;
            let mut sum_abs_v = 0.0f64;
            let mut max_abs = 0.0f32;
            let mut sum = 0.0f64;
            let mut sum_sq = 0.0f64;
            let mut near_zero_count = 0usize;

            const THRESHOLD: f32 = 0.01;

            // Process keys
            for &k in keys {
                let abs_k = k.abs();
                sum_abs_k += abs_k as f64;
                if abs_k > max_abs {
                    max_abs = abs_k;
                }
                if abs_k < THRESHOLD {
                    near_zero_count += 1;
                }
                sum += k as f64;
                sum_sq += (k as f64) * (k as f64);
            }

            // Process values
            for &v in values {
                let abs_v = v.abs();
                sum_abs_v += abs_v as f64;
                if abs_v > max_abs {
                    max_abs = abs_v;
                }
                if abs_v < THRESHOLD {
                    near_zero_count += 1;
                }
                sum += v as f64;
                sum_sq += (v as f64) * (v as f64);
            }

            let total_n = (keys.len() + values.len()) as f64;
            let mean = sum / total_n;
            let variance = (sum_sq / total_n) - (mean * mean);
            let std_dev = variance.max(0.0).sqrt();

            LayerSignals {
                layer_idx,
                mean_abs_k: sum_abs_k / n,
                mean_abs_v: sum_abs_v / n,
                max_abs: max_abs as f64,
                sparsity: near_zero_count as f64 / total_n,
                std_dev,
            }
        })
        .collect()
}

/// Compute layer signals into SoA layout directly (most cache-friendly)
///
/// Combines flattened KV cache input with SoA output for maximum efficiency.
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
            if abs_k > max_abs {
                max_abs = abs_k;
            }
            if abs_k < THRESHOLD {
                near_zero_count += 1;
            }
            sum += k as f64;
            sum_sq += (k as f64) * (k as f64);
        }

        for &v in values {
            let abs_v = v.abs();
            sum_abs_v += abs_v as f64;
            if abs_v > max_abs {
                max_abs = abs_v;
            }
            if abs_v < THRESHOLD {
                near_zero_count += 1;
            }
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

/// Per-layer signal statistics (Array of Structures layout)
///
/// Note: AoS layout has ~17% cache utilization when iterating single fields.
/// For cache-friendly iteration of single fields, see `LayerSignalsSoA`.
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

// ============================================================================
// STRUCTURE OF ARRAYS (SoA) LAYOUT
// ============================================================================

/// Structure of Arrays layout for cache-friendly iteration
///
/// When iterating one field (e.g., all mean_abs_v), cache lines are 100% utilized
/// compared to ~17% with the AoS `LayerSignals` layout.
///
/// Use this layout for:
/// - Zone signal computation (iterates single fields across all layers)
/// - SIMD-friendly operations
/// - Batch processing of specific metrics
///
/// Use `LayerSignals` (AoS) for:
/// - Single layer access
/// - JSON serialization (serializes as `Vec<LayerSignals>` for compatibility)
/// - When accessing all fields of a single layer
#[derive(Debug, Clone)]
pub struct LayerSignalsSoA {
    /// Number of layers
    pub num_layers: usize,
    /// Mean absolute key values per layer
    pub mean_abs_k: Box<[f64]>,
    /// Mean absolute value per layer
    pub mean_abs_v: Box<[f64]>,
    /// Maximum absolute activation per layer
    pub max_abs: Box<[f64]>,
    /// Sparsity (fraction near zero) per layer
    pub sparsity: Box<[f64]>,
    /// Standard deviation per layer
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

    /// Get LayerSignals for a specific layer (reconstructs AoS)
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
    ///
    /// This method iterates contiguous memory for each field, maximizing
    /// cache line utilization compared to the AoS `compute_zone_signals`.
    pub fn compute_zone_signals(&self, mapping: &LayerMapping) -> ZoneSignals {
        // GLU: sum of mean_abs_v for layers glu_start..glu_end
        let glu: f64 = self.mean_abs_v[mapping.glu_start..mapping.glu_end]
            .iter()
            .sum();

        // GABA: negative delta in layers gaba_start..gaba_end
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

        // ACh: inverse sparsity (high attention = low sparsity)
        let ach_zone_len = mapping.ach_end - mapping.ach_start;
        let ach_sparsity: f64 = self.sparsity[mapping.ach_start..mapping.ach_end]
            .iter()
            .sum::<f64>()
            / ach_zone_len as f64;
        let ach = 1.0 - ach_sparsity;

        // NE: max activation in ne zone
        let ne = self.max_abs[mapping.ne_start..mapping.ne_end]
            .iter()
            .cloned()
            .fold(0.0f64, f64::max);

        // DA: positive delta in da zone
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
        // Serialize as Vec<LayerSignals> for JSON compatibility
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

/// Neurotransmitter zone signals (V8 mapping) - BIOLOGICAL FRAME
///
/// Layer mapping (80-layer model):
/// - glu:  Layers 0-9    (Glutamate - encoding/activation)
/// - gaba: Layers 10-19  (GABA - inhibition/consolidation gate)
/// - ach:  Layers 20-49  (Acetylcholine - attention/focus)
/// - ne:   Layers 50-69  (Norepinephrine - amplification)
/// - da:   Layers 70-79  (Dopamine - reward/improvement)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneSignals {
    /// Glutamate: encoding/activation - sum of mean_abs
    /// Layers: 0-9
    pub glu: f64,
    /// GABA: inhibition - delta (negative = consolidation)
    /// Layers: 10-19
    pub gaba: f64,
    /// Acetylcholine: attention - inverse sparsity
    /// Layers: 20-49
    pub ach: f64,
    /// Norepinephrine: amplification - peak activation
    /// Layers: 50-69
    pub ne: f64,
    /// Dopamine: reward - delta (positive = improvement)
    /// Layers: 70-79
    pub da: f64,
}

// ============================================================================
// SIMPLIFIED SIGNAL SNAPSHOT (Recommended API)
// ============================================================================

/// Simplified multi-frame signals - just biological + layer stats
/// Other frames can be computed on-demand from layer_stats
///
/// This is the recommended struct for new code. The deprecated InfoSignals,
/// ThermoSignals, and TopoSignals can be computed on-demand via the
/// compute_info(), compute_thermo(), and compute_topo() methods.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalSnapshot {
    /// The primary signal frame (biological/neurotransmitter)
    pub zones: ZoneSignals,
    /// Raw per-layer statistics for custom analysis
    pub layer_stats: Vec<LayerSignals>,
    /// Timestamp of extraction (milliseconds since epoch)
    pub timestamp_ms: i64,
}

impl SignalSnapshot {
    /// Create a new SignalSnapshot from KV cache
    pub fn from_kv_cache(kv: &KVCache, prev_layer_signals: Option<&[LayerSignals]>) -> Self {
        let layer_stats = compute_layer_signals(kv);
        let zones = compute_zone_signals(&layer_stats, prev_layer_signals);
        let timestamp_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        Self {
            zones,
            layer_stats,
            timestamp_ms,
        }
    }

    /// Create from pre-computed layer statistics
    pub fn from_layer_stats(layer_stats: Vec<LayerSignals>, prev_signals: Option<&[LayerSignals]>) -> Self {
        let zones = compute_zone_signals(&layer_stats, prev_signals);
        let timestamp_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        Self {
            zones,
            layer_stats,
            timestamp_ms,
        }
    }

    /// Compute information-theoretic frame on demand
    ///
    /// Interprets the same layer_stats through a Shannon information lens:
    /// - bandwidth: Shannon entropy of early layer activations
    /// - compression: Information reduction from early to late layers
    /// - channel_utilization: Fraction of capacity being used
    /// - snr: Signal-to-noise ratio
    /// - novelty: KL divergence from previous snapshot
    /// - redundancy: Inverse of novelty
    #[allow(deprecated)]
    pub fn compute_info(&self, prev: Option<&SignalSnapshot>) -> InfoSignals {
        compute_info_signals(&self.layer_stats, prev.map(|p| p.layer_stats.as_slice()))
    }

    /// Compute thermodynamic frame on demand
    ///
    /// Interprets the same layer_stats through a physics/energy lens:
    /// - heat_input: Total energy entering system (early layers)
    /// - cooling_rate: Energy dissipation rate (mid layers)
    /// - temperature: Average kinetic energy
    /// - pressure: Energy concentration
    /// - work_output: Useful energy extracted (late layers)
    /// - equilibrium_distance: How far from thermal equilibrium
    #[allow(deprecated)]
    pub fn compute_thermo(&self, prev: Option<&SignalSnapshot>) -> ThermoSignals {
        compute_thermo_signals(&self.layer_stats, prev.map(|p| p.layer_stats.as_slice()))
    }

    /// Compute topological frame on demand
    ///
    /// Interprets the same layer_stats through a manifold geometry lens:
    /// - expansion: Rate of representational spreading (early layers)
    /// - contraction: Rate of dimensionality reduction (late layers)
    /// - active_dims: Effective dimensionality via participation ratio
    /// - curvature: Local manifold bending
    /// - attractor_shift: Distance between consecutive state vectors
    /// - basin_stability: Inverse of local sensitivity
    #[allow(deprecated)]
    pub fn compute_topo(&self, prev: Option<&SignalSnapshot>) -> TopoSignals {
        compute_topo_signals(&self.layer_stats, prev.map(|p| p.layer_stats.as_slice()))
    }

    /// Convert to the legacy MultiFrameSignals format for backwards compatibility
    #[allow(deprecated)]
    pub fn to_multi_frame(&self, prev: Option<&SignalSnapshot>) -> MultiFrameSignals {
        MultiFrameSignals {
            biological: self.zones.clone(),
            information: self.compute_info(prev),
            thermodynamic: self.compute_thermo(prev),
            topological: self.compute_topo(prev),
            layer_stats: self.layer_stats.clone(),
        }
    }
}

// ============================================================================
// MULTI-FRAME SIGNAL EXTRACTION
// Same raw data, different theoretical lenses
// ============================================================================

/// Information-theoretic signals - SHANNON FRAME
/// Interprets activations as information flow through a channel
///
/// Layer mapping (80-layer model):
/// - bandwidth:          Layers 0-19   (first 25%)
/// - compression:        Layers 0-19 vs 60-79 (early vs late entropy ratio)
/// - channel_utilization: Layers 0-79  (all layers)
/// - snr:                Layers 0-79  (all layers)
/// - novelty:            Layers 0-79  (all layers, vs previous turn)
/// - redundancy:         Layers 0-79  (derived from novelty)
#[deprecated(since = "0.2.0", note = "Use SignalSnapshot::compute_info() or ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfoSignals {
    /// Input bandwidth: Shannon entropy of early layer activations (bits)
    /// Layers: 0 to n/4 (e.g., 0-19 for 80 layers)
    pub bandwidth: f64,
    /// Compression ratio: Information reduction from early to late layers
    /// Layers: Compares 0-n/4 vs 3n/4-n (e.g., 0-19 vs 60-79)
    pub compression: f64,
    /// Channel utilization: Fraction of capacity being used (0-1)
    /// Layers: 0-n (all layers)
    pub channel_utilization: f64,
    /// Signal-to-noise ratio: Peak signal over noise floor (dB)
    /// Layers: 0-n (all layers)
    pub snr: f64,
    /// Output novelty: KL divergence from previous turn
    /// Layers: 0-n (all layers)
    pub novelty: f64,
    /// Redundancy: Mutual information estimate (inverse of novelty)
    /// Layers: 0-n (derived)
    pub redundancy: f64,
}

/// Thermodynamic signals - PHYSICS FRAME
/// Interprets activations as energy flow through thermal zones
///
/// Layer mapping (80-layer model):
/// - heat_input:          Layers 0-19   (first 25% - HOT zone)
/// - cooling_rate:        Layers 20-59  (middle 50% - WARM zone, vs previous)
/// - temperature:         Layers 0-79   (all layers)
/// - pressure:            Layers 0-79   (all layers)
/// - work_output:         Layers 60-79  (last 25% - COOL zone, vs previous)
/// - equilibrium_distance: Layers 0-79  (variance across all)
#[deprecated(since = "0.2.0", note = "Use SignalSnapshot::compute_thermo() or ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermoSignals {
    /// Heat input: Total energy entering system (sum of squared activations)
    /// Layers: 0 to n/4 (e.g., 0-19 for 80 layers) - HOT zone
    pub heat_input: f64,
    /// Cooling rate: Energy dissipation rate (positive = cooling)
    /// Layers: n/4 to 3n/4 (e.g., 20-59 for 80 layers) - WARM zone
    pub cooling_rate: f64,
    /// Temperature: Average kinetic energy (mean squared activation)
    /// Layers: 0-n (all layers)
    pub temperature: f64,
    /// Pressure: Energy concentration (total energy / active volume)
    /// Layers: 0-n (all layers)
    pub pressure: f64,
    /// Work output: Useful energy extracted (late layer energy change)
    /// Layers: 3n/4 to n (e.g., 60-79 for 80 layers) - COOL zone
    pub work_output: f64,
    /// Equilibrium distance: How far from thermal equilibrium
    /// Layers: 0-n (std dev of layer energies)
    pub equilibrium_distance: f64,
}

/// Topological signals - MANIFOLD FRAME
/// Interprets activations as points on a learned manifold
///
/// Layer mapping (80-layer model):
/// - expansion:       Layers 0-26   (first 33% - representation spreading)
/// - contraction:     Layers 53-79  (last 33% - dimensionality reduction)
/// - active_dims:     Layers 0-79   (all layers - participation ratio)
/// - curvature:       Layers 1-78   (all but edges - second derivative)
/// - attractor_shift: Layers 0-79   (all layers, vs previous turn)
/// - basin_stability: Layers 0-79   (all layers - std dev variance)
#[deprecated(since = "0.2.0", note = "Use SignalSnapshot::compute_topo() or ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopoSignals {
    /// Expansion rate: Rate of representational spreading
    /// Layers: 0 to n/3 (e.g., 0-26 for 80 layers)
    pub expansion: f64,
    /// Contraction rate: Rate of dimensionality reduction
    /// Layers: 2n/3 to n (e.g., 53-79 for 80 layers)
    pub contraction: f64,
    /// Active dimensions: Effective dimensionality via participation ratio
    /// Layers: 0-n (all layers)
    pub active_dims: f64,
    /// Curvature: Local manifold bending (mean |second derivative|)
    /// Layers: 1 to n-1 (all but edges)
    pub curvature: f64,
    /// Attractor shift: L2 distance between consecutive state vectors
    /// Layers: 0-n (all layers, vs previous turn)
    pub attractor_shift: f64,
    /// Basin stability: Inverse of local sensitivity
    /// Layers: 0-n (1 / (1 + std_dev_variance))
    pub basin_stability: f64,
}

/// Multi-frame signals: All interpretations of the same data
///
/// Note: Consider using SignalSnapshot instead, which computes secondary frames on-demand.
#[allow(deprecated)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiFrameSignals {
    /// Biological frame (neurotransmitter analogs)
    pub biological: ZoneSignals,
    /// Information-theoretic frame (Shannon)
    pub information: InfoSignals,
    /// Thermodynamic frame (physics)
    pub thermodynamic: ThermoSignals,
    /// Topological frame (manifold)
    pub topological: TopoSignals,
    /// Raw layer statistics (for custom analysis)
    pub layer_stats: Vec<LayerSignals>,
}

// ============================================================================
// ARCHITECTURAL SIGNALS (First Principles)
// ============================================================================
//
// These signals are based on the actual transformer architecture, not linear
// layer parameterization. They measure what the components actually do.
//
// Llama 3 Architecture:
// - Pre-norm (LayerNorm before attention/MLP)
// - Grouped Query Attention (GQA): 8 KV heads, 64 Q heads (70B)
// - SwiGLU MLP activation
// - RoPE positional encoding
// - Residual stream: x = x + attn(norm(x)) + mlp(norm(x + attn))
//
// ============================================================================

/// Per-head attention signals (not averaged)
/// For 70B: 80 layers × 64 heads = 5,120 individual head signals
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadSignal {
    pub layer: usize,
    pub head: usize,
    /// Mean attention entropy (how focused is this head?)
    pub entropy: f64,
    /// Attention to previous token (is this a "previous token head"?)
    pub prev_token_attn: f64,
    /// Attention to first token (BOS attention pattern)
    pub bos_attn: f64,
    /// Diagonal attention strength (attending to same position)
    pub diagonal_attn: f64,
    /// Off-diagonal spread (attending broadly vs narrowly)
    pub spread: f64,
    /// Value norm (magnitude of what this head writes)
    pub value_norm: f64,
}

/// Attention pattern archetypes discovered through clustering
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HeadArchetype {
    /// Attends strongly to previous token
    PreviousToken,
    /// Copies patterns (induction head)
    Induction,
    /// Attends to BOS/first token
    BOSAttender,
    /// Broad/uniform attention
    Broadcast,
    /// Narrow/focused attention
    Focused,
    /// Attends to duplicate tokens
    DuplicateToken,
    /// Unknown/mixed pattern
    Unknown,
}

/// Classified head with archetype
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[allow(deprecated)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassifiedHead {
    pub layer: usize,
    pub head: usize,
    pub archetype: HeadArchetype,
    pub confidence: f64,
    pub signal: HeadSignal,
}

/// MLP activation signals (separate from attention)
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MLPSignal {
    pub layer: usize,
    /// Gate activation sparsity (SwiGLU gate)
    pub gate_sparsity: f64,
    /// Gate activation magnitude
    pub gate_magnitude: f64,
    /// Up projection norm
    pub up_norm: f64,
    /// Down projection norm (output magnitude)
    pub down_norm: f64,
    /// Activation pattern entropy
    pub activation_entropy: f64,
}

/// Residual stream analysis
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResidualSignal {
    pub layer: usize,
    /// Norm of residual stream before this layer
    pub input_norm: f64,
    /// Norm of attention contribution
    pub attn_contribution_norm: f64,
    /// Norm of MLP contribution
    pub mlp_contribution_norm: f64,
    /// Cosine similarity: residual vs attention contribution
    pub attn_alignment: f64,
    /// Cosine similarity: residual vs MLP contribution
    pub mlp_alignment: f64,
    /// Fraction of output from attention (vs MLP)
    pub attn_fraction: f64,
}

/// Layer-level architectural signals
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[allow(deprecated)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerArchSignal {
    pub layer: usize,
    /// Attention block signals
    pub attention: LayerAttentionSignal,
    /// MLP block signals
    pub mlp: MLPSignal,
    /// Residual stream signals
    pub residual: ResidualSignal,
}

/// Aggregated attention signals for a layer (from all heads)
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[allow(deprecated)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerAttentionSignal {
    pub layer: usize,
    /// Number of heads classified as each archetype
    pub archetype_counts: ArchetypeCounts,
    /// Mean entropy across all heads
    pub mean_entropy: f64,
    /// Variance in entropy (head specialization indicator)
    pub entropy_variance: f64,
    /// Total attention to context (vs BOS sink)
    pub context_attention: f64,
    /// Causal mask utilization (how much of context is used)
    pub context_utilization: f64,
}

/// Count of heads per archetype
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArchetypeCounts {
    pub previous_token: usize,
    pub induction: usize,
    pub bos_attender: usize,
    pub broadcast: usize,
    pub focused: usize,
    pub duplicate_token: usize,
    pub unknown: usize,
}

/// Full architectural signal extraction
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[allow(deprecated)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitecturalSignals {
    /// Model configuration
    pub num_layers: usize,
    pub num_heads: usize,
    pub num_kv_heads: usize,

    /// Per-layer architectural signals
    pub layers: Vec<LayerArchSignal>,

    /// All classified heads (5,120 for 70B)
    pub heads: Vec<ClassifiedHead>,

    /// Global statistics
    pub global: GlobalArchSignals,
}

/// Global architectural statistics
#[deprecated(since = "0.2.0", note = "Per-head signals computed on-demand only; use ZoneSignals for primary signals")]
#[allow(deprecated)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalArchSignals {
    /// Total heads per archetype across all layers
    pub total_archetype_counts: ArchetypeCounts,

    /// Layer where attention contribution peaks
    pub peak_attention_layer: usize,
    /// Layer where MLP contribution peaks
    pub peak_mlp_layer: usize,

    /// Attention vs MLP balance (0 = all attention, 1 = all MLP)
    pub attn_mlp_balance: f64,

    /// Residual stream growth rate
    pub residual_growth_rate: f64,

    /// Information bottleneck layer (minimum residual norm)
    pub bottleneck_layer: Option<usize>,

    /// Phase transition layers (sudden changes in signal patterns)
    pub phase_transitions: Vec<usize>,
}

/// Extract KV cache from MLX response
///
/// MLX returns KV cache as nested arrays. We need to parse this into our format.
pub fn extract_kv_cache_from_mlx(
    response: &crate::mlx::ChatCompletionWithKV,
) -> Result<KVCache, String> {
    let kv = response
        .kv_cache
        .as_ref()
        .ok_or_else(|| "No KV cache in response".to_string())?;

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
    kv.keys
        .iter()
        .enumerate()
        .map(|(layer_idx, keys)| {
            let values = &kv.values[layer_idx];

            // Compute statistics
            let n = keys.len() as f64;
            let mean_abs_k = keys.iter().map(|&x| x.abs() as f64).sum::<f64>() / n;
            let mean_abs_v = values.iter().map(|&x| x.abs() as f64).sum::<f64>() / n;

            let max_abs = keys
                .iter()
                .chain(values.iter())
                .map(|&x| x.abs())
                .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
                .unwrap_or(0.0) as f64;

            // Sparsity: fraction near zero
            let threshold = 0.01;
            let near_zero = keys
                .iter()
                .chain(values.iter())
                .filter(|&&x| x.abs() < threshold)
                .count();
            let sparsity = near_zero as f64 / (keys.len() + values.len()) as f64;

            // Standard deviation
            let combined: Vec<f64> = keys
                .iter()
                .chain(values.iter())
                .map(|&x| x as f64)
                .collect();
            let mean = combined.iter().sum::<f64>() / combined.len() as f64;
            let variance =
                combined.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / combined.len() as f64;
            let std_dev = variance.sqrt();

            LayerSignals {
                layer_idx,
                mean_abs_k,
                mean_abs_v,
                max_abs,
                sparsity,
                std_dev,
            }
        })
        .collect()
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
                .sum::<f64>()
                / 10.0;
            let prev_mean = prev[10..20].iter().map(|s| s.mean_abs_v).sum::<f64>() / 10.0;
            curr_mean - prev_mean
        } else {
            0.0
        }
    } else {
        // First turn: use inverse of variance (low variance = stable)
        let mean = layer_signals[10..20.min(layer_signals.len())]
            .iter()
            .map(|s| s.mean_abs_v)
            .sum::<f64>()
            / 10.0;
        -mean.abs() // Negative to indicate initial state
    };

    // ACh (20-50): Attention entropy (higher = more focused)
    let ach = if layer_signals.len() >= 50 {
        // Use sparsity as proxy: higher sparsity = more focused attention
        let avg_sparsity = layer_signals[20..50]
            .iter()
            .map(|s| s.sparsity)
            .sum::<f64>()
            / 30.0;
        1.0 - avg_sparsity // Invert: low sparsity = high activation = high ACh
    } else {
        0.5
    };

    // NE (50-70): Peak activation (amplification)
    let ne = if layer_signals.len() >= 70 {
        layer_signals[50..70]
            .iter()
            .map(|s| s.max_abs)
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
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
                .sum::<f64>()
                / 10.0;
            let prev_mean = prev[70..80].iter().map(|s| s.mean_abs_v).sum::<f64>() / 10.0;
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
                .sum::<f64>()
                / 10.0
        } else {
            0.0
        }
    };

    ZoneSignals {
        glu,
        gaba,
        ach,
        ne,
        da,
    }
}

// ============================================================================
// INFORMATION-THEORETIC FRAME (Shannon)
// ============================================================================

/// Compute information-theoretic signals from layer statistics
#[allow(deprecated)]
pub fn compute_info_signals(
    layer_signals: &[LayerSignals],
    prev_signals: Option<&[LayerSignals]>,
) -> InfoSignals {
    let n_layers = layer_signals.len();
    if n_layers == 0 {
        return InfoSignals {
            bandwidth: 0.0,
            compression: 0.0,
            channel_utilization: 0.0,
            snr: 0.0,
            novelty: 0.0,
            redundancy: 1.0,
        };
    }

    // Bandwidth: Shannon entropy of activation distribution (early layers)
    // H(X) = -sum(p * log2(p)) where p is normalized activation
    let early_end = (n_layers / 4).max(1);
    let early_activations: Vec<f64> = layer_signals[..early_end]
        .iter()
        .map(|s| s.mean_abs_v.max(1e-10))
        .collect();
    let early_sum: f64 = early_activations.iter().sum();
    let bandwidth = if early_sum > 0.0 {
        -early_activations
            .iter()
            .map(|&a| {
                let p = a / early_sum;
                if p > 0.0 { p * p.log2() } else { 0.0 }
            })
            .sum::<f64>()
    } else {
        0.0
    };

    // Compression: Ratio of late layer entropy to early layer entropy
    let late_start = (3 * n_layers / 4).min(n_layers - 1);
    let late_activations: Vec<f64> = layer_signals[late_start..]
        .iter()
        .map(|s| s.mean_abs_v.max(1e-10))
        .collect();
    let late_sum: f64 = late_activations.iter().sum();
    let late_entropy = if late_sum > 0.0 {
        -late_activations
            .iter()
            .map(|&a| {
                let p = a / late_sum;
                if p > 0.0 { p * p.log2() } else { 0.0 }
            })
            .sum::<f64>()
    } else {
        0.0
    };
    let compression = if bandwidth > 0.0 {
        1.0 - (late_entropy / bandwidth).min(1.0)
    } else {
        0.0
    };

    // Channel utilization: 1 - average sparsity (fraction of active channels)
    let avg_sparsity: f64 = layer_signals.iter().map(|s| s.sparsity).sum::<f64>() / n_layers as f64;
    let channel_utilization = 1.0 - avg_sparsity;

    // SNR: Peak activation / mean activation (in dB)
    let mean_activation: f64 = layer_signals.iter().map(|s| s.mean_abs_v).sum::<f64>() / n_layers as f64;
    let peak_activation: f64 = layer_signals
        .iter()
        .map(|s| s.max_abs)
        .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .unwrap_or(0.0);
    let snr = if mean_activation > 0.0 {
        20.0 * (peak_activation / mean_activation).log10()
    } else {
        0.0
    };

    // Novelty: KL divergence from previous turn (approximated)
    let novelty = if let Some(prev) = prev_signals {
        let min_len = n_layers.min(prev.len());
        let mut kl_div = 0.0;
        for i in 0..min_len {
            let p = layer_signals[i].mean_abs_v.max(1e-10);
            let q = prev[i].mean_abs_v.max(1e-10);
            kl_div += p * (p / q).ln();
        }
        (kl_div / min_len as f64).abs().min(10.0) / 10.0 // Normalize to 0-1
    } else {
        0.5 // First turn: neutral novelty
    };

    // Redundancy: Inverse of novelty
    let redundancy = 1.0 - novelty;

    InfoSignals {
        bandwidth,
        compression,
        channel_utilization,
        snr,
        novelty,
        redundancy,
    }
}

// ============================================================================
// THERMODYNAMIC FRAME (Physics)
// ============================================================================

/// Compute thermodynamic signals from layer statistics
#[allow(deprecated)]
pub fn compute_thermo_signals(
    layer_signals: &[LayerSignals],
    prev_signals: Option<&[LayerSignals]>,
) -> ThermoSignals {
    let n_layers = layer_signals.len();
    if n_layers == 0 {
        return ThermoSignals {
            heat_input: 0.0,
            cooling_rate: 0.0,
            temperature: 0.0,
            pressure: 0.0,
            work_output: 0.0,
            equilibrium_distance: 0.0,
        };
    }

    // Energy = sum of squared activations (E = 0.5 * m * v^2 analog)
    let layer_energies: Vec<f64> = layer_signals
        .iter()
        .map(|s| s.mean_abs_v.powi(2) + s.std_dev.powi(2))
        .collect();

    // Heat input: Total energy in early layers (first 25%)
    let early_end = (n_layers / 4).max(1);
    let heat_input: f64 = layer_energies[..early_end].iter().sum();

    // Temperature: Average kinetic energy across all layers
    let temperature: f64 = layer_energies.iter().sum::<f64>() / n_layers as f64;

    // Pressure: Energy concentration (total energy / active volume)
    // Active volume = 1 - sparsity
    let active_volume: f64 = layer_signals
        .iter()
        .map(|s| 1.0 - s.sparsity)
        .sum::<f64>()
        / n_layers as f64;
    let pressure = if active_volume > 0.01 {
        temperature / active_volume
    } else {
        temperature * 100.0 // High pressure when volume is tiny
    };

    // Cooling rate: Change in mid-layer energy (negative = cooling)
    let mid_start = n_layers / 4;
    let mid_end = (3 * n_layers / 4).min(n_layers);
    let cooling_rate = if let Some(prev) = prev_signals {
        if prev.len() >= mid_end {
            let curr_mid_energy: f64 = layer_energies[mid_start..mid_end].iter().sum();
            let prev_mid_energy: f64 = prev[mid_start..mid_end]
                .iter()
                .map(|s| s.mean_abs_v.powi(2) + s.std_dev.powi(2))
                .sum();
            prev_mid_energy - curr_mid_energy // Positive = cooling
        } else {
            0.0
        }
    } else {
        0.0
    };

    // Work output: Energy change in late layers (positive = work done)
    let late_start = (3 * n_layers / 4).min(n_layers - 1);
    let work_output = if let Some(prev) = prev_signals {
        if prev.len() > late_start {
            let curr_late_energy: f64 = layer_energies[late_start..].iter().sum();
            let prev_late_energy: f64 = prev[late_start..]
                .iter()
                .map(|s| s.mean_abs_v.powi(2) + s.std_dev.powi(2))
                .sum();
            curr_late_energy - prev_late_energy
        } else {
            0.0
        }
    } else {
        layer_energies[late_start..].iter().sum()
    };

    // Equilibrium distance: Variance of layer energies (0 = uniform = equilibrium)
    let mean_energy = temperature;
    let equilibrium_distance: f64 = layer_energies
        .iter()
        .map(|&e| (e - mean_energy).powi(2))
        .sum::<f64>()
        / n_layers as f64;

    ThermoSignals {
        heat_input,
        cooling_rate,
        temperature,
        pressure,
        work_output,
        equilibrium_distance: equilibrium_distance.sqrt(), // Return std dev
    }
}

// ============================================================================
// TOPOLOGICAL FRAME (Manifold)
// ============================================================================

/// Compute topological signals from layer statistics
#[allow(deprecated)]
pub fn compute_topo_signals(
    layer_signals: &[LayerSignals],
    prev_signals: Option<&[LayerSignals]>,
) -> TopoSignals {
    let n_layers = layer_signals.len();
    if n_layers == 0 {
        return TopoSignals {
            expansion: 0.0,
            contraction: 0.0,
            active_dims: 0.0,
            curvature: 0.0,
            attractor_shift: 0.0,
            basin_stability: 1.0,
        };
    }

    // Expansion: Rate of std_dev increase in early layers
    let early_end = (n_layers / 3).max(2);
    let expansion = if early_end >= 2 {
        let first_std = layer_signals[0].std_dev;
        let early_std = layer_signals[early_end - 1].std_dev;
        (early_std - first_std) / early_end as f64
    } else {
        0.0
    };

    // Contraction: Rate of std_dev decrease in late layers
    let late_start = (2 * n_layers / 3).min(n_layers - 2);
    let contraction = if late_start < n_layers - 1 {
        let late_std = layer_signals[late_start].std_dev;
        let last_std = layer_signals[n_layers - 1].std_dev;
        (late_std - last_std) / (n_layers - late_start) as f64
    } else {
        0.0
    };

    // Active dimensions: Participation ratio (effective dimensionality)
    // PR = (sum of activations)^2 / sum of (activations^2)
    let activations: Vec<f64> = layer_signals.iter().map(|s| s.mean_abs_v).collect();
    let sum_act: f64 = activations.iter().sum();
    let sum_act_sq: f64 = activations.iter().map(|&a| a.powi(2)).sum();
    let active_dims = if sum_act_sq > 0.0 {
        sum_act.powi(2) / sum_act_sq
    } else {
        0.0
    };

    // Curvature: Second derivative of activation profile (mean absolute)
    let curvature = if n_layers >= 3 {
        let mut total_curvature = 0.0;
        for i in 1..n_layers - 1 {
            let second_deriv = layer_signals[i + 1].mean_abs_v
                - 2.0 * layer_signals[i].mean_abs_v
                + layer_signals[i - 1].mean_abs_v;
            total_curvature += second_deriv.abs();
        }
        total_curvature / (n_layers - 2) as f64
    } else {
        0.0
    };

    // Attractor shift: L2 distance between current and previous state vectors
    let attractor_shift = if let Some(prev) = prev_signals {
        let min_len = n_layers.min(prev.len());
        let distance_sq: f64 = (0..min_len)
            .map(|i| (layer_signals[i].mean_abs_v - prev[i].mean_abs_v).powi(2))
            .sum();
        distance_sq.sqrt()
    } else {
        0.0
    };

    // Basin stability: Inverse of local sensitivity
    // Approximated by inverse of std_dev variance (low variance = stable basin)
    let mean_std: f64 = layer_signals.iter().map(|s| s.std_dev).sum::<f64>() / n_layers as f64;
    let std_variance: f64 = layer_signals
        .iter()
        .map(|s| (s.std_dev - mean_std).powi(2))
        .sum::<f64>()
        / n_layers as f64;
    let basin_stability = 1.0 / (1.0 + std_variance.sqrt());

    TopoSignals {
        expansion,
        contraction,
        active_dims,
        curvature,
        attractor_shift,
        basin_stability,
    }
}

// ============================================================================
// MULTI-FRAME COMPUTATION
// ============================================================================

/// Compute all signal framings from a single KV cache
#[allow(deprecated)]
pub fn compute_multi_frame_signals(
    kv: &KVCache,
    prev_layer_signals: Option<&[LayerSignals]>,
) -> MultiFrameSignals {
    // First compute raw layer statistics
    let layer_stats = compute_layer_signals(kv);

    // Then compute each framing from the same raw data
    let biological = compute_zone_signals(&layer_stats, prev_layer_signals);
    let information = compute_info_signals(&layer_stats, prev_layer_signals);
    let thermodynamic = compute_thermo_signals(&layer_stats, prev_layer_signals);
    let topological = compute_topo_signals(&layer_stats, prev_layer_signals);

    MultiFrameSignals {
        biological,
        information,
        thermodynamic,
        topological,
        layer_stats,
    }
}

/// Compute all signal framings from pre-computed layer statistics
#[allow(deprecated)]
pub fn compute_multi_frame_from_layers(
    layer_signals: &[LayerSignals],
    prev_signals: Option<&[LayerSignals]>,
) -> MultiFrameSignals {
    let biological = compute_zone_signals(layer_signals, prev_signals);
    let information = compute_info_signals(layer_signals, prev_signals);
    let thermodynamic = compute_thermo_signals(layer_signals, prev_signals);
    let topological = compute_topo_signals(layer_signals, prev_signals);

    MultiFrameSignals {
        biological,
        information,
        thermodynamic,
        topological,
        layer_stats: layer_signals.to_vec(),
    }
}

// ============================================================================
// ARCHITECTURAL SIGNAL COMPUTATION (First Principles)
// ============================================================================

/// Compute per-head signals from attention weights
pub fn compute_head_signal(
    attention: &[Vec<f32>],  // [seq_len][seq_len] for this head
    values: &[f32],          // [seq_len * head_dim] for this head
    layer: usize,
    head: usize,
    _head_dim: usize,
) -> HeadSignal {
    let seq_len = attention.len();
    if seq_len == 0 {
        return HeadSignal {
            layer, head,
            entropy: 0.0,
            prev_token_attn: 0.0,
            bos_attn: 0.0,
            diagonal_attn: 0.0,
            spread: 0.0,
            value_norm: 0.0,
        };
    }

    // Compute mean entropy across all positions
    let mut total_entropy = 0.0;
    let mut total_prev_token = 0.0;
    let mut total_bos = 0.0;
    let mut total_diagonal = 0.0;

    for (pos, attn_row) in attention.iter().enumerate() {
        // Entropy: H = -sum(p * log(p))
        let entropy: f64 = attn_row.iter()
            .map(|&p| {
                let p = p as f64;
                if p > 1e-10 { -p * p.ln() } else { 0.0 }
            })
            .sum();
        total_entropy += entropy;

        // Previous token attention (position pos-1)
        if pos > 0 && pos - 1 < attn_row.len() {
            total_prev_token += attn_row[pos - 1] as f64;
        }

        // BOS attention (position 0)
        if !attn_row.is_empty() {
            total_bos += attn_row[0] as f64;
        }

        // Diagonal attention (position pos)
        if pos < attn_row.len() {
            total_diagonal += attn_row[pos] as f64;
        }
    }

    let n = seq_len as f64;
    let entropy = total_entropy / n;
    let prev_token_attn = total_prev_token / n;
    let bos_attn = total_bos / n;
    let diagonal_attn = total_diagonal / n;

    // Spread: inverse of Gini coefficient (0 = focused, 1 = spread)
    let spread = entropy / (seq_len as f64).ln().max(1.0); // Normalize by max entropy

    // Value norm
    let value_norm = if !values.is_empty() {
        let sum_sq: f64 = values.iter().map(|&v| (v as f64).powi(2)).sum();
        (sum_sq / values.len() as f64).sqrt()
    } else {
        0.0
    };

    HeadSignal {
        layer, head,
        entropy,
        prev_token_attn,
        bos_attn,
        diagonal_attn,
        spread,
        value_norm,
    }
}

/// Classify a head into an archetype based on its signal
pub fn classify_head(signal: &HeadSignal) -> (HeadArchetype, f64) {
    // Thresholds (these should be tuned empirically)
    const PREV_TOKEN_THRESHOLD: f64 = 0.3;
    const BOS_THRESHOLD: f64 = 0.4;
    const DIAGONAL_THRESHOLD: f64 = 0.3;
    const SPREAD_LOW: f64 = 0.3;
    const SPREAD_HIGH: f64 = 0.7;

    // Check for previous token head
    if signal.prev_token_attn > PREV_TOKEN_THRESHOLD {
        let confidence = (signal.prev_token_attn - PREV_TOKEN_THRESHOLD) / (1.0 - PREV_TOKEN_THRESHOLD);
        return (HeadArchetype::PreviousToken, confidence.min(1.0));
    }

    // Check for BOS attender
    if signal.bos_attn > BOS_THRESHOLD {
        let confidence = (signal.bos_attn - BOS_THRESHOLD) / (1.0 - BOS_THRESHOLD);
        return (HeadArchetype::BOSAttender, confidence.min(1.0));
    }

    // Check for diagonal/copy pattern (potential induction)
    if signal.diagonal_attn > DIAGONAL_THRESHOLD && signal.spread < SPREAD_LOW {
        // Induction heads typically have focused attention with diagonal component
        return (HeadArchetype::Induction, signal.diagonal_attn.min(1.0));
    }

    // Check for broadcast (uniform attention)
    if signal.spread > SPREAD_HIGH {
        let confidence = (signal.spread - SPREAD_HIGH) / (1.0 - SPREAD_HIGH);
        return (HeadArchetype::Broadcast, confidence.min(1.0));
    }

    // Check for focused attention
    if signal.spread < SPREAD_LOW {
        let confidence = (SPREAD_LOW - signal.spread) / SPREAD_LOW;
        return (HeadArchetype::Focused, confidence.min(1.0));
    }

    // Default to unknown
    (HeadArchetype::Unknown, 0.5)
}

/// Compute residual stream signals for a layer
pub fn compute_residual_signal(
    input_norm: f64,
    attn_output_norm: f64,
    mlp_output_norm: f64,
    attn_alignment: f64,  // Cosine sim of attn output with residual
    mlp_alignment: f64,   // Cosine sim of MLP output with residual
    layer: usize,
) -> ResidualSignal {
    let total_contribution = attn_output_norm + mlp_output_norm;
    let attn_fraction = if total_contribution > 0.0 {
        attn_output_norm / total_contribution
    } else {
        0.5
    };

    ResidualSignal {
        layer,
        input_norm,
        attn_contribution_norm: attn_output_norm,
        mlp_contribution_norm: mlp_output_norm,
        attn_alignment,
        mlp_alignment,
        attn_fraction,
    }
}

/// Compute MLP signals for a layer
pub fn compute_mlp_signal(
    gate_activations: &[f32],
    up_activations: &[f32],
    down_output: &[f32],
    layer: usize,
) -> MLPSignal {
    // Gate sparsity (SwiGLU: how many gates are "off")
    let gate_sparsity = if !gate_activations.is_empty() {
        let near_zero = gate_activations.iter().filter(|&&x| x.abs() < 0.01).count();
        near_zero as f64 / gate_activations.len() as f64
    } else {
        0.0
    };

    // Gate magnitude
    let gate_magnitude = if !gate_activations.is_empty() {
        gate_activations.iter().map(|&x| x.abs() as f64).sum::<f64>() / gate_activations.len() as f64
    } else {
        0.0
    };

    // Up projection norm
    let up_norm = if !up_activations.is_empty() {
        let sum_sq: f64 = up_activations.iter().map(|&x| (x as f64).powi(2)).sum();
        (sum_sq / up_activations.len() as f64).sqrt()
    } else {
        0.0
    };

    // Down projection norm
    let down_norm = if !down_output.is_empty() {
        let sum_sq: f64 = down_output.iter().map(|&x| (x as f64).powi(2)).sum();
        (sum_sq / down_output.len() as f64).sqrt()
    } else {
        0.0
    };

    // Activation entropy
    let activation_entropy = if !gate_activations.is_empty() {
        let sum: f64 = gate_activations.iter().map(|&x| x.abs() as f64).sum();
        if sum > 0.0 {
            -gate_activations.iter()
                .map(|&x| {
                    let p = x.abs() as f64 / sum;
                    if p > 1e-10 { p * p.ln() } else { 0.0 }
                })
                .sum::<f64>()
        } else {
            0.0
        }
    } else {
        0.0
    };

    MLPSignal {
        layer,
        gate_sparsity,
        gate_magnitude,
        up_norm,
        down_norm,
        activation_entropy,
    }
}

/// Aggregate head signals into layer-level attention signal
pub fn aggregate_layer_attention(heads: &[ClassifiedHead], layer: usize) -> LayerAttentionSignal {
    let layer_heads: Vec<_> = heads.iter().filter(|h| h.layer == layer).collect();

    if layer_heads.is_empty() {
        return LayerAttentionSignal {
            layer,
            archetype_counts: ArchetypeCounts::default(),
            mean_entropy: 0.0,
            entropy_variance: 0.0,
            context_attention: 0.0,
            context_utilization: 0.0,
        };
    }

    // Count archetypes
    let mut counts = ArchetypeCounts::default();
    for head in &layer_heads {
        match head.archetype {
            HeadArchetype::PreviousToken => counts.previous_token += 1,
            HeadArchetype::Induction => counts.induction += 1,
            HeadArchetype::BOSAttender => counts.bos_attender += 1,
            HeadArchetype::Broadcast => counts.broadcast += 1,
            HeadArchetype::Focused => counts.focused += 1,
            HeadArchetype::DuplicateToken => counts.duplicate_token += 1,
            HeadArchetype::Unknown => counts.unknown += 1,
        }
    }

    // Entropy statistics
    let entropies: Vec<f64> = layer_heads.iter().map(|h| h.signal.entropy).collect();
    let mean_entropy = entropies.iter().sum::<f64>() / entropies.len() as f64;
    let entropy_variance = entropies.iter()
        .map(|&e| (e - mean_entropy).powi(2))
        .sum::<f64>() / entropies.len() as f64;

    // Context attention (1 - BOS attention)
    let context_attention = 1.0 - layer_heads.iter()
        .map(|h| h.signal.bos_attn)
        .sum::<f64>() / layer_heads.len() as f64;

    // Context utilization (spread indicates how much of context is used)
    let context_utilization = layer_heads.iter()
        .map(|h| h.signal.spread)
        .sum::<f64>() / layer_heads.len() as f64;

    LayerAttentionSignal {
        layer,
        archetype_counts: counts,
        mean_entropy,
        entropy_variance,
        context_attention,
        context_utilization,
    }
}

/// Compute global architectural statistics
pub fn compute_global_arch_signals(layers: &[LayerArchSignal], heads: &[ClassifiedHead]) -> GlobalArchSignals {
    // Count total archetypes
    let mut total_counts = ArchetypeCounts::default();
    for head in heads {
        match head.archetype {
            HeadArchetype::PreviousToken => total_counts.previous_token += 1,
            HeadArchetype::Induction => total_counts.induction += 1,
            HeadArchetype::BOSAttender => total_counts.bos_attender += 1,
            HeadArchetype::Broadcast => total_counts.broadcast += 1,
            HeadArchetype::Focused => total_counts.focused += 1,
            HeadArchetype::DuplicateToken => total_counts.duplicate_token += 1,
            HeadArchetype::Unknown => total_counts.unknown += 1,
        }
    }

    // Find peak attention and MLP layers
    let (peak_attention_layer, _) = layers.iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            a.residual.attn_contribution_norm
                .partial_cmp(&b.residual.attn_contribution_norm)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or((0, &layers[0]));

    let (peak_mlp_layer, _) = layers.iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            a.residual.mlp_contribution_norm
                .partial_cmp(&b.residual.mlp_contribution_norm)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or((0, &layers[0]));

    // Attention vs MLP balance
    let total_attn: f64 = layers.iter().map(|l| l.residual.attn_contribution_norm).sum();
    let total_mlp: f64 = layers.iter().map(|l| l.residual.mlp_contribution_norm).sum();
    let attn_mlp_balance = if total_attn + total_mlp > 0.0 {
        total_mlp / (total_attn + total_mlp)
    } else {
        0.5
    };

    // Residual growth rate
    let residual_growth_rate = if layers.len() >= 2 {
        let first_norm = layers.first().map(|l| l.residual.input_norm).unwrap_or(0.0);
        let last_norm = layers.last().map(|l| l.residual.input_norm).unwrap_or(0.0);
        if first_norm > 0.0 {
            (last_norm / first_norm).ln() / layers.len() as f64
        } else {
            0.0
        }
    } else {
        0.0
    };

    // Find bottleneck layer (minimum residual norm)
    let bottleneck_layer = layers.iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.residual.input_norm
                .partial_cmp(&b.residual.input_norm)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i);

    // Detect phase transitions (large changes in attention fraction)
    let mut phase_transitions = Vec::new();
    if layers.len() >= 3 {
        for i in 1..layers.len() - 1 {
            let prev_frac = layers[i - 1].residual.attn_fraction;
            let curr_frac = layers[i].residual.attn_fraction;
            let next_frac = layers[i + 1].residual.attn_fraction;

            // Check for sudden change (second derivative)
            let acceleration = (next_frac - curr_frac) - (curr_frac - prev_frac);
            if acceleration.abs() > 0.1 {  // Threshold for "sudden" change
                phase_transitions.push(i);
            }
        }
    }

    GlobalArchSignals {
        total_archetype_counts: total_counts,
        peak_attention_layer,
        peak_mlp_layer,
        attn_mlp_balance,
        residual_growth_rate,
        bottleneck_layer,
        phase_transitions,
    }
}

/// Compute full architectural signals from KV cache with attention weights
///
/// Note: This requires the full attention weights, not just KV cache.
/// If attention weights are not available, use compute_architectural_signals_from_kv
/// which approximates from KV statistics only.
pub fn compute_architectural_signals(
    kv: &KVCache,
    _mlp_activations: Option<&[Vec<f32>]>,  // Optional MLP intermediate activations
) -> ArchitecturalSignals {
    let num_layers = kv.keys.len();
    let num_heads = kv.num_heads;
    let num_kv_heads = kv.num_heads;  // Assume same for now, should come from config
    let head_dim = kv.head_dim;

    let mut all_heads: Vec<ClassifiedHead> = Vec::new();
    let mut layer_signals: Vec<LayerArchSignal> = Vec::new();

    for layer in 0..num_layers {
        // Process each head
        let mut layer_head_signals = Vec::new();

        for head in 0..num_heads {
            // Extract attention for this head if available
            let head_attention: Vec<Vec<f32>> = if let Some(ref attn) = kv.attention {
                if layer < attn.len() && head < attn[layer].len() {
                    attn[layer][head].clone()
                } else {
                    vec![]
                }
            } else {
                vec![]
            };

            // Extract values for this head
            let head_values: Vec<f32> = (0..kv.seq_len)
                .flat_map(|seq_idx| {
                    let start = seq_idx * num_heads * head_dim + head * head_dim;
                    let end = start + head_dim;
                    if end <= kv.values[layer].len() {
                        kv.values[layer][start..end].iter().copied().collect::<Vec<_>>()
                    } else {
                        vec![]
                    }
                })
                .collect();

            let signal = compute_head_signal(&head_attention, &head_values, layer, head, head_dim);
            let (archetype, confidence) = classify_head(&signal);

            let classified = ClassifiedHead {
                layer,
                head,
                archetype,
                confidence,
                signal: signal.clone(),
            };

            layer_head_signals.push(classified.clone());
            all_heads.push(classified);
        }

        // Aggregate layer attention
        let layer_attention = aggregate_layer_attention(&layer_head_signals, layer);

        // Compute MLP signal (placeholder if no MLP activations)
        let mlp_signal = MLPSignal {
            layer,
            gate_sparsity: 0.0,
            gate_magnitude: 0.0,
            up_norm: 0.0,
            down_norm: 0.0,
            activation_entropy: 0.0,
        };

        // Compute residual signal from KV norms
        let input_norm = kv.values[layer].iter()
            .map(|&v| (v as f64).powi(2))
            .sum::<f64>()
            .sqrt() / kv.values[layer].len() as f64;

        let attn_contribution_norm = layer_attention.mean_entropy * layer_attention.context_attention;
        let mlp_contribution_norm = input_norm * 0.5;  // Placeholder

        let residual = compute_residual_signal(
            input_norm,
            attn_contribution_norm,
            mlp_contribution_norm,
            0.5,  // Placeholder alignment
            0.5,
            layer,
        );

        layer_signals.push(LayerArchSignal {
            layer,
            attention: layer_attention,
            mlp: mlp_signal,
            residual,
        });
    }

    let global = compute_global_arch_signals(&layer_signals, &all_heads);

    ArchitecturalSignals {
        num_layers,
        num_heads,
        num_kv_heads,
        layers: layer_signals,
        heads: all_heads,
        global,
    }
}

/// Compute per-head signals (5120 signals: 80 layers × 64 heads)
pub fn compute_per_head_signals(kv: &KVCache) -> Vec<Vec<PerHeadSignals>> {
    kv.values
        .iter()
        .enumerate()
        .map(|(layer_idx, values)| {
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
                let max_abs = head_values
                    .iter()
                    .map(|&x| x.abs())
                    .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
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
        })
        .collect()
}

/// Convert zone signals to legacy neurotransmitter format with real metrics
pub fn zone_to_neurotransmitter(
    zone: &ZoneSignals,
    kv: &KVCache,
    token_idx: i32,
) -> crate::python::NeurotransmitterSignals {
    // Compute real entropy from attention weights if available
    let entropy = compute_attention_entropy(kv, token_idx as usize);

    // Compute perplexity from KV cache activations
    let perplexity = compute_perplexity_from_kv(kv, token_idx as usize);

    // Compute attention sparsity (Gini coefficient)
    let attention_sparsity = compute_attention_sparsity(kv, token_idx as usize);

    crate::python::NeurotransmitterSignals {
        turn_idx: 0, // Set externally
        token_idx,
        glutamate: normalize_signal(zone.glu, 0.0, 10.0),
        gaba: normalize_signal(zone.gaba.abs(), 0.0, 1.0), // Abs for display
        dopamine: normalize_signal(zone.da.max(0.0), 0.0, 1.0), // Positive only
        ne: normalize_signal(zone.ne, 0.0, 5.0),
        ach: zone.ach,                      // Already normalized
        serotonin: compute_serotonin(zone), // Stability metric
        entropy,
        perplexity,
        attention_sparsity,
    }
}

/// Normalize signal to 0-1 range
pub fn normalize_signal(value: f64, min: f64, max: f64) -> f64 {
    ((value - min) / (max - min)).clamp(0.0, 1.0)
}

/// Compute serotonin as stability metric
/// Low variance in GABA zone = high stability = high serotonin
fn compute_serotonin(zone: &ZoneSignals) -> f64 {
    // Use inverse of GABA variance as stability
    // If GABA is near zero (stable), serotonin is high
    1.0 / (1.0 + zone.gaba.abs())
}

/// Compute entropy from attention weights
/// H(p) = -sum(p * log(p))
fn compute_attention_entropy(kv: &KVCache, token_idx: usize) -> f64 {
    if let Some(ref attention) = kv.attention {
        if token_idx >= attention.len() {
            return 0.0;
        }

        // Average entropy across all layers and heads
        let mut total_entropy = 0.0;
        let mut count = 0;

        for layer_attn in attention.iter() {
            for head_attn in layer_attn.iter() {
                if token_idx < head_attn.len() {
                    let probs = &head_attn[token_idx];

                    // Normalize to ensure valid probability distribution
                    let sum: f32 = probs.iter().sum();
                    if sum > 0.0 {
                        let entropy: f64 = probs
                            .iter()
                            .map(|&p| {
                                let p_norm = (p / sum) as f64;
                                if p_norm > 0.0 {
                                    -p_norm * p_norm.ln()
                                } else {
                                    0.0
                                }
                            })
                            .sum();

                        total_entropy += entropy;
                        count += 1;
                    }
                }
            }
        }

        if count > 0 {
            total_entropy / count as f64
        } else {
            0.0
        }
    } else {
        // Fallback: compute entropy from KV values distribution
        compute_entropy_from_values(kv, token_idx)
    }
}

/// Compute entropy from KV values distribution (fallback when no attention weights)
fn compute_entropy_from_values(kv: &KVCache, token_idx: usize) -> f64 {
    let mut all_values = Vec::new();

    for layer_values in &kv.values {
        // Extract values for this token position
        let start = token_idx * kv.num_heads * kv.head_dim;
        let end = start + kv.num_heads * kv.head_dim;

        if end <= layer_values.len() {
            all_values.extend(layer_values[start..end].iter().map(|&v| v.abs() as f64));
        }
    }

    if all_values.is_empty() {
        return 0.0;
    }

    // Normalize to probability distribution
    let sum: f64 = all_values.iter().sum();
    if sum == 0.0 {
        return 0.0;
    }

    // Shannon entropy
    all_values
        .iter()
        .map(|&v| {
            let p = v / sum;
            if p > 0.0 {
                -p * p.ln()
            } else {
                0.0
            }
        })
        .sum()
}

/// Compute perplexity from KV cache activations
/// Perplexity = exp(cross_entropy)
/// Here we approximate using activation variance across layers
fn compute_perplexity_from_kv(kv: &KVCache, token_idx: usize) -> f64 {
    let mut layer_means = Vec::new();

    for layer_values in &kv.values {
        let start = token_idx * kv.num_heads * kv.head_dim;
        let end = start + kv.num_heads * kv.head_dim;

        if end <= layer_values.len() {
            let mean: f64 = layer_values[start..end]
                .iter()
                .map(|&v| v.abs() as f64)
                .sum::<f64>()
                / (kv.num_heads * kv.head_dim) as f64;
            layer_means.push(mean);
        }
    }

    if layer_means.is_empty() {
        return 1.0;
    }

    // Compute cross-entropy approximation from activation variance
    let mean: f64 = layer_means.iter().sum::<f64>() / layer_means.len() as f64;
    let variance: f64 =
        layer_means.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / layer_means.len() as f64;

    // Perplexity scales with activation uncertainty
    let cross_entropy = variance.ln().max(0.0);
    cross_entropy.exp()
}

/// Compute attention sparsity using Gini coefficient
/// Measures how concentrated attention is (0 = uniform, 1 = focused)
fn compute_attention_sparsity(kv: &KVCache, token_idx: usize) -> f64 {
    if let Some(ref attention) = kv.attention {
        // Collect all attention weights for this token across layers/heads
        let mut all_attention: Vec<f32> = Vec::new();

        for layer_attn in attention.iter() {
            for head_attn in layer_attn.iter() {
                if token_idx < head_attn.len() {
                    all_attention.extend(&head_attn[token_idx]);
                }
            }
        }

        if all_attention.is_empty() {
            return 0.0;
        }

        // Compute Gini coefficient
        all_attention.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let n = all_attention.len() as f64;
        let sum: f64 = all_attention.iter().map(|&x| x as f64).sum();

        if sum == 0.0 {
            return 0.0;
        }

        let mut gini_sum = 0.0;
        for (i, &val) in all_attention.iter().enumerate() {
            gini_sum += (i as f64 + 1.0) * val as f64;
        }

        (2.0 * gini_sum) / (n * sum) - (n + 1.0) / n
    } else {
        // Fallback: use L1/L2 ratio as sparsity measure
        compute_l1_l2_sparsity(kv, token_idx)
    }
}

/// Compute sparsity from L1/L2 ratio (fallback when no attention weights)
fn compute_l1_l2_sparsity(kv: &KVCache, token_idx: usize) -> f64 {
    let mut all_values = Vec::new();

    for layer_values in &kv.values {
        let start = token_idx * kv.num_heads * kv.head_dim;
        let end = start + kv.num_heads * kv.head_dim;

        if end <= layer_values.len() {
            all_values.extend(layer_values[start..end].iter().map(|&v| v.abs()));
        }
    }

    if all_values.is_empty() {
        return 0.0;
    }

    let l1: f32 = all_values.iter().sum();
    let l2: f32 = all_values.iter().map(|&x| x * x).sum::<f32>().sqrt();

    if l2 == 0.0 {
        return 0.0;
    }

    // Normalize to 0-1 range
    let sparsity = 1.0 - (l1 / (l2 * (all_values.len() as f32).sqrt()));
    sparsity.clamp(0.0, 1.0) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layer_signals_computation() {
        let kv = KVCache {
            keys: vec![vec![0.1, 0.2, 0.3, 0.4], vec![0.5, 0.6, 0.7, 0.8]],
            values: vec![vec![0.15, 0.25, 0.35, 0.45], vec![0.55, 0.65, 0.75, 0.85]],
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
        let curr_signals: Vec<LayerSignals> = (0..80)
            .map(|i| LayerSignals {
                layer_idx: i,
                mean_abs_k: 0.5,
                mean_abs_v: if i >= 10 && i < 20 { 0.3 } else { 0.5 },
                max_abs: 1.0,
                sparsity: 0.3,
                std_dev: 0.2,
            })
            .collect();

        let prev_signals: Vec<LayerSignals> = (0..80)
            .map(|i| LayerSignals {
                layer_idx: i,
                mean_abs_k: 0.5,
                mean_abs_v: if i >= 10 && i < 20 { 0.5 } else { 0.5 },
                max_abs: 1.0,
                sparsity: 0.3,
                std_dev: 0.2,
            })
            .collect();

        let zone = compute_zone_signals(&curr_signals, Some(&prev_signals));
        // GABA should be negative (consolidation: activity decreased)
        assert!(zone.gaba < 0.0);
    }

    // ========================================================================
    // MULTI-FRAME SIGNAL TESTS
    // ========================================================================

    fn create_test_layer_signals(n_layers: usize) -> Vec<LayerSignals> {
        (0..n_layers)
            .map(|i| {
                // Create a realistic activation profile:
                // - Early layers: moderate activation, expanding
                // - Middle layers: dip in activation (GABA zone analog)
                // - Late layers: high activation, stable
                let position = i as f64 / n_layers as f64;
                let activation = if position < 0.25 {
                    0.5 + position * 0.5 // Early: 0.5 -> 0.625
                } else if position < 0.5 {
                    0.625 - (position - 0.25) * 0.5 // Mid-early: dip
                } else if position < 0.75 {
                    0.5 + (position - 0.5) * 1.0 // Mid-late: rise
                } else {
                    0.75 + (position - 0.75) * 0.5 // Late: high
                };

                LayerSignals {
                    layer_idx: i,
                    mean_abs_k: activation * 0.9,
                    mean_abs_v: activation,
                    max_abs: activation * 2.0,
                    sparsity: 0.3 - position * 0.1, // Decreasing sparsity
                    std_dev: 0.1 + position * 0.1,  // Increasing std
                }
            })
            .collect()
    }

    #[test]
    fn test_info_signals() {
        let layer_signals = create_test_layer_signals(80);
        let info = compute_info_signals(&layer_signals, None);

        // Bandwidth should be positive (information entering)
        assert!(info.bandwidth > 0.0, "bandwidth should be > 0");

        // Compression should be between 0 and 1
        assert!(info.compression >= 0.0 && info.compression <= 1.0,
            "compression should be in [0,1], got {}", info.compression);

        // Channel utilization should be ~0.7 (1 - 0.3 average sparsity)
        assert!(info.channel_utilization > 0.5 && info.channel_utilization < 0.9,
            "channel_utilization should be ~0.7, got {}", info.channel_utilization);

        // SNR should be positive (peak > mean)
        assert!(info.snr > 0.0, "snr should be > 0");

        // First turn novelty should be 0.5 (neutral)
        assert!((info.novelty - 0.5).abs() < 0.01, "first turn novelty should be 0.5");
    }

    #[test]
    fn test_info_signals_with_delta() {
        let curr_signals = create_test_layer_signals(80);
        let mut prev_signals = create_test_layer_signals(80);

        // Make previous signals significantly different (50% lower)
        for s in prev_signals.iter_mut() {
            s.mean_abs_v *= 0.5;
        }

        let info = compute_info_signals(&curr_signals, Some(&prev_signals));

        // Novelty should be > 0 when signals differ (KL divergence based)
        // The exact value depends on the magnitude of change
        assert!(info.novelty > 0.01, "novelty should be > 0.01 when signals differ, got {}", info.novelty);

        // With different signals, redundancy should be < 1
        assert!(info.redundancy < 0.99, "redundancy should be < 0.99 when signals differ, got {}", info.redundancy);
    }

    #[test]
    fn test_thermo_signals() {
        let layer_signals = create_test_layer_signals(80);
        let thermo = compute_thermo_signals(&layer_signals, None);

        // Heat input should be positive
        assert!(thermo.heat_input > 0.0, "heat_input should be > 0");

        // Temperature should be positive (average energy)
        assert!(thermo.temperature > 0.0, "temperature should be > 0");

        // Pressure should be positive
        assert!(thermo.pressure > 0.0, "pressure should be > 0");

        // First turn cooling_rate should be 0
        assert!((thermo.cooling_rate).abs() < 0.01, "first turn cooling_rate should be ~0");

        // Work output on first turn should equal late layer energy
        assert!(thermo.work_output > 0.0, "work_output should be > 0 on first turn");
    }

    #[test]
    fn test_thermo_signals_cooling() {
        let curr_signals = create_test_layer_signals(80);
        let mut prev_signals = create_test_layer_signals(80);

        // Make previous mid-layers have higher energy (so current shows cooling)
        for s in prev_signals.iter_mut() {
            if s.layer_idx >= 20 && s.layer_idx < 60 {
                s.mean_abs_v *= 1.5;
                s.std_dev *= 1.3;
            }
        }

        let thermo = compute_thermo_signals(&curr_signals, Some(&prev_signals));

        // Should show positive cooling rate (energy decreased)
        assert!(thermo.cooling_rate > 0.0,
            "cooling_rate should be > 0 when mid-layer energy decreased, got {}", thermo.cooling_rate);
    }

    #[test]
    fn test_topo_signals() {
        let layer_signals = create_test_layer_signals(80);
        let topo = compute_topo_signals(&layer_signals, None);

        // Active dimensions should be > 1 (effective dimensionality)
        assert!(topo.active_dims > 1.0, "active_dims should be > 1, got {}", topo.active_dims);

        // Curvature should be >= 0
        assert!(topo.curvature >= 0.0, "curvature should be >= 0");

        // First turn attractor_shift should be 0
        assert!((topo.attractor_shift).abs() < 0.01, "first turn attractor_shift should be ~0");

        // Basin stability should be in (0, 1]
        assert!(topo.basin_stability > 0.0 && topo.basin_stability <= 1.0,
            "basin_stability should be in (0,1], got {}", topo.basin_stability);
    }

    #[test]
    fn test_topo_attractor_shift() {
        let curr_signals = create_test_layer_signals(80);
        let mut prev_signals = create_test_layer_signals(80);

        // Make previous signals significantly different
        for s in prev_signals.iter_mut() {
            s.mean_abs_v *= 0.5;
        }

        let topo = compute_topo_signals(&curr_signals, Some(&prev_signals));

        // Attractor shift should be > 0 when signals differ
        assert!(topo.attractor_shift > 0.0,
            "attractor_shift should be > 0 when signals differ, got {}", topo.attractor_shift);
    }

    #[test]
    fn test_multi_frame_consistency() {
        let layer_signals = create_test_layer_signals(80);
        let multi = compute_multi_frame_from_layers(&layer_signals, None);

        // All frames should produce valid signals
        assert!(multi.biological.glu > 0.0, "biological.glu should be > 0");
        assert!(multi.information.bandwidth > 0.0, "information.bandwidth should be > 0");
        assert!(multi.thermodynamic.temperature > 0.0, "thermodynamic.temperature should be > 0");
        assert!(multi.topological.active_dims > 0.0, "topological.active_dims should be > 0");

        // Layer stats should be preserved
        assert_eq!(multi.layer_stats.len(), 80, "layer_stats should have 80 layers");
    }

    #[test]
    fn test_frame_correlations() {
        // Test that related concepts across frames show correlation
        let layer_signals = create_test_layer_signals(80);
        let multi = compute_multi_frame_from_layers(&layer_signals, None);

        // High GLU (biological) should correlate with high heat_input (thermodynamic)
        // Both measure early layer activation
        // This is a sanity check that the frames are measuring related things
        let glu_normalized = multi.biological.glu / 10.0; // Rough normalization
        let heat_normalized = multi.thermodynamic.heat_input;

        // They should both be positive and in similar ballpark
        assert!(glu_normalized > 0.0 && heat_normalized > 0.0,
            "GLU and heat_input should both be positive");

        // High channel_utilization (info) should correlate with high temperature (thermo)
        // Both measure overall activation level
        assert!(multi.information.channel_utilization > 0.5,
            "channel_utilization should indicate active system");
        assert!(multi.thermodynamic.temperature > 0.0,
            "temperature should indicate energy in system");
    }

    // ========================================================================
    // STRUCTURE OF ARRAYS (SoA) TESTS
    // ========================================================================

    #[test]
    fn test_layer_signals_soa_creation() {
        let soa = LayerSignalsSoA::with_capacity(80);
        assert_eq!(soa.num_layers, 80);
        assert_eq!(soa.mean_abs_k.len(), 80);
        assert_eq!(soa.mean_abs_v.len(), 80);
        assert_eq!(soa.max_abs.len(), 80);
        assert_eq!(soa.sparsity.len(), 80);
        assert_eq!(soa.std_dev.len(), 80);

        // All should be initialized to 0.0
        assert!(soa.mean_abs_k.iter().all(|&x| x == 0.0));
    }

    #[test]
    fn test_layer_signals_soa_roundtrip() {
        // Create test AoS data
        let aos = create_test_layer_signals(80);

        // Convert to SoA
        let soa = LayerSignalsSoA::from_aos(&aos);

        // Convert back to AoS
        let roundtrip = soa.to_aos();

        // Verify roundtrip preserves data
        assert_eq!(roundtrip.len(), aos.len());
        for (orig, rt) in aos.iter().zip(roundtrip.iter()) {
            assert_eq!(orig.layer_idx, rt.layer_idx);
            assert!((orig.mean_abs_k - rt.mean_abs_k).abs() < 1e-10);
            assert!((orig.mean_abs_v - rt.mean_abs_v).abs() < 1e-10);
            assert!((orig.max_abs - rt.max_abs).abs() < 1e-10);
            assert!((orig.sparsity - rt.sparsity).abs() < 1e-10);
            assert!((orig.std_dev - rt.std_dev).abs() < 1e-10);
        }
    }

    #[test]
    fn test_layer_signals_soa_get() {
        let aos = create_test_layer_signals(80);
        let soa = LayerSignalsSoA::from_aos(&aos);

        // Test get() for individual layers
        for i in 0..80 {
            let layer = soa.get(i);
            assert_eq!(layer.layer_idx, i);
            assert!((layer.mean_abs_k - aos[i].mean_abs_k).abs() < 1e-10);
            assert!((layer.mean_abs_v - aos[i].mean_abs_v).abs() < 1e-10);
        }
    }

    #[test]
    fn test_layer_signals_soa_zone_signals() {
        let aos = create_test_layer_signals(80);
        let soa = LayerSignalsSoA::from_aos(&aos);

        // Compute zone signals using SoA method
        let mapping = LayerMapping::llama_70b();
        let zone_soa = soa.compute_zone_signals(&mapping);

        // Zone signals should be valid
        assert!(zone_soa.glu > 0.0, "GLU should be positive");
        assert!(zone_soa.ne > 0.0, "NE should be positive");
        // ACh should be in valid range (0-1 since it's 1 - sparsity)
        assert!(zone_soa.ach >= 0.0 && zone_soa.ach <= 1.0,
            "ACh should be in [0,1], got {}", zone_soa.ach);
    }

    #[test]
    fn test_layer_signals_soa_serialization() {
        let aos = create_test_layer_signals(32);
        let soa = LayerSignalsSoA::from_aos(&aos);

        // Serialize to JSON
        let json = serde_json::to_string(&soa).expect("Serialization failed");

        // Should serialize as an array (Vec<LayerSignals>)
        assert!(json.starts_with('['), "Should serialize as array");

        // Deserialize back
        let deserialized: LayerSignalsSoA = serde_json::from_str(&json)
            .expect("Deserialization failed");

        // Verify data preserved
        assert_eq!(deserialized.num_layers, soa.num_layers);
        for i in 0..32 {
            assert!((deserialized.mean_abs_v[i] - soa.mean_abs_v[i]).abs() < 1e-10);
        }
    }

    // ========================================================================
    // FLATTENED KV CACHE TESTS
    // ========================================================================

    fn create_test_kv_cache(num_layers: usize, num_heads: usize, head_dim: usize, seq_len: usize) -> KVCache {
        let layer_size = seq_len * num_heads * head_dim;
        let mut keys = Vec::with_capacity(num_layers);
        let mut values = Vec::with_capacity(num_layers);

        for layer_idx in 0..num_layers {
            let mut layer_keys = Vec::with_capacity(layer_size);
            let mut layer_values = Vec::with_capacity(layer_size);

            for i in 0..layer_size {
                // Create predictable test data
                layer_keys.push((layer_idx * layer_size + i) as f32 * 0.001);
                layer_values.push((layer_idx * layer_size + i) as f32 * 0.002);
            }

            keys.push(layer_keys);
            values.push(layer_values);
        }

        KVCache {
            keys,
            values,
            attention: None,
            num_heads,
            head_dim,
            seq_len,
        }
    }

    #[test]
    fn test_kv_cache_flat_from_nested() {
        let kv = create_test_kv_cache(4, 2, 8, 10);
        let flat = KVCacheFlat::from_nested(&kv);

        assert_eq!(flat.num_layers, 4);
        assert_eq!(flat.num_heads, 2);
        assert_eq!(flat.head_dim, 8);
        assert_eq!(flat.seq_len, 10);
        assert_eq!(flat.layer_stride(), 2 * 8 * 10);
        assert_eq!(flat.keys.len(), 4 * 2 * 8 * 10);
    }

    #[test]
    fn test_kv_cache_flat_layer_slices() {
        let kv = create_test_kv_cache(4, 2, 8, 10);
        let flat = KVCacheFlat::from_nested(&kv);

        // Verify each layer slice matches original data
        for layer_idx in 0..4 {
            let flat_keys = flat.layer_keys(layer_idx);
            let flat_values = flat.layer_values(layer_idx);

            assert_eq!(flat_keys.len(), kv.keys[layer_idx].len());
            assert_eq!(flat_values.len(), kv.values[layer_idx].len());

            for (i, (&fk, &ok)) in flat_keys.iter().zip(kv.keys[layer_idx].iter()).enumerate() {
                assert!((fk - ok).abs() < 1e-10,
                    "Key mismatch at layer {} index {}", layer_idx, i);
            }

            for (i, (&fv, &ov)) in flat_values.iter().zip(kv.values[layer_idx].iter()).enumerate() {
                assert!((fv - ov).abs() < 1e-10,
                    "Value mismatch at layer {} index {}", layer_idx, i);
            }
        }
    }

    #[test]
    fn test_kv_cache_flat_roundtrip() {
        let kv = create_test_kv_cache(8, 4, 16, 32);
        let flat = KVCacheFlat::from_nested(&kv);
        let roundtrip = flat.to_nested();

        assert_eq!(roundtrip.num_heads, kv.num_heads);
        assert_eq!(roundtrip.head_dim, kv.head_dim);
        assert_eq!(roundtrip.seq_len, kv.seq_len);
        assert_eq!(roundtrip.keys.len(), kv.keys.len());

        for layer_idx in 0..kv.keys.len() {
            for (i, (&rk, &ok)) in roundtrip.keys[layer_idx].iter().zip(kv.keys[layer_idx].iter()).enumerate() {
                assert!((rk - ok).abs() < 1e-10,
                    "Key roundtrip mismatch at layer {} index {}", layer_idx, i);
            }
        }
    }

    #[test]
    fn test_compute_layer_signals_flat_matches_original() {
        let kv = create_test_kv_cache(8, 4, 16, 32);
        let flat = kv.to_flat();

        // Compute signals both ways
        let signals_original = compute_layer_signals(&kv);
        let signals_flat = compute_layer_signals_flat(&flat);

        assert_eq!(signals_original.len(), signals_flat.len());

        for (orig, flat) in signals_original.iter().zip(signals_flat.iter()) {
            assert_eq!(orig.layer_idx, flat.layer_idx);
            assert!((orig.mean_abs_k - flat.mean_abs_k).abs() < 1e-10,
                "mean_abs_k mismatch at layer {}", orig.layer_idx);
            assert!((orig.mean_abs_v - flat.mean_abs_v).abs() < 1e-10,
                "mean_abs_v mismatch at layer {}", orig.layer_idx);
            assert!((orig.max_abs - flat.max_abs).abs() < 1e-10,
                "max_abs mismatch at layer {}", orig.layer_idx);
            assert!((orig.sparsity - flat.sparsity).abs() < 1e-10,
                "sparsity mismatch at layer {}", orig.layer_idx);
            assert!((orig.std_dev - flat.std_dev).abs() < 1e-10,
                "std_dev mismatch at layer {}", orig.layer_idx);
        }
    }

    #[test]
    fn test_compute_layer_signals_soa_from_flat() {
        let kv = create_test_kv_cache(8, 4, 16, 32);
        let flat = kv.to_flat();

        let soa = compute_layer_signals_soa(&flat);

        assert_eq!(soa.num_layers, 8);

        // Verify against original computation
        let signals_original = compute_layer_signals(&kv);
        for i in 0..8 {
            assert!((soa.mean_abs_k[i] - signals_original[i].mean_abs_k).abs() < 1e-10);
            assert!((soa.mean_abs_v[i] - signals_original[i].mean_abs_v).abs() < 1e-10);
        }
    }

    #[test]
    fn test_kv_cache_flat_memory_size() {
        let flat = KVCacheFlat::with_capacity(80, 64, 128, 1024);
        let expected_size = (80 * 64 * 128 * 1024 * 2) * std::mem::size_of::<f32>();
        assert_eq!(flat.memory_size(), expected_size);
    }
}
