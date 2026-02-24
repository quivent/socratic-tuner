# 03 — Training Loop

## DA Aggregation

The dopamine signal is the system's reward function. It's a weighted aggregate of three components:

```rust
pub fn aggregate(&self) -> f32 {
    (self.quality * 0.5 + self.novelty * 0.25 + self.coherence * 0.25).clamp(0.0, 1.0)
}
```

All three inputs are clamped to [0.0, 1.0]. The aggregate is also clamped.

Source: `training_loop.rs`, `DaSignal::aggregate()`.

## Training Candidates

When DA exceeds a threshold (configurable via `min_weight_floor`, default 0.05), a `TrainingCandidate` is created:

```rust
pub struct TrainingCandidate {
    pub prompt: String,
    pub response: String,
    pub da_signal: DaSignalRecord,       // quality, novelty, coherence, aggregate
    pub steering: Option<Vec<f32>>,       // STEERING_DIM = 256
    pub turn_idx: i32,
    pub discourse_id: String,
    pub timestamp: u64,
    pub trained: bool,
    pub confidence: f32,
    pub active_concepts: usize,
    pub active_dimensions: usize,
}
```

Candidates are stored in a `VecDeque<TrainingCandidate>` with configurable `max_candidates` limit.

## The TrainingLoop

```rust
pub struct TrainingLoop {
    candidates: VecDeque<TrainingCandidate>,
    min_weight_floor: f32,        // no turn fully erased (default 0.05)
    max_candidates: usize,
    batch_size: usize,
    turns_processed: u64,
    candidates_collected: u64,
    batches_trained: u64,
    projection_config: ProjectionConfig,
    session_id: String,
    variance_factor: f64,         // frontier-zone weighting
}
```

### Batch Training Flow
1. Candidates accumulate as turns are processed
2. When `candidates.len() >= batch_size`, a batch is ready
3. `training_loop_get_batch()` dequeues the batch
4. Batch is sent to `emergent_mind::NeurotransmitterModel` for forward/backward pass
5. NeurotransmitterModel produces a steering vector (256-dim)
6. Steering vector + training data sent to Socratic server for LoRA training
7. LoRA adapter returned, loaded onto MLX server

### Signal Modulation (Not Binary)

The system uses continuous signal modulation, not a binary threshold. Every turn contributes, weighted by its DA aggregate. The `min_weight_floor` ensures no turn is fully erased — even low-DA turns contribute at minimum weight.

### Variance-Weighted Training

The `variance_factor` controls how much attention is paid to frontier zones — specialties where minds disagree most. Higher variance = more training focus. This connects to the epistemological tensions system.

## NeurotransmitterModel Integration

The `emergent_mind` crate (external) provides the NeurotransmitterModel — a 41K-parameter model that:
1. Receives a turn's text + DA signal
2. Updates internal concepts and dimensions
3. Produces a steering vector
4. Steering vector modulates LLM cognition without modifying base weights

Key types from `emergent_mind`:
- `NeurotransmitterModel` — the 41K-param model
- `NeurotransmitterSteering` — steering vector output
- `TurnLog` — logged turn data

## LoRA Training via Socratic Server

When a batch is ready, the command `training_loop_train_lora` sends a `SocraticTrainingRequest` to the Python server at `:8081`:

```rust
pub struct SocraticTrainingRequest {
    pub turns: Vec<TrainingTurn>,
    pub config: TrainingConfig,
    pub output_path: String,
    pub base_adapter: Option<String>,
}
```

The server trains a LoRA adapter and returns a `TrainingResult` with the adapter path, loss metrics, and training stats.

## Projection Config

Safety parameters for the steering → LoRA projection (Jeff Dean's conservative defaults):

```rust
pub struct ProjectionConfig {
    pub clip_updates: bool,       // clip extreme values
    pub normalize: bool,          // normalize to unit sphere
    pub learning_rate: f64,       // LoRA learning rate
    pub zone_scaling: bool,       // scale by neurotransmitter zone
    pub lora_rank: usize,         // LoRA rank parameter
}
```

## State Management

```rust
pub struct TrainingLoopState {
    pub inner: Mutex<TrainingLoop>,
}
```

Registered in `lib.rs` via `.manage(training_loop_state)`. The state supports persistence to disk via `with_persistence(&data_dir)`.

## Command Layer

`commands/training_loop.rs` (497 lines) provides ~21 Tauri commands. Repetitive setters use the `training_loop_setter!` macro:

```rust
training_loop_setter!(fn_name, param: Type, method, "Log label");
// Expands to: lock state → call method → log → return Ok
```

8 setters currently use this macro.
