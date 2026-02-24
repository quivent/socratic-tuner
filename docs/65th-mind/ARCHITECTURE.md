# 65th Mind Architecture

## 1. The Idea

1,024 canonical questions, asked to every mind. Each mind's responses are scored, producing a 1,024-dimensional fingerprint. The questions are the coordinate system. The model never sees them.

A mind is a point in ℝ^1024. Dimension 47 means "score on question 47" — but the model only knows it as dimension 47. The semantic content of the questions is baked into the geometry of the space through the scoring process. Once R is built, the questions have done their job.

The 65th Mind, for any given prompt, is a new point in this space. The model that produces it takes a prompt and outputs a 1024-dim vector. That vector IS the 65th Mind's cognitive fingerprint: what it would score on each of the 1024 questions, if you asked.

The hardest part is choosing the 1024 questions.

---

## 2. The Response Matrix

### Definition

R ∈ ℝ^{1024 × 64}

- R[q, m] = score of mind m on question q, scalar in [0, 1]
- Rows: how all 64 minds answer one question
- Columns: how one mind answers all 1,024 questions
- A column is a mind's position in question-space
- A row is a question's discriminative profile across minds

### What a score means

R[q, m] measures how strongly, deeply, and competently mind m engages with question q. High = this mind has something real to say. Low = this mind has nothing to contribute.

### Scoring Mechanisms

Three options for translating a text response into a scalar in [0, 1]. The scoring method determines the geometry of the entire space.

**1. Comparative ranking (most robust)**

For each question, rank all 64 minds' responses from best to worst. Convert ranks to scores:

```
score = 1 - (rank - 1) / 63     # rank 1 → 1.0, rank 64 → 0.0
```

Eliminates absolute scale problems — if question 47 is inherently harder than question 48, ranking doesn't care. Every question produces the same score distribution (uniform).

Con: forces uniform marginals. A question where 60 minds genuinely score poorly and 4 score well still produces a uniform spread.

**2. LLM-as-judge**

Present each response to a judge LLM with a rubric:

```
Given the question: "{question}"
And this response: "{response}"

Rate on a scale of 0-10:
- Relevance (0-10): does this mind's expertise cover this question?
- Depth (0-10): how deeply does the response go?
- Quality (0-10): is the response actually good?
```

Normalize to [0, 1]. Run 3 independent judgments, average.

Scalable, captures absolute quality. Con: LLM judges have biases (verbosity, position). Needs calibration against human ratings.

**3. Hybrid: rank + judge (recommended)**

```
score = 0.5 × rank_score + 0.5 × judge_score
```

Rank handles calibration (no scale drift). Judge handles nuance (absolute quality differences). The hybrid provides both relative and absolute information per cell.

### Geometry

Each mind is a column vector R[:, m] ∈ ℝ^1024. The distance ||R[:, m1] - R[:, m2]|| tells you how differently two minds think. The direction of separation tells you what they disagree about — which dimensions (questions) create the most distance.

Shannon and Turing: close on information/computation questions, far on engineering/biology questions.
Feynman and Dirac: close on quantum mechanics, far on pedagogy and intuition.

This geometry is readable because every axis is a question.

### Rank

R has rank ≤ 64 (64 columns in ℝ^1024). The 64 minds span at most a 64-dimensional subspace. The remaining 960 dimensions are null — no known mind varies along them.

This is headroom, not waste:
1. 64 independent directions capture everything the known minds express
2. The 960 null dimensions become meaningful when new minds are added or the 65th Mind pushes into unexplored territory
3. 1,024 named axes provide interpretability that 64 abstract principal components cannot

Think of 1,024 thermometers in a building with 64 rooms. Many are correlated (same room). But when someone opens a window in one room, the correlations break and you need the extra sensors.

---

## 3. Question Design

### 3.1 Requirements

Each question must:
1. **Discriminate**: Different minds should score differently. A question all 64 minds answer equally is a wasted dimension.
2. **Stabilize**: The same mind should score consistently across sessions.
3. **Ground**: There must be a defensible score for each mind — human-ratable, not subjective noise.

Collectively, the 1,024 questions must span the cognitive space with no blind spots.

### 3.2 Atomic Questions

Every question is atomic — a single, irreducible probe into some aspect of cognition, knowledge, or style. Questions are not organized into categories, taxonomies, or hierarchies. Any structure among questions emerges from the data (from the correlation structure of R), not from design.

