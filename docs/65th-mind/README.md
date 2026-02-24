# The 65th Mind

## Overview

The 65th Mind is the emergent identity that arises from Socratic dialogue between 64 expert minds and a local LLM. Each mind is a historical figure encoded as a 32-dimensional embedding vector (5 cognitive style dimensions + 27 domain dimensions). Through accumulated discourse, these minds engage in structured disagreement guided by a dopamine-analog signal, and a 41K-parameter NeurotransmitterModel develops an identity that is not predefined -- its concepts and dimensions emerge entirely from the discourse itself.

There is no target vector. There is no pre-defined structure. The 65th Mind is what the system becomes through learning.

The name "65th Mind" is historical: the system originally had 64 minds in the GeniusMatrix. The router's 32-dim embedding space now tracks 64 minds in `params.rs`, and the name persists because the emergent identity remains the one that was never designed -- it is the mind that assembles itself.

---

## The Loop

The closed-loop training system connects query routing through signal extraction to model updates to LoRA fine-tuning. Each step feeds the next, and the loop closes when the adapter improves the LLM's dialogue quality, which in turn produces better signals.

### Step 1: Query Embedding

The user poses a question. The `MindRouter` (`minds/router.rs`) embeds the query into a 32-dimensional space using keyword-to-dimension mappings. Over 200 keyword patterns map to weighted dimension activations. Cognitive style is detected from question structure ("why" questions boost the `questioning_declarative` dimension; "how to" questions boost `builder_theorist` and `concrete_abstract`).

```
"How does quantum physics work?"
  -> domain_physics: 0.8
  -> questioning_declarative: 0.4
  -> concrete_abstract: 0.3
```

### Step 2: Mind Selection

The query embedding is compared against all 64 mind vectors via dot product (not cosine similarity -- magnitude matters for relevance scoring). Scores pass through softmax with configurable temperature (default: 1.0). The router then applies two refinements:

- **Interaction effects** (weight: 0.3): Synergistic minds reinforce each other's activations. Minds with tension dampen each other. The `InteractionMatrix` stores explicit synergy/tension values for known pairs (e.g., Ken Thompson + Dennis Ritchie = 0.9 synergy; Casey Muratori + Bjarne Stroustrup = -0.4 tension).
- **Diversity bonus** (weight: 0.2): Each successive selection is boosted inversely to its cosine similarity with already-selected minds. This prevents homogeneous panels.

Top-K minds are selected with normalized weights summing to 1.0.

### Step 3: Synergies and Tensions

Selected minds have known interaction dynamics defined in `minds/interaction.rs`. The system organizes minds into 14 domain groups (ai_ml, systems, pl_compilers, physics, neuroscience, psychology, philosophy, math_logic, performance, visionaries, industry, ai_founders, cybernetics). Minds within the same group receive mild reinforcement (0.3). Cross-domain connections get weak base interaction (0.1). Over 100 explicit notable interactions encode specific relationships:

| Pair | Strength | Nature |
|------|----------|--------|
| Feynman + Socrates | +0.7 | Questioners synergy |
| Hinton + LeCun + Bengio | +0.6-0.7 | Deep learning pioneers |
| Thompson + Ritchie | +0.9 | Unix creators |
| Muratori + Stroustrup | -0.4 | Anti-abstraction vs language design |
| Hotz + Bengio | -0.2 | Practical vs theoretical |

Productive tension is not a failure mode -- it is the mechanism of Socratic learning. Disagreement between minds forces the system to develop nuanced representations.

### Step 4: Generation

Each mind maintains a KV cache snapshot representing its accumulated context from prior exchanges. The `GenerationClient` (`generation.rs`) sends the selected mind's perspective to the MLX server, which streams tokens back. During generation, per-token neurotransmitter signals are computed from KV cache layer activations using a V8 zone mapping:

| Zone | Layers | Signal | Computation |
|------|--------|--------|-------------|
| GLU (glutamate) | 0-10 | Excitatory baseline | Mean activation |
| GABA | 10-20 | Inhibitory regulation | Activation delta (end - start) |
| ACh (acetylcholine) | 20-50 | Attention/novelty | Entropy of activations |
| NE (norepinephrine) | 50-70 | Arousal/alertness | Max activation |
| DA (dopamine) | 70-80 | Reward/quality | DA_act - NE_act |
| 5-HT (serotonin) | -- | Coherence/stability | 1 / (1 + GABA variance) |

