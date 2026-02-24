# Future Research Directions: Forward Pass Signal Instrumentation

The Socratic Tuner's signal extraction pipeline currently observes five per-layer signal families (attention entropy, residual stream norms, gate sparsity, RMS scale, Q-projection cosine) across 80 transformer layers, aggregated into five neurotransmitter-analog zones (GLU 0-10, GABA 10-20, ACh 20-50, NE 50-70, DA 70-80). This document describes research directions that become tractable once this instrumentation is in place.

The common thread: signals extracted during generation are not just telemetry to be logged. They encode the model's internal reasoning process at each layer and each turn. The directions below move progressively from visualization to closed-loop control.

---

## 1. Three-Dimensional Signal Visualization

The existing data already has three natural axes. Each discourse turn produces 80 layer-level signal values. Across a multi-turn session, this creates a matrix: layer index (0-79) on one axis, turn index on the other, signal magnitude as the surface height or color intensity.

**What this looks like.** A 3D surface plot where the X axis is layer index (spatial position in the network), the Y axis is turn index (temporal progression of discourse), and the Z axis or color channel encodes the signal value (attention entropy, gate sparsity, residual drift, or the zone-level aggregate). Peaks in this surface correspond to moments of high activation at specific network depths. Ridges that run along the turn axis indicate persistent patterns; ridges along the layer axis indicate turn-specific activation bursts.

