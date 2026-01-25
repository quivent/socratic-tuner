# Experimental Components

This directory contains components that have UI implementations but incomplete backend support.
These components are hidden from the main UI until their backends are functional.

## SteeringControls.svelte (470 lines)

### Intended Purpose
Steering vector extraction and application for guiding model behavior during inference.
The component would allow users to:
- Extract steering vectors from high-quality discourse turns
- Apply/remove steering vectors with adjustable scale
- Monitor steering vector status (active/inactive)

### Current State
- **UI**: Fully implemented with quality threshold slider, extract/apply/remove buttons
- **Frontend API**: Functions exist in `src/lib/api.js` (extractSteeringVector, applySteeringVector, removeSteeringVector, getSteeringStatus)
- **Backend Commands**: Rust handlers exist in `src-tauri/src/commands/misc.rs`
- **MLX Integration**: Functions in `src-tauri/src/mlx.rs` call Socratic server endpoints

### What's Missing
1. **Socratic Server Endpoints**: The Python `socratic_server.py` must implement:
   - `POST /v1/steering/extract` - Extract steering vector from high-quality turns
   - `POST /v1/steering/apply` - Apply steering vector to current model
   - `POST /v1/steering/remove` - Remove active steering vector

2. **get_steering_status command**: The `getSteeringStatus()` API function is called but no corresponding Tauri command is registered in the backend

3. **Steering Vector Storage**: Need persistent storage for extracted steering vectors

4. **Testing**: No integration tests for steering functionality

### Estimated Effort
- **Low complexity** if socratic_server.py already exists: 2-3 days
  - Implement 3 HTTP endpoints
  - Register get_steering_status command
  - Add error handling

- **High complexity** if building from scratch: 2-3 weeks
  - Research steering vector extraction methodology
  - Implement MLX activation capture
  - Implement vector arithmetic for steering
  - Testing and validation

---

## MemoryPanel.svelte (410 lines)

### Intended Purpose
Episodic memory retrieval system that finds relevant past interactions to inform current responses.
The component would allow users to:
- Auto-search memories based on current prompt text
- View similar memories with quality and similarity scores
- Display neurotransmitter signal patterns from retrieved memories
- Show memory statistics (total count, average quality)

### Current State
- **UI**: Fully implemented with memory cards, similarity badges, signal displays
- **Frontend API**: Functions exist in `src/lib/api.js` (retrieveMemories, getMemoryStats, storeTurnMemory)
- **Backend Commands**: Rust handlers exist in `src-tauri/src/commands/misc.rs`
- **Memory Module**: Partial implementation in `src-tauri/src/memory/` (episodic.rs, embeddings.rs, retrieval.rs)

### What's Missing
1. **Embedding Server**: `EmbeddingClient` in Rust requires a running embedding server
   - Server URL is hardcoded or environment-configured
   - Server must provide semantic embeddings for text

2. **Database Schema**: Memory tables may not be created in production DB
   - Need migration for episodic_memories table
   - Need proper indexing for similarity search

3. **Memory Storage Integration**: `storeTurnMemory` is called but commented out in DiscourseRunner
   - Need to automatically store high-quality turns
   - Need quality threshold configuration

4. **Embedding Server Setup**: No documentation or scripts for starting embedding server

5. **Vector Similarity Search**: Current implementation may use brute-force search
   - Consider adding vector index (pgvector, faiss, etc.) for scale

### Estimated Effort
- **Medium complexity** with existing embedding server: 1 week
  - Set up embedding server (e.g., sentence-transformers)
  - Verify database schema
  - Enable memory storage in discourse flow
  - Add configuration UI

- **High complexity** building complete system: 3-4 weeks
  - Select and integrate embedding model
  - Implement efficient vector storage/search
  - Add memory management (pruning, consolidation)
  - Testing and performance optimization

---

## Reactivation Checklist

To reactivate these components:

1. [ ] Verify backend server endpoints are implemented
2. [ ] Test API calls manually using curl/Postman
3. [ ] Update imports in consuming components:
   - `src/components/ControlPanel.svelte`
   - `src/components/DiscourseRunner.svelte`
4. [ ] Remove experimental placeholders from ControlPanel
5. [ ] Run integration tests
6. [ ] Update this documentation

## Files Affected When Disabled

- `src/components/ControlPanel.svelte` - Imports commented, placeholder added
- `src/components/DiscourseRunner.svelte` - MemoryPanel import and usage commented

## Related Backend Files

- `src-tauri/src/commands/misc.rs` - Tauri command handlers
- `src-tauri/src/mlx.rs` - MLX server integration, steering functions
- `src-tauri/src/memory/` - Episodic memory module
  - `episodic.rs` - Memory storage and retrieval
  - `embeddings.rs` - Embedding client
  - `retrieval.rs` - Memory retriever and formatting
- `src/lib/api.js` - Frontend API wrapper functions
- `src/lib/stores.js` - Svelte stores for component state
