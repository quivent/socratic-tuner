# Identity Model Specification v2

A complete specification of the Identity Model architecture, correcting earlier assumptions.

---

## Overview

The Identity Model is a small neural network (~41K parameters) that maps natural language prompts to cognitive steering vectors. It controls how a base language model thinks without modifying the base model's weights.

**Key properties:**
- Training time: seconds to minutes (not hours)
- Inference overhead: sub-millisecond
- Base model independent (projection layer is swappable)
- Incrementally extensible (dimensions can grow without full retrain)

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                      IDENTITY MODEL v2                              │
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  CONCEPT EMBEDDINGS                         [C × D]          │   │
│  │  C = concept vocabulary size (start: 1024)                   │   │
│  │  D = identity dimensions (start: 32, growable)               │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  LAYER 1: First-order interactions          [3 × D × D]      │   │
│  │  Input: raw concept activations                              │   │
│  │  Output: patterns from concept co-occurrence                 │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  LAYER 2: Second-order interactions         [3 × D × D]      │   │
│  │  Input: first-order patterns                                 │   │
│  │  Output: patterns from pattern combinations                  │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  OUTPUT PROJECTION (per base model)         [S × D]          │   │
│  │  S = steering dimension (base model specific)                │   │
│  │  This layer is SWAPPABLE for different base models           │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## What Changes Between Layers

The data shape is the same (D-dimensional vector). The meaning changes:

### Before Layer 1: Raw Concept Activation

```
"Why does entropy increase?"
→ concepts: [WHY_QUESTION, ENTROPY, TEMPORAL, CAUSATION]
→ identity: [0.8, 0.7, 0.1, 0.2, 0.3, 0.0, ...]
             ↑    ↑    ↑    ↑    ↑
          physics quest explan temporal causal
```

This is just the sum of concept embeddings. No interactions. "Physics is present. Questioning is present." Independent facts.

### After Layer 1: First-Order Interactions

```
identity': [0.75, 0.65, 0.6, 0.2, 0.35, 0.0, ...]
                       ↑
                  explanatory BOOSTED
```

Layer 1 learned: "When physics AND questioning are both active, boost explanatory."

This captures pairwise concept relationships:
- physics + questioning → explanatory
- formal + abstract → mathematical
- concrete + building → engineering

### After Layer 2: Second-Order Interactions

```
identity'': [0.7, 0.6, 0.55, 0.2, 0.35, 0.4, ...]
                                        ↑
                                   pedagogical BOOSTED
```

Layer 2 learned: "When explanatory (a Layer 1 result) is high AND temporal is present, boost pedagogical."

This captures pattern-of-pattern relationships:
- explanatory + temporal → pedagogical narrative
- mathematical + questioning → proof-seeking
- engineering + abstract → systems thinking

### Summary

| Stage | What It Represents | Abstraction Level |
|-------|-------------------|-------------------|
| Input | What concepts are present | Raw features |
| After Layer 1 | What concept combinations mean | First-order patterns |
| After Layer 2 | What pattern combinations mean | Second-order patterns |

---

## Training

### What Is a Training Example?

An example is:
- **Input:** A prompt (text) from a mind's conversation
- **Target:** The identity vector of that mind

That's it. No base model inference required.

```
Example:
  prompt: "Explain why quantum tunneling is counterintuitive"
  source_mind: feynman
  target_identity: [0.8, 0.3, 0.7, 0.9, ...]  (Feynman's learned vector)
```

### Training Process

```
For each example (prompt, target_identity):
    concepts = concept_tokenizer(prompt)
    predicted_identity = identity_model.forward(concepts)
    loss = MSE(predicted_identity, target_identity)
    backpropagate(loss)
```

No base model. No generation. No quality evaluation. Just regression.

### Training Time

```
Forward pass: ~0.1 ms per example
Backward pass: ~0.2 ms per example
Total per example: ~0.3 ms

3,400 examples × 0.3 ms = 1.02 seconds per epoch
100 epochs = 102 seconds

TRAINING TIME: ~2 MINUTES
```

With batching and GPU, even faster.

### Why So Fast?

