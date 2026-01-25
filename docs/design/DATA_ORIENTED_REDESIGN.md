# Data-Oriented Memory Redesign for Socratic Tuner

**Author**: Martin Thompson (Mechanical Sympathy Analysis)
**Date**: January 2026
**Status**: Design Document

---

## Executive Summary

The current Socratic Tuner architecture exhibits classic object-oriented pathologies
that are hostile to modern CPU cache hierarchies. I see nested Vec allocations
creating pointer-chasing nightmares, per-token signal structs fragmenting memory
across the heap, and `Arc<Mutex<>>` wrappers creating false sharing and lock
contention. This document proposes a data-oriented redesign that respects the
memory hierarchy and transforms the hot path from cache-hostile to cache-friendly.

The fundamental insight: **Your data layout IS your performance.**

---

## 1. Analysis of Current Memory Access Patterns

### 1.1 Hot Path Identification

The critical hot paths in order of frequency:

1. **Signal Computation Pipeline** (~1000x per generation)
   - `compute_layer_signals()` iterates all 80 layers
   - `compute_zone_signals()` slices layer data multiple times
   - `compute_multi_frame_signals()` chains four frame computations

2. **KV Cache Access** (~100x per generation)
   - Keys: `Vec<Vec<f32>>` - 80 layers x (seq_len * heads * head_dim)
   - Values: same structure
   - Attention: `Option<Vec<Vec<Vec<Vec<f32>>>>>` - 4D nested allocation horror

3. **Token Processing** (~50 tokens per turn)
   - `NeurotransmitterSignals` struct allocated per token
   - Signal aggregation iterates all tokens repeatedly

4. **Mind Pool Management** (~10x per session)
   - LRU eviction scans all hot pools
   - Snapshot saves serialize entire caches

### 1.2 Cold Path Identification

Less frequently accessed:
- Experiment metadata (once per session)
- Adapter weights (once per discourse)
- Emergent model parameters (once per turn)
- Database queries (persisted state)

### 1.3 Current Memory Layout Problems

```
CURRENT KVCache LAYOUT (CACHE-HOSTILE):
============================================================

struct KVCache {
    keys: Vec<Vec<f32>>,      // Pointer -> Pointer -> data
    values: Vec<Vec<f32>>,    // Another indirection chain
    attention: Option<Vec<Vec<Vec<Vec<f32>>>>>,  // 4 levels of indirection!
    ...
}

Memory Access Pattern:

    [KVCache struct]
         |
         +---> [Vec header: ptr, len, cap]
                    |
                    +---> [Vec<f32> layer 0]
                    |          |
                    |          +---> [actual f32 data]  <- FINALLY! 3 pointer chases
                    |
                    +---> [Vec<f32> layer 1]
                               |
                               +---> [actual f32 data]  <- Different cache line!
                    ...

Cache Line Utilization:
    - 64 bytes per cache line
    - Each Vec header consumes 24 bytes (ptr + len + cap)
    - Layer data scattered across heap
    - Prefetcher defeated by pointer chasing
```

### 1.4 Clone Epidemic Analysis

Current clone distribution (77 calls across 24 files):

| File                      | Clones | Impact |
|---------------------------|--------|--------|
| mlx.rs                    | 11     | HIGH - Hot path JSON parsing |
| commands/training.rs      | 8      | MEDIUM - Request handling |
| signals.rs                | 6      | HIGH - Every signal computation |
| memory/episodic.rs        | 5      | LOW - Infrequent access |
| kv_cache/manager.rs       | 5      | HIGH - Every mind access |
| commands/emergent.rs      | 5      | MEDIUM - Per-turn |

**Root Cause**: `#[derive(Clone)]` on every struct combined with Tauri command
boundary requirements. The type system forces clones at IPC boundaries, but
internal processing should use zero-copy patterns.

---

## 2. Proposed Data Structure Redesigns

### 2.1 Flat KV Cache Layout

Replace nested Vecs with a single contiguous allocation:

```
PROPOSED FLAT KVCache LAYOUT:
============================================================

struct KVCacheFlat {
    // Single contiguous allocation for all layer data
    keys: Box<[f32]>,           // [layers * seq_len * heads * head_dim]
    values: Box<[f32]>,         // Same layout

    // Attention as optional separate buffer
    attention: Option<Box<[f32]>>,  // [layers * heads * seq_len * seq_len]

    // Dimensions for indexing
    num_layers: u32,
    seq_len: u32,
    num_heads: u32,
    head_dim: u32,
}

impl KVCacheFlat {
    #[inline(always)]
    fn key_offset(&self, layer: usize, seq: usize, head: usize) -> usize {
        layer * (self.seq_len as usize * self.num_heads as usize * self.head_dim as usize)
            + seq * (self.num_heads as usize * self.head_dim as usize)
            + head * self.head_dim as usize
    }

    // Zero-copy slice for a layer
    fn layer_keys(&self, layer: usize) -> &[f32] {
        let stride = self.seq_len as usize * self.num_heads as usize * self.head_dim as usize;
        let start = layer * stride;
        &self.keys[start..start + stride]
    }
}

Memory Layout (Cache-Friendly):

    [KVCacheFlat struct: 48 bytes]
         |
         +---> [Contiguous f32 array]
               |
               [layer0 keys][layer1 keys][layer2 keys]...[layer79 keys]
               <----------- Sequential access, prefetcher happy ---------->

Benefits:
    - Single allocation, single pointer dereference
    - Sequential access enables hardware prefetching
    - Layers adjacent in memory = cache line reuse
    - SIMD-friendly for vectorized operations
```

### 2.2 Structure of Arrays for Signals

Replace Array of Structures (AoS) with Structure of Arrays (SoA):

```
CURRENT (AoS - Cache Hostile):
============================================================

struct LayerSignals {
    layer_idx: usize,      // 8 bytes
    mean_abs_k: f64,       // 8 bytes
    mean_abs_v: f64,       // 8 bytes
    max_abs: f64,          // 8 bytes
    sparsity: f64,         // 8 bytes
    std_dev: f64,          // 8 bytes
}                          // = 48 bytes per layer

Vec<LayerSignals>: 80 layers * 48 bytes = 3840 bytes
                   Spread across ~60 cache lines

Access pattern for "iterate all mean_abs_v":
    [L0.idx][L0.k][L0.v*][L0.max][L0.sparse][L0.std]
                  ^^^
    [L1.idx][L1.k][L1.v*][L1.max][L1.sparse][L1.std]
                  ^^^
    ...
    Only 8 bytes useful per 48-byte fetch = 17% utilization


PROPOSED (SoA - Cache Friendly):
============================================================

struct LayerSignalsSoA {
    // Parallel arrays - same field for all layers contiguous
    mean_abs_k: [f64; 80],    // 640 bytes, 10 cache lines
    mean_abs_v: [f64; 80],    // 640 bytes, 10 cache lines
    max_abs: [f64; 80],       // 640 bytes, 10 cache lines
    sparsity: [f64; 80],      // 640 bytes, 10 cache lines
    std_dev: [f64; 80],       // 640 bytes, 10 cache lines
}                             // = 3200 bytes total

Access pattern for "iterate all mean_abs_v":
    [L0.v][L1.v][L2.v][L3.v][L4.v][L5.v][L6.v][L7.v]...
    <-------- 8 values per cache line, 100% utilized -------->

Benefits:
    - Cache line fully utilized for single-field iterations
    - SIMD can process 4 f64 or 8 f32 values per instruction
    - Compiler can auto-vectorize simple loops
    - Zone computations (layers 0-10, 10-20, etc.) stay in cache
```

### 2.3 Token Signal Ring Buffer

Replace per-token heap allocations with a fixed-size ring buffer:

```
PROPOSED TOKEN SIGNAL BUFFER:
============================================================

const MAX_TOKENS_PER_TURN: usize = 4096;
const SIGNAL_FIELDS: usize = 9;  // gaba, dopamine, ne, glutamate, ach, serotonin, entropy, perplexity, attention_sparsity

struct TokenSignalBuffer {
    // Fixed-size contiguous buffer
    // Layout: [token0_field0, token0_field1, ..., token0_field8, token1_field0, ...]
    data: Box<[f32; MAX_TOKENS_PER_TURN * SIGNAL_FIELDS]>,

    // Write position (ring buffer style)
    write_pos: AtomicU32,

    // Read position
    read_pos: AtomicU32,

    // Current token count this turn
    token_count: AtomicU32,
}

impl TokenSignalBuffer {
    #[inline(always)]
    fn write_signal(&self, token_idx: usize, signal: TokenSignalView) {
        let base = token_idx * SIGNAL_FIELDS;
        unsafe {
            // Unchecked write - bounds checked at buffer level
            *self.data.get_unchecked_mut(base + 0) = signal.gaba;
            *self.data.get_unchecked_mut(base + 1) = signal.dopamine;
            *self.data.get_unchecked_mut(base + 2) = signal.ne;
            // ... etc
        }
    }

    // Zero-copy aggregation
    fn aggregate(&self) -> AggregatedSignals {
        let count = self.token_count.load(Ordering::Acquire) as usize;
        let mut gaba_sum = 0.0f32;
        let mut dopamine_max = f32::NEG_INFINITY;
        // ...

        for i in 0..count {
            let base = i * SIGNAL_FIELDS;
            gaba_sum += self.data[base + 0];
            dopamine_max = dopamine_max.max(self.data[base + 1]);
        }

        AggregatedSignals {
            gaba_mean: gaba_sum / count as f32,
            dopamine_peak: dopamine_max,
            // ...
        }
    }

    fn reset(&self) {
        self.token_count.store(0, Ordering::Release);
    }
}

Benefits:
    - Zero heap allocations during generation
    - Predictable memory layout
    - Lock-free concurrent access
    - Cache-friendly sequential iteration
    - Reused across turns (no allocation churn)
```

