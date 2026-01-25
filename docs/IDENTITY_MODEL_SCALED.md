# Identity Model: Scaled Architecture

## The Real Cost

| Task | Time |
|------|------|
| Training the model | Minutes to hours |
| Collecting the discourses | Weeks |

Training is cheap. Data is expensive. Design for the data you'll need, not the model you'll start with.

---

## Scaled Parameters

### 512 Dimensions, 2 Layers

| Component | Shape | Parameters |
|-----------|-------|------------|
| Concept embeddings | 2,048 × 512 | 1,048,576 |
| Layer 1 (Q, K, V) | 3 × 512 × 512 | 786,432 |
| Layer 2 (Q, K, V) | 3 × 512 × 512 | 786,432 |
| Output projection | 64 × 512 | 32,768 |
| **Total** | | **2.65M** |

### 1024 Dimensions, 3 Layers

| Component | Shape | Parameters |
|-----------|-------|------------|
| Concept embeddings | 4,096 × 1024 | 4,194,304 |
| Layer 1 (Q, K, V) | 3 × 1024 × 1024 | 3,145,728 |
| Layer 2 (Q, K, V) | 3 × 1024 × 1024 | 3,145,728 |
| Layer 3 (Q, K, V) | 3 × 1024 × 1024 | 3,145,728 |
| Output projection | 64 × 1024 | 65,536 |
| **Total** | | **13.7M** |

Both are small by modern standards. 14M parameters is trivial.

---

## Dimension Breakdown (1024 dimensions)

### Cognitive Axes (64 dimensions)

Not binary poles, but continuous spectra with multiple facets:

```
Questioning style:      8 dims  (socratic, diagnostic, exploratory, rhetorical, ...)
Explanatory style:      8 dims  (narrative, formal, analogical, visual, ...)
Abstraction level:      8 dims  (concrete, schematic, theoretical, meta, ...)
Reasoning mode:         8 dims  (deductive, inductive, abductive, analogical, ...)
Certainty expression:   8 dims  (assertive, hedged, probabilistic, dialectic, ...)
Temporal orientation:   8 dims  (historical, present, predictive, timeless, ...)
Social framing:         8 dims  (individual, collaborative, adversarial, pedagogical, ...)
Creative approach:      8 dims  (conservative, exploratory, combinatorial, generative, ...)
```

### Domain Embeddings (512 dimensions)

Fine-grained domain coverage:

```
Physics:           32 dims  (quantum, classical, thermo, relativity, ...)
Mathematics:       32 dims  (algebra, analysis, topology, logic, ...)
Computer Science:  32 dims  (algorithms, systems, languages, networks, ...)
AI/ML:             32 dims  (architectures, training, inference, applications, ...)
Neuroscience:      32 dims  (cellular, systems, cognitive, computational, ...)
Philosophy:        32 dims  (epistemology, ethics, metaphysics, logic, ...)
Engineering:       32 dims  (mechanical, electrical, software, systems, ...)
Biology:           32 dims  (molecular, cellular, evolutionary, ecological, ...)
Chemistry:         32 dims  (organic, inorganic, physical, biochem, ...)
Economics:         32 dims  (micro, macro, behavioral, financial, ...)
Psychology:        32 dims  (cognitive, social, developmental, clinical, ...)
Linguistics:       32 dims  (syntax, semantics, pragmatics, phonology, ...)
Art/Design:        32 dims  (visual, audio, interaction, systems, ...)
History:           32 dims  (ancient, modern, intellectual, technological, ...)
Law/Policy:        32 dims  (constitutional, regulatory, international, ethics, ...)
Medicine:          32 dims  (diagnosis, treatment, research, public health, ...)
```

### Interaction Patterns (256 dimensions)

Cross-cutting patterns that emerge from combinations:

```
Domain bridges:     64 dims  (physics↔math, neuro↔AI, philosophy↔CS, ...)
Method transfers:   64 dims  (experimental→theoretical, formal→intuitive, ...)
Scale transitions:  64 dims  (micro→macro, individual→collective, ...)
Application modes:  64 dims  (pure→applied, research→engineering, ...)
```

### Reserved (192 dimensions)

Capacity for patterns we haven't identified yet. Activated as needed.

---

## Layer Functions

### Layer 1: Concept Integration

Input: Raw sum of concept embeddings (1024 dims)
Output: First-order patterns (1024 dims)

What it learns:
- "Physics + questioning → explanatory-physics mode"
- "Math + formal → proof-construction mode"
- "Philosophy + uncertainty → dialectic mode"

512 × 512 × 3 = 786K parameters learning pairwise concept interactions.

### Layer 2: Pattern Composition

Input: First-order patterns from Layer 1 (1024 dims)
Output: Composed patterns (1024 dims)

What it learns:
- "Explanatory-physics + temporal → pedagogical narrative"
- "Proof-construction + questioning → guided discovery"
- "Dialectic + applied → practical philosophy"

Takes Layer 1's outputs and combines them into higher-order cognitive modes.

### Layer 3: Mode Refinement

Input: Composed patterns from Layer 2 (1024 dims)
Output: Final identity vector (1024 dims)

What it learns:
- Fine adjustments based on full pattern context
- Balancing competing modes
- Coherence enforcement

May be optional. Start with 2 layers, add third if needed.

---

## Training Data Requirements

### The Real Question

Not "how many examples for the model" but "how many discourses to cover 1024 dimensions?"

### Coverage Analysis

1024 dimensions need diverse activation patterns. Random sampling won't cover the space efficiently.

**Structured approach:**

