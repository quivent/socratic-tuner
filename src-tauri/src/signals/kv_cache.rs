//! KV Cache types - nested and flattened layouts
//!
//! Two representations of KV cache data:
//! - `KVCache`: Nested Vec<Vec<f32>> for compatibility with MLX
//! - `KVCacheFlat`: Contiguous Box<[f32]> for cache-friendly processing

use serde::{Deserialize, Serialize};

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

/// KV Cache with contiguous memory layout
///
/// Instead of `Vec<Vec<f32>>` (one allocation per layer), this uses a single
/// `Box<[f32]>` for all layers. Benefits:
///
/// - **Cache locality**: Sequential access patterns hit L1/L2 cache
/// - **Reduced allocations**: 2 allocations total vs 2*num_layers
/// - **Prefetch-friendly**: Hardware prefetcher works optimally
///
/// Memory layout: `[layer0_data | layer1_data | ... | layerN_data]`
#[derive(Debug, Clone)]
pub struct KVCacheFlat {
    /// Contiguous keys: [num_layers * layer_stride]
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

        let mut keys = Vec::with_capacity(total_size);
        let mut values = Vec::with_capacity(total_size);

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

    /// Create with zeroed data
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

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_kv_cache(num_layers: usize, num_heads: usize, head_dim: usize, seq_len: usize) -> KVCache {
        let layer_size = seq_len * num_heads * head_dim;
        let mut keys = Vec::with_capacity(num_layers);
        let mut values = Vec::with_capacity(num_layers);

        for layer_idx in 0..num_layers {
            let mut layer_keys = Vec::with_capacity(layer_size);
            let mut layer_values = Vec::with_capacity(layer_size);

            for i in 0..layer_size {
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
    fn test_from_nested() {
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
    fn test_layer_slices() {
        let kv = create_test_kv_cache(4, 2, 8, 10);
        let flat = KVCacheFlat::from_nested(&kv);

        for layer_idx in 0..4 {
            let flat_keys = flat.layer_keys(layer_idx);
            assert_eq!(flat_keys.len(), kv.keys[layer_idx].len());

            for (i, (&fk, &ok)) in flat_keys.iter().zip(kv.keys[layer_idx].iter()).enumerate() {
                assert!((fk - ok).abs() < 1e-10, "Key mismatch at layer {} index {}", layer_idx, i);
            }
        }
    }

    #[test]
    fn test_roundtrip() {
        let kv = create_test_kv_cache(8, 4, 16, 32);
        let flat = KVCacheFlat::from_nested(&kv);
        let roundtrip = flat.to_nested();

        assert_eq!(roundtrip.num_heads, kv.num_heads);
        assert_eq!(roundtrip.keys.len(), kv.keys.len());

        for layer_idx in 0..kv.keys.len() {
            for (i, (&rk, &ok)) in roundtrip.keys[layer_idx].iter().zip(kv.keys[layer_idx].iter()).enumerate() {
                assert!((rk - ok).abs() < 1e-10, "Roundtrip mismatch at layer {} index {}", layer_idx, i);
            }
        }
    }

    #[test]
    fn test_memory_size() {
        let flat = KVCacheFlat::with_capacity(80, 64, 128, 1024);
        let expected_size = (80 * 64 * 128 * 1024 * 2) * std::mem::size_of::<f32>();
        assert_eq!(flat.memory_size(), expected_size);
    }
}
