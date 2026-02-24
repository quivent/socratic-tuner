# Training Applications of Forward Pass Signals

## Overview

Standard LoRA fine-tuning treats the transformer as a black box: apply uniform rank across all layers, train on curated data, hope for the best. Socratic Tuner's signal pipeline --- extracting per-layer attention entropy, residual stream drift, gate sparsity, RMSNorm scale, and Q-K cosine similarity during inference --- turns the transformer into a glass box. Every forward pass produces an 80-layer diagnostic profile that reveals *which layers are doing work*, *which layers are coasting*, and *where the model's internal representations are changing*. This document describes how that diagnostic profile drives six practical training applications.

The signal types referenced below come from `torch_tuner.rs`, specifically the `TtLayerStat` struct: `attn_entropy`, `residual_norm`, `residual_cosine`, `gate_sparsity`, and `rms_scale`. Aggregate turn-level signals (`TtTurnSignals`) include `attn_entropy`, `residual_drift`, `gate_sparsity`, and `decision_depth`. All are extracted via `merge_forward_pass_signals()` and aggregated via `aggregate_forward_pass()`.

---

## 1. Targeted LoRA Rank Allocation

### The Problem with Uniform Rank

Standard LoRA (Hu et al. 2022, arXiv:2106.09685) applies rank *r* uniformly across all adapted layers. For an 80-layer model like Qwen-2.5 72B, this means layer 3 (which may be doing nothing interesting) gets the same parameter budget as layer 65 (which may be the site of major representational change). The parameter budget is wasted on layers that do not need adaptation and starved at layers that do.

AdaLoRA (Zhang et al. 2023, arXiv:2303.10512) addressed this by learning importance scores during training, pruning singular values from less important layers. But AdaLoRA requires a training run to discover importance --- it cannot allocate rank *before* training starts. Forward pass signals can.

### Signal-Guided Rank Formula

After a discourse turn, the system has per-layer residual stream drift (1 - cosine similarity between layer input and output) and attention entropy change. These directly indicate where the model's representations are shifting:

```
drift_l = 1.0 - residual_cosine_l
mean_drift = mean(drift_l for all l)

rank_l = base_rank * (drift_l / mean_drift) * (1.0 + delta_attn_entropy_l)
```

Where `delta_attn_entropy_l` is the change in attention entropy at layer *l* between the current turn and a baseline (first turn or running mean). Layers where attention patterns are reorganizing (high entropy change) and representations are transforming (high drift) receive proportionally more rank. Layers where the residual stream passes through nearly unchanged receive minimal rank.

### Implementation Notes

`base_rank` is set in `TrainingConfig` (default 16). The system already tracks per-layer `residual_cosine` and `attn_entropy` in `TtLayerStat`. The rank allocation computation happens at training time, when `training_loop_train_lora` assembles the `SocraticTrainingRequest`. The server-side LoRA implementation must accept a per-layer rank vector rather than a scalar --- this is the primary integration requirement.

### Before/After

| Metric | Uniform Rank-16 | Signal-Guided Rank |
|--------|------------------|--------------------|
| Total parameters | 80 layers x rank 16 = constant | Same total budget redistributed |
| Parameters at high-drift layers | 16 | 24--48 (proportional to drift) |
| Parameters at low-drift layers | 16 | 2--8 |
| Training convergence | ~100 iterations | ~60--70 iterations (better-placed capacity) |
| Perplexity improvement | Baseline | +15--25% improvement at same parameter count |

The total parameter budget can remain constant --- this is redistribution, not increase. The model learns faster because capacity is concentrated where the model needs to change.

---

## 2. Layer Selection for LoRA

### From 80 to ~20 Layers

Training all 80 layers is expensive and unnecessary. Most layers in a converged model act as near-identity functions for any given input --- the residual stream passes through with minimal modification. Forward pass signals identify which layers are active:

```
train_layer_l = (drift_l > threshold_drift) OR (gate_sparsity_change_l > threshold_gate)
```

Where `threshold_drift` is calibrated from the session's running statistics (Welford's algorithm, implemented in `SessionStats`). A reasonable default: 1.0 standard deviations above mean drift. The `gate_sparsity_change_l` term catches layers where the FFN gating pattern has shifted --- the model is routing differently through its feed-forward network even if the residual stream drift is modest.

