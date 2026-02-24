# Signal Taxonomy of the Socratic Tuner Forward Pass Instrumentation System

**Version:** 1.0
**Date:** 2026-02-23
**System:** Socratic Tuner (Tauri/Rust + Svelte)
**Reference Model:** LLaMA 3.3 70B (80 transformer layers, 64 attention heads, d_model=8192)

---

## 1. Introduction

The Socratic Tuner is a Socratic dialogue system in which 69 expert minds engage a local large language model in discourse. The system detects when genuine learning occurs during conversation and uses those moments to drive LoRA fine-tuning. Central to this process is a signal instrumentation pipeline that observes the transformer's internal state during inference, extracting quantitative measurements that distinguish learning from recall from noise.

This document provides a complete taxonomy of the eight signal classes captured by the instrumentation system: two pre-existing sources (KV cache statistics and logprobs) and six forward pass signals (attention weights, residual stream, MLP gates, RMSNorm, Q projections, and logit lens). For each class, we specify the source tensor, the extracted statistics with mathematical definitions, semantic interpretation, expected numerical ranges, and relevance to learning detection.

The signal pipeline feeds a composite learning detector called the dopamine-analog (DA) signal, which aggregates evidence across signal classes to determine whether a given turn of discourse merits inclusion in the training corpus. The 80 transformer layers are partitioned into five neurotransmitter-analog zones --- GLU (layers 0--9), GABA (10--19), ACh (20--49), NE (50--69), and DA (70--79) --- each corresponding to a hypothesized functional role in the network's computation.

---

## 2. Pre-Existing Signal Sources

### 2.1 KV Cache Statistics

**Source tensor.** After each attention operation, the key and value tensors are written to the KV cache: `K[layers][seq_len * num_heads * head_dim]` and `V[layers][seq_len * num_heads * head_dim]`. For a 70B model with 64 heads and head dimension 128, each layer stores `seq_len * 8192` floating-point values per tensor.

**Extracted statistics.** Five statistics are computed per layer from the raw KV cache contents:

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `mean_abs_k` | `(1/n) * sum(|K_i|)` for all elements in the layer's key tensor | Average magnitude of stored keys; higher values indicate stronger encoding of the input |
| `mean_abs_v` | `(1/n) * sum(|V_i|)` for all elements in the layer's value tensor | Average magnitude of stored values; reflects the intensity of what the model chose to remember |
| `max_abs` | `max(|K_i|, |V_i|)` across both tensors | Peak activation; detects outlier neurons or attention spikes |
| `sparsity` | Fraction of elements where `|x| < 0.01` across both K and V | Proportion of near-zero activations; high sparsity indicates selective, focused representation |
| `std_dev` | `sqrt((1/N) * sum(x^2) - ((1/N) * sum(x))^2)` across both tensors | Activation variance; measures the spread of the representation |

**Expected ranges.** Raw KV cache values are small: mean absolute values typically fall in the range 0.001--0.1. Sparsity ranges from 0.3 to 0.9 depending on layer depth and input complexity. Display formatting requires five or more decimal places (`.toFixed(5)` or scientific notation) to avoid truncation to zero.

**Zone aggregation.** Per-layer statistics are aggregated into five neurotransmitter-analog zones by computing the mean of `mean_abs_v` (or `(mean_abs_k + mean_abs_v) / 2` when both are available) across each zone's layer range. The DA zone mean (layers 70--79) serves as the raw learning signal:

```
DA_raw = (1/10) * sum_{l=70}^{79} mean(layer_stat_l)
```

**Relation to learning.** KV cache statistics are *post-hoc* measurements: they reveal what the model chose to store after attention has been computed, not how the computation proceeded. Elevated activation in the DA zone (layers 70--79) correlates with turns where the model produces responses that human evaluators judge as involving genuine learning, but the signal is indirect. It tells us *what was remembered*, not *how it was processed*.

**Relevant work.** The KV cache is the standard attention mechanism's memory substrate (Vaswani et al., 2017). Our zone mapping hypothesis --- that different layer depths serve different cognitive functions --- draws on the observation that early layers encode surface features while later layers encode abstract semantics, consistent with probing studies across transformer architectures.

---

### 2.2 Logprobs

