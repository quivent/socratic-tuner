# Signal Metrics Implementation

## Overview

Implemented real signal metrics computation in the socratic-tuner Rust backend, replacing stubbed values with actual computations from KV cache data and MLX responses.

## Key Changes

### 1. Signal Structures Updated (`src-tauri/src/signals.rs`)

**Real Metric Computations Added:**

- **Entropy**: `compute_attention_entropy()` - Shannon entropy from attention weights
  - Primary: Uses real attention patterns `H(p) = -sum(p * log(p))`
  - Fallback: Computes from KV values distribution when attention unavailable

- **Perplexity**: `compute_perplexity_from_kv()` - Exponential of cross-entropy
  - Approximates from activation variance across layers
  - Formula: `perplexity = exp(variance.ln())`

- **Attention Sparsity**: `compute_attention_sparsity()` - Gini coefficient measurement
  - Primary: Gini coefficient of attention distribution (0=uniform, 1=focused)
  - Fallback: L1/L2 ratio from KV values

**Integration:**

```rust
pub fn zone_to_neurotransmitter(
    zone: &ZoneSignals,
    kv: &KVCache,
    token_idx: i32,
) -> crate::python::NeurotransmitterSignals
```

Now computes real entropy, perplexity, and attention_sparsity values instead of returning 0.0.

### 2. MLX Response Parsing (`src-tauri/src/generation.rs`)

**New Function**: `parse_mlx_token_signals()`

Parses per-token internal state from MLX server response:
- Extracts zone-based neurotransmitter signals (GLU, GABA, ACh, NE, DA)
- Uses pre-computed metrics from MLX (entropy, perplexity, confidence)
- Maps confidence to attention sparsity

**Data Flow:**
```
MLX Server → TokenInternals → NeurotransmitterSignals
           ↓
    - token_idx
    - entropy (from MLX)
    - perplexity (from MLX)
    - confidence → attention_sparsity
    - zone_stats → neurotransmitter values
```

### 3. Signal Delta Tracking (`src-tauri/src/signal_tracker.rs`)

**New Module**: Complete delta computation and trajectory tracking

**SignalTracker Structure:**
```rust
pub struct SignalTracker {
    previous_signals: Mutex<HashMap<String, AggregatedSignals>>,
}
```

**Features:**
- Stores previous turn signals per discourse
- Computes deltas between consecutive turns
- Calculates trajectory scores (improvement/degradation)

**SignalDeltas:**
```rust
pub struct SignalDeltas {
    pub gaba_delta: f64,
    pub dopamine_delta: f64,
    pub ne_delta: f64,
    pub ach_delta: f64,
    pub glutamate_delta: f64,
    pub serotonin_delta: f64,
    pub consolidation_weight_delta: f64,
}
```

**Trajectory Score:**
- Positive = improving session
- Negative = degrading session
- Formula: `DA↑ + NE↑ + ACh↑ + Serotonin↑ - |GABA|`

### 4. Commands Integration (`src-tauri/src/commands/mod.rs`)

**AppState Extended:**
```rust
pub struct AppState {
    pub db: Mutex<Database>,
    pub python: Mutex<PythonManager>,
    pub mlx: Mutex<MLXManager>,
    pub signal_tracker: Mutex<SignalTracker>, // NEW
}
```

**GenerationResponse Extended:**
```rust
pub struct GenerationResponse {
    // ... existing fields ...
    pub deltas: SignalDeltas,           // NEW
    pub trajectory_score: f64,          // NEW
}
```

**send_prompt Updated:**
1. Generate signals (existing)
2. Compute deltas from previous turn (NEW)
3. Calculate trajectory score (NEW)
4. Store signals for next turn (NEW)
5. Return response with delta information (NEW)

### 5. Library Integration (`src-tauri/src/lib.rs`)

- Registered `signal_tracker` module
- Instantiated `SignalTracker` in application state
- Passed to Tauri state management

## Data Flow

### Per-Token Signal Computation

```
MLX Generation
    ↓
KV Cache + Token Internals
    ↓
signals.rs: compute_* functions
    ↓
NeurotransmitterSignals with real metrics
```

### Turn-Level Delta Computation

```
Current Turn Signals
    ↓
SignalTracker.compute_deltas()
    ↓
Compare with Previous Turn
    ↓
SignalDeltas + Trajectory Score
    ↓
Store Current for Next Turn
```

## Metric Definitions

### Entropy
- **What**: Measure of attention distribution uncertainty
- **Range**: 0 to ln(seq_len)
- **Interpretation**: Higher = more diffuse attention
- **Computation**: Shannon entropy from attention weights

### Perplexity
- **What**: Exponential of cross-entropy, activation uncertainty
- **Range**: 1 to ∞
- **Interpretation**: Higher = more uncertain/random activations
- **Computation**: exp(variance_of_layer_means.ln())

### Attention Sparsity
- **What**: Concentration of attention weights
- **Range**: 0 to 1
- **Interpretation**: 0 = uniform, 1 = highly focused
- **Computation**: Gini coefficient or L1/L2 ratio

## Fallback Behavior

When MLX doesn't provide certain data:

1. **No attention weights**: Compute from KV values distribution
2. **No token internals**: Use fallback mock computation
3. **First turn**: Zero deltas, neutral trajectory

## Testing

Added unit tests:
- `test_layer_signals_computation()` - KV cache signal extraction
- `test_zone_signals()` - Neurotransmitter zone computation
- `test_gaba_delta()` - Delta computation validation
- `test_signal_tracker()` - Signal tracking and delta computation
- `test_first_turn_zero_deltas()` - First turn edge case

## Compilation Status

✅ Successfully compiles with 2 minor warnings:
- Unused constant `SCHEMA_VERSION` (pre-existing)
- Unused method `parse_mlx_token_signals` (ready for MLX integration)

## Next Steps for Complete Integration

### MLX Server Side
1. Update `socratic_server.py` to return:
   - `kv_cache` with attention weights
   - `token_internals` with per-token metrics
   - `zone_summary` with pre-computed zone signals

### Rust Side
2. Update `generation.rs` to:
   - Use `parse_mlx_token_signals()` when MLX provides token_internals
   - Extract KV cache and compute signals via `signals.rs`
   - Remove fallback mock computation

### Frontend
3. Display delta information:
   - Show trajectory score (improving/degrading indicator)
   - Visualize signal deltas between turns
   - Highlight significant changes

## Files Modified

1. `~/socratic-tuner/src-tauri/src/signals.rs`
   - Added entropy, perplexity, attention_sparsity computations
   - Updated `zone_to_neurotransmitter` signature

2. `~/socratic-tuner/src-tauri/src/generation.rs`
   - Added `parse_mlx_token_signals()` method
   - Added note about fallback being temporary

3. `~/socratic-tuner/src-tauri/src/signal_tracker.rs`
   - New file implementing complete delta tracking

4. `~/socratic-tuner/src-tauri/src/commands/mod.rs`
   - Added signal_tracker to AppState
   - Extended GenerationResponse with deltas
   - Updated send_prompt to compute and store deltas

5. `~/socratic-tuner/src-tauri/src/lib.rs`
   - Registered signal_tracker module
   - Instantiated SignalTracker in state

6. `~/socratic-tuner/src-tauri/src/adapter.rs`
   - Fixed safetensors serialization (unrelated bug fix)

## Summary

The Rust backend now has complete infrastructure for:
- Real signal metrics computation from KV cache
- Per-token signal tracking
- Turn-to-turn delta computation
- Trajectory scoring for session quality

The implementation is ready to receive real data from the MLX fork once it's updated to provide KV cache and token internals in the SSE stream.
