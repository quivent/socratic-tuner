# Identity Model: Build and Usage Guide

## Part 1: How to Build the Model

### Architecture Summary

```
Total Parameters: ~41K
├── Concept Embeddings:  32,768  (1024 × 32)
├── Identity Layer 1:     3,072  (Q,K,V over 32 dims)
├── Identity Layer 2:     3,072  (Q,K,V over 32 dims)
└── Output Projection:    2,048  (32 → 64)
```

### Step 1: Define the Concept Vocabulary

Create a vocabulary of ~1,024 semantic concepts.

**Categories:**

```
COGNITIVE_STYLE (32 concepts):
  ANALYTICAL, INTUITIVE, QUESTIONING, DECLARATIVE,
  EMPIRICAL, THEORETICAL, CONCRETE, ABSTRACT,
  REDUCTIONIST, HOLISTIC, BUILDER, THEORIST, ...

DOMAIN_PHYSICS (48 concepts):
  QUANTUM, RELATIVITY, THERMODYNAMICS, MECHANICS,
  ELECTROMAGNETISM, OPTICS, PARTICLE, COSMOLOGY, ...

DOMAIN_MATHEMATICS (48 concepts):
  ALGEBRA, CALCULUS, TOPOLOGY, NUMBER_THEORY,
  PROOF, THEOREM, CONJECTURE, AXIOM, ...

DOMAIN_COMPUTER_SCIENCE (64 concepts):
  ALGORITHM, COMPLEXITY, DATA_STRUCTURE, RECURSION,
  GRAPH, TREE, HASH, SORT, SEARCH, ...

DOMAIN_AI_ML (64 concepts):
  NEURAL_NETWORK, TRANSFORMER, ATTENTION, GRADIENT,
  BACKPROP, LOSS, OPTIMIZER, EMBEDDING, ...

DOMAIN_PHILOSOPHY (48 concepts):
  EPISTEMOLOGY, ONTOLOGY, ETHICS, LOGIC,
  CONSCIOUSNESS, FREE_WILL, CAUSATION, ...

QUERY_TYPES (32 concepts):
  WHY_QUESTION, HOW_QUESTION, WHAT_QUESTION,
  EXPLANATION_REQUEST, COMPARISON_REQUEST, ...

REASONING_PATTERNS (48 concepts):
  DEDUCTION, INDUCTION, ABDUCTION, ANALOGY,
  DECOMPOSITION, SYNTHESIS, ABSTRACTION, ...

... (continue to ~1024)
```

**Implementation:**

```rust
// concepts.rs
pub const NUM_CONCEPTS: usize = 1024;
pub const IDENTITY_DIM: usize = 32;

pub type ConceptId = u16;  // 0..1023

pub struct ConceptVocabulary {
    names: [&'static str; NUM_CONCEPTS],
    categories: [ConceptCategory; NUM_CONCEPTS],
}

pub enum ConceptCategory {
    CognitiveStyle,
    DomainPhysics,
    DomainMath,
    DomainCS,
    DomainAI,
    DomainPhilosophy,
    QueryType,
    ReasoningPattern,
    // ...
}
```

### Step 2: Build the Concept Tokenizer

Maps text → concept IDs.

**Option A: Rule-based (fast, interpretable)**

```rust
pub struct ConceptTokenizer {
    keyword_map: HashMap<String, Vec<ConceptId>>,
    phrase_patterns: Vec<(Regex, ConceptId)>,
}

impl ConceptTokenizer {
    pub fn tokenize(&self, text: &str) -> Vec<ConceptId> {
        let mut concepts = Vec::new();
        let lower = text.to_lowercase();

        // Keyword matching
        for (keyword, concept_ids) in &self.keyword_map {
            if lower.contains(keyword) {
                concepts.extend(concept_ids);
            }
        }

        // Pattern matching (e.g., "why" at start → WHY_QUESTION)
        for (pattern, concept_id) in &self.phrase_patterns {
            if pattern.is_match(&lower) {
                concepts.push(*concept_id);
            }
        }

        concepts.sort();
        concepts.dedup();
        concepts
    }
}
```

**Option B: Learned (more accurate, requires training)**