This matters because:
- Imposed categories constrain what the space can represent
- Categories create artificial boundaries between related questions
- The model doesn't know about categories, so they'd only affect question selection — and selection bias is the enemy of good coverage
- If natural clusters exist among questions, PCA on R will find them without our help

### 3.3 Orthogonality

Two questions are orthogonal when knowing a mind's score on one tells you nothing about its score on the other. Formally: corr(R[q1, :], R[q2, :]) ≈ 0 across the 64 minds.

With 64 minds, at most 64 questions can be perfectly orthogonal. The remaining 960 are correlated with the first 64 but provide finer measurement, robustness through redundancy, interpretability, and headroom.

### 3.4 The Hard Problem: Choosing Questions

This is the bottleneck. 1,024 questions that span the space of cognition without redundancy, with enough discrimination to separate 64 complex thinkers. No taxonomy to lean on. Each question must justify its dimension.

**Principles for question selection:**

1. **Maximum discrimination**: For candidate question q, compute the variance of R[q, :] across the 64 minds. Low variance = low discrimination = bad question.
2. **Minimum redundancy**: For candidate q, compute max correlation with all existing questions. High correlation = redundant = bad question.
3. **Probe independence**: Each question should probe ONE thing. "What is the physical meaning of entropy and how would you teach it?" probes two things. Split it.
4. **Stability**: Ask the same question to the same mind twice. If the score changes by more than 0.1, the question is too sensitive to generation noise.
5. **Groundability**: A human rater must be able to look at the response and assign a score without needing domain expertise in the question's subject. If scoring requires expert judgment in quantum physics, the question is ungradable at scale.

### 3.5 Question Generation Algorithm

**Step 1: Generate candidates (5,000+)**

Three sources, in parallel:

a) **Mine the minds.** For each of the 64 minds, extract claims and expertise from their system prompts. Generate questions that probe those specific areas. This guarantees coverage of every mind's strengths.

b) **Adversarial generation.** Ask an LLM: "Generate a question that would maximally distinguish Feynman from Dirac." Do this for every pair of minds likely to be confused. 64 × 63 / 2 = 2,016 pairs → 2,016+ adversarial questions.

c) **Open-ended probing.** Generate questions across every domain and cognitive style without reference to specific minds. These find dimensions nobody anticipated.

**Step 2: Score a sample**

Don't score all 5,000 × 64 = 320,000 pairs. Score a random sample:

```
For each candidate question:
  Score responses from 16 randomly selected minds (25% sample)
  Compute variance of scores across the 16 minds
  If variance < threshold: discard (non-discriminating)
```

Eliminates the obvious duds cheaply. Expect to keep ~2,000-3,000 questions.

**Step 3: Full scoring of survivors**

Score all surviving questions × 64 minds. Now you have a partial R matrix (say 2,500 × 64).

**Step 4: Greedy selection**

```
selected = []
candidates = sorted(questions, by=variance, descending)

while len(selected) < 1024:
    best = None
    best_score = -inf

    for q in candidates:
        max_corr = max(|corr(R[q,:], R[s,:])| for s in selected)
                   if selected else 0
        score = variance(R[q,:]) × (1 - max_corr)
        if score > best_score:
            best = q
            best_score = score

    selected.append(best)
    candidates.remove(best)
```

This greedily maximizes discrimination while minimizing redundancy. It is an approximation to D-optimal experimental design: maximize the determinant of the correlation matrix of the selected questions.

**Step 5: Validate**

```
R_final = R[selected, :]       # 1024 × 64
effective_rank = count(singular_values > threshold)
```

Target: effective rank ≥ 50 (out of max 64). If less, the questions are too correlated — replace the worst offenders and iterate from Step 4.

### 3.6 Question Maintenance

The question set is not frozen. Over time:
- Replace questions with low discriminative power (all minds score the same)
- Replace questions that are too correlated with others (redundant dimensions)
- Add questions that discriminate newly-added minds
- Track stability: if a mind's score on a question drifts across sessions, the question or the mind's system prompt needs work

When a question is replaced, the corresponding dimension of R changes meaning. The model must be retrained or fine-tuned on the updated R.

---

## 4. Model Architecture

### 4.1 The Core Computation

Given M ∈ ℝ^{64 × 1024} (the response matrix transposed — each row is a mind), the entire 65th Mind computation is:

```
w = softmax(M · q / √1024)     ∈ ℝ^64        # attention weights
v = M^T · w                     ∈ ℝ^1024       # the 65th Mind
```

Two matrix operations. q is a query vector in ℝ^1024, w is "how much of each mind", v is the result — a point in question-score space. Everything else in the architecture exists to produce q from text and to consume v downstream.

### 4.2 The Embedding Problem

q must be in ℝ^1024. A text prompt is not a vector. So:

```
prompt (text) → embed → q ∈ ℝ^1024 → attention over M → v ∈ ℝ^1024
```

The key insight: **q is itself a target mind profile.** Each dimension of q represents "how much should the ideal mind for this prompt score on question i?" The attention finds which known minds are closest to that target and blends them.

The embedding maps a prompt to the point in question-space that represents the ideal cognitive profile for answering that prompt. The model learns this mapping from training signal. The embedding is the hard part. Everything after it is linear algebra.

### 4.3 Prompt → Question Space via Cross-Attention

The problem with a linear projection (prompt → pool → W_proj → q) is that every dimension of q is a linear combination of the same pooled features. Dimension 47 and dimension 823 are computed from the same h. There's no mechanism for "this specific token activates this specific question."

The right mechanism is **cross-attention between prompt tokens and question embeddings.** Each token in the prompt individually attends to each question. Token "entropy" lights up information theory questions. Token "teach" lights up pedagogy questions. The per-token-per-question affinity IS the computation.

**Question embeddings:** Each of the 1024 questions has a learned embedding vector Q_emb[i] ∈ ℝ^d. These are initialized by encoding the question text, then learned during training. They drift from their textual origin to become whatever routing features work best. The model still doesn't "know" the questions as text — it knows them as learned vectors that happen to have started from question text.

**Prompt token embeddings:** Three options for representing the N prompt tokens:

| Option | Mechanism | Parameters | Quality | Coupling |
|--------|-----------|------------|---------|----------|
| Concept tokenizer | Semantic concepts via dictionary lookup | 4,096 × d (~1M) | Lossy — 4K concept bottleneck | None |
| BPE + learned embeddings | Standard subword tokenization | V × d (~8M for 32K vocab) | High fidelity | None |
| Base LLM's embeddings | Reuse the LLM's own token representations | 0 | Highest — the LLM already understood the prompt | Couples to specific LLM |

Option 3 (LLM embeddings) is the most elegant: the base model does the heavy lifting of understanding language. The 65th Mind model becomes a thin cross-attention layer on top of the LLM's own representations. Zero embedding parameters. But it couples the 65th Mind to whichever LLM is running.

**The cross-attention computation:**

```
P = embed(prompt tokens)            ∈ ℝ^{N × d}      # N tokens, d-dim each
Q_emb ∈ ℝ^{1024 × d}               (learned question embeddings)

# Each token attends to each question
A = P · Q_emb^T / √d               ∈ ℝ^{N × 1024}   # raw affinity scores

# Normalize per-question (softmax over tokens for each question)
A_norm = softmax(A, dim=0)          ∈ ℝ^{N × 1024}   # which tokens matter for each question

# Pool over tokens: aggregate into one score per question
q = sum(A_norm, dim=0)              ∈ ℝ^1024          # or: max, or learned pooling
```

q[i] is now "how much does this prompt, across all its tokens, activate question i." This is the query into the mind matrix.

**Why this is better than a linear projection:**
- Each dimension of q is computed from a different set of token-question affinities
- Token "entropy" contributes strongly to q[47] (an information theory question) but weakly to q[823] (a pedagogy question)
- The question embeddings learn to be selective detectors for the prompt features that matter for routing to that question's dimension
- Sparsity emerges naturally: most tokens are irrelevant to most questions, so most entries of A are near zero

**Parameters (using concept tokenizer for token embeddings):**

| Component | Shape | Parameters |
|-----------|-------|------------|
| Token embeddings (concepts) | 4,096 × 256 | 1,048,576 |
| Question embeddings | 1,024 × 256 | 262,144 |
| **Encoder total** | | **1,310,720** |

**Parameters (using LLM embeddings — d matches LLM hidden dim):**

| Component | Shape | Parameters |
|-----------|-------|------------|
| Token embeddings | 0 (borrowed from LLM) | 0 |
| Question embeddings | 1,024 × d_llm | 1,024 × d_llm |
| **Encoder total** | | **1,024 × d_llm** |

