# Signal Extraction Atlas

**Version:** 1.0
**Date:** 2026-02-24
**System:** Socratic Tuner (Tauri/Rust + Svelte)
**Reference Model:** LLaMA 3.3 70B Instruct (80 layers, 64 heads, d_model=8192, SwiGLU MLP)
**Inference Servers:** MLX fork (local, Metal) · llama.cpp fork (remote, CUDA)
**Signal Types:** 9 classes, 20 per-layer fields, 12 per-turn aggregates

---

## Table of Contents

- [S0. The Signal Landscape](#s0-the-signal-landscape)
- [S1. The Observation Pipeline](#s1-the-observation-pipeline)
- [S2. KV Cache (layer_stats)](#s2-kv-cache-layer_stats)
- [S3. Attention (attention_stats)](#s3-attention-attention_stats)
- [S4. Residual Stream (residual_stats)](#s4-residual-stream-residual_stats)
- [S5. MLP Gates (gate_stats)](#s5-mlp-gates-gate_stats)
- [S6. RMSNorm (rmsnorm_stats)](#s6-rmsnorm-rmsnorm_stats)
- [S7. Q-Projection (q_proj_stats)](#s7-q-projection-q_proj_stats)
- [S8. Logit Lens (logit_lens_stats)](#s8-logit-lens-logit_lens_stats)
- [S9. Entropy Lens (entropy_lens_stats)](#s9-entropy-lens-entropy_lens_stats)
- [S10. Spectral Analysis (spectral_stats)](#s10-spectral-analysis-spectral_stats)
- [S11. Zone Profiles](#s11-zone-profiles)
- [S12. Cross-Signal Relationships](#s12-cross-signal-relationships)
- [S13. Learning Signature Patterns](#s13-learning-signature-patterns)
- [S14. Signal Presets & Practical Usage](#s14-signal-presets--practical-usage)
- [A1. Quick Reference Tables](#a1-quick-reference-tables)
- [A2. Glossary of Symbols](#a2-glossary-of-symbols)

---

## S0. The Signal Landscape

### Transformer X-Ray

Every forward pass through the 80-layer LLaMA 3.3 70B model produces extractable signals at 9 distinct points. This diagram annotates all extraction sites on a single transformer block:

```
                              ╔══════════════════════════════════════════════════════════╗
                              ║              TRANSFORMER BLOCK (layer l)                 ║
                              ║                                                          ║
   Input                      ║    ┌─────────────────────────────┐                       ║
   x_l ─────────────────────────►  │ ❻ RMSNorm (pre-attention)   │── rms_pre_attn ─────────► rmsnorm_stats
                              ║    └──────────────┬──────────────┘                       ║
                              ║                   │                                      ║
                              ║                   ▼                                      ║
                              ║    ┌──────────────────────────────┐                      ║
                              ║    │  Q = W_Q · x                 │── q_norm ────────────► ❼ q_proj_stats
                              ║    │  K = W_K · x    Attention    │── q_k_cosine          ║
                              ║    │  V = W_V · x                 │                      ║
                              ║    │                              │                      ║
                              ║    │  A = softmax(QK^T / √d_k)   │── mean_entropy ──────► ❸ attention_stats
                              ║    │                              │── max_entropy          ║
                              ║    │  KV Cache ← K, V            │── recency_ratio        ║
                              ║    │                              │                      ║
                              ║    │  ❷ KV Cache readout ─────────│── mean_abs_k ────────► layer_stats
                              ║    │                              │── mean_abs_v           ║
                              ║    │                              │── max_abs              ║
                              ║    │                              │── std_dev              ║
                              ║    │                              │── sparsity             ║
                              ║    └──────────────┬──────────────┘                       ║
                              ║                   │                                      ║
                              ║                   ▼ (residual add)                       ║
                              ║    ┌──────────────────────────────┐                      ║
                              ║    │ ❹ Residual stream            │── activation_norm ───► residual_stats
                              ║    │    x_l' = x_l + attn(x_l)   │── cosine_sim           ║
                              ║    └──────────────┬──────────────┘                       ║
                              ║                   │                                      ║
                              ║    ┌──────────────┴──────────────┐                       ║
                              ║    │ ❻ RMSNorm (pre-FFN)          │── rms_pre_ffn ────────► rmsnorm_stats
                              ║    └──────────────┬──────────────┘                       ║
                              ║                   │                                      ║
                              ║                   ▼                                      ║
                              ║    ┌──────────────────────────────┐                      ║
                              ║    │ ❺ SwiGLU MLP                 │                      ║
                              ║    │   gate = SiLU(W_gate · x)    │── sparsity ──────────► gate_stats
                              ║    │   up   = W_up · x            │── mean_activation      ║
                              ║    │   out  = W_down·(gate * up)  │── gate_entropy          ║
                              ║    └──────────────┬──────────────┘                       ║
                              ║                   │                                      ║
                              ║                   ▼ (residual add)                       ║
   Output                     ║    x_{l+1} = x_l' + ffn(x_l')                            ║
   x_{l+1} ◄──────────────────║                                                          ║
                              ║    ┌─────────────────────────────┐                       ║
                              ║    │ ❽ Logit Lens (post-hoc)      │── top_token ─────────► logit_lens_stats
                              ║    │   logits_l = W_U · x_{l+1}  │── top_confidence        ║
                              ║    │ ❾ Entropy Lens (post-hoc)    │── entropy ───────────► entropy_lens_stats
                              ║    │   H(softmax(W_U · x_{l+1})) │── entropy_derivative    ║
                              ║    │ ❿ Spectral (post-hoc)        │── centroid ──────────► spectral_stats
                              ║    │   FFT(x_{l+1})               │── bandwidth             ║
                              ║    │                              │── rolloff               ║
                              ║    └─────────────────────────────┘                       ║
                              ╚══════════════════════════════════════════════════════════╝
```

### Signal Census

| # | Signal Class | Per-Layer Fields | Turn Aggregates | Source Tensor | HTTP Key | Preset |
|---|-------------|-----------------|-----------------|---------------|----------|--------|
| S2 | KV Cache | mean, max, mean_abs_k, mean_abs_v, std_dev, sparsity | DA_raw, zone_summary | K, V cache | `layer_stats` | Light+ |
| S3 | Attention | attn_entropy | attn_entropy, attn_recency | softmax(QK^T/√d_k) | `attn_stats` | Standard+ |
| S4 | Residual Stream | residual_norm, residual_cosine | residual_drift | x_l, x_{l+1} | `residual_stats` | Standard+ |
| S5 | MLP Gates | gate_sparsity | gate_sparsity | gate_proj(x) | `gate_stats` | Full+ |
| S6 | RMSNorm | rms_scale | — | RMS(x) pre-attn/FFN | `rmsnorm_stats` | Full+ |
| S7 | Q-Projection | q_proj_norm, q_k_cosine | — | W_Q · x, K | `q_proj_stats` | Full+ |
| S8 | Logit Lens | logit_confidence, logit_top_token | decision_depth | W_U · x_l | `logit_lens_stats` | Research |
| S9 | Entropy Lens | entropy_lens, entropy_lens_deriv | entropy_profile_slope | H(softmax(W_U · x_l)) | `entropy_lens_stats` | Standard+ |
| S10 | Spectral | spectral_centroid, spectral_bandwidth, spectral_rolloff | spectral_complexity | FFT(x_l) | `spectral_stats` | Full+ |

### Zone Map

80 transformer layers partitioned into 5 neurotransmitter-analog zones:

```
  Layer:  0         10        20                  50              70        80
          │          │         │                   │               │         │
          ├──────────┼─────────┼───────────────────┼───────────────┼─────────┤
          │   GLU    │  GABA   │       ACh         │      NE       │   DA    │
          │ #4ade80  │ #60a5fa │     #facc15       │    #c084fc    │ #f87171 │
          │ ████████ │ ████████│ ████████████████  │ ██████████████│ ████████│
          │ 10 lyrs  │ 10 lyrs │     30 lyrs       │    20 lyrs    │ 10 lyrs │
          ├──────────┼─────────┼───────────────────┼───────────────┼─────────┤
          │Glutamate │ GABA    │ Acetylcholine     │Norepinephrine │Dopamine │
          │Foundation│Inhibit  │ Coherence         │ Arousal       │Decision │
          │& encoding│& filter │ & reasoning       │ & novelty     │& learn  │
          └──────────┴─────────┴───────────────────┴───────────────┴─────────┘
```

**Code sources:**
- Backend: `src-tauri/src/torch_tuner.rs:17-23` — `ZONES` constant
- Frontend: `src/lib/zoneConstants.js:18-24` — `ZONE_RANGES` array
- Colors: `src/lib/zoneConstants.js:9-16` — `ZONE_COLORS` object

---

## S1. The Observation Pipeline

### Data Flow

```
  ┌──────────────┐     Tauri IPC      ┌───────────────────┐      HTTP POST       ┌─────────────────────┐
  │  Svelte UI   │ ──────────────────► │   Rust Backend    │ ───────────────────► │  Inference Server   │
  │              │                     │                   │   /v1/chat/          │  (MLX or llama.cpp) │
  │  ChatPanel   │                     │  build_turn_data  │   completions        │                     │
  │  LayerReport │                     │                   │                      │  Forward pass with  │
  │  SignalHist  │                     │  merge_fwd_pass   │                      │  signal extraction  │
  │              │ ◄────────────────── │  aggregate_fwd    │ ◄─────────────────── │  hooks at each      │
  │  Display     │     TtTurnData      │  compute_da       │   RawResponse +      │  transformer block  │
  └──────────────┘                     └───────────────────┘   RawInternals       └─────────────────────┘
```

### Code Path Table

| Stage | Function | File | Line |
|-------|----------|------|------|
| Request config | `SignalConfig::from_preset()` | `torch_tuner.rs` | 1303 |
| Send to server | `server_post()` | `mlx.rs` | (generic HTTP POST helper) |
| Parse response | `RawResponse`, `RawInternals` | `torch_tuner.rs` | 143-209 |
| Build layer_stats | `build_layer_stats_from_raw()` | `torch_tuner.rs` | (builds HashMap<usize, TtLayerStat>) |
| Merge forward pass | `merge_forward_pass_signals()` | `torch_tuner.rs` | 654 |
| Zone summary | `extract_zone_summary()` | `torch_tuner.rs` | 915 |
| Forward aggregates | `aggregate_forward_pass()` | `torch_tuner.rs` | 798 |
| Raw DA | `compute_da_raw()` | `torch_tuner.rs` | 631 |
| Enhanced DA | `compute_da_enhanced()` | `torch_tuner.rs` | 879 |
| Z-score | `SessionStats::z_score()` | `torch_tuner.rs` | 623 |
| Assemble turn | `build_turn_data()` | `torch_tuner.rs` | 959 |

### Signal Source Priority

When building `TtTurnData`, signals are resolved in priority order:

```
  ┌─── Priority 1: internals.tokens (MLX per-token data)
  │        Provides: entropy, confidence, head_signals, zone_signals
  │
  ├─── Priority 2: choices[0].logprobs (OpenAI standard)
  │        Provides: synthesized entropy + confidence per token
  │
  ├─── Priority 3: internals.layer_stats + head_signals (llama.cpp)
  │        Provides: KV cache per-layer fields
  │
  └─── Priority 4: internals.zone_summary (pre-aggregated)
           Provides: zone means only (lowest fidelity)

  Forward pass signals (attn, residual, gate, rmsnorm, q_proj, logit_lens,
  entropy_lens, spectral) are always merged from their dedicated arrays
  via merge_forward_pass_signals().
```

---

## S2. KV Cache (layer_stats)

### Source

The key and value tensors written to the KV cache after each attention operation:

```
  ┌────────────────────────────────────────────┐
  │            Attention Sublayer               │
  │                                            │
  │   Q ──►┐                                   │
  │        ├──► softmax(QK^T / √d_k) · V ──►  │
  │   K ──►┘         ▲                         │
  │   V ──────────────┘                        │
  │                                            │
  │   ❷ K, V → KV Cache (retained)            │
  │      Extraction reads from cached tensors  │
  └────────────────────────────────────────────┘
```

For LLaMA 3.3 70B: K[80 layers × seq_len × 64 heads × 128 dim], V same shape.

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `mean_abs_k` | `(1/n) Σ \|K_i\|` |
| `mean_abs_v` | `(1/n) Σ \|V_i\|` |
| `max_abs` | `max(\|K_i\|, \|V_i\|)` |
| `std_dev` | `√((1/N)Σx² − ((1/N)Σx)²)` |
| `sparsity` | `count(\|x\| < 0.01) / N` |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `mean` | f64 | 0.001–0.1 | magnitude | `.toFixed(5)` |
| `max` | f64 | 0.01–1.0 | magnitude | `.toFixed(5)` |
| `mean_abs_k` | f64 | 0.001–0.1 | magnitude | `.toFixed(5)` |
| `mean_abs_v` | f64 | 0.001–0.1 | magnitude | `.toFixed(5)` |
| `std_dev` | f64 | 0.001–0.05 | magnitude | `.toExponential(2)` |
| `sparsity` | f64 | 0.3–0.9 | fraction | `.toFixed(3)` |

### Turn Aggregates

| Aggregate | Formula | Range | Meaning |
|-----------|---------|-------|---------|
| `DA_raw` | `(1/10) Σ_{l=70}^{79} layer_stat_mean_l` | 0.001–0.1 | DA zone activation intensity |
| `zone_summary[zone]` | mean of `mean` across zone's layer range | 0.001–0.1 | Per-zone activation |
| `quality` | equals DA_raw | 0.001–0.1 | Alias for DA_raw |
| `coherence` | `zone_mean_from_layers(20, 50)` — ACh zone mean | 0.001–0.1 | Reasoning coherence proxy |

### Zone Behavior

Expected `mean` values per zone during a reasoning turn:

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░                         0.030
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░                    0.040
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░         0.060
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░            0.055
  DA   (70-80) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░     0.065
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `mean` (DA zone) | 0.03200 | 0.05100 | 0.07800 |
| `sparsity` (DA) | 0.82 | 0.71 | 0.58 |
| `std_dev` (DA) | 0.00800 | 0.01200 | 0.02100 |
| `DA_raw` | 0.032 | 0.051 | 0.078 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| DA_raw ▲ | Deeper layers encoding more strongly — possible learning |
| sparsity ▼ across zones | Representations broadening — information intake |
| std_dev ▲ in NE/DA | High variance in deep layers — novel content being processed |
| zone gradient ▲ (GLU < DA) | Progressive amplification — classic learning cascade |

### Cross-References

- DA formula: [S12. Cross-Signal Relationships](#s12-cross-signal-relationships)
- Zone model: [S11. Zone Profiles](#s11-zone-profiles)
- Corpus: `01-signal-taxonomy.md` §2.1
- Code: `torch_tuner.rs:183-190` (RawLayerStat), `torch_tuner.rs:631-633` (compute_da_raw)

---

## S3. Attention (attention_stats)

### Source

The attention weight matrix after softmax, computed per head per layer:

```
  ┌──────────────────────────────────────────┐
  │    A = softmax(QK^T / √d_k)             │
  │                                          │
  │    64 heads × [seq_len × seq_len]        │
  │                                          │
  │    A_{ij} = how much position i          │
  │             attends to position j        │
  │                                          │
  │    ❸ Extract entropy of last-token row   │
  └──────────────────────────────────────────┘
```

Strongest single forward pass indicator of learning mode vs. recall mode.

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `mean_entropy` | `(1/H) Σ_h H(A_h)` where `H(A) = −Σ_j A_{last,j} ln(A_{last,j})` |
| `max_entropy` | `max_h H(A_h)` |
| `recency_ratio` | fraction of attention weight on last 20% of context |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `attn_entropy` | f64 | 0–6 | nats | `.toFixed(3)` |

### Turn Aggregates

| Aggregate | Formula | Range | Meaning |
|-----------|---------|-------|---------|
| `attn_entropy` | mean of per-layer `attn_entropy` | 0–6 nats | Overall attention breadth |
| `attn_recency` | (reserved — not yet computed) | 0–1 | Recent vs. distant focus |

### Zone Behavior

Expected `attn_entropy` values per zone during a reasoning turn:

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░░░░                      2.1 nats
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░                    2.3 nats
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░         3.4 nats
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░            3.1 nats
  DA   (70-80) ░░░░░░░░░░░░░░░░░░░░░░░░░░                2.7 nats
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `attn_entropy` (mean) | 1.8 | 3.2 | 4.1 |
| `attn_entropy` (DA zone) | 1.5 | 2.7 | 3.8 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| attn_entropy ▲ | Heads exploring broader context — model searching |
| attn_entropy ▲ in ACh zone | Broad reasoning integration across mid-layers |
| attn_entropy ▼ uniform | Entropy collapse — pathological if sustained (Zhai et al., 2023) |
| attn_entropy ▲ + DA_raw ▲ | Strong learning candidate |
| attn_entropy ▲ + DA_raw ▽ | Confusion — model is struggling, not learning |

### Cross-References

- Learning signature: `02-learning-signatures.md` §1
- Entropy collapse: `02-learning-signatures.md` §4.2
- Code: `torch_tuner.rs:234-241` (RawAttnStat), `torch_tuner.rs:799-803` (aggregate)
- Paper: Zhai et al. (2023), arXiv:2303.06296

---

## S4. Residual Stream (residual_stats)

### Source

The main information highway through the transformer — every layer reads from and writes to it:

```
  ┌────────────────────────────────────────────┐
  │    x_{l+1} = x_l + attn_l(x_l) + ffn_l(x_l)    │
  │                                            │
  │    ❹ Extract at the residual connection    │
  │       after attention sublayer             │
  │                                            │
  │    Measure: how much did this layer        │
  │    change the representation?              │
  └────────────────────────────────────────────┘
```

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `activation_norm` | `‖x_l‖₂ = √(Σ x_{l,i}²)` |
| `cosine_sim` | `cos(x_l, x_{l−1}) = (x_l · x_{l−1}) / (‖x_l‖ · ‖x_{l−1}‖)` |
| `residual_drift` (turn) | `1 − (1/L) Σ cosine_sim_l` |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `residual_norm` | f64 | 10–500 | L2 magnitude | `.toFixed(1)` |
| `residual_cosine` | f64 | 0.8–1.0 | similarity | `.toFixed(4)` |

### Turn Aggregates

| Aggregate | Formula | Range | Meaning |
|-----------|---------|-------|---------|
| `residual_drift` | `1.0 − mean(cosine_sim)` | 0–0.2 | Total representational transformation |

### Zone Behavior

Expected `residual_cosine` per zone (higher = less change):

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░     0.97 (coasting)
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░      0.96
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░           0.92 (working)
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░         0.93
  DA   (70-80) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░          0.93
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `residual_drift` | 0.02 | 0.06 | 0.12 |
| `cosine_sim` (ACh mean) | 0.97 | 0.92 | 0.85 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| drift ▲ | Deep processing — model doing substantial computational work |
| drift front-loaded (GLU/GABA low cos) | Recall: answer retrieved early |
| drift distributed (ACh/NE low cos) | Reasoning: answer emerges through depth |
| drift late-surge (DA low cos) | Deliberation: model defers decision |
| drift ▲ + stable RMS | Healthy transformation — LoRA-targetable |
| drift ▲ + RMS explosion | Pathological — halt training |

### Cross-References

- Drift patterns: `01-signal-taxonomy.md` §3.2
- LoRA targeting: `03-training-applications.md`
- Code: `torch_tuner.rs:243-250` (RawResidualStat), `torch_tuner.rs:805-809` (aggregate)
- Paper: Elhage et al. (2022), arXiv:2209.10652

---

## S5. MLP Gates (gate_stats)

### Source

The SwiGLU gated feed-forward network, standard in LLaMA-family models:

```
  ┌────────────────────────────────────────────┐
  │    SwiGLU MLP                              │
  │                                            │
  │    gate = SiLU(W_gate · x)   ← ❺ extract  │
  │    up   = W_up · x                         │
  │    out  = W_down · (gate * up)             │
  │                                            │
  │    gate_proj(x) ∈ R^{32768} for 70B        │
  │    (4 × d_model = 4 × 8192)               │
  └────────────────────────────────────────────┘
```

Gate sparsity is the strongest single indicator of knowledge-circuit-level reorganization.

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `sparsity` | `count(\|gate_proj(x)_i\| < ε) / d` |
| `mean_activation` | `(1/d) Σ \|gate_proj(x)_i\|` |
| `gate_entropy` | `H(normalize(\|gate_proj(x)\|))` |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `gate_sparsity` | f64 | 0.5–0.9 | fraction | `.toFixed(3)` |

### Turn Aggregates

| Aggregate | Formula | Range | Meaning |
|-----------|---------|-------|---------|
| `gate_sparsity` | mean of per-layer `gate_sparsity` | 0.5–0.9 | Overall MLP selectivity |

### Zone Behavior

Expected `gate_sparsity` per zone during reasoning:

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░    0.82 (focused)
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░      0.78
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░             0.65 (broad)
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░           0.68
  DA   (70-80) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        0.74
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `gate_sparsity` (mean) | 0.85 | 0.68 | 0.55 |
| `gate_sparsity` (ACh zone) | 0.83 | 0.62 | 0.48 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| sparsity ▼ | Circuits broadening — model recruiting new neurons for novel concept |
| sparsity ▲ | Circuits refocusing — model organizing information efficiently |
| sparsity ▼ then ▲ (U-shape) | Knowledge circuit formation — the hallmark of genuine learning |
| sparsity → 1.0 monotonically | Dead neurons — pathological (§4.3 of 02-learning-signatures.md) |
| sparsity ▼ in ACh + NE | Distributed reasoning across mid-to-deep layers |

### Cross-References

- U-shape pattern: `02-learning-signatures.md` §1
- Dead neuron detection: `02-learning-signatures.md` §4.3
- Factual neurons: Geva et al. (2021), Meng et al. (2022)
- Code: `torch_tuner.rs:252-258` (RawGateStat), `torch_tuner.rs:811-815` (aggregate)

---

## S6. RMSNorm (rmsnorm_stats)

### Source

RMS Layer Normalization applied before each sublayer in the transformer block:

```
  ┌────────────────────────────────────────────┐
  │    RMSNorm(x) = x / RMS(x) · γ           │
  │    where RMS(x) = √((1/d) Σ x_i²)        │
  │                                            │
  │    ❻ Extract RMS value before norm:        │
  │       - rms_pre_attn (before attention)    │
  │       - rms_pre_ffn  (before MLP)          │
  │       - rms_scale = avg of both            │
  └────────────────────────────────────────────┘
```

This signal is a **health monitor**, not a learning indicator.

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `rms_pre_attn` | `√((1/d) Σ x_i²)` before attention sublayer norm |
| `rms_pre_ffn` | `√((1/d) Σ x_i²)` before FFN sublayer norm |
| `rms_scale` | `(rms_pre_attn + rms_pre_ffn) / 2` |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `rms_scale` | f64 | 1–50 | magnitude | `.toFixed(2)` |

### Turn Aggregates

No dedicated turn-level aggregate. RMS is monitored per-layer for stability.

### Zone Behavior

Expected `rms_scale` should be approximately uniform across zones:

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░           ~15
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░          ~16
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        ~17
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░        ~17
  DA   (70-80) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░         ~16
```

Approximate uniformity is healthy. Monotonic growth or collapse signals pathology.

### Example Values

| Field | Healthy Turn | RMS Explosion | RMS Collapse |
|-------|-------------|---------------|-------------|
| `rms_scale` (mean) | 16.3 | 85.7 | 0.8 |
| `rms_scale` (max) | 21.0 | 312.0 | 1.2 |
| `rms_scale` (min) | 12.1 | 4.5 | 0.01 |

### Learning Signatures

| Condition | Detection Rule | Action |
|-----------|---------------|--------|
| Norm explosion | RMS > 3× baseline for any layer | Reduce learning rate |
| Norm collapse | RMS < 0.1× baseline for any layer | Early stopping |
| Norm divergence | \|rms_pre_attn − rms_pre_ffn\| growing | Attention weight regularization |
| Stable | RMS within ±30% of session mean | Healthy — continue |

### Cross-References

- Pathology detection: `02-learning-signatures.md` §4.1
- Training stability: `01-signal-taxonomy.md` §3.4
- Code: `torch_tuner.rs:260-265` (RawRmsnormStat)
- Paper: Zhai et al. (2023), arXiv:2303.06296

---

## S7. Q-Projection (q_proj_stats)

### Source

The query vectors produced by the Q projection matrix in the attention mechanism:

```
  ┌────────────────────────────────────────────┐
  │    Q = W_Q · x    (d_model → d_model)      │
  │    K = W_K · x                             │
  │                                            │
  │    ❼ Extract Q norm + Q-K alignment:       │
  │       q_norm = ‖Q_last‖₂                   │
  │       q_k_cosine = cos(Q_last, K_best)     │
  └────────────────────────────────────────────┘
```

Disambiguates two failure modes: lacking information vs. failing to integrate it.

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `q_norm` | `‖Q_{last}‖₂` (L2 norm of query vector for last token) |
| `q_k_cosine` | `cos(Q_{last}, K_{best})` or `mean_j cos(Q_{last}, K_j)` |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `q_proj_norm` | f64 | 1–100 | magnitude | `.toFixed(2)` |
| `q_k_cosine` | f64 | 0.1–0.9 | similarity | `.toFixed(3)` |

### Turn Aggregates

No dedicated turn-level aggregate. Q-K cosine is analyzed per-layer for zone-level diagnostics.

### Zone Behavior

Expected `q_k_cosine` per zone during reasoning:

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░     0.75 (high match)
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░       0.72
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░             0.58 (lower match)
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░           0.62
  DA   (70-80) ░░░░░░░░░░░░░░░░░░░░░░░░░░               0.52 (novelty region)
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `q_k_cosine` (mean) | 0.78 | 0.55 | 0.35 |
| `q_k_cosine` (DA zone) | 0.72 | 0.48 | 0.28 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| q_k_cosine ▼ | Existing query templates fail — genuine novelty |
| q_k_cosine ▼ + attn_entropy ▲ | Model lacks relevant stored information — train K/V projections |
| q_k_cosine ▲ + attn_entropy ▲ | Model has information but can't integrate — train output projections |
| q_k_cosine ▼ across turns | Conversation moving into uncharted territory |

### Cross-References

- Failure mode disambiguation: `01-signal-taxonomy.md` §3.5
- LoRA layer targeting: `03-training-applications.md`
- Code: `torch_tuner.rs:267-272` (RawQprojStat)

---

## S8. Logit Lens (logit_lens_stats)

### Source

At each layer, project the hidden state through the unembedding matrix to see what the model "would predict" at that intermediate stage:

```
  ┌────────────────────────────────────────────┐
  │    Logit Lens (post-hoc computation)       │
  │                                            │
  │    logits_l = W_U · x_l                    │
  │    prediction_l = argmax(softmax(logits_l))│
  │    confidence_l = max(softmax(logits_l))   │
  │                                            │
  │    ❽ Extract top token + confidence at     │
  │       each layer depth                     │
  └────────────────────────────────────────────┘
```

Highest-cost signal — gated behind Research preset (~30 MB extra memory).

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `top_token` | `argmax(W_U · x_l)` (vocabulary index) |
| `top_confidence` | `max(softmax(W_U · x_l))` |
| `decision_depth` (turn) | earliest layer where final prediction appears with confidence > 0.5, normalized to [0, 1] |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `logit_confidence` | f64 | 0–1.0 | probability | `.toFixed(3)` |
| `logit_top_token` | i32 | 0–128255 | token ID | integer |

### Turn Aggregates

| Aggregate | Formula | Range | Meaning |
|-----------|---------|-------|---------|
| `decision_depth` | first layer with confidence > 0.5, normalized | 0–1 | 0 = early (recall), 1 = late (reasoning) |

### Zone Behavior

Expected `logit_confidence` per zone — reveals where the decision forms:

```
  GLU  (0-10)  ░░░░░░                                    0.05 (undecided)
  GABA (10-20) ░░░░░░░░░                                 0.08
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░                     0.22
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░         0.55
  DA   (70-80) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  0.85
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `decision_depth` | 0.18 (layer ~14) | 0.72 (layer ~58) | 0.88 (layer ~70) |
| `logit_confidence` (layer 20) | 0.65 | 0.08 | 0.04 |
| `logit_confidence` (layer 70) | 0.92 | 0.45 | 0.30 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| decision_depth → 0 (early) | Rote recall — answer was already in early representations |
| decision_depth → 1 (late) | Genuine reasoning — answer emerged through full network depth |
| High DA + early depth | Surprising recall — model knew something unexpected |
| High DA + late depth | Reasoning discovery — highest value training candidate |
| confidence never > 0.5 | Model never committed — maximum depth (1.0), confusion possible |

### Cross-References

- Decision depth semantics: `01-signal-taxonomy.md` §3.6
- Logit lens origin: nostalgebraist (2020), Belrose et al. (2023)
- Code: `torch_tuner.rs:274-279` (RawLogitLensStat), `torch_tuner.rs:820-837` (decision_depth)
- llama.cpp API: `llama_model_get_output_tensor()` in `include/llama.h`

---

## S9. Entropy Lens (entropy_lens_stats)

### Source

Project each layer's hidden state through the unembedding matrix, compute softmax, then measure Shannon entropy — discarding everything except the scalar entropy value:

```
  ┌────────────────────────────────────────────┐
  │    Entropy Lens (post-hoc computation)     │
  │                                            │
  │    p_l = softmax(W_U · x_l)               │
  │    H_l = −Σ p_i ln(p_i)                   │
  │    dH_l = H_l − H_{l−1}                   │
  │                                            │
  │    ❾ Extract entropy + derivative at       │
  │       each layer depth                     │
  └────────────────────────────────────────────┘
```

Zero-cost extension of the logit lens — retains only the entropy scalar.

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `entropy` | `H(l) = −Σ_i p_i ln(p_i)` where `p = softmax(x_l · W_U^T)` |
| `entropy_derivative` | `H(l) − H(l−1)` — negative means narrowing |
| `entropy_profile_slope` (turn) | linear regression slope of entropy across all layers |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `entropy_lens` | f64 | 0–12 | nats | `.toFixed(2)` |
| `entropy_lens_deriv` | f64 | −2–2 | nats/layer | `.toFixed(3)` |

### Turn Aggregates

| Aggregate | Formula | Range | Meaning |
|-----------|---------|-------|---------|
| `entropy_profile_slope` | slope of linear regression `H(l)` vs. `l` | −0.1–0 | Steep negative = retrieval; near-zero = reasoning |

### Zone Behavior

Expected `entropy_lens` per zone — entropy profile from high (uncertain) to low (decided):

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  9.5 nats (high)
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░      8.2 nats
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░             6.5 nats
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░                     4.8 nats
  DA   (70-80) ░░░░░░░░░░░░░                              2.5 nats (low)
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `entropy_profile_slope` | −0.095 (steep) | −0.040 (gradual) | −0.025 (flat) |
| `entropy_lens` (layer 10) | 5.2 | 9.1 | 9.8 |
| `entropy_lens` (layer 70) | 0.8 | 4.2 | 6.5 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| slope steep negative (< −0.07) | Retrieval: model narrows early, already knows |
| slope near-zero (> −0.03) | Reasoning: model deliberates throughout full depth |
| slope positive (> 0) | Anomalous: entropy *increasing* with depth — investigate |
| flat entropy through NE+DA | Model genuinely undecided at deep layers — learning candidate |

### Cross-References

- Entropy profiling technique: `07-extraction-frontier.md` §1
- Paper: Kalouli et al. (2025), arXiv:2502.16570
- Code: `torch_tuner.rs:281-286` (RawEntropyLensStat), `torch_tuner.rs:839-861` (slope)
- MLX: `mlx_lm/internals_fwd.py` — `fwd_compute_entropy_lens()`

---

## S10. Spectral Analysis (spectral_stats)

### Source

Apply FFT to the hidden state vector at each layer, treating the d_model-dimensional vector as a 1D signal:

```
  ┌────────────────────────────────────────────┐
  │    Spectral Analysis (post-hoc FFT)        │
  │                                            │
  │    X(f) = FFT(x_l)   where x_l ∈ R^8192   │
  │                                            │
  │    centroid  = center of mass of |X(f)|²   │
  │    bandwidth = spread around centroid       │
  │    rolloff   = freq below which 85% energy │
  │                                            │
  │    ❿ Uses radix-2 FFT (O(N log N))        │
  └────────────────────────────────────────────┘
```

Detects representational reorganization invisible to amplitude-based signals.

### Mathematics

| Statistic | Formula |
|-----------|---------|
| `centroid` | `Σ_f f · \|X(f)\|² / Σ_f \|X(f)\|²` |
| `bandwidth` | `√(Σ_f (f − centroid)² · \|X(f)\|² / Σ_f \|X(f)\|²)` |
| `rolloff` | `min f : Σ_{k≤f} \|X(k)\|² ≥ 0.85 · Σ_k \|X(k)\|²` |
| `spectral_complexity` (turn) | `mean(centroid × bandwidth)` across layers |

### Per-Layer Fields

| Field | Type | Range | Units | Display |
|-------|------|-------|-------|---------|
| `spectral_centroid` | f64 | 0–4096 | frequency bin | `.toFixed(1)` |
| `spectral_bandwidth` | f64 | 0–4096 | frequency spread | `.toFixed(1)` |
| `spectral_rolloff` | f64 | 0–4096 | frequency bin | `.toFixed(1)` |

### Turn Aggregates

| Aggregate | Formula | Range | Meaning |
|-----------|---------|-------|---------|
| `spectral_complexity` | `mean(centroid_l × bandwidth_l)` | varies | Joint measure of frequency spread |

### Zone Behavior

Expected spectral profile — early layers broadband, late layers sharper:

```
  GLU  (0-10)  ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  high bandwidth (broadband)
  GABA (10-20) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░     narrowing
  ACh  (20-50) ░░░░░░░░░░░░░░░░░░░░░░░░░░░░             focusing
  NE   (50-70) ░░░░░░░░░░░░░░░░░░░░░                     sharper
  DA   (70-80) ░░░░░░░░░░░░░░░                            sharpest (decided)
```

### Example Values

| Field | Recall Turn | Reasoning Turn | Learning Turn |
|-------|------------|----------------|---------------|
| `spectral_complexity` | 820,000 | 1,450,000 | 2,100,000 |
| `centroid` (DA zone avg) | 1200 | 1800 | 2400 |
| `bandwidth` (DA zone avg) | 450 | 750 | 1100 |

### Learning Signatures

| Direction | Interpretation |
|-----------|---------------|
| spectral_complexity ▲ | Broader frequency utilization — representational shift |
| centroid shift across turns | Model changing which frequency bands encode the concept |
| bandwidth ▲ | Distributed frequency usage — distributed processing |
| rolloff ▼ | Energy concentrating in lower frequencies — abstraction |
| spectral drift + stable amplitude | Reorganization without magnitude change — subtle learning |

### Cross-References

- SpectralKD technique: `07-extraction-frontier.md` §3
- Paper: Park et al. (2025), arXiv:2412.19055
- Code: `torch_tuner.rs:288-294` (RawSpectralStat), `torch_tuner.rs:863-874` (aggregate)
- MLX: `mlx_lm/internals_fwd.py` — `fwd_compute_spectral()`, uses `mx.fft.rfft()`
- llama.cpp: radix-2 FFT implementation (commit 3b9d755)

---

## S11. Zone Profiles

Each of the 5 neurotransmitter-analog zones has a distinct functional role. This section inverts the per-signal view: for each zone, all 9 signals.

### GLU Zone

```
╔══════════════════════════════════════════════╗
║  GLU Zone   Layers 0-9     #4ade80  ████    ║
║  Neurotransmitter: Glutamate                 ║
║  Role: Foundation & encoding                 ║
║  Width: 10 layers (12.5% of network)         ║
╚══════════════════════════════════════════════╝
```

Primary function: Early feature extraction, surface-level encoding, foundation of the representational hierarchy. High activation here during recall indicates the answer was "already there" in shallow representations.

| Signal | Recall | Reasoning | Learning |
|--------|--------|-----------|----------|
| KV mean | 0.025 | 0.030 | 0.035 |
| attn_entropy | 1.5 | 2.1 | 2.8 |
| residual_cosine | 0.98 | 0.97 | 0.95 |
| gate_sparsity | 0.88 | 0.82 | 0.75 |
| rms_scale | 14 | 15 | 15 |
| q_k_cosine | 0.80 | 0.75 | 0.65 |
| logit_confidence | 0.03 | 0.02 | 0.02 |
| entropy_lens | 6.0 | 9.5 | 10.1 |
| spectral_centroid | 800 | 1000 | 1200 |

**Diagnostic role:** Front-loaded residual drift (low cosine in GLU) = recall-based processing.

### GABA Zone

```
╔══════════════════════════════════════════════╗
║  GABA Zone  Layers 10-19   #60a5fa  ████    ║
║  Neurotransmitter: GABA                      ║
║  Role: Inhibition & concept filtering        ║
║  Width: 10 layers (12.5% of network)         ║
╚══════════════════════════════════════════════╝
```

Primary function: Inhibitory regulation, concept filtering, suppression of irrelevant activations. High GABA activity with low entropy indicates focused retrieval — the model is actively filtering out distractors.

| Signal | Recall | Reasoning | Learning |
|--------|--------|-----------|----------|
| KV mean | 0.030 | 0.040 | 0.048 |
| attn_entropy | 1.7 | 2.3 | 3.0 |
| residual_cosine | 0.97 | 0.96 | 0.93 |
| gate_sparsity | 0.85 | 0.78 | 0.68 |
| rms_scale | 15 | 16 | 16 |
| q_k_cosine | 0.78 | 0.72 | 0.60 |
| logit_confidence | 0.05 | 0.04 | 0.03 |
| entropy_lens | 5.5 | 8.2 | 9.5 |
| spectral_centroid | 850 | 1050 | 1250 |

**Diagnostic role:** High GABA + low entropy = focused retrieval. High GABA + high entropy = conflicting inhibition.

### ACh Zone

```
╔══════════════════════════════════════════════╗
║  ACh Zone   Layers 20-49   #facc15  ████    ║
║  Neurotransmitter: Acetylcholine             ║
║  Role: Attention coherence & reasoning       ║
║  Width: 30 layers (37.5% of network)         ║
╚══════════════════════════════════════════════╝
```

Primary function: The largest zone — houses the core reasoning engine. Distributed residual drift across ACh layers is the hallmark of reasoning mode (vs. front-loaded recall). The `coherence` turn-level signal is the ACh zone mean.

| Signal | Recall | Reasoning | Learning |
|--------|--------|-----------|----------|
| KV mean | 0.040 | 0.060 | 0.075 |
| attn_entropy | 2.0 | 3.4 | 4.2 |
| residual_cosine | 0.96 | 0.92 | 0.85 |
| gate_sparsity | 0.83 | 0.65 | 0.48 |
| rms_scale | 16 | 17 | 17 |
| q_k_cosine | 0.70 | 0.58 | 0.42 |
| logit_confidence | 0.12 | 0.22 | 0.15 |
| entropy_lens | 4.0 | 6.5 | 8.0 |
| spectral_centroid | 1000 | 1400 | 1800 |

**Diagnostic role:** Distributed drift here = reasoning. Low gate_sparsity here = circuit broadening during learning. This zone's mean is the `coherence` signal in the DA formula.

### NE Zone

```
╔══════════════════════════════════════════════╗
║  NE Zone    Layers 50-69   #c084fc  ████    ║
║  Neurotransmitter: Norepinephrine            ║
║  Role: Arousal & novelty processing          ║
║  Width: 20 layers (25% of network)           ║
╚══════════════════════════════════════════════╝
```

Primary function: Arousal and novelty detection. High NE activation indicates the model is responding to genuinely novel content. The NE zone bridges reasoning (ACh) and decision-making (DA).

| Signal | Recall | Reasoning | Learning |
|--------|--------|-----------|----------|
| KV mean | 0.038 | 0.055 | 0.072 |
| attn_entropy | 1.9 | 3.1 | 4.0 |
| residual_cosine | 0.96 | 0.93 | 0.87 |
| gate_sparsity | 0.82 | 0.68 | 0.52 |
| rms_scale | 16 | 17 | 17 |
| q_k_cosine | 0.72 | 0.62 | 0.45 |
| logit_confidence | 0.25 | 0.45 | 0.28 |
| entropy_lens | 3.2 | 4.8 | 6.0 |
| spectral_centroid | 1050 | 1500 | 2000 |

**Diagnostic role:** High NE + high ACh = genuine novelty response. High NE alone = arousal without reasoning.

### DA Zone

```
╔══════════════════════════════════════════════╗
║  DA Zone    Layers 70-79   #f87171  ████    ║
║  Neurotransmitter: Dopamine                  ║
║  Role: Decision making & learning signal     ║
║  Width: 10 layers (12.5% of network)         ║
╚══════════════════════════════════════════════╝
```

Primary function: The learning detector. DA zone KV cache mean is the raw DA signal that triggers training candidacy. However, elevated DA alone is ambiguous — it must be corroborated by other signals (see [S12](#s12-cross-signal-relationships)).

| Signal | Recall | Reasoning | Learning |
|--------|--------|-----------|----------|
| KV mean | 0.032 | 0.051 | 0.078 |
| attn_entropy | 1.5 | 2.7 | 3.8 |
| residual_cosine | 0.96 | 0.93 | 0.88 |
| gate_sparsity | 0.84 | 0.74 | 0.58 |
| rms_scale | 15 | 16 | 16 |
| q_k_cosine | 0.72 | 0.52 | 0.28 |
| logit_confidence | 0.60 | 0.45 | 0.30 |
| entropy_lens | 1.5 | 2.5 | 5.0 |
| spectral_centroid | 1200 | 1800 | 2400 |

**Diagnostic role:** DA_raw = mean of KV mean across this zone. The primary training trigger, but must be validated by cross-signal signature.

**DA display rule:** Color is always `#f87171` (red). Never green, never threshold-dependent.

---

## S12. Cross-Signal Relationships

### 9×9 Correlation Direction Matrix

How signals correlate with each other during **learning turns** (direction only, not magnitude):

```
               KV    Attn   Resid  Gate   RMS    Q-K    Logit  Entro  Spect
              mean   entr   drift  spars  scale  cos    depth  slope  cmplx
            ┌──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┐
  KV mean   │  ·   │  +   │  +   │  −   │  0   │  −   │  +   │  +   │  +   │
  Attn ent  │  +   │  ·   │  +   │  −   │  0   │  −   │  +   │  +   │  +   │
  Resid dft │  +   │  +   │  ·   │  −   │  0   │  −   │  +   │  +   │  +   │
  Gate spar │  −   │  −   │  −   │  ·   │  0   │  +   │  −   │  −   │  −   │
  RMS scale │  0   │  0   │  0   │  0   │  ·   │  0   │  0   │  0   │  0   │
  Q-K cos   │  −   │  −   │  −   │  +   │  0   │  ·   │  −   │  −   │  −   │
  Logit dep │  +   │  +   │  +   │  −   │  0   │  −   │  ·   │  +   │  +   │
  Entr slp  │  +   │  +   │  +   │  −   │  0   │  −   │  +   │  ·   │  +   │
  Spec cmpl │  +   │  +   │  +   │  −   │  0   │  −   │  +   │  +   │  ·   │
            └──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┘

  Legend:  +  positively correlated during learning
           −  negatively correlated during learning
           0  independent / stability indicator
           ~  variable / context-dependent
```

**Key patterns:** RMS scale is independent of all others (it's a health monitor, not a learning signal). Gate sparsity and Q-K cosine move *opposite* to the other learning signals (they decrease during learning). All other learning signals move together.

### Named Signal Constellations

Multi-signal patterns with diagnostic meaning:

#### Confident Retrieval

```
  attn_entropy        ▽ LOW           Model performing focused lookup
  gate_sparsity       ▲ HIGH          Narrow, specific circuits firing
  entropy_slope       ▼ STEEP NEG     Model narrows early
  residual_drift      ▽ LOW           Minimal representational change
  q_k_cosine          ▲ HIGH          Queries match stored keys well
  decision_depth      ▽ EARLY         Answer retrieved in layers 10-30
  ─────────────────────────────────────────────────
  Diagnosis:          Fluent recall — not a training candidate
```

#### Deep Reasoning

```
  attn_entropy        ▲ HIGH          Broad context integration
  residual_drift      ▲ HIGH          Substantial representational work
  gate_sparsity       ▽ LOW           Distributed circuit activation
  decision_depth      ▲ LATE          Answer emerges in layers 50-80
  entropy_slope       → NEAR-ZERO     Deliberation throughout depth
  spectral_complexity ▲ HIGH          Rich frequency-domain processing
  ─────────────────────────────────────────────────
  Diagnosis:          Genuine reasoning — moderate training candidate
```

#### Novel Encounter (Learning)

```
  q_k_cosine          ▼ DROPPING      Existing representations insufficient
  spectral_complexity ▲ HIGH          Representational reorganization
  DA_raw              ▲ ELEVATED      DA zone activated
  attn_entropy        ▲ HIGH          Exploratory attention
  gate_sparsity       ▼→▲ U-SHAPE    Broaden then refocus (circuit formation)
  entropy_slope       → FLAT          No early narrowing — genuine deliberation
  rms_scale           → STABLE        Healthy processing (not pathological)
  ─────────────────────────────────────────────────
  Diagnosis:          Genuine learning — BEST training candidate
```

#### Health Warning

```
  rms_scale           ▲ UNSTABLE      Activation pathology detected
  + any anomaly:
    - attn_entropy → 0 everywhere     Entropy collapse
    - gate_sparsity → 1.0             Dead neurons
    - residual_norm → ∞ or → 0        Gradient pathology
  ─────────────────────────────────────────────────
  Diagnosis:          PATHOLOGICAL — halt training, revert adapter
```

### Enhanced DA Formula

The enhanced DA blends multiple signal sources with configurable weights:

```
  DA_enhanced = (w_raw × DA_raw + w_attn × norm(AE) + w_resid × RD + w_gate × norm(GS) + w_nov × N) / W_total
```

| Component | Weight (default) | Normalization | Source |
|-----------|-----------------|---------------|--------|
| DA_raw | 0.30 | raw (0.001–0.1) | KV cache zone mean |
| attn_entropy | 0.20 | `clamp(AE / 5.0, 0, 1)` | Attention weights |
| residual_drift | 0.20 | `clamp(RD, 0, 1)` (already 0–1) | Residual stream |
| gate_sparsity | 0.15 | `clamp((GS − 0.5) / 0.4, 0, 1)` | MLP gates |
| novelty | 0.15 | raw (already 0–1) | CV(entropy) |

W_total = sum of weights for signals actually present (graceful degradation).

**Code:** `torch_tuner.rs:879-912` (compute_da_enhanced), `torch_tuner.rs:534-546` (DaWeights)

### Statistical Thresholding

Training candidacy uses z-scores via Welford's online algorithm:

```
  z = (DA_current − μ) / σ

  Train when:  z > k_factor (default 1.5)  AND  turn_count ≥ min_turns (default 3)
```

**Code:** `torch_tuner.rs:569-588` (DaConfig), `torch_tuner.rs:591-628` (SessionStats)

---

## S13. Learning Signature Patterns

### Three-Phase Temporal Pattern

Learning unfolds across consecutive discourse turns in a characteristic three-phase sequence:

```
  Signal           Turn N              Turn N+1            Turn N+2
                   ACQUISITION         INTEGRATION         CONSOLIDATION
  ─────────────────────────────────────────────────────────────────────────
  Attn entropy     ▲▲▲ HIGH            ▼▼  FALLING         ▽   LOW
  Residual drift   ▲▲▲ HIGH            ▼▼  MODERATE        ▽   LOW
  Gate sparsity    ▽▽  LOW             ▲▲  RISING          ▲▲▲ HIGH
  DA_raw           ▲▲  ELEVATED        →   MODERATE        ▽   BASELINE
  Novelty (CV)     ▲▲▲ HIGH            ▼▼  MODERATE        ▽   LOW
  Q-K cosine       ▽▽  LOW             ▲   RISING          ▲▲  HIGH
  Entropy slope    →   FLAT            ▼   STEEPENING      ▼▼  STEEP NEG
  Spectral cmplx   ▲▲▲ HIGH            ▼▼  MODERATE        ▽   LOW
  ─────────────────────────────────────────────────────────────────────────
  Training value:  ★★★ BEST            ★   ACCEPTABLE      ·   SKIP
  Action:          → TRAIN             → MONITOR           → SKIP
```

**Phase 1 — Acquisition (Turn N):** The model encounters a genuinely novel concept. All exploration signals peak: entropy high, sparsity low, drift high, DA elevated. This is the *learning moment* — the best training candidate.

**Phase 2 — Integration (Turn N+1):** The model begins organizing the new concept. Signals converge: entropy falling, sparsity rising, drift moderating. Acceptable training candidate but lower priority.

**Phase 3 — Consolidation (Turn N+2):** The concept has been absorbed. Signals return to baseline: low entropy, high sparsity, low drift. The model can now use the concept fluently. Skip for training — no new information.

### Recall vs. Reasoning Discrimination

```
                         Recall                         Reasoning
                  ┌──────────────────────┐       ┌──────────────────────┐
  Attn entropy    │  LOW (focused)       │       │  HIGH (broad)        │
  Residual drift  │  Front-loaded        │       │  Distributed         │
                  │  (GLU/GABA zones)    │       │  (ACh/NE zones)      │
  Gate sparsity   │  HIGH (narrow)       │       │  LOW (distributed)   │
  Decision depth  │  EARLY (layers 10-30)│       │  LATE (layers 50-80) │
  Training weight │  1×                  │       │  2-3×                │
                  └──────────────────────┘       └──────────────────────┘
```

**Rule:** Weight reasoning-type turns 2-3× higher than recall-type turns in LoRA training batches.

### False Positive Patterns

Turns that look like learning but aren't:

| Pattern | Why It's Not Learning | Discriminant |
|---------|----------------------|-------------|
| High DA alone + all others flat | Distributional noise | Only 1 of 7 signals active |
| High DA + high q_k_cosine + low novelty | Fluent recall with large late-layer activations | Low novelty + high Q-K = confident recall |
| High entropy + high drift + low DA | Confusion: model struggling, not learning | DA must be elevated alongside exploration |
| Monotonically rising sparsity (> 0.95) | Dead neurons, not refocusing | No preceding sparsity decrease |
| Unstable RMS + anything | Gradient pathology, not learning | RMS stability is prerequisite |

### Multi-Signal Diagnostic Matrix

| AE | RD | GS | DA | Nov | RMS | Q-K | Diagnosis |
|:--:|:--:|:--:|:--:|:---:|:---:|:---:|-----------|
| ▲ | ▲ | ▽→▲ | ▲ | ▲ | → | ▽ | **Genuine learning** — best candidate |
| ▽ | front | ▲ | ~ | ~ | → | ~ | **Recall surprise** — lower priority |
| ▲ | dist. | ▽ | ▲ | ▲ | → | ▽ | **Reasoning insight** — highest priority |
| ▼ | ▲ | ▲ | ~ | ▼ | → | ▲ | **Integration phase** — skip |
| ▽ | ▽ | ▲ | ▽ | ▽ | → | ▲ | **Consolidated** — no training value |
| — | — | — | — | — | ▲! | — | **RMS explosion** — halt training |
| →0 | ▽ | →1 | ~ | ▽ | ~ | — | **Entropy collapse** — revert adapter |
| ~ | ~ | →1 | — | — | — | — | **Dead neurons** — reduce LR |
| ▲ | ▲ | ▽ | ▽ | ▲ | → | ▽ | **Confusion** — struggling, not learning |
| ▽ | ▽ | ▲ | ▲ | ▽ | → | ▲ | **Fluent recall artifact** — skip |

---

## S14. Signal Presets & Practical Usage

### Preset Comparison

| Feature | Minimal | Light | Standard | Full | Research |
|---------|---------|-------|----------|------|----------|
| KV cache | — | zones | zones | heads | heads |
| Logprobs | — | — | top-5 | top-10 | top-10 |
| Attention | — | — | yes | yes | yes |
| Residual | — | — | yes | yes | yes |
| Gate | — | — | — | yes | yes |
| RMSNorm | — | — | — | yes | yes |
| Q Projection | — | — | — | yes | yes |
| Entropy Lens | — | — | yes | yes | yes |
| Spectral | — | — | — | yes | yes |
| Logit Lens | — | — | — | — | yes |
| **Extra memory** | 0 | ~0 | ~5 MB | ~15 MB | ~30 MB |
| **DA capability** | none | raw only | enhanced (4 sig) | enhanced (5 sig) | full + depth |
| **Learning detect** | none | basic | good | excellent | research |

**Code:** `torch_tuner.rs:1233-1301` (preset definitions)

### Decision Tree

```
  What are you doing?
  │
  ├─► Just chatting, no training?
  │   └─► Minimal or Light
  │
  ├─► Running discourse sessions, building training candidates?
  │   └─► Standard (recommended default)
  │       Gives: DA + attention + residual + entropy lens + logprobs
  │       Cost: ~5 MB extra memory
  │
  ├─► Fine-tuning with signal-guided LoRA rank allocation?
  │   └─► Full
  │       Adds: gate + RMS + Q-proj + spectral
  │       Cost: ~15 MB extra memory
  │
  └─► Investigating signal model, validating hypotheses?
      └─► Research
          Adds: logit lens (decision depth)
          Cost: ~30 MB extra memory
```

### Which Signals Answer Which Questions

| Question | Primary Signal(s) | Preset Required |
|----------|-------------------|-----------------|
| Is the model learning? | DA_raw + attn_entropy + residual_drift | Standard |
| Is it recall or reasoning? | decision_depth + drift distribution | Research |
| Which layers should LoRA target? | per-layer residual_drift + gate_sparsity | Full |
| Is the model healthy? | rms_scale stability | Full |
| What frequency structures changed? | spectral_complexity | Full |
| How decided is the model at each depth? | entropy_lens profile | Standard |
| Does the model have the right information? | q_k_cosine | Full |
| When does the answer form? | logit_confidence trajectory | Research |
| How novel is this content? | novelty (CV entropy) | Standard |
| Should this turn be a training candidate? | DA z-score + 7-signal signature | Full |

---

## A1. Quick Reference Tables

### All Per-Layer Fields (20 fields)

| # | Field | Type | Source Signal | Range | Display |
|---|-------|------|--------------|-------|---------|
| 1 | `mean` | f64 | KV Cache | 0.001–0.1 | `.toFixed(5)` |
| 2 | `max` | f64 | KV Cache | 0.01–1.0 | `.toFixed(5)` |
| 3 | `mean_abs_k` | f64 | KV Cache | 0.001–0.1 | `.toFixed(5)` |
| 4 | `mean_abs_v` | f64 | KV Cache | 0.001–0.1 | `.toFixed(5)` |
| 5 | `std_dev` | f64 | KV Cache | 0.001–0.05 | `.toExponential(2)` |
| 6 | `sparsity` | f64 | KV Cache | 0.3–0.9 | `.toFixed(3)` |
| 7 | `attn_entropy` | f64 | Attention | 0–6 nats | `.toFixed(3)` |
| 8 | `residual_norm` | f64 | Residual | 10–500 | `.toFixed(1)` |
| 9 | `residual_cosine` | f64 | Residual | 0.8–1.0 | `.toFixed(4)` |
| 10 | `gate_sparsity` | f64 | MLP Gates | 0.5–0.9 | `.toFixed(3)` |
| 11 | `rms_scale` | f64 | RMSNorm | 1–50 | `.toFixed(2)` |
| 12 | `q_proj_norm` | f64 | Q-Projection | 1–100 | `.toFixed(2)` |
| 13 | `q_k_cosine` | f64 | Q-Projection | 0.1–0.9 | `.toFixed(3)` |
| 14 | `logit_confidence` | f64 | Logit Lens | 0–1.0 | `.toFixed(3)` |
| 15 | `logit_top_token` | i32 | Logit Lens | 0–128255 | integer |
| 16 | `entropy_lens` | f64 | Entropy Lens | 0–12 nats | `.toFixed(2)` |
| 17 | `entropy_lens_deriv` | f64 | Entropy Lens | −2–2 | `.toFixed(3)` |
| 18 | `spectral_centroid` | f64 | Spectral | 0–4096 | `.toFixed(1)` |
| 19 | `spectral_bandwidth` | f64 | Spectral | 0–4096 | `.toFixed(1)` |
| 20 | `spectral_rolloff` | f64 | Spectral | 0–4096 | `.toFixed(1)` |

**Code:** `torch_tuner.rs:52-99` (TtLayerStat struct)

### All Per-Turn Aggregates (12 aggregates)

| # | Aggregate | Formula | Range | Signal Source |
|---|-----------|---------|-------|---------------|
| 1 | `DA_raw` | mean of `mean` across layers 70-79 | 0.001–0.1 | KV Cache |
| 2 | `zone_summary` | mean of `mean` per zone | 0.001–0.1 | KV Cache |
| 3 | `quality` | alias for DA_raw | 0.001–0.1 | KV Cache |
| 4 | `coherence` | zone_mean(layers 20-49) — ACh zone | 0.001–0.1 | KV Cache |
| 5 | `entropy` | mean per-token entropy | 0–5 nats | Logprobs |
| 6 | `confidence` | mean per-token confidence | 0–1 | Logprobs |
| 7 | `novelty` | CV(entropy) = σ/μ | 0–1 | Logprobs |
| 8 | `attn_entropy` | mean per-layer attn_entropy | 0–6 nats | Attention |
| 9 | `residual_drift` | `1 − mean(cosine_sim)` | 0–0.2 | Residual |
| 10 | `gate_sparsity` | mean per-layer gate_sparsity | 0.5–0.9 | MLP Gates |
| 11 | `decision_depth` | first layer with logit_conf > 0.5, normalized | 0–1 | Logit Lens |
| 12 | `entropy_profile_slope` | linear regression slope of entropy_lens | −0.1–0 | Entropy Lens |
| 13 | `spectral_complexity` | mean(centroid × bandwidth) | varies | Spectral |

**Code:** `torch_tuner.rs:101-124` (TtTurnSignals struct), `torch_tuner.rs:798-874` (aggregate_forward_pass)

---

## A2. Glossary of Symbols

| Symbol | Meaning | Value for LLaMA 3.3 70B |
|--------|---------|--------------------------|
| H | Attention heads per layer | 64 |
| d_model | Model hidden dimension | 8192 |
| d_k | Head dimension = d_model / H | 128 |
| d_ff | FFN intermediate dimension (4 × d_model) | 32768 |
| L | Number of transformer layers | 80 |
| V | Vocabulary size | 128256 |
| H(·) | Shannon entropy: `−Σ p_i ln(p_i)` | nats |
| CV(·) | Coefficient of variation: σ/μ | dimensionless |
| W_Q | Query projection matrix | R^{8192×8192} |
| W_K | Key projection matrix | R^{8192×8192} |
| W_V | Value projection matrix | R^{8192×8192} |
| W_U | Unembedding (output) matrix | R^{8192×128256} |
| W_gate | SwiGLU gate projection | R^{8192×32768} |
| W_up | SwiGLU up projection | R^{8192×32768} |
| W_down | SwiGLU down projection | R^{32768×8192} |
| DA_raw | Raw DA signal: mean(KV cache, layers 70-79) | 0.001–0.1 |
| k_factor | Z-score threshold for training candidacy | 1.5 (default) |
| ε | Sparsity threshold | 0.01 |
| σ | Standard deviation | — |
| μ | Mean | — |

---

*Generated from the Socratic Tuner codebase on 2026-02-24.*
*Signal extraction verified against GH200 server (198.51.100.1) — 9/9 signal types confirmed.*
*See also: [01-signal-taxonomy.md](01-signal-taxonomy.md), [02-learning-signatures.md](02-learning-signatures.md), [07-extraction-frontier.md](07-extraction-frontier.md)*