```
68 minds × 100 turns each = 6,800 base examples
  - 50 turns in primary domain
  - 30 turns in cross-domain questions
  - 20 turns in adversarial/edge cases

Plus synthetic combinations:
  - Mind A's style + Mind B's domain: 68 × 67 = 4,556 combinations
  - Sample 1,000 most interesting pairs
  - 20 turns each = 20,000 synthetic examples

Total: 26,800 examples
```

### Time to Collect

| Phase | Examples | Time per Example | Total Time |
|-------|----------|------------------|------------|
| Primary discourses | 6,800 | 10 min average | 1,133 hours |
| Synthetic combos | 20,000 | 3 min (prompted) | 1,000 hours |
| **Total** | 26,800 | | **2,133 hours** |

At 8 hours/day: **267 days** of collection work.

This is the real cost. Not training. Collection.

### Parallelization

Multiple collectors working simultaneously:
- 5 people: 53 days
- 10 people: 27 days
- Automated with quality filters: faster but noisier

### Alternative: Start with Minds, Expand Incrementally

```
Phase 1: 68 minds × 50 turns = 3,400 examples      (4 weeks with small team)
Phase 2: Add cross-domain = +2,000 examples        (2 weeks)
Phase 3: Add synthetic combos = +5,000 examples    (3 weeks)
Phase 4: Continuous expansion                      (ongoing)

Total initial: 10,400 examples over 9 weeks
```

---

## Training Time (Scaled)

### 512 Dimensions, 2.65M params

```
Forward:  ~1 ms per example
Backward: ~2 ms per example
Total:    ~3 ms per example

10,000 examples × 3 ms = 30 seconds per epoch
100 epochs = 50 minutes
```

### 1024 Dimensions, 13.7M params

```
Forward:  ~5 ms per example
Backward: ~10 ms per example
Total:    ~15 ms per example

10,000 examples × 15 ms = 150 seconds per epoch
100 epochs = 250 minutes ≈ 4 hours
```

### Comparison

| Model Size | Training Time | Data Collection Time |
|------------|---------------|---------------------|
| 41K params (original) | 2-5 minutes | 4 weeks |
| 2.65M params (512 dims) | 50 minutes | 9 weeks |
| 13.7M params (1024 dims) | 4 hours | 9 weeks |

Training scales linearly with parameters. Data collection is constant (same discourses feed any model size).

**Collect data for 1024 dimensions. Train whatever model size you want.**

---

## Concept Vocabulary (Scaled)

### 4,096 Concepts for 1024 Dimensions

| Category | Concepts | Examples |
|----------|----------|----------|
| Cognitive primitives | 256 | QUESTION, EXPLAIN, COMPARE, ANALYZE, ... |
| Physics | 256 | QUANTUM, ENTROPY, FORCE, FIELD, SYMMETRY, ... |
| Mathematics | 256 | PROOF, THEOREM, FUNCTION, SET, TOPOLOGY, ... |
| Computer Science | 256 | ALGORITHM, COMPLEXITY, RECURSION, STATE, ... |
| AI/ML | 256 | NETWORK, GRADIENT, ATTENTION, EMBEDDING, ... |
| Philosophy | 256 | EPISTEMOLOGY, ONTOLOGY, ETHICS, LOGIC, ... |
| Neuroscience | 256 | NEURON, SYNAPSE, CORTEX, PLASTICITY, ... |
| Engineering | 256 | SYSTEM, DESIGN, OPTIMIZE, CONSTRAINT, ... |
| Cross-domain | 512 | EMERGENCE, FEEDBACK, HIERARCHY, SCALE, ... |
| Meta-cognitive | 256 | UNCERTAINTY, ASSUMPTION, PERSPECTIVE, ... |
| Query types | 256 | WHY, HOW, WHAT_IF, COMPARE, DEFINE, ... |
| Reasoning | 256 | DEDUCE, INDUCE, ANALOGIZE, SYNTHESIZE, ... |
| Reserved | 512 | (for expansion) |

---

## Why Start Large

### The Argument

1. **Data collection is the bottleneck.** Weeks of work regardless of model size.

2. **Rich data supports any model.** Collect for 1024 dims, train 32-dim model if needed.

3. **Sparse data limits future models.** Collect for 32 dims, can't retroactively expand.

4. **Discourses are the asset.** The conversations with minds ARE the value. The model is just a compression of them.

5. **Dimension reduction is easy.** PCA from 1024 to 32 is trivial. Expansion from 32 to 1024 requires new data.

### The Recommendation

**Collect data as if you have 1024 dimensions.**
**Train models at whatever scale makes sense.**

The discourses should be:
- Diverse (cover many domains and styles)
- Deep (extended conversations, not one-shots)
- Challenging (edge cases, cross-domain, adversarial)

This data supports any future model. Starting small means redoing the expensive part later.

---

## Summary

| Property | Small (Original) | Medium | Large |
|----------|-----------------|--------|-------|
| Dimensions | 32 | 512 | 1024 |
| Layers | 1-2 | 2 | 2-3 |
| Concepts | 1,024 | 2,048 | 4,096 |
| Parameters | 41K | 2.65M | 13.7M |
| Training time | 2-5 min | 50 min | 4 hours |
| Data collection | 4-9 weeks | 4-9 weeks | 4-9 weeks |

Data collection dominates. Collect rich, train flexible.

---

## Final Architecture Recommendation

```
Dimensions:    1024 (collect data for this)
Active dims:   Start with 256, grow as needed
Layers:        2 (add third if expressiveness insufficient)
Concepts:      4,096 (rich vocabulary)
Parameters:    ~10M active, ~14M allocated

Training:      4 hours
Data:          9 weeks (parallelizable)

Result:        Identity model that can express any cognitive style
               the collected discourses contain
```
