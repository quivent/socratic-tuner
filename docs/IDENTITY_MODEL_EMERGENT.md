# Identity Model: Emergent Architecture

## The Principle

Nothing is fixed except the mechanism. Concepts emerge. Dimensions emerge. Structure emerges from discourse.

We don't tell the model what concepts exist. We don't tell it what dimensions matter. We give it a learning mechanism and let it discover both through Socratic interaction.

---

## Starting From Nothing

### What We Have at Initialization

```
- A base LLM (frozen)
- A mechanism for steering injection
- An empty identity model
- A way to conduct discourses
```

### What We Don't Have

```
- Pre-defined concepts
- Pre-defined dimensions
- Pre-defined vocabulary
- Any weights
```

### The Only Fixed Things

```
1. The learning mechanism (how updates happen)
2. The discourse structure (turn-by-turn interaction)
3. The DA signal (quality feedback)
4. Storage format (how we persist state)
```

---

## Emergent Concepts

### How Concepts Emerge

Concepts are not pre-defined. They crystallize from discourse.

**Turn 1:** "Why does entropy increase?"
```
Model sees tokens: ["why", "does", "entropy", "increase"]
No concepts yet. Raw token signal.
Response generated. DA signal received.
```

**Turn 50:** After many physics questions
```
Model has seen "entropy" in 12 turns
"entropy" co-occurs with "thermodynamics", "disorder", "statistical"
A CONCEPT crystallizes: a cluster of co-occurring tokens
Name it: CONCEPT_17 (no human label yet)
```

**Turn 200:** After cross-domain questions
```
CONCEPT_17 (entropy-cluster) appears in both physics and information theory
Model learns: this concept activates across domains
The concept's embedding encodes this cross-domain nature
```

### Concept Formation Mechanism

```
For each turn:
    tokens = tokenize(prompt)

    # Match to existing concepts (fuzzy)
    matched_concepts = []
    for token in tokens:
        for concept in concept_memory:
            if similarity(token, concept.tokens) > threshold:
                matched_concepts.append(concept)
                concept.update_with(token, context)

    # Detect new concepts (clustering)
    unmatched_tokens = tokens - matched_concepts.tokens
    if unmatched_tokens form a coherent cluster:
        new_concept = create_concept(unmatched_tokens)
        concept_memory.add(new_concept)

    # Prune dead concepts (unused)
    for concept in concept_memory:
        if concept.last_used > STALE_THRESHOLD:
            concept_memory.remove(concept)  # or merge with similar
```

### Concept Representation

A concept is not a fixed embedding. It's a living structure:

```rust
struct EmergentConcept {
    id: u64,

    // Core tokens that define this concept
    core_tokens: Vec<String>,
    token_weights: Vec<f32>,

    // Current embedding (evolves)
    embedding: Vec<f32>,  // dimension count can change

    // Statistics
    occurrence_count: u64,
    last_activated: Timestamp,
    co_occurring_concepts: HashMap<u64, f32>,  // concept_id -> strength

    // Lineage
    created_at: Timestamp,
    parent_concepts: Vec<u64>,  // if merged from others
    child_concepts: Vec<u64>,   // if split into others
}
```

---

## Emergent Dimensions

### How Dimensions Emerge

Dimensions are not pre-defined axes. They emerge from what distinguishes good responses from bad ones.

**Early training:**
```
Model tries random steering vectors
Some produce good DA, some bad
No structure yet - just noise
```

**After 100 turns:**
```
Pattern emerges: when prompt has "why", certain steering directions work better
This direction becomes a proto-dimension
Not named "questioning" - just DIRECTION_3
```

**After 500 turns:**
```
DIRECTION_3 and DIRECTION_7 are highly correlated
Merge them: DIRECTION_3 absorbs DIRECTION_7
Dimensionality reduced, structure cleaner
```

**After 1000 turns:**
```
Some directions never improve DA
They're noise, not signal
Prune them: effective dimensionality shrinks to what matters
```

### Dimension Formation Mechanism

