# Learning Signatures: Multi-Signal Diagnostics from Transformer Forward Pass Instrumentation

## Abstract

A single elevated DA signal is ambiguous. When the dopamine-zone KV cache mean spikes on a given turn, we cannot distinguish genuine learning from distributional noise, retrieval surprise, or prompt artifact. Discrimination requires examining the *constellation* of signals — attention entropy, residual stream drift, gate sparsity, Q-K alignment, and RMS normalization stability — as they co-evolve across the 80-layer depth of the transformer.

This document defines **learning signatures**: characteristic multi-signal patterns that diagnose specific cognitive states during Socratic dialogue. These signatures determine which turns are valuable training candidates and which are false positives.

---

## 1. The Seven-Signal Learning Signature

When genuine learning occurs during a discourse turn — when the model encounters a concept that forces representational reorganization rather than mere retrieval — seven signals move in concert:

```
Signal                   Direction        Interpretation
─────────────────────────────────────────────────────────────────
Attention entropy        INCREASING       Heads explore broader context
Residual drift (1-cos)   INCREASING       Hidden states diverge from input
Gate sparsity            DOWN then UP     Circuits broaden, then refocus
DA zone KV cache         ELEVATED         Layers 70-80 activate strongly
Novelty (CV entropy)     ELEVATED         Token prediction uncertainty varies
Q-K cosine               DECREASING       Existing query templates fail
RMS norm scale           STABLE           No gradient pathology
```

The logic is as follows. When the model encounters a genuinely novel concept — one that cannot be resolved by retrieving a cached association — the attention mechanism must *search*. Entropy across attention heads rises as the model distributes probability mass more uniformly across context positions, rather than concentrating on a few known-relevant tokens. This is the hallmark of exploration rather than exploitation, directly observable in the `attn_entropy` field extracted per layer (Olsson et al., 2022, arXiv:2209.11895).

Simultaneously, the residual stream undergoes transformation. The cosine similarity between a layer's input and output activation vectors decreases — our `residual_drift` signal, computed as `1.0 - mean(cosine_sim)` across layers. When drift is high, the transformer is doing substantial computational work on the representation, not merely passing it through. Wang et al. (2022, arXiv:2211.00593) demonstrated that functional circuits for specific tasks span particular layer ranges; high distributed drift suggests the model is engaging multiple such circuits rather than a single retrieval pathway.

Gate sparsity follows a characteristic U-shaped trajectory. In the GLU (Gated Linear Unit) feed-forward networks of modern transformers, the gating mechanism controls which neurons contribute to the output. During initial encounter with a novel concept, sparsity *decreases* — more neurons activate as the model broadens its representational search. As the concept integrates, sparsity *increases* again — the model has found the relevant circuits and is narrowing back to efficient computation. This pattern is visible in the `gate_sparsity` field, normalized from typical values of 0.5-0.9.

The DA zone — layers 70-80, the deepest layers of the transformer — shows elevated KV cache activation magnitudes. Meng et al. (2022, arXiv:2202.05262) established that mid-to-late MLP modules store factual associations. Our DA zone extends this observation: the highest layers, which perform the most abstract operations on the representation, activate more strongly when the model is integrating novel information rather than executing familiar patterns.

Novelty, computed as the coefficient of variation of per-token entropy (CV = sigma/mu, clamped to [0,1]), captures the *variability* of prediction difficulty across the generated sequence. High novelty means the model alternates between confident and uncertain predictions — a signature of processing that mixes known scaffolding with genuinely new inferences.

Q-K cosine similarity measures how well the model's learned query templates (Q projections) align with the key representations (K projections) of the current context. When this drops, the model's existing "questions" are failing to match the "answers" available in context — a direct indicator that current representations are inadequate for the task. Data is available per-layer from the `q_proj_stats` extraction when running at Research signal level.

RMS normalization scale serves as the canary. It should remain *stable*. If it explodes or collapses while other signals move, the pattern is pathological rather than productive.

### Confidence Calibration

```
         All 7 aligned          ──►  HIGH confidence: genuine learning turn
         DA + 3-4 others        ──►  MODERATE confidence: probable learning
         DA elevated alone      ──►  LOW confidence: noise or artifact
         DA + RMS unstable      ──►  REJECT: pathological, not learning
```

The system's `DaConfig` uses a z-score threshold (default k=1.5 standard deviations above the running mean, computed via Welford's online algorithm in `SessionStats`) to flag candidate turns. The multi-signal signature acts as a secondary filter: a turn that clears the z-score threshold but fails the pattern check should be downweighted or excluded from training data.

---

