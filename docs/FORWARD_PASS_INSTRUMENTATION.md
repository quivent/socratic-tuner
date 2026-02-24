# Forward Pass Signal Instrumentation

## Abstract

Transformer language models compute through a deep pipeline of attention, normalization, gating, and projection operations. During standard inference, all intermediate representations are discarded after producing the final output distribution. This document describes a signal instrumentation system that captures six classes of intermediate computation — attention weights, residual stream dynamics, MLP gate activations, RMSNorm statistics, query projections, and logit lens projections — and explains how each signal class informs learning detection, training targeting, and model understanding.

The system transforms our observation of the transformer from "what did the model store" (KV cache statistics) and "what did the model say" (logprobs) to "what is the model doing" — a shift from post-hoc measurement to real-time cognitive observation.

---

## 1. Signal Taxonomy

### 1.1 Existing Signals (Pre-Instrumentation)

Before forward pass instrumentation, the system observed the transformer through two windows:

| Signal | Source | What It Measures |
|--------|--------|-----------------|
| **KV cache statistics** | Post-attention storage | Activation magnitudes per layer — a projection of what the model chose to remember |
| **Logprobs** | Output distribution | Per-token entropy, confidence, and novelty (CV of entropy) — the model's uncertainty at the output |

These signals are valuable but indirect. KV cache statistics are downstream of the actual computation (they tell you *what was stored*, not *how it was computed*). Logprobs collapse the entire model into a single distribution — they cannot distinguish whether high entropy arose from genuine uncertainty, conflicting knowledge, or attention to irrelevant context.

### 1.2 New Signal Classes

The instrumentation adds six signal classes, each capturing a different aspect of the forward pass:

| Signal Class | Tensor | Per-Layer Fields | What It Captures |
|-------------|--------|-----------------|-----------------|
| **Attention weights** | `softmax(QK^T/sqrt(d))` | `mean_entropy`, `max_entropy`, `recency_ratio` | How the model distributes focus across the context |
| **Residual stream** | Layer output `x + attn(x) + ffn(x)` | `activation_norm`, `cosine_sim` | How much each layer transforms the representation |
| **MLP gates** | `gate_proj(x)` pre-activation | `sparsity`, `mean_activation`, `gate_entropy` | Which knowledge circuits activate and how selectively |
| **RMSNorm** | Pre-attention and pre-FFN norms | `rms_pre_attn`, `rms_pre_ffn` | Activation magnitude health across the network |
| **Q projections** | Query vectors `Qcur` | `q_norm`, `q_k_cosine` | How well the model's queries match available keys |
| **Logit lens** | Hidden states projected through unembedding | `top_token`, `top_confidence` | When and where in the network the model "decides" |

---

## 2. Signal Semantics: What Each Signal Tells Us

### 2.1 Attention Weights — The Model's Focus Pattern

**What it is:** After computing `Q @ K^T / sqrt(d_k)` and applying softmax, each attention head produces a distribution over context positions. We extract per-head entropy (information content of the distribution) and recency ratio (fraction of attention on recent tokens vs. distant context).

**What it means:**

- **High entropy** → The head is distributing attention broadly, exploring the full context. This is characteristic of *learning* — the model is integrating information from many sources rather than relying on a single cached pattern.
- **Low entropy** → The head is sharply focused on specific positions. This indicates *recall* — the model has found what it's looking for and is retrieving it.
- **Rising entropy across turns** → The model is encountering increasingly novel content that it cannot resolve with simple retrieval. This is the attention signature of genuine learning.
- **Recency ratio** → High recency ratio means the model attends primarily to the current turn. Low recency ratio means it's reaching back into conversation history. *Cross-turn attention* (low recency) during high-DA turns suggests the model is building connections between concepts introduced in different turns.

**Training value:** Layers where attention entropy increases most between turns are the layers most engaged with novel content. These layers benefit most from LoRA adaptation — they are where the model is "trying hardest" to process new information.

**Sanity range:** Entropy 0-5 nats (for typical vocabulary sizes). Recency ratio 0-1.

### 2.2 Residual Stream — Transformation Depth