For a 3B model with d_llm = 3072: 3.1M question embedding parameters, zero token embedding parameters.
For a 7B model with d_llm = 4096: 4.2M.

### 4.4 Mind Attention + Composition

Given q ∈ ℝ^1024 (from cross-attention) and M ∈ ℝ^{64 × 1024} (known minds):

```
scores = M · q / √1024         ∈ ℝ^64    # dot product of each mind with query
w = softmax(scores / τ)        ∈ ℝ^64    # attention weights
c = M^T · w                    ∈ ℝ^1024  # composed mind
```

τ = temperature (default 0.1 for sharp distributions — most weight on a few minds).

c is a point in the convex hull of the 64 known minds. If w = [0.4, 0.3, 0.2, 0.1, 0, ...], then c = 40% Shannon + 30% Turing + 20% Feynman + 10% Hamming.

No learned parameters. The attention is computed directly between q and the rows of M.

### 4.5 Innovation Residual

Allows the 65th Mind to leave the convex hull of known minds.

**Input**: q ∈ ℝ^1024 (the cross-attention output — reused, no extra computation)
**Output**: ε ∈ ℝ^1024 (residual offset)

```
W1 ∈ ℝ^{1024 × 512}            (learned)
b1 ∈ ℝ^512                     (learned)
W2 ∈ ℝ^{512 × 1024}            (learned)
b2 ∈ ℝ^1024                    (learned)

hidden = ReLU(q · W1 + b1)      ∈ ℝ^512
ε = tanh(hidden · W2 + b2)      ∈ ℝ^1024
```

tanh bounds ε to [-1, 1] per dimension. During early training, ε is regularized toward zero (favor composition). As the model finds that composition isn't sufficient, the residual grows.

```
v = c + λ_innov × ε
```

λ_innov starts at 0.01 (almost pure composition), grows during training.

The innovation residual lets the 65th Mind:
- Score higher than any individual mind on a dimension (novel synthesis)
- Score lower than expected (deliberate avoidance)
- Explore the 960 null dimensions that no known mind occupies

| Component | Shape | Parameters |
|-----------|-------|------------|
| W1 | 1,024 × 512 | 524,288 |
| b1 | 512 | 512 |
| W2 | 512 × 1024 | 524,288 |
| b2 | 1024 | 1,024 |
| **Residual total** | | **1,050,112** |

### 4.6 Output Heads

The 65th Mind vector v ∈ ℝ^1024 drives three outputs.

**Head 1: Steering Vector**

Projects to the LLM's steering space.

```
W_steer ∈ ℝ^{1024 × 256}      (learned)
b_steer ∈ ℝ^256                (learned)

s = v · W_steer + b_steer      ∈ ℝ^256
```

| Component | Shape | Parameters |
|-----------|-------|------------|
| W_steer | 1,024 × 256 | 262,144 |
| b_steer | 256 | 256 |
| **Steering total** | | **262,400** |

**Head 2: Mind Weights**

Already computed in §4.4: w ∈ ℝ^64. No additional parameters.

Used for: system prompt blending, KV cache loading priority, LoRA adapter selection.

**Head 3: KV Cache Ranking**

Top-25 from mind weights, ordered by w. No additional parameters.

---

## 5. Parameter Budget

**With concept tokenizer (d=256):**

| Module | Parameters | % of total |
|--------|-----------|------------|
| Token embeddings (concepts) | 1,048,576 | 40.0% |
| Question embeddings | 262,144 | 10.0% |
| Mind Attention + Composition | 0 | 0% |
| Innovation Residual | 1,050,112 | 40.0% |
| Steering Head | 262,400 | 10.0% |
| **Total** | **2,623,232** | **100%** |

**With LLM embeddings (d=3072, e.g., Llama 3B):**

| Module | Parameters | % of total |
|--------|-----------|------------|
| Token embeddings | 0 (borrowed) | 0% |
| Question embeddings | 3,145,728 | 71.4% |
| Mind Attention + Composition | 0 | 0% |
| Innovation Residual | 1,050,112 | 23.8% |
| Steering Head | 262,400 | 6.0% |
| **Total** | **4,458,240** | **100%** |

Plus the response matrix M (65,536 floats = 256 KB) stored as data, not learned parameters.

