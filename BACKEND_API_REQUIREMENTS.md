# Backend API Requirements for Frontend Integration

## Overview

The frontend now expects these new Tauri command handlers for steering vectors, episodic memory, and enhanced training metrics.

## Required Tauri Commands

### 1. Training / Consolidation (UPDATED)

#### `trigger_consolidation`

**Updated Signature:**
```rust
#[tauri::command]
async fn trigger_consolidation(
    discourse_id: String,
    adapter_name: String,
    parent_adapter_id: Option<String>
) -> Result<ConsolidationResult, String>
```

**Expected Response:**
```rust
#[derive(Serialize)]
struct ConsolidationResult {
    adapter_id: String,
    adapter_path: String,
    turns_used: usize,
    before_perplexity: f32,
    after_perplexity: f32,
    improvement: f32,  // (before - after) / before
    parent_adapter: Option<String>,
}
```

**Implementation Notes:**
- Calculate perplexity BEFORE training on held-out validation set
- Train LoRA adapter
- Calculate perplexity AFTER training on same validation set
- Compute improvement: `(before - after) / before`
- Return all metrics

---

### 2. Steering Vectors (NEW)

#### `extract_steering_vector`

Extract steering vector from high-quality discourse turns.

**Signature:**
```rust
#[tauri::command]
async fn extract_steering_vector(
    discourse_id: String,
    quality_threshold: f32  // 0.0 - 1.0
) -> Result<SteeringExtractionResult, String>
```

**Expected Response:**
```rust
#[derive(Serialize)]
struct SteeringExtractionResult {
    vector_path: String,  // Path to saved .npz file
    turns_used: usize,
    avg_quality: f32,
}
```

**Implementation:**
1. Filter turns by quality score >= threshold
2. Extract activation differences for those turns
3. Compute mean activation difference vector
4. Save to `.npz` format
5. Return path

---

#### `apply_steering_vector`

Apply saved steering vector to model with adjustable scale.

**Signature:**
```rust
#[tauri::command]
async fn apply_steering_vector(
    vector_path: String,
    scale: f32  // 0.1 - 3.0 multiplier
) -> Result<(), String>
```

**Implementation:**
1. Load steering vector from path
2. Scale by multiplier
3. Apply to model's forward hooks
4. Update global steering state

---

#### `remove_steering_vector`

Remove currently applied steering vector.

**Signature:**
```rust
#[tauri::command]
async fn remove_steering_vector() -> Result<(), String>
```

**Implementation:**
1. Remove forward hooks
2. Clear steering state

---

#### `get_steering_status`

Get current steering vector status.

**Signature:**
```rust
#[tauri::command]
async fn get_steering_status() -> Result<SteeringStatus, String>
```

**Expected Response:**
```rust
#[derive(Serialize)]
struct SteeringStatus {
    active: bool,
    vector_path: Option<String>,
    scale: Option<f32>,
}
```

---

### 3. Episodic Memory (NEW)

#### `store_turn_memory`

Store a discourse turn in episodic memory.

**Signature:**
```rust
#[tauri::command]
async fn store_turn_memory(turn_id: String) -> Result<(), String>
```

**Implementation:**
1. Retrieve turn data (prompt, response, signals)
2. Generate embedding for prompt+response
3. Store in vector database with metadata
4. Return success

**Storage Format:**
```rust
struct MemoryEntry {
    turn_id: String,
    prompt: String,
    response: String,
    embedding: Vec<f32>,  // 768-dim or model-specific
    quality_score: f32,
    signals: TurnSignals,
    timestamp: String,  // ISO 8601
}
```

---

#### `retrieve_memories`

Retrieve similar memories based on prompt.

**Signature:**
```rust
#[tauri::command]
async fn retrieve_memories(
    prompt: String,
    top_k: usize  // Default: 5
) -> Result<Vec<Memory>, String>
```

**Expected Response:**
```rust
#[derive(Serialize)]
struct Memory {
    prompt: String,
    response: String,
    similarity: f32,  // 0.0 - 1.0
    quality_score: f32,  // 0.0 - 1.0
    signals: MemorySignals,
    timestamp: Option<String>,  // ISO 8601
}

#[derive(Serialize)]
struct MemorySignals {
    dopamine_peak: f32,
    gaba_mean: f32,
    ne_mean: f32,
}
```

**Implementation:**
1. Generate embedding for query prompt
2. Perform vector similarity search
3. Return top K results with metadata
4. Sort by similarity descending

---

#### `get_memory_stats`

