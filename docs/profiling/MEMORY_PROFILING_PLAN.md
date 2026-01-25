# Memory Profiling Plan: Socratic Tuner

**Author:** Brendan Gregg (Systems Performance Analysis)
**Target:** Tauri/Rust backend (src-tauri/)
**Date:** 2026-01-24

---

## Executive Summary

This application manages LLM inference state across 69 "minds" with a tiered KV cache system. The memory architecture is ambitious: 60 GB hot tier budget for 25 minds, int8 quantized KV caches, LRU eviction to NVMe. Before optimizing, we need to measure. This plan identifies hotspots, recommends tools, and provides a step-by-step protocol.

**Key finding:** The codebase has multiple Vec<Vec<...>> patterns that create fragmented allocations. The 4D attention tensor `Vec<Vec<Vec<Vec<f32>>>>` is the most concerning structure for memory fragmentation and cache efficiency.

---

## 1. Identified Memory Hotspots

### 1.1 Critical: KVCache Attention Tensor

**File:** `~/socratic-tuner/src-tauri/src/signals.rs`
**Lines:** 150-164

```rust
pub struct KVCache {
    /// Keys: [layers][seq_len * num_heads * head_dim]
    pub keys: Vec<Vec<f32>>,
    /// Values: [layers][seq_len * num_heads * head_dim]
    pub values: Vec<Vec<f32>>,
    /// Attention weights (optional): [layers][num_heads][seq_len][seq_len]
    pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,
    pub num_heads: usize,
    pub head_dim: usize,
    pub seq_len: usize,
}
```

**Memory Analysis:**

For Llama 3.3 70B with 2048 tokens:
- `keys`: 80 layers x (2048 x 64 x 128) = 80 x 16.7M floats = 5.3 GB
- `values`: Same = 5.3 GB
- `attention` (when populated): 80 x 64 x 2048 x 2048 = 21.5 billion floats = **85.9 GB**

The 4D attention tensor is the smoking gun. It's optional, but when populated it dwarfs everything else. The nested Vec structure also creates:
1. **Pointer chasing:** Each level of nesting requires a heap lookup
2. **Fragmentation:** Small allocations scattered across the heap
3. **Clone overhead:** `.clone()` calls on line 545-547 copy the entire structure

**Expected allocation pattern:**
- 80 allocations for outer Vec (layers)
- 80 x 64 = 5,120 allocations for heads
- 80 x 64 x 2048 = 10.5M allocations for seq positions
- 80 x 64 x 2048 x 2048 = 21.5B f32 values

This is allocation pathology. Each inner Vec has its own capacity, length, and pointer overhead.

### 1.2 High: Per-Token Signal Generation

**File:** `~/socratic-tuner/src-tauri/src/generation.rs`
**Lines:** 232-260

```rust
let mut token_signals = Vec::new();
// ... in loop:
let signals = self.compute_token_signals(turn_idx, token_idx, &accumulated_text);
token_signals.push(signals);
```

**Memory Analysis:**

Each `NeurotransmitterSignals` struct (line 102-114) contains:
- 2x i32 = 8 bytes
- 9x f64 = 72 bytes
- Total: 80 bytes per token

For a 2048 token response: 160 KB. Not huge, but the pattern of pushing to a Vec without pre-allocation causes reallocation churn.

**Allocation pattern:**
- Initial capacity: 0
- Reallocations at: 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048 tokens
- Each reallocation copies existing data

### 1.3 High: MindPool KV Cache Buffers

**File:** `~/socratic-tuner/src-tauri/src/kv_cache/pool.rs`
**Lines:** 17-46

```rust
pub struct MindPool {
    pub kv_cache: Option<Vec<u8>>,
    // ...
    pub byte_size: usize,
}
```

**Memory Analysis:**

Budget states 25 minds at ~2.4 GB each = 60 GB total. This is the intentional hot tier. But:

1. **Double buffering on eviction** (lines 145-160): When evicting to disk, the data is first written to a new file, then the Vec is dropped. During this window, both exist.

2. **Clone on MindPoolInfo** (lines 194-218): `From<&MindPool>` creates copies of strings for every status check.

### 1.4 Medium: State Managers with Arc<Mutex<>>

