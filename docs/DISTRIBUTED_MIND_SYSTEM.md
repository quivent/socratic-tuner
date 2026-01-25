# Distributed Mind System

## Overview

A distributed mind architecture where 68+ expert perspectives are stored as KV cache snapshots, routed by a learned parameter matrix, and assembled on-demand.

The system enables a single language model to embody dozens of distinct cognitive perspectives without requiring separate model instances. Each "mind" exists as a frozen snapshot of attention patterns (KV cache), allowing instant personality and expertise switching with zero inference overhead.

---

## Components

| Component | Location | Purpose |
|-----------|----------|---------|
| KV Cache Manager | `src-tauri/src/kv_cache/` | Tiered memory: 25 minds hot in 60GB, rest on disk |
| Mind Parameter Vectors | `src/lib/mind-matrix/params.js` | 68x32 matrix defining each mind's characteristics |
| Interaction Matrix | `src/lib/mind-matrix/interaction.js` | 68x68 matrix of mind-to-mind weights |
| Router (Assembler) | `src/lib/mind-matrix/router.js` | Selects which minds to activate for a query |
| Architecture Docs | `docs/MIND_MATRIX_ARCHITECTURE.md` | Full specification |

---

## User Flow

The system processes each query through a 5-step pipeline that routes, loads, and generates with the appropriate mind assembly.

### Step 1: ROUTER ACTIVATES

```
┌─────────────────────────────────────────────────────────────────┐
│                        USER QUERY                               │
│              "How should I approach this design?"               │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    KEYWORD EXTRACTION                           │
│                                                                 │
│   Query: "How should I approach this design?"                   │
│   Keywords: [approach, design, methodology]                     │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                   32-DIMENSIONAL EMBEDDING                      │
│                                                                 │
│   query_vec = embed(keywords)                                   │
│   [0.23, -0.15, 0.87, ..., 0.42]  (32 dims)                    │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    RELEVANCE SCORES                             │
│                                                                 │
│   scores = mind_params @ query_vec.T                            │
│                                                                 │
│   Mind 1 (Architect):     0.89                                  │
│   Mind 2 (Engineer):      0.72                                  │
│   Mind 3 (Philosopher):   0.45                                  │
│   ...                                                           │
│   Mind 68 (Artist):       0.31                                  │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    SOFTMAX ACTIVATION                           │
│                                                                 │
│   activations = softmax(scores / temperature)                   │
│                                                                 │
│   Mind 1 (Architect):     0.42                                  │
│   Mind 2 (Engineer):      0.28                                  │
│   Mind 3 (Philosopher):   0.12                                  │
│   ...                                                           │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### Step 2: INTERACTION APPLIED

```
┌─────────────────────────────────────────────────────────────────┐
│                   INTERACTION MATRIX                            │
│                        (68 x 68)                                │
│                                                                 │
│              Arch   Eng   Phil   Art   ...                      │
│   Architect  1.00   0.85  0.60  0.40   ...                      │
│   Engineer   0.85   1.00  0.30  0.55   ...                      │
│   Philosopher 0.60  0.30  1.00  0.70   ...                      │
│   Artist     0.40   0.55  0.70  1.00   ...                      │
│   ...                                                           │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                  EFFECTIVE WEIGHTS                              │
│                                                                 │
│   Architect + Engineer synergy: +0.15 boost                     │
│   Philosopher + Engineer conflict: -0.10 reduction              │
│                                                                 │
│   effective_weights = activations + interaction_adjustments     │
│                                                                 │
│   Mind 1 (Architect):     0.52  (+0.10)                        │
│   Mind 2 (Engineer):      0.33  (+0.05)                        │
│   Mind 3 (Philosopher):   0.08  (-0.04)                        │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    TOP-K SELECTION                              │
│                                                                 │
│   k = 2 (fits in 32K context)                                   │
│                                                                 │
│   Selected: [Architect (0.52), Engineer (0.33)]                 │
│   Rejected: Philosopher (interaction penalty)                   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### Step 3: KV CACHES LOADED

