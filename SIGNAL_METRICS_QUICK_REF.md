# Signal Metrics Quick Reference

## Signal Computation Functions

### Entropy
```rust
fn compute_attention_entropy(kv: &KVCache, token_idx: usize) -> f64
```
- **Formula**: `-sum(p * log(p))`
- **Source**: Attention weights (primary) or KV values (fallback)
- **Range**: 0 to ln(seq_len)
- **Interpretation**: Higher = more diffuse/uncertain attention

### Perplexity
```rust
fn compute_perplexity_from_kv(kv: &KVCache, token_idx: usize) -> f64
```
- **Formula**: `exp(variance.ln())`
- **Source**: Layer activation variance
- **Range**: 1 to ∞
- **Interpretation**: Higher = more uncertain activations

### Attention Sparsity
```rust
fn compute_attention_sparsity(kv: &KVCache, token_idx: usize) -> f64
```
- **Formula**: Gini coefficient or L1/L2 ratio
- **Source**: Attention weights (primary) or KV values (fallback)
- **Range**: 0 to 1
- **Interpretation**: 0 = uniform, 1 = highly focused

## Delta Tracking API

### Store Signals
```rust
let tracker = state.signal_tracker.lock()?;
tracker.store_signals(&discourse_id, aggregated_signals);
```

### Compute Deltas
```rust
let deltas = tracker.compute_deltas(&discourse_id, &current_signals);
let trajectory = deltas.trajectory_score(); // +ve = improving, -ve = degrading
```

### Clear Tracking
```rust
tracker.clear_discourse(&discourse_id);  // Clear one discourse
tracker.clear_all();                     // Clear all
```

## MLX Response Structure

### Expected from MLX Fork
```json
{
  "choices": [{
    "message": { "content": "..." }
  }],
  "kv_cache": {
    "keys": [[...]],
    "values": [[...]],
    "attention": [[[[...]]]]  // Optional
  },
  "num_heads": 64,
  "head_dim": 128,
  "token_internals": [
    {
      "token_idx": 0,
      "token_id": 123,
      "token_text": "hello",
      "entropy": 2.5,
      "perplexity": 12.3,
      "confidence": 0.8,
      "zone_stats": [
        {
          "zone_name": "GLU",
          "mean_abs": 0.45,
          "max_abs": 1.2,
          "sparsity": 0.3,
          "std_dev": 0.2,
          "delta": 0.05
        }
      ]
    }
  ]
}
```

## Response Structure

### GenerationResponse
```rust
pub struct GenerationResponse {
    pub turn_idx: i32,
    pub response: String,
    pub signals: AggregatedSignals,
    pub layer_distribution: LayerDistribution,
    pub delta: f64,
    pub token_signals: Vec<NeurotransmitterSignals>,
    pub deltas: SignalDeltas,        // NEW
    pub trajectory_score: f64,       // NEW
}
```

### SignalDeltas
```rust
pub struct SignalDeltas {
    pub gaba_delta: f64,              // Negative = consolidating
    pub dopamine_delta: f64,          // Positive = rewarding
    pub ne_delta: f64,                // Positive = amplifying
    pub ach_delta: f64,               // Positive = attending
    pub glutamate_delta: f64,         // Positive = activating
    pub serotonin_delta: f64,         // Positive = stabilizing
    pub consolidation_weight_delta: f64,
}
```

## Trajectory Score Interpretation

```
trajectory_score = DA↑ + NE↑ + ACh↑ + Serotonin↑ - |GABA|

Score > 0:  Session improving (good)
Score ≈ 0:  Session stable
Score < 0:  Session degrading (needs intervention)
```

## Usage Example

```rust
// In send_prompt command
let (response_text, gen_signals) = client.generate_stream(messages, turn_idx).await?;

// Aggregate signals
let aggregated = aggregate_signals(&gen_signals);

// Compute deltas
let tracker = state.signal_tracker.lock()?;
let deltas = tracker.compute_deltas(&discourse_id, &aggregated);
let trajectory = deltas.trajectory_score();

// Store for next turn
tracker.store_signals(&discourse_id, aggregated.clone());

// Return enhanced response
Ok(GenerationResponse {
    signals: aggregated,
    deltas,
    trajectory_score: trajectory,
    // ... other fields
})
```

## Frontend Display Ideas

### Trajectory Indicator
```
✅ Improving (+2.3)
⚠️ Stable (±0.1)
❌ Degrading (-1.8)
```

### Delta Visualization
```
Dopamine:   ▲ +0.3  (rewarding turn)
GABA:       ▼ -0.2  (good consolidation)
NE:         ▲ +0.1  (focus increase)
```

### Metric Cards
```
┌─────────────────────┐
│ Entropy: 2.47       │
│ ┌─────────────┐     │
│ ├──────────░░░┤     │ (Higher = more uncertain)
│ └─────────────┘     │
│                     │
│ Perplexity: 11.2    │
│ ┌─────────────┐     │
│ ├────────░░░░░┤     │ (Lower = more confident)
│ └─────────────┘     │
│                     │
│ Sparsity: 0.73      │
│ ┌─────────────┐     │
│ ├──────────░░░┤     │ (Higher = more focused)
│ └─────────────┘     │
└─────────────────────┘
```

## Build & Test

```bash
# Build
cd src-tauri && cargo build --lib

# Test
cargo test signal

# Format
cargo fmt

# Check
cargo check
```

## Files Reference

| Purpose | File |
|---------|------|
| Metric computation | `src-tauri/src/signals.rs` |
| Delta tracking | `src-tauri/src/signal_tracker.rs` |
| MLX parsing | `src-tauri/src/generation.rs` |
| Command integration | `src-tauri/src/commands/mod.rs` |
| State setup | `src-tauri/src/lib.rs` |

---

**Status**: ✅ Ready for MLX integration
**Next**: Update MLX fork to provide token_internals