**File:** `~/socratic-tuner/src-tauri/src/lib.rs`
**Lines:** 69-74

```rust
let state = AppState {
    db: Mutex::new(db),
    python: Mutex::new(python),
    mlx: Mutex::new(mlx),
    signal_tracker: Mutex::new(signal_tracker),
};
```

**File:** `~/socratic-tuner/src-tauri/src/mlx.rs`
**Lines:** 114-123

```rust
pub struct MLXManager {
    process: Arc<Mutex<Option<Child>>>,
    http_client: reqwest::blocking::Client,
    current_model: Arc<Mutex<Option<String>>>,
    current_backend: Arc<Mutex<MLXBackend>>,
    speculative_settings: Arc<Mutex<SpeculativeSettings>>,
    adapter_weights: AdapterWeights,  // Arc<Mutex<Option<HashMap<String, Vec<f32>>>>>
    speculative_config: Arc<Mutex<crate::speculative::SpeculativeConfig>>,
    speculative_stats: Arc<Mutex<Option<crate::speculative::SpeculativeStats>>>,
}
```

**Memory Analysis:**

Each `Arc<Mutex<T>>`:
- Arc: 16 bytes (pointer + strong count + weak count)
- Mutex: 40 bytes on macOS (pthread_mutex_t)
- Total overhead: ~56 bytes per wrapper

With 8+ wrapped types in MLXManager alone, overhead is ~450 bytes. Not a crisis, but the pattern proliferates across:
- `MemoryManager` (kv_cache/manager.rs)
- `SignalTracker` (signal_tracker.rs)
- Various state structs in commands/

The real cost is lock contention, not memory.

### 1.5 Medium: HashMap Allocations in SignalTracker

**File:** `~/socratic-tuner/src-tauri/src/signal_tracker.rs`
**Lines:** 10-12

```rust
pub struct SignalTracker {
    previous_signals: Mutex<HashMap<String, AggregatedSignals>>,
}
```

**Memory Analysis:**

HashMap bucket overhead is ~3x the data size for typical load factors. Each entry:
- Key (String): 24 bytes + string data
- Value (AggregatedSignals): 7x f64 = 56 bytes
- HashMap overhead: ~40 bytes per entry

For 100 active discourses: ~12 KB. Manageable.

### 1.6 Low: Episodic Memory Embedding Storage

**File:** `~/socratic-tuner/src-tauri/src/memory/episodic.rs`
**Lines:** 89-136

Embeddings are stored in SQLite, not in-memory. The brute-force similarity search loads all embeddings into memory during retrieval, but this is bounded by the query.

---

## 2. Recommended Profiling Tools

### 2.1 Rust-Native Memory Tracking

#### memory-stats crate

Add to `Cargo.toml`:
```toml
memory-stats = "1.1"
```

Usage:
```rust
use memory_stats::memory_stats;

fn log_memory(label: &str) {
    if let Some(usage) = memory_stats() {
        eprintln!("[MEM] {}: physical={} MB, virtual={} MB",
            label,
            usage.physical_mem / 1024 / 1024,
            usage.virtual_mem / 1024 / 1024
        );
    }
}
```

**When to use:** Quick baseline measurements. Add calls before/after major operations.

#### tracking-allocator (custom global allocator)

Add to `Cargo.toml`:
```toml
tracking-allocator = "0.5"
```

Usage in `main.rs`:
```rust
use tracking_allocator::{AllocationTracker, Allocator};

#[global_allocator]
static ALLOCATOR: Allocator<System> = Allocator::system();

fn main() {
    AllocationTracker::new().enable();
    // ... app runs ...
}
```

**When to use:** Track allocation counts and sizes by call site.

### 2.2 jemalloc with Profiling

Add to `Cargo.toml`:
```toml
[target.'cfg(not(target_env = "msvc"))'.dependencies]
tikv-jemallocator = "0.5"

[features]
profiling = ["tikv-jemallocator/profiling"]
```

Usage:
```rust
#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
```

Profiling commands:
```bash
# Enable profiling at runtime
export MALLOC_CONF="prof:true,prof_prefix:jeprof.out"

# Run application
./target/release/socratic-tuner

# Generate heap profile
jeprof --svg ./target/release/socratic-tuner jeprof.out.*.heap > heap.svg
```