---

## 3. Arena/Pool Allocator Recommendations

### 3.1 Allocator Selection Matrix

| Use Case | Allocator | Rationale |
|----------|-----------|-----------|
| Per-turn scratch | `bumpalo` | Fast bump allocation, batch free |
| Signal computation | `typed-arena` | Type-safe, no individual dealloc |
| KV cache pools | Custom slab | Fixed-size blocks, LRU-aware |
| String interning | `string-interner` | Deduplicate prompt tokens |

### 3.2 Bumpalo for Turn-Scoped Allocations

```rust
use bumpalo::Bump;

struct TurnContext<'a> {
    arena: &'a Bump,
}

impl<'a> TurnContext<'a> {
    fn compute_signals(&self, kv: &KVCacheFlat) -> &'a LayerSignalsSoA {
        // Allocate in arena - freed when turn completes
        let signals = self.arena.alloc(LayerSignalsSoA::default());

        // Populate without heap allocation
        for layer in 0..80 {
            let keys = kv.layer_keys(layer);
            signals.mean_abs_k[layer] = compute_mean_abs(keys);
            // ...
        }

        signals
    }
}

// Usage in generation loop:
fn process_turn(kv: &KVCacheFlat) -> TurnResult {
    let arena = Bump::with_capacity(64 * 1024);  // 64KB scratch
    let ctx = TurnContext { arena: &arena };

    let signals = ctx.compute_signals(kv);
    let zones = ctx.compute_zones(signals);
    let result = ctx.compute_multi_frame(zones);

    // Convert to owned for return, then arena drops
    result.to_owned()
}  // <- arena.reset() implicit here
```

### 3.3 Custom Slab Allocator for Mind Pools

```
MIND POOL SLAB ALLOCATOR:
============================================================

                  MindPoolSlab
    +------------------------------------------+
    |  Slot 0: 2.4GB   [HOT - Claude Shannon]  |
    +------------------------------------------+
    |  Slot 1: 2.4GB   [HOT - Alan Turing]     |
    +------------------------------------------+
    |  Slot 2: 2.4GB   [COLD - Free]           |
    +------------------------------------------+
    |  ...                                      |
    +------------------------------------------+
    |  Slot 24: 2.4GB  [HOT - John von Neumann]|
    +------------------------------------------+

    Total: 25 slots * 2.4GB = 60GB budget

struct MindPoolSlab {
    // Pre-allocated slots
    slots: [Option<NonNull<[u8]>>; MAX_HOT_MINDS],

    // Slot metadata (separate for cache efficiency)
    metadata: [SlotMetadata; MAX_HOT_MINDS],

    // Free slot bitmap
    free_bitmap: AtomicU32,

    // LRU tracking (intrusive linked list indices)
    lru_head: AtomicU8,
    lru_tail: AtomicU8,
}

struct SlotMetadata {
    mind_id: [u8; 32],        // Fixed-size ID
    last_access: AtomicU64,   // Epoch timestamp
    access_count: AtomicU64,
    token_count: AtomicU32,
    byte_size: AtomicU32,
    lru_prev: AtomicU8,
    lru_next: AtomicU8,
}

Benefits:
    - Zero allocation for slot assignment
    - O(1) LRU eviction via intrusive list
    - Metadata separate from data (hot/cold split)
    - Lock-free access pattern tracking
```

---

## 4. Clone Elimination Strategies

### 4.1 Borrowed Views Pattern

Replace owned signal structs with borrowed views:

```rust
// BEFORE: Forces clone at every boundary
pub struct NeurotransmitterSignals {
    pub turn_idx: i32,
    pub token_idx: i32,
    pub gaba: f64,
    // ... 7 more fields
}

// AFTER: Zero-copy view into buffer
pub struct TokenSignalView<'a> {
    data: &'a [f32],  // Slice into TokenSignalBuffer
    token_idx: u32,
}

impl<'a> TokenSignalView<'a> {
    #[inline(always)]
    pub fn gaba(&self) -> f32 { self.data[0] }
    #[inline(always)]
    pub fn dopamine(&self) -> f32 { self.data[1] }
    // ... accessors are inlined, no field storage cost
}
```

### 4.2 Tauri Command Boundary Serialization

The Tauri IPC boundary requires serialization. Instead of cloning Rust structs,
serialize directly from the flat buffers:

```rust
// BEFORE: Clone into owned struct, then serialize
#[tauri::command]
fn get_signals(state: State<AppState>) -> Vec<NeurotransmitterSignals> {
    state.signals.lock().unwrap().clone()  // <- CLONE!
}

// AFTER: Serialize from buffer without intermediate struct
#[tauri::command]
fn get_signals(state: State<AppState>) -> serde_json::Value {
    let buffer = state.signal_buffer.read();
    let count = buffer.token_count();

    // Build JSON array directly from flat buffer
    let mut signals = Vec::with_capacity(count);
    for i in 0..count {
        signals.push(serde_json::json!({
            "gaba": buffer.field_slice(Field::Gaba)[i],
            "dopamine": buffer.field_slice(Field::Dopamine)[i],
            // ...
        }));
    }

    serde_json::Value::Array(signals)
}
```

### 4.3 Copy-on-Write for Shared State

For truly shared state (previous turn signals for delta computation):

```rust
use std::sync::Arc;
use arc_swap::ArcSwap;

struct SignalTracker {
    // Copy-on-write previous signals
    previous: ArcSwap<LayerSignalsSoA>,
}

impl SignalTracker {
    fn update(&self, new_signals: LayerSignalsSoA) {
        // Readers see old value until swap completes
        // Single atomic operation, no lock
        self.previous.store(Arc::new(new_signals));
    }

    fn compute_deltas(&self, current: &LayerSignalsSoA) -> SignalDeltas {
        let prev = self.previous.load();  // Arc clone only (cheap)
        // prev is borrowed, no data clone
        compute_deltas_impl(current, &*prev)
    }
}
```

### 4.4 Static Dispatch for Hot Paths

Replace `dyn Trait` with enum dispatch or generics:

```rust
// BEFORE: Dynamic dispatch forces boxing and pointer chase
trait SignalComputer {
    fn compute(&self, kv: &KVCache) -> Box<dyn Signals>;
}

// AFTER: Static dispatch, inlined
enum SignalFrame {
    Biological,
    Information,
    Thermodynamic,
    Topological,
}

fn compute_frame(frame: SignalFrame, kv: &KVCacheFlat, out: &mut MultiFrameSignals) {
    match frame {
        SignalFrame::Biological => compute_biological(kv, &mut out.biological),
        SignalFrame::Information => compute_information(kv, &mut out.information),
        SignalFrame::Thermodynamic => compute_thermo(kv, &mut out.thermodynamic),
        SignalFrame::Topological => compute_topo(kv, &mut out.topological),
    }
}
```

---

## 5. Cache-Friendly Signal Computation Pipeline

### 5.1 Pipeline Overview

```
PROPOSED SIGNAL COMPUTATION PIPELINE:
============================================================

Input: KVCacheFlat (contiguous memory)
       |
       v
+------------------+
| Layer Statistics |  Single pass over all layers
| (SoA buffers)    |  mean_abs, max_abs, sparsity computed together
+------------------+
       |
       v  (Data stays in L2/L3 cache)
       |
+------+------+------+------+
|      |      |      |      |
v      v      v      v      v
[Bio] [Info] [Thermo][Topo] [Arch]
       |      |      |      |
       +------+------+------+
              |
              v
       MultiFrameSignals (packed output)

Key Insight: Compute ALL frames in single pass while data is cache-hot
```

### 5.2 Fused Loop Implementation