```rust
pub struct LearnedConceptTokenizer {
    // Small transformer that predicts concept activations
    encoder: MiniTransformer,  // ~100K params, separate from identity model
}

impl LearnedConceptTokenizer {
    pub fn tokenize(&self, text: &str) -> Vec<(ConceptId, f32)> {
        let hidden = self.encoder.encode(text);
        let logits = self.encoder.predict_concepts(hidden);

        // Return concepts with activation > threshold
        logits.iter()
            .enumerate()
            .filter(|(_, &score)| score > 0.5)
            .map(|(id, &score)| (id as ConceptId, score))
            .collect()
    }
}
```

### Step 3: Initialize the Identity Model

```rust
pub struct IdentityModel {
    // Concept embeddings: 1024 × 32
    concept_embeddings: [[f32; IDENTITY_DIM]; NUM_CONCEPTS],

    // Layer 1: Self-attention over identity dimensions
    layer1_wq: [[f32; IDENTITY_DIM]; IDENTITY_DIM],  // 32×32
    layer1_wk: [[f32; IDENTITY_DIM]; IDENTITY_DIM],  // 32×32
    layer1_wv: [[f32; IDENTITY_DIM]; IDENTITY_DIM],  // 32×32

    // Layer 2: Self-attention over identity dimensions
    layer2_wq: [[f32; IDENTITY_DIM]; IDENTITY_DIM],
    layer2_wk: [[f32; IDENTITY_DIM]; IDENTITY_DIM],
    layer2_wv: [[f32; IDENTITY_DIM]; IDENTITY_DIM],

    // Output projection: 32 → steering_dim
    w_out: [[f32; IDENTITY_DIM]; STEERING_DIM],  // 64×32
}

impl IdentityModel {
    pub fn new() -> Self {
        Self {
            // Xavier initialization
            concept_embeddings: xavier_init(NUM_CONCEPTS, IDENTITY_DIM),
            layer1_wq: xavier_init(IDENTITY_DIM, IDENTITY_DIM),
            layer1_wk: xavier_init(IDENTITY_DIM, IDENTITY_DIM),
            layer1_wv: xavier_init(IDENTITY_DIM, IDENTITY_DIM),
            layer2_wq: xavier_init(IDENTITY_DIM, IDENTITY_DIM),
            layer2_wk: xavier_init(IDENTITY_DIM, IDENTITY_DIM),
            layer2_wv: xavier_init(IDENTITY_DIM, IDENTITY_DIM),
            w_out: xavier_init(STEERING_DIM, IDENTITY_DIM),
        }
    }
}
```

### Step 4: Implement Forward Pass

```rust
impl IdentityModel {
    pub fn forward(&self, concept_ids: &[ConceptId]) -> [f32; STEERING_DIM] {
        // Step 1: Aggregate concept embeddings
        let mut identity = [0.0f32; IDENTITY_DIM];
        for &cid in concept_ids {
            for i in 0..IDENTITY_DIM {
                identity[i] += self.concept_embeddings[cid as usize][i];
            }
        }
        // Normalize
        let norm: f32 = identity.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for i in 0..IDENTITY_DIM {
                identity[i] /= norm;
            }
        }

        // Step 2: Layer 1 self-attention
        let identity = self.self_attention(&identity,
            &self.layer1_wq, &self.layer1_wk, &self.layer1_wv);

        // Step 3: Layer 2 self-attention
        let identity = self.self_attention(&identity,
            &self.layer2_wq, &self.layer2_wk, &self.layer2_wv);

        // Step 4: Project to steering dimension
        let mut steering = [0.0f32; STEERING_DIM];
        for i in 0..STEERING_DIM {
            for j in 0..IDENTITY_DIM {
                steering[i] += self.w_out[i][j] * identity[j];
            }
        }

        steering
    }

    fn self_attention(
        &self,
        x: &[f32; IDENTITY_DIM],
        wq: &[[f32; IDENTITY_DIM]; IDENTITY_DIM],
        wk: &[[f32; IDENTITY_DIM]; IDENTITY_DIM],
        wv: &[[f32; IDENTITY_DIM]; IDENTITY_DIM],
    ) -> [f32; IDENTITY_DIM] {
        // Q = Wq · x
        let q = matmul_vec(wq, x);
        // K = Wk · x
        let k = matmul_vec(wk, x);
        // V = Wv · x
        let v = matmul_vec(wv, x);

        // Attention = softmax(Q · K^T / √32) · V
        // Since x is a single vector, this simplifies to:
        // attention_score = dot(q, k) / sqrt(32)
        // output = softmax([attention_score]) · v = v (single element)

        // For dimension-wise attention (each dim attends to others):
        let mut output = [0.0f32; IDENTITY_DIM];
        let scale = (IDENTITY_DIM as f32).sqrt();

        for i in 0..IDENTITY_DIM {
            let mut attn_sum = 0.0f32;
            let mut weighted_sum = 0.0f32;

            for j in 0..IDENTITY_DIM {
                let score = (q[i] * k[j]) / scale;
                let attn = score.exp();
                attn_sum += attn;
                weighted_sum += attn * v[j];
            }

            output[i] = weighted_sum / attn_sum;
        }

        output
    }
}
```