**~2.6M parameters (concept path) or ~4.5M (LLM path).** Sub-millisecond inference either way.

### Memory footprint

```
Concept path:    2.6M × 4 bytes = 10.5 MB (f32)
LLM path:        4.5M × 4 bytes = 17.8 MB (f32)
Response matrix: 65,536 × 4 bytes = 0.26 MB
```

### Inference latency

```
Token embedding:        0.01 ms (lookup) or 0 ms (LLM path, already computed)
Cross-attention:        0.1 ms (N tokens × 1024 questions, sparse)
Mind attention:         0.02 ms (64 dot products)
Composition:            0.01 ms (weighted sum)
Innovation residual:    0.05 ms (two-layer MLP)
Steering projection:    0.02 ms
Total:                  ~0.2 ms (LLM path) to ~0.3 ms (concept path)
```

Base LLM generation takes 50-500 ms. The 65th Mind adds < 1 ms. Overhead: < 0.5%.

---

## 6. Training

The model has no knowledge of what the 1024 dimensions mean. It learns entirely from signal: "for this prompt, this output vector led to good/bad results." Training happens in three phases.

### 6.1 Phase 1: Response Matrix Collection

Before any model training, R must exist. This is the most expensive step.

**For each of 65,536 (question, mind) pairs:**

```
1. Load LLM with mind m's system prompt
2. Present question q
3. Collect text response
4. Score the response:
   - Automated: DA signal, response length, vocabulary richness, on-topic density
   - Human (when available): relevance, depth, quality, uniqueness, confidence
5. Compute: R[q, m] = weighted composite
6. Store: (question_id, mind_id, score, raw_metrics, text_response)
```

**Cost:**

```
65,536 pairs × 2 min avg = 2,184 hours
8 concurrent LLM instances → 273 hours → ~34 days at 8h/day
Automated scoring (no human): ~14 days
Human calibration on 10% subset: ~3 days
```

**Cold start:** Bootstrap R from automated metrics only. Human ratings blend in over time:

```
R[q, m] = (1 - λ_human) × R_auto[q, m] + λ_human × R_human[q, m]
λ_human grows from 0 as human ratings accumulate
```

### 6.2 Phase 2: Supervised Bootstrap

**Goal:** Teach the model to produce reasonable mind blends before live discourse.

**Data generation:** Create (prompt, target_weights) pairs. For 10,000+ prompts:

1. Select a prompt (from existing discourse history, generated, or curated)
2. Assign target mind weights based on which minds' response profiles best match the prompt's domain
3. Compute expected output: v_target = Σ w_target[j] × R[:, j]

How to assign target weights without categories: use R itself. For each training prompt, generate a response with each mind (or a sample of minds). The minds that produce the best responses on that prompt get the highest weights. R provides the scoring basis.

Alternatively, use the columns of R directly: the prompt is most similar to question q if the prompt's concept embedding is closest to the average concept embedding of prompts that score high on question q. This is bootstrapped — the first round of supervised training uses crude heuristic weights, and later rounds use the model's own improved weights as soft targets (self-distillation).

**Loss function:**

```
L = L_weights + λ_v × L_output + λ_ε × L_residual

L_weights = KL(w_predicted || w_target)           # mind blend should match
L_output  = MSE(v_predicted, v_target)             # output vector should match
L_residual = ||ε||²                                # regularize innovation to zero early
```

λ_v = 0.5, λ_ε = 1.0 (strong innovation suppression)

**Optimizer:** AdamW, lr = 3e-4, weight_decay = 0.01
**Batch size:** 64
**Epochs:** 100 over 10K examples → ~10 minutes

After Phase 2, the model produces reasonable mind blends but has never received quality feedback on actual LLM output. It only knows "prompts like X should activate minds like Y."

### 6.3 Phase 3: Socratic Refinement (REINFORCE)

**Goal:** Fine-tune the model from actual discourse quality. This is where the model learns what actually works vs. what we assumed would work.

**Loop:**

```
For each discourse turn:
  1. User provides prompt
  2. Model produces v (the 65th Mind) and w (mind weights)
  3. Steering vector s is computed from v
  4. LLM generates response using s, with top-k minds' KV caches loaded
  5. Quality signal arrives:
     q = α × human_rating + β × cross_mind_agreement + γ × da_signal
     Default: α=0.50, β=0.30, γ=0.20
     If no human rating: β=0.60, γ=0.40
  6. Compute advantage:
     advantage = q - baseline
     baseline = EMA of q (momentum 0.99)
  7. Update:
     ∇θ = advantage × ∇θ log π(w | prompt)
     θ ← θ + lr × ∇θ + noise
```