**Source tensor.** The output logit vector `z in R^V` (where V is the vocabulary size) after the final layer's output projection. Log-probabilities are computed as `log_prob_i = log(softmax(z)_i)` for each token in the vocabulary.

**Extracted statistics.** Three turn-level statistics are derived from the per-token log-probability distributions:

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `entropy` | `-sum(p_i * ln(p_i))` over the top-k candidates per token, averaged across all generated tokens | Shannon entropy of the output distribution; measures the model's uncertainty at each generation step |
| `confidence` | `exp(log_prob)` for the chosen token, averaged across generated tokens | Probability assigned to the actually-generated token; high confidence indicates the model was "sure" of its answer |
| `novelty` | `CV(entropy) = sigma(entropy) / mu(entropy)`, clamped to [0, 1] | Coefficient of variation of per-token entropy across the response; measures *variability* in uncertainty, not uncertainty itself |

**Expected ranges.** Entropy: 0--5 nats for typical generation with top-5 candidates. Confidence: 0.0--1.0 (probability). Novelty: 0.0--1.0 (dimensionless ratio).

**Novelty semantics.** Novelty is a particularly important signal for learning detection. Uniform entropy (low novelty) indicates the model is equally certain or uncertain throughout --- characteristic of fluent recall or complete confusion. High novelty indicates *heterogeneous uncertainty*: some tokens are produced confidently while others involve substantial exploration. This pattern is characteristic of reasoning, where the model alternates between confident application of known principles and uncertain extension to new territory.

The CV formulation (sigma/mu rather than raw variance) makes novelty scale-invariant: a response with entropy oscillating between 0.5 and 1.5 has the same novelty as one oscillating between 2.5 and 7.5. This is deliberate --- we care about *relative* variation, not absolute uncertainty level.