```rust
fn compute_all_signals(kv: &KVCacheFlat, prev: Option<&LayerSignalsSoA>) -> MultiFrameSignals {
    // Single allocation for all outputs
    let mut layer_stats = LayerSignalsSoA::default();
    let mut bio = ZoneSignals::default();
    let mut info = InfoSignals::default();
    let mut thermo = ThermoSignals::default();
    let mut topo = TopoSignals::default();

    // Accumulators for frame computations
    let mut glu_sum = 0.0;
    let mut early_entropy = 0.0;
    let mut heat_input = 0.0;
    let mut first_std = 0.0;

    // SINGLE PASS over all layers
    for layer in 0..kv.num_layers as usize {
        let keys = kv.layer_keys(layer);
        let values = kv.layer_values(layer);

        // Compute layer statistics (cache-hot)
        let (mean_k, mean_v, max_abs, sparsity, std_dev) =
            compute_layer_stats_simd(keys, values);

        // Store in SoA
        layer_stats.mean_abs_k[layer] = mean_k;
        layer_stats.mean_abs_v[layer] = mean_v;
        layer_stats.max_abs[layer] = max_abs;
        layer_stats.sparsity[layer] = sparsity;
        layer_stats.std_dev[layer] = std_dev;

        // Accumulate for frames based on layer position
        let zone = layer_zone(layer, kv.num_layers as usize);

        match zone {
            Zone::Glu => glu_sum += mean_v,
            Zone::Gaba => { /* delta computation */ },
            Zone::Ach => { /* attention/sparsity */ },
            Zone::Ne => { /* peak tracking */ },
            Zone::Da => { /* reward delta */ },
        }

        // Early layers for info frame
        if layer < kv.num_layers as usize / 4 {
            early_entropy += entropy_contribution(mean_v);
            heat_input += mean_v * mean_v + std_dev * std_dev;
        }

        // Topo expansion tracking
        if layer == 0 {
            first_std = std_dev;
        }
    }

    // Finalize frame signals from accumulators
    bio.glu = glu_sum;
    info.bandwidth = early_entropy;
    thermo.heat_input = heat_input;
    topo.expansion = (layer_stats.std_dev[kv.num_layers as usize / 3 - 1] - first_std)
                     / (kv.num_layers as f64 / 3.0);

    // Delta computations if previous available
    if let Some(prev) = prev {
        bio.gaba = compute_gaba_delta(&layer_stats, prev);
        bio.da = compute_da_delta(&layer_stats, prev);
        info.novelty = compute_kl_divergence(&layer_stats, prev);
        thermo.cooling_rate = compute_cooling(&layer_stats, prev);
        topo.attractor_shift = compute_l2_distance(&layer_stats, prev);
    }

    MultiFrameSignals {
        biological: bio,
        information: info,
        thermodynamic: thermo,
        topological: topo,
        layer_stats,
    }
}
```

### 5.3 SIMD-Accelerated Statistics

```rust
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[inline(always)]
fn compute_layer_stats_simd(keys: &[f32], values: &[f32]) -> (f64, f64, f64, f64, f64) {
    unsafe {
        let mut sum_k = _mm256_setzero_ps();
        let mut sum_v = _mm256_setzero_ps();
        let mut max_abs = _mm256_setzero_ps();
        let mut near_zero_count = 0u32;

        let abs_mask = _mm256_set1_ps(-0.0);  // Sign bit mask for abs
        let threshold = _mm256_set1_ps(0.01);

        // Process 8 floats at a time
        for i in (0..keys.len()).step_by(8) {
            let k = _mm256_loadu_ps(keys.as_ptr().add(i));
            let v = _mm256_loadu_ps(values.as_ptr().add(i));

            let k_abs = _mm256_andnot_ps(abs_mask, k);
            let v_abs = _mm256_andnot_ps(abs_mask, v);

            sum_k = _mm256_add_ps(sum_k, k_abs);
            sum_v = _mm256_add_ps(sum_v, v_abs);
            max_abs = _mm256_max_ps(max_abs, _mm256_max_ps(k_abs, v_abs));

            // Count near-zero
            let k_near = _mm256_cmp_ps(k_abs, threshold, _CMP_LT_OQ);
            let v_near = _mm256_cmp_ps(v_abs, threshold, _CMP_LT_OQ);
            near_zero_count += _mm256_movemask_ps(k_near).count_ones();
            near_zero_count += _mm256_movemask_ps(v_near).count_ones();
        }

        // Horizontal reduction
        let mean_k = hsum_ps(sum_k) as f64 / keys.len() as f64;
        let mean_v = hsum_ps(sum_v) as f64 / values.len() as f64;
        let max = hmax_ps(max_abs) as f64;
        let sparsity = near_zero_count as f64 / (keys.len() + values.len()) as f64;

        // Second pass for std_dev (or use Welford's online algorithm)
        let std_dev = compute_std_dev_simd(keys, values, mean_k, mean_v);

        (mean_k, mean_v, max, sparsity, std_dev)
    }
}
```