1. The model is tiny (41K params)
2. The operation is simple (matrix multiplies)
3. No base model inference needed
4. We have direct supervision (target identity vectors)

### Data Requirements

| Phase | Examples | Source | Time |
|-------|----------|--------|------|
| Distillation | 3,400 | 68 minds × 50 conversations | 2 minutes |
| Expansion | +10,000 | Additional instruction data | 5 minutes |
| Online | Ongoing | User interactions | Real-time |

---

## Base Model Independence

The Identity Model is NOT tailored to one base model.

### Universal Components

These are base-model agnostic:
- Concept embeddings (C × D)
- Layer 1 weights (3 × D × D)
- Layer 2 weights (3 × D × D)

The identity space itself is universal. "Physics + questioning → explanatory" is true regardless of which base model you're steering.

### Swappable Component

Only the output projection is base-model specific:
- Llama 70B: projection to 64 dims, inject at layer 12
- Mistral: projection to 48 dims, inject at layer 10
- GPT: projection to 128 dims, inject at layer 20

```
┌──────────────────────────────────────────────────────────────┐
│                    UNIVERSAL CORE                            │
│                                                              │
│  concepts → embeddings → Layer 1 → Layer 2 → identity[D]    │
│                                                              │
└──────────────────────────────────────────────────────────────┘
                            │
          ┌─────────────────┼─────────────────┐
          ▼                 ▼                 ▼
   ┌────────────┐    ┌────────────┐    ┌────────────┐
   │ Llama Proj │    │ Mistral    │    │ GPT Proj   │
   │ 32 → 64    │    │ Proj       │    │ 32 → 128   │
   └────────────┘    │ 32 → 48    │    └────────────┘
          │          └────────────┘           │
          ▼                 │                 ▼
   ┌────────────┐           ▼          ┌────────────┐
   │ Llama 70B  │    ┌────────────┐    │ GPT-4      │
   │ (frozen)   │    │ Mistral    │    │ (frozen)   │
   └────────────┘    │ (frozen)   │    └────────────┘
                     └────────────┘
```

### Adapting to a New Base Model

1. Keep the universal core (already trained)
2. Create new projection layer (D × S_new)
3. Train ONLY the projection on a few examples
4. Done

Time to adapt: minutes.

---

## Incremental Dimension Growth

The architecture supports growing dimensions without full retraining. This is biological.

### The Problem with Fixed Dimensions

If D is fixed at 32:
- Adding dimension 33 requires rebuilding all matrices
- All learned relationships lost
- Full retrain needed

This is not how brains work.

### The Solution: Sparse High-Dimensional Space

Allocate more dimensions than initially needed. Use sparse activation.

```
Allocated dimensions: 128
Active dimensions: 32 (initially)
Dormant dimensions: 96 (available for growth)
```

### Growing the Active Space

When new concepts or patterns emerge that don't fit existing dimensions:

1. **Identify the gap:** Residual error on certain prompts
2. **Recruit dormant dimensions:** Activate 4 new dimensions
3. **Initialize from structure:** New dims = PCA of residual patterns
4. **Train incrementally:**
   - Freeze existing dimensions (or low learning rate)
   - Train new dimensions on new data
   - Gradually blend

```
Before: identity = [d0, d1, d2, ..., d31, 0, 0, 0, ..., 0]
                                         ↑ dormant
After:  identity = [d0, d1, d2, ..., d31, d32, d33, d34, d35, 0, ..., 0]
                                         ↑ newly active
```

### Weight Matrix Growth

For Layer weights (D × D):

```
Before (32 × 32):
┌─────────────────┐
│                 │
│  Learned        │
│  (32 × 32)      │
│                 │
└─────────────────┘

After (36 × 36):
┌─────────────────┬─────┐
│                 │     │
│  Learned        │ New │
│  (32 × 32)      │ col │
│                 │     │
├─────────────────┼─────┤
│  New rows       │ New │
└─────────────────┴─────┘
```

- Old 32×32 block: preserved (or fine-tuned with low LR)
- New rows/columns: initialized and trained
- No catastrophic forgetting

### Implementation

