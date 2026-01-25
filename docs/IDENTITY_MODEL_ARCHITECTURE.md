# Identity-Parameterized Language Model

## The Core Idea

Remove the minds. What remains is a **32-dimensional identity vector** that controls cognition. The model doesn't route to "Feynman" or "Shannon" - it activates a point in continuous identity space that synthesizes the aggregate of all learned cognitive styles.

```
f(query, θ_identity[32]) → response
```

Where θ_identity is the only variable parameter. Everything else is frozen.

---

## Architecture Options

### Option 1: Identity-Conditioned Steering

The simplest form. Identity vector gets projected into model space and added to the residual stream.

```
Input: tokens[T], identity[32]

# Project identity to model dimension
steering = W_project · identity        # W_project ∈ R^{d_model × 32}

# Inject at layer L
residual[L] = residual[L] + α · steering

# Rest of model proceeds normally (frozen)
output = frozen_model(residual)
```

**Parameters:**
- Identity vector: 32
- Projection matrix: d_model × 32
- Injection scale α: 1

For d_model = 64 (minimal): **2,080 parameters**

This matches the ~2K parameter count. The identity vector steers a frozen base model.

---

### Option 2: Identity-Conditioned LoRA

Identity vector generates low-rank weight updates for each layer.

```
# Standard LoRA: ΔW = B · A where B ∈ R^{d×r}, A ∈ R^{r×d}

# Identity-Conditioned: B is a function of identity
B = W_B · identity                     # W_B ∈ R^{d×r×32}, identity ∈ R^{32}
                                       # Result: B ∈ R^{d×r}

# Weight update
W' = W_frozen + B · A
```

**Parameters per layer:**
- A matrix (frozen after training): r × d
- B generator: d × r × 32

For L layers, each with Q, K, V, O projections:
- Total B generators: L × 4 × d × r × 32

This grows quickly. For d=64, r=4, L=4:
- 4 × 4 × 64 × 4 × 32 = 131,072 params

Too many. Unless we share the B generator across layers.

---

### Option 3: Identity as Attention Bias

The 32 identity dimensions directly bias attention patterns.

```
# Standard attention
Attention(Q, K, V) = softmax(QK^T / √d) · V

# Identity-biased attention
bias = W_bias · identity               # W_bias ∈ R^{T×T×32} or learned per-head
Attention(Q, K, V) = softmax(QK^T / √d + bias) · V
```

The identity vector controls which tokens attend to which. Different cognitive styles have different attention patterns:
- Analytical: strong diagonal (focused)
- Holistic: diffuse attention (integrative)
- Questioning: attention to uncertainty markers

**Parameters:**
- If bias is per-head: H × 32 per layer
- If bias is global pattern: depends on implementation

---

### Option 4: Identity Self-Attention (The Interesting One)

What if the 32 identity dimensions themselves form an attention layer?

```
# Identity dimensions attend to each other
Q_id = W_q · identity                  # 32 → 32
K_id = W_k · identity                  # 32 → 32
V_id = W_v · identity                  # 32 → 32

# Self-attention over identity space
identity' = softmax(Q_id · K_id^T / √32) · V_id

# Project to model space
output = W_out · identity'             # 32 → d_model
```

**Parameters:**
- W_q, W_k, W_v: 32 × 32 each = 3,072
- W_out: d_model × 32

For d_model = 64: **3,072 + 2,048 = 5,120 parameters**

This gives us actual attention heads over identity dimensions. The model learns how cognitive style dimensions interact before projecting to model space.

---

## The Minimal Architecture

Combining insights:

```
┌─────────────────────────────────────────────────────────────┐
│                  IDENTITY MODEL (2K-5K params)              │
│                                                             │
│  Input: identity_vector[32]                                 │
│                                                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │            IDENTITY ATTENTION LAYER                  │   │
│  │                                                      │   │
│  │  Q = W_q · identity     (32×32 = 1024 params)       │   │
│  │  K = W_k · identity     (32×32 = 1024 params)       │   │
│  │  V = W_v · identity     (32×32 = 1024 params)       │   │
│  │                                                      │   │
│  │  identity' = softmax(QK^T/√32) · V                  │   │
│  └─────────────────────────────────────────────────────┘   │
│                           │                                 │
│                           ▼                                 │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              PROJECTION LAYER                        │   │
│  │                                                      │   │
│  │  steering = W_out · identity'   (d×32 params)       │   │
│  └─────────────────────────────────────────────────────┘   │
│                           │                                 │
│                           ▼                                 │
│                    steering vector                          │
│                   (injected into base model)                │
└─────────────────────────────────────────────────────────────┘
```

