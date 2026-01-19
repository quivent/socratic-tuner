# Episodic Memory System

Cross-session memory via vector search for instant recall in Socratic Tuner.

## Overview

The episodic memory system implements RAG (Retrieval-Augmented Generation) to provide cross-session continuity without waiting for LoRA training. It complements the three-memory architecture:

- **Working Memory**: KV Cache (single session, 8k tokens)
- **Episodic Memory**: Vector DB (cross-session, unlimited) ← THIS SYSTEM
- **Parametric Memory**: LoRA Weights (permanent identity)

## Architecture

### Components

1. **Database Layer** (`db/mod.rs`)
   - `turn_embeddings` table stores 4096-dim vectors as JSON
   - `quality_score` column filters high-quality turns
   - Migration v3 adds episodic memory schema

2. **Memory Module** (`memory/`)
   - `episodic.rs`: Quality scoring and vector storage
   - `embeddings.rs`: MLX server integration for embeddings
   - `retrieval.rs`: Cosine similarity search and context formatting

3. **MLX Server** (`socratic_server.py`)
   - `/v1/embeddings` endpoint extracts layer 40 hidden states
   - Mean-pooled over sequence for semantic representation

4. **Tauri Commands** (`commands/mod.rs`)
   - `store_turn_memory`: Compute and store embeddings
   - `retrieve_memories`: Vector similarity search
   - `get_memory_stats`: Storage metrics

## Quality Scoring

Turns are scored based on neurotransmitter signals and delta magnitude:

```rust
Quality = DA × (1 - GABA) × NE × 0.7 + delta_factor × 0.3
```

Where:
- **DA (dopamine)**: Novelty and improvement signal
- **GABA**: Inhibitory signal (lower is better)
- **NE (norepinephrine)**: Signal clarity
- **delta_factor**: Normalized change magnitude

Only turns with quality > 0.5 are stored in episodic memory.

## Embedding Strategy

### Layer Selection
- **Layer 40** (mid-network) for semantic content
- Balances low-level syntax and high-level semantics
- 4096-dimensional hidden state representation

### Text Combination
Prompt and response are concatenated for embedding:
```
{user_prompt}\n\n{model_response}
```

This captures both the question and answer context.

## Retrieval Process

1. **Embedding Generation**
   - New prompt sent to `/v1/embeddings`
   - Layer 40 hidden state extracted and mean-pooled

2. **Similarity Search**
   - Brute-force cosine similarity (for now)
   - Filter by quality_score >= threshold
   - Return top_k most similar turns

3. **Context Formatting**
   - Format as readable context prefix
   - Truncate responses to 200 chars (configurable)
   - Include similarity and quality scores

## Usage

### Backend (Rust)

```rust
// Store a turn in episodic memory
store_turn_memory(turn_id).await?;

// Retrieve memories for a prompt
let memories = retrieve_memories(prompt, top_k: 5).await?;

// Format as context
let context = format_memory_context(memories, full: false);
```

### Frontend (Svelte)

```javascript
import { invoke } from '@tauri-apps/api/tauri';

// At session start
const memories = await invoke('retrieve_memories', {
    prompt: currentTopic,
    topK: 5
});

// After high-quality turn
if (turn.signals.quality_score > 0.6) {
    await invoke('store_turn_memory', { turnId: turn.id });
}
```

## Storage Requirements

- **Per Turn**: ~20KB (4096 floats × 4 bytes + metadata)
- **1000 Turns**: ~20MB
- **10000 Turns**: ~200MB

SQLite JSON storage is used for compatibility. For production scale, consider:
- Binary vector storage (sqlite-vec)
- Approximate Nearest Neighbor (ANN) algorithms
- Vector quantization for compression

## Performance

### Current Implementation
- **Embedding**: ~50-200ms (depends on text length)
- **Storage**: ~10-50ms (SQLite write)
- **Retrieval**: O(N) brute-force (linear in number of stored turns)

### Optimization Opportunities
- ANN algorithms (FAISS, Annoy) for sub-linear search
- Batch embedding for multiple prompts
- Vector quantization for storage/memory
- Caching frequently retrieved memories

## Integration with Training

Episodic memory complements LoRA training:

1. **Immediate**: Episodic retrieval provides instant context
2. **Periodic**: LoRA training consolidates patterns into weights
3. **Permanent**: Merged adapters become base model

This mirrors biological memory consolidation from hippocampus to cortex.

## Configuration

Environment variables:
- `SOCRATIC_DATA_PATH`: Database location (default: `~/.socratic-tuner`)
- `MLX_SERVER_HOST`: Embedding server host (default: `127.0.0.1`)
- `MLX_SERVER_PORT`: Embedding server port (default: `8080`)

## API Reference

### Tauri Commands

#### `store_turn_memory(turn_id: String) -> Result<(), String>`
Compute quality score, generate embedding, and store in episodic memory.

#### `retrieve_memories(prompt: String, top_k: usize) -> Result<Vec<RetrievedTurn>, String>`
Find top_k most similar turns to the given prompt.

#### `get_memory_stats() -> Result<MemoryStats, String>`
Get statistics about episodic memory storage.

#### `format_memory_context(memories: Vec<RetrievedTurn>, full: bool) -> String`
Format retrieved memories as context string.

#### `check_embedding_server() -> bool`
Check if MLX embedding server is available.

### MLX Endpoint

#### `POST /v1/embeddings`
```json
{
    "text": "Your text here",
    "layer": 40
}
```

Returns:
```json
{
    "embedding": [float, float, ...],
    "dimension": 4096,
    "layer": 40
}
```

## Future Enhancements

1. **ANN Search**: Replace brute-force with approximate nearest neighbor
2. **Multi-Layer Embeddings**: Combine multiple layers for richer representations
3. **Adaptive Quality**: Learn quality threshold from user feedback
4. **Memory Consolidation**: Periodically merge similar memories
5. **Cross-Discourse Search**: Find memories across all sessions
6. **Temporal Decay**: Weight recent memories higher

## Debugging

Check embedding server:
```bash
curl -X POST http://localhost:8080/v1/embeddings \
  -H "Content-Type: application/json" \
  -d '{"text": "test", "layer": 40}'
```

View stored memories:
```sql
SELECT
    t.id, t.user_prompt, t.quality_score,
    te.dimension, te.created_at
FROM turns t
JOIN turn_embeddings te ON t.id = te.turn_id
WHERE t.quality_score > 0.5
ORDER BY t.quality_score DESC;
```

## References

- Quality scoring: `memory/episodic.rs::compute_quality()`
- Similarity search: `memory/episodic.rs::retrieve_similar()`
- Embedding extraction: `socratic_server.py::_handle_embeddings()`
- Database schema: `db/mod.rs::migrate_v3()`