---

## 6. Before/After Memory Estimates

### 6.1 Per-Generation Memory Profile

| Component | Current | Proposed | Savings |
|-----------|---------|----------|---------|
| KVCache (80 layers, seq=2048, heads=64, dim=128) | | | |
| - Keys Vec headers | 80 * 24 = 1,920 B | 0 B | 100% |
| - Values Vec headers | 80 * 24 = 1,920 B | 0 B | 100% |
| - Attention 4D Vecs | 80 * 64 * 2048 * 24 = 251 MB | 0 B | 100% |
| - Key data | 80 * 2048 * 64 * 128 * 4 = 5.24 GB | 5.24 GB | 0% |
| - Value data | 5.24 GB | 5.24 GB | 0% |
| - Attention data | 80 * 64 * 2048 * 2048 * 4 = 171 GB | 171 GB | 0% |
| **Subtotal overhead** | **~252 MB** | **~0 B** | **100%** |
| | | | |
| LayerSignals (80 layers) | 80 * 48 = 3,840 B | 3,200 B (SoA) | 17% |
| Token signals (2048 tokens) | 2048 * 72 = 147 KB | 2048 * 36 = 73.7 KB | 50% |
| Signal clones per turn | 6 * 147 KB = 884 KB | 0 | 100% |
| | | | |
| **Total overhead reduction** | | | **~252 MB** |

### 6.2 Memory Allocation Frequency

| Operation | Current Allocations | Proposed Allocations |
|-----------|---------------------|----------------------|
| Per token processed | 3-5 | 0 |
| Per layer computed | 1 | 0 |
| Per frame computed | 4 | 0 |
| Per turn completed | ~20 | 2-3 |
| Per mind loaded | ~100 | 1 |

### 6.3 Cache Line Utilization

| Access Pattern | Current | Proposed |
|----------------|---------|----------|
| Layer signal iteration | 17% | 100% |
| Token signal aggregation | 25% | 100% |
| KV cache layer access | 33% | 100% |
| Zone signal computation | 50% | 100% |

---

## 7. Implementation Priorities

### Phase 1: KVCache Flattening (Highest Impact)
1. Replace nested Vecs with flat Box<[f32]>
2. Add indexing methods for layer/head/seq access
3. Update all signal computations to use new layout
4. Benchmark: expect 40-60% speedup on signal pipeline

### Phase 2: Signal SoA Transformation
1. Convert LayerSignals to SoA layout
2. Fuse loop for multi-frame computation
3. Add SIMD kernels for statistics
4. Benchmark: expect 20-30% additional speedup

### Phase 3: Allocation Elimination
1. Introduce bumpalo for turn-scoped allocations
2. Convert TokenSignalBuffer to ring buffer
3. Implement copy-on-write for signal tracker
4. Benchmark: expect 50% reduction in allocator pressure

### Phase 4: Lock Elimination
1. Replace Arc<Mutex<>> with arc_swap where possible
2. Add lock-free mind pool metadata
3. Implement intrusive LRU list
4. Benchmark: expect 10-20% improvement under contention

---

## 8. Conclusion

The current architecture trades memory efficiency for developer convenience.
Every `derive(Clone)`, every nested Vec, every `Arc<Mutex<>>` is a tax paid
on every operation. The machine does not care about your abstractions; it
cares about cache lines and prefetch patterns.

The proposed redesign respects the memory hierarchy:
- L1 (32KB): Token signal buffer, current layer stats
- L2 (256KB): Multi-frame signal computations
- L3 (8MB+): Full layer signal arrays, zone computations
- Main memory: KV cache data (unavoidable at 10GB+)

By transforming data layout from object-oriented to data-oriented, we can:
- Eliminate 252MB of per-generation overhead
- Reduce allocations from 100+ to <5 per turn
- Achieve 100% cache line utilization on hot paths
- Enable SIMD vectorization for 4-8x compute speedup

The code becomes harder to read but the machine becomes happier. And in the
end, the machine's happiness is what determines your token generation latency.

---

*"The most important single aspect of software development is to be clear about
what you are trying to build."* - Bjarne Stroustrup

*"Clear" in this context means: clear to the CPU, not just the programmer.*

-- Martin Thompson
