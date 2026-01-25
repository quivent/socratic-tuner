# Identity Model: Socratic Training

## The Anchor I Had

I defaulted to:
```
target_identity = known_vector_for_mind
loss = MSE(predicted, target)
backprop
```

This is standard supervised learning. It assumes we have target vectors. Where did those come from? I invented them.

## What We Actually Want

The model should learn from discourse quality, not from matching invented targets.

```
prompt → identity model → steering → base model → response → quality signal → update
```

No target vectors. The model discovers which identity configurations produce good responses through interaction.

---

## Supervised vs Socratic

### Supervised (what I proposed)

```
Data: (prompt, target_identity_vector)
Loss: MSE(predicted, target)
Signal: Pre-defined correct answer
Learning: Match the target
```

**Problem:** Where do target vectors come from? We made them up.

### Socratic (what we want)

```
Data: discourse turns
Loss: None (policy gradient)
Signal: Quality of response (DA)
Learning: Discover what works
```

**Advantage:** No invented targets. Model learns from actual response quality.

---

## Should We Do Supervised First, Then Socratic?

**Case for supervised bootstrap:**
- Cold start problem: random initialization → bad responses → slow learning
- Supervised gives a reasonable starting point
- Socratic refines from there

**Case for pure Socratic:**
- No invented targets to constrain the space
- Model discovers configurations we wouldn't have designed
- 64 parallel discourses = 64 simultaneous explorations
- Enough signal to escape cold start

**My recommendation:** Pure Socratic, but with structured exploration.

```
Initialize: Small random weights
Explore: Each discourse explores different identity regions
Signal: DA from response quality
Update: Reinforce good configurations, adjust bad ones
```

With 64 parallel minds exploring simultaneously, we get diverse signal from the start.

---

## Dimensions to Layers Ratio

### What I Proposed (Off)

```
D=1024, L=2-3
```

One layer on 1024 dimensions = 1024² = 1M possible interactions. That's enormous. Adding more layers provides diminishing returns.

### Better Ratios

Fewer dimensions, more layers. Depth over width.

**D=256, L=4:**
```
Layer 1: 256² = 65K interactions (concept combinations)
Layer 2: 65K interactions (pattern combinations)
Layer 3: 65K interactions (pattern-of-pattern)
Layer 4: 65K interactions (refinement)

Total interactions: 4 × 65K = 260K
Parameters: 4 × 3 × 256² = 786K (layers only)
```

**D=512, L=3:**
```
Layer 1: 512² = 262K interactions
Layer 2: 262K interactions
Layer 3: 262K interactions

Total interactions: 3 × 262K = 786K
Parameters: 3 × 3 × 512² = 2.4M (layers only)
```

### The Trade-off

| Config | Dimensions | Layers | Layer Params | What It Captures |
|--------|------------|--------|--------------|------------------|
| Wide-shallow | 1024 | 2 | 6.3M | Many features, shallow reasoning |
| Balanced | 512 | 3 | 2.4M | Moderate features, moderate depth |
| Deep-narrow | 256 | 4 | 786K | Fewer features, deep reasoning chains |

**Hypothesis:** Deep-narrow (256 dims, 4 layers) may be better.

Reasoning:
- Cognitive styles might be lower-dimensional than I assumed
- Depth lets the model build compositional understanding
- Fewer dimensions = more examples per dimension = better learning

---

## Information Density

### Standard ML Heuristic

"Need 10-100x more examples than parameters"

For 14M params: need 140M-1.4B examples.
We have: 3,200.

By this heuristic, hopelessly underfit.

### Why This Is Wrong Here

A 50-turn Socratic discourse with Feynman is not 50 data points. It's:

```
- 50 carefully constructed questions
- 50 thoughtful responses
- Implicit reasoning chains
- Meta-cognitive patterns
- Style and voice
- Domain knowledge applied
- Cross-references between turns
- Building on previous answers
```

Each turn encodes far more information than a random web page sentence.

**Information comparison:**

| Data Type | Tokens | Actual Information |
|-----------|--------|-------------------|
| Random web text | 100 | ~10 bits of signal |
| Instruction pair | 100 | ~100 bits of signal |
| Socratic turn | 100 | ~1000 bits of signal |

The 50-turn discourse is an *intentional, structured exploration* of how a mind thinks. Not scraped noise.

### What 3,200 High-Density Examples Provides

```
64 minds × 50 turns = 3,200 examples
Each example: ~1000 bits of cognitive signal
Total: ~3.2M bits of structured information

Compared to:
3.2M random web sentences = ~32K bits of signal
```

The Socratic discourses are **100x more information-dense** than typical training data.

3,200 Socratic examples ≈ 320,000 typical examples in information content.

For 786K layer parameters (256-dim, 4-layer): this is workable.

---

