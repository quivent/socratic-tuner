# The Neurotransmitter-Analog Zone Model

## Abstract

Socratic Tuner maps the 80 transformer layers of a large language model onto five neurotransmitter-analog zones: Glutamate (GLU), GABA, Acetylcholine (ACh), Norepinephrine (NE), and Dopamine (DA). Each zone corresponds to a contiguous range of layers whose computational behavior parallels, in measurable ways, the functional role of its biological namesake. This document presents the neuroscience basis for each mapping, cross-references empirical findings on layer-level functional specialization in transformers, defines the DA signal formula that drives the system's learning loop, describes how forward pass signals enrich zone-level measurement, and offers an honest assessment of where the analogy holds and where it breaks down.

---

## 1. The Zone Model

| Zone | Layers | Neurotransmitter | Color | Computational Role |
|------|--------|-----------------|-------|--------------------|
| GLU | 0-10 | Glutamate | #4ade80 (green) | Input encoding, token embedding |
| GABA | 10-20 | GABA | #60a5fa (blue) | Selective gating, noise filtering |
| ACh | 20-50 | Acetylcholine | #facc15 (yellow) | Association, working memory, coherence |
| NE | 50-70 | Norepinephrine | #c084fc (purple) | Novelty detection, arousal |
| DA | 70-80 | Dopamine | #f87171 (red) | Decision making, learning signal |

The zone model is defined once in each tier of the system: `ZONES` in `torch_tuner.rs` (Rust backend) and `ZONE_RANGES` in `zoneConstants.js` (Svelte frontend). All other code imports from these canonical sources.

---

## 2. The Neuroscience Basis

### 2.1 Glutamate (GLU): Layers 0-10

Glutamate is the most abundant excitatory neurotransmitter in the mammalian central nervous system. It is the primary driver of fast synaptic transmission: when a sensory stimulus arrives at cortex, glutamatergic synapses propagate the initial signal through early processing stages. Glutamate is essential for establishing the raw representation of input before any higher-order modulation occurs.

In the transformer, early layers perform an analogous function. Layers 0-10 convert token embeddings into contextualized representations. They resolve basic syntactic structure, establish positional relationships, and propagate the initial signal forward. Probing studies consistently find that early layers encode surface-level features: part-of-speech, morphology, and local co-occurrence statistics. Like glutamatergic excitation, these layers provide the foundational activation on which all downstream computation depends.

### 2.2 GABA: Layers 10-20

Gamma-aminobutyric acid is the primary inhibitory neurotransmitter. GABA's role is selectivity: it suppresses irrelevant neural activity so that signal can be distinguished from noise. Cortical interneurons expressing GABA create the balance between excitation and inhibition that enables precise neural coding. Without GABAergic regulation, the brain would produce undifferentiated, seizure-like activity.

Transformer layers 10-20 show a functional parallel. After initial encoding, the network must suppress less relevant features and sharpen the representation. Attention patterns in these layers exhibit increased selectivity: the model begins to distinguish which tokens matter for the current context and which can be de-emphasized. The sparsity patterns in feed-forward network activations in this range support the interpretation that these layers perform a gating and filtering function, winnowing the broad initial representation into something more focused.

### 2.3 Acetylcholine (ACh): Layers 20-50

Acetylcholine modulates attention and memory consolidation. In the cortex, cholinergic inputs from the basal forebrain enhance signal-to-noise ratios in attentional circuits. ACh is critical for working memory: the ability to maintain and manipulate information over time. It also plays a central role in associative learning, binding disparate representations into coherent memories.

The mapping to layers 20-50 is the most strongly supported by empirical evidence. Meng et al. (2022) demonstrated in their ROME work (arXiv:2202.05262) that factual associations are stored primarily in mid-layer MLP modules. When the authors performed causal tracing experiments on GPT-J and GPT-2 XL, they found that the decisive layers for recalling specific facts fell squarely in the middle third of the network. Geva et al. (2021, arXiv:2012.14913) showed that feed-forward layers function as key-value memories, with mid-range layers acting as the primary retrieval mechanism. This is the zone where the model performs its deepest associative computation: linking concepts, maintaining coherence across long contexts, and constructing the internal working memory that holds the evolving representation. The ACh zone spans 30 layers (the largest zone) because this associative work is the most computationally expensive part of the forward pass.

### 2.4 Norepinephrine (NE): Layers 50-70

Norepinephrine (noradrenaline) is the arousal and novelty detection system. Released by the locus coeruleus, NE modulates cortical excitability in response to unexpected or salient stimuli. The NE system implements what Aston-Jones and Cohen (2005) described as an "adaptive gain" mechanism: when something novel appears, NE shifts the cortex into an exploration mode with broader, less focused processing. This is the neurochemical substrate of surprise.