```
┌─────────────────────────────────────────────────────────────────┐
│                    KV CACHE LOOKUP                              │
│                                                                 │
│   Architect: HOT  (in 60GB RAM)  → 0ms load                    │
│   Engineer:  COLD (on NVMe SSD)  → 500ms load                  │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                  CACHE ASSEMBLY                                 │
│                                                                 │
│   ┌──────────────┬──────────────┬──────────────┐               │
│   │  Router KV   │ Architect KV │ Engineer KV  │               │
│   │   (2K tok)   │  (15K tok)   │  (15K tok)   │               │
│   └──────────────┴──────────────┴──────────────┘               │
│                                                                 │
│   Total context budget: 32K tokens                              │
│   Used: 32K (leaving 0K for conversation)                       │
│   Actual: Use 2-3 minds max per query                          │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### Step 4: GENERATION

```
┌─────────────────────────────────────────────────────────────────┐
│                    LLAMA GENERATION                             │
│                                                                 │
│   Working Context:                                              │
│   ┌────────────────────────────────────────────────────────┐   │
│   │ [Router KV][Architect KV][Engineer KV][User Message]   │   │
│   └────────────────────────────────────────────────────────┘   │
│                                                                 │
│   Attention naturally routes to relevant mind knowledge         │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                   SIGNAL MEASUREMENT                            │
│                                                                 │
│   During generation, measure:                                   │
│   - Dopamine proxy (DA): engagement/quality signal              │
│   - Attention distribution: which mind contributed most         │
│   - Generation perplexity: confidence measure                   │
│                                                                 │
│   DA = f(attention_entropy, user_engagement, quality_heuristics)│
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### Step 5: LEARNING

```
┌─────────────────────────────────────────────────────────────────┐
│                    DA THRESHOLD CHECK                           │
│                                                                 │
│   if DA > 0.7:                                                  │
│       # High quality response                                   │
│       → Strengthen Architect-design connection                  │
│       → Strengthen Architect-Engineer interaction               │
│                                                                 │
│   elif DA < 0.3:                                                │
│       # Poor quality response                                   │
│       → Weaken activated connections                            │
│       → Log for analysis                                        │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    MATRIX UPDATE                                │
│                                                                 │
│   # Update mind parameter vectors                               │
│   mind_params[architect] += learning_rate * gradient            │
│                                                                 │
│   # Update interaction matrix                                   │
│   interaction[architect, engineer] += synergy_bonus             │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## Use Cases

### 1. Ask Anything, Get Assembled Perspectives

The default mode: user asks a question, router automatically selects and assembles the most relevant minds.

```
User: "What's the best way to structure a large codebase?"

Router Analysis:
  - Detected topics: [architecture, code, organization, scale]
  - Top activations: Architect (0.45), Engineer (0.38), Pragmatist (0.12)
  - Selected minds: Architect + Engineer

Response: [Generated with Architect and Engineer perspectives blended]
```

### 2. Force Specific Minds

User explicitly requests certain minds, while router explains what it would have chosen.

```
User: "@philosopher @artist What's the best way to structure a large codebase?"

Router Override:
  - User requested: Philosopher, Artist
  - Router would have chosen: Architect (0.45), Engineer (0.38)
  - Loading user selection...

[Loads Philosopher and Artist KV caches]

Response: [Generated with Philosopher and Artist perspectives]
```

### 3. Learn from Feedback

The system learns from both implicit (DA signals) and explicit (user ratings) feedback.

```
User: "That was a great response!" [5-star rating]

Learning Update:
  - Explicit positive feedback detected
  - Active minds: Architect, Engineer
  - Query embedding: [design, architecture, structure]

  Updates applied:
  - mind_params[architect, :] += 0.5 * gradient
  - mind_params[engineer, :] += 0.5 * gradient
  - interaction[architect, engineer] += 0.3