```rust
pub struct GrowableIdentityModel {
    max_dimensions: usize,      // 128 (allocated)
    active_dimensions: usize,   // 32 (currently used)

    // Weights sized for max, but only active dims used
    concept_embeddings: Vec<[f32; 128]>,  // C × 128
    layer1_weights: [[f32; 128]; 128],    // 128 × 128
    // ...

    // Mask for active dimensions
    active_mask: [bool; 128],   // true for dims 0-31, false for 32-127
}

impl GrowableIdentityModel {
    pub fn grow(&mut self, new_dims: usize) {
        // Activate dormant dimensions
        for i in self.active_dimensions..(self.active_dimensions + new_dims) {
            self.active_mask[i] = true;
        }
        self.active_dimensions += new_dims;

        // Initialize new weights from existing structure
        self.initialize_new_dimensions();
    }
}
```

---

## Parameter Counts

### With Fixed 32 Dimensions (Original)

| Component | Shape | Parameters |
|-----------|-------|------------|
| Concept embeddings | 1024 × 32 | 32,768 |
| Layer 1 (Q, K, V) | 3 × 32 × 32 | 3,072 |
| Layer 2 (Q, K, V) | 3 × 32 × 32 | 3,072 |
| Output projection | 64 × 32 | 2,048 |
| **Total** | | **40,960** |

### With Growable 128-Dimensional Space

| Component | Allocated | Active | Used Parameters |
|-----------|-----------|--------|-----------------|
| Concept embeddings | 1024 × 128 | 1024 × 32 | 32,768 active |
| Layer 1 (Q, K, V) | 3 × 128 × 128 | 3 × 32 × 32 | 3,072 active |
| Layer 2 (Q, K, V) | 3 × 128 × 128 | 3 × 32 × 32 | 3,072 active |
| Output projection | 64 × 128 | 64 × 32 | 2,048 active |

Memory allocated: ~164K parameters
Parameters active: ~41K parameters
Effective model size: same as before, but growable

---

## Inference Pipeline

```
Input: "Why does entropy always increase?"

Step 1: Concept Tokenization                      [~0.5 ms]
  → concepts: [WHY_QUESTION, ENTROPY, TEMPORAL, CAUSATION]

Step 2: Embedding Lookup                          [~0.05 ms]
  → 4 vectors of D dimensions
  → sum → normalize → identity[D]

Step 3: Layer 1 Self-Attention                    [~0.02 ms]
  → identity'[D] (first-order patterns)

Step 4: Layer 2 Self-Attention                    [~0.02 ms]
  → identity''[D] (second-order patterns)

Step 5: Output Projection                         [~0.01 ms]
  → steering[S] (base model specific)

Step 6: Inject into Base Model                    [~0.01 ms]
  → base_model.residual[layer_L] += steering

Step 7: Base Model Generation                     [50-500 ms]
  → response

IDENTITY MODEL OVERHEAD: <1 ms (<1% of total)
```

---

## Summary of Corrections

| Original Assumption | Corrected Understanding |
|--------------------|------------------------|
| Training takes hours | Training takes minutes |
| Needs base model inference for training | Direct supervision, no base model needed |
| Tailored to one base model | Universal core + swappable projection |
| Fixed dimensions, full retrain to change | Growable dimensions, incremental expansion |
| Layers are mysterious | Layer 1 = concept interactions, Layer 2 = pattern interactions |

---

## Complete Specification

**Model:**
- ~41K active parameters (growable to ~164K)
- 2 self-attention layers over identity dimensions
- Swappable output projection per base model

**Training:**
- Supervised regression: concepts → target identity
- 3,400 examples, ~2 minutes training time
- No base model inference required

**Inference:**
- <1 ms overhead
- Sub-millisecond concept tokenization + forward pass
- Negligible compared to base model generation

**Extensibility:**
- Add concepts: append to embedding table
- Add dimensions: activate dormant capacity
- Add base models: train new projection layer
- All incremental, no full retrain

**What it does:**
- Maps prompts to cognitive steering vectors
- Controls how a base model thinks, not what it says
- Separates "knowledge" (base model) from "cognitive style" (identity model)