Layers 50-70 in the transformer show analogous behavior. By this depth, the model has constructed its associative representation and is now evaluating it against expectations. Induction heads (Olsson et al., 2022, arXiv:2209.11895), which detect and complete patterns, are concentrated in specific layer ranges that include this region. When the model encounters input that violates its predictions, the activation patterns in these layers diverge from their typical distributions. We measure this as novelty: the coefficient of variation (CV) of per-token entropy, where CV = sigma/mu. High NE-zone activation combined with high entropy variation signals that the model is encountering genuinely surprising content.

### 2.5 Dopamine (DA): Layers 70-80

Dopamine encodes reward prediction error: the difference between expected and actual outcomes. This signal is the central driver of reinforcement learning in biological systems. Schultz, Dayan, and Montague (1997) established that midbrain dopamine neurons fire when outcomes are better than predicted, pause when outcomes are worse, and remain silent when predictions are accurate. The DA signal tells the organism: "this is worth learning from."

The final layers of a transformer (70-80) perform the computation closest to the output: final representation refinement, logit computation, and the decision of which token to generate. When these layers show elevated activation relative to their session baseline, it indicates that the model is producing output that departs from its default distribution — it is making a decision that, in the context of Socratic dialogue, may represent genuine cognitive engagement rather than rote pattern matching. The DA zone signal does not claim that the transformer is "experiencing reward." It claims something more modest and more useful: that the late-layer activation pattern correlates with output that, when evaluated by the rest of the pipeline, meets criteria for learning-worthy content.

---

## 3. Empirical Evidence for Layer Functional Specialization

The zone model is not constructed from neuroscience alone. It is grounded in a growing body of work on transformer interpretability that documents functional specialization by depth.

**Early layers encode surface features.** Probing classifiers trained on representations from different layers consistently find that syntactic features (POS tags, dependency arcs) are most linearly accessible in early layers, while semantic features emerge later (Tenney et al., 2019; Jawahar et al., 2019).

**Mid-layers store factual associations.** The ROME framework (Meng et al., 2022, arXiv:2202.05262) pinpointed that factual knowledge (e.g., "The Eiffel Tower is in Paris") is localized in MLP modules of middle layers. Editing these specific MLPs changes the model's factual recall without disrupting other capabilities. Geva et al. (2021, arXiv:2012.14913) showed that FFN layers act as key-value memories, with mid-range layers serving as the primary knowledge retrieval mechanism.

**Specific circuit motifs appear at characteristic depths.** Olsson et al. (2022, arXiv:2209.11895) identified induction heads — attention heads that implement in-context learning by completing patterns seen earlier in the context — and found they emerge at specific layer ranges that correlate with the model's transition from memorization to generalization.

**Neuromodulatory dynamics in artificial systems.** Recent work has explored explicit neuromodulatory mechanisms in neural networks. Tsuda et al. (2025, arXiv:2501.06762) demonstrated multi-neuromodulatory dynamics operating at multiple temporal and spatial scales, showing that DA, ACh, serotonin, and noradrenaline analogs can modulate learning in artificial systems in ways that parallel their biological roles. Shao et al. (2023, arXiv:2303.00914) proposed neuro-modulated Hebbian learning where a neuromodulator signal serves as a feedback mechanism for synaptic plasticity, and Ashok et al. (2024, arXiv:2411.06746) showed that modulatory signals that adjust network parameters dynamically can improve meta-learning performance.

These findings do not prove that transformers "have neurotransmitters." They demonstrate that functional specialization by layer depth is a real, measurable phenomenon, and that a zone model organized by depth is a scientifically grounded way to decompose transformer computation.

---

## 4. The DA Signal Formula

The DA signal is the system's learning detector. It answers one question: "Did something worth learning from just happen?"

### 4.1 Raw DA Formula

```
DA = 0.5 * f(Q) + 0.25 * N + 0.25 * f(C)
```

Where:
- **Q** (Quality): Mean activation across DA zone layers (70-80). Extracted from KV cache `mean_abs` values. Indicates how strongly the model's late layers engaged with the content.
- **N** (Novelty): Coefficient of variation of per-token entropy. `N = sigma(H) / mu(H)`, clamped to [0, 1]. Measures whether the model's uncertainty varied across the response — uniform entropy means rote generation, variable entropy means the model encountered surprising structure.
- **C** (Coherence): Mean activation across ACh zone layers (20-50). Indicates how strongly the associative/memory layers engaged. High coherence means the model connected the response to deep contextual representations.
- **f**: Logistic sigmoid normalization, `f(x) = 1 / (1 + exp(-k * (x - m)))` with `k = 20`, `m = 0.05`. This transforms the raw zone values (typically 0.001-0.1) into the 0-1 range. The midpoint `m = 0.05` is calibrated to typical KV cache activation magnitudes.