### Step 5: Save/Load Model

```rust
impl IdentityModel {
    pub fn save(&self, path: &str) -> Result<(), Error> {
        // Flatten all parameters to single buffer
        let mut params = Vec::with_capacity(40960);

        // Concept embeddings
        for emb in &self.concept_embeddings {
            params.extend_from_slice(emb);
        }

        // Layer weights...
        // (serialize all weights)

        // Save as binary or safetensors
        std::fs::write(path, bytemuck::cast_slice(&params))?;
        Ok(())
    }

    pub fn load(path: &str) -> Result<Self, Error> {
        let data = std::fs::read(path)?;
        let params: &[f32] = bytemuck::cast_slice(&data);

        // Reconstruct model from flat params
        // ...
    }
}
```

---

## Part 2: How to Use the Model

### The Model Depends On

1. **Frozen Base LLM** - The substrate being steered (Llama 3.3, etc.)
2. **Concept Tokenizer** - Maps text to concept IDs
3. **Injection Mechanism** - How steering vector enters base LLM

### Usage Flow

```
┌─────────────────────────────────────────────────────────────────────┐
│                         INFERENCE PIPELINE                          │
│                                                                     │
│  Input: "Why does entropy always increase?"                         │
│                                                                     │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ 1. CONCEPT TOKENIZATION                                      │   │
│  │    text → [WHY_QUESTION, ENTROPY, TEMPORAL, THERMODYNAMICS] │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ 2. IDENTITY MODEL FORWARD PASS                    (41K params)│   │
│  │    concept_ids → identity[32] → layers → steering[64]        │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ 3. STEERING INJECTION                                        │   │
│  │    base_llm.inject_steering(steering, layer=12)             │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │ 4. BASE LLM GENERATION                          (frozen, 70B)│   │
│  │    generate(prompt, max_tokens=512)                          │   │
│  └─────────────────────────────────────────────────────────────┘   │
│                              │                                      │
│                              ▼                                      │
│  Output: "Entropy increases due to the statistical nature of..."   │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Steering Injection Methods

**Method A: Residual Addition**

```python
# At layer L, add steering to residual stream
def inject_steering(hidden_states, steering, layer_idx, injection_layer=12):
    if layer_idx == injection_layer:
        # Expand steering to match hidden dimension if needed
        if steering.shape[-1] != hidden_states.shape[-1]:
            steering = projection(steering)  # 64 → 4096

        # Add to residual
        hidden_states = hidden_states + alpha * steering

    return hidden_states
```

**Method B: Attention Bias**

```python
# Modify attention pattern based on steering
def inject_steering_attention(attn_weights, steering):
    # Steering controls which positions attend more strongly
    bias = steering_to_bias(steering)  # 64 → (seq_len, seq_len)
    attn_weights = attn_weights + bias
    return attn_weights
```

**Method C: LoRA-style**

```python
# Steering generates low-rank weight updates
def inject_steering_lora(layer, steering):
    # A is fixed, B generated from steering
    B = steering_to_B(steering)  # 64 → (d, r)
    A = layer.lora_A             # fixed (r, d)

    delta_W = B @ A
    layer.weight = layer.base_weight + delta_W
```

### Integration Code

```rust
// main.rs
use identity_model::{IdentityModel, ConceptTokenizer};
use llm_backend::FrozenLLM;