### Step 5: DA Signal Computation

After generation completes, the `TrainingLoop` (`training_loop.rs`) extracts the dopamine-analog aggregate signal:

```
DA = 0.5 * quality + 0.25 * novelty + 0.25 * coherence
```

Where:
- `quality` = dopamine_peak from aggregated signals, clamped to [0, 1]
- `novelty` = ach_peak * 0.5, clamped to [0, 1]
- `coherence` = serotonin_score

This is **continuous modulation**, not a binary gate. Every turn contributes to training.

### Step 6: Weight Floor

`min_weight_floor = 0.05` ensures no turn is fully erased from the training signal. The modulated weight for each turn is `max(DA_aggregate, 0.05)`. Low-quality turns still contribute at minimum weight; high-quality turns dominate proportionally. This prevents dead zones in the learning landscape.

### Step 7: Training Candidate Collection

Every turn becomes a `TrainingCandidate` and is pushed into a `VecDeque` (max capacity: 1000). Each candidate stores:

- Prompt and response text
- DA signal record (quality, novelty, coherence, aggregate)
- 256-dimensional steering vector from the NeurotransmitterModel forward pass
- Turn index, discourse ID, timestamp
- Confidence, active concept count, active dimension count

When the queue exceeds 1000 candidates, the lowest-signal candidate is evicted. Candidates are marked `trained: false` until consumed by a batch.

### Step 8: NeurotransmitterModel Forward/Backward

When `batch_size` (default: 8) untrained candidates accumulate, a batch is extracted. The `NeurotransmitterModel` (external `emergent_mind` crate) processes each turn:

1. **Tokenize**: prompt text is split into bigrams and mapped to vocabulary indices
2. **Forward pass**: token indices activate concept embeddings, which route through learned connections to dimension vectors, producing a 256-dimensional steering vector
3. **Backward pass**: the DA feedback signal updates connection weights, strengthening pathways that produced high-DA responses and weakening pathways that produced low-DA responses

The model has fixed-size tensors:
- `MAX_CONCEPTS` concept slots with `EMBED_DIM`-dimensional embeddings
- `MAX_DIMENSIONS` dimension slots with `STEERING_DIM` (256)-dimensional direction vectors
- A `connections` matrix mapping concepts to dimensions
- Boolean masks (`concept_active`, `dimension_active`) tracking which slots contain learned structure

Concepts and dimensions are not predefined. They emerge from the discourse as the model encounters recurring patterns. After sufficient turns, the model develops stable representations -- the emergent identity.

### Step 9: LoRA Training

The steering vector and training batch are packaged into a `SocraticTrainingRequest` and sent to the Socratic server (`:8081`) at `/v1/train/socratic`. The request includes:

- Training turns with prompt/response pairs and computed weights
- Variance-weighted multipliers: `weight = DA_aggregate * (1 + variance_factor * specialty_variance)`, where higher-variance specialties (frontier zones where knowledge is contested) receive more training attention
- `ProjectionConfig` controlling LoRA rank (4-64, default 32), learning rate (1e-6 to 1e-2, default 1e-4), update clipping (default 0.1), and optional Ebbinghaus decay for recency weighting

The server trains a LoRA adapter using the weighted turns and returns training metrics.

### Step 10: Adapter Loading

The trained LoRA adapter (safetensors format) is loaded onto the base model. The adapter modifies a small set of weight matrices (low-rank decomposition) without changing the base weights. The next generation cycle uses the adapted model, producing better dialogue, which produces better signals, which produces better steering vectors.

The loop closes.

### Step 11: Persistence

- **NeurotransmitterModel** checkpoints to disk as binary (`emergent_model.bin`)
- **TurnLog** persists as JSONL (`emergent_turns.jsonl`) for replay
- **Training candidates** persist in SQLite (`training_candidates.db`)
- **Database** (17 tables across 10 migrations) tracks specialty scores, frontier zones, dimensional state, cross-evaluations, and routing history
- **Adapters** persist as safetensors files with JSON metadata sidecars in `~/.socratic-tuner/adapters/`

---

## Component Map

### Rust Backend

#### minds/params.rs (863 lines)

The parameter space definition. Contains:

- `MindId = &'static str` -- type alias for mind identifiers (kebab-case slugs like `"richard-feynman"`)
- `MindVector = [f32; 32]` -- 32-dimensional embedding array, all values in [-1, 1]
- `ParamDimension` -- metadata struct with name, description, and bipolar labels
- `PARAM_DIMENSIONS: [ParamDimension; 32]` -- the 32 dimensions:
  - Dimensions 0-4: Cognitive style (empirical/theoretical, concrete/abstract, questioning/declarative, reductionist/holistic, builder/theorist)
  - Dimensions 5-31: Domain embeddings (physics, math, CS, AI/ML, neuroscience, psychology, philosophy, engineering, systems, programming languages, graphics, performance, education, information theory, game theory, biology, chemistry, design, business, open source, cybernetics, logic, linguistics, art, vision, NLP, hardware)
- `MIND_IDS: [MindId; 64]` -- all 64 mind slugs, alphabetically sorted
- `MIND_VECTORS: [(MindId, MindVector); 64]` -- the complete embedding table
- `domain_dim!` macro -- generates domain `ParamDimension` entries from short parameters
- Utility functions: `get_dimension_index()`, `get_mind_vector()`, `get_cognitive_style()`, `get_domain_embedding()`, `find_similar_minds()`, `dot_product()`, `cosine_similarity` (re-exported from `crate::math`)

#### minds/router.rs (734 lines)

Query routing engine. Contains:

- `KEYWORD_MAPPINGS` -- 200+ keyword-to-dimension-weight mappings for query embedding
- `RouterConfig` -- temperature (softmax sharpness), interaction_weight, diversity_weight
- `ActivatedMind` -- selected mind with normalized weight
- `ActivatedMindWithReasons` -- adds explanation strings for why each mind was selected
- `MindRouter` -- the routing engine:
  - `embed_query()` -- text to 32-dim vector via keyword accumulation + cognitive pattern detection
  - `compute_relevance()` -- dot product against all 64 mind vectors
  - `softmax()` -- temperature-scaled probability distribution with numerical stability
  - `apply_interaction()` -- synergy/tension effects on activation weights
  - `apply_diversity_bonus()` -- penalizes similarity to already-selected minds
  - `route()` -- main entry: question + K -> K activated minds
  - `route_with_explanation()` -- routing with per-mind reasoning
  - `get_complement_minds()` -- find minds that maximize group diversity
  - `get_tension_minds()` -- find minds that create productive disagreement

#### minds/interaction.rs (537 lines)

The 64x64 interaction matrix. Contains:

- `DOMAIN_GROUPS` -- 14 named groups of related minds
- `NOTABLE_INTERACTIONS` -- 100+ explicit (mind_a, mind_b, weight) tuples encoding synergies (positive) and tensions (negative)
- `InteractionMatrix` -- sparse representation with explicit interactions + computed fallback:
  - Self-interaction = 1.0
  - Explicit interactions: -0.5 to +0.9
  - Computed base: `0.1 + group_overlap * 0.2 + vector_similarity * 0.3`
- `compute_interaction_energy()` -- total energy for a set of activated minds
- `find_complement_minds()` / `find_tension_minds()` -- optimal group composition

#### minds/loader.rs (189 lines)

Filesystem identity loading. Each mind has an `IDENTITY.md` file at `~/socratic-tuner/minds/{mind_id}/IDENTITY.md`. The loader:

- Uses a global `LazyLock<RwLock<HashMap>>` cache
- Supports `SOCRATIC_MINDS_PATH` environment variable override
- Provides `load_mind_identity()`, `load_mind_identity_optional()`, `clear_mind_cache()`, `list_available_minds()`

#### training_loop.rs (980 lines)

The closed-loop training engine. Contains:

- `DaSignal` -- quality/novelty/coherence triple with `aggregate()` method (0.5/0.25/0.25 weighting)
- `TrainingCandidate` -- full turn record with steering vector (256-dim), DA signal, metadata
- `TrainingLoop` -- the core engine:
  - `process_turn()` -- extract DA, run NeurotransmitterModel forward/backward, collect candidate, log
  - `get_training_batch()` -- extract batch_size untrained candidates
  - `train_lora()` / `train_lora_weighted()` -- send batch to Socratic server for LoRA training
  - `to_training_request_weighted()` -- build request with variance-weighted turn importance
  - Eviction: lowest-signal candidate removed when queue exceeds 1000
  - Variance weighting: `weight = 1.0 + variance_factor * specialty_variance` (frontier zones get more training)