## 2. Recall vs. Reasoning Discrimination

Not all elevated DA signals indicate the same kind of learning. The most critical distinction for fine-tuning quality is between **recall-based surprise** (the model retrieves an unexpectedly relevant fact) and **reasoning-based insight** (the model constructs a novel inference chain).

```
                          Recall                    Reasoning
                    ┌──────────────────┐     ┌──────────────────┐
  Attention         │  Low entropy     │     │  High entropy    │
  entropy           │  (focused        │     │  (broad          │
                    │   retrieval)     │     │   exploration)   │
                    ├──────────────────┤     ├──────────────────┤
  Residual          │  Front-loaded    │     │  Distributed     │
  drift             │  (layers 0-30)  │     │  across depth    │
                    ├──────────────────┤     ├──────────────────┤
  Gate              │  High sparsity   │     │  Lower sparsity  │
  sparsity          │  (narrow         │     │  (distributed    │
                    │   circuits)      │     │   computation)   │
                    ├──────────────────┤     ├──────────────────┤
  Decision          │  Early           │     │  Late            │
  depth             │  (layers 10-30) │     │  (layers 50-80)  │
                    └──────────────────┘     └──────────────────┘
```

**Signal source mapping.** In the Socratic Tuner's 5-zone model (GLU 0-10, GABA 10-20, ACh 20-50, NE 50-70, DA 70-80), recall-based processing concentrates residual drift in the GLU and GABA zones — the foundational and inhibitory layers — while reasoning distributes drift across ACh (attention/coherence, layers 20-50) and NE (arousal/novelty, layers 50-70) as well.

The distinction matters because **reasoning-based learning is substantially more valuable for fine-tuning than recall-based surprise**. When the model recalls a surprising fact, the training signal captures a retrieval pathway that is model-specific and may not generalize. When the model reasons through a novel connection during Socratic dialogue — synthesizing across expert mind perspectives — the training signal captures a *reasoning pattern* that strengthens the model's general capability.

This discrimination can be automated. Conmy et al. (2023, arXiv:2304.14997) introduced the ACDC algorithm for automated circuit discovery, showing that distinct transformer circuits activate for distinct cognitive operations. In our framework, the zone-level distribution of residual drift and attention entropy provides a coarse-grained version of circuit identification: concentrated early drift implies retrieval circuits; distributed drift implies reasoning circuits.

**Practical rule for the training candidate queue:** Weight reasoning-type turns at 2-3x the weight of recall-type turns when assembling LoRA training batches. The `TrainingCandidate` struct's `confidence` field can encode this discriminant.

---

## 3. Knowledge Consolidation Pattern (Multi-Turn)

Learning is not instantaneous. Across sequential turns in a Socratic discourse, a characteristic three-phase pattern emerges:

```
         Turn N               Turn N+1             Turn N+2
      ACQUISITION            INTEGRATION          CONSOLIDATION
 ┌───────────────────┐  ┌───────────────────┐  ┌───────────────────┐
 │ Entropy:  HIGH    │  │ Entropy:  FALLING  │  │ Entropy:  LOW     │
 │ Sparsity: LOW     │  │ Sparsity: RISING   │  │ Sparsity: HIGH    │
 │ Drift:    HIGH    │  │ Drift:    MODERATE  │  │ Drift:    LOW     │
 │ DA zone:  ELEVATED│  │ DA zone:  MODERATE  │  │ DA zone:  BASELINE│
 │ Novelty:  HIGH    │  │ Novelty:  MODERATE  │  │ Novelty:  LOW     │
 └───────────────────┘  └───────────────────┘  └───────────────────┘
         ▲                                               │
         │            Best training candidate             │
         └────────────────────────────────────────────────┘
                          Worst candidate
```

**Phase 1 — Acquisition (Turn N).** The model encounters a genuinely novel concept through the Socratic dialogue. Entropy is high (broad exploration), gate sparsity is low (distributed activation), residual drift is large (substantial representational change), and the DA zone is elevated. This is the *learning moment*.

**Phase 2 — Integration (Turn N+1).** The model begins incorporating the new concept. Entropy decreases as the model becomes more certain about how to use the new information. Sparsity increases as relevant circuits stabilize. Drift moderates — the representation is still changing but converging. This phase often corresponds to the model restating or applying the new concept in a different context.

**Phase 3 — Consolidation (Turn N+2).** The concept has been absorbed into the model's active representation. Signals return to baseline. The model can now use the concept fluently — low entropy (confident), high sparsity (efficient circuits), low drift (minimal transformation needed).