**What gets updated:** All model parameters (encoder, attention projections, innovation MLP, steering head). The response matrix R does NOT get updated during REINFORCE — it is fixed reference data.

**Exploration:**

```
σ = σ_init × (1 - t/T)         # linear decay
σ_init = 0.1
T = 10,000 turns

Noise is added to the attention logits before softmax:
scores = q · K^T / √256 + N(0, σ²)
```

This encourages the model to try unexpected mind blends early on.

**Innovation gate:**

```
λ_innov = min(0.5, 0.01 + 0.001 × t)
```

Starts near zero. After ~490 turns, innovation can contribute up to half the output vector. This prevents the residual from dominating before the model has learned good composition.

### 6.4 Phase 4: Cross-Mind Verification

**Goal:** Provide training signal without human feedback by using the 64 minds as judges.

For each prompt:
1. Model produces the 65th Mind vector v and mind weights w
2. Extract top-3 minds by weight
3. Present the same prompt to each of these 3 minds independently
4. Generate a response using the 65th Mind's steering
5. Compare: does the 65th Mind's response agree with the relevant experts?

```
cross_mind_signal = mean(
  cosine_similarity(response_65th, response_mind_j)
  for j in top_3_minds
)
```

If the 65th Mind claims to be 50% Shannon but produces a response Shannon wouldn't recognize, this signal catches it. This is an external anchor that doesn't require human feedback.

### 6.5 What Each Training Phase Teaches

| Phase | What it learns | Signal source | Human required? |
|-------|---------------|---------------|-----------------|
| 1. R collection | Mind fingerprints | Questions + scoring | Partially (10% human calibration) |
| 2. Supervised | Prompt → mind blend mapping | Heuristic targets from R | No |
| 3. REINFORCE | What actually produces good output | Quality of LLM responses | Yes (optional but valuable) |
| 4. Cross-mind | Internal consistency | Agreement between 65th Mind and constituent minds | No |

### 6.6 Training Data Requirements

| Phase | Data | Source | Size |
|-------|------|--------|------|
| R collection | (question, mind, score) triples | LLM generation + scoring | 65,536 triples |
| Supervised | (prompt, target_weights) pairs | Domain heuristics + R | 10,000+ pairs |
| REINFORCE | (prompt, v, quality) triples | Live discourse | 5,000+ turns |
| Cross-mind | (prompt, 65th response, mind responses) | Multi-generation | Continuous |

### 6.7 When to Retrain vs. Fine-tune

| Event | Action |
|-------|--------|
| New discourse turns | Phase 3 (REINFORCE), continuous |
| R updated (new human ratings) | Phase 2 warm-start (few epochs) |
| Question replaced in R | Phase 2 from scratch on affected dimensions |
| New mind added | Extend R with new column, Phase 2 warm-start |
| Model performance degrades | Increase REINFORCE learning rate, add exploration noise |

---

## 7. Storage Schema

```sql
CREATE TABLE questions (
    id          INTEGER PRIMARY KEY,  -- 0..1023
    text        TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    replaced_at INTEGER               -- NULL if active
);

CREATE TABLE responses (
    question_id INTEGER NOT NULL REFERENCES questions(id),
    mind_id     INTEGER NOT NULL,     -- 0..63
    score       REAL NOT NULL,        -- R[q, m]
    relevance   REAL,
    depth       REAL,
    quality     REAL,
    uniqueness  REAL,
    confidence  REAL,
    da_signal   REAL,
    text        TEXT,                 -- full response text (nullable)
    human_rated INTEGER DEFAULT 0,
    updated_at  INTEGER NOT NULL,
    PRIMARY KEY (question_id, mind_id)
);

CREATE TABLE response_matrix (
    data BLOB NOT NULL               -- 1024 × 64 × f32 = 256 KB
);
```

---

## 8. Inference Pipeline

