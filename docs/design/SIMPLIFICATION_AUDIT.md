# Socratic Tuner Memory Bloat Audit

**Author:** Linus Torvalds (channeled)
**Date:** January 2026
**Status:** CRITICAL - This codebase has architectural cancer

---

## 1. "What the Hell Is This?"

I've seen some over-engineered garbage in my time, but this takes the cake. Let me walk you through the worst offenders.

### 1.1 The 4D Attention Tensor Monstrosity

**File:** `src-tauri/src/signals.rs:157`

```rust
pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,
```

What in the actual fuck? A 4-dimensional nested Vec for attention weights? This is `[layers][heads][seq_len][seq_len]`. For a 70B model with 80 layers, 64 heads, and 15K tokens, you're looking at:

```
80 * 64 * 15000 * 15000 * 4 bytes = 4.6 TERABYTES
```

I don't care if it's "optional." The fact that the type system even *allows* this to exist is a design failure. And the hilarious part? The code at `signals.rs:1444-1452` tries to access this 4D monster with bounds checking that will definitely fail because nobody ever actually populates this correctly.

**Verdict:** This struct should be taken out back and shot.

### 1.2 Seven Arc<Mutex<>> Wrappers in One Struct

**File:** `src-tauri/src/mlx.rs:114-123`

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

Every. Single. Field. Has its own Arc<Mutex<>>. This is what happens when you don't understand ownership. You're paying the Mutex overhead seven times per operation, you've got seven possible deadlock points, and you've completely defeated the purpose of Rust's ownership system.

The `adapter_weights` one is especially offensive - it's a type alias at line 102:
```rust
type AdapterWeights = Arc<Mutex<Option<HashMap<String, Vec<f32>>>>>;
```

Arc<Mutex<Option<HashMap<String, Vec<f32>>>>>. Five levels of wrapping. For what? Weights that are either loaded or not loaded. This isn't threading safety, this is threading paranoia.

### 1.3 2076 Lines of Signal Frame Redundancy

**File:** `src-tauri/src/signals.rs`

This file has FOUR different signal frame types that all do the same goddamn thing:

1. **ZoneSignals** (lines 203-220): Biological neurotransmitter signals
2. **InfoSignals** (lines 237-257): Information-theoretic signals
3. **ThermoSignals** (lines 269-289): Thermodynamic signals
4. **TopoSignals** (lines 301-321): Topological signals

And then there's **MultiFrameSignals** (lines 324-336) that holds ALL of them plus raw layer stats. So you're storing the same data FIVE different ways "for different theoretical lenses."

But wait, it gets worse. Look at lines 478-517 - there's ALSO an **ArchitecturalSignals** struct with its own set of per-layer signals, plus **GlobalArchSignals**, **LayerArchSignal**, **LayerAttentionSignal**, **MLPSignal**, **ResidualSignal**, **HeadSignal**, **ClassifiedHead**, and **ArchetypeCounts**.

That's 15+ struct types to represent "how active is each layer." This isn't abstraction, it's masturbation.

### 1.4 The 60GB Budget That Tracks Nothing

**File:** `src-tauri/src/kv_cache/mod.rs:25`

```rust
pub const DEFAULT_BUDGET_BYTES: usize = 60 * 1024 * 1024 * 1024;
```

You've got a 60GB budget constant, but look at what it actually tracks in `manager.rs:89-111`:

```rust
pub struct MemoryManager {
    hot_pools: HashMap<String, MindPool>,
    warm_paths: HashMap<String, PathBuf>,
    budget_bytes: usize,
    used_bytes: usize,  // <-- Only tracks MindPool sizes
    // ...
}
```

This "memory budget" only counts serialized KV cache blobs in `MindPool`. It doesn't count:
- The 4D attention tensors in `signals.rs`
- The signal frame duplications
- The adapter weight storage in MLXManager
- The duplicate `LayerSignals` vectors stored in `MultiFrameSignals.layer_stats`
- The `SpeculativeStats` vectors that grow unbounded

Your "budget" is a lie. You're measuring the temperature of one room while the whole building is on fire.

### 1.5 Duplicate KVCache Definitions

**Files:**
- `src-tauri/src/signals.rs:150-164`
- `src-tauri/src/mlx.rs:889-895`
- `src-tauri/src/generation.rs:67-77`

THREE DIFFERENT STRUCTS all named KVCache or KVCacheData:

```rust
// signals.rs:150
pub struct KVCache {
    pub keys: Vec<Vec<f32>>,
    pub values: Vec<Vec<f32>>,
    pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,  // The 4D monster
    pub num_heads: usize,
    pub head_dim: usize,
    pub seq_len: usize,
}

// mlx.rs:889
pub struct KVCacheData {
    pub keys: Vec<Vec<f32>>,
    pub values: Vec<Vec<f32>>,
    pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,  // Same 4D monster
}

// generation.rs:67
pub struct KVCache {
    pub layers: Vec<LayerCache>,
}
```

Three definitions. Incompatible with each other. All claiming to represent the same data. What happens when you want to pass data between these modules? You clone. And clone. And clone again.

---

## 2. "Delete This"

The following code/abstractions should be removed entirely:

### 2.1 The 4D Attention Field

**Remove:** `signals.rs:157` - `pub attention: Option<Vec<Vec<Vec<Vec<f32>>>>>`

This field is:
- Never properly populated (check `mlx.rs:596` - it just clones whatever garbage comes from the server)
- Computationally impossible to use at scale
- A memory time bomb

**Also remove:** All code that references `kv.attention`:
- `signals.rs:1444-1452` (attention extraction loop)
- `signals.rs:1624-1666` (compute_attention_entropy)
- `signals.rs:1746-1778` (compute_attention_sparsity)

Replace with on-demand entropy computation from the KV values themselves, which you're already doing as a fallback.

### 2.2 The Redundant Signal Frames

**Remove entirely:**
- `InfoSignals` (signals.rs:237-257)
- `ThermoSignals` (signals.rs:269-289)
- `TopoSignals` (signals.rs:301-321)
- All their compute functions (`compute_info_signals`, `compute_thermo_signals`, `compute_topo_signals`)

Pick ONE frame. The biological neurotransmitter mapping is fine. The others are "different theoretical lenses" that exist purely for academic wankery. They're all derived from the same `LayerSignals` anyway.

If someone wants thermodynamic interpretation, they can compute it in the frontend from the raw signals.

### 2.3 The ArchitecturalSignals Hierarchy

**Remove entirely:**
- `HeadSignal` (signals.rs:357-372)
- `ClassifiedHead` (signals.rs:394-401)
- `MLPSignal` (signals.rs:404-417)
- `ResidualSignal` (signals.rs:420-435)
- `LayerArchSignal` (signals.rs:438-447)
- `LayerAttentionSignal` (signals.rs:450-463)
- `ArchetypeCounts` (signals.rs:466-475)
- `ArchitecturalSignals` (signals.rs:478-493)
- `GlobalArchSignals` (signals.rs:496-517)

This is 180 lines of struct definitions for data that nobody uses. The `compute_architectural_signals` function (lines 1426-1531) creates all these beautiful structs and then... what? They go nowhere. The frontend doesn't display per-head archetypes. The training doesn't use head classification. This is resume-driven development.

### 2.4 The Duplicate Type Aliases

**Remove:**
- `mlx.rs:102` - `type AdapterWeights = Arc<Mutex<Option<HashMap<String, Vec<f32>>>>>`

Just inline the goddamn type. Type aliases that make things HARDER to understand are negative value.

### 2.5 Dead Code

**Remove entirely:**
- `generation.rs:493-556` - `parse_mlx_token_signals` is marked `#[allow(dead_code)]` and unused
- `mlx.rs:462-497` - `complete` function is marked `#[allow(dead_code)]` and unused
- `mlx.rs:500-545` - `chat_complete` function is marked `#[allow(dead_code)]` and unused

When you have to `#[allow(dead_code)]`, that's your cue to delete it, not preserve it.

---

## 3. "Compute Don't Store"

The following data is being stored when it should be computed on-demand:

### 3.1 Neurotransmitter Zone Signals

**Current:** `ZoneSignals` is computed and stored in `MultiFrameSignals`

**Should be:** Compute from `Vec<LayerSignals>` when needed

The zone mappings are trivial slicing operations:
```rust
// This should be a method, not a stored struct
fn glu(&self) -> f64 {
    self.layer_stats[0..10].iter().map(|s| s.mean_abs_v).sum()
}
```

**Memory savings:** ~48 bytes per signal frame (6 f64s) * N frames

### 3.2 Layer Signals Stats

**Current:** `signals.rs:591` creates a `Vec<f64>` combining keys and values:
```rust
let combined: Vec<f64> = keys
    .iter()
    .chain(values.iter())
    .map(|&x| x as f64)
    .collect();
```