**What it is:** The residual stream is the main information highway through the transformer. Each layer adds its contribution via `x_{l+1} = x_l + attn_l(x_l) + ffn_l(x_l)`. We measure the activation norm (magnitude) and cosine similarity between adjacent layers' outputs.

**What it means:**

- **High cosine similarity (0.95-1.0)** → The layer barely changed the representation. The information passed through largely unmodified. This layer is *coasting*.
- **Low cosine similarity (0.7-0.9)** → The layer significantly transformed the representation. This layer is *working*.
- **Residual drift** (our aggregate: `1 - mean(cosine_sim)`) quantifies how much total transformation the network performs. Higher drift = deeper processing.
- **Drift pattern across layers:** In recall tasks, early layers show high drift (retrieving the answer) while later layers plateau (the answer is already formed). In reasoning tasks, drift is distributed more evenly — the answer emerges gradually through the full depth. This distinction is critical for understanding what kind of cognition is happening.

**Training value:** Layers with the highest drift (lowest cosine sim) are doing the most computational work. Concentrating LoRA rank on these layers yields the most efficient fine-tuning — you're augmenting the layers that matter, not the layers that are just passing information through.

**Characteristic patterns:**

| Pattern | Early Layers | Mid Layers | Late Layers | Interpretation |
|---------|-------------|------------|-------------|----------------|
| **Sharp early plateau** | High drift | Low drift | Low drift | Recall — model found answer early |
| **Gradual deep change** | Medium drift | Medium drift | Medium drift | Reasoning — building answer through depth |
| **Late surge** | Low drift | Low drift | High drift | Deliberation — model defers decision to final layers |

**Sanity range:** Cosine similarity 0.8-1.0 for adjacent layers. Activation norm should be positive and stable (not growing or collapsing across layers).

### 2.3 MLP Gate Activations — Knowledge Circuit Specificity

**What it is:** In LLaMA-family models, the MLP uses a gated architecture: `output = down_proj(gate_proj(x) * up_proj(x))`. The `gate_proj(x)` determines which "knowledge neurons" activate. We measure sparsity (fraction of near-zero activations), mean activation, and gate entropy.

**What it means:**

- **High sparsity (>0.8)** → Very few neurons activate. The model is using a *specific, narrow* knowledge circuit. This is characteristic of factual recall — the model "knows" exactly which neurons encode this information.
- **Low sparsity (<0.6)** → Many neurons activate broadly. The model is engaging *distributed* representations, pulling from multiple knowledge stores simultaneously. This indicates *novel combination* — the model is constructing new understanding from existing pieces.
- **Sparsity change between turns** → When gate sparsity decreases for the same topic, the model is recruiting new circuits to handle information it couldn't previously represent with its existing sparse circuits. This is a strong signal of *new knowledge circuit formation* — precisely what LoRA should target.
- **Gate entropy** → High entropy means the activations are varied (some neurons strongly on, others moderately). Low entropy means binary on/off activation. Intermediate entropy during learning suggests the model is in a transitional state — exploring which circuits to use.

**Training value:** Gate sparsity change is the strongest single indicator of knowledge-circuit-level learning. When you see sparsity decrease → increase across a discourse (broadening then refocusing), the model has acquired a new pattern. LoRA applied to FFN layers during this transition captures the emerging circuit.

**Sanity range:** Sparsity 0.5-0.9 for typical inference. Mean activation scale depends on model.

### 2.4 RMSNorm Statistics — Activation Health

**What it is:** RMSNorm normalizes activations before attention and FFN operations. We capture the root-mean-square of activations before each normalization point.

**What it means:**

- **Stable RMS across layers** → Healthy representation flow. The model maintains consistent activation magnitudes.
- **Growing RMS** → Representation expansion. Activations are growing through the network, which can indicate the model is amplifying certain features. Modest growth is normal; rapid growth suggests instability.
- **Collapsing RMS** → Representation collapse. Information is being lost. This is a pathological condition that indicates training damage or mode collapse.
- **RMS divergence between pre-attn and pre-ffn** → If `rms_pre_attn` and `rms_pre_ffn` diverge significantly within a layer, the attention operation is dramatically changing the activation scale, which may indicate attention heads that are over- or under-weighted.

