# 01 — System Overview

## What This System Does

Socratic Tuner is a Tauri desktop app (Rust backend + Svelte frontend) where 64 expert minds — historical figures encoded as 32-dimensional embedding vectors — engage in Socratic dialogue with the user. Each mind brings a distinct intellectual perspective: Shannon reasons through information theory, Feynman through first principles, Turing through computation.

During discourse, the system detects when genuine learning occurs. A measurement layer extracts signals from the transformer's KV cache, maps them through neurotransmitter-analog zones, and aggregates them into a dopamine signal — a scalar that answers the question: "Did this exchange produce real understanding?" When the answer is yes, the system feeds that signal into a 41K-parameter emergent identity model (NeurotransmitterModel), which produces steering vectors used to generate LoRA fine-tuning adapters. The LLM gets better at the kind of discourse that actually teaches.

Through accumulated dialogue, an emergent identity — the "65th Mind" — develops. Not programmed, not configured. It emerges from the pattern of what the system learns matters.

The closed loop:

```
discourse → mind selection → generate response → extract KV cache → compute signals
    ↑                                                                       ↓
    └──── better discourse ← LoRA adapter ← NeurotransmitterModel ← DA aggregate ←───┘
```

No other system does this. The same raw KV cache data is simultaneously interpreted through 4 theoretical frames (biological, information-theoretic, thermodynamic, topological), and a competition system measures which frame best predicts learning outcomes.

## The Stack

```
Svelte UI (59 components, ~28,700 lines)
    │ invoke('command', {params})
    ▼
Tauri IPC commands/ (18 modules, ~6,900 lines)
    │ lock → validate → operate → return
    ▼
Rust backend (67 files, ~29,500 lines)
    │ socratic_post() / socratic_post_ok()
    ▼
Python MLX Server :8081  |  Eigen Server :8000  |  SQLite  |  emergent_mind crate
```

## The Three Paths Through the System

### Discourse Path
User enters a prompt → `DiscourseRunner.svelte` renders the dialogue → `minds/router.rs` selects the most relevant mind(s) based on query embedding similarity → prompt routed through `commands::send_prompt` → `mlx.rs` (or `inference_engine.rs` for Candle) generates the response in the voice of the selected mind → response returned to the user. This is the primary path — everything else exists to make this dialogue better.

### Training Path
While the Discourse Path runs, a measurement layer works underneath. KV cache captured during generation → `signals_legacy.rs` computes `LayerSignals` → zone mapping to `ZoneSignals` (neurotransmitter analogs across transformer layer ranges) → DA aggregate (`0.5*quality + 0.25*novelty + 0.25*coherence`) → if DA exceeds threshold, a `TrainingCandidate` is created → batch collected → `emergent_mind::NeurotransmitterModel` forward/backward → steering vector produced → LoRA adapter trained via Socratic server. The system learns what kind of discourse produces genuine understanding.

### Memory Path
Each mind maintains its own KV cache snapshot — a frozen state of its reasoning context. `kv_cache/` manages tiered pools (25 hot minds in memory, rest on NVMe, 60 GB budget) → `memory/` provides episodic RAG retrieval across sessions → `memory_watchdog` monitors at 5s intervals, kills at 96% system memory. This gives minds continuity across conversations.

### Signal Extraction Path
The instrumentation that makes everything above possible: user prompt → LLM generates response → KV cache captured → `signals_legacy.rs` extracts per-layer statistics → zone mapping assigns neurotransmitter analogs (GLU, GABA, ACh, NE, DA) to layer ranges → 4 theoretical frames (biological, information-theoretic, thermodynamic, topological) interpret the same data → `signals_competition.rs` tracks which frame best predicts learning. This path is subordinate to dialogue — it exists to measure, not to drive.

## File Layout

```
src-tauri/src/
├── lib.rs                    # App entry, state registration, command list
├── commands/                 # 18 IPC modules (thin wrappers)
│   ├── mod.rs               # AppState definition, re-exports
│   ├── generation.rs        # send_prompt
│   ├── training_loop.rs     # DA → LoRA pipeline
│   ├── emergent.rs          # NeurotransmitterModel IPC
│   ├── inference.rs         # MLX server management
│   ├── candle_inference.rs  # Rust-native inference
│   ├── signals_integration.rs # Signal framework
│   ├── competition.rs       # 4-frame competition
│   ├── kv_cache.rs          # Memory tier management
│   ├── genius.rs            # 64×64 mind-dimension matrix
│   └── ...                  # adapters, benchmarking, misc, etc.
├── minds/                   # 64 minds × 32 dimensions
│   ├── params.rs            # 863 ln — embeddings, ParamDimension
│   ├── router.rs            # 734 ln — query → mind routing
│   ├── interaction.rs       # synergy/tension matrix
│   └── loader.rs            # filesystem mind loading
├── training_loop.rs         # 980 ln — DA aggregation, candidates
├── signals_legacy.rs        # 2,690 ln — KV types, zone mapping, 4 frames
├── signals_competition.rs   # 685 ln — predictor competition
├── mlx.rs                   # 1,011 ln — MLX lifecycle, HTTP helpers
├── inference_engine.rs      # 730 ln — Candle Metal inference
├── instrumented_llama.rs    # 906 ln — Candle Llama with signal hooks
├── kv_cache/                # Tiered KV memory (60 GB budget)
├── memory/                  # Episodic RAG
├── db/                      # SQLite (10 migrations)
├── adapter.rs               # LoRA safetensors I/O
├── math.rs                  # cosine_similarity (canonical)
└── ...                      # benchmarking, calibration, arena, etc.
```

## Key Numbers

| Metric | Value |
|--------|-------|
| Mind embeddings | 64 minds x 32 dimensions |
| Genius matrix | 64 minds x 64 dimensions |
| NeurotransmitterModel params | 41,000 |
| Steering vector dimension | 256 |
| KV cache hot pool | 25 minds, 60 GB budget |
| Rust source files | 67 |
| Rust lines | ~29,500 |
| Svelte components | 59 |
| Frontend lines | ~28,700 |
| Tauri commands registered | ~200 |
| Mutex states | 11 |
| Database schema version | 10 |
| Database tables | 20+ |
| Signal frames | 4 (bio, info, thermo, topo) |
| Neurotransmitter zones | 5 (GLU, GABA, ACh, NE, DA) |