Get statistics about memory database.

**Signature:**
```rust
#[tauri::command]
async fn get_memory_stats() -> Result<MemoryStats, String>
```

**Expected Response:**
```rust
#[derive(Serialize)]
struct MemoryStats {
    total: usize,
    avg_quality: f32,  // Mean quality across all memories
}
```

---

## Implementation Priorities

### Phase 1: Real Training Metrics (Highest Priority)
- [ ] Update `trigger_consolidation` to return perplexity
- [ ] Implement before/after perplexity calculation
- [ ] Compute improvement percentage

### Phase 2: Steering Vectors (High Priority)
- [ ] Implement `extract_steering_vector`
- [ ] Implement `apply_steering_vector` with hooks
- [ ] Implement `remove_steering_vector`
- [ ] Implement `get_steering_status`

### Phase 3: Episodic Memory (Medium Priority)
- [ ] Set up vector database (FAISS/Chroma/etc)
- [ ] Implement `store_turn_memory`
- [ ] Implement `retrieve_memories` with embeddings
- [ ] Implement `get_memory_stats`

## Technical Recommendations

### Perplexity Calculation
```python
# Use a held-out validation set (e.g., 10% of discourse)
# Don't use training data for perplexity
validation_turns = discourse_turns[int(len(discourse_turns) * 0.9):]

# Before training
before_ppl = calculate_perplexity(model, validation_turns)

# Train adapter
train_lora(model, training_turns)

# After training
after_ppl = calculate_perplexity(model, validation_turns)

improvement = (before_ppl - after_ppl) / before_ppl
```

### Steering Vector Extraction
```python
# Filter high-quality turns
quality_turns = [t for t in turns if t.quality_score >= threshold]

# Extract activation differences
diffs = []
for turn in quality_turns:
    with torch.no_grad():
        # Get activations for prompt vs baseline
        baseline_acts = model(baseline_prompt).hidden_states
        turn_acts = model(turn.prompt).hidden_states
        diff = turn_acts - baseline_acts
        diffs.append(diff)

# Average
steering_vector = torch.stack(diffs).mean(dim=0)

# Save
np.savez(vector_path, vector=steering_vector.cpu().numpy())
```

### Episodic Memory
```python
# Using sentence-transformers for embeddings
from sentence_transformers import SentenceTransformer
embedder = SentenceTransformer('all-MiniLM-L6-v2')

# Store
embedding = embedder.encode(prompt + " " + response)
memory_db.add(
    id=turn_id,
    embedding=embedding,
    metadata={
        "prompt": prompt,
        "response": response,
        "quality": quality_score,
        "signals": signals,
        "timestamp": datetime.now().isoformat()
    }
)

# Retrieve
query_embedding = embedder.encode(query_prompt)
results = memory_db.search(query_embedding, top_k=5)
```

## Error Handling

All commands should return `Result<T, String>` where the error string is user-friendly:

```rust
// Good error messages
"No discourse found with ID: abc123"
"Steering vector file not found: /path/to/vector.npz"
"Memory database not initialized"
"Quality threshold must be between 0.0 and 1.0"

// Bad error messages
"NoneType object has no attribute 'id'"
"index out of bounds"
```

## Testing

### Manual Testing Script
```python
# Test consolidation
result = trigger_consolidation("discourse_1", "test_adapter", None)
assert result["before_perplexity"] > 0
assert result["after_perplexity"] > 0
assert -1.0 <= result["improvement"] <= 1.0

# Test steering
extract_result = extract_steering_vector("discourse_1", 0.6)
assert os.path.exists(extract_result["vector_path"])

apply_steering_vector(extract_result["vector_path"], 1.5)
status = get_steering_status()
assert status["active"] == True
assert status["scale"] == 1.5

remove_steering_vector()
status = get_steering_status()
assert status["active"] == False

# Test memory
store_turn_memory("turn_1")
memories = retrieve_memories("test query", 5)
assert len(memories) <= 5
assert all(0 <= m["similarity"] <= 1 for m in memories)

stats = get_memory_stats()
assert stats["total"] > 0
assert 0 <= stats["avg_quality"] <= 1
```

## Frontend Integration

Once implemented, the frontend will:

1. **Training**: Show real perplexity metrics in ControlPanel consolidation result
2. **Steering**: Allow users to extract vectors from sessions and apply them with adjustable scale
3. **Memory**: Auto-search memories as users type prompts, showing similar past interactions

The frontend is already complete and waiting for these backend endpoints.