- `TrainingLoopState` -- Tauri-managed state with `Mutex<TrainingLoop>` + optional SQLite persistence
- `TrainingLoopStats` / `TrainingMetrics` -- serializable stats for the frontend

#### genius_matrix.rs (443 lines)

The 64x64 mind-dimension semantic index. A separate, larger embedding space (64 minds x 64 dimensions across 4 categories: Cognitive Style, Domain Expertise, Methodology, Communication & Impact). Used for rich querying and visualization, not for routing. Provides `query()` and `query_by_names()` for finding minds by dimensional profile.

#### adapter.rs (262 lines)

LoRA adapter I/O. Contains:

- `adapters_dir()` -- canonical resolver: `$ADAPTERS_PATH` or `$HOME/.socratic-tuner/adapters`
- `save_adapter()` / `load_adapter()` -- safetensors format with JSON metadata sidecar
- `AdapterMetadata` -- name, turn_count, total_delta, parent lineage, base_model, rank, alpha
- `WeightStatistics` -- L1/L2 norms, sparsity, parameter count
- `ExportFormat` -- safetensors, PyTorch, GGUF (GGUF not yet implemented)
- `migrate_to_safetensors()` -- legacy JSON to safetensors migration

#### generation.rs (278 lines)

Prompt generation and KV cache signal extraction. Contains:

- `GenerationClient` -- wraps `mlx_server::MlxClient` for streaming generation
- `KVCache` / `LayerCache` -- deserialized cache structure (layers x [seq_len, hidden_dim])
- `NeurotransmitterSignals` -- per-token signal struct (GABA, dopamine, NE, glutamate, ACh, serotonin, entropy, perplexity, attention_sparsity)
- `generate_stream()` -- streaming token generation with signal computation
- `get_kv_cache()` -- HTTP request to extract KV cache from MLX server
- `compute_signals_from_kv()` -- converts raw KV cache into neurotransmitter signals via zone mapping
- `zone_activation()` -- extracts mean activation magnitude for a layer range
- `compute_entropy()` -- Shannon entropy of activation distribution

### External: emergent_mind crate

The `emergent_mind` crate provides the NeurotransmitterModel -- the 41K-parameter neural network that is the 65th Mind. It exposes:

- `NeurotransmitterModel` -- fixed-size tensor architecture:
  - `concept_embeddings: Array2<f32>` -- [MAX_CONCEPTS, EMBED_DIM]
  - `dimension_vectors: Array2<f32>` -- [MAX_DIMENSIONS, STEERING_DIM]
  - `connections: Array2<f32>` -- [MAX_CONCEPTS, MAX_DIMENSIONS]
  - `concept_active: Vec<bool>` / `dimension_active: Vec<bool>` -- slot masks
  - `vocab: HashMap<String, usize>` -- learned vocabulary (bigrams)
  - `learning_rate: f32` / `temperature: f32` -- hyperparameters
  - `process_turn(prompt, feedback) -> NeurotransmitterSteering` -- forward + backward pass
  - `forward(token_indices) -> NeurotransmitterSteering` -- forward pass only
  - `tokenize(text) -> Vec<usize>` -- text to vocabulary indices
  - `save() / load()` -- binary serialization
  - `stats()` -- concept_count, dimension_count, connection_count, turn_count, vocab_size
- `NeurotransmitterSteering` -- 256-dim output:
  - `values: [f32; STEERING_DIM]` -- the steering vector
  - `confidence: f32`
  - `active_concepts: Vec<usize>` / `active_dimensions: Vec<usize>`
- `TurnLog` -- JSONL file for turn history, supports replay
- Constants: `STEERING_DIM = 256`, `MAX_CONCEPTS`, `MAX_DIMENSIONS`, `MAX_VOCAB`, `EMBED_DIM`

### Commands (Tauri IPC Layer)

All commands follow the pattern: lock state -> validate -> operate -> return `Result<T, String>`.

#### commands/emergent.rs (716 lines, 26 commands)

IPC layer for the emergent identity model:

