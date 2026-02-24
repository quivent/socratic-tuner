# 07 — Inference Engines

Two inference paths exist. Both produce tokens. Only one guarantees KV cache access.

## MLX Path (Python)

### Architecture
```
Rust (mlx.rs) → HTTP POST → Python MLX Server (:8081) → Apple Metal GPU
```

### MLXManager
Manages the Python server lifecycle:
- `MLXManager::new()` — initialize (no server started)
- Server start/stop via commands
- Status polling
- Model loading/unloading

### HTTP Communication
All calls go through `socratic_post` / `socratic_post_ok`:
```rust
let result: GenerateResponse = socratic_post("/v1/generate", &body, 30, "generation")?;
socratic_post_ok("/v1/load_model", &body, 60, "model load")?;
```

### Backend Selection
```rust
pub enum MLXBackend {
    Eigen,     // Eigen server (:8000)
    Socratic,  // Socratic server (:8081)
}
```

### Key Types
```rust
pub struct MLXServerStatus { pub running: bool, pub model: Option<String>, pub port: u16 }
pub struct MLXModelInfo { pub name: String, pub size: u64 }
pub struct SpeculativeSettings { pub enabled: bool, pub draft_model: Option<String> }
pub struct TrainingConfig { pub learning_rate: f64, pub epochs: usize, pub batch_size: usize }
pub struct TrainingResult { pub adapter_path: String, pub loss: f64, pub iterations: usize }
```

### Pros/Cons
- (+) Full MLX ecosystem, battle-tested
- (+) LoRA training support
- (+) Easy model switching
- (-) Python process management complexity
- (-) HTTP overhead for KV cache transfer (large payloads)
- (-) KV cache access depends on server implementation

## Candle Path (Rust-Native)

### Architecture
```
Rust (inference_engine.rs) → Candle library → Apple Metal GPU
                                    ↓
                    instrumented_llama.rs (per-layer hooks)
```

### InferenceEngine (`inference_engine.rs`)
Rust-native inference using the `candle` crate with Metal acceleration.

```rust
pub struct InferenceEngine {
    // Model weights, tokenizer, Metal device
}

pub struct InferenceEngineState {
    pub inner: Arc<Mutex<InferenceEngine>>,
}
```

### Key Types
```rust
pub struct SamplingParams { pub temperature: f64, pub top_p: f64, pub max_tokens: usize }
pub struct ChatMessage { pub role: String, pub content: String }
pub struct GenerationOutput { pub text: String, pub tokens: usize, pub time_ms: u64 }
```

### Instrumented Llama (`instrumented_llama.rs`)
A modified Llama implementation (906 lines) that captures per-layer activations during inference. This is what enables KV cache signal extraction without Python.

GGUF model format support. Loads quantized models from HuggingFace cache.

### Commands (11)
`candle_status`, `candle_load_model`, `candle_load_model_by_id`, `candle_unload_model`, `candle_generate`, `candle_generate_stream`, `candle_list_models`, `candle_generate_with_signals`, `candle_generate_stream_with_signals`, `candle_load_adapter`, `candle_unload_adapter`

### `_with_signals` Variants
Return per-token entropy, perplexity, and confidence alongside generated text. These are the raw ingredients for zone-based signal computation.

### Pros/Cons
- (+) No Python dependency
- (+) Guaranteed KV cache access via instrumented model
- (+) Lower latency (no HTTP)
- (+) LoRA adapter loading support
- (-) Fewer model formats supported
- (-) No training capability (inference only)
- (-) Younger codebase

## Speculative Decoding (`speculative.rs`)

Speed optimization: a small "draft" model proposes tokens, a large "target" model verifies them. When the draft model's predictions match, multiple tokens are accepted per forward pass.

### Configuration
```rust
pub struct SpeculativeSettings {
    pub enabled: bool,
    pub draft_model: Option<String>,
}
```

### Commands (7)
`enable_speculative_decoding`, `disable_speculative_decoding`, `get_speculative_config`, `get_speculative_stats`, `get_speculative_signals`, `set_speculation_length`, `set_kl_as_dopamine`

### KL-as-Dopamine
`set_kl_as_dopamine(true)` uses the KL divergence between draft and target model distributions as a dopamine analog. When the draft model is surprised by the target (high KL), that's treated as a learning signal.

## Backend Selection

Users choose via `set_inference_backend(backend)`:
- `"mlx"` — Python MLX server
- `"candle"` — Rust-native Candle
- `"ollama"` — (future, not implemented)

The frontend's `startInferenceServerWithOptions()` combines model selection, backend choice, and speculative decoding into a single call.

## Why Two Engines?

MLX provides training and broad model support. Candle provides guaranteed signal access and zero-Python operation. The system works best when both are available — Candle for inference with signals, MLX for LoRA training.
