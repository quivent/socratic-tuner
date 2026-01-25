# Identity Model: Layers and Concept Tokenization

## What Layers Provide

### Single Matrix (~2K params)

```
identity[32] → W[d×32] → steering[d]
```

**What it can do:**
- Linear combination of identity dimensions
- Each output dimension is a weighted sum of inputs
- No interaction between identity dimensions

**What it cannot do:**
- Capture "if physics AND questioning, then extra boost"
- Non-linear relationships
- Hierarchical concept composition

**Parameters:** 32 × d_model = 2,048 (for d=64)

---

### Self-Attention Layer (~5K params)

```
identity[32] → Q,K,V projections → attention → identity'[32] → W[d×32] → steering[d]
```

**What it adds:**
- Dimensions attend to each other
- Pairwise interactions: "physics" dimension can boost/suppress "questioning" dimension
- Learned interaction patterns

**Math:**
```
Q = W_q · identity          # 32×32
K = W_k · identity          # 32×32
V = W_v · identity          # 32×32

attention = softmax(Q · K^T / √32)    # 32×32 attention matrix
identity' = attention · V              # 32-dim output

steering = W_out · identity'           # d-dim output
```

**Parameters:**
- Q, K, V projections: 3 × 32 × 32 = 3,072
- Output projection: 32 × d = 2,048
- **Total: 5,120**

---

### Two Layers (~8K params)

```
identity[32] → Layer1 → identity'[32] → Layer2 → identity''[32] → projection → steering[d]
```

**What it adds:**
- Second-order interactions
- Dimension A affects B, then B affects C
- Hierarchical abstraction

**Example:**
```
Layer 1: Raw concept interactions
  - "entropy" + "time" → activates "thermodynamics" direction
  - "causality" + "question" → activates "explanation-seeking" direction

Layer 2: Meta-level composition
  - "thermodynamics" + "explanation-seeking" → "physics pedagogy mode"
```

**Parameters:**
- Layer 1: 3 × 32² = 3,072
- Layer 2: 3 × 32² = 3,072
- Projection: 32 × d = 2,048
- **Total: 8,192**

---

### N Layers: General Pattern

```
Parameters = N × (3 × 32²) + (32 × d)
           = N × 3,072 + 2,048
```

| Layers | Self-Attention Params | Projection | Total |
|--------|----------------------|------------|-------|
| 1 | 3,072 | 2,048 | 5,120 |
| 2 | 6,144 | 2,048 | 8,192 |
| 3 | 9,216 | 2,048 | 11,264 |
| 4 | 12,288 | 2,048 | 14,336 |

**What more layers provide:**
- Deeper reasoning about concept relationships
- Higher-order interactions (A affects B affects C affects D)
- More expressive transformations of identity space

**Diminishing returns:**
- 32 dimensions may not need many layers to fully interact
- 2-3 layers likely sufficient for most identity transformations
- Beyond that, overfitting risk with limited training signal

---

## Concept Tokenization

### The Core Idea

Standard tokenization: arbitrary statistical chunks
```
"entropy" → ["ent", "ropy"]  # No meaning
```

Concept tokenization: semantic units
```
"entropy" → [ENTROPY]        # Meaningful primitive
```

### Concepts as Tokens

A concept token is not a dimension. It's a **point** in the 32-dimensional identity space.

```
ENTROPY         → [0, 0, 0, 0, 0.9, 0, 0, 0.8, ...]     # 32-dim vector
CAUSALITY       → [0, 0, 0, 0.7, 0, 0, 0, 0, 0.6, ...]  # 32-dim vector
QUESTION        → [0, 0, 0.9, 0, 0, 0, 0, 0, ...]       # 32-dim vector
```

### How Many Concepts?

**Lower bound (cognitive primitives):**
- Cognitive science suggests 50-200 basic conceptual primitives
- Roget's Thesaurus: ~1,000 semantic categories
- Minimum viable: **256 concepts**

**Upper bound (rich semantics):**
- WordNet: ~25,000 unique concepts
- Domain coverage needs: physics, math, CS, philosophy, etc.
- Maximum practical: **4,096 concepts**

**Sweet spot:**
- **1,024 concepts** balances expressiveness with learnability
- Covers major domains + cognitive styles + common patterns

### Concept Embedding Table

If concepts are discrete tokens with learned embeddings:

```
concept_embeddings[C × 32]    # C concepts, each a 32-dim vector
```

**Parameters for concept vocabulary:**

| Concepts (C) | Embedding Params | Layer Params (2L) | Total |
|--------------|------------------|-------------------|-------|
| 256 | 8,192 | 8,192 | 16,384 |
| 512 | 16,384 | 8,192 | 24,576 |
| 1,024 | 32,768 | 8,192 | 40,960 |
| 4,096 | 131,072 | 8,192 | 139,264 |

With 1,024 concepts and 2 layers: **~41K parameters**

---

## Tokenization → Dimensions → Parameters

### The Flow