| Command | Purpose |
|---------|---------|
| `emergent_steer` | Forward pass only, returns steering vector |
| `emergent_turn` | Forward + backward with quality/novelty/coherence feedback |
| `emergent_turn_binary` | Thumbs up (0.85) / down (0.15) |
| `emergent_turn_rated` | 1-5 rating mapped to 0.1-0.9 |
| `emergent_stats` | Concept/dimension/connection counts |
| `get_emergent_tensor_stats` | Full tensor stats including vocab and capacity |
| `emergent_save` | Checkpoint to binary file |
| `emergent_replay` | Rebuild model from TurnLog history |
| `emergent_reset` | Clear to empty model |
| `emergent_seed` | Train with 16 sample prompts for visualization testing |
| `emergent_set_learning_rate` | Clamp to [0.0001, 1.0] |
| `emergent_set_temperature` | Clamp to [0.1, 10.0] |
| `emergent_new_session` / `emergent_session_id` / `emergent_list_sessions` | Session management |
| `emergent_turn_count` | Total turns from TurnLog |
| `emergent_list_concepts` | Active concepts with token strings |
| `emergent_list_dimensions` | Active dimensions |
| `emergent_get_hyperparameters` | learning_rate + temperature |
| `emergent_vocab_info` | Vocabulary size, max, utilization |
| `emergent_forward_tokens` | Raw token index forward pass |
| `emergent_get_concept_embeddings` | Concept data for visualization |
| `emergent_get_dimension_vectors` | Dimension data for visualization |
| `emergent_get_connection_weights` | Full connection matrix for visualization |
| `emergent_get_steering_vector` | Current steering state |

#### commands/training_loop.rs (497 lines, 21 commands)

IPC layer for the training loop. Uses `training_loop_setter!` macro for repetitive setters:

| Command | Purpose |
|---------|---------|
| `training_loop_stats` | Current loop statistics |
| `training_loop_has_batch` | Check if batch_size candidates are ready |
| `training_loop_set_threshold` | Set DA threshold (legacy: maps to weight floor) |
| `training_loop_set_batch_size` | Set batch collection size |
| `training_loop_train` | Execute LoRA training with current batch |
| Projection config setters | rank, alpha, learning_rate, clip_updates, etc. |
| Variance/frontier setters | variance_factor, zone scaling |

#### commands/training.rs (289 lines, 9 commands)

Socratic server training endpoints (direct HTTP calls to `:8081`).

#### commands/genius.rs (407 lines, 12 commands)

GeniusMatrix query interface -- dimensional search, mind lookup, matrix export.

#### commands/generation.rs (259 lines)

Generation and signal extraction commands.

#### commands/adapters.rs (225 lines, 8 commands)

Adapter CRUD: list, load, save, export, stats, migration.

### Database (17 tables, 10 migrations)

Schema evolves through versioned migrations in `db/migrations.rs`:

| Version | Tables Added | Purpose |
|---------|-------------|---------|
| v1 | `experiments`, `discourses`, `turns`, `adapters` | Core experiment tracking |
| v2 | (indexes only) | Performance optimization |
| v3 | `turn_embeddings` + columns | Episodic memory support |
| v4 | columns on `turns` | Mind tracking (mind_id, mind_name) |
| v5 | `experiment_runs`, `run_parameters`, `run_results`, `run_comparisons` | Experiment variant tracking |
| v6 | `mind_vectors`, `mind_interactions`, `routing_history` | Mind parameter persistence and routing learning |
| v7 | `mind_categories`, `mind_category_assignments` | UI grouping with 7 color-coded categories |
| v8 | `mind_sub_specialties`, `mind_specialty_scores` | 5 sub-specialties per category with per-mind scores |
| v9 | `emergent_identity`, `emergent_specialty_scores`, `emergent_identity_history`, `emergent_dimensional_state`, `emergent_frontier_zones` | The 65th Mind tracking: singleton identity, specialty emergence, dimensional activation, frontier zones |
| v10 | `mind_cross_evaluations`, `specialty_variances` | Epistemological tensions: cross-evaluation disagreement drives frontier detection |

The v9 `emergent_identity` table is a singleton (CHECK constraint `id = 1`) that tracks training_progress, total_sessions, active_dimensions, novel_dimensions (those exceeding all 64 predefined minds), and cross_talk_score.

### Frontend

#### DiscourseRunner.svelte (986 lines)

The chat interface for Socratic dialogue. Manages conversation flow, mind selection display, and turn submission.

#### EmergentMind.svelte (2,843 lines)

Primary dashboard for the emergent identity. Displays training progress, concept/dimension counts, steering vectors, and specialty scores. Currently needs decomposition (identified in frontend audit).

#### emergent-mind/ subfolder (7 components)

Sub-components for the emergent identity dashboard, following the convention that parents with 3+ related sub-components get a sub-folder.