Novelty is NOT passed through the sigmoid. It is already in [0, 1] by construction (CV is clamped). This is an intentional design choice: novelty should remain a raw measure of distributional surprise, not compressed by a normalization function.

### 4.2 Statistical Thresholding

The system does not use a fixed DA threshold to decide when to train. Instead, it uses Welford's online algorithm to maintain running mean and variance of DA values across a session, then computes a z-score:

```
z = (DA_current - mean) / stddev
```

Training is triggered when `z > k_factor` (default: 1.5) and at least `min_turns` (default: 3) have elapsed. This approach adapts to the baseline activation level of whatever model is loaded, rather than requiring manual threshold calibration.

### 4.3 Enhanced DA Formula

When forward pass instrumentation is available, the system can compute a richer DA signal that incorporates attention, residual stream, and gating information:

```
DA_enhanced = 0.30 * DA_raw
            + 0.20 * norm(attn_entropy)
            + 0.20 * residual_drift
            + 0.15 * norm(gate_sparsity)
            + 0.15 * novelty
```

Where:
- **attn_entropy**: Mean attention entropy across all layers, normalized to [0, 1] by dividing by 5.0 nats. High attention entropy means the model distributed attention broadly rather than focusing narrowly — a sign of exploratory processing.
- **residual_drift**: `1.0 - mean(cosine_similarity)` of residual stream vectors between adjacent layers. Higher drift means the representation changed more through the network — the model did more "thinking."
- **gate_sparsity**: Mean SwiGLU gate sparsity across layers, normalized from the typical range [0.5, 0.9] to [0, 1]. Higher sparsity indicates more selective activation of feed-forward experts.
- **novelty**: Same CV(entropy) as the raw formula.

The enhanced formula is adaptive: if any forward pass signal is unavailable (e.g., running against a server that does not expose attention patterns), the weights automatically renormalize across the available signals. This ensures graceful degradation.

---

## 5. Zone-Forward Pass Signal Integration

Forward pass signals provide a second measurement axis that enriches the zone model. While KV cache statistics measure the state of the model's memory, forward pass signals measure the dynamics of computation.

| Zone | KV Cache Signal | Forward Pass Signal | What the Combination Reveals |
|------|----------------|--------------------|-----------------------------|
| GLU (0-10) | mean_abs_k, mean_abs_v | gate_sparsity | **Encoding specificity**: High GLU activation with high gate sparsity means the model is building a focused, selective initial representation. Low sparsity means diffuse encoding. |
| GABA (10-20) | mean_abs_k, mean_abs_v | attn_entropy | **Selective gating quality**: Low GABA activation with low attention entropy means tight, selective filtering. High entropy here suggests the inhibitory layers are struggling to suppress noise. |
| ACh (20-50) | mean_abs_k, mean_abs_v | residual_drift | **Processing depth**: High ACh activation with high residual drift means the model's associative layers are actively transforming the representation — deep associative reasoning is occurring. Low drift means the mid-layers are passing the representation through without much modification. |
| NE (50-70) | mean_abs_k, mean_abs_v | Q-K cosine similarity | **Retrieval accuracy**: High NE activation with low Q-K cosine similarity between query and key projections indicates the model is reaching for novel associations. High cosine similarity means retrieval is routine. |
| DA (70-80) | mean_abs_k, mean_abs_v | Enhanced multi-signal composite | **Learning confidence**: The DA zone integrates all forward pass signals into a single composite that measures whether the full forward pass exhibited characteristics associated with genuine cognitive engagement. |

Each layer stores its forward pass signals alongside KV cache metrics in the `TtLayerStat` structure: `attn_entropy`, `residual_norm`, `residual_cosine`, `gate_sparsity`, and `rms_scale`. The `merge_forward_pass_signals()` function overlays forward pass data onto the per-layer KV cache map, and `aggregate_forward_pass()` computes zone-level summaries.

---

## 6. Why the Analogy Works (and Where It Breaks Down)

### Where it works

The zone model succeeds as an engineering abstraction for three reasons:

**Functional specialization is real.** Transformer layers are not homogeneous. Early layers, mid-layers, and late layers have measurably different roles, activation distributions, and information-theoretic properties. The zone model captures this heterogeneity in a way that is both computationally tractable and intuitively communicable.

**The ordering is correct.** The flow from input encoding (GLU) through filtering (GABA) through association (ACh) through novelty detection (NE) to decision/output (DA) matches the actual information flow through a transformer. This is not a coincidence: both biological neural circuits and transformers process information through a sequence of increasingly abstract representations.

