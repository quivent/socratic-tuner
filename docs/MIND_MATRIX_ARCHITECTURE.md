# Mind-Matrix Architecture

## Overview

The Mind-Matrix Architecture represents a fundamental reconceptualization of how multiple expert perspectives can be integrated into a unified cognitive system. Rather than treating minds as static persona templates or simple prompt prefixes, this architecture defines minds as **points in a continuous parameter space**, with the Assembler serving as the **learned routing function** over that space.

This document provides a complete specification of the mathematical framework, implementation details, and integration pathways for the Mind-Matrix system within the Socratic Tuner project.

---

## Core Insight

> **Each mind is not a persona - it is a point in parameter space. The Assembler is the routing function over that space.**

This insight transforms the problem of multi-perspective reasoning from "persona switching" to "continuous navigation through cognitive configuration space." The implications are profound:

1. **Minds can be interpolated**: Navigate smoothly between Feynman's intuitive physics and Shannon's information-theoretic rigor
2. **Minds can be composed**: Combine dimensions from multiple minds into novel configurations
3. **Routing is learnable**: The Assembler learns which regions of mind-space are most productive for which query types
4. **Emergence is possible**: Configurations that exist between known minds may exhibit emergent cognitive properties

---

## Layer 1: Mind Parameter Vectors

### Mathematical Foundation

Each mind is represented as a vector in a 32-dimensional space:

```
Mind_i = [d_0, d_1, d_2, ..., d_31] where Mind_i in R^32
```

The first 5 dimensions encode **cognitive style parameters** (continuous [-1, 1]), while dimensions 5-31 encode **domain expertise** as a multi-hot embedding ([0, 1]).

### Complete Dimension Specification

| Dim | Name | Range | Description | Pole -1 | Pole +1 | Example Values |
|-----|------|-------|-------------|---------|---------|----------------|
| 0 | `empirical_theoretical` | [-1, 1] | Preference for empirical data vs. theoretical frameworks | Pure theory-first reasoning | Pure data-driven empiricism | Curie: 0.9, Hofstadter: -0.7, Kandel: 0.8 |
| 1 | `concrete_abstract` | [-1, 1] | Operating level of abstraction | Highly abstract, conceptual | Concrete, implementation-focused | Carmack: 0.8, Friston: -0.9, Bellard: 0.95 |
| 2 | `questioning_declarative` | [-1, 1] | Teaching and reasoning style | Declarative statements, direct answers | Questions that guide discovery | Socrates: 1.0, Torvalds: -0.8, Feynman: 0.6 |
| 3 | `reductionist_holistic` | [-1, 1] | Analysis decomposition approach | Systems thinking, holistic integration | Break into smallest components | Kandel: 0.7, Wiener: -0.6, Minsky: 0.3 |
| 4 | `builder_theorist` | [-1, 1] | Orientation toward making vs. thinking | Pure theorist, conceptual | Builder, ships artifacts | Bellard: 1.0, Godel: -1.0, Carmack: 0.95 |
| 5-31 | `domain_embedding` | [0, 1] | Multi-hot domain expertise vector | No expertise | Deep expertise | See domain table below |

### Domain Embedding Dimensions (5-31)

The 27-dimensional domain embedding captures expertise across the following areas:

| Dim | Domain | Description | Example Minds |
|-----|--------|-------------|---------------|
| 5 | Physics | Fundamental physics, mechanics, quantum | Einstein, Feynman, Curie |
| 6 | Mathematics | Pure math, logic, proofs | Godel, Von Neumann, Nash |
| 7 | Computer Science | Algorithms, theory of computation | Turing, Shannon, Knuth |
| 8 | Neuroscience | Brain structure, neural systems | Kandel, Hebb, Cajal |
| 9 | Cognitive Science | Mind, cognition, perception | Marr, Hofstadter, Dennett |
| 10 | AI/ML | Machine learning, neural networks | Hinton, LeCun, Bengio |
| 11 | Systems Engineering | Distributed systems, architecture | Dean, Thompson (Ken) |
| 12 | Programming Languages | Language design, compilers | Ritchie, Stroustrup, Lattner |
| 13 | Philosophy | Epistemology, ontology, ethics | Socrates, Dennett, Kuhn |
| 14 | Psychology | Behavior, learning, memory | Skinner, Pavlov, Freire |
| 15 | Information Theory | Entropy, channels, coding | Shannon, Wiener |
| 16 | Control Theory | Feedback, cybernetics | Wiener, McCulloch |
| 17 | Biology | Molecular, cellular, systems | Kandel, Sejnowski |
| 18 | Education | Pedagogy, teaching methods | Freire, Feynman, Karpathy |
| 19 | Design | Architecture, patterns, UX | Alexander, Fuller, Jobs |
| 20 | Game Development | Graphics, engines, optimization | Carmack, Muratori, Acton |
| 21 | Performance Engineering | Low-latency, optimization | Gregg, Thompson (Martin) |
| 22 | Open Source | Community, collaboration | Torvalds, Hotz |
| 23 | Entrepreneurship | Business, scaling, vision | Jobs, Musk, Huang |
| 24 | Hardware | Architecture, chips, systems | Cray, Huang |
| 25 | NLP | Language understanding, generation | Ferrucci, Sutskever |
| 26 | Vision | Computer vision, perception | LeCun, Li, Marr |
| 27 | Robotics | Embodied AI, control | Ng, Wiener |
| 28 | Ethics | AI safety, responsible tech | Li, Bengio |
| 29 | History of Science | Paradigms, revolutions | Kuhn |
| 30 | Meta-Cognition | Self-reflection, consciousness | Hofstadter, Dennett |
| 31 | Synthesis | Cross-domain integration | Oppenheimer, Fuller |

### Parameter Space Shape

```
Total minds: 68 (as of v2.1.0)
Vector dimension: 32
Mind matrix shape: (68, 32)
Total parameters: 2,176
```

### Example Mind Vectors

**Claude Shannon** (Information Theorist):
```python
shannon_vector = [
    0.5,   # empirical_theoretical: balanced
   -0.3,   # concrete_abstract: slightly abstract
   -0.2,   # questioning_declarative: balanced, slight declarative
    0.4,   # reductionist_holistic: information-centric reduction
   -0.3,   # builder_theorist: primarily theorist
    0.3, 0.9, 0.9, 0.2, 0.4, 0.7, 0.5, 0.0, 0.3, 0.0,  # domains 5-14
    1.0, 0.8, 0.0, 0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,  # domains 15-24
    0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.7                   # domains 25-31
]
```

**Linus Torvalds** (Pragmatic Engineer):
```python
torvalds_vector = [
    0.8,   # empirical_theoretical: strongly empirical
    0.9,   # concrete_abstract: very concrete
   -0.8,   # questioning_declarative: direct, declarative
    0.5,   # reductionist_holistic: reductionist
    0.9,   # builder_theorist: strongly builder
    0.0, 0.0, 0.7, 0.0, 0.0, 0.0, 0.9, 0.6, 0.0, 0.0,  # domains 5-14
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.8, 1.0, 0.0, 0.0,  # domains 15-24
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0                   # domains 25-31
]
```

---

## Layer 2: Mind x Mind Interaction Matrix

### Mathematical Foundation

The interaction matrix M captures how minds influence each other when co-activated:

```
M in R^(68 x 68)
M[i,j] = interaction weight from mind_i to mind_j
```

### Properties

1. **Asymmetric**: M[i,j] != M[j,i] in general. Influence direction matters.
   - Feynman influences Shannon differently than Shannon influences Feynman
   - One mind may defer to another on specific topics

2. **Diagonal Elements**: M[i,i] = self-confidence weight
   - Higher values: mind is more assertive in its domain
   - Lower values: mind defers to others more readily

3. **Positive Values**: M[i,j] > 0 indicates reinforcement
   - Minds agree, amplify each other's perspectives
   - Example: Shannon + Wiener on information/cybernetics

4. **Negative Values**: M[i,j] < 0 indicates productive tension
   - Minds disagree, create dialectic
   - Example: Torvalds + Hofstadter on abstraction

### Example Interaction Weights

```python
# Reinforcement relationships (positive weights)
M[feynman, curie] = 0.8       # Experimental physics synergy
M[shannon, wiener] = 0.7      # Information/cybernetics bridge
M[hinton, lecun] = 0.9        # Deep learning co-evolution
M[torvalds, bellard] = 0.85   # Pragmatic minimalism alignment
M[socrates, freire] = 0.75    # Dialogical pedagogy resonance

# Productive tension relationships (negative weights)
M[torvalds, hofstadter] = -0.3   # Concrete vs. abstract
M[carmack, friston] = -0.4       # Implementation vs. theory
M[minsky, kandel] = -0.2         # Symbolic vs. neural
M[jobs, thompson] = -0.25        # Design vs. minimalism

# Bridging relationships (moderate positive)
M[shannon, friston] = 0.6     # Information and free energy
M[marr, hinton] = 0.5         # Computational levels bridge
M[turing, mccarthy] = 0.65    # Computation and AI founding
```