**Training value:** RMSNorm statistics are primarily a *health monitor* for training. During LoRA fine-tuning, monitor these values to detect early signs of training instability (growing or collapsing norms). They don't directly indicate learning, but they detect when learning goes wrong.

**Sanity range:** RMS values should be positive, typically 1-50 depending on model scale. Should be stable (not monotonically increasing or decreasing) across layers.

### 2.5 Q Projections — Retrieval Accuracy

**What it is:** Query vectors determine what the model is *looking for* in the context. We capture query norms and the cosine similarity between Q and K vectors (how well the model's questions match the available answers).

**What it means:**

- **High Q-K cosine** → The model's queries accurately match the keys in the KV cache. The model is *successfully retrieving* what it needs.
- **Low Q-K cosine** → The model is searching for information that doesn't closely match anything stored. This is the retrieval signature of *genuine novelty* — the model's existing representations don't contain what it needs.
- **Q-K cosine dropping across turns** → The conversation is moving into territory where the model's cached representations become increasingly inadequate. This is a strong indicator that fine-tuning the K/V projection layers would help — the model needs better *storage* of the new information.

**Training value:** When Q-K cosine is persistently low, LoRA on K/V projection layers improves storage quality. When it's high but attention entropy is also high, the issue is *processing* rather than *storage* — LoRA on attention output projections is more appropriate.

**Sanity range:** Q-K cosine 0.3-0.9 (varies with context length and task).

### 2.6 Logit Lens — Decision Depth (Phase 4)

**What it is:** At each layer, project the hidden state through the model's unembedding matrix (the same matrix used to produce the final logits) to see what the model "would predict" at that intermediate stage.

**What it means:**

- **Early convergence** (correct prediction emerges in layers 10-20 of 80) → The model is performing rote recall. The answer was "already there" in early representations.
- **Late convergence** (correct prediction emerges in layers 60-80) → The model is performing genuine reasoning. The answer only emerges after extensive processing.
- **Decision depth** = the layer at which the final prediction first appears with high confidence.

**Training value:** Decision depth modulates how we interpret DA. High DA + early decision depth = surprising recall (the model knew something unexpected). High DA + late decision depth = reasoning discovery (the model *computed* something novel). The latter is more indicative of genuine learning and should be weighted higher in training candidate selection.

**Note:** This is the highest-cost signal (~15MB extra memory for full instrumentation). Deferred to Phase 4 until Phases 1-3 prove value.

---

## 3. Learning Signatures: Multi-Signal Patterns

Individual signals are informative. Combined, they form diagnostic *learning signatures* — characteristic multi-signal patterns that indicate specific types of cognitive processing.

### 3.1 The Learning Signature

When genuine learning occurs during a Socratic dialogue turn, we expect the following concurrent signals:

| Signal | Expected Direction | Rationale |
|--------|-------------------|-----------|
| Attention entropy | **Increasing** | Model exploring context for novel connections |
| Residual drift | **Increasing** | Deeper transformation of representations |
| Gate sparsity | **Decreasing then increasing** | Broadening then refocusing of knowledge circuits |
| DA zone (KV cache) | **Elevated** | Dopamine-analog zone activated |
| Novelty (CV entropy) | **Elevated** | Output distribution shows unusual variability |
| Q-K cosine | **Decreasing** | Model's existing representations don't cover new territory |
| RMSNorm | **Stable** | Healthy representation flow (not pathological) |

When all seven signals align, confidence in genuine learning is high. When only KV cache DA is elevated but other signals are flat, the DA may be noise rather than signal.

### 3.2 Recall vs. Reasoning Discrimination

| Signal | Recall | Reasoning |
|--------|--------|-----------|
| Attention entropy | Low (focused retrieval) | High (broad exploration) |
| Residual drift pattern | Front-loaded (early layers) | Distributed (across depth) |
| Gate sparsity | High (narrow circuits) | Lower (distributed activation) |
| Decision depth | Early (layers 10-30) | Late (layers 50-80) |

This discrimination matters because *reasoning-based learning* is more valuable for fine-tuning than *recall-based surprise*. A turn where the model reasons its way to a novel conclusion should be weighted higher than a turn where it retrieves a surprising fact.

### 3.3 Knowledge Consolidation Pattern

Across a multi-turn discourse, knowledge consolidation manifests as:

1. **Turn N:** High attention entropy + low gate sparsity + high residual drift → *Acquisition* (new information entering the network)
2. **Turn N+1:** Decreasing attention entropy + increasing gate sparsity + stabilizing drift → *Integration* (new information being organized into existing circuits)
3. **Turn N+2:** Low attention entropy + high gate sparsity + low drift → *Consolidation* (new information fully integrated, accessible via focused retrieval)

Turns in the *Acquisition* phase are the best training candidates — they capture the moment of maximum information gain.

---

## 4. Enhanced DA Formula

### 4.1 Evolution from Raw to Enhanced

The original DA formula uses only KV cache zone means:

```
DA_raw = mean(layer_stats[70:80])
```

This captures one dimension of learning signal. With forward pass instrumentation, we can construct a richer learning detector:

```
DA_enhanced = w_raw * DA_raw
            + w_attn * normalize(attn_entropy_change)
            + w_resid * residual_drift
            + w_gate * normalize(gate_sparsity_change)
            + w_novelty * novelty
```

### 4.2 Named Formula Variants

| Formula | Weights | When to Use |
|---------|---------|-------------|
| **Raw** | DA_raw only | Baseline, no forward pass data, or when forward pass signals are unreliable |
| **Enhanced** | 0.30/0.20/0.20/0.15/0.15 | Standard operation with instrumented server |
| **Full** | Adds Q-K cosine + decision depth | Research mode with full instrumentation |
| **Custom** | User-specified | Calibration experiments |

Default weights (0.30/0.20/0.20/0.15/0.15) are initial estimates. They should be calibrated against human judgment of learning quality in actual discourse sessions.

### 4.3 Normalization

Each signal operates in a different numerical range:

| Signal | Raw Range | Normalization |
|--------|-----------|--------------|
| DA_raw | 0.001-0.1 | Passthrough (already in working range) |
| Attention entropy | 0-5 nats | `clamp(val / 5.0, 0, 1)` |
| Residual drift | 0-0.3 | `1 - cosine_sim` (already 0-1) |
| Gate sparsity | 0.5-0.9 | `clamp((val - 0.5) / 0.4, 0, 1)` |
| Novelty | 0-1 | Passthrough (CV already bounded) |

### 4.4 Graceful Degradation

When forward pass signals are unavailable (e.g., server doesn't support instrumentation), the formula automatically falls back:

- Missing signals are excluded from the weighted sum
- Total weight is recomputed from available signals only
- With no forward pass data at all, Enhanced formula degrades to Raw

This ensures backward compatibility — the system works with any server, enhanced with any that support instrumentation.

---

## 5. Training Applications

### 5.1 Targeted LoRA Rank Allocation

Standard LoRA applies uniform rank across all layers. With forward pass signals, we can allocate rank proportionally:

```
rank_l = base_rank * (drift_l / mean(drift)) * (1 + attn_entropy_change_l)
```

Layers with higher drift and attention entropy change get more LoRA rank (more capacity for adaptation). Layers that coast get minimal rank (less waste of parameters).

### 5.2 Layer Selection for LoRA

Rather than training all layers, select only those with significant forward pass activity:

```
train_layer_l = (drift_l > threshold_drift) OR (gate_sparsity_change_l > threshold_gate)
```

This can reduce the number of trained layers from 80 to 15-25, dramatically reducing training time while preserving learning quality — because the untrained layers weren't doing meaningful computation anyway.

### 5.3 Training Candidate Quality Scoring

Instead of binary "high DA / low DA" for training candidate selection, compute a continuous quality score:

```
quality = DA_enhanced * (1 + log(1 + residual_drift_max)) * reasoning_bonus
```

Where `reasoning_bonus` = 1.5 if decision depth is late (layers 50+), 1.0 otherwise. This preferentially selects turns where the model performed deep reasoning over turns with surprising but shallow recall.

### 5.4 Training Instability Detection

During LoRA fine-tuning, continuously monitor RMSNorm statistics. Alert conditions:

| Condition | Detection | Action |
|-----------|-----------|--------|
| Norm explosion | RMS > 3x baseline for any layer | Reduce learning rate |
| Norm collapse | RMS < 0.1x baseline for any layer | Early stopping |
| Norm divergence | |rms_pre_attn - rms_pre_ffn| growing | Attention weight regularization |

---

## 6. Memory Cost Analysis

Marking tensors as output-preserved during forward pass has a GPU memory cost:

| Signal | Extra Memory (single token, 80 layers) | Notes |
|--------|---------------------------------------|-------|
| Residual stream | ~2.5 MB | `[n_tokens, hidden_dim]` per layer |
| MLP gates | ~10 MB | `[n_tokens, intermediate_size]` per layer |
| Q projections | ~2.5 MB | `[n_tokens, hidden_dim]` per layer |
| RMSNorm | ~0.5 MB | Small tensors |
| Attention (from Q+K) | ~0 MB | Reuses Q proj + existing K cache |
| **Total** | **~15 MB** | Negligible vs. model size (8-40 GB) |

For multi-token generation (e.g., 512 tokens), multiply by token count — but since we only mark output on the final token of each generation (we care about the model's state at response time, not during autoregressive sampling), the cost remains at the single-token level.

---

## 7. Implementation Architecture

### 7.1 Data Flow

```
┌──────────────────────────────────────────────────────────────┐
│                    Instrumented Server                        │
│                                                              │
│  Forward Pass                                                │
│  ┌─────────┐   ┌─────────┐   ┌─────────┐   ┌─────────┐   │
│  │ Embed   │──▶│ Layer 0 │──▶│ Layer 1 │──▶│ ...     │──▶│
│  └─────────┘   └────┬────┘   └────┬────┘   └────┬────┘   │
│                     │              │              │          │
│              ┌──────┴──────┐ ┌────┴────┐  ┌────┴────┐     │
│              │ attn_weight │ │ residual│  │ gate    │     │
│              │ q_proj      │ │ rmsnorm │  │         │     │
│              └──────┬──────┘ └────┬────┘  └────┬────┘     │
│                     │              │              │          │
│                     ▼              ▼              ▼          │
│              ┌──────────────────────────────────────┐       │
│              │    Statistical Extraction            │       │
│              │    (entropy, norms, cosine, sparsity)│       │
│              └──────────────┬───────────────────────┘       │
│                             │                                │
│                             ▼                                │
│              ┌──────────────────────────────────────┐       │
│              │    JSON Response (conditional)       │       │
│              │    attention_stats: [...]            │       │
│              │    residual_stats:  [...]            │       │
│              │    gate_stats:      [...]            │       │
│              │    rmsnorm_stats:   [...]            │       │
│              └──────────────┬───────────────────────┘       │
└─────────────────────────────┼────────────────────────────────┘
                              │
                              ▼
┌──────────────────────────────────────────────────────────────┐
│                    Rust Backend                               │
│                                                              │
│  ┌──────────────────┐  ┌──────────────────────────┐         │
│  │ RawInternals     │  │ merge_forward_pass_      │         │
│  │ (deserialization)│─▶│ signals()                │         │
│  └──────────────────┘  └───────────┬──────────────┘         │
│                                     │                        │
│                        ┌────────────▼──────────────┐         │
│                        │ aggregate_forward_pass()  │         │
│                        │ → per-turn aggregates     │         │
│                        └────────────┬──────────────┘         │
│                                     │                        │
│                        ┌────────────▼──────────────┐         │
│                        │ compute_da_enhanced()     │         │
│                        │ (optional, configurable)  │         │
│                        └────────────┬──────────────┘         │
│                                     │                        │
│                        ┌────────────▼──────────────┐         │
│                        │ TtTurnData + TtLayerStat  │         │
│                        │ (sent to frontend via IPC)│         │
│                        └───────────────────────────┘         │
└──────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌──────────────────────────────────────────────────────────────┐
│                    Svelte Frontend                            │
│                                                              │
│  ChatPanel ─── AE / RD / GS metrics row                     │
│  LayerReport ── attn_entropy, residual_cosine, gate_sparsity │
│  SignalHistory ── time-series sparklines + correlation matrix │
│  SignalConfig ── 6 checkboxes for forward pass flags         │
└──────────────────────────────────────────────────────────────┘
```

### 7.2 Signal Configuration Presets

| Preset | KV Cache | Logprobs | Attention | Residual | Gate | RMSNorm | Q Proj | Logit Lens |
|--------|---------|----------|-----------|----------|------|---------|--------|-----------|
| Minimal | - | - | - | - | - | - | - | - |
| Light | zones | - | - | - | - | - | - | - |
| **Standard** | zones | top-5 | **yes** | **yes** | - | - | - | - |
| **Full** | heads | top-10 | **yes** | **yes** | **yes** | **yes** | **yes** | - |
| **Research** | heads | top-10 | **yes** | **yes** | **yes** | **yes** | **yes** | **yes** |

Standard is the recommended default: attention + residual provide the highest information value at minimal cost.

### 7.3 Conditional Extraction

All forward pass signals are opt-in via boolean request parameters:
- `return_attention`, `return_residual`, `return_gate`, `return_rmsnorm`, `return_q_proj`, `return_logit_lens`

Servers that don't recognize these parameters simply ignore them. The Rust backend handles missing data gracefully — `Option<Vec<...>>` fields deserialize as `None` for absent JSON keys.

---

## 8. Experimental Protocol

### 8.1 Calibration Experiments

To validate and calibrate the system:

1. **Baseline:** Run 20-turn discourse with Raw DA formula. Record human judgment of which turns involved genuine learning.
2. **Instrumented:** Run same 20 prompts with Standard preset (attention + residual). Compare `DA_enhanced` ranking against human judgment.
3. **Full:** Run with Full preset. Compute correlation between each signal and human learning rating.
4. **Calibrate:** Adjust DA weights to maximize Spearman correlation with human judgment.

### 8.2 LoRA Targeting Experiments

1. **Uniform baseline:** Train LoRA with standard configuration (all layers, uniform rank).
2. **Drift-targeted:** Train LoRA only on high-drift layers (top 30% by residual drift). Compare perplexity improvement.
3. **Gate-targeted:** Train LoRA only on layers with significant gate sparsity change. Compare factual accuracy.
4. **Combined:** Use the full signal suite to select layers and allocate rank. Measure efficiency (improvement per parameter).

### 8.3 Sanity Checks

For any instrumented server response, verify:

| Signal | Expected Range | Pathology |
|--------|---------------|-----------|
| Attention entropy | 0-5 nats | >6 nats = likely bug |
| Cosine similarity | 0.8-1.0 | <0.5 = likely bug |
| Gate sparsity | 0.5-0.9 | <0.3 or >0.95 = unusual |
| RMSNorm values | Positive, stable | Monotonic growth/decay = instability |
| Q-K cosine | 0.3-0.9 | <0.1 = attention failing |

---

## 9. Relationship to Neurotransmitter Zone Model

The forward pass signals enrich, but do not replace, the neurotransmitter zone model:

| Zone | Layers | KV Cache Signal | + Forward Pass |
|------|--------|----------------|----------------|
| **GLU** (0-10) | Glutamate — excitatory input | Activation magnitude | Gate sparsity (encoding specificity) |
| **GABA** (10-20) | GABA — inhibitory regulation | Activation damping | Attention entropy (selective gating) |
| **ACh** (20-50) | Acetylcholine — attention modulation | Coherence patterns | Residual drift (processing depth) |
| **NE** (50-70) | Norepinephrine — arousal/alertness | Novelty response | Q-K cosine (retrieval accuracy) |
| **DA** (70-80) | Dopamine — reward/learning signal | DA mean | Enhanced DA (multi-signal composite) |

The zone model provides the *functional interpretation* (which cognitive system is active). Forward pass signals provide the *mechanistic detail* (how that system is operating). Together, they form a two-level diagnostic: zone for "what" and forward pass for "how."

---

## 10. Future Directions

### 10.1 Three-Dimensional Visualization

The per-layer, per-turn, per-signal data creates a natural three-dimensional space:

- **X axis:** Layer index (0-80) — spatial position in the network
- **Y axis:** Turn index — temporal progression of discourse
- **Z axis / Color:** Signal value — the measurement at each point

This can be rendered as:
- **3D surface plots** — visualize signal propagation through depth and time
- **Layer heatmaps** — 2D slices showing signal intensity across layers for each turn
- **Signal trajectories** — 3D paths tracing how specific signal combinations evolve

Planned: Integration with Cormack-style 3D rendering for interactive exploration of the signal space.

### 10.2 Cross-Signal Correlation Discovery

With sufficient data (50+ turns across multiple discourse sessions), correlation analysis between signal pairs may reveal emergent patterns:

- Which layer-level signals predict turn-level DA most reliably?
- Are there characteristic signal "fingerprints" for different types of learning?
- Do signal patterns differ systematically between model architectures?

### 10.3 Closed-Loop Training

The ultimate application: use real-time forward pass signals to *dynamically adjust training* during LoRA fine-tuning. If attention entropy collapses during training, reduce learning rate. If gate sparsity increases too rapidly, add regularization. The signals become not just an observation tool but a *control signal* for the training loop itself.

---

## Appendix A: Implementation Reference

### Rust Types

```rust
// Per-layer forward pass data (merged into TtLayerStat)
pub attn_entropy: Option<f64>,     // Mean attention head entropy
pub residual_norm: Option<f64>,    // Activation magnitude
pub residual_cosine: Option<f64>,  // Cosine sim with previous layer
pub gate_sparsity: Option<f64>,    // Fraction of near-zero gate activations
pub rms_scale: Option<f64>,        // Average of pre-attn and pre-ffn RMS

// Per-turn aggregates (in TtTurnSignals)
pub attn_entropy: Option<f64>,     // Mean across layers
pub attn_recency: Option<f64>,     // (reserved for future)
pub residual_drift: Option<f64>,   // 1 - mean(cosine_sim)
pub gate_sparsity: Option<f64>,    // Mean across layers
pub decision_depth: Option<f64>,   // (reserved for logit lens)
```

### Frontend Display

| Component | What's Shown | When |
|-----------|-------------|------|
| ChatPanel | AE / RD / GS per turn | When forward pass data present |
| LayerReport | 4 extra columns (AtnEnt, ResCos, GateSp, RMS) | When any layer has forward pass data |
| SignalHistory | 3 extra sparkline traces + correlation columns | When any turn has forward pass data |
| SignalConfig | 6 checkboxes in "Forward Pass" group | Always (in expanded panel) |

### Server Request Parameters

```json
{
  "return_attention": true,
  "return_residual": true,
  "return_gate": true,
  "return_rmsnorm": true,
  "return_q_proj": true,
  "return_logit_lens": true
}
```

### Server Response Format

```json
{
  "internals": {
    "attention_stats": [{"layer_idx": 0, "mean_entropy": 2.3, "max_entropy": 4.1, "recency_ratio": 0.4}],
    "residual_stats": [{"layer_idx": 0, "activation_norm": 12.3, "cosine_sim": 0.95}],
    "gate_stats": [{"layer_idx": 0, "sparsity": 0.72, "mean_activation": 0.03, "gate_entropy": 1.1}],
    "rmsnorm_stats": [{"layer_idx": 0, "rms_pre_attn": 12.3, "rms_pre_ffn": 11.8}],
    "q_proj_stats": [{"layer_idx": 0, "q_norm": 0.45, "q_k_cosine": 0.78}],
    "logit_lens_stats": [{"layer_idx": 0, "top_token": 1234, "top_confidence": 0.85}]
  }
}
```