```

### 4. Inspect the Matrix

User can view and understand the current state of mind interactions.

```
User: "/inspect-matrix architect"

Architect Mind:
  Parameter Vector (32-dim): [0.89, 0.23, -0.45, ...]

  Top Synergies:
    + Engineer:    0.85 (strong collaboration)
    + Pragmatist:  0.72 (practical alignment)
    + Analyst:     0.68 (data-driven overlap)

  Top Conflicts:
    - Dreamer:     0.25 (vision vs. structure)
    - Rebel:       0.30 (convention vs. disruption)
```

### 5. Add New Minds

Expand the system with new perspectives.

```
User: "/add-mind DevOps"

Mind Creation Process:
  1. Estimate initial vector from description
     - Related to: Engineer (0.80), Pragmatist (0.65), Architect (0.60)
     - Initial 32-dim vector interpolated from similar minds

  2. Initialize interaction weights
     - High with: Engineer, Architect, Pragmatist
     - Low with: Philosopher, Artist

  3. Build KV cache
     - Load IDENTITY.md for DevOps personality
     - Run priming conversation (5-10 exchanges)
     - Save KV cache snapshot

  4. Add to hot/cold tier
     - Initial placement: Cold (disk)
     - Promote to hot after 10+ activations

Mind "DevOps" created. ID: 69
```

---

## Hardware Utilization

The system is optimized for Apple Silicon with unified memory architecture.

```
128 GB Unified Memory
├── Model weights (40 GB) - Llama 3.3 70B at 4-bit quantization
├── Router cache (0.6 GB) - Always resident, instant routing decisions
├── Working context (10 GB) - 32K tokens active generation window
├── Hot minds (60 GB) - 25 minds @ 15K tokens each (~2.4 GB per mind)
└── OS/overhead (17 GB) - System processes and safety margin

1 TB NVMe SSD
└── Cold minds (106 GB) - 44 minds stored on fast storage
    └── Load time: ~500ms per mind (NVMe sequential read)
```

### Memory Budget Breakdown

| Component | Size | Notes |
|-----------|------|-------|
| Llama 3.3 70B (4-bit) | 40 GB | MLX optimized weights |
| Router KV cache | 0.6 GB | ~2K tokens, always hot |
| Per-mind KV cache | 2.4 GB | ~15K tokens each |
| Hot minds (25) | 60 GB | Instant activation |
| Cold minds (44) | 106 GB | 500ms disk load |
| Working context | 10 GB | Active generation |
| **Total System** | **128 GB** | Fits in unified memory |

---

## Design Decisions

### Initial KV Cache Population

Each mind requires a baseline KV cache that encodes its personality and expertise. The priming conversation approach creates this foundation.

**Process:**

1. **Load Identity Files**
   ```
   system_prompt = load("minds/architect/IDENTITY.md")
   system_prompt += load("minds/architect/ACTIVATION.md")
   ```

2. **Run Priming Conversation**
   ```python
   priming_exchanges = [
       ("What defines your perspective?", "I approach problems through..."),
       ("How do you make decisions?", "My framework involves..."),
       ("What do you value most?", "I prioritize..."),
       ("Describe your methodology", "I systematically..."),
       ("What are your core principles?", "I believe in...")
   ]

   for user_msg, expected_theme in priming_exchanges:
       response = generate(system_prompt + user_msg)
       # Response encodes personality into attention patterns
   ```

3. **Save KV Cache Snapshot**
   ```python
   kv_cache = model.get_kv_cache()
   save_cache(f"minds/architect/baseline.kv", kv_cache)
   ```

4. **Identity Compression**
   - Text identity files (IDENTITY.md, ACTIVATION.md) are compressed into attention patterns
   - ~5KB of markdown becomes ~2.4GB of rich attention weights
   - Information encoded in how the model would attend, not just what it knows

### Training Trigger

The dopamine (DA) signal serves as the primary learning signal, supplemented by explicit user feedback.

```python
def update_on_response(da_signal, user_rating=None):
    """Update mind parameters based on response quality signals."""

    # Automatic DA-based updates (always running)
    if da_signal > 0.7:
        # High quality: strengthen activated pathways
        auto_update(positive=True, weight=0.1)
        log("DA high: strengthening active minds")

    elif da_signal < 0.3:
        # Low quality: weaken activated pathways
        auto_update(positive=False, weight=0.1)
        log("DA low: weakening active minds")

    # Explicit user feedback (stronger signal)
    if user_rating is not None:
        # User ratings carry 5x the weight of DA signals
        direction = user_rating > 3  # 1-5 scale, 3 is neutral
        update(positive=direction, weight=0.5)
        log(f"Explicit rating {user_rating}: {'strengthening' if direction else 'weakening'}")