### Interaction Matrix Shape

```
Matrix shape: (68, 68)
Total parameters: 4,624
Sparsity: ~70% (most minds don't directly interact)
Effective parameters: ~1,400 (non-zero entries)
```

### Interpretation Guide

| Range | Interpretation | Behavior |
|-------|----------------|----------|
| [0.7, 1.0] | Strong reinforcement | Minds actively amplify each other |
| [0.3, 0.7) | Moderate alignment | Complementary perspectives |
| (0, 0.3) | Weak alignment | Occasional relevance |
| 0 | No interaction | Orthogonal domains |
| (-0.3, 0) | Weak tension | Subtle disagreement, enriching |
| [-0.7, -0.3] | Moderate tension | Active dialectic |
| [-1.0, -0.7) | Strong tension | Fundamental disagreement |

---

## Layer 3: The Assembler (Router)

### Overview

The Assembler is the routing function that determines which minds to activate and how they should interact given a query. It transforms the static mind parameter space into a dynamic, query-dependent activation pattern.

### Mathematical Formulation

```python
def assembler_forward(question: str, mind_params: Tensor, interaction_matrix: Tensor, tau: float = 1.0):
    """
    Route a question through the mind-matrix.

    Args:
        question: The input query string
        mind_params: Mind parameter matrix (68, 32)
        interaction_matrix: Mind interaction matrix (68, 68)
        tau: Temperature parameter for softmax sharpness

    Returns:
        effective_mind: Weighted combination of mind activations
    """
    # Step 1: Embed the question into query space
    query_embedding = embed(question)           # shape: (1, d_query) typically (1, 32)

    # Step 2: Compute relevance scores for each mind
    relevance = query_embedding @ mind_params.T # shape: (1, 68)

    # Step 3: Convert to probability distribution via temperature-scaled softmax
    activation = softmax(relevance / tau)       # shape: (1, 68)

    # Step 4: Apply interaction effects
    # Option A: Scalar effective weight
    effective = activation @ interaction_matrix @ activation.T  # shape: scalar

    # Option B: Weighted activation vector (preserves mind identities)
    modulated = activation @ interaction_matrix  # shape: (1, 68)
    effective_activation = softmax(modulated)    # Re-normalize

    return effective_activation
```

### Temperature Parameter (tau)

The temperature parameter controls the sharpness of mind activation:

| tau | Behavior | Use Case |
|-----|----------|----------|
| 0.1 | Very sharp, nearly one-hot | Single expert needed |
| 0.5 | Moderately sharp | Primary expert with mild secondary |
| 1.0 | Standard softmax | Balanced multi-expert |
| 2.0 | Soft, distributed | Broad perspective needed |
| 5.0+ | Nearly uniform | Maximum diversity |

### Query Embedding

The query embedding function projects questions into the same 32-dimensional space as mind vectors:

```python
def embed(question: str) -> Tensor:
    """
    Embed a question into mind-parameter space.

    Options:
    1. Learned embedding: Fine-tuned projection layer
    2. Domain classifier: Multi-label domain classification
    3. Style extraction: Detect questioning/empirical/abstract preferences
    4. Hybrid: Concatenate domain + style embeddings
    """
    # Simplified example using domain detection
    domain_scores = domain_classifier(question)    # (1, 27)
    style_scores = style_detector(question)        # (1, 5)
    return torch.cat([style_scores, domain_scores], dim=1)  # (1, 32)
```

---

## Full Architecture Diagram