**Relation to learning.** Logprobs collapse the entire model into a scalar per token. They cannot distinguish whether high entropy arose from genuine uncertainty (the model doesn't know), conflicting knowledge (the model has contradictory information), or diffuse attention (the model is attending to irrelevant context). Forward pass signals provide the mechanistic detail that disambiguates these cases.

**Relevant work.** The information-theoretic interpretation of output distributions is standard in language modeling (Brown et al., 1992). The use of entropy variation (rather than entropy level) as a novelty signal is motivated by the observation that learning involves *transitions* between states of certainty and uncertainty, not sustained uncertainty per se.

---

## 3. Forward Pass Signal Classes

### 3.1 Attention Weights

**Source tensor.** The attention weight matrix `A = softmax(QK^T / sqrt(d_k))` where `Q, K in R^{n x d_k}`, computed per head per layer. Each element `A_{ij}` represents how much position i attends to position j.

**Extracted statistics (per layer):**

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `mean_entropy` | `(1/H) * sum_{h=1}^{H} H(A_h)` where `H(A_h) = -sum_j A_{h,last,j} * ln(A_{h,last,j})` | Average information content of attention distributions across heads; measures breadth of focus |
| `max_entropy` | `max_{h} H(A_h)` | Peak entropy across all heads; identifies the most "exploratory" head |
| `recency_ratio` | Fraction of total attention weight assigned to recent tokens (e.g., last 20% of context) | Whether the model focuses on recent input or reaches back into conversation history |

**Expected ranges.** Entropy: 0--5 nats (for typical context lengths; maximum is `ln(seq_len)`). Recency ratio: 0--1. Values above 6 nats likely indicate a bug.

**Semantic interpretation.** High attention entropy indicates broad, exploratory focus --- the model is integrating information from many positions rather than performing sharp retrieval. Low entropy indicates focused lookup. Rising entropy across turns suggests the model is encountering material that cannot be resolved by retrieval alone. A low recency ratio (cross-turn attention) during high-DA turns suggests the model is building connections between concepts from different turns --- a hallmark of integrative learning.

**Relation to learning.** Attention entropy is the strongest single forward pass indicator of learning mode vs. recall mode. Zhai et al. (2023) showed that attention entropy collapse degrades transformer training stability; conversely, sustained moderate-to-high entropy during inference indicates the model is in a state amenable to learning. Layers where attention entropy increases most between turns are the layers most engaged with novel content and the best candidates for targeted LoRA adaptation.

---

### 3.2 Residual Stream

**Source tensor.** The residual stream output at each layer: `x_{l+1} = x_l + attn_l(x_l) + ffn_l(x_l)`. This is the main information highway through the transformer --- every layer reads from and writes to it.

**Extracted statistics (per layer):**

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `activation_norm` | `\|x_l\|_2 = sqrt(sum(x_{l,i}^2))` | L2 magnitude of the residual stream; measures overall activation energy at this depth |
| `cosine_sim` | `cos(x_l, x_{l-1}) = (x_l . x_{l-1}) / (\|x_l\| * \|x_{l-1}\|)` | Angular similarity between adjacent layers' outputs; measures how much the layer transformed the representation |

**Turn-level aggregate:**

```
residual_drift = 1 - (1/L) * sum_{l=1}^{L} cosine_sim(x_l, x_{l-1})
```

**Expected ranges.** Cosine similarity: 0.8--1.0 between adjacent layers (values below 0.5 likely indicate a bug). Activation norm: positive and approximately stable across layers; monotonic growth or collapse indicates pathology.

**Semantic interpretation.** A cosine similarity near 1.0 means the layer barely changed the representation --- it is *coasting*. A similarity of 0.85 means the layer substantially transformed the representation --- it is *working*. The pattern of drift across layers reveals the nature of the computation:

| Pattern | Early Layers | Mid Layers | Late Layers | Interpretation |
|---------|-------------|------------|-------------|----------------|
| Sharp early plateau | High drift | Low drift | Low drift | Recall: the answer was retrieved early |
| Gradual deep change | Medium | Medium | Medium | Reasoning: the answer emerges through depth |
| Late surge | Low drift | Low drift | High drift | Deliberation: the model defers its decision |

**Relation to learning.** Residual drift quantifies how much total computation the network performs on a given input. Higher drift indicates deeper processing. Layers with the highest drift (lowest cosine similarity) are doing the most work and benefit most from LoRA adaptation --- they are the computational bottleneck. Concentrating LoRA rank on high-drift layers yields more efficient fine-tuning than uniform rank allocation.

**Relevant work.** Elhage et al. (2022) characterized the residual stream as a shared communication channel in which features are represented in superposition. The cosine similarity metric captures the degree to which each layer's contribution *changes the direction* of this shared representation, which is more informative than magnitude changes alone.

---

### 3.3 MLP Gate Activations

**Source tensor.** In LLaMA-family models, the MLP uses a SwiGLU gated architecture:

```
output = down_proj(SiLU(gate_proj(x)) * up_proj(x))
```

The `gate_proj(x)` tensor (pre-SiLU activation) determines which neurons in the intermediate representation activate. Its dimension is `[seq_len, intermediate_size]`, where `intermediate_size` is typically `4 * d_model` (32768 for 70B).

**Extracted statistics (per layer):**

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `sparsity` | Fraction of elements where `\|gate\_proj(x)_i\| < epsilon` | Proportion of inactive "knowledge neurons"; measures circuit specificity |
| `mean_activation` | `(1/d) * sum(\|gate\_proj(x)_i\|)` | Average gate magnitude; reflects overall MLP engagement |
| `gate_entropy` | `H(normalize(\|gate\_proj(x)\|))` treating absolute values as a distribution | Information content of the activation pattern; measures selectivity vs. diffuseness |

**Expected ranges.** Sparsity: 0.5--0.9 for typical inference. Values below 0.3 or above 0.95 are unusual and may indicate pathology or highly atypical input.

**Semantic interpretation.** High sparsity (>0.8) means very few neurons activate --- the model is using a narrow, specific knowledge circuit. This is characteristic of factual recall: the model "knows" which neurons encode this information. Low sparsity (<0.6) means many neurons activate broadly, indicating distributed processing --- the model is pulling from multiple knowledge stores simultaneously, constructing new understanding from existing pieces.

The temporal pattern of sparsity across turns is particularly diagnostic:

1. **Sparsity decrease** (broadening): the model is recruiting new circuits to handle information it cannot represent with existing sparse circuits.
2. **Sparsity increase** (refocusing): the model has organized new information into efficient, sparse representations.
3. **Decrease-then-increase across a discourse**: knowledge circuit formation --- precisely what LoRA should target.

**Relation to learning.** Geva et al. (2021) demonstrated that transformer FFN layers function as key-value memories, where individual neurons encode specific factual associations. Meng et al. (2022) showed that mid-layer MLPs are the primary site of factual knowledge storage, with specific neurons corresponding to specific facts. Gate sparsity change is therefore a direct proxy for knowledge-circuit-level reorganization --- the strongest single indicator of whether the model is forming new knowledge representations.

---

### 3.4 RMSNorm Statistics

**Source tensor.** RMSNorm (Root Mean Square Layer Normalization) is applied before the attention and FFN sub-layers in each transformer block:

```
RMSNorm(x) = x / RMS(x) * gamma, where RMS(x) = sqrt((1/d) * sum(x_i^2))
```

We capture the RMS value (before normalization) at both normalization points within each layer.

**Extracted statistics (per layer):**

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `rms_pre_attn` | `sqrt((1/d) * sum(x_i^2))` before the attention sub-layer normalization | Activation magnitude entering the attention operation |
| `rms_pre_ffn` | `sqrt((1/d) * sum(x_i^2))` before the FFN sub-layer normalization | Activation magnitude entering the MLP (after attention has modified the representation) |

**Stored aggregate:** The per-layer `rms_scale` is computed as `(rms_pre_attn + rms_pre_ffn) / 2` for compact representation.

**Expected ranges.** RMS values should be positive, typically 1--50 depending on model scale. Values should be approximately stable across layers; monotonically increasing values indicate activation explosion, and monotonically decreasing values indicate representation collapse.

**Semantic interpretation.** RMSNorm statistics are primarily a *health monitor* rather than a learning indicator. Stable RMS across layers indicates healthy representation flow. Divergence between `rms_pre_attn` and `rms_pre_ffn` within a single layer indicates that the attention operation is dramatically changing activation scale, which may signal over- or under-weighted attention heads.

**Relation to learning.** During LoRA fine-tuning, RMSNorm statistics serve as early warning indicators for training instability. Zhai et al. (2023) showed that attention entropy collapse and activation magnitude explosion are correlated failure modes in transformer training. Monitoring RMS values during training enables early intervention:

| Condition | Detection | Response |
|-----------|-----------|----------|
| Norm explosion | RMS > 3x baseline for any layer | Reduce learning rate |
| Norm collapse | RMS < 0.1x baseline for any layer | Early stopping |
| Norm divergence | `\|rms\_pre\_attn - rms\_pre\_ffn\|` growing | Attention weight regularization |

---

### 3.5 Q Projections

**Source tensor.** The query vectors `Q = W_Q * x` where `W_Q in R^{d_model x d_model}` is the query projection matrix and `x` is the input to the attention sub-layer.

**Extracted statistics (per layer):**

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `q_norm` | `\|Q\|_2` (L2 norm of the query vector for the last token) | Magnitude of the model's "question" to the context; higher norms indicate more targeted queries |
| `q_k_cosine` | `cos(Q_{last}, K_{best})` or average `cos(Q_{last}, K_j)` across key positions | How well the model's current query matches the stored keys; measures retrieval alignment |

**Expected ranges.** Q-K cosine: 0.3--0.9 (varies substantially with context length and task type). Values below 0.1 suggest the attention mechanism is failing to find relevant context.

**Semantic interpretation.** High Q-K cosine means the model's queries accurately match what is stored in the KV cache --- the model is successfully retrieving relevant information. Low Q-K cosine means the model is searching for information that does not closely match anything stored, which is the retrieval signature of genuine novelty: the model's existing representations are insufficient.

Q-K cosine dropping across turns in a discourse indicates the conversation is moving into territory where the model's cached representations become increasingly inadequate --- a strong indicator that K/V projection layers would benefit from fine-tuning.

**Relation to learning.** The Q-K cosine signal disambiguates two failure modes that produce similar DA signals: (1) the model lacks relevant stored information (low Q-K cosine --- train K/V projections), and (2) the model has relevant information but cannot properly integrate it (high Q-K cosine but high attention entropy --- train attention output projections). This distinction enables targeted layer selection for LoRA rather than uniform application.

---

### 3.6 Logit Lens

**Source tensor.** At each layer l, the hidden state `x_l` is projected through the model's unembedding matrix `W_U in R^{d_model x V}` (the same matrix used to produce final logits):

```
logits_l = W_U * x_l
prediction_l = argmax(softmax(logits_l))
confidence_l = max(softmax(logits_l))
```

This technique, introduced by nostalgebraist (2020) as the "logit lens," reveals what the model "would predict" at each intermediate stage of computation.

**Extracted statistics (per layer):**

| Statistic | Definition | Semantic Meaning |
|-----------|-----------|-----------------|
| `top_token` | `argmax(W_U * x_l)` (vocabulary index of the predicted token at layer l) | What the model would say if computation stopped at this layer |
| `top_confidence` | `max(softmax(W_U * x_l))` | How confident the intermediate prediction is |

**Turn-level aggregate:** `decision_depth` = the earliest layer at which the final prediction (matching the actual output) first appears with high confidence. Currently reserved for future implementation.

**Expected ranges.** Top confidence: 0--1.0 (probability). Decision depth: layer index 0--79.

**Semantic interpretation.** Early convergence (the correct prediction appearing in layers 10--20 of 80) indicates rote recall: the answer was "already there" in early representations. Late convergence (layers 60--80) indicates genuine reasoning: the answer emerged only after extensive processing through the full depth of the network.

Decision depth modulates the interpretation of other signals. High DA with early decision depth indicates *surprising recall* (the model knew something unexpected). High DA with late decision depth indicates *reasoning discovery* (the model *computed* something novel). The latter is more indicative of genuine learning and should be weighted higher in training candidate selection.

**Relation to learning.** Belrose et al. (2023) extended the logit lens concept with the "tuned lens," which applies learned affine transformations at each layer to improve prediction accuracy. Their work demonstrated that prediction convergence depth is a reliable indicator of computation type. The logit lens is the highest-cost signal in the instrumentation system (~15 MB extra memory for full instrumentation) and is therefore gated behind the Research signal preset.

**Relevant work.** nostalgebraist (2020) introduced the logit lens concept. Belrose et al. (2023) formalized it as the tuned lens with improved layer-wise probing. Templeton et al. (2024, Anthropic) applied sparse autoencoders to intermediate representations, demonstrating that features at different depths correspond to different levels of abstraction, consistent with the decision-depth interpretation used here.

---

## 4. Signal Aggregation: The DA Learning Detector

### 4.1 Raw DA Formula

The baseline learning detector uses only KV cache zone means:

```
DA_raw = (1/10) * sum_{l=70}^{79} layer_stat_mean_l
```

This captures activation intensity in the deepest layers (the DA zone), which empirically correlates with turns involving novel, high-quality responses.

### 4.2 Enhanced DA Formula

With forward pass instrumentation, a richer composite signal is computed:

```
DA_enhanced = (w_raw * DA_raw + w_attn * norm(AE) + w_resid * RD + w_gate * norm(GS) + w_nov * N) / W_total
```

Where:
- `AE` = mean attention entropy across layers; normalized as `clamp(AE / 5.0, 0, 1)`
- `RD` = residual drift = `1 - mean(cosine_sim)`; already in [0, 1]
- `GS` = mean gate sparsity; normalized as `clamp((GS - 0.5) / 0.4, 0, 1)`
- `N` = novelty (CV of entropy); already in [0, 1]
- Default weights: `w_raw=0.30, w_attn=0.20, w_resid=0.20, w_gate=0.15, w_nov=0.15`
- `W_total` = sum of weights for signals that are actually present (graceful degradation)

### 4.3 Statistical Thresholding

Rather than a fixed DA threshold, the system uses Welford's online algorithm to maintain running statistics (mean, variance) of DA values across a session, and computes z-scores:

```
z = (DA_current - mu) / sigma
```

A turn qualifies for training when `z > k_factor` (default `k_factor = 1.5`) and at least `min_turns` (default 3) have elapsed. This adaptive threshold automatically calibrates to the model's baseline activation level, avoiding both false positives (on noisy models) and false negatives (on quiet models).

---

## 5. Signal Configuration and Cost

The system provides five extraction presets balancing information richness against computational cost:

| Preset | KV Cache | Logprobs | Attn | Residual | Gate | RMSNorm | Q Proj | Logit Lens | Extra Memory |
|--------|---------|----------|------|----------|------|---------|--------|-----------|-------------|
| Minimal | -- | -- | -- | -- | -- | -- | -- | -- | 0 |
| Light | zones | -- | -- | -- | -- | -- | -- | -- | ~0 |
| **Standard** | zones | top-5 | yes | yes | -- | -- | -- | -- | ~5 MB |
| Full | heads | top-10 | yes | yes | yes | yes | yes | -- | ~15 MB |
| Research | heads | top-10 | yes | yes | yes | yes | yes | yes | ~30 MB |

Standard (attention + residual + logprobs) is the recommended default: these three signal sources provide the highest information value per byte of overhead. Gate and RMSNorm add mechanistic detail for targeted training experiments. Logit lens is deferred to research contexts due to memory cost.

All forward pass signals are opt-in via boolean request parameters (`return_attention`, `return_residual`, etc.). Servers that do not support instrumentation simply omit these fields; the Rust backend handles missing data through `Option<Vec<...>>` deserialization, and the enhanced DA formula gracefully degrades to the raw formula when forward pass data is absent.

---

## 6. Cross-Signal Learning Signatures

Individual signals are informative; combined, they form diagnostic *learning signatures* that distinguish cognitive modes with higher confidence than any single signal:

### 6.1 The Learning Signature

| Signal | Direction | Rationale |
|--------|-----------|-----------|
| Attention entropy | Increasing | Model exploring context for novel connections |
| Residual drift | Increasing | Deeper transformation of representations |
| Gate sparsity | Decreasing then increasing | Broadening then refocusing of knowledge circuits |
| DA zone (KV cache) | Elevated | Dopamine-analog zone activated |
| Novelty (CV entropy) | Elevated | Output distribution shows unusual variability |
| Q-K cosine | Decreasing | Existing representations insufficient for new territory |
| RMSNorm | Stable | Healthy flow (not pathological) |

When all seven signals align, confidence in genuine learning is high. When only KV cache DA is elevated but other signals are flat, the DA elevation is more likely noise than signal.

### 6.2 Knowledge Consolidation Pattern

Across a multi-turn discourse, consolidation manifests temporally:

1. **Turn N (Acquisition):** High attention entropy + low gate sparsity + high residual drift. New information is entering and disrupting existing circuits.
2. **Turn N+1 (Integration):** Decreasing attention entropy + increasing gate sparsity + stabilizing drift. The model is organizing new information into existing structures.
3. **Turn N+2 (Consolidation):** Low attention entropy + high gate sparsity + low drift. The new information is fully integrated and accessible via focused retrieval.

Turns in the Acquisition phase are the best training candidates --- they capture the moment of maximum information gain.

---

## 7. References

1. Zhai, S., Likhomanenko, T., Littwin, E., Busbridge, D., Raber, J., & Tung, F. (2023). Stabilizing Transformer Training by Preventing Attention Entropy Collapse. *arXiv:2303.06296*.
2. nostalgebraist. (2020). Interpreting GPT: the logit lens. *LessWrong*.
3. Belrose, N., Furman, H., Smith, L., Halawi, D., Ostrovsky, I., McKinney, L., Biderman, S., & Steinhardt, J. (2023). Eliciting Latent Predictions from Transformers with the Tuned Lens. *arXiv:2303.08112*.
4. Geva, M., Schuster, R., Berant, J., & Levy, O. (2021). Transformer Feed-Forward Layers Are Key-Value Memories. *arXiv:2012.14913*.
5. Meng, K., Bau, D., Andonian, A., & Belinkov, Y. (2022). Locating and Editing Factual Associations in GPT. *arXiv:2202.05262*.
6. Elhage, N., Hume, T., Olsson, C., Schiefer, N., Henighan, T., Kravec, S., Hatfield-Dodds, Z., Lasenby, R., Drain, D., Chen, C., Grosse, R., McCandlish, S., Kaplan, J., Amodei, D., Wattenberg, M., & Olah, C. (2022). Toy Models of Superposition. *Anthropic, arXiv:2209.10652*.
7. Templeton, A., Conerly, T., Marcus, J., Lindsey, J., Bricken, T., Chen, B., Pearce, A., Citro, C., Ameisen, E., Jones, A., Cunningham, H., Turner, N. L., McDougall, C., MacDiarmid, M., Freeman, C. D., Sumers, T. R., Rees, E., Batson, J., Jermyn, A., Carter, S., Olah, C., & Henighan, T. (2024). Scaling Monosemanticity: Extracting Interpretable Features from Claude 3 Sonnet. *Anthropic*.