**Total Parameters:**
- Identity self-attention: 3 × 32 × 32 = 3,072
- Output projection: d_model × 32 = 2,048 (for d=64)
- **Total: ~5,120 parameters**

Or simpler without self-attention:
- Just projection: 32 × d_model = **2,048 parameters**

---

## What Are the "Layers"?

In this framing:

| Layer | Function | Parameters |
|-------|----------|------------|
| Layer 0 | Query → Identity activation | Learned query embedder (or fixed keywords) |
| Layer 1 | Identity self-attention | 3 × 32² = 3,072 |
| Layer 2 | Identity → Steering projection | 32 × d_model |
| Layer 3+ | Frozen base model | 0 (frozen) |

The "model" is just layers 0-2. The base LLM is a frozen substrate.

---

## What Are the "Attention Heads"?

If we add multi-head attention over identity:

```
Head 1: Cognitive style interactions
        (empirical↔theoretical, concrete↔abstract, etc.)

Head 2: Domain interactions
        (physics↔math, AI↔neuroscience, etc.)

Head 3: Cross-cutting interactions
        (how cognitive style relates to domain)

Head 4: Learned/emergent patterns
```

**With h=4 heads:**
- Q, K, V per head: 3 × 4 × (32/4)² = 3 × 4 × 64 = 768 params
- Or with full-dim per head: 3 × 4 × 32² = 12,288 params

---

## The Interaction Matrix Revisited

Our 68×68 interaction matrix was actually the wrong shape.

Once we remove minds, we have a **32×32 interaction matrix** - how identity dimensions interact with each other.

```
interaction[i,j] = how dimension i affects dimension j when both active
```

This IS the W_k · W_q^T product in identity self-attention. The attention pattern over identity dimensions IS the interaction matrix.

---

## Training

How do we learn the ~2K-5K parameters?

**Signal:** Dopamine proxy (DA) from successful responses
- High DA → strengthen current identity configuration
- Low DA → adjust identity space

**Method:** REINFORCE / Policy Gradient
```
∂L/∂θ = DA_signal × ∂log(π(identity|query))/∂θ
```

Where π(identity|query) is the policy that maps queries to identity vectors.

**What's being learned:**
1. Query embedder: which queries activate which identity dimensions
2. Identity attention: how dimensions interact
3. Output projection: how identity maps to steering

---

## The Final Model

```
┌─────────────────────────────────────────────────────────────┐
│                 IDENTITY-PARAMETERIZED LM                   │
│                                                             │
│   Learned Parameters: ~2,048 - 5,120                        │
│   Frozen Parameters: Base LLM (billions)                    │
│                                                             │
│   query ──→ [Query Embedder] ──→ identity[32]              │
│                                       │                     │
│                          [Identity Attention]               │
│                                       │                     │
│                          [Projection to d_model]            │
│                                       │                     │
│                              steering vector                │
│                                       │                     │
│                          [Inject into Base LLM]             │
│                                       │                     │
│                                   response                  │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

No minds. No named sources. Just a 32-dimensional continuous space of cognitive styles that steers a frozen model.

The 68 "minds" were training data to discover the manifold. After training, they disappear. What remains is the geometry of thought itself.

---

## Open Questions

1. **What is d_model?** The steering vector dimension. Could match base model (4096 for Llama 70B) or be smaller with learned upscaling.

2. **Where to inject?** Which layers of the base model receive the steering vector? Early (affects all processing) vs late (affects output distribution)?

3. **Multi-point injection?** Different steering vectors at different layers? Would require d_model × 32 × num_injection_points params.

4. **Identity dynamics?** Does identity stay fixed during generation, or update token-by-token?

5. **Continuous training?** Can the 2K params keep learning during deployment via DA signals?

---

## Comparison to Original Design

| Original (KV Cache Retrieval) | New (Identity Parameters) |
|------------------------------|---------------------------|
| 68 named minds | No minds, continuous space |
| ~160GB KV caches | 0 bytes (no retrieval) |
| Discrete selection | Continuous identity vector |
| Route → Load → Generate | Activate → Steer → Generate |
| Parameters route to memory | Parameters ARE the model |

The KV cache design was retrieval-augmented generation. This is **parameter-efficient cognitive control**.

---

## Summary

**The Model:**
- 32 identity dimensions
- ~2K-5K learnable parameters
- Controls a frozen base LLM via steering injection

**The Math:**
```
steering = W_out · softmax(W_q·id · (W_k·id)^T / √32) · W_v·id
```

**The Insight:**
Minds were scaffolding. The model is the geometry of identity space itself.
