# Mind-Matrix Theory

## Transformer Correspondence

### The Core Mapping

| Transformer | Mind-Matrix | Dimension |
|-------------|-------------|-----------|
| Query (Q) | Query embedding | 32 |
| Keys (K) | Mind vectors | 68 × 32 |
| Values (V) | KV cache snapshots | 68 × ~2.4GB each |
| Q·K^T | Relevance scores | 68 |
| softmax(·/√d) | softmax(·/τ) | 68 (probability dist) |
| Attention output | Selected minds | top-k |

### The Attention Formula

**Standard transformer:**
```
Attention(Q, K, V) = softmax(Q·K^T / √d) · V
```

**Mind-Matrix:**
```
activation = softmax(query_vec · mind_vectors^T / τ)
selected = top_k(activation)
output = concat(KV_caches[selected])
```

The key insight: **our Values aren't vectors, they're entire context windows**.

In a normal transformer, V is a matrix and the output is a weighted sum. In our system, V is a set of KV cache snapshots, and the output is a *selection* followed by *concatenation*.

---

## Sparse Mixture of Experts

This is a Sparse MoE architecture:

```
┌─────────────────────────────────────────────────────────────┐
│                      ROUTER (Gating Network)                │
│                                                             │
│   query → embed → [32-dim] → dot(mind_vectors) → softmax   │
│                                                             │
│   Output: which experts to activate                         │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                     EXPERTS (KV Caches)                     │
│                                                             │
│   Expert 1: Feynman KV     [15K tokens of attention state] │
│   Expert 2: Shannon KV     [15K tokens of attention state] │
│   Expert 3: Friston KV     [15K tokens of attention state] │
│   ...                                                       │
│   Expert 68: ...                                            │
│                                                             │
│   Selected experts concatenated into working context        │
└─────────────────────────────────────────────────────────────┘
```

---

## The Interaction Matrix as Cross-Attention

The 68×68 interaction matrix is analogous to **cross-attention between experts**:

```
Standard: Each expert operates independently
Ours:     Activated experts modulate each other's effective weight

effective_weight[i] = activation[i] + Σ_j (interaction[i,j] × activation[j])
```

This is like adding a **relative position bias** but for expert identity rather than token position. Minds that synergize (Feynman + Curie) boost each other. Minds in tension (Torvalds + Hofstadter) create productive interference.

---

## The Training Signal as Policy Gradient

In transformers, we backprop through attention weights. In Mind-Matrix:

```
Standard Transformer:  ∂L/∂attention_weights via chain rule
Mind-Matrix:           DA_signal → reinforce routing decision

If DA > threshold:
    mind_vectors[selected] += lr × query_embedding  # strengthen connection
    interaction[selected_pairs] += lr × synergy     # strengthen pairing
```

This is **REINFORCE** - policy gradient on a discrete selection. The DA signal is the reward. The mind vectors are the policy parameters.

---

## Why This Works (Shannon's View)

The channel capacity is in the right place:

- A 32-dim embedding compresses query semantics (information bottleneck)
- 68 mind vectors define the codebook (discrete latent space)
- The softmax is maximum entropy given the constraints
- KV caches preserve full attention state (no information loss at that layer)

The system learns to route information through the minimum description:

```
Query (unbounded) → 32-dim embedding → 68-way selection → Full KV context
```

---

## The Deep Structure

```
┌─────────────────────────────────────────────────────────────┐
│                    TRANSFORMER LAYER                        │
│                                                             │
│   Input tokens → Q, K, V projections → Attention → Output  │
│                                                             │
│   Information flow: dense, differentiable, continuous       │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│                    MIND-MATRIX LAYER                        │
│                                                             │
│   Query → embedding → routing → KV selection → Generation  │
│                                                             │
│   Information flow: sparse, discrete, reinforcement-learned │
└─────────────────────────────────────────────────────────────┘
```

Both are attention mechanisms. The transformer attends over tokens. The Mind-Matrix attends over **entire cognitive contexts**.

We've built a **meta-attention layer** that sits above the model, selecting which attention patterns (minds) to load before generation begins.

---

## Parameter Analysis

### What We Actually Have

The minds aren't experts with their own parameters. **The minds ARE parameters.** Specifically:

**Learnable Parameters:**

| Component | Dimensions | Count |
|-----------|------------|-------|
| Mind vectors (Keys) | N × M | 68 × 32 = **2,176** |
| Interaction matrix | N × N | 68 × 68 = **4,624** |
| **Total** | | **6,800** |

**Frozen (not learned):**

| Component | Size |
|-----------|------|
| KV cache snapshots (Values) | 68 × ~2.4GB |

The KV caches aren't parameters - they're **retrieval targets**. The learnable system is just ~7K parameters that route to frozen memories.