fn main() {
    // Load components
    let tokenizer = ConceptTokenizer::load("concepts.json");
    let identity_model = IdentityModel::load("identity_41k.bin");
    let base_llm = FrozenLLM::load("llama-3.3-70b");

    // Process query
    let query = "Why does entropy always increase?";

    // Step 1: Concept tokenize
    let concepts = tokenizer.tokenize(query);

    // Step 2: Get steering vector
    let steering = identity_model.forward(&concepts);

    // Step 3: Inject and generate
    base_llm.set_steering(steering, injection_layer: 12);
    let response = base_llm.generate(query, max_tokens: 512);

    println!("{}", response);
}
```

### API Design

```rust
pub struct CognitionEngine {
    concept_tokenizer: ConceptTokenizer,
    identity_model: IdentityModel,
    base_llm: Box<dyn LLMBackend>,
    injection_config: InjectionConfig,
}

impl CognitionEngine {
    pub fn respond(&self, query: &str) -> String {
        let concepts = self.concept_tokenizer.tokenize(query);
        let steering = self.identity_model.forward(&concepts);

        self.base_llm.with_steering(steering, &self.injection_config, |llm| {
            llm.generate(query)
        })
    }

    pub fn respond_with_identity(&self, query: &str, identity: [f32; 32]) -> String {
        // Allow direct identity vector specification
        let steering = self.identity_model.forward_from_identity(&identity);

        self.base_llm.with_steering(steering, &self.injection_config, |llm| {
            llm.generate(query)
        })
    }
}
```

---

## Part 3: Training Data Strategy

### The Question

Do we use pre-training data, or train from scratch via interaction?

### Option 1: No Pre-training (Pure Interaction Learning)

**How it works:**
- Initialize all 41K params randomly (Xavier)
- Deploy with frozen base LLM
- Learn from DA signals during actual use

**Training signal:**
```
DA = quality_score(response)  # Human rating, heuristic, or model-based

If DA > threshold:
    θ += lr * DA * ∇log(π(steering|query))  # REINFORCE
```

**Pros:**
- No labeled data needed
- Learns from actual deployment distribution
- Adapts to specific use patterns

**Cons:**
- Cold start: random steering initially (poor responses)
- Slow convergence (needs many interactions)
- Exploration-exploitation tradeoff

**Verdict:** Not recommended as sole approach.

---

### Option 2: Pre-train on Labeled Examples

**How it works:**
- Collect dataset: (query, good_response, bad_response)
- Learn concept→steering mappings that produce good responses

**Data sources:**
- Existing instruction-following datasets (Alpaca, ShareGPT, etc.)
- Filtered by quality scores
- Labeled with concept annotations (automatic or manual)

**Training:**
```
For each (query, good_response, bad_response):
    concepts = tokenize(query)
    steering = identity_model(concepts)

    # Contrastive loss
    good_score = base_llm.likelihood(good_response | query, steering)
    bad_score = base_llm.likelihood(bad_response | query, steering)
    loss = -log(sigmoid(good_score - bad_score))

    # Update identity model
    backprop(loss)
```

**Pros:**
- Fast convergence
- Good initial performance
- Can leverage existing datasets

**Cons:**
- Need labeled data
- May not match deployment distribution
- Base LLM already trained on similar data

**Verdict:** Good for bootstrapping, but not sufficient alone.

---

### Option 3: Distill from the Minds (Recommended Initial Approach)

**How it works:**
- Use the 68 mind priming conversations as training data
- Each mind exemplifies a region of identity space
- Learn what steering vectors produce what cognitive styles

**Data:**
```
Feynman-style responses  → identity region A
Shannon-style responses  → identity region B
Socrates-style responses → identity region C
...
```

**Training:**
```
For each mind M with priming conversations:
    For each (prompt, response) in M.conversations:
        concepts = tokenize(prompt)
        steering = identity_model(concepts)

        # Target: steering should produce M-like response
        target_identity = M.learned_identity_vector  # From previous work

        loss = ||steering - project(target_identity)||²
        backprop(loss)