```
For each turn:
    steering = model.generate_steering(concepts)
    response = base_llm.generate(prompt, steering)
    da = evaluate(response)

    # Which dimensions contributed to this DA?
    gradient = compute_gradient(da, steering)

    # Dimensions with consistent gradient direction are meaningful
    for dim in dimensions:
        dim.gradient_history.append(gradient[dim])

        if dim.gradient_variance < LOW_THRESHOLD:
            # This dimension consistently matters
            dim.confidence += 1

        if dim.gradient_variance > HIGH_THRESHOLD:
            # This dimension is noise
            dim.confidence -= 1
            if dim.confidence < 0:
                dimensions.remove(dim)

    # Detect new dimensions needed
    residual_error = da - predicted_da
    if residual_error > THRESHOLD:
        # Current dimensions don't explain the DA
        # Need a new dimension
        new_dim = create_dimension_from_residual(residual_error, context)
        dimensions.add(new_dim)
```

### Dimension Representation

```rust
struct EmergentDimension {
    id: u64,

    // Not a name - dimensions are unnamed until we interpret them
    // Just a direction in steering space
    direction: Vec<f32>,

    // Confidence this dimension matters
    confidence: f32,
    gradient_history: VecDeque<f32>,  // rolling window

    // Correlations with other dimensions
    correlations: HashMap<u64, f32>,

    // What concepts activate this dimension?
    concept_activations: HashMap<u64, f32>,

    // Statistics
    created_at: Timestamp,
    last_contributed: Timestamp,  // last time this dim affected DA positively
}
```

---

## The Emergent Identity Model

### Structure

Not a fixed architecture. A dynamic graph.

```rust
struct EmergentIdentityModel {
    // Dynamic concept vocabulary
    concepts: HashMap<u64, EmergentConcept>,
    next_concept_id: u64,

    // Dynamic dimensions
    dimensions: HashMap<u64, EmergentDimension>,
    next_dimension_id: u64,

    // Concept → Dimension mappings (the "weights")
    // Sparse: only non-zero connections stored
    connections: HashMap<(u64, u64), f32>,  // (concept_id, dim_id) -> weight

    // Dimension interactions (replaces fixed layers)
    interactions: HashMap<(u64, u64), f32>,  // (dim_a, dim_b) -> interaction strength

    // Output projection (per base model)
    steering_projection: HashMap<u64, Vec<f32>>,  // dim_id -> steering contribution

    // Learning state
    learning_rate: f32,
    exploration_rate: f32,
    turn_count: u64,
}
```

### Forward Pass

```rust
impl EmergentIdentityModel {
    fn forward(&self, prompt: &str) -> Vec<f32> {
        // Step 1: Token → Concept matching (fuzzy)
        let tokens = tokenize(prompt);
        let active_concepts = self.match_concepts(&tokens);

        // Step 2: Concept → Dimension activation
        let mut dim_activations: HashMap<u64, f32> = HashMap::new();
        for (concept_id, concept_strength) in &active_concepts {
            for (dim_id, weight) in self.get_connections(*concept_id) {
                *dim_activations.entry(dim_id).or_insert(0.0) += concept_strength * weight;
            }
        }

        // Step 3: Dimension interactions (replaces layers)
        let dim_activations = self.apply_interactions(dim_activations);

        // Step 4: Dimension → Steering projection
        let steering = self.project_to_steering(&dim_activations);

        steering
    }

    fn apply_interactions(&self, mut activations: HashMap<u64, f32>) -> HashMap<u64, f32> {
        // Dimensions influence each other based on learned interactions
        let original = activations.clone();

        for ((dim_a, dim_b), interaction) in &self.interactions {
            if let (Some(&act_a), Some(&act_b)) = (original.get(dim_a), original.get(dim_b)) {
                // If both dimensions active, apply interaction
                let boost = act_a * act_b * interaction;
                *activations.entry(*dim_a).or_insert(0.0) += boost;
                *activations.entry(*dim_b).or_insert(0.0) += boost;
            }
        }

        activations
    }
}
```

### Update (Learning)