```
Input: "Why does adding redundancy improve reliability?"

Step 1: Token Embedding (0.01 ms)
  Concept path: extract concepts → lookup embeddings
    → P = [e_redundancy, e_improve, e_reliability, ...]  ∈ ℝ^{N × 256}
  LLM path: borrow the base model's token embeddings (already computed)
    → P = LLM_hidden_states[prompt_tokens]                ∈ ℝ^{N × d_llm}

Step 2: Cross-Attention → q ∈ ℝ^1024 (0.1 ms)
  A = P · Q_emb^T / √d                                    ∈ ℝ^{N × 1024}
  A_norm = softmax(A, dim=0)                               ∈ ℝ^{N × 1024}
  q = sum(A_norm, dim=0)                                   ∈ ℝ^1024

  q[i] = "how much does this prompt activate question i."
  Token "redundancy" attends strongly to information theory questions.
  Token "reliability" attends strongly to engineering questions.
  The model has no idea what the questions are — it learned the
  question embeddings from training signal.

Step 3: Mind Attention (0.02 ms)
  scores = M · q / √1024                                  ∈ ℝ^64
  w = softmax(scores / 0.1)                                ∈ ℝ^64

  Result: Shannon 0.38, Hamming 0.22, Wiener 0.15, Turing 0.10, ...

Step 4: Compose (0.01 ms)
  c = M^T · w                                              ∈ ℝ^1024

Step 5: Innovation Residual (0.05 ms)
  ε = tanh(ReLU(q · W1 + b1) · W2 + b2)                   ∈ ℝ^1024
  v = c + 0.01 × ε                                         ∈ ℝ^1024

Step 6: Steering (0.02 ms)
  s = v · W_steer + b_steer                                ∈ ℝ^256

Step 7: Apply
  Steering vector s → MLX server
  KV caches loaded: Shannon (hot), Hamming (hot), Wiener (load)
  System prompt: blend of top-5 minds weighted by w
```

---

## 9. Evaluation

### 9.1 Question Probe Test

The 1024 questions ARE the evaluation protocol. For any 65th Mind output v:

1. Select 10 random questions
2. v[i] predicts the 65th Mind's score on question i
3. Actually generate a response using the 65th Mind's steering
4. Score the response on question i
5. Calibration error = |predicted v[i] - actual score|

**Target:** Mean calibration error < 0.1.

### 9.2 Held-out Mind Test

Remove one mind from R (e.g., Shannon). Train on 63 minds. Test:
1. Present prompts in Shannon's domain
2. Can the model compose remaining minds to approximate Shannon?
3. MSE between model's v and Shannon's held-out column

**Target:** MSE < 0.05 for related minds, < 0.15 for distant minds.

### 9.3 Composition Quality Test

Prompts requiring genuine multi-mind composition:
- "How does information theory apply to neural coding?" (Shannon + Kandel)
- "Design an experiment to test whether consciousness is computable" (Turing + Dennett + Cajal)

Generate with the 65th Mind's steering vs. each individual mind. Human judges: is the composed response better?

**Target:** Composed > best individual on 60%+ of cross-domain prompts.

### 9.4 Anti-Collapse Test

1. Present 1,000 diverse prompts
2. Record w for each
3. H(mean(w)) > 4.0 bits (all minds used overall)
4. mean(H(w_i)) > 2.0 bits (multiple minds per prompt)

### 9.5 Orthogonality Audit

Periodically re-verify question independence:

1. Recompute correlation matrix C from current R
2. Flag any |C[i,j]| > 0.5
3. Compute effective rank of R
4. If effective rank drops below 40: questions need redesign

---

## 10. Relationship to Current System

### What this replaces

| Current | Replacement |
|---------|-------------|
| NeurotransmitterModel (41K params) | 65th Mind Model (2.6-4.5M params) |
| 32-dim MindVector routing | 1024-dim question-space routing |
| DA signal as sole training signal | Human + cross-mind + DA |
| Self-referential KV cache grading | External quality via canonical questions |
| Text bigram features | Cross-attention: prompt tokens × question embeddings |

### What this preserves

| Component | Status |
|-----------|--------|
| 64 minds as KV cache snapshots | Preserved. Minds are also columns in R. |
| KV cache manager (25 hot, 60GB) | Preserved. KV Cache Head feeds into it. |
| LoRA training pipeline | Preserved. Training candidates still selected by DA. |
| MLX server communication | Preserved. Steering vectors still sent to MLX. |
| Tauri command interface | Preserved. Commands wrap new model. |
| SQLite persistence | Extended with questions/responses tables. |

### Migration Path