```

**After training:**
- The minds disappear as named entities
- What remains: learned geometry mapping concepts → steering
- The 68 minds become 68 anchor points that shaped the manifold

**Pros:**
- We already have this data (from KV cache priming work)
- Clear supervision signal
- Produces interpretable identity space

**Cons:**
- Limited to 68 styles (but they span the space)
- Need to bridge from mind vectors to steering vectors

**Verdict:** Best starting point. Use minds to discover the geometry, then generalize.

---

### Option 4: Self-supervised Discovery

**How it works:**
- Probe the base LLM to find steering directions
- No external data needed
- Discover what the LLM can already do

**Method:**
```
1. Generate random steering vectors
2. For each steering, generate responses to test prompts
3. Cluster responses by style/quality
4. Learn which steering regions produce which behaviors

# Or: activation analysis
1. Run diverse prompts through base LLM
2. Extract activations at injection layer
3. PCA/clustering to find natural directions
4. Map directions to interpretable concepts
```

**Pros:**
- No external data
- Discovers what base LLM naturally supports
- May find novel steering directions

**Cons:**
- Expensive (many forward passes)
- May not find all useful directions
- Harder to interpret

**Verdict:** Good for discovery, but combine with Option 3.

---

### Recommended Training Pipeline

```
┌─────────────────────────────────────────────────────────────────────┐
│                      TRAINING PIPELINE                              │
│                                                                     │
│  PHASE 1: MIND DISTILLATION (offline)                              │
│  ───────────────────────────────────────                           │
│  - Use 68 mind priming conversations                                │
│  - Learn concept → identity mappings                               │
│  - Anchor the identity space geometry                               │
│  - Result: ~80% of final performance                               │
│                                                                     │
│  PHASE 2: INSTRUCTION TUNING (offline)                             │
│  ───────────────────────────────────────                           │
│  - Fine-tune on instruction-following data                          │
│  - Contrastive learning (good vs bad responses)                    │
│  - Expand coverage beyond the 68 minds                             │
│  - Result: ~95% of final performance                               │
│                                                                     │
│  PHASE 3: ONLINE LEARNING (deployment)                             │
│  ───────────────────────────────────────                           │
│  - Continuous learning from DA signals                              │
│  - Adapt to actual usage patterns                                   │
│  - Low learning rate (don't forget Phase 1-2)                      │
│  - Result: Continuous improvement                                   │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Data Requirements

| Phase | Data Needed | Size | Source |
|-------|-------------|------|--------|
| Phase 1 | Mind conversations | 68 × ~50 turns | Already have (priming data) |
| Phase 2 | Instruction pairs | 10K-100K | Public datasets + curation |
| Phase 3 | User interactions | Ongoing | Deployment feedback |

### Summary: Pre-training Decision

**Yes, use pre-training data.**

Specifically:
1. **Primary:** Distill from the 68 minds (we have this data)
2. **Secondary:** Instruction-tuning on curated examples
3. **Tertiary:** Continuous online learning

The minds were never the point. They were training data to discover identity space. After Phase 1, Feynman and Shannon disappear. What remains is the learned geometry that maps concepts to cognitive steering.

---

## Appendix: Training Code Sketch

```rust
impl IdentityModel {
    pub fn train_step(
        &mut self,
        concepts: &[ConceptId],
        target_steering: &[f32; STEERING_DIM],
        learning_rate: f32,
    ) -> f32 {
        // Forward pass (with gradient tracking)
        let steering = self.forward_with_grad(concepts);

        // MSE loss
        let mut loss = 0.0f32;
        for i in 0..STEERING_DIM {
            let diff = steering[i] - target_steering[i];
            loss += diff * diff;
        }
        loss /= STEERING_DIM as f32;

        // Backward pass (simplified - real impl needs autograd)
        let grad = self.backward(concepts, &steering, target_steering);

        // Update params
        self.apply_gradients(&grad, learning_rate);

        loss
    }
}

// Training loop
fn train_phase1(model: &mut IdentityModel, minds: &[MindData]) {
    for epoch in 0..100 {
        for mind in minds {
            for (prompt, _response) in &mind.conversations {
                let concepts = tokenize(prompt);
                let target = mind.identity_vector; // From previous work
                let target_steering = project_to_steering(&target);

                let loss = model.train_step(&concepts, &target_steering, 0.001);
            }
        }
    }
}
```
