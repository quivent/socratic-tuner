# Socratic Tuner — Subprojects

Six independent subprojects, each with its own purpose and boundaries.

---

## 1. Minds

**Purpose:** 65 minds. 64 are static 32-dimensional embeddings of historical figures. The 65th is a 41K-parameter neural network that learns from discourse.

**What it owns:**
- Mind parameter vectors (64 minds × 32 dimensions)
- Mind routing (query embedding → cosine similarity → top-K selection)
- Mind interactions (synergy/tension matrix, domain groups)
- Mind loading (filesystem identity documents)
- NeurotransmitterModel (65th Mind — emergent identity, 256-dim steering vectors)
- Training candidates and LoRA adapter generation

**Key files:**
| File | Role |
|------|------|
| `src-tauri/src/minds/params.rs` | 64 mind embeddings, `MindVector = [f32; 32]` |
| `src-tauri/src/minds/router.rs` | Query → mind selection via cosine similarity |
| `src-tauri/src/minds/interaction.rs` | Pairwise synergy/tension, domain groups |
| `src-tauri/src/minds/loader.rs` | Filesystem mind identity loading |
| `src-tauri/src/training_loop.rs` | DA threshold → candidates → LoRA pipeline |
| `src-tauri/src/commands/training_loop.rs` | Training IPC wrappers |
| `src-tauri/src/commands/emergent.rs` | NeurotransmitterModel IPC |
| `minds/` | Mind identity files (JSON + docs) |
| `src/components/EmergentMind.svelte` | 65th Mind visualization |

**Full documentation:** `docs/65th-mind/README.md`

---

## 2. Discourse

**Purpose:** Multi-turn Socratic dialogue between the user and activated minds through a local LLM.

**What it owns:**
- Prompt handling and response generation
- Turn management (the atom of learning)
- Discourse sessions (multi-turn conversations)
- DA aggregation (`0.5*quality + 0.25*novelty + 0.25*coherence`)

**Key files:**
| File | Role |
|------|------|
| `src-tauri/src/commands/generation.rs` | `send_prompt` — the dialogue command |
| `src/components/DiscourseRunner.svelte` | Chat interface |
| `src/components/discourse-runner/` | Sub-components |

---

## 3. Signals

**Purpose:** Extract signals from the transformer's KV cache, map them to neurotransmitter zones, interpret through four theoretical frames, track which frame predicts learning best.

**What it owns:**
- KV cache extraction during generation
- Per-layer statistics (mean, variance, entropy, norms)
- Zone mapping (layer ranges → 5 neurotransmitter analogs: GLU, GABA, ACh, NE, DA)
- Four theoretical frames (biological, information-theoretic, thermodynamic, topological)
- Frame competition (which frame best predicts learning outcomes)

**Key files:**
| File | Role |
|------|------|
| `src-tauri/src/signals_legacy.rs` | KV types, zone mapping, frame computations (2,690 ln) |
| `src-tauri/src/signals_competition.rs` | 4-frame predictor competition |
| `src-tauri/src/signals/computation.rs` | Signal computation pipeline |
| `src-tauri/src/commands/signals_integration.rs` | Signal framework IPC |
| `src-tauri/src/commands/competition.rs` | Competition IPC |
| `src/components/SignalMonitor.svelte` | Neurotransmitter visualization |

---

## 4. Inference

**Purpose:** Run local LLM inference. MLX (Python) and Candle (Rust).

**What it owns:**
- MLX server lifecycle (Python process on port 8081)
- Candle Metal inference (Rust-native, no Python)
- Speculative decoding (draft/target model)
- Model loading, tokenization, generation parameters

**Key files:**
| File | Role |
|------|------|
| `src-tauri/src/mlx.rs` | MLX process lifecycle, HTTP helpers (1,011 ln) |
| `src-tauri/src/inference_engine.rs` | Candle Metal inference (730 ln) |
| `src-tauri/src/instrumented_llama.rs` | Candle Llama with signal hooks (906 ln) |
| `src-tauri/src/speculative.rs` | Draft/target speculative decoding |
| `src-tauri/src/commands/inference.rs` | MLX server management IPC |
| `src-tauri/src/commands/candle_inference.rs` | Candle inference IPC |
| `src/components/inference/` | Token generation + signal display |

---

## 5. Memory

**Purpose:** KV cache tiers for mind continuity, episodic retrieval across sessions, memory watchdog.

**What it owns:**
- KV cache tiers (25 hot in memory, rest on NVMe, 60 GB budget)
- LRU eviction across 64 mind slots
- Episodic memory (turn embeddings → semantic retrieval across sessions)
- Memory watchdog (kills process at 96% system memory)

**Key files:**
| File | Role |
|------|------|
| `src-tauri/src/kv_cache/manager.rs` | Hot/cold tier logic |
| `src-tauri/src/kv_cache/pool.rs` | Per-mind storage pools |
| `src-tauri/src/kv_cache/router.rs` | Mind selection caching |
| `src-tauri/src/memory/embeddings.rs` | HTTP bridge to embedding server |
| `src-tauri/src/memory/episodic.rs` | Store/retrieve turn embeddings |
| `src-tauri/src/memory/retrieval.rs` | Semantic search |
| `src-tauri/src/memory_watchdog.rs` | Circuit breaker (96% threshold) |
| `src-tauri/src/commands/kv_cache.rs` | Memory tier IPC |

---

## 6. Benchmarking

**Purpose:** Validate that the system is honest about what it measures and that improvements are real.

**What it owns:**
- Signal calibration (are signals meaningful or noise?)
- Experiment protocols (controlled comparisons)
- Metacognition tracking (does the system know what it doesn't know?)
- Performance benchmarks (latency, throughput, memory)

**Key files:**
| File | Role |
|------|------|
| `src-tauri/src/benchmarking.rs` | Benchmark runner, percentile computation |
| `src-tauri/src/calibration.rs` | Signal calibration |
| `src-tauri/src/commands/benchmarking.rs` | Benchmark IPC |
| `src/components/BenchmarkPanel.svelte` | Benchmark UI |
| `src/components/ExperimentPanel.svelte` | Experiment protocol UI |
| `src/components/MetacognitionPanel.svelte` | Self-awareness tracking |