**When to use:** Production-quality memory profiling. Best for finding allocation hotspots.

### 2.3 Heaptrack (Linux/macOS)

Install:
```bash
# macOS
brew install heaptrack

# Or build from source for macOS
git clone https://github.com/KDE/heaptrack
cd heaptrack && mkdir build && cd build
cmake .. && make && sudo make install
```

Usage:
```bash
heaptrack ./target/release/socratic-tuner
heaptrack_gui heaptrack.socratic-tuner.*.gz
```

**Output shows:**
- Peak memory usage
- Memory over time
- Allocation call trees
- Temporary allocations (allocate + immediately free)

**When to use:** Best for visualizing allocation patterns and finding leaks.

### 2.4 macOS Instruments

Since this is a Darwin platform:

```bash
# Memory Allocations template
xcrun xctrace record --template 'Allocations' --launch ./target/release/socratic-tuner

# Open in Instruments
open *.trace
```

**When to use:** Deep dive into macOS-specific memory behavior. Shows:
- VM regions
- Malloc zones
- Heap fragmentation

### 2.5 Valgrind Massif (Linux only)

If testing on Linux:
```bash
valgrind --tool=massif ./target/release/socratic-tuner
ms_print massif.out.* | less
```

---

## 3. Instrumentation Points

Add memory tracking at these specific locations:

### 3.1 KVCache Creation/Clone

**File:** `~/socratic-tuner/src-tauri/src/signals.rs`

```rust
// Line 522-552: extract_kv_cache_from_mlx()
// ADD before line 544:
log_memory("Before KVCache creation");

// ADD after line 551:
log_memory("After KVCache creation");
let keys_size: usize = kv.keys.iter().map(|v| v.len() * 4).sum();
let values_size: usize = kv.values.iter().map(|v| v.len() * 4).sum();
let attention_size: usize = kv.attention.as_ref().map(|a| {
    a.iter().flat_map(|l| l.iter().flat_map(|h| h.iter().map(|s| s.len() * 4))).sum()
}).unwrap_or(0);
eprintln!("[KVCache] keys={} MB, values={} MB, attention={} MB",
    keys_size / 1024 / 1024,
    values_size / 1024 / 1024,
    attention_size / 1024 / 1024
);
```

### 3.2 MindPool Load/Evict

**File:** `~/socratic-tuner/src-tauri/src/kv_cache/manager.rs`

```rust
// Line 164: load_mind()
// ADD at function start:
log_memory(&format!("Before load_mind({})", id));

// ADD before return Ok(info):
log_memory(&format!("After load_mind({})", id));

// Line 230: evict_mind()
// ADD at function start:
log_memory(&format!("Before evict_mind({})", id));

// ADD before return Ok:
log_memory(&format!("After evict_mind({})", id));
```

### 3.3 Per-Token Signal Allocation

**File:** `~/socratic-tuner/src-tauri/src/generation.rs`

```rust
// Line 232: generate_stream()
// REPLACE:
let mut token_signals = Vec::new();
// WITH:
let mut token_signals = Vec::with_capacity(2048); // Pre-allocate
log_memory("Token signals Vec allocated");
```

### 3.4 AppState Initialization

**File:** `~/socratic-tuner/src-tauri/src/lib.rs`

```rust
// Line 54: After signal_tracker creation
log_memory("After SignalTracker creation");

// Line 58: After kv_cache_state creation
log_memory("After KVCacheState creation");

// Line 66: After emergent_state creation
log_memory("After EmergentState creation");
```

---

## 4. Expected Memory Usage Calculations

### 4.1 KVCache (Full 70B Model, 2048 tokens)

| Component | Formula | Size |
|-----------|---------|------|
| keys | 80 layers x 2048 x 64 x 128 x 4 bytes | 5.24 GB |
| values | Same as keys | 5.24 GB |
| attention | 80 x 64 x 2048 x 2048 x 4 bytes | 85.9 GB |
| Vec overhead | ~1000 pointers x 24 bytes | 24 KB |
| **Total without attention** | | **10.5 GB** |
| **Total with attention** | | **96.4 GB** |

