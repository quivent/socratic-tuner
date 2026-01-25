# Socratic Tuner Architecture

## Overview

Socratic Tuner uses a Tauri (Rust + Svelte) architecture to implement Socratic finetuning of LLMs through dialogue. The system extracts neurotransmitter-analog signals from the KV cache during generation and uses them to guide LoRA adapter training.

## Signal Flow

```
USER SENDS PROMPT
        |
        v
send_prompt() Command (src-tauri/src/commands/mod.rs)
        |
        v
   MLX Running? ----No----> Mock fallback
        |
       Yes
        v
MLX chat_complete_with_kv() --> MLX SERVER (HTTP)
        |                       POST /v1/chat/completions
        v                       { "return_kv_cache": true }
ChatCompletionWithKV Response
  {
    text: "...",
    kv_cache: {
      keys: [ [f32; seq*64*128], ... ],   // 80 layers
      values: [ [f32; seq*64*128], ... ]
    }
  }
        |
        v
extract_kv_cache_from_mlx() --> KVCache struct
        |
        v
compute_layer_signals(&KVCache) --> Vec<LayerSignals>
  For each layer (0-79):
    - mean_abs_k: mean(|keys|)
    - mean_abs_v: mean(|values|)
    - max_abs: max(|keys|, |values|)
    - sparsity: fraction near zero
    - std_dev: activation variance
        |
        v
compute_zone_signals() --> ZoneSignals (V8 mapping)
        |
        v
zone_to_neurotransmitter() --> NeurotransmitterSignals
        |
        v
Save to Database + Return to Frontend
```

## Neurotransmitter Zone Mapping

80 transformer layers mapped to biological neurotransmitter systems:

| Zone | Layers | Signal | Color | Computation |
|------|--------|--------|-------|-------------|
| GLU (Glutamate) | 0-9 | Base activation | White #FFFFFF | sum(mean_abs[0:10]) |
| GABA | 10-19 | Inhibition/Filter | Blue #4169E1 | delta(mean_abs[10:20]) |
| NE (Norepinephrine) | 20-34 | Signal amplification | Red #DC143C | max(mean_abs[20:35]) |
| ACh (Acetylcholine) | 35-49 | Focus/Attention | Green #32CD32 | 1 - avg_sparsity[35:50] |
| 5-HT (Serotonin) | 50-64 | Stability/Coherence | Purple #9370DB | 1 / (1 + variance) |
| DA (Dopamine) | 65-79 | Reward/Metacognition | Gold #FFD700 | delta(mean_abs[65:80]) |

### Key Signals

- **GABA negative delta** = Concept consolidating (inhibition increased)
- **DA positive delta** = Improvement/learning (reward signal)
- **Late layer concentration** (70-80) = Metacognition active

### Visual Grid Layout (8x10)

```
Row 1: [L1  L2  L3  L4  L5  L6  L7  L8  L9  L10 ]  <- GLU (White)
Row 2: [L11 L12 L13 L14 L15 L16 L17 L18 L19 L20 ]  <- GABA (Blue)
Row 3: [L21 L22 L23 L24 L25 L26 L27 L28 L29 L30 ]  <- NE (Red)
Row 4: [L31 L32 L33 L34 L35 L36 L37 L38 L39 L40 ]
Row 5: [L41 L42 L43 L44 L45 L46 L47 L48 L49 L50 ]  <- ACh (Green)
Row 6: [L51 L52 L53 L54 L55 L56 L57 L58 L59 L60 ]  <- 5-HT (Purple)
Row 7: [L61 L62 L63 L64 L65 L66 L67 L68 L69 L70 ]
Row 8: [L71 L72 L73 L74 L75 L76 L77 L78 L79 L80 ]  <- DA (Gold)
```

## Database Schema (v2)

SQLite storage for experiments, discourses, turns, and adapters.

### Tables

**experiments**
- id (UUID), name, description, experiment_type
- status: pending | running | completed | failed
- config (JSON), results (JSON)

**discourses** (conversation sessions)
- id, experiment_id (FK), name
- total_turns, total_delta
- adapter_path, cache_path

**turns** (individual conversation turns)
- id, discourse_id (FK), turn_idx
- user_prompt, model_response
- gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score
- consolidation_weight, layer_distribution (JSON), delta

**adapters** (LoRA tracking with lineage)
- id, name, path, discourse_id (FK)
- parent_id (FK, self-referential), turn_count, total_delta

### Key Indexes

- `idx_turns_discourse_turn` (compound) - Primary query path for ordered turn retrieval
- `idx_discourses_exp_created` (compound) - Experiment timeline queries
- `idx_adapters_parent` (partial) - Adapter lineage queries

### Schema Diagram

```
experiments (1) --< (N) discourses (1) --< (N) turns
                           |
                           +--< (1) adapters (self-referential lineage)
```

## Component Architecture

```
Tauri App
+- Rust Backend (src-tauri/)
|  +- commands/mod.rs     -- Tauri commands
|  +- signals.rs          -- KV cache signal extraction
|  +- generation.rs       -- MLX HTTP client
|  +- db/mod.rs           -- SQLite operations
|  +- mlx.rs              -- MLX server management
|
+- Svelte Frontend (src/)
   +- components/
   |  +- SignalMonitor.svelte     -- Real-time oscilloscope
   |  +- DiscourseRunner.svelte   -- Chat interface
   |  +- LayerHeatmap.svelte      -- 80-layer visualization
   |  +- ExperimentPanel.svelte   -- Experiment management
   |  +- AdapterManager.svelte    -- LoRA management
   |
   +- lib/
      +- neurotransmitters.js    -- Zone definitions, colors
      +- api.js                  -- Tauri command wrappers
      +- stores.js               -- Svelte stores
```

## MLX Integration

The backend communicates with MLX server via HTTP:

- **Port**: 8080 (default)
- **Endpoints**: `/v1/chat/completions`, `/v1/models`, `/v1/embeddings`
- **Models**: Llama 3.2 1B/3B, Llama 3.3 70B (4-bit quantized)

Server management:
```bash
python3 -m mlx_lm.server --model <model_path> --port 8080
```

## Configuration

Environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `MLX_FORK_PATH` | `~/mlx-fork/mlx-lm` | Path to mlx-fork with socratic_server.py |
| `ADAPTERS_PATH` | `$MODELS_DIR/eigen/adapters` | Adapter storage |
| `SOCRATIC_DATA_PATH` | `~/.socratic-tuner` | App data and database |
| `RESEARCH_PATH` | (none) | Optional research docs path |