**Training candidate selection:** Acquisition turns (Phase 1) are the best training candidates. They capture the model at the moment of maximal representational reorganization. Integration turns are acceptable but lower priority. Consolidation turns should generally *not* be used for training — they represent the model operating within its existing capability, not extending it.

The `TrainingLoop` in eigen-pipeline tracks sequential turns within a discourse. By comparing the current turn's signal profile against the previous turn's, the system can classify the phase and adjust candidate priority accordingly. The key heuristic: if `entropy[N] > entropy[N-1]` AND `gate_sparsity[N] < gate_sparsity[N-1]` AND `residual_drift[N] > residual_drift[N-1]`, the current turn is likely an acquisition event.

---

## 4. Pathological Patterns

Not every unusual signal pattern indicates learning. Three pathological patterns must be detected and excluded from training:

### 4.1 RMS Norm Explosion/Collapse

```
    RMS scale
    ▲
    │          ╱╲
    │         ╱  ╲          Explosion: scale grows exponentially
    │        ╱    ╲              (gradient pathology)
    │       ╱      ╲
    │──────╱────────╲───── Normal operating range
    │                ╲
    │                 ╲    Collapse: scale → 0
    │                  ╲       (dead layers, vanishing gradients)
    └────────────────────► Layer depth (0-80)
```

The `rms_scale` field (average of `rms_pre_attn` and `rms_pre_ffn` from the instrumented server) should remain within a consistent range across layers. Explosion or collapse indicates training instability. If detected during inference, it suggests the current LoRA adapter has damaged the model's normalization characteristics. **Action:** halt training, revert to the previous adapter checkpoint.

### 4.2 Attention Entropy Collapse

When attention entropy drops to near-zero across all heads and layers simultaneously, the model has degenerated: all attention heads are converging on the same tokens, destroying the multi-headed diversity that makes transformer attention powerful. Zhai et al. (2023, arXiv:2303.06296) documented this phenomenon as a failure mode of attention mechanisms under certain training regimes.

In the Socratic Tuner context, this can occur if overly aggressive fine-tuning narrows the model's attention distribution. The signature is unmistakable: `attn_entropy` drops below 0.5 nats across the majority of layers (typical healthy range is 1.5-4.0 nats). Unlike the learning signature where entropy *increases*, entropy collapse is a *uniform decrease* — not the focused-but-variable pattern of recall processing.

**Action:** immediately flag the adapter, reduce learning rate, and consider reverting.

### 4.3 Gate Sparsity Saturation (Dead Neurons)

When `gate_sparsity` reaches 1.0 (or very near it) across multiple layers, the gating mechanism has effectively died — no neurons are activating in the feed-forward network. This is the GLU equivalent of the "dying ReLU" problem. It manifests as a monotonic increase in sparsity without the subsequent decrease that characterizes the healthy U-shaped learning pattern.

**Discriminant from learning:** In learning, sparsity decreases *first* (broadening), then increases (refocusing). In pathological saturation, sparsity only increases and never recovers. The temporal derivative of gate sparsity across consecutive turns is the key: `d(sparsity)/d(turn) > 0` for 3+ consecutive turns with sparsity > 0.95 is pathological.

---

## 5. Multi-Signal Diagnostic Matrix

The following matrix maps signal combinations to model states. Each row represents a distinct diagnostic conclusion.

| Attn Entropy | Residual Drift | Gate Sparsity | DA Zone | Novelty | RMS Norm | Q-K Cosine | Diagnosis |
|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---|
| HIGH | HIGH | LOW→HIGH | HIGH | HIGH | STABLE | LOW | **Genuine learning** — best training candidate |
| LOW | FRONT-LOADED | HIGH | MODERATE | MODERATE | STABLE | MODERATE | **Recall surprise** — usable but lower priority |
| HIGH | DISTRIBUTED | LOW | HIGH | HIGH | STABLE | LOW | **Reasoning insight** — highest priority candidate |
| FALLING | RISING | RISING | MODERATE | FALLING | STABLE | RISING | **Integration phase** — skip for training |
| LOW | LOW | HIGH | LOW | LOW | STABLE | HIGH | **Consolidated knowledge** — no training value |
| LOW | LOW | LOW | LOW | LOW | COLLAPSING | — | **RMS collapse** — halt training |
| NEAR-ZERO | LOW | SATURATED | VARIABLE | LOW | VARIABLE | — | **Entropy collapse** — revert adapter |
| VARIABLE | VARIABLE | SATURATED(>0.95) | — | — | — | — | **Dead neurons** — reduce learning rate |
| HIGH | HIGH | LOW | LOW | HIGH | STABLE | LOW | **Confusion** — model is struggling, not learning; skip |
| LOW | LOW | HIGH | HIGH | LOW | STABLE | HIGH | **Fluent recall with high activation** — artifact; skip |