**Critical insight:** The attention tensor should NEVER be fully populated for the 70B model. It's 85 GB on its own.

### 4.2 MindPool Tier (25 Hot Minds)

| Component | Formula | Size |
|-----------|---------|------|
| Per-mind KV (int8) | 15,000 tokens x 80 layers x 64 heads x 128 dim | 9.8 GB (fp32) |
| int8 quantized | 9.8 GB / 4 | 2.45 GB |
| 25 minds | 2.45 GB x 25 | 61.3 GB |
| Metadata overhead | 25 x 1 KB | 25 KB |
| **Total hot tier** | | **~61 GB** |

This matches the documented 60 GB budget.

### 4.3 SignalTracker (100 Discourses)

| Component | Formula | Size |
|-----------|---------|------|
| HashMap buckets | 100 entries x 128 bytes (with overhead) | 12.8 KB |
| AggregatedSignals | 100 x 56 bytes | 5.6 KB |
| String keys (avg 20 chars) | 100 x (24 + 20) bytes | 4.4 KB |
| **Total** | | **~23 KB** |

### 4.4 RouterCache

| Component | Formula | Size |
|-----------|---------|------|
| 8K tokens (max) | 8192 x 1280 bytes/token (int8) | 10.5 MB |
| Metadata | ~100 bytes | negligible |
| **Total** | | **~10.5 MB** |

### 4.5 Application Baseline

| Component | Estimated Size |
|-----------|----------------|
| Tauri runtime | 50-100 MB |
| reqwest Client | 2-5 MB |
| SQLite (rusqlite) | 10-20 MB |
| tokio runtime | 10-20 MB |
| Static data + code | 20-50 MB |
| **Baseline total** | **~100-200 MB** |

---

## 5. Step-by-Step Profiling Protocol

### Phase 1: Baseline Measurement (30 minutes)

```bash
# 1. Build release with debug symbols
cargo build --release
# Verify size
ls -lh target/release/socratic-tuner

# 2. Run with memory logging (add RUST_LOG)
RUST_LOG=debug ./target/release/socratic-tuner &

# 3. Observe baseline memory
ps aux | grep socratic-tuner
# Note RSS (Resident Set Size)

# 4. Use Activity Monitor or htop to watch memory over 5 minutes idle
```

**Expected baseline:** 100-200 MB before any model loaded.

### Phase 2: Model Load Impact (30 minutes)

```bash
# 1. Through the UI, load the 1B model first (smallest)
# Record memory before and after

# 2. Unload, wait 30 seconds
# Record memory (check for leaks)

# 3. Load 3B model
# Record memory

# 4. Load 70B model
# Record memory

# Document the delta for each model size
```

**Expected pattern:**
- 1B: +500 MB
- 3B: +2 GB
- 70B: +40 GB (model weights)

### Phase 3: Inference Memory Growth (1 hour)

```bash
# 1. With 70B loaded, run a single turn with 100 tokens
# Record memory before and after

# 2. Run 10 turns, 500 tokens each
# Record memory after each turn

# 3. Check if memory returns to baseline after conversation ends
# This tests for per-turn leaks

# Plot: Memory vs Turn Number
```

**Watch for:**
- Linear growth (leak)
- Saw-tooth pattern (expected with GC-like cleanup)
- Step functions (large allocation events)

### Phase 4: KVCache Attention Tensor Test (1 hour)

This is the critical test. Temporarily modify the code to always populate the attention tensor, then measure:

```bash
# 1. Modify signals.rs to force attention population
# (Keep backup of original)

# 2. Build and run with small sequence length (128 tokens)
# Measure memory

# 3. Double sequence length (256 tokens)
# Measure memory

# 4. Expected: Memory should grow by 4x (attention is O(seq_len^2))

# 5. Revert the change immediately
```

**Critical validation:** If memory grows more than O(n^2), there's a leak in the attention handling.

### Phase 5: Multi-Mind Eviction Test (1 hour)

```bash
# 1. Start with empty hot tier
# Record memory

# 2. Load 5 minds rapidly
# Record memory

# 3. Load 25 minds (should trigger evictions at 25)
# Record memory

# 4. Load 1 more mind (should evict LRU)
# Verify memory doesn't exceed budget

# 5. Reload an evicted mind
# Verify NVMe round-trip time (~0.5s target)
```