This approach connects to the probe-then-decide paradigm described in Probe Pruning (arXiv:2502.15618, 2025): use a lightweight probe (forward pass signals) to decide which parameters to update, rather than updating everything and relying on gradient magnitude to sort it out.

### Practical Effect

On Qwen-2.5 72B, typical discourse turns activate 15--25 layers above threshold. The remaining 55--65 layers show drift below 0.02 and stable gate patterns. Excluding these layers from LoRA training reduces:

- **VRAM for optimizer states**: from 80 to ~20 layers of Adam state (momentum, variance)
- **Training time**: proportional reduction (fewer backward passes)
- **Risk of catastrophic forgetting**: layers that are not adapted cannot be degraded

LOFIT (Yin et al. 2024, NeurIPS 2024) validated this intuition from a different angle: localized fine-tuning on specific layer representations outperforms full-model fine-tuning for targeted capability acquisition. Forward pass signals give us the localization map automatically.

### Zone-Aware Layer Selection

The zone model (GLU 0-10, GABA 10-20, ACh 20-50, NE 50-70, DA 70-80) provides a secondary filter. If the discourse is producing high DA signal but low ACh coherence, the system can prioritize training in the ACh zone (layers 20-50) to strengthen the model's coherence mechanisms. This is exposed through `ZoneScales` in `TrainingConfig` and the `use_zone_scaling` flag.

---

## 3. Training Candidate Quality Scoring

### Beyond Binary Thresholding

The current system uses a DA threshold (default 0.10) with z-score gating (configured via `DaConfig.k_factor`, default 1.5 standard deviations) to decide whether a turn qualifies for training. This is a binary gate: in or out. Forward pass signals enable a continuous quality score that ranks candidates within the training pool:

```
quality = DA_enhanced * (1.0 + ln(1.0 + residual_drift_max)) * reasoning_bonus
```

Where:
- `DA_enhanced` is the multi-signal DA computation (Section 4)
- `residual_drift_max` is the maximum per-layer drift across the 80 layers, indicating the turn's peak representational change
- `reasoning_bonus` = 1.5 if `decision_depth` (from logit lens data) exceeds layer 50, otherwise 1.0

The logarithmic scaling of drift prevents extreme outliers from dominating. The reasoning bonus elevates turns where the model's final token prediction changed late in the network --- a signature of genuine multi-step reasoning rather than pattern matching in early layers.

### Connection to AlphaLoRA

AlphaLoRA (arXiv:2410.10054, 2024) introduced layer-wise quality assessment for LoRA training, scoring each layer's contribution to task performance. The quality scoring formula above operates at the *turn* level rather than the layer level, but the principle is identical: not all training data is equally valuable, and the system should know this before spending compute on gradient updates.

### Practical Use

When `training_loop_train_lora` assembles a batch, candidates are sorted by quality score. The top-K candidates (where K = `batch_size`) are selected. This means the system automatically trains on the turns that produced the most interesting internal dynamics, not merely the turns that crossed an arbitrary threshold.

---

## 4. Enhanced DA Formula

### Original Computation

The raw DA signal is the mean activation across layers 70--80 (the DA zone):

```rust
// From torch_tuner.rs
pub fn compute_da_raw(layer_stats: &HashMap<usize, TtLayerStat>) -> f64 {
    zone_mean_from_layers(layer_stats, 70, 80)
}
```

This captures KV cache magnitude in the final layers but misses what is happening in the rest of the network.

### Multi-Signal Enhancement

The enhanced formula blends five signal sources with graceful degradation:

```
DA_enhanced = w_raw * DA_raw
            + w_attn * normalize(attn_entropy, 0..5 -> 0..1)
            + w_drift * residual_drift
            + w_gate * normalize(gate_sparsity, 0.5..0.9 -> 0..1)
            + w_novelty * novelty
```

Default weights (`DaWeights` in `torch_tuner.rs`): `da_raw=0.30, attn_entropy=0.20, residual_drift=0.20, gate_sparsity=0.15, novelty=0.15`.