### Reading the Matrix

The matrix encodes the following principle: **learning requires both exploratory signals (high entropy, low sparsity, high novelty) and productive transformation signals (high drift, elevated DA) simultaneously, with stability guarantees (stable RMS).** When exploration occurs without transformation (confusion), or transformation occurs without exploration (artifact), the turn should be excluded from training.

The "Confusion" row — high entropy and drift but low DA — catches cases where the model is genuinely uncertain but not productively learning. The Socratic dialogue has pushed it outside its competence boundary without providing enough scaffolding for integration. The mind router should respond by selecting a different expert mind whose perspective might bridge the gap.

The "Fluent recall with high activation" row catches a subtle artifact: the model activates DA-zone layers strongly while processing a topic it already knows well (low entropy, high sparsity, high Q-K cosine). This is not learning — it is confident recall that happens to produce large activations in late layers. The low novelty score is the discriminant.

---

## 6. Implementation Notes

### Signal Extraction Levels

The system's `SignalConfig` provides five presets that control instrumentation depth:

| Level | Signals Available | Diagnostic Capability |
|:---:|:---|:---|
| Minimal | None | No diagnostics possible |
| Light | KV cache only | DA zone detection only |
| Standard | KV cache + logprobs + attention + residual | Learning signature (5 of 7 signals) |
| Full | Above + gate + RMS norm + Q projection | Full 7-signal signature |
| Research | Above + logit lens | Full signature + decision depth |

For production discourse, **Standard** is sufficient to discriminate learning from recall and detect the most important pathologies. **Full** or **Research** levels are recommended for training sessions where candidate quality is critical, and for validating the signal model itself.

### Zone-Signal Correspondence

The 5-zone model maps naturally onto the diagnostic framework:

```
Zone    Layers    Primary diagnostic role
────    ──────    ─────────────────────────────────────────
GLU     0-10      Foundational activation; recall-vs-reasoning
                  (front-loaded drift = recall)
GABA    10-20     Inhibitory regulation; concept filtering
                  (high GABA + low entropy = focused retrieval)
ACh     20-50     Attention coherence; reasoning breadth
                  (distributed drift here = reasoning mode)
NE      50-70     Arousal and novelty processing
                  (high activation = genuine novelty response)
DA      70-80     Learning detection; training candidate flag
                  (the primary trigger, but must be corroborated)
```

The DA aggregate formula — `0.5 * f(Q) + 0.25 * N + 0.25 * f(C)` where f is a logistic sigmoid with k=20, m=0.05 — already incorporates three of the seven signals (quality from DA zone, novelty from CV(entropy), coherence from ACh zone). The full learning signature adds the remaining four (attention entropy, residual drift, gate sparsity, Q-K cosine) as secondary discriminants. The enhanced DA formula (`DaFormula::Enhanced`) blends these with configurable weights via `DaWeights`.

---

## References

1. Olsson, C., Elhage, N., Nanda, N., et al. (2022). "In-context Learning and Induction Heads." *Anthropic.* arXiv:2209.11895. — Identified induction heads as a key mechanism for in-context learning; our attention entropy signal likely captures the activation of these circuits during learning events.

2. Wang, K., Variengien, A., Conmy, A., et al. (2022). "Interpretability in the Wild: a Circuit for Indirect Object Identification in GPT-2 Small." arXiv:2211.00593. — Demonstrated that functional circuits span specific layer ranges, grounding our zone model's assumption that different layer ranges serve different computational roles.

3. Conmy, A., Mavor-Parker, A., Lynch, A., et al. (2023). "Towards Automated Circuit Discovery for Mechanistic Interpretability." arXiv:2304.14997. — The ACDC algorithm for automated circuit discovery; validates the approach of inferring computational mode from per-layer signal distributions.

4. Meng, K., Bau, D., Andonian, A., Belinkov, Y. (2022). "Locating and Editing Factual Associations in GPT." arXiv:2202.05262. — ROME: showed that mid-layer MLP modules store factual associations, supporting our observation that DA zone (layers 70-80) activates differentially for knowledge integration.

5. Zhai, S., Likhomanenko, T., Littwin, E., et al. (2023). "Stabilizing Transformer Training by Preventing Attention Entropy Collapse." arXiv:2303.06296. — Documented attention entropy collapse as a training failure mode; our RMS norm + entropy monitoring provides runtime detection of this pathology.
