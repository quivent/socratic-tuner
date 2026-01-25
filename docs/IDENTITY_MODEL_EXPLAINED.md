# The Identity Model: A Natural Language Explanation

## What It Is

The Identity Model is a small neural network (approximately 41,000 parameters) that controls how a large language model thinks. It does not generate text itself. Instead, it produces a "steering signal" that shapes the cognitive style of a separate, much larger language model.

Think of it this way: a large language model like Llama knows how to write. The Identity Model tells it *how to think while writing*—whether to be analytical or intuitive, questioning or declarative, concrete or abstract, focused on physics or philosophy.

The model is trained by distilling the cognitive patterns of many different thinkers into a continuous space. After training, individual identities disappear. What remains is a learned geometry where any point represents a coherent way of thinking.

---

## What the Input Is

The input is natural language—a question, a prompt, a problem to solve.

Before reaching the Identity Model, this text passes through a concept tokenizer. Unlike traditional tokenizers that break text into arbitrary pieces ("entropy" → "ent" + "ropy"), the concept tokenizer identifies semantic units ("entropy" → ENTROPY, a meaningful concept).

The concept tokenizer recognizes approximately 1,024 concepts spanning:
- Cognitive styles (analytical, questioning, concrete, holistic)
- Domains (physics, mathematics, philosophy, engineering)
- Query types (why-questions, how-questions, comparisons)
- Reasoning patterns (deduction, analogy, decomposition)

A single prompt typically activates 3-10 concepts. The prompt "Why does entropy always increase?" might activate: WHY_QUESTION, ENTROPY, TEMPORAL, THERMODYNAMICS, CAUSATION.

---

## What It Does

The Identity Model transforms concepts into a steering signal through three stages.

**Stage 1: Concept to Identity**

Each concept has a learned position in a 32-dimensional identity space. When multiple concepts are activated, their positions are combined (summed and normalized) to produce a single 32-dimensional identity vector.

This identity vector represents "what kind of thinking this prompt calls for." A physics question lands in a different region than a philosophy question. A "why" question lands in a different region than a "how to" question.

**Stage 2: Identity Refinement**

The identity vector passes through two layers of self-attention. These layers allow the 32 dimensions to interact with each other.

The first layer captures direct interactions: "If physics is active AND questioning is active, boost the explanatory dimension."

The second layer captures higher-order interactions: "If explanatory mode is active AND the topic is temporal, shift toward narrative pedagogy."

These interactions were learned during training. They encode patterns like: analytical thinking pairs well with formal domains; questioning pairs well with philosophical topics; concrete thinking pairs well with engineering problems.

**Stage 3: Identity to Steering**

The refined identity vector (still 32 dimensions) is projected into a 64-dimensional steering vector. This steering vector is sized to interface with the base language model.

The projection learns which identity configurations produce which effects on the base model's behavior.

---

## What the Output Is

The output is a steering vector: 64 numbers that encode a cognitive configuration.

This vector does not contain words or tokens. It contains a direction in the base model's activation space that, when injected, shifts the model's behavior toward a particular cognitive style.

The steering vector is not interpretable on its own. Its meaning emerges only when applied to the base model.

---

## How It Enhances

The Identity Model enhances a frozen base language model without modifying the base model's weights.

The base model (Llama 70B, for example) has 70 billion parameters trained on trillions of tokens. It knows language, facts, and patterns. But it responds in a generic way—averaging across all the styles present in its training data.

The Identity Model adds 41,000 parameters that control which cognitive style the base model expresses. It's like the difference between an actor who knows many characters and the director who tells the actor which character to play in this scene.

The enhancement works through steering injection. At a specific layer in the base model (typically an early-to-middle layer), the steering vector is added to the residual stream. This small perturbation cascades through subsequent layers, shifting the model's behavior throughout the rest of generation.

The effect is subtle but pervasive. The base model doesn't suddenly become a different model. It becomes the same model thinking in a different mode—more questioning, more analytical, more concrete, more focused on a particular domain.

---

## How It's Used

**Step 1: Receive a prompt**

The user provides natural language input: a question, a problem, a request.

**Step 2: Extract concepts**

The concept tokenizer identifies which semantic concepts are present in the prompt. This is fast—pattern matching and keyword recognition, not neural network inference.

**Step 3: Compute identity**

The Identity Model runs a forward pass. Concept embeddings are looked up, summed, passed through two attention layers, and projected to a steering vector. This takes milliseconds on a CPU.

**Step 4: Inject steering**

The steering vector is provided to the base model's inference engine. At the designated injection layer, the steering vector is added to the hidden state.

**Step 5: Generate response**

The base model generates a response as usual, but its behavior has been shifted by the steering. The response reflects the cognitive style encoded in the identity vector.

**Step 6: (Optional) Learn from feedback**

If quality feedback is available (human rating, automated evaluation, or a dopamine-analog signal), the Identity Model's parameters can be updated to strengthen or weaken the association between those concepts and that steering direction.

---