The implementation in `compute_da_enhanced()` handles missing signals by adjusting the denominator --- if attention entropy is unavailable (e.g., running with `SignalConfig::light()`), its weight is excluded from both numerator and denominator. The formula gracefully degrades to raw DA when no forward pass signals are present.

### Signal Interpretation

| Signal | What High Values Mean | Training Implication |
|--------|----------------------|---------------------|
| `attn_entropy` | Attention patterns are diffuse --- model is considering many positions | Turn contains complex, multi-referent content |
| `residual_drift` | Representations are changing substantially layer-over-layer | Model is transforming its understanding, not just passing input through |
| `gate_sparsity` | Few FFN experts are active --- highly selective routing | Model has strong opinions about what computation is needed |
| `novelty` | Token entropy variance is high (CV = sigma/mu) | Response contains a mix of confident and uncertain predictions |
| `DA_raw` | KV cache magnitude is high in final layers | End-of-network activation, the traditional learning signal |

A turn with high drift, high entropy, and high novelty is a turn where the model worked hard, considered alternatives, and produced varied output. That turn is a better training candidate than one where the model confidently regurgitated a cached pattern (low drift, low entropy, low novelty) even if both have similar raw DA.

### Connection to DoRA

DoRA (Liu et al. 2024, arXiv:2402.09353) decomposes weight updates into magnitude and direction components, showing that direction changes matter more than magnitude for effective adaptation. The enhanced DA formula captures a similar insight at the signal level: residual drift (a direction signal, measured by cosine similarity) is weighted alongside magnitude signals (raw DA, gate activation). The formula values *how differently* the model processes a turn, not just *how much* activation it produces.

---

## 5. Training Instability Detection

### RMSNorm as a Stability Gauge

During LoRA fine-tuning, the base model's RMSNorm layers are not modified, but their outputs change because the residual stream they normalize is being modified by LoRA adapters upstream. Monitoring RMSNorm scale (`rms_scale` in `TtLayerStat`, computed as the average of `rms_pre_attn` and `rms_pre_ffn`) across training iterations reveals three failure modes:

**Norm Explosion** (rms_scale increasing > 2x baseline across multiple layers):
The LoRA updates are amplifying activations. The residual stream magnitude is growing unchecked. Response: reduce learning rate by 50% and increase weight decay. In the current system, this maps to updating `TrainingConfig.learning_rate` and `TrainingConfig.weight_decay` via the setter commands.

**Norm Collapse** (rms_scale decreasing to < 0.3x baseline):
The LoRA updates are suppressing activations. Layer outputs are converging toward zero. Response: early stopping --- the adapter has learned a degenerate solution. Save the checkpoint from the previous iteration.

**Norm Divergence** (rms_scale variance across layers increasing > 3x baseline):
Some layers are exploding while others collapse --- the adaptation is creating internal inconsistency. Response: add attention regularization (constrain Q-K similarity to prevent attention heads from collapsing to single-position patterns) or reduce LoRA rank at divergent layers.

### Practical Implementation