**Should be:** Compute statistics in a single pass without allocation

```rust
let (sum, sum_sq, count) = keys.iter().chain(values.iter())
    .fold((0.0, 0.0, 0u64), |(s, sq, n), &x| {
        let x = x as f64;
        (s + x, sq + x*x, n + 1)
    });
let mean = sum / count as f64;
let std_dev = ((sum_sq / count as f64) - mean * mean).sqrt();
```

**Memory savings:** Eliminates O(N) temporary allocation per layer

### 3.3 Head Signals

**Current:** `compute_per_head_signals` (signals.rs:1533-1577) creates 5120 PerHeadSignals structs for 70B model

**Should be:** Only compute for layers the user is currently inspecting

Frontend can request head signals for specific layers on demand. Nobody looks at all 5120 heads simultaneously.

**Memory savings:** ~40 bytes * 5120 = 200KB per generation (seems small but adds up with history)

### 3.4 KL Divergences in SpeculativeStats

**Current:** `speculative.rs:30-31` stores full vectors:
```rust
pub kl_divergences: Vec<f64>,
pub draft_confidences: Vec<f64>,
pub target_confidences: Vec<f64>,
```

**Should be:** Store only aggregate statistics (mean, max, min) and the rejection positions

If detailed debugging is needed, compute per-position metrics on demand.

**Memory savings:** O(N) down to O(1) per generation

---

## 4. "Ownership Clarity"

Places where Arc<Mutex<>> can be replaced with simpler patterns:

### 4.1 MLXManager - Interior Mutability Disease

**Current:** Seven Arc<Mutex<>> wrappers

**Solution:** Single RwLock on the whole struct:

```rust
pub struct MLXManagerInner {
    process: Option<Child>,
    current_model: Option<String>,
    current_backend: MLXBackend,
    speculative_settings: SpeculativeSettings,
    adapter_weights: Option<HashMap<String, Vec<f32>>>,
    speculative_config: SpeculativeConfig,
    speculative_stats: Option<SpeculativeStats>,
}

pub struct MLXManager {
    inner: RwLock<MLXManagerInner>,
    http_client: reqwest::blocking::Client,  // Immutable, no lock needed
}
```

Most operations read multiple fields together. Having separate locks means you can't atomically read `current_model` and `current_backend` without risk of inconsistency.

### 4.2 SignalTracker - Unnecessary Mutex

**File:** `signal_tracker.rs:11-12`

```rust
pub struct SignalTracker {
    previous_signals: Mutex<HashMap<String, AggregatedSignals>>,
}
```

But look at how it's used in `lib.rs:73`:
```rust
signal_tracker: Mutex::new(signal_tracker),
```

So you have Mutex<SignalTracker<Mutex<HashMap>>>. Double wrapping for no reason.

**Solution:** Either:
1. Remove inner Mutex - outer AppState Mutex already provides thread safety
2. Or make SignalTracker use thread-local storage if concurrent access is really needed

### 4.3 AppState - The Root of All Evil

**File:** `lib.rs:69-74`

```rust
let state = AppState {
    db: Mutex::new(db),
    python: Mutex::new(python),
    mlx: Mutex::new(mlx),
    signal_tracker: Mutex::new(signal_tracker),
};
```

Plus lines 79-81 add more state:
```rust
.manage(state)
.manage(kv_cache_state)
.manage(competition_state)
.manage(emergent_state)
```

Four separate managed states, each with their own locking semantics. Commands can deadlock if they try to access these in different orders.

**Solution:** Single AppState with interior mutability properly designed:
```rust
pub struct AppState {
    db: Database,  // Already thread-safe (SQLite)
    python: RwLock<PythonManager>,
    mlx: RwLock<MLXManager>,
    kv_cache: RwLock<KVCacheState>,
    competition: RwLock<CompetitionState>,
    emergent: RwLock<EmergentState>,
    signals: RwLock<SignalTracker>,
}
```

One state. One locking hierarchy. Zero deadlocks.

---

## 5. "The Actual Requirements"

What does this app REALLY need in memory?

### 5.1 What It's Trying To Do

1. Run inference on MLX server (HTTP calls, no local state needed)
2. Extract KV cache statistics from inference
3. Compute "neurotransmitter" signals from layer activations
4. Track signal deltas between turns
5. Manage multiple "minds" with different KV cache states
6. Store experiment/discourse metadata in SQLite

### 5.2 What It Actually Needs