## What It's Used With

The Identity Model is not standalone. It requires:

**A Frozen Base Language Model**

Any large language model that supports activation injection can serve as the base. The base model provides linguistic competence—grammar, vocabulary, world knowledge, reasoning patterns. The Identity Model provides cognitive direction.

Candidates include:
- Llama 3.3 70B (open weights, strong capability)
- Mistral Large (efficient, capable)
- Any model with accessible intermediate activations

The base model's weights are never modified. It remains frozen throughout.

**A Concept Tokenizer**

The tokenizer maps natural language to concept IDs. This can be:
- Rule-based: keyword and pattern matching (fast, interpretable, limited)
- Learned: a small encoder network (more accurate, requires training)

The tokenizer is separate from the Identity Model and can be improved independently.

**An Injection Mechanism**

The infrastructure to inject the steering vector into the base model's forward pass. This requires:
- Access to intermediate activations (not just input/output)
- The ability to add vectors to the residual stream
- Knowledge of which layer to inject at (determined empirically)

Modern inference frameworks (vLLM, llama.cpp, MLX) support this with minor modifications.

**A Training Pipeline (for initial training)**

To train the Identity Model, you need:
- Training data: prompts paired with quality signals
- A way to compute gradients through the steering injection
- The frozen base model (for computing response quality)

After training, only inference is needed. The training pipeline can be discarded.

---

## The Complete System

```
User writes: "Why does entropy always increase?"
                            │
                            ▼
              ┌─────────────────────────┐
              │    Concept Tokenizer    │
              │  (pattern matching)     │
              └─────────────────────────┘
                            │
                  concept IDs: [47, 203, 89]
                            │
                            ▼
              ┌─────────────────────────┐
              │     Identity Model      │
              │     (41K parameters)    │
              │                         │
              │  concepts → identity    │
              │  identity → refined     │
              │  refined → steering     │
              └─────────────────────────┘
                            │
                   steering vector [64]
                            │
                            ▼
              ┌─────────────────────────┐
              │   Frozen Base Model     │
              │   (70B parameters)      │
              │                         │
              │  steering injected      │
              │  at layer 12            │
              │                         │
              │  generates response     │
              └─────────────────────────┘
                            │
                            ▼
Response: "Entropy increases because of the statistical
nature of thermodynamic systems. Consider a box of gas..."
```

---

## Why This Architecture

**Why separate the Identity Model from the base model?**

The base model is huge (70 billion parameters) and expensive to train. The Identity Model is tiny (41 thousand parameters) and cheap to train. By separating them, we can:
- Experiment with cognitive styles without retraining the base
- Update the Identity Model continuously from feedback
- Apply the same Identity Model to different base models
- Keep the base model frozen and auditable

**Why 32 dimensions?**

Enough to capture meaningful variation in cognitive style. Too few and distinct thinking modes collapse together. Too many and the space becomes sparse, requiring more training data to cover.

32 dimensions can represent:
- 5-7 cognitive style axes (questioning/declarative, concrete/abstract, etc.)
- 20-25 domain indicators (physics, math, philosophy, etc.)

**Why 1,024 concepts?**

Enough to cover the semantic space of typical prompts. Language has far more words, but concepts are more fundamental. Most prompts can be characterized by 3-10 concepts from a vocabulary of 1,024.

**Why two attention layers?**

One layer captures pairwise interactions between dimensions. Two layers capture interactions between interactions. Empirically, two layers provide enough expressiveness without overfitting on limited training signal.

**Why 64-dimensional steering?**

Matched to the base model's internal representation. Too small and the steering lacks expressiveness. Too large and it becomes harder to learn a clean mapping from identity to steering.

---

## What It Is Not

**It is not a chatbot.** It does not generate responses. It shapes how another model generates responses.

**It is not fine-tuning.** The base model's weights are never changed. Steering injection is a runtime modification, not a training modification.

**It is not prompt engineering.** The steering operates on activations, not tokens. It affects the model's internal state, not its input.

**It is not a mixture of experts.** There are no separate expert models. There is one base model whose behavior is steered by a continuous identity vector.

**It is not retrieval-augmented generation.** Nothing is retrieved. The steering is computed from learned parameters, not looked up from a database.

---

## Summary

The Identity Model is a 41,000-parameter neural network that maps natural language prompts to cognitive steering vectors. These steering vectors are injected into a frozen base language model, shifting its behavior toward particular thinking styles without modifying its weights.

The model learns by distilling many cognitive patterns into a continuous 32-dimensional space. After training, individual source identities disappear. What remains is the geometry of thought—a learned manifold where every point represents a coherent way of thinking, and movement through the space smoothly transitions between cognitive styles.

Input: natural language prompt → concepts
Output: 64-dimensional steering vector
Enhancement: shapes base model's cognitive style
Used with: frozen large language model, concept tokenizer, injection mechanism

The result is a small, trainable module that controls the thinking style of a large, frozen model—separating "what the model knows" from "how the model thinks." 
