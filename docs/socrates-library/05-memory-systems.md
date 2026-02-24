# 05 — Memory Systems

Three memory systems serve different purposes.

## 1. KV Cache Memory Manager (`kv_cache/`)

Manages KV cache snapshots across 64 minds with tiered storage.

### Constants (`kv_cache/mod.rs`)
```rust
pub const DEFAULT_BUDGET_BYTES: usize = 60 * 1024 * 1024 * 1024;  // 60 GB
pub const DEFAULT_MAX_HOT_MINDS: usize = 25;
pub const DEFAULT_TOKENS_PER_MIND: usize = 15_000;
pub const ESTIMATED_SWAP_TIME_SECS: f64 = 0.5;
```

### Hardware Assumptions
- 128 GB unified memory Mac
- Llama 3.3 70B (40 GB model weights)
- int8 quantized KV caches
- 25 minds × ~2.4 GB each = 60 GB budget
- Remaining 28 GB for OS + app + overhead

### Tiers

| Tier | Location | Access Time | Capacity |
|------|----------|-------------|----------|
| Hot | Unified memory | Instant | 25 minds, 60 GB |
| Cold | NVMe disk | ~0.5s swap | Unlimited |

### Eviction
LRU eviction when budget exceeded. Least-recently-used mind demoted from hot to cold.

### Submodules
- `manager.rs` — `MemoryManager` with hot/cold tier logic
- `pool.rs` — `MindPool`, `MindPoolInfo` per-mind storage
- `router.rs` — `RouterCache`, `RouterCacheInfo` for mind selection caching

### Commands (18)
`kv_load_mind`, `kv_evict_mind`, `kv_save_snapshot`, `kv_get_stats`, `kv_list_hot`, `kv_list_warm`, `kv_get_mind_info`, `kv_is_hot`, `kv_register_mind`, `kv_clear_all`, `kv_set_budget`, `kv_set_max_hot`, `kv_router_info`, `kv_router_update`, `kv_router_save`, `kv_router_clear`, `kv_system_status`

## 2. Episodic Memory (`memory/`)

Cross-session RAG (Retrieval-Augmented Generation) using vector embeddings.

### Architecture
```
Turn text → EmbeddingClient → vector (4096-dim) → EpisodicMemory store
Query text → EmbeddingClient → vector → MemoryRetriever → top-K similar turns
```

### Submodules
- `embeddings.rs` — `EmbeddingClient` (HTTP bridge to embedding server)
- `episodic.rs` — `EpisodicMemory` (store/retrieve turn embeddings)
- `retrieval.rs` — `MemoryRetriever` (semantic search)

### Database Support
Migration v3 added:
- `turn_embeddings` table (turn_id → embedding_json, dimension=4096)
- `quality_score` and `embedding_computed` columns on `turns`

### Commands (5+)
`store_turn_memory`, `retrieve_memories`, `get_memory_stats`, `format_memory_context`, `check_embedding_server`

### Frontend Stores
```javascript
retrievedMemories = writable([])  // results from semantic search
memoryStats = writable({ total, avgQuality })
```

## 3. Memory Watchdog (`memory_watchdog.rs`)

Circuit breaker for runaway ML processes.

### Behavior
- Started at app launch: `memory_watchdog::start_global_watchdog()`
- Monitors system memory at 5-second intervals
- At 96% memory usage: auto-kills the process
- Uses `sysinfo` crate for cross-platform memory stats

### Purpose
ML inference and training can consume unbounded memory. The watchdog prevents the system from becoming unresponsive by killing the app before the OS starts swapping.

### Control
- `set_watchdog_enabled` / `get_watchdog_status` commands
- Can be toggled from the UI

## Memory Flow

```
Generation:
    LLM → KV cache (hot pool) → signals computed → candidate created

Between turns:
    KV cache persists in hot pool → enables multi-turn context

Mind switch:
    Current mind's KV cache stays hot → new mind loaded (may evict LRU)

Across sessions:
    Turn embeddings stored in SQLite → retrieved via semantic search

Safety:
    Watchdog monitors total → kills at 96%
```

## Key Architectural Decision

The KV cache tiers are entirely in-process (Rust memory management). The episodic memory uses SQLite + HTTP embedding server. These are separate because:
- KV caches are large binary blobs (GB each) — need direct memory management
- Episodic memories are text + vectors — well-suited for database storage
- KV caches are ephemeral (one session) — episodic memories persist forever