```rust
impl EmergentIdentityModel {
    fn update(&mut self, prompt: &str, steering: &[f32], da: f32) {
        self.turn_count += 1;

        // Get what was active
        let tokens = tokenize(prompt);
        let active_concepts = self.match_concepts(&tokens);
        let active_dims = self.get_active_dimensions(&active_concepts);

        // Update based on DA
        if da > 0.5 {
            // Reinforce: strengthen active pathways
            self.reinforce(&active_concepts, &active_dims, da);
        } else {
            // Weaken: reduce active pathways, increase exploration
            self.weaken(&active_concepts, &active_dims, da);
        }

        // Structural updates
        self.maybe_create_concept(&tokens, &active_concepts);
        self.maybe_create_dimension(&active_dims, da);
        self.maybe_prune_concepts();
        self.maybe_prune_dimensions();
        self.maybe_merge_similar();

        // Adjust exploration rate
        self.exploration_rate = self.compute_exploration_rate();
    }

    fn reinforce(&mut self, concepts: &HashMap<u64, f32>, dims: &HashMap<u64, f32>, da: f32) {
        let lr = self.learning_rate * da;

        // Strengthen concept → dimension connections
        for (&concept_id, &concept_strength) in concepts {
            for (&dim_id, &dim_activation) in dims {
                let key = (concept_id, dim_id);
                let current = self.connections.get(&key).copied().unwrap_or(0.0);
                let update = lr * concept_strength * dim_activation;
                self.connections.insert(key, current + update);
            }
        }

        // Strengthen dimension interactions
        let dim_ids: Vec<u64> = dims.keys().copied().collect();
        for i in 0..dim_ids.len() {
            for j in (i+1)..dim_ids.len() {
                let key = (dim_ids[i], dim_ids[j]);
                let current = self.interactions.get(&key).copied().unwrap_or(0.0);
                let update = lr * dims[&dim_ids[i]] * dims[&dim_ids[j]];
                self.interactions.insert(key, current + update);
            }
        }
    }
}
```

---

## Storage and Persistence

### Model State File

```rust
struct ModelState {
    version: u64,

    // Concepts
    concepts: Vec<ConceptSnapshot>,

    // Dimensions
    dimensions: Vec<DimensionSnapshot>,

    // Connections (sparse)
    connections: Vec<(u64, u64, f32)>,  // (concept_id, dim_id, weight)

    // Interactions (sparse)
    interactions: Vec<(u64, u64, f32)>,  // (dim_a, dim_b, strength)

    // Projections per base model
    projections: HashMap<String, ProjectionSnapshot>,  // model_name -> projection

    // Metadata
    turn_count: u64,
    created_at: Timestamp,
    last_updated: Timestamp,
}
```

### Saving Updates

After every turn (atomic):

```rust
fn save_turn_update(&self, storage: &mut Storage) {
    // Append-only log of changes
    let delta = TurnDelta {
        turn_id: self.turn_count,
        timestamp: now(),

        // What changed this turn
        concept_updates: self.pending_concept_updates.drain(..).collect(),
        dimension_updates: self.pending_dimension_updates.drain(..).collect(),
        connection_updates: self.pending_connection_updates.drain(..).collect(),
        interaction_updates: self.pending_interaction_updates.drain(..).collect(),

        // New structures created
        new_concepts: self.pending_new_concepts.drain(..).collect(),
        new_dimensions: self.pending_new_dimensions.drain(..).collect(),

        // Pruned structures
        pruned_concepts: self.pending_pruned_concepts.drain(..).collect(),
        pruned_dimensions: self.pending_pruned_dimensions.drain(..).collect(),
    };

    storage.append_delta(delta);

    // Periodic full snapshot
    if self.turn_count % SNAPSHOT_INTERVAL == 0 {
        storage.save_full_snapshot(self.get_state());
    }
}
```

### Loading

```rust
fn load_model(storage: &Storage) -> EmergentIdentityModel {
    // Load latest snapshot
    let mut model = storage.load_latest_snapshot();

    // Apply deltas since snapshot
    for delta in storage.get_deltas_since(model.turn_count) {
        model.apply_delta(delta);
    }

    model
}
```

---

## KV Cache Management

### What Needs Caching

1. **Mind KV caches** - For ongoing discourses with each mind
2. **Concept activation cache** - Recent token → concept mappings
3. **Dimension state cache** - Current dimension activations for continuity

### Mind KV Caches

Each mind in active discourse has a KV cache:

```rust
struct MindSession {
    mind_id: String,
    kv_cache: Vec<u8>,  // Base LLM's KV cache for this conversation
    turn_count: usize,
    last_active: Timestamp,
}

struct MindSessionManager {
    active_sessions: HashMap<String, MindSession>,
    max_active: usize,  // 64 for parallel discourses

    // Cold storage for inactive sessions
    cold_storage_path: PathBuf,
}
```

### Concept Activation Cache

For fast token → concept matching:

```rust
struct ConceptCache {
    // Recent token → concept mappings
    token_cache: LruCache<String, Vec<(u64, f32)>>,  // token -> [(concept_id, weight)]

    // N-gram cache for multi-token concepts
    ngram_cache: LruCache<Vec<String>, Vec<(u64, f32)>>,
}
```

### Dimension State Cache

For continuity across turns:

```rust
struct DimensionCache {
    // Last N activations per dimension (for gradient history)
    activation_history: HashMap<u64, VecDeque<f32>>,

    // Running statistics
    dim_means: HashMap<u64, f32>,
    dim_variances: HashMap<u64, f32>,
}
```

---

## Differences From Standard Models

### Fixed Architecture vs Emergent

| Standard | Emergent |
|----------|----------|
| Fixed layer count | No layers - dynamic interactions |
| Fixed dimensions | Dimensions grow/shrink |
| Fixed vocabulary | Vocabulary emerges |
| Pre-defined concepts | Concepts crystallize from data |
| Batch training | Turn-by-turn learning |
| Train then deploy | Always learning |

### Memory Management

| Standard | Emergent |
|----------|----------|
| Fixed parameter count | Dynamic parameter count |
| Load full model | Stream deltas |
| Gradient accumulation | Immediate updates |
| Checkpoint epochs | Checkpoint turns |

### Structural Changes

Standard models don't change structure after initialization.

Emergent model changes structure continuously:
- New concepts added
- Dead concepts removed
- New dimensions discovered
- Useless dimensions pruned
- Interactions learned/forgotten

Need: **Versioned structure**

```rust
struct StructureVersion {
    version: u64,
    concept_ids: HashSet<u64>,
    dimension_ids: HashSet<u64>,
    timestamp: Timestamp,
}

// When replaying old training data:
// 1. Note the structure version at replay start
// 2. Map old concept/dimension IDs to current IDs
// 3. Handle concepts/dimensions that no longer exist
```

---

## Initialization from Nothing

### Turn 0

```rust
fn initialize_empty() -> EmergentIdentityModel {
    EmergentIdentityModel {
        concepts: HashMap::new(),          // Empty
        dimensions: HashMap::new(),        // Empty
        connections: HashMap::new(),       // Empty
        interactions: HashMap::new(),      // Empty
        steering_projection: HashMap::new(), // Empty

        next_concept_id: 0,
        next_dimension_id: 0,

        learning_rate: 0.1,        // High initially
        exploration_rate: 1.0,     // Maximum exploration
        turn_count: 0,
    }
}
```

### Turn 1

```
Prompt: "Why does entropy increase?"

1. No concepts exist. Raw tokens used.
2. No dimensions exist. Random steering generated.
3. Response generated (probably poor quality).
4. DA signal received (probably low).

5. Model creates proto-concepts from tokens:
   - PROTO_CONCEPT_0: ["why"]
   - PROTO_CONCEPT_1: ["entropy"]
   - PROTO_CONCEPT_2: ["increase"]

6. Model creates proto-dimensions from steering:
   - PROTO_DIM_0: direction that was tried

7. Weak negative connection: these concepts → this dimension → bad DA
```

### Turn 10

```
Some tokens have recurred: "why", "entropy", "physics"
Proto-concepts with high occurrence become real concepts
Proto-dimensions that consistently affect DA become real dimensions

Structure is emerging.
```

### Turn 100

```
Clear concepts: WHY_QUESTION cluster, PHYSICS cluster, ENTROPY cluster
Clear dimensions: directions that reliably improve DA for certain concepts
Interactions: dimension pairs that work well together

Model has structure now - emerged from nothing.
```

### Turn 1000

```
Rich concept vocabulary (maybe 200 concepts)
Meaningful dimensions (maybe 50 active)
Learned interactions
Model produces good responses

All emerged from empty initialization + discourse.
```

---

## Replaying Training Data

When concepts/dimensions change, old training data can be replayed:

```rust
fn replay_training_data(&mut self, storage: &Storage) {
    // Get all historical turns
    let turns = storage.get_all_turns();

    for turn in turns {
        // Re-process with current model structure
        let concepts = self.match_concepts(&turn.tokens);  // Current concept matching
        let steering = self.forward(&turn.prompt);          // Current forward pass

        // Use historical DA signal
        self.update(&turn.prompt, &steering, turn.da_signal);
    }
}
```