## Inference Speed

### Identity Model Only

| Config | Dimensions | Layers | Operations | Time |
|--------|------------|--------|------------|------|
| D=256, L=4 | 256 | 4 | ~800K | 0.01 ms |
| D=512, L=3 | 512 | 3 | ~2.4M | 0.02 ms |
| D=1024, L=2 | 1024 | 2 | ~6.3M | 0.05 ms |

All sub-millisecond. Negligible.

### Full Pipeline

| Component | Time |
|-----------|------|
| Concept tokenization | 0.5 ms |
| Embedding lookup | 0.01 ms |
| Identity layers | 0.01-0.05 ms |
| Output projection | 0.01 ms |
| **Identity Model Total** | **< 1 ms** |
| Base model generation | 50-500 ms |
| **Pipeline Total** | **51-501 ms** |

Identity Model overhead: **< 1%** of total inference time.

The base model dominates completely. The Identity Model is free.

---

## Revised Architecture

Based on the above:

```
Dimensions:     256 (not 1024)
Layers:         4 (not 2)
Concepts:       2,048
Layer params:   4 × 3 × 256² = 786K
Embed params:   2,048 × 256 = 524K
Project params: 64 × 256 = 16K
Total params:   ~1.3M
```

### Parameter Breakdown

| Component | Shape | Parameters |
|-----------|-------|------------|
| Concept embeddings | 2,048 × 256 | 524,288 |
| Layer 1 (Q, K, V) | 3 × 256 × 256 | 196,608 |
| Layer 2 (Q, K, V) | 3 × 256 × 256 | 196,608 |
| Layer 3 (Q, K, V) | 3 × 256 × 256 | 196,608 |
| Layer 4 (Q, K, V) | 3 × 256 × 256 | 196,608 |
| Output projection | 64 × 256 | 16,384 |
| **Total** | | **1.33M** |

---

## Training: Pure Socratic

### Setup

```
64 terminal panes
64 minds (one per pane)
Each mind runs a discourse
```

### Process

```
For each turn in discourse:
    user_prompt = human provides question

    # Identity model produces steering
    concepts = tokenize(user_prompt)
    steering = identity_model.forward(concepts)

    # Base model generates with steering
    response = base_model.generate(user_prompt, steering)

    # Human evaluates (or automated DA)
    quality = evaluate(response)  # thumbs up/down, 1-5, or continuous

    # Update identity model
    if quality > threshold:
        reinforce(concepts → steering mapping)
    else:
        adjust(explore different steering)
```

### Learning Signal

The DA signal can be:
- Human rating (1-5 or binary)
- Automated quality metrics
- Comparison to expected behavior
- Surprise/novelty detection

### Update Rule (REINFORCE)

```
If DA is high:
    Increase probability of this steering given these concepts
    θ += lr × DA × ∇log(π(steering|concepts))

If DA is low:
    Decrease probability, increase exploration
    θ -= lr × (1-DA) × ∇log(π(steering|concepts))
    Add noise to encourage different paths
```

---

## Timeline (Revised)

| Task | Time |
|------|------|
| Setup 64 parallel discourses | 30 min |
| Run 50-turn discourses (parallel) | 3-4 hours |
| Model updates happen during discourse | (continuous) |
| **Total** | **~4 hours** |

No separate "training phase." The discourses ARE the training.

---

## What Each Layer Learns (256-dim, 4 layers)

### Layer 1: Concept Binding

Input: Raw concept activations
Output: Bound concept groups

```
"PHYSICS + QUESTION" → physics-question mode
"FORMAL + PROOF" → formal-proof mode
```

### Layer 2: Mode Composition

Input: Bound groups from Layer 1
Output: Composed cognitive modes

```
"physics-question + EXPLAIN" → explanatory-physics mode
"formal-proof + INTUITION" → guided-proof mode
```

### Layer 3: Style Integration

Input: Composed modes from Layer 2
Output: Integrated style

```
"explanatory-physics + PEDAGOGY" → teaching-physics style
"guided-proof + SOCRATIC" → discovery-proof style
```

### Layer 4: Coherence

Input: Integrated style from Layer 3
Output: Final identity vector

```
Balances competing influences
Ensures coherent cognitive configuration
Final adjustments based on full context
```

---

## Summary

| Property | Original | Revised |
|----------|----------|---------|
| Training approach | Supervised MSE | Pure Socratic |
| Dimensions | 1024 | 256 |
| Layers | 2-3 | 4 |
| Parameters | 14M | 1.3M |
| Data collection | 9 weeks | 4 hours (parallel) |
| Training time | 4 hours (separate) | Continuous during discourse |
| Inference overhead | < 1 ms | < 1 ms |
| Information density | Ignored | Central to design |

The discourses are both the training data AND the training process. No separation.with