```

**Signal Sources:**

| Signal | Weight | Description |
|--------|--------|-------------|
| DA > 0.7 | 0.1 | High engagement/quality detected |
| DA < 0.3 | 0.1 | Low engagement/quality detected |
| User 5-star | 0.5 | Explicit positive feedback |
| User 1-star | 0.5 | Explicit negative feedback |
| Conversation length | 0.05 | Longer = more engaging |
| Follow-up questions | 0.1 | User wants to continue |

### Merge Strategy

Multiple mind KV caches are concatenated with positional offsets, allowing attention to naturally select relevant information.

```python
def merge_kv_caches(router_kv, mind_kvs, conversation_kv):
    """Merge multiple KV caches into unified working context."""

    # Calculate positional offsets
    position = 0
    merged = []

    # Router always first (routing context)
    merged.append(offset_positions(router_kv, position))
    position += router_kv.seq_len  # ~2K tokens

    # Add selected minds in activation order
    for mind_kv in mind_kvs:
        merged.append(offset_positions(mind_kv, position))
        position += mind_kv.seq_len  # ~15K tokens each

    # Conversation at the end
    merged.append(offset_positions(conversation_kv, position))

    return concatenate(merged)

# Example assembly:
# [Router KV: 0-2K] + [Mind A KV: 2K-17K] + [Mind B KV: 17K-32K] + [Conv: 32K+]
```

**Working Context Structure:**

```
┌──────────────────────────────────────────────────────────────────┐
│ Position: 0        2K        17K       32K       32K+            │
│           ┌────────┬─────────┬─────────┬─────────────────────┐  │
│           │ Router │ Mind A  │ Mind B  │ Conversation        │  │
│           │  KV    │   KV    │   KV    │                     │  │
│           └────────┴─────────┴─────────┴─────────────────────┘  │
│                                                                  │
│ Attention naturally selects relevant information:                │
│ - Technical questions → attend more to Engineer KV               │
│ - Creative questions → attend more to Artist KV                  │
│ - Recent context → attend to Conversation                        │
└──────────────────────────────────────────────────────────────────┘
```

**Practical Limits:**
- 32K working context fits 2-3 minds comfortably
- With router overhead (2K) and conversation (variable), typically use 2 minds
- For complex queries requiring 3+ perspectives, rotate minds across turns

### Router Override

Users maintain full control over mind selection, while the router provides transparency.

```python
def handle_query(query, forced_minds=None):
    """Process query with optional mind override."""

    # Always run router analysis
    router_scores = router.analyze(query)
    router_selection = router.select_top_k(router_scores, k=2)

    if forced_minds:
        # User override mode
        print(f"User selected: {forced_minds}")
        print(f"Router would have chosen: {router_selection}")
        print(f"Router reasoning:")
        for mind, score in router_scores.top(5):
            print(f"  {mind}: {score:.2f}")

        # Load user's selection
        active_minds = forced_minds
    else:
        # Normal routing
        active_minds = router_selection

    # Continue with selected minds
    return generate_with_minds(query, active_minds)