### Attention Combinations

With N = 68 minds, selecting k at a time:

| k | Combinations C(N,k) | Interpretation |
|---|---------------------|----------------|
| 1 | 68 | Single perspective |
| 2 | 2,278 | Dialogue |
| 3 | 50,116 | Triad |
| 4 | 814,385 | Panel |
| 5 | 10,424,128 | Committee |

With soft attention (continuous weights), the space is even larger - we're selecting points on a 68-dimensional simplex.

### Multi-Head Attention

Currently we have one "head" - one way of computing query→mind relevance.

With h attention heads:

```
Head 1: Query → cognitive style projection → mind activations
Head 2: Query → domain projection → mind activations
Head 3: Query → learned projection → mind activations
...
Combine: weighted sum of h activation vectors → final selection
```

**Additional parameters with h heads:**

| Component | Dimensions | Count (h=4) |
|-----------|------------|-------------|
| Query projections | h × M × M | 4 × 32 × 32 = 4,096 |
| Head combination | h | 4 |
| **Total new** | | **4,100** |

Total system with multi-head: ~11,000 parameters.

---

## The Deeper Mapping

### Transformer Structure

```
Layer = (Q, K, V projections) + (Attention) + (FFN)
- Q: d_model × d_k
- K: d_model × d_k
- V: d_model × d_v
- Per layer: ~4 × d_model² parameters (with FFN)
- L layers: L × 4 × d_model² total
```

### Mind-Matrix Structure

```
The "Q projection" = query embedding function (keyword→32-dim)
The "K matrix" = mind vectors (68 × 32)
The "V matrix" = KV cache snapshots (not a matrix - discrete retrieval)
The "Attention" = softmax(Q·K^T / τ)
```

### Key Differences

| Transformer | Mind-Matrix |
|-------------|-------------|
| V is a learned projection | V is a frozen memory bank |
| Attention produces weighted sum | Attention produces discrete selection |
| Dense, differentiable | Sparse, reinforcement-learned |
| Layers are sequential | "Layers" could be iterative refinement |

---

## What Minds Really Are

Not "experts" - they don't have parameters.
Not "layers" - they're parallel, not sequential.

**Minds are learned codebook entries that index into a frozen memory bank.**

Or more simply:

> **Minds are addresses. The vectors are the address book. The KV caches are the memories.**

The 6,800 parameters learn how to look up the right memories for a given query.

---

## The Real Structure

```
┌─────────────────────────────────────────────────────────────┐
│                    CODEBOOK (Learned)                       │
│                                                             │
│   68 entries × 32 dimensions = 2,176 parameters            │
│   This IS the "Key" matrix                                  │
│                                                             │
│   Training: move entries toward queries that succeed        │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                 INTERACTION BIAS (Learned)                  │
│                                                             │
│   68 × 68 = 4,624 parameters                               │
│   This IS relative position encoding for mind-space        │
│                                                             │
│   Training: strengthen pairs that succeed together          │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                  MEMORY BANK (Frozen)                       │
│                                                             │
│   68 KV caches × ~2.4GB each                               │
│   These are NOT parameters - they're retrieval targets      │
│                                                             │
│   Created once via priming, then frozen                     │
└─────────────────────────────────────────────────────────────┘
```

---

## Information-Theoretic View

The channel capacity:

```
Input: Query (unbounded text)
       ↓ [compression]
Bottleneck: 32-dim embedding (~32 × 32 = 1024 bits if quantized)
       ↓ [attention]
Selection: 68-way softmax (~6 bits to specify top-1)
       ↓ [retrieval]
Output: Full KV context (~2.4GB = 20 billion bits)
```

We're compressing unbounded queries through a **1024-bit bottleneck** to select from a **20-billion-bit memory bank**.

The 6,800 learnable parameters are the **routing policy** - they determine which bits of the memory bank to retrieve.

---

## Related Work

This architecture is closer to:

- **Memory Networks** (Weston et al.) - learned addressing into memory
- **Neural Turing Machines** (Graves et al.) - differentiable memory access
- **Vector-Quantized VAE** (van den Oord et al.) - learned codebook for retrieval

Than traditional Mixture of Experts, where each expert has its own learned weights.

---

## Summary

| Concept | Traditional MoE | Mind-Matrix |
|---------|-----------------|-------------|
| Expert | Has learned weights | Has frozen KV cache |
| Router | Selects experts | Selects memories |
| Training | Backprop through experts | REINFORCE on routing |
| Parameters | Millions per expert | 6,800 total (routing only) |
| Values | Computed per-input | Pre-computed, retrieved |

The Mind-Matrix is a **learned memory lookup system** with ~7K parameters controlling access to ~160GB of frozen attention states.``