```
Phase 1: Choose 1024 questions (the hard part)
Phase 2: Collect R (automated, ~14 days)
Phase 3: Build and test model standalone
Phase 4: Supervised bootstrap on existing discourse
Phase 5: Replace NeurotransmitterModel in pipeline
Phase 6: Run REINFORCE during live discourse
Phase 7: Human-calibrate R on 10% subset
Phase 8: Deprecate 32-dim MindVector routing
```

Old and new systems run in parallel during transition. Same steering shape (ℝ^256), same KV cache interface (priority list), same API. Only the source of decisions changes.

---

## 11. Hyperparameters

### Architecture
| Parameter | Value | Rationale |
|-----------|-------|-----------|
| Token embedding | Concept (4,096×256) or LLM (borrowed) | See §4.3 tradeoffs |
| Question embedding dim (d) | 256 (concept) or d_llm (LLM) | Matches token embedding space |
| Number of questions | 1,024 | Determined by question selection algorithm (§3.5) |
| Number of minds | 64 | Current system |
| Steering vector size | 256 | Matches current system |
| Innovation hidden dim | 512 | Two-layer MLP |
| Temperature τ | 0.1 | Sharp mind weight distributions |
| Scoring method | Hybrid rank+judge | Calibration + nuance (§2) |

### Training
| Parameter | Value | Rationale |
|-----------|-------|-----------|
| LR (supervised) | 3e-4 | Standard AdamW |
| LR (REINFORCE) | 1e-4 | Lower for policy gradient stability |
| Weight decay | 0.01 | Mild regularization |
| Batch size | 64 | Fits easily |
| Supervised epochs | 100 | ~10 min for 10K examples |
| λ_v (output loss weight) | 0.5 | Moderate |
| λ_ε (residual reg, initial) | 1.0 | Strong suppression early |
| λ_innov (initial) | 0.01 | Almost pure composition |
| λ_innov (final) | 0.50 | Significant innovation |
| Innovation growth | 0.001/turn | Reach 0.5 after ~490 turns |
| Exploration σ_init | 0.1 | Moderate initial noise |
| Exploration decay | Linear over 10K turns | Converge to exploitation |
| REINFORCE baseline momentum | 0.99 | Smooth baseline |

### Evaluation
| Parameter | Value | Rationale |
|-----------|-------|-----------|
| Calibration error target | < 0.1 | Predicted ≈ actual |
| Held-out MSE (related) | < 0.05 | Approximate similar minds |
| Held-out MSE (distant) | < 0.15 | Approximate dissimilar minds |
| Composition superiority | > 60% | Composed > best individual |
| Weight entropy (global) | > 4.0 bits | All minds used |
| Weight entropy (per-prompt) | > 2.0 bits | Multiple minds active |
| Effective rank target | ≥ 50 | High-dimensional coverage |

---

## 12. Open Questions

1. **Token embedding path.** Concept tokenizer (4,096 concepts, self-contained, lossy) vs LLM embeddings (zero params, highest quality, couples to specific model). If the LLM changes, the question embeddings must be retrained. Is this coupling acceptable?

2. **Response matrix updates.** As minds evolve (system prompts change, LoRA adapters accumulate), R drifts. Should R be periodically re-collected? Or smoothly updated from new discourse? Re-collection is expensive but clean. Smooth update risks drift.

3. **New minds.** Adding a 65th known mind adds a row to M. The core computation (M · q) gains one more dot product — no architecture change. But should the model be fine-tuned or retrained to account for the new mind?

4. **Scalar vs vector responses.** R[q, m] is a scalar. A small vector (quality, depth, confidence, uniqueness) per cell would give the model more to work with, changing v from ℝ^1024 to ℝ^{1024×4}. More expressive but 4× the data to collect.

5. **The steering projection.** Linear (W_steer) vs nonlinear. If the mapping from 1024-dim question-space to 256-dim steering-space is nonlinear, a linear projection loses information. May need a small MLP.

6. **Cross-attention pooling.** Sum over tokens (current) vs max vs learned pooling query. Sum treats all tokens equally after softmax. Max picks the single most relevant token per question. Learned pooling adds parameters but can weight tokens by importance. Needs ablation.

7. **Innovation residual size.** The residual MLP (1024 → 512 → 1024) is ~1M parameters. If pure composition is sufficient, these are wasted. Could start with a smaller bottleneck (1024 → 128 → 1024) and grow only if composition proves insufficient.