```

**User Learning:**
- Over time, users learn when router recommendations are good
- Router explanations build trust and understanding
- Users can compare their intuition vs. router's analysis
- Hybrid mode: "Use router but also include @philosopher"

---

## Gaps / Future Work

| Gap | Description | Priority | Estimated Effort |
|-----|-------------|----------|------------------|
| Query embedder | Currently keyword-based; could use Llama's own embeddings for semantic matching | Medium | 2-3 days |
| Training loop | Full backprop from DA signals through router to update parameter matrix | High | 1-2 weeks |
| Mind KV builder | Automated script to create new mind's KV cache from identity files | High | 3-5 days |
| Merge strategies | Advanced blending techniques: weighted attention, interleaved merging | Medium | 1-2 weeks |
| UI for matrix | Visual editor for 68x68 interaction matrix, mind parameter vectors | Low | 2-3 weeks |
| Persistence | Save/load learned matrix weights across application sessions | High | 2-3 days |
| Mind clustering | Automatic grouping of similar minds for efficient routing | Low | 1 week |
| Adaptive k | Dynamically choose number of minds based on query complexity | Medium | 1 week |
| Mind pruning | Remove or merge underperforming minds based on usage patterns | Low | 1 week |
| Cross-session learning | Learn from patterns across all users (privacy-preserving) | Low | 2-3 weeks |

### Priority Breakdown

**Immediate (High Priority):**
1. Training loop - Core learning capability
2. Mind KV builder - Required for adding new minds
3. Persistence - Essential for maintaining learned improvements

**Near-term (Medium Priority):**
4. Query embedder - Better routing accuracy
5. Merge strategies - Improved multi-mind responses
6. Adaptive k - Smarter resource usage

**Future (Low Priority):**
7. UI for matrix - Helpful but not blocking
8. Mind clustering - Optimization
9. Mind pruning - Maintenance feature
10. Cross-session learning - Advanced capability

---

## Related Documents

| Document | Location | Description |
|----------|----------|-------------|
| Mind Matrix Architecture | `docs/MIND_MATRIX_ARCHITECTURE.md` | Detailed parameter specifications, mathematical foundations |
| KV Cache Module | `src-tauri/src/kv_cache/` | Rust implementation of tiered cache management |
| Mind Definitions | `minds/index.json` | Registry of all 68+ minds with metadata |
| Router Implementation | `src/lib/mind-matrix/router.js` | Scoring and selection algorithms |
| Interaction Matrix | `src/lib/mind-matrix/interaction.js` | Mind-to-mind weight definitions |
| Closed-Loop Design | `docs/CLOSED_LOOP_SOCRATIC_DESIGN.md` | DA signal integration and learning loops |
| The Socratic Method | `docs/THE_SOCRATIC_METHOD.md` | Philosophical foundation for mind interactions |

---

## Appendix: Quick Reference

### Loading a Mind

```javascript
// Hot mind (in RAM)
const architect = await kvCache.load('architect'); // ~0ms

// Cold mind (on disk)
const philosopher = await kvCache.load('philosopher'); // ~500ms
```

### Querying the Router

```javascript
const scores = await router.analyze("How should I design this system?");
// Returns: { architect: 0.45, engineer: 0.38, pragmatist: 0.12, ... }

const selected = router.selectTopK(scores, 2);
// Returns: ['architect', 'engineer']
```

### Updating the Matrix

```javascript
// After positive feedback
await matrix.update({
  minds: ['architect', 'engineer'],
  query_embedding: queryVec,
  direction: 'positive',
  weight: 0.5
});
```

### Checking Mind Status

```javascript
const status = await kvCache.status();
// Returns:
// {
//   hot: ['architect', 'engineer', 'pragmatist', ...], // 25 minds
//   cold: ['philosopher', 'dreamer', 'rebel', ...],    // 44 minds
//   memory_used: '60.2 GB',
//   disk_used: '106.1 GB'
// }
```

---

*Document generated for the Distributed Mind System. See MIND_MATRIX_ARCHITECTURE.md for detailed specifications.*