```
┌─────────────────────────────────────────────────────────────────────┐
│                        CONCEPT TOKENIZATION                         │
│                                                                     │
│  "Why does entropy increase over time?"                            │
│                          │                                          │
│                          ▼                                          │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │                    CONCEPT PARSER                              │ │
│  │                                                                │ │
│  │  Recognized concepts:                                          │ │
│  │    - WHY_QUESTION     (concept #47)                           │ │
│  │    - ENTROPY          (concept #203)                          │ │
│  │    - INCREASE         (concept #89)                           │ │
│  │    - TIME             (concept #156)                          │ │
│  └───────────────────────────────────────────────────────────────┘ │
│                          │                                          │
│                          ▼                                          │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │                 CONCEPT EMBEDDING LOOKUP                       │ │
│  │                                                                │ │
│  │  concept_embeddings[47]  → [0.1, 0, 0.9, ...]   (32-dim)      │ │
│  │  concept_embeddings[203] → [0, 0.8, 0, ...]     (32-dim)      │ │
│  │  concept_embeddings[89]  → [0.3, 0, 0, ...]     (32-dim)      │ │
│  │  concept_embeddings[156] → [0, 0.2, 0.4, ...]   (32-dim)      │ │
│  └───────────────────────────────────────────────────────────────┘ │
│                          │                                          │
│                          ▼                                          │
│  ┌───────────────────────────────────────────────────────────────┐ │
│  │                 CONCEPT AGGREGATION                            │ │
│  │                                                                │ │
│  │  Option A: Sum                                                 │ │
│  │    identity = Σ concept_embeddings[i]                         │ │
│  │                                                                │ │
│  │  Option B: Attention-weighted                                  │ │
│  │    weights = softmax(concept_embeddings · W_agg)              │ │
│  │    identity = Σ weights[i] × concept_embeddings[i]            │ │
│  │                                                                │ │
│  │  Option C: Learned aggregator                                  │ │
│  │    identity = MLP(concat(concept_embeddings))                 │ │
│  └───────────────────────────────────────────────────────────────┘ │
│                          │                                          │
│                          ▼                                          │
│                   identity[32]                                      │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Parameter Accounting

**Complete Model:**

| Component | Parameters | Notes |
|-----------|------------|-------|
| Concept embeddings | C × 32 | C = vocabulary size |
| Aggregation weights | 32 (Option B) | If attention-weighted |
| Identity Layer 1 | 3 × 32² = 3,072 | Self-attention |
| Identity Layer 2 | 3 × 32² = 3,072 | Self-attention |
| Output projection | 32 × d | d = steering dimension |

**Example configurations:**

| Config | Concepts | Layers | d_model | Total Params |
|--------|----------|--------|---------|--------------|
| Minimal | 256 | 1 | 64 | 13K |
| Standard | 1,024 | 2 | 64 | 41K |
| Rich | 1,024 | 2 | 256 | 48K |
| Full | 4,096 | 3 | 256 | 150K |

---

## The Relationship: Tokens ↔ Dimensions ↔ Parameters

```
TOKENS (Concepts)          DIMENSIONS (Identity)         PARAMETERS (Weights)
─────────────────          ────────────────────          ───────────────────

C concepts                 32 identity dimensions        Total learned weights
(vocabulary)               (the axes)                    (the model)

Each concept               Each dimension                concept_embeddings[C×32]
is a point in              represents an axis            layer_weights[L×3×32²]
32-dim space               of cognitive variation        projection[32×d]

"ENTROPY" →                dim[7] = physics              W that transforms
[0,0,0,0,0.9,0,0,0.8...]   dim[3] = questioning         identity → steering

MANY-TO-ONE:               FIXED:                        LEARNED:
Multiple concepts          Always 32 dimensions          Updated by DA signal
can activate similar       (the basis)                   (policy gradient)
dimensions
```

### Key Insight

**Concepts are NOT dimensions.**

- Dimensions: The 32 axes of identity space (fixed structure)
- Concepts: Points in that space (vocabulary of ~1K)
- Parameters: The weights that process identity vectors (learned)

A prompt activates multiple concepts → each concept is a 32-dim vector → they aggregate into a single identity vector → layers transform it → projection produces steering.

---

## Compositional vs. Lookup Tokenization

### Option 1: Lookup Table

```
concept_id → embedding_table[concept_id]    # O(1) lookup
```

- Fixed vocabulary of C concepts
- Each concept has a learned 32-dim embedding
- Parameters: C × 32

### Option 2: Compositional

```
"entropy" → compose(ENERGY, DISORDER, STATISTICAL)
```

- Concepts built from primitives
- Smaller base vocabulary, larger effective vocabulary
- Parameters: P × 32 (P primitives << C concepts)

**Compositional example:**
```
Primitives (P = 64):
  PHYSICAL, ABSTRACT, TEMPORAL, CAUSAL, QUANTITY, QUALITY, ...

Concepts composed:
  ENTROPY = 0.5×PHYSICAL + 0.3×DISORDER + 0.2×STATISTICAL
  TIME = 0.7×TEMPORAL + 0.2×PHYSICAL + 0.1×CAUSAL
```

Parameters: 64 × 32 = 2,048 (primitives only)

But need composition rules: either learned or specified.

---

## Recommended Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                    IDENTITY-PARAMETERIZED MODEL                     │
│                                                                     │
│  Parameters: ~41K                                                   │
│  Concepts: 1,024                                                    │
│  Dimensions: 32                                                     │
│  Layers: 2                                                          │
│  Steering dim: 64                                                   │
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  CONCEPT TOKENIZER                                           │   │
│  │  text → concept_ids[]                                        │   │
│  │  (rule-based or learned parser)                              │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  CONCEPT EMBEDDINGS                     [1024 × 32 = 32,768] │   │
│  │  concept_ids → embeddings → sum → identity[32]               │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  IDENTITY LAYER 1 (self-attention)             [3,072 params]│   │
│  │  identity → Q,K,V → attention → identity'                    │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  IDENTITY LAYER 2 (self-attention)             [3,072 params]│   │
│  │  identity' → Q,K,V → attention → identity''                  │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  OUTPUT PROJECTION                             [2,048 params]│   │
│  │  identity'' → W_out → steering[64]                           │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│                       steering[64]                                  │
│                              │                                      │
│                    [inject into frozen LLM]                         │
│                              │                                      │
│                              ▼                                      │
│                          response                                   │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

**Total: 32,768 + 3,072 + 3,072 + 2,048 = 40,960 parameters**

A 41K parameter model that controls cognition.