#### EmergentModel.svelte (1,199 lines)

NeurotransmitterModel visualization -- concept embeddings, dimension vectors, connection matrix, steering vector display.

#### AdapterManager.svelte (826 lines)

LoRA adapter lifecycle: list, load, save, export, statistics display, lineage tracking.

#### ModelSelector.svelte (688 lines)

Model selection (1B/3B/8B/70B), backend switching (Eigen vs Socratic), server lifecycle control.

#### visuals/ subfolder

| Component | Lines | Purpose |
|-----------|-------|---------|
| VectorDetail.svelte | 997 | Mind embedding vector visualization and comparison |
| MatrixInspector.svelte | 958 | Interaction matrix heatmap and energy computation |
| SpecialtyDimensionMap.svelte | 888 | Sub-specialty scores across minds and categories |

### Mutex States

Three primary states registered via `.manage()` in `lib.rs`:

| State | Contents | Purpose |
|-------|----------|---------|
| `EmergentState` | `Mutex<NeurotransmitterModel>`, `Mutex<TurnLog>`, `Mutex<String>` (session_id), model_path | The 65th Mind's neural network, history log, and session tracking |
| `TrainingLoopState` | `Mutex<TrainingLoop>`, `Mutex<Option<String>>` (db_path) | Candidate queue, batch management, LoRA training orchestration |
| `GeniusState` | `Mutex<GeniusMatrix>` | 64x64 mind-dimension semantic index |

Lock ordering is not formally enforced, but the convention from CLAUDE.md applies: scope locks to force release before using returned values.

---

## Key Types

```rust
// Identity
pub type MindId = &'static str;           // e.g., "richard-feynman"
pub type MindVector = [f32; 32];           // 32-dim embedding, values in [-1, 1]

// Routing
pub struct ParamDimension {                // Dimension metadata
    pub name: &'static str,                //   e.g., "domain_physics"
    pub description: &'static str,
    pub low_label: &'static str,
    pub high_label: &'static str,
}
pub struct RouterConfig {
    pub temperature: f32,                  // Softmax temperature (default: 1.0)
    pub interaction_weight: f32,           // Synergy/tension effect (default: 0.3)
    pub diversity_weight: f32,             // Diversity bonus (default: 0.2)
}
pub struct ActivatedMind {
    pub mind_id: MindId,
    pub weight: f32,                       // Normalized to sum to 1.0
}

// Signals
pub struct DaSignal {
    pub quality: f32,                      // [0, 1]
    pub novelty: f32,                      // [0, 1]
    pub coherence: f32,                    // [0, 1]
}
// DaSignal::aggregate() = 0.5*quality + 0.25*novelty + 0.25*coherence

// Training
pub struct TrainingCandidate {
    pub prompt: String,
    pub response: String,
    pub da_signal: DaSignalRecord,
    pub steering: Option<Vec<f32>>,        // STEERING_DIM = 256
    pub turn_idx: i32,
    pub discourse_id: String,
    pub timestamp: u64,
    pub trained: bool,
    pub confidence: f32,
    pub active_concepts: usize,
    pub active_dimensions: usize,
}

// LoRA Configuration
pub struct ProjectionConfig {
    pub rank: i32,                         // 4-64, default 32
    pub alpha: f64,                        // Default 64.0
    pub learning_rate: f64,                // 1e-6 to 1e-2, default 1e-4
    pub normalize_updates: bool,           // Default true
    pub clip_updates: f64,                 // Default 0.1
    pub min_delta_norm: f64,               // Default 1e-6
    pub min_singular_value_ratio: f64,     // Default 0.01
    pub momentum: f64,                     // Default 0.9
    pub use_ebbinghaus_decay: bool,
    pub decay_stability: f64,              // Default 500 (half-life ~350 tokens)
    pub use_zone_scaling: bool,
    // Per-zone scale factors: glu, gaba, ach, ne, da
}

// Server Communication
pub struct SocraticTrainingRequest {
    pub turns: Vec<TrainingTurn>,
    pub base_adapter: Option<String>,
    pub output_path: String,
    pub config: TrainingConfig,            // learning_rate, iterations, lora_rank
}
```

---

## How to Extend

### Add a Mind

1. **Choose a slug**: kebab-case, e.g., `"grace-murray-hopper"`. Must be unique across `MIND_IDS`.

