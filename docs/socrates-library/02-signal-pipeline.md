# 02 — Signal Pipeline

This is the core innovation. Everything else supports this pipeline.

## Step 1: KV Cache Capture

During LLM generation, the transformer's internal state is captured as a KV cache. Two memory layouts exist:

### KVCache (Nested)
```rust
pub struct KVCache {
    pub keys: Vec<Vec<f32>>,      // [layers][seq_len * num_heads * head_dim]
    pub values: Vec<Vec<f32>>,    // same shape
    pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,  // optional attention weights
    pub num_heads: usize,
    pub head_dim: usize,
    pub seq_len: usize,
}
```
One allocation per layer. JSON-compatible. Used for IPC.

### KVCacheFlat (Contiguous)
```rust
pub struct KVCacheFlat {
    keys: Box<[f32]>,    // single contiguous allocation
    values: Box<[f32]>,  // single contiguous allocation
    pub num_layers: usize,
    pub layer_stride: usize,
    // ...
}
```
Single allocation. Cache-friendly. Used for computation. Convert via `kv.to_flat()`.

Both produce identical signals. Source: `signals_legacy.rs`.

## Step 2: Layer Signal Computation

Per-layer statistics from keys and values. All three implementations call the same shared core:

```rust
fn compute_single_layer_stats(keys: &[f32], values: &[f32], layer_idx: usize) -> LayerSignals
```

Output:
```rust
pub struct LayerSignals {
    pub layer_idx: usize,
    pub mean_abs_k: f64,    // mean absolute key magnitude
    pub mean_abs_v: f64,    // mean absolute value magnitude
    pub max_abs: f64,       // peak magnitude across keys + values
    pub sparsity: f64,      // fraction of near-zero elements (|x| < 0.01)
    pub std_dev: f64,       // standard deviation across all elements
}
```

Three entry points (all sharing `compute_single_layer_stats`):
- `compute_layer_signals(KVCache)` → `Vec<LayerSignals>`
- `compute_layer_signals_flat(KVCacheFlat)` → `Vec<LayerSignals>`
- `compute_layer_signals_soa(KVCacheFlat)` → `LayerSignalsSoA` (struct-of-arrays for cache-friendly iteration)

## Step 3: Zone Mapping (Biological Frame)

Layer ranges are mapped to neurotransmitter analogs. The V8 mapping for an 80-layer model (Llama 70B):

| Zone | Layers | Signal | What It Measures | Computation |
|------|--------|--------|-----------------|-------------|
| GLU | 0-10 | Glutamate | Encoding strength | sum of `mean_abs_v` in zone |
| GABA | 10-20 | Inhibition gate | Consolidation readiness | delta from previous turn |
| ACh | 20-50 | Attention focus | Focused vs diffuse attention | inverse sparsity in zone |
| NE | 50-70 | Amplification | Signal boost | peak `max_abs` in zone |
| DA | 70-80 | Reward/improvement | Learning signal | positive delta from previous |

The mapping scales proportionally via `LayerMapping::from_layer_count(n)`:
- GLU: 12.5% of layers
- GABA: 12.5%
- ACh: 37.5%
- NE: 25%
- DA: 12.5%

Output:
```rust
pub struct ZoneSignals {
    pub glu: f64,
    pub gaba: f64,
    pub ach: f64,
    pub ne: f64,
    pub da: f64,
}
```

## Step 4: Four Theoretical Frames

The same `LayerSignals` data interpreted through 4 lenses. Each frame produces different features for the competition system.

### Biological (Primary) → `ZoneSignals`
Neurotransmitter analogs. Described above.

### Information-Theoretic → `InfoSignals`
```rust
pub struct InfoSignals {
    pub bandwidth: f64,           // total signal capacity
    pub compression: f64,         // how compressed the representation is
    pub channel_utilization: f64, // fraction of capacity used
    pub snr: f64,                 // signal-to-noise ratio
    pub novelty: f64,             // delta from previous turn
    pub redundancy: f64,          // inverse of compression
}
```

### Thermodynamic → `ThermoSignals`
```rust
pub struct ThermoSignals {
    pub heat_input: f64,          // energy entering the system
    pub cooling_rate: f64,        // rate of energy dissipation
    pub temperature: f64,         // current energy level
    pub pressure: f64,            // system stress
    pub work_output: f64,         // useful work extracted
    pub equilibrium_distance: f64, // how far from steady state
}
```

### Topological → `TopoSignals`
```rust
pub struct TopoSignals {
    pub expansion: f64,           // representation space growing
    pub contraction: f64,         // representation space shrinking
    pub active_dims: f64,         // effective dimensionality
    pub curvature: f64,           // rate of direction change
    pub attractor_shift: f64,     // movement between basins
    pub basin_stability: f64,     // stability of current basin
}
```

All 4 frames' types are in `signals_legacy.rs`. They're `#[deprecated(since = "0.2.0")]` but cannot be deleted because `signals_competition.rs` actively uses them via `MultiFrameSignals`.

### SignalSnapshot (Modern API)
New code should use `SignalSnapshot` which computes secondary frames on-demand:
```rust
snapshot.compute_info()   → InfoSignals
snapshot.compute_thermo() → ThermoSignals
snapshot.compute_topo()   → TopoSignals
```

## Step 5: Competition

`signals_competition.rs` runs 4 predictors that try to predict DA outcomes (whether learning happened). Each implements:

```rust
pub trait LearningPredictor: Send + Sync {
    fn name(&self) -> &str;
    fn predict(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> LearningPrediction;
    fn extract_features(&self, kv: &KVCache, prev_kv: Option<&KVCache>) -> Vec<f64>;
    fn feature_names(&self) -> Vec<&str>;
}
```

The shared helper `multi_frame(kv, prev_kv)` computes `MultiFrameSignals` once, then each predictor extracts its frame's features. Evaluation uses AUC-ROC, correlation, and calibration metrics.

## Architectural Signals (Deprecated Path)

For models with attention weight access, `compute_architectural_signals` classifies attention heads into archetypes:
- PreviousToken, Induction, BOSAttender, Broadcast, Focused, DuplicateToken, Unknown

Counting uses `ArchetypeCounts::from_heads()`. This path is deprecated and used only by the competition system.

## Key Constraint

The entire pipeline requires KV cache access. If the LLM server doesn't expose KV caches, the signal pipeline produces nothing. This is why Candle (Rust-native with signal hooks via `instrumented_llama.rs`) is valuable — it guarantees KV access.