This allows:
- Add new concepts, replay to learn their connections
- Add new dimensions, replay to learn their activations
- Structural changes don't lose historical learning

---

## Full System Spec

### Components

```
┌─────────────────────────────────────────────────────────────────────┐
│                    EMERGENT IDENTITY SYSTEM                         │
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  DISCOURSE MANAGER                                           │   │
│  │  - 64 parallel mind sessions                                 │   │
│  │  - Turn-by-turn interaction                                  │   │
│  │  - DA signal collection                                      │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  EMERGENT IDENTITY MODEL                                     │   │
│  │  - Dynamic concepts (emerge from tokens)                     │   │
│  │  - Dynamic dimensions (emerge from DA signal)                │   │
│  │  - Sparse connections (concept → dimension)                  │   │
│  │  - Learned interactions (dimension ↔ dimension)             │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  STEERING INJECTION                                          │   │
│  │  - Per-base-model projection                                 │   │
│  │  - Activation modification                                   │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  BASE LLM (Frozen)                                           │   │
│  │  - Receives steering                                         │   │
│  │  - Generates response                                        │   │
│  │  - KV cache per mind session                                 │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  STORAGE                                                     │   │
│  │  - Turn log (append-only)                                    │   │
│  │  - Model snapshots (periodic)                                │   │
│  │  - Structure versions                                        │   │
│  │  - Mind KV caches (cold storage)                             │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Data Flow Per Turn

```
1. Human provides prompt to Mind N
2. Prompt tokenized
3. Tokens matched to concepts (or proto-concepts created)
4. Concepts activate dimensions
5. Dimension interactions applied
6. Steering vector produced
7. Steering injected into base LLM
8. Base LLM generates response (using Mind N's KV cache)
9. DA signal collected
10. Model updated (concepts, dimensions, connections, interactions)
11. Turn logged to storage
12. Mind N's KV cache updated
```

### Storage Schema

```sql
-- Turn log (append-only)
CREATE TABLE turns (
    id INTEGER PRIMARY KEY,
    mind_id TEXT,
    timestamp INTEGER,
    prompt TEXT,
    tokens TEXT,  -- JSON array
    concepts_activated TEXT,  -- JSON: {concept_id: activation}
    steering_produced BLOB,  -- float array
    response TEXT,
    da_signal REAL
);

-- Concepts (current state)
CREATE TABLE concepts (
    id INTEGER PRIMARY KEY,
    core_tokens TEXT,  -- JSON array
    token_weights TEXT,  -- JSON array
    embedding BLOB,
    occurrence_count INTEGER,
    last_activated INTEGER,
    created_at INTEGER
);

-- Dimensions (current state)
CREATE TABLE dimensions (
    id INTEGER PRIMARY KEY,
    direction BLOB,  -- float array
    confidence REAL,
    created_at INTEGER,
    last_contributed INTEGER
);

-- Connections (sparse)
CREATE TABLE connections (
    concept_id INTEGER,
    dimension_id INTEGER,
    weight REAL,
    PRIMARY KEY (concept_id, dimension_id)
);

-- Interactions (sparse)
CREATE TABLE interactions (
    dim_a INTEGER,
    dim_b INTEGER,
    strength REAL,
    PRIMARY KEY (dim_a, dim_b)
);

-- Structure versions
CREATE TABLE structure_versions (
    version INTEGER PRIMARY KEY,
    concept_ids TEXT,  -- JSON array
    dimension_ids TEXT,  -- JSON array
    timestamp INTEGER
);

-- Model snapshots
CREATE TABLE snapshots (
    id INTEGER PRIMARY KEY,
    turn_count INTEGER,
    timestamp INTEGER,
    state BLOB  -- Serialized full model state
);
```

---

## Summary

| Aspect | Fixed Architecture | Emergent Architecture |
|--------|-------------------|----------------------|
| Concepts | Pre-defined (2048) | Emerge from tokens |
| Dimensions | Pre-defined (256) | Emerge from DA signal |
| Layers | Fixed (4) | None - dynamic interactions |
| Parameters | Fixed (1.3M) | Dynamic (grows/shrinks) |
| Initialization | Random weights | Empty structures |
| Training | Loss function | Socratic (DA signal) |
| Updates | Batch | Per-turn |
| Structure changes | Never | Continuous |

The model starts from nothing and discovers its own ontology through discourse.