```
                        MIND-MATRIX ARCHITECTURE
                        =======================

    QUESTION INPUT
          |
          v
    +------------------+
    |  QUERY EMBEDDING |  <-- Projects question into 32-dim mind space
    |  (d_query = 32)  |      [style_params, domain_embedding]
    +------------------+
          |
          v
    +------------------+
    |    ASSEMBLER     |  <-- Router: q @ Mind_params.T -> relevance
    | relevance(68,)   |
    +------------------+
          |
          v
    +------------------+
    | softmax(r / tau) |  <-- Temperature-scaled activation
    | activation(68,)  |      tau controls sharpness
    +------------------+
          |
          v
    +------------------+
    |   INTERACTION    |  <-- a @ M @ a.T modulates activations
    |   MATRIX (68x68) |      Reinforcement and tension effects
    +------------------+
          |
          v
    +------------------+
    |   MIND POOLS     |  <-- Top-k minds loaded into generation context
    | [M_1, M_2, ... ] |
    +------------------+
          |
          v
    +------------------+
    |   GENERATION     |  <-- LLM generates with mind context
    |   (Llama + LoRA) |      System prompt composed from active minds
    +------------------+
          |
          v
    +------------------+
    |    RESPONSE      |  <-- Multi-perspective synthesis
    |  + KV Cache      |      Neurotransmitter signals extracted
    +------------------+
          |
          v
    +------------------+
    |  SIGNAL EXTRACT  |  <-- DA, GABA, NE, ACh, 5-HT, GLU
    |  (80 layers)     |      Reward signal for routing update
    +------------------+
          |
          v
    TRAINING SIGNAL (backprop to Assembler)
```

---

## Parameter Summary

| Component | Shape | Parameters | Description |
|-----------|-------|------------|-------------|
| Mind vectors | (68, 32) | 2,176 | Cognitive style + domain embeddings |
| Interaction matrix | (68, 68) | 4,624 | Mind-to-mind influence weights |
| Query embedding | learned | ~1,000 | Question-to-mind-space projection |
| **Total Learnable** | | **~7,800** | Full Mind-Matrix system |

### Memory Footprint

```
Mind vectors:     2,176 * 4 bytes = 8.7 KB (float32)
Interaction matrix: 4,624 * 4 bytes = 18.5 KB (float32)
Query embedding:  ~4 KB (projection layers)
Total:            ~31 KB

Extremely lightweight - fits in L1 cache
```

---

## Training Signal

### Neurotransmitter Reward Mapping

The Mind-Matrix architecture leverages the Socratic Tuner's neurotransmitter extraction system as a training signal:

```python
def compute_routing_reward(signals: NeurotransmitterSignals, active_minds: List[str]) -> float:
    """
    Compute reward for the current mind routing based on neurotransmitter signals.

    High DA (Dopamine) -> Positive gradient for active minds
        Indicates improvement trajectory, insight generation

    Low DA -> Negative gradient
        Indicates stagnation, need different perspective

    High GABA -> Positive for filtering minds
        Indicates successful concept consolidation

    High NE (Norepinephrine) -> Positive for focused experts
        Indicates efficient, targeted reasoning

    High ACh (Acetylcholine) -> Positive for learning-oriented minds
        Indicates active encoding, attention

    High 5-HT (Serotonin) -> Positive for coherence-focused minds
        Indicates stable, integrated reasoning
    """
    reward = (
        signals.dopamine * 2.0 +      # Primary reward signal
        signals.gaba * 0.5 +          # Consolidation bonus
        signals.ne * 0.3 +            # Focus bonus
        signals.ach * 0.4 +           # Learning bonus
        signals.serotonin * 0.3       # Coherence bonus
    )
    return reward
```

### Gradient Update Rule

```python
def update_routing_params(query_embedding, activation, reward, learning_rate=0.01):
    """
    Update mind routing parameters based on neurotransmitter reward.

    If reward is high:
        - Strengthen connection from query_embedding to highly activated minds
        - Reinforce current routing pattern

    If reward is low:
        - Weaken current routing
        - Encourage exploration of different mind combinations
    """
    gradient = reward * activation * query_embedding.T
    mind_params += learning_rate * gradient
```

---

## Integration with KV Cache Memory

### Sparse Activation Strategy

Not all 68 minds need active KV caches. The Assembler determines which minds to materialize:

```python
def select_active_caches(activation: Tensor, k: int = 5) -> List[str]:
    """
    Select top-k minds for KV cache loading based on activation scores.

    Args:
        activation: Mind activation scores (68,)
        k: Number of minds to materialize

    Returns:
        List of mind IDs to load
    """
    top_k_indices = torch.topk(activation, k).indices
    return [MIND_IDS[i] for i in top_k_indices]
```

### Tiered Memory Architecture

```
                    MEMORY TIERS
                    ============

    +------------------+
    | HOT POOL (RAM)   |  <-- Top 5-10 most frequently activated minds
    | ~2GB             |      Instant access, always ready
    +------------------+
            |
            v
    +------------------+
    | WARM POOL (SSD)  |  <-- Minds activated in current session
    | ~20GB            |      Fast load (<100ms)
    +------------------+
            |
            v
    +------------------+
    | COLD POOL (Disk) |  <-- All 68 minds' full KV caches
    | ~100GB           |      Background preloading on activation prediction
    +------------------+
```