**Watch for:**
- Memory exceeding 60 GB budget
- Eviction not triggering
- Double-buffering during eviction causing spike

### Phase 6: Long-Running Stress Test (4 hours)

```bash
# 1. Run synthetic workload:
#    - Random mind selection
#    - 10 inference calls per minute
#    - Log memory every minute

# 2. After 4 hours, compare:
#    - Starting memory
#    - Peak memory
#    - Ending memory

# 3. If ending > starting + 10%, investigate leak
```

### Phase 7: Heap Profile Analysis (2 hours)

```bash
# 1. Enable jemalloc profiling
export MALLOC_CONF="prof:true,prof_prefix:jeprof.out,lg_prof_interval:30"

# 2. Run application for 30 minutes with typical workload

# 3. Generate flame graph
jeprof --svg ./target/release/socratic-tuner jeprof.out.*.heap > heap.svg

# 4. Look for:
#    - Large allocations (wide bars)
#    - Deep stacks (many levels)
#    - Unexpected hotspots
```

---

## 6. Success Criteria

After profiling, the following should be validated:

| Metric | Target | Alert Threshold |
|--------|--------|-----------------|
| Baseline memory | < 200 MB | > 500 MB |
| Memory per mind (hot) | ~2.4 GB | > 3 GB |
| Peak during eviction | < 65 GB | > 70 GB |
| Memory after 4h stress | < baseline + 10% | > baseline + 20% |
| Attention tensor size | 0 (disabled) or bounded | > 1 GB |

---

## 7. Hypotheses to Test

1. **Hypothesis:** The 4D attention tensor is never fully populated in production.
   **Test:** Add logging when `attention` field is Some.
   **Expected:** Only populated for debugging/visualization.

2. **Hypothesis:** Per-token signal allocation causes reallocation churn.
   **Test:** Profile with/without pre-allocation.
   **Expected:** 2-3x fewer allocations with pre-allocation.

3. **Hypothesis:** MindPool eviction causes temporary 2x memory spike.
   **Test:** Monitor memory during forced eviction.
   **Expected:** Spike of ~2.4 GB during eviction write.

4. **Hypothesis:** Arc<Mutex<>> wrappers are not a significant memory cost.
   **Test:** Count instances, multiply by 56 bytes.
   **Expected:** < 10 KB total.

5. **Hypothesis:** SQLite embedding storage doesn't leak memory.
   **Test:** Insert 10,000 embeddings, check memory.
   **Expected:** Memory growth < 10 MB (embeddings on disk).

---

## 8. Quick Wins (Implement After Profiling)

Based on code review, these are likely improvements (validate with data first):

1. **Pre-allocate token_signals Vec** (generation.rs:232)
   - Change: `Vec::new()` to `Vec::with_capacity(2048)`
   - Impact: Eliminates 11 reallocations per generation

2. **Flatten attention tensor** (signals.rs:157)
   - Change: `Vec<Vec<Vec<Vec<f32>>>>` to `Vec<f32>` with index math
   - Impact: Reduces allocation count from millions to 1

3. **Pool MindPoolInfo allocations** (pool.rs:194-218)
   - Change: Use string interning for id/name fields
   - Impact: Reduces allocation in hot path

4. **Add memory pressure callbacks** (manager.rs)
   - Change: Subscribe to system memory pressure notifications
   - Impact: Proactive eviction before OOM

---

## Appendix A: Quick Reference Commands

```bash
# macOS memory monitoring
vm_stat 1  # Every second
top -l 1 -s 0 -pid $(pgrep socratic)

# Process-specific memory
ps -o pid,rss,vsz -p $(pgrep socratic)

# Rust memory stats at runtime
# (requires memory-stats crate)
RUST_LOG=memory=trace ./target/release/socratic-tuner

# jemalloc heap dump
kill -USR1 $(pgrep socratic)  # Trigger dump

# Activity Monitor CLI equivalent
sample socratic-tuner 10 -file sample.txt
```

---

*Remember: Measure first, optimize second. The flamegraph doesn't lie.*