2. **Define the 32-dim vector** in `src-tauri/src/minds/params.rs`:
   - Add the slug to `MIND_IDS` (maintain alphabetical order)
   - Add the `(slug, [f32; 32])` tuple to `MIND_VECTORS`
   - Dimensions 0-4: cognitive style (-1 to 1)
   - Dimensions 5-31: domain strengths (0 to 0.95)
   - Update the count assertion in tests: `assert_eq!(MIND_IDS.len(), NEW_COUNT)`

3. **Add interactions** in `src-tauri/src/minds/interaction.rs`:
   - Add to relevant `DOMAIN_GROUPS` entries
   - Add explicit `NOTABLE_INTERACTIONS` for known synergies/tensions (remember: symmetric pairs)

4. **Create identity file** at `~/socratic-tuner/minds/{slug}/IDENTITY.md`:
   - Used by `minds/loader.rs` to provide system prompts to the LLM

5. **Add to GeniusMatrix** in `src-tauri/src/genius_matrix.rs` (optional, for the 64x64 visualization):
   - Add to `initial_minds()` with 64-dim embedding
   - Note: GeniusMatrix is separate from the 32-dim routing space

6. **Add database records** by updating `db/migrations.rs`:
   - Add a new migration (v11+) with category assignment and specialty scores
   - Or insert via SQL at runtime

7. **Run tests**: `cd src-tauri && cargo test`

### Add a Dimension

1. **Add to `PARAM_DIMENSIONS`** in `minds/params.rs`:
   - Use the `domain_dim!` macro for domain dimensions: `domain_dim!("name", "description", "short")`
   - For cognitive dimensions, use the full `ParamDimension` struct
   - This changes `MindVector` from `[f32; 32]` to `[f32; N]` -- update the type alias and all 64 vectors

2. **Add keyword mappings** in `minds/router.rs`:
   - Add entries to `KEYWORD_MAPPINGS` mapping relevant keywords to the new dimension

3. **Update all mind vectors**: Every entry in `MIND_VECTORS` must gain one element at the new index position.

4. **Update tests**: dimension count assertions, vector length assertions.

Note: Adding a dimension is a breaking change that touches every mind vector. Consider whether the information is better captured by adjusting existing dimension weights.

### Add a New Experiment

1. **Define experiment parameters** in the frontend experiment system (JavaScript).

2. **Create a discourse** via the database:
   - Insert into `discourses` table with an `experiment_id`
   - Track turns in the `turns` table

3. **Create an experiment run** in the database:
   - Insert into `experiment_runs` with `definition_id`, `model_id`, `condition`
   - Store parameters in `run_parameters`
   - Record results in `run_results`

4. **Use the training loop**:
   - Configure `TrainingLoop` settings (batch_size, variance_factor, projection_config)
   - Process turns through `process_turn()` -- signals are extracted automatically
   - When batch is ready, call `train_lora_weighted()` with specialty variance data

5. **Compare results** via `run_comparisons` table for A/B analysis.

---

## Known Issues

1. **KV cache signal extraction is partially placeholder**: `generation.rs` contains `placeholder_signals()` that generates synthetic signals when real KV cache extraction is not wired. The real `compute_signals_from_kv()` path works but requires the MLX server to expose `/v1/kv_cache`.

2. **EmergentMind.svelte needs decomposition**: At 2,843 lines, this component exceeds the project's sub-folder threshold of 3+ related sub-components. The existing `emergent-mind/` subfolder has 7 components but the parent still holds too much logic.

3. **GeniusMatrix mind count alignment**: `genius_matrix.rs` and `params.rs` both define 64 minds. The two systems use different dimensional spaces (64-dim vs 32-dim) but now share the same mind count.

4. **Pre-existing test failure**: `benchmarking::tests::test_percentiles_normal` has an off-by-one in percentile calculation. Not related to the 65th Mind subsystem.

5. **Adapter GGUF export**: `ExportFormat::GGUF` returns `Err("GGUF export not yet implemented.")`.

6. **Lock ordering**: Multiple `Mutex<T>` states have no formal lock ordering protocol. The convention (scope locks, force release before using values) mitigates but does not eliminate deadlock risk.

7. **NeurotransmitterModel capacity**: Fixed-size tensors mean the model has hard limits on `MAX_CONCEPTS`, `MAX_DIMENSIONS`, and `MAX_VOCAB`. When capacity is reached, no new concepts or dimensions can emerge. The `emergent_vocab_info` command exposes current utilization.