### Cache Preloading

```python
async def preload_predicted_caches(query_embedding: Tensor, current_active: Set[str]):
    """
    Predict which minds will be needed next and preload their caches.

    Uses:
    - Query embedding similarity to predict domain shift
    - Interaction matrix to predict likely co-activations
    - Historical patterns from session
    """
    predicted = predict_next_activations(query_embedding, current_active)
    for mind_id in predicted:
        if mind_id not in current_active:
            await async_preload_cache(mind_id)
```

---

## The Assembler Mind

Within the Mind-Matrix, a special meta-mind called "The Assembler" serves as the routing orchestrator:

```json
{
  "id": "the-assembler",
  "name": "The Assembler",
  "domain": ["Meta-Facilitation", "Multi-Perspective Synthesis", "Dialogue"],
  "era": "meta",
  "teaching_style": "convening",
  "expected_signals": {
    "primary_zone": "synthesis",
    "characteristics": [
      "mind_selection",
      "tension_identification",
      "productive_dialogue",
      "synthesis_without_consensus"
    ]
  }
}
```

### Assembler Responsibilities

1. **Mind Selection**: Determine which minds are relevant to the current query
2. **Tension Identification**: Recognize productive disagreements between minds
3. **Dialogue Orchestration**: Structure the interaction between multiple perspectives
4. **Synthesis**: Integrate diverse viewpoints without forcing artificial consensus

---

## Merge Strategies

The Mind-Matrix supports multiple strategies for combining activated minds:

### 1. Concatenate
Stack mind identities sequentially in the system prompt:
```
You are a synthesis of multiple perspectives:
## Claude Shannon
[Shannon's essence]
---
## Norbert Wiener
[Wiener's essence]
---
Integrate these perspectives in your responses.
```

### 2. Weighted
Explicit percentage blend based on activation scores:
```
You are a weighted synthesis:
- 60% Claude Shannon: information-theoretic analysis
- 40% Norbert Wiener: cybernetic systems thinking
```

### 3. Dialogue
Frame as internal voices that discuss before responding:
```
You contain multiple voices that inform your thinking:
- SHANNON: examines through information theory
- WIENER: examines through feedback systems

Before responding, let each voice speak. Then synthesize.
```

### 4. Intersection
Find common ground between minds:
```
You embody the intersection of Shannon and Wiener.

What they share:
- Mathematical rigor
- Systems perspective
- Communication focus

Where they diverge:
- Shannon: discrete symbols, channel capacity
- Wiener: continuous control, feedback
```

### 5. Conditional
Context-based switching:
```
When the topic involves information encoding: Lead with Shannon
When the topic involves feedback systems: Lead with Wiener
When unclear: Synthesize both perspectives
```

---

## Future Extensions

### 1. Meta-Learning for Routing

Learn to learn optimal routing strategies:

```python
class MetaAssembler(nn.Module):
    """
    Meta-learning layer that adapts routing strategy based on:
    - Query type distribution
    - Historical success patterns
    - User preference signals
    """
    def __init__(self):
        self.routing_strategy = nn.LSTM(32, 64)  # Learns routing patterns
        self.strategy_head = nn.Linear(64, 68)    # Outputs mind weights

    def forward(self, query_sequence):
        # Learn from sequence of queries to adapt routing
        hidden = self.routing_strategy(query_sequence)
        return self.strategy_head(hidden[-1])
```

### 2. Dynamic Mind Creation

Generate new mind configurations by interpolating in parameter space:

```python
def create_interpolated_mind(mind_a: str, mind_b: str, alpha: float = 0.5) -> Tensor:
    """
    Create a new mind by linear interpolation between two existing minds.

    Example: Create a "Feynman-Shannon" hybrid
        interpolated = 0.6 * feynman_vector + 0.4 * shannon_vector
    """
    vec_a = get_mind_vector(mind_a)
    vec_b = get_mind_vector(mind_b)
    return alpha * vec_a + (1 - alpha) * vec_b
```

### 3. Cross-Session Learning

Persist routing improvements across sessions:

```python
class SessionMemory:
    """
    Maintain routing improvements across sessions.

    Stores:
    - Successful query-routing pairs
    - Mind activation patterns that led to high DA
    - User preference signals
    """
    def save_session(self, routing_history: List[RoutingEvent]):
        # Aggregate successful patterns
        successful = [e for e in routing_history if e.reward > threshold]
        self.pattern_db.update(successful)

    def load_priors(self) -> Tensor:
        # Return learned routing biases
        return self.pattern_db.get_priors()
```

### 4. Attention-Based Routing

Replace softmax routing with transformer-style attention:

```python
class AttentionRouter(nn.Module):
    """
    Use multi-head attention for more expressive routing.

    Benefits:
    - Can attend to multiple mind aspects simultaneously
    - Learns complex query-mind relationships
    - Captures higher-order interactions
    """
    def __init__(self, d_query=32, d_mind=32, n_heads=4):
        self.attention = nn.MultiheadAttention(d_query, n_heads)

    def forward(self, query, mind_params):
        # Query attends to all minds
        attended, weights = self.attention(query, mind_params, mind_params)
        return weights  # Mind activation pattern
```

---

## Experimental Validation

### Hypothesis

> Different minds produce measurably different neurotransmitter signal patterns. If minds are mere prompt engineering, signals should be indistinguishable. If minds represent genuine cognitive configurations, signals should diverge.

### Ablation Protocol

The Mind-Matrix architecture is validated through systematic ablation experiments:

1. **Single-Mind Baseline**: Run identical prompts through individual minds, measure signal variance
2. **Multi-Mind Comparison**: Compare signal patterns across 5+ minds on same prompts
3. **Routing Effectiveness**: Compare Assembler-routed responses to random routing
4. **Interaction Effects**: Measure signal changes when minds with high |M[i,j]| are co-activated

### Success Criteria

- **Cosine dissimilarity > 0.1**: Minds should differ by at least 10% in signal space
- **Significant pairs >= 50%**: At least half of mind pairs should show statistically significant differences (p < 0.05)
- **Routing improvement**: Assembler routing should achieve 20%+ higher DA than random routing

---

## References

### Internal Documentation

- `/docs/architecture.md` - Core Socratic Tuner architecture
- `/docs/THE_SOCRATIC_METHOD.md` - Philosophical foundations
- `/src/lib/socratic/mind-merge.js` - Merge strategy implementations
- `/src/lib/experiments/mind-ablation.js` - Ablation experiment framework
- `/minds/index.json` - Complete mind registry (68 minds)

### Theoretical Foundations

- Shannon, C. (1948). A Mathematical Theory of Communication
- Wiener, N. (1948). Cybernetics: Control and Communication in the Animal and the Machine
- Minsky, M. (1986). The Society of Mind
- Friston, K. (2010). The free-energy principle: a unified brain theory?

---

## Appendix A: Complete Mind List

As of v2.1.0, the Mind-Matrix includes 68 minds across the following categories:

**Foundational AI/ML**: Hinton, LeCun, Bengio, Sutskever, Karpathy, Ng, Touvron, Hu, Hassabis, Li
**Systems & Engineering**: Torvalds, Thompson (Ken), Ritchie, Bellard, Carmack, Muratori, Acton, Gregg, Thompson (Martin), Lattner, Stroustrup
**Theoretical CS**: Turing, Shannon, McCarthy, Von Neumann, Godel, Knuth, Hopper
**Neuroscience**: Kandel, Hebb, Cajal, Hasselmo, Sejnowski
**Physics**: Einstein, Feynman, Curie, Tesla, Oppenheimer
**Philosophy**: Socrates, Dennett, Hofstadter, Kuhn, Bakhtin
**Cybernetics**: Wiener, McCulloch, Friston, Marr
**Education**: Freire, Feynman, Karpathy
**Design**: Alexander, Fuller, Jobs, da Vinci
**Meta**: The Assembler, Llama Collective

---

## Appendix B: Implementation Checklist

- [ ] Mind vector initialization from `minds/index.json`
- [ ] Interaction matrix initialization (start sparse, learn density)
- [ ] Query embedding model (domain + style detection)
- [ ] Softmax routing with temperature annealing
- [ ] KV cache tiering system
- [ ] Neurotransmitter reward extraction
- [ ] Gradient updates for routing parameters
- [ ] Ablation experiment framework
- [ ] Merge strategy implementations
- [ ] Meta-learning extensions

---

*Document Version: 1.0.0*
*Last Updated: 2026-01-24*
*Socratic Tuner Project*