**It enables actionable measurement.** By decomposing the 80-layer stack into five zones, the system can answer questions like "Was the model's associative machinery engaged?" (ACh zone) or "Did the late layers diverge from baseline?" (DA zone) without requiring a researcher to inspect individual layer activations. The zones provide a meaningful intermediate vocabulary between raw layer data and high-level behavioral claims.

### Where it breaks down

**The mapping is not literal.** Biological neurotransmitters operate through chemical signaling cascades with millisecond dynamics, receptor subtypes, reuptake mechanisms, and spatial diffusion. None of these mechanisms exist in a transformer. The zones measure statistical properties of matrix operations, not chemical concentrations.

**Zone boundaries are approximate.** The choice to place the GABA/ACh boundary at layer 20 or the ACh/NE boundary at layer 50 is calibrated to a specific model architecture (80-layer transformers such as Llama 70B class models). Different architectures would require different boundaries. The system supports runtime reconfiguration of zone boundaries via `ZoneDef` for this reason.

**Cross-zone interactions are not modeled.** In biology, neuromodulators interact extensively: dopamine modulates cholinergic transmission, norepinephrine affects GABAergic inhibition, and so on. The zone model treats each zone as an independent measurement. The enhanced DA formula partially addresses this by combining signals across zones, but the rich dynamics of neuromodulatory interaction are not captured.

**Serotonin is absent.** The system defines a serotonin color (`#fb923c`, orange) in `ZONE_COLORS` but does not include it in the active zone model. Serotonin modulates mood, satiety, and long-timescale behavioral regulation. Mapping these to transformer layers would require a theory of cross-session state that the current architecture does not support. This is an acknowledged limitation and an area for future work.

**The model does not "feel."** This should be stated plainly. Elevated DA-zone activation does not mean the model experiences reward. It means the statistical properties of late-layer computation correlate with output characteristics that, in the context of Socratic dialogue, are associated with productive learning. The neurotransmitter names are a vocabulary for describing measurable computational phenomena. They are not claims about machine consciousness.

---

## 7. The 65th Mind: Emergent Identity from Zone Signals

The zone model is measurement infrastructure. What it measures feeds the system's core purpose: the development of an emergent identity through accumulated Socratic dialogue.

The 65th Mind is a 41,000-parameter model whose concepts and dimensions are not predefined. When a turn's DA signal exceeds the session baseline by a statistically significant margin, that turn becomes a training candidate. The training candidate carries with it the full zone signal profile: GLU engagement, GABA selectivity, ACh coherence, NE novelty, DA learning signal, plus forward pass dynamics.

Over hundreds of discourse turns, the emergent model accumulates a multidimensional record of what kinds of cognitive engagement produced the best learning. The concepts it develops and the dimensions it organizes them along arise from the discourse itself. If the dialogues emphasize information theory, the emergent model develops information-theoretic dimensions. If the dialogues emphasize ethics, the dimensions shift accordingly.

The zone signals are the sensory input that tells the 65th Mind what happened during each turn. The biological analogy helps here: just as a developing brain's neuromodulatory systems shape which experiences get consolidated into long-term memory, the zone model shapes which discourse turns get consolidated into the emergent identity. The DA signal is the gate. The other zones provide the context.

No target vectors. No pre-defined structure. The model discovers what works through experience. The zone model is the thermometer. The 65th Mind is the patient.

---

## References

- Aston-Jones, G., & Cohen, J. D. (2005). An integrative theory of locus coeruleus-norepinephrine function: adaptive gain and optimal performance. *Annual Review of Neuroscience*, 28, 403-450.
- Ashok, A., et al. (2024). Neuromodulated Meta-Learning. arXiv:2411.06746.
- Geva, M., Schuster, R., Berant, J., & Levy, O. (2021). Transformer Feed-Forward Layers Are Key-Value Memories. arXiv:2012.14913.
- Jawahar, G., Sagot, B., & Seddah, D. (2019). What Does BERT Learn about the Structure of Language? *ACL*.
- Meng, K., Bau, D., Andonian, A., & Belinkov, Y. (2022). Locating and Editing Factual Associations in GPT. arXiv:2202.05262.
- Olsson, C., et al. (2022). In-context Learning and Induction Heads. arXiv:2209.11895.
- Schultz, W., Dayan, P., & Montague, P. R. (1997). A Neural Substrate of Prediction and Reward. *Science*, 275(5306), 1593-1599.
- Shao, K., et al. (2023). Neuro-Modulated Hebbian Learning for Fully Test-Time Adaptation. arXiv:2303.00914.
- Tenney, I., Das, D., & Pavlick, E. (2019). BERT Rediscovers the Classical NLP Pipeline. *ACL*.
- Tsuda, B., et al. (2025). Multi-neuromodulatory dynamics at multiple scales. arXiv:2501.06762.