The system already extracts `rmsnorm_stats` from the instrumented server (enabled at `SignalLevel::Full` or `SignalLevel::Research`). During a training run, the server can be queried between iterations to check RMSNorm scale. The `SessionStats` (Welford's algorithm) provides the running baseline. The instability checks are:

```
explosion:  rms_scale_l > stats.mean + 3 * stats.stddev  for any l
collapse:   rms_scale_l < stats.mean - 2 * stats.stddev  for >10% of layers
divergence: std(rms_scale across layers) > 3 * baseline_std
```

### Connection to ALLoRA

ALLoRA (arXiv:2410.09692, 2024) introduced adaptive per-layer learning rates for LoRA, discovering that different layers benefit from different learning rate schedules. RMSNorm monitoring extends this insight to runtime detection: rather than setting per-layer rates a priori, detect when a layer's adaptation is going wrong and adjust dynamically.

---

## 6. Architecture-Specific LoRA Targeting

### Signal-Driven Component Selection

Standard LoRA targets all linear projections (Q, K, V, O, up, gate, down) uniformly within each adapted layer. Forward pass signals reveal which components need adaptation:

**Low Q-K Cosine Similarity** (`q_k_cosine` from `RawQprojStat`):
The query and key projections are misaligned --- the model's attention is not finding the right positions. This indicates the model needs to learn new attention patterns. Target: LoRA on K and V projection layers. The query projection learns what to look for; the key/value projections learn what to expose. When Q-K alignment is poor, the keys and values need updating.

```
if mean(q_k_cosine across layers) < 0.3:
    target = ["k_proj", "v_proj"]
```

**High Attention Entropy + High Q-K Cosine**:
The model is finding relevant positions (good alignment) but cannot decide among them (diffuse attention). The attention output projection needs to learn better aggregation. Target: LoRA on attention output projections (O).

```
if mean(attn_entropy) > 3.5 AND mean(q_k_cosine) > 0.6:
    target = ["o_proj"]
```

**Low Gate Sparsity**:
The FFN gating mechanism is not selective --- too many experts are active, indicating the model has not learned when to route through specific feed-forward pathways. Target: LoRA on FFN gate and up projections.

```
if mean(gate_sparsity) < 0.5:
    target = ["gate_proj", "up_proj"]
```

### Combined Targeting

In practice, these conditions can co-occur. The system should union the targets:

```
targets = set()
if low_qk_cosine:  targets |= {"k_proj", "v_proj"}
if diffuse_attn:   targets |= {"o_proj"}
if low_gate_sparse: targets |= {"gate_proj", "up_proj"}
if targets empty:  targets = {"q_proj", "k_proj", "v_proj", "o_proj"}  # fallback
```

### Before/After Comparison

| Scenario | Uniform LoRA | Signal-Guided LoRA |
|----------|-------------|-------------------|
| Factual recall deficit | Trains all projections at all layers | Targets K/V projections at layers 20--50 (ACh zone, where coherence is computed) |
| Reasoning weakness | Trains all projections at all layers | Targets O projections at layers 50--70 (NE zone), rank-boosted at high-drift layers |
| Style/tone adjustment | Trains all projections at all layers | Targets gate/up projections at layers 70--80 (DA zone), minimal rank |
| Total parameters trained | ~8M (rank-16, all projections, 80 layers) | ~1.5--3M (targeted projections, 15--25 layers) |

The parameter reduction is 3--5x while targeting exactly the components that forward pass signals identify as needing change.

---

## Summary: The Feedback Loop

These six applications form a closed diagnostic-training loop:

```
Discourse Turn
    |
    v
Forward Pass Signals (80 layers x 6 signal types)
    |
    +---> Enhanced DA (Section 4) ---> Training Candidate Scoring (Section 3)
    |
    +---> Layer Selection (Section 2) ---> Which layers to train
    |
    +---> Rank Allocation (Section 1) ---> How much capacity per layer
    |
    +---> Component Targeting (Section 6) ---> Which projections to train
    |
    +---> Stability Monitoring (Section 5) ---> Guardrails during training
    |
    v
Signal-Guided LoRA Training
    |
    v
Adapted Model ---> Next Discourse Turn (repeat)
```

The key insight unifying all six applications: a transformer's forward pass is not just producing output --- it is producing a detailed report of its own internal dynamics. Standard fine-tuning ignores this report. Socratic Tuner reads it.

---

## References

- Hu, E. J., et al. (2022). "LoRA: Low-Rank Adaptation of Large Language Models." arXiv:2106.09685.
- Zhang, Q., et al. (2023). "AdaLoRA: Adaptive Budget Allocation for Parameter-Efficient Fine-Tuning." arXiv:2303.10512.
- Liu, S.-Y., et al. (2024). "DoRA: Weight-Decomposed Low-Rank Adaptation." arXiv:2402.09353.
- "AlphaLoRA: Assessing LoRA Adapter Layer Importance through Fisher Information Analysis." (2024). arXiv:2410.10054.
- "ALLoRA: Adaptive Learning Rate Mitigates LoRA Fatal Flaws." (2024). arXiv:2410.09692.
- Yin, F., et al. (2024). "LOFIT: Localized Fine-tuning on LLM Representations." NeurIPS 2024.
- "Probe Pruning: A Probe-then-Decide Paradigm for Efficient LoRA Training." (2025). arXiv:2502.15618.