**For inference:**
- HTTP client (already have, ~0 bytes state)
- Current model identifier (32 bytes)
- Server process handle (64 bytes)

**For signal extraction:**
- Summary statistics per layer: mean, std, max, sparsity (4 * 8 = 32 bytes per layer)
- For 80 layers: 2.5 KB per generation
- Previous turn signals for delta: 2.5 KB
- **Total: ~5 KB**

**For minds/KV cache:**
- This is the real cost: 15K tokens * 80 layers * 128 dim * 8 bytes = ~150 MB per mind
- 25 hot minds = 3.75 GB (NOT 60 GB)
- The 60 GB budget is for the ENTIRE APP including model weights

**For metadata:**
- SQLite database on disk, minimal RAM footprint
- ~1 KB per experiment, ~500 bytes per discourse, ~200 bytes per turn

### 5.3 Actual Memory Budget

| Component | Current | Required |
|-----------|---------|----------|
| Model weights | 40 GB | 40 GB (external to app) |
| KV caches (25 minds) | 60 GB (claimed) | 3.75 GB |
| Signal history | unbounded | 50 KB (last 10 turns) |
| Attention tensors | 4.6 TB (theoretical) | 0 |
| Signal frame duplicates | ~100 KB | 0 |
| SQLite | ~1 MB | ~1 MB |
| **Total Rust app** | ~60 GB | ~3.8 GB |

You're claiming 60 GB for something that should use under 4 GB.

---

## 6. Priority-Ordered Simplifications

### Priority 1: Critical Memory Bugs (Do This Week)

| Change | File:Line | Memory Savings |
|--------|-----------|----------------|
| Remove 4D attention field | signals.rs:157 | Prevents 4.6 TB theoretical allocation |
| Remove attention-based computations | signals.rs:1444-1452, 1624-1666, 1746-1778 | Eliminates undefined behavior |
| Fix KVCache definition duplication | signals.rs, mlx.rs, generation.rs | Eliminates confusion + cloning |

**Estimated savings:** Prevents catastrophic allocation

### Priority 2: Eliminate Dead Abstraction (Do Next Week)

| Change | File:Line | Memory Savings |
|--------|-----------|----------------|
| Remove InfoSignals, ThermoSignals, TopoSignals | signals.rs:227-321 | ~50 KB per session |
| Remove ArchitecturalSignals hierarchy | signals.rs:357-517 | ~200 KB per generation |
| Remove dead code (parse_mlx_token_signals, etc.) | generation.rs, mlx.rs | Binary size reduction |
| Simplify MLXManager to single RwLock | mlx.rs:114-142 | Lock overhead |

**Estimated savings:** 250 KB per generation, cleaner code

### Priority 3: Compute-Don't-Store Refactors (Do This Month)

| Change | File:Line | Memory Savings |
|--------|-----------|----------------|
| Make zone signals computed properties | signals.rs:203-220 | 48 bytes per frame |
| Streaming stats without allocation | signals.rs:584-592 | O(N) per layer eliminated |
| On-demand head signals | signals.rs:1533-1577 | 200 KB per generation |
| Aggregate-only speculative stats | speculative.rs:14-43 | O(N) per generation |

**Estimated savings:** ~500 KB per generation

### Priority 4: Ownership Cleanup (Do This Quarter)

| Change | File:Line | Memory Savings |
|--------|-----------|----------------|
| Unified AppState with single lock hierarchy | lib.rs:69-81 | Deadlock prevention |
| Remove double-wrapped Mutexes | signal_tracker.rs:11-12 | Lock overhead |
| Inline type aliases | mlx.rs:102 | Code clarity |

**Estimated savings:** Minimal memory, major maintenance improvement

---

## Summary

This codebase is a case study in what happens when you don't think about data representation before you code. You've got:

1. **Impossible data structures** (4D attention tensors)
2. **Pointless abstraction layers** (4 signal frames for 1 dataset)
3. **Lock paranoia** (7 Arc<Mutex<>> in one struct)
4. **Budget fantasy** (claiming 60 GB for a 4 GB requirement)
5. **Copy-paste definitions** (3 KVCache structs)

The fix isn't incremental. You need to:

1. **Delete the attention tensor** - today
2. **Pick one signal frame** - delete the rest
3. **Redesign MLXManager ownership** - one struct, one lock
4. **Actually measure** memory usage with the fixed code

Stop adding abstractions. Start measuring. And for fuck's sake, don't store what you can compute.

-- Linus