**What is needed.** A WebGL or Three.js rendering layer in the Svelte frontend, consuming the `TtLayerStat` data already stored per turn. The `layer_stats` HashMap (keyed by layer index, containing mean, max, zone, and optional forward pass signals) is the data source. The rendering pipeline would: (1) collect layer_stats across all turns in a session, (2) build a typed array of shape [turns x 80 x signals], (3) render as an interactive surface with orbit controls, layer-range highlighting by zone color, and turn-index scrubbing. Cormack-style tomographic rendering (Allan Cormack's computed tomography reconstruction from projections) is a natural analogy: each signal type is a "projection" through the network at a particular angle, and the full 3D reconstruction reveals internal structure invisible in any single 2D slice.

**Expected payoff.** The primary value is pattern recognition. Human visual cortex excels at detecting ridges, valleys, and discontinuities in 3D surfaces. A zone transition at layer 50 (NE-to-DA boundary) that consistently produces a signal cliff across turns would be immediately visible as a topographic feature. This kind of structural insight is invisible in per-turn line charts or per-layer bar charts.

---

## 2. Cross-Signal Correlation Discovery

The system currently extracts multiple signal types per layer: attention entropy, residual stream norm, residual cosine similarity (layer-to-layer), gate sparsity, and RMS normalization scale. These are computed independently. Their pairwise correlations have not been systematically analyzed.

**The research question.** With 50+ turns of multi-signal data per session, standard correlation analysis becomes feasible. Which layer-level signals predict the turn-level DA aggregate most reliably? Do certain signal combinations produce characteristic "fingerprints" for different types of learning? For example, a turn where the model consolidates existing knowledge might show high gate sparsity (few gates active) with low attention entropy (focused attention), while a turn involving genuine novel inference might show the reverse.

**What is needed.** A correlation analysis module that, given a session's complete signal history, computes: (1) Pearson correlation between each pair of signal types across layers and turns, (2) mutual information between layer-level signals and the turn-level DA aggregate, (3) principal component analysis on the signal matrix to find dominant modes of variation. This can run offline in Python against exported session data (the `TtTurnData` struct already includes `layer_stats`, `signals`, and `da`). The computation is modest: an 80-layer x 50-turn x 6-signal tensor is under 25K values.

**Expected payoff.** If attention entropy at layers 70-80 correlates strongly with DA but gate sparsity does not, that tells us which signals to prioritize for real-time monitoring. If different learning types produce separable clusters in the signal PCA space, the system could classify the type of learning occurring mid-discourse and select question strategies accordingly (connecting to the Closed-Loop Socratic Adaptation design).

---

## 3. Closed-Loop Training Control

The ultimate application of forward pass instrumentation: using real-time signals not just to observe training but to control it.

**The vision.** During LoRA fine-tuning, the system monitors forward pass signals on a validation prompt after each gradient step. If attention entropy collapses (all heads converging to the same pattern), the learning rate is automatically reduced. If gate sparsity increases too rapidly (the model is shutting down FFN pathways), regularization strength is increased. If residual cosine similarity drops below a threshold (the model's representations are drifting too far from the pretrained baseline), the training step is rolled back.

**What is needed.** Three components: (1) a signal extraction hook in the training loop that runs a forward pass on a held-out prompt after every N gradient steps, (2) a control policy that maps signal values to hyperparameter adjustments (initially rule-based: entropy < threshold triggers learning rate decay, sparsity > threshold triggers L2 regularization increase), (3) integration with the existing `TrainingLoop` state machine, which already manages DA thresholds, candidate queues, and batch assembly. The `eigen_pipeline` crate's `observe_turn()` function already computes signals from a forward pass; extending it to trigger during training rather than only during inference is the core engineering task.

**Expected payoff.** Current LoRA fine-tuning uses fixed hyperparameters chosen before training begins. Adaptive control could prevent two failure modes that are common in low-data regimes: catastrophic forgetting (the model loses general capability while learning the specific task) and training collapse (the model converges to a degenerate solution). The forward pass signals would serve as early warning systems for both.

---

## 4. Adaptive Zone Boundaries

The current zone boundaries (GLU 0-10, GABA 10-20, ACh 20-50, NE 50-70, DA 70-80) are hand-calibrated based on empirical observation of activation patterns in LLaMA-family models. They work, but they are assumptions.

**The research question.** Do natural computational boundaries exist in transformer models, and can they be discovered automatically? Three lines of published work suggest yes:

- **Automated Circuit Discovery (ACDC)**: Conmy et al. (2023, arXiv:2304.14997) developed methods to identify minimal computational subgraphs responsible for specific behaviors. Applied to our 80-layer models, ACDC could reveal which layer ranges form functional circuits, potentially confirming or refuting the current zone boundaries.

- **Tuned Lens**: Belrose et al. (2023, arXiv:2303.08112) trained per-layer affine probes to project intermediate representations into vocabulary space, revealing where in the network different types of computation happen. Training tuned lens probes on our models would produce a layer-by-layer map of computational function.

- **LOFIT (Localized Fine-Tuning)**: Presented at NeurIPS 2024, LOFIT demonstrated that fine-tuning only specific layer subsets can match or exceed full fine-tuning. Comparing LOFIT's empirically-optimal layer selections against our zone boundaries would test whether the zones correspond to functionally meaningful units.

**What is needed.** For ACDC: the model's computation graph with activation patching capability (available in TransformerLens). For Tuned Lens: training 80 small probes (one per layer), each mapping hidden states to vocabulary logits. For LOFIT comparison: running layer-subset fine-tuning experiments and comparing loss curves. All three are compatible with the existing signal extraction infrastructure, since they require access to per-layer activations that we already extract.

**Expected payoff.** If automated methods discover boundaries that align with the current hand-calibrated zones, that validates the neurotransmitter analogy as more than metaphor. If the boundaries differ, the zones can be updated to match computational reality, potentially improving DA signal accuracy.

---

## 5. Logit Lens Integration (Phase 4)

The logit lens (nostalgebraist, 2020) projects each layer's hidden state through the final unembedding matrix, producing a probability distribution over vocabulary at every layer, not just the last one.

**What this reveals.** When the model "knows the answer" early (high confidence in the correct token at layer 20), the remaining 60 layers are performing refinement or style adjustment, not reasoning. When the answer remains uncertain until layer 75, the model is performing genuine multi-step computation. This distinction, between rote recall and genuine reasoning, is exactly what the DA signal is trying to capture.

**What is needed.** The `RawLogitLensStat` type already exists in `torch_tuner.rs` (fields: `layer_idx`, `top_token`, `top_confidence`). The instrumented server needs to populate it by running the unembedding matrix W_u against each layer's output: `logits_l = LayerNorm(h_l) @ W_u`. For an 80-layer model with a 128K vocabulary, this adds approximately 15MB of computation per forward pass (80 matrix multiplications of dimension [hidden_dim x vocab_size]). The result is a "decision depth" metric: the earliest layer at which the top-1 token matches the final output with confidence above a threshold.

**Expected payoff.** Decision depth is a direct measure of reasoning complexity. Turns with shallow decision depth (answer resolved early) indicate retrieval. Turns with deep decision depth (answer resolved late) indicate inference. Combining decision depth with the existing DA signal could disambiguate "the model gave a good answer because it retrieved a fact" from "the model gave a good answer because it reasoned through a problem." Only the latter represents genuine learning.

---

## 6. Multi-Model Signal Comparison

The system currently targets LLaMA-family models. The `mlx-server` crate's model registry includes Qwen 72B/32B and Mistral alongside LLaMA. Signal extraction works identically across all of them (the instrumentation operates on attention weights and hidden states, which every transformer has). But the signal profiles have never been compared across model families.

**The research question.** Do the five zones generalize across architectures? LLaMA, Qwen, and Mistral share the transformer architecture but differ in training data, tokenizer, attention implementation (grouped-query attention variants), and FFN design (SwiGLU vs. others). If zone boundaries need to be model-specific, the system needs a calibration step. If the zones generalize, the neurotransmitter analogy reflects something fundamental about transformer computation.

**What is needed.** A controlled experiment: the same set of 50+ Socratic prompts run through LLaMA 70B, Qwen 72B, and Mistral Large, with full signal extraction. The resulting signal tensors (80 layers x N turns x 6 signals) are compared using: (1) zone-level aggregate correlation across models, (2) layer-by-layer signal profile alignment (do the same layers show the same signal patterns?), (3) DA signal agreement (when one model shows high DA, does the other?). The infrastructure already exists; the experiment is a matter of execution.

**Expected payoff.** A positive result (zones generalize) would be significant. It would mean the neurotransmitter-analog mapping captures an architectural invariant of transformer models, not an artifact of one model family's training. A negative result (zones are model-specific) would still be valuable, because it would define the calibration requirements for multi-model deployment.

---

## 7. Backward Lens Integration

Katz et al. (2024, "Backward Lens: Projecting Language Model Gradients into the Vocabulary Space," arXiv:2402.12865, EMNLP 2024 Best Paper) demonstrated that gradients can be projected into vocabulary space just as activations can. Where the forward logit lens asks "what does the model predict at this layer?", the backward lens asks "what is the model learning to predict differently at this layer?"

**Application to LoRA training.** During fine-tuning, the backward lens could identify which layers are most affected by the learning signal. If a particular Socratic discourse turn produces strong backward-lens activations at layers 70-80 (the DA zone) but weak activations elsewhere, that confirms the DA zone is where the learning is actually happening. If backward-lens activations concentrate at layers 20-50 (the ACh zone) instead, the learning is happening in the attention/focus circuits, and the zone model needs revision.

**What is needed.** Gradient access during LoRA training (already available via PyTorch autograd). The backward lens computation: project per-layer gradients through the transposed unembedding matrix. This produces a "gradient vocabulary distribution" at each layer showing which tokens the model is learning to produce more or less of. The computational cost is comparable to the forward logit lens (80 matrix multiplications per backward pass).

**Expected payoff.** The forward pass tells us what the model is doing. The backward lens tells us what the model is changing. Together, they provide a complete picture of learning dynamics at layer resolution. This is the missing half of the signal pipeline.

---

## 8. Sparse Autoencoder Integration

Anthropic's work on sparse autoencoders (Cunningham et al., 2023, "Sparse Autoencoders Find Highly Interpretable Features in Language Models," arXiv:2309.08600; Templeton et al., 2024, "Scaling Monosemanticity") demonstrated that transformer activations can be decomposed into interpretable features using overcomplete sparse autoencoders.

**Application to zone signals.** The current zone signals are aggregates: mean activation, sparsity, entropy across a range of layers. These aggregates are useful but opaque. What does "high ACh zone activity" actually mean in terms of specific concepts or capabilities? Training sparse autoencoders on the activations within each zone could decompose the aggregate signals into interpretable features: "this ACh activation corresponds to syntactic parsing," "this NE activation corresponds to factual retrieval."

**What is needed.** Per-zone activation datasets collected during discourse (the raw hidden states, not just the summary statistics). Training one SAE per zone (5 SAEs total) with an overcomplete dictionary (4x to 8x the hidden dimension). The training data requirement is modest: 10K+ forward passes through each zone's layer range. The existing signal extraction infrastructure provides the hook points; the additional requirement is saving raw activations rather than just computing statistics.

**Expected payoff.** Interpretable zone features would transform the system from "we observe that DA zone activity correlates with learning" to "we observe that specific features within the DA zone (feature #1247: causal reasoning, feature #892: novel analogy detection) activate during learning." This would make the neurotransmitter analogy concrete rather than metaphorical.

---

## 9. Contrastive Steering Vectors

The current system derives steering vectors from the emergent identity model's 41K-parameter network. An alternative: derive steering vectors directly from contrastive pairs of discourse turns.

**The method.** Following Turner et al. (2023, "Activation Engineering," arXiv:2308.10248) and Zou et al. (2023, "Representation Engineering," arXiv:2310.01405), collect pairs of turns: one where the DA signal indicates strong learning, one where it indicates weak learning, matched for topic and prompt structure. Compute the mean activation difference between high-DA and low-DA turns at each layer. This difference vector is a "learning direction" in activation space. Injecting this vector during generation should steer the model toward responses that produce learning.

**What is needed.** A curated dataset of contrastive turn pairs (high-DA vs. low-DA) from completed discourse sessions. The `TrainingCandidate` struct in `training_loop.rs` already stores DA signal components (quality, novelty, coherence, aggregate) per turn. Selecting pairs with matched prompts but divergent DA scores is a filtering operation on existing data. Computing mean activations per layer requires saving intermediate activations during the paired forward passes (the instrumented server already extracts these). The resulting contrastive vector is the arithmetic mean of (high_DA_activations - low_DA_activations) across pairs.

**Expected payoff.** Contrastive steering vectors are grounded in empirical data rather than learned parameters. They provide a second pathway to steering that can be compared against the identity model's output. If both methods converge on similar steering directions, that validates both. If they diverge, the difference reveals what the identity model has learned beyond simple activation statistics. This is also a natural ablation: contrastive vectors work without the 41K-parameter model, providing a simpler baseline for steering effectiveness.

---

## 10. Publication Potential

The instrumentation system and its applications suggest several concrete paper opportunities.

**Paper 1: "Zone-Based Signal Extraction for Learning Detection in Transformer Fine-Tuning."** The core contribution: mapping transformer layers to functional zones, extracting neurotransmitter-analog signals during generation, and using the DA aggregate to detect when genuine learning occurs. The validation would compare DA-guided training candidate selection against random selection and show improved LoRA fine-tuning efficiency. Target venue: EMNLP or ACL (interpretability track).

**Paper 2: "Forward Pass Instrumentation: From Post-Hoc to Real-Time Model Observation."** The engineering contribution: a practical system for extracting attention entropy, residual stream dynamics, gate sparsity, and normalization statistics during standard inference with minimal overhead. The novelty is the integration of multiple signal families into a unified per-layer observation framework, rather than studying each signal type in isolation. Target venue: MLSys or COLM.

**Paper 3: "Neurotransmitter-Analog Signals for Adaptive LoRA Targeting."** The application contribution: using forward pass signals to select which layers to apply LoRA adapters to, rather than applying uniformly or selecting arbitrarily. The hypothesis is that layers showing high DA-zone activity during learning turns are the optimal LoRA targets. Validation would compare adaptive targeting against full-rank, uniform LoRA, and random-layer LoRA on standard benchmarks. Target venue: NeurIPS or ICLR.

**What is needed for all three.** Reproducible experiments on publicly available models (LLaMA 3 is open-weight). A clean extraction of the signal pipeline into a standalone library (the `eigen-core` and `eigen-pipeline` crates are already factored for this). Ablation studies showing which signals contribute to DA prediction and which are noise. Baseline comparisons against existing interpretability tools (TransformerLens, Tuned Lens, SAE decomposition).

**Expected payoff.** Publication validates the approach, invites external scrutiny, and connects the system to the broader mechanistic interpretability community. The forward pass instrumentation infrastructure is genuinely novel as an integrated system; individual signal types have been studied, but the unified extraction and zone aggregation framework has not been published.

---

## Summary of Dependencies and Priorities

| Direction | Requires | Builds On | Priority |
|-----------|----------|-----------|----------|
| 3D Visualization | WebGL renderer | Existing layer_stats | High (immediate UX value) |
| Cross-Signal Correlation | Offline analysis scripts | 50+ turn sessions | High (informs all other work) |
| Closed-Loop Training | Training hook + control policy | Signal extraction + training loop | Medium (high value, high complexity) |
| Adaptive Zone Boundaries | ACDC/Tuned Lens tooling | Cross-signal correlation results | Medium (validates zone model) |
| Logit Lens | Unembedding hook in server | RawLogitLensStat type (exists) | Medium (low cost, high insight) |
| Multi-Model Comparison | Multiple model deployments | Signal extraction (model-agnostic) | Medium (generalizes findings) |
| Backward Lens | Gradient access during training | LoRA training pipeline | Low (research-stage) |
| SAE Integration | Raw activation saving + SAE training | Zone signal pipeline | Low (high effort, high payoff) |
| Contrastive Steering | Curated contrastive pairs | DA signal history | Low (alternative to identity model) |
| Publication | All of the above | Reproducible experiments | Ongoing |

The forward pass instrumentation is the foundation. Every direction listed here becomes possible because the system already extracts per-layer, per-turn, per-signal data during standard inference. The infrastructure exists. The research is about what to do with it.
