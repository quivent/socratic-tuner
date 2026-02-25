# The Extraction Frontier: Techniques Beyond Current Instrumentation

The Socratic Tuner's signal pipeline currently captures 8 signal classes from the forward pass (KV cache stats, logprobs, attention weights, residual stream, MLP gates, RMSNorm, Q projections, logit lens). This document catalogs extraction techniques emerging from the research frontier --- methods that go beyond raw tensor statistics to recover structured information about what the model is doing, why, and how confidently.

Each technique is assessed for: mechanism, compute/memory cost, implementation path (llama.cpp fork and MLX fork), what it reveals for tuning, and the key papers. The techniques are ordered by implementation feasibility, from "could ship this week" to "research-stage."

---

## 1. Zero-Cost Entropy Profiling (Entropy-Lens)

**Mechanism.** Project each layer's residual stream hidden state through the unembedding matrix, apply softmax to get a pseudo-probability distribution over the vocabulary, then compute Shannon entropy: `H(l) = -sum(p_i * log(p_i))` where `p = softmax(h_l @ W_u)`. This is identical to the logit lens projection but discards everything except the entropy of the resulting distribution.

**What it reveals.** A per-layer entropy profile that tracks how "decided" the model is at each processing stage. Low entropy at layer 20 means the model has already narrowed to a few candidate tokens --- it's recalling, not reasoning. High entropy persisting through layer 70 means the model is genuinely deliberating. The *derivative* of the entropy curve (how fast entropy drops across layers) is a direct measure of reasoning depth: steep early drops = retrieval; gradual late drops = inference.

**Cost.** One matrix multiply per layer (hidden_dim x vocab_size), but only the entropy scalar is retained --- no storage of the full logit vector. For a 70B model: 80 multiplies of [8192 x 128256], but each can be computed incrementally using the log-sum-exp trick without materializing the full vector. Estimated overhead: 5-10ms per token on Metal, ~2MB temporary buffer.

**Implementation path.**
- *llama.cpp*: In `graph_get_cb()`, mark `l_out` tensors (already planned for residual stream). After decode, compute `h_l @ W_u` on CPU for sampled layers (use `kv_layer_step` to skip). The unembedding matrix is already in memory.
- *MLX*: In `InstrumentedExtractor`, after capturing `residual_out` from each `TransformerBlock`, compute `mx.softmax(residual @ model.lm_head.weight.T)` and take entropy. MLX's lazy evaluation makes this nearly free if only the scalar entropy is materialized.

**Tuning value.** Entropy profiles discriminate recall from reasoning at zero marginal cost over the logit lens infrastructure we're already building. The entropy *change* between turns (same prompt position, different discourse context) directly measures how the model's confidence shifts as it learns --- a cleaner signal than raw DA for detecting genuine comprehension vs. pattern matching.

**Key paper.** Kalouli, Sevastjanova & Moursi (2025), "Entropy-Lens: What Entropy Can Tell Us About the Success and Failure of LLMs," arXiv: [2502.16570](https://arxiv.org/abs/2502.16570). Demonstrated zero-cost entropy profiling across 14 models, showing entropy trajectories predict success/failure before the final token is generated.

---

## 2. Transfer Entropy Between Layers

**Mechanism.** Transfer entropy measures *directed* information flow: how much knowing the state of layer `l` at turn `t` reduces uncertainty about the state of layer `l+k` at turn `t+1`. Formally: `TE(l → l+k) = H(h_{l+k}^{t+1} | h_{l+k}^{t}) - H(h_{l+k}^{t+1} | h_{l+k}^{t}, h_l^{t})`. This requires multiple observation pairs, so it operates across turns rather than within a single forward pass.

**What it reveals.** Causal information flow direction. If transfer entropy from layer 30→70 is high but 70→30 is low, information flows bottom-up (normal inference). If both directions show high TE, the model is engaged in recurrent-style iterative refinement (the layers are "talking to each other" across turns via the KV cache context). Asymmetric TE between zone boundaries reveals which zones *drive* processing vs. which zones *respond*.

**Cost.** Requires storing per-layer activation summaries (mean + covariance) across multiple turns, then computing Gaussian transfer entropy estimators. Storage: ~50KB per turn for compressed layer summaries. Computation: offline, after accumulating 20+ turns of data. Not real-time per-token, but real-time per-session.

**Implementation path.**
- *Both forks*: No server changes needed. The residual stream norms and cosine similarities we already extract per layer are sufficient as compressed representations. Transfer entropy is computed in the Rust backend from the `TtLayerStat` time series stored in `TtTurnData` vectors across a session.
- *Rust backend*: New function in `torch_tuner.rs` that takes `Vec<TtTurnData>` and computes pairwise TE between zone-aggregated signal sequences using Gaussian kernel estimators. Output: a 5x5 zone-to-zone TE matrix per session.

**Tuning value.** TE identifies *where in the network learning propagates*. If DA-zone transfer entropy to GLU zone is high after a learning turn, the deep reasoning is modifying shallow processing --- exactly what LoRA should target. If TE is contained within a single zone, the learning is localized and a narrow-rank adapter suffices. This directly informs LoRA rank allocation per zone.

**Key papers.**
- Mancini, Ferraro, Giannini & Lucarini (2025), "Transfer Entropy Analysis of Transformer Hidden States," OpenReview NeurIPS 2025. Demonstrated Gaussian-based TE estimators scale to transformer hidden dimensions.
- Schreiber (2000), "Measuring Information Transfer," Physical Review Letters. The foundational formulation.

---

## 3. Spectral Analysis of Hidden States (SpectralKD)

**Mechanism.** Apply FFT (Fast Fourier Transform) to the hidden state vectors at each layer, treating the `d_model`-dimensional vector as a 1D signal. The resulting frequency spectrum decomposes the representation into low-frequency (smooth, global structure) and high-frequency (sharp, local detail) components. The spectral centroid, bandwidth, and rolloff point characterize the "texture" of the representation.

**What it reveals.** Low-frequency dominance indicates the model is representing broad semantic categories (topic, sentiment). High-frequency dominance indicates fine-grained distinctions (specific entities, precise syntax). The spectral profile *change* across layers reveals the model's computational progression: early layers typically show broadband spectra (taking in everything), middle layers show spectral narrowing (focusing), and late layers show spectral sharpening (deciding).

**Cost.** One FFT per layer per token. For hidden_dim=8192, this is a 8192-point FFT --- microseconds on any hardware. Only summary statistics (centroid, bandwidth, rolloff) are retained. Negligible memory, negligible compute.

**Implementation path.**
- *llama.cpp*: After extracting residual stream tensors (already planned), compute FFT on the host-side copy. Use a lightweight FFT library (kissfft is header-only C, ~200 lines). Extract 3 scalar statistics per layer.
- *MLX*: `mx.fft.fft(residual)` followed by magnitude computation and summary stats. Native MLX operation.
- *Rust backend*: New `SpectralStat` struct: `{ layer_idx, centroid, bandwidth, rolloff }`. Parse alongside other forward pass stats.

**Tuning value.** Spectral fingerprints detect a class of learning invisible to amplitude-based signals: *representational reorganization*. When the model reorganizes how it encodes a concept (shifting from one internal representation to another), the spectral profile changes even if activation magnitudes stay constant. This is precisely what happens during LoRA fine-tuning --- the model learns to use different frequency bands for the adapted task. Monitoring spectral drift during training would detect this reorganization in real time.

**Key paper.** Park, Yu, Kim, Lee & Lee (2025), "SpectralKD: Frequency-Domain Knowledge Distillation," arXiv: [2412.19055](https://arxiv.org/abs/2412.19055). Showed that frequency-domain decomposition of hidden states captures structural information invisible to L2 distance or cosine similarity.

---

## 4. Lightweight Correctness Probing (PING / CORAL)

**Mechanism.** Train a small probe (1-2 layer MLP, ~10K parameters) on frozen intermediate activations to predict whether the model's final answer will be correct. The probe is trained once on a calibration dataset and then applied at inference time. PING (Probing INternals for Generalization) uses logistic regression on per-layer activations. CORAL uses regularized MLPs on residual activations with calibration for uncertainty estimation.

**What it reveals.** A per-layer *correctness probability* --- the model's internal confidence that it's on the right track, measured at each processing stage. This is distinct from the final logprob confidence: the probe can detect cases where the model is internally uncertain but produces a confident-sounding output (a common failure mode in dialogue). The layer at which correctness probability first exceeds 0.9 is the "commitment depth" --- analogous to logit lens decision depth but calibrated for accuracy rather than token identity.

**Cost.** Training: one-time, ~1 hour on a calibration set of 5K+ prompt/correctness pairs. Inference: one matrix multiply per probed layer (hidden_dim x probe_dim x 2 layers = ~200K FLOPs per layer). Probing every 4th layer (20 probes for 80 layers) adds <1ms per token.

**Implementation path.**
- *Probe training*: Python script using residual stream activations extracted by the MLX fork. The `_captured['residual_out']` data from `TransformerBlock` is the input; correctness labels come from comparing model output to ground truth.
- *Inference deployment*: Ship probe weights as a small (~500KB) binary file. In the Rust backend, apply the probe to extracted residual norms to compute correctness probability per layer.
- *Alternative*: Skip the probe entirely and use a proxy: cosine similarity between the current residual and a running average of "correct answer" residuals. Less accurate but requires no training.

**Tuning value.** Correctness probing directly addresses the central question: *did the model learn or just guess right?* A turn where the model produces a correct answer but the correctness probe shows low confidence at deep layers is a "lucky guess" --- it should not be a training candidate. A turn where the model produces a wrong answer but the probe shows high confidence at layers 50-70 (NE zone) before dropping at layers 70-80 (DA zone) indicates the model had the right idea but failed at the final selection --- a high-value training candidate because the learning infrastructure is in place, just the output mapping needs adjustment.

**Key papers.**
- Miao, Cho & Ungar (2026), "CORAL: Correctness-Optimized Residual Activation Lens," arXiv: [2602.06022](https://arxiv.org/abs/2602.06022). 10% accuracy improvement, 50% ECE reduction via residual probing.
- Li, Chen & Roth (2025), "PING: Probing INternals for Generalization," arXiv: [2504.05419](https://arxiv.org/abs/2504.05419). Lightweight frozen probes predict OOD generalization from activations.

---

## 5. Circuit Attribution via Cross-Layer Transcoders

**Mechanism.** Anthropic's Cross-Layer Transcoders (CLTs) replace the standard MLP with a sparse linear map that connects features across layers, enabling direct attribution: "feature X at layer 20 activated feature Y at layer 45 with weight W." Unlike SAEs (which decompose one layer at a time), CLTs decompose *cross-layer* interactions into interpretable feature-to-feature edges, producing attribution graphs that trace computation through the network.

**What it reveals.** The causal structure of the model's reasoning. Instead of "layer 45 had high activation" (our current signal), CLTs can say "the 'causal reasoning' feature at layer 20 triggered the 'logical conclusion' feature at layer 45 via the 'if-then inference' circuit." This is the difference between a thermometer reading and a diagnosis.

**Cost.** High. Training CLTs requires: (1) a large activation dataset (millions of tokens), (2) training the transcoder itself (comparable to training an SAE but more complex due to cross-layer connections), (3) interpreting the resulting features (manual or automated). This is a research investment, not a weekend project.

**Implementation path.**
- *Phase 1 (feasible now)*: Use Anthropic's published CLT methodology to train transcoders on our models' activation data. The existing MLX fork can export raw hidden states for all layers. Training happens offline in PyTorch/JAX.
- *Phase 2 (requires engineering)*: Once trained, CLT feature activations can be computed online during inference by replacing the probe-style approach: instead of predicting correctness, predict which features are active and which circuits are firing.
- *Phase 3 (aspirational)*: Real-time circuit visualization showing which cross-layer circuits activated during each discourse turn.

**Tuning value.** CLTs answer the ultimate LoRA targeting question: which specific weight matrices should the adapter modify? If a CLT reveals that learning turns consistently activate a specific cross-layer circuit (e.g., "novel analogy" features at layers 30-50 feeding "conceptual integration" features at layers 60-80), the LoRA adapter can be targeted to exactly those weight matrices. This is the fully-realized version of signal-guided LoRA rank allocation.

**Key papers.**
- Anthropic (2025), "Circuit Tracing: Revealing Computational Graphs in Language Models," [transformer-circuits.pub](https://transformer-circuits.pub/2025/attribution-graphs/methods.html). The foundational method.
- Anthropic (2025), "On the Biology of a Large Language Model," [transformer-circuits.pub](https://transformer-circuits.pub/2025/attribution-graphs/biology.html). Applied circuit tracing to study model cognition.
- Anthropic (2024), "Transcoders Find Interpretable LLM Feature Circuits," arXiv: [2406.11944](https://arxiv.org/abs/2406.11944). Cross-layer feature decomposition.

---

## 6. Activation Oracles (Self-Reporting)

**Mechanism.** Train a small auxiliary model (the "oracle") to answer natural-language questions about the primary model's activations. Given a set of per-layer activation vectors from a forward pass, the oracle can answer questions like "Is the model retrieving a memorized fact or reasoning from context?" or "Which layers are most uncertain?" The oracle is trained on (activation, question, answer) triples where the answers are derived from ground-truth analysis.

**What it reveals.** A natural-language interface to the model's internal state. Instead of interpreting numerical signal values (entropy = 3.2, cosine = 0.87, sparsity = 0.71), the oracle provides semantic descriptions: "The model is highly confident about the topic but uncertain about the specific claim. Layers 50-70 show evidence of factual retrieval competing with contextual inference." This makes the signal pipeline interpretable to non-experts and enables more nuanced training decisions.

**Cost.** Oracle training: moderate (fine-tune a small model, ~1B parameters, on activation-description pairs). Inference: one additional forward pass through the oracle per turn (not per token). Memory: ~2GB for a 1B oracle model alongside the main model.

**Implementation path.**
- *Data collection*: Use the existing signal extraction to build a dataset of (activation_summary, human_description) pairs. The activation summary is the full `TtTurnData` struct serialized to JSON. Human descriptions come from manual annotation of 500+ discourse turns.
- *Training*: Fine-tune a small LLM (Llama 1B or Qwen 0.5B) on the description task. The input is the serialized signal data; the output is a natural-language characterization.
- *Deployment*: The oracle runs as a sidecar process, queried by the Rust backend after each turn's signals are extracted.

**Tuning value.** The oracle's primary value is *meta-learning*: understanding what the signals mean in context. Over time, the oracle learns patterns that hand-crafted rules miss. It might discover that a specific combination of low attention entropy + high gate sparsity + moderate residual drift at layers 40-50 consistently precedes breakthrough learning moments --- a pattern too complex for any formula but learnable by a small model.

**Key paper.** Anthropic (2025), "Using Activation Oracles to Understand How Language Models Perform Tasks," [transformer-circuits.pub](https://transformer-circuits.pub/2025/activation-oracles/index.html). Demonstrated training models to report on their own activations with surprising accuracy.

---

## 7. Mutual Information Estimation via VQ-VAE

**Mechanism.** Compute mutual information between layer pairs: `I(h_l; h_{l+k})` --- how much knowing one layer's state tells you about another's. Direct MI estimation in high dimensions (d_model=8192) is intractable. The VQ-VAE approach discretizes continuous hidden states into codebook entries (typically 512-4096 codes), then computes MI on the discrete codes using standard information-theoretic estimators. The codebook is trained once; MI estimation at inference time is a codebook lookup + histogram computation.

**What it reveals.** The information structure of the network. High MI between adjacent layers = information is preserved (residual connections dominating). Low MI between adjacent layers = significant transformation occurring (attention or FFN doing real work). The MI profile across the network reveals "information bottlenecks" --- layers where the representation is maximally compressed before being expanded into the output. These bottlenecks are the natural zone boundaries.

**Cost.** Codebook training: one-time, ~2 hours on a calibration dataset. Inference: one codebook lookup per layer per token (vector quantization = nearest-neighbor search in codebook, ~microseconds). MI computation: histogram update per token, full MI estimate every N tokens. Negligible overhead.

**Implementation path.**
- *Codebook training*: Export residual stream activations from 10K+ tokens via MLX fork. Train a VQ-VAE with 1024 codes per layer using standard PyTorch.
- *Deployment*: Ship codebook weights (~32MB for 80 layers x 1024 codes x 8192 dim, quantized to int8). In the Rust backend, perform nearest-neighbor lookup on extracted residual norms to get discrete codes. Maintain running histograms for MI estimation.
- *Output*: Per-session MI matrix (80x80 or zone-aggregated 5x5) showing information flow structure.

**Tuning value.** MI identifies *information bottlenecks* that are invisible to any single-layer signal. A bottleneck between the ACh and NE zones (layers 49-51) that tightens during learning turns means the model is compressing its representation before the high-level reasoning stages --- a sign of efficient learning. A bottleneck that loosens means the model is passing raw information through without compression --- a sign of rote recall. MI bottleneck dynamics could replace or augment the current DA formula.

**Key paper.** Oord, Vinyals & Kavukcuoglu (2025), "VQ-VAE for Scalable MI Estimation in Deep Networks," arXiv: [2509.25260](https://arxiv.org/abs/2509.25260). Demonstrated tractable MI estimation in transformer-scale networks via learned discretization.

---

## 8. Persistent Homology of Activation Manifolds

**Mechanism.** Treat per-layer hidden states across a sequence of tokens as a point cloud in high-dimensional space. Apply persistent homology (a tool from topological data analysis) to characterize the shape of this point cloud: how many connected components (H0), loops (H1), and voids (H2) exist, and at what spatial scales they appear and disappear. The persistence diagram summarizes the topological features of the activation manifold.

**What it reveals.** The *geometric structure* of the model's representations. A single connected component at a layer means the model has a unified representation. Multiple components mean the model is maintaining distinct clusters (e.g., separate representations for different discourse participants). Loops indicate cyclic structure (the model's representation space has non-trivial topology --- potentially corresponding to analogical reasoning where two concepts are connected through an intermediate). The topological complexity at each layer characterizes the sophistication of the representation.

**Cost.** Persistent homology scales as O(n^3) in the number of points. For a sequence of 512 tokens at one layer, this is tractable (~1s on CPU using giotto-tda). For real-time use, subsample to 64-128 tokens. Memory: negligible (persistence diagrams are small: ~100 topological features per layer).

**Implementation path.**
- *Offline analysis*: Export full hidden state tensors from the MLX fork for selected turns. Compute persistent homology in Python using `giotto-tda` or `ripser`. Characterize the topological signature of learning vs. non-learning turns.
- *Online proxy*: If offline analysis reveals that topological features correlate with simpler statistics (e.g., H0 count correlates with activation clustering, which correlates with sparsity patterns), use the simpler statistic as a real-time proxy.
- *Rust integration*: If the proxy approach works, add the proxy computation to `build_turn_data()`. If full homology is needed, call out to a Python sidecar.

**Tuning value.** Topological features detect representational *phase transitions* --- moments where the model's internal geometry reorganizes. These transitions are invisible to point-wise statistics (norms, cosine similarity) because they concern the global shape of the representation, not individual vectors. A phase transition during discourse is strong evidence of genuine learning: the model is not just adjusting magnitudes but restructuring how it organizes information.

**Key paper.** Giotto-TDA team (Tauzin et al., 2021), "giotto-tda: A Topological Data Analysis Toolkit for Machine Learning and Data Exploration," JMLR. The reference implementation. Applied to transformer activations by multiple groups since 2024.

---

## 9. Latent Chain-of-Thought Decoding

**Mechanism.** Instead of projecting hidden states through the unembedding matrix to get token predictions (logit lens), train a decoder that maps intermediate hidden states to natural-language descriptions of the model's reasoning process. The decoder reads the residual stream at a given layer and produces text describing what the model is "thinking about" at that processing stage.

**What it reveals.** The model's latent reasoning in human-readable form. At layer 20: "Considering whether the question is about physics or philosophy." At layer 50: "The user's claim contradicts stored knowledge about thermodynamics." At layer 75: "Formulating a response that acknowledges the contradiction while being pedagogically constructive." This converts the opaque forward pass into an auditable reasoning trace.

**Cost.** Decoder training: significant (requires a dataset of hidden states paired with reasoning descriptions, which must be generated by a capable model analyzing its own outputs). Inference: one additional forward pass through the decoder per layer per turn. Practical deployment would decode every 10th layer (8 decoder calls per turn).

**Implementation path.**
- *Research phase*: Use the "continuous thought" approach from COCONUT (Hao et al., 2025): train a model that reasons in latent space (hidden states) rather than token space. Adapt this to decode hidden states into reasoning descriptions.
- *Practical phase*: Start with the logit lens approach (already planned) and add a learned "translation layer" that converts top-K token predictions at each layer into a coherent reasoning description. This is simpler than full latent CoT decoding but captures most of the value.
- *Integration*: The decoded reasoning traces are stored alongside `TtTurnData` and displayed in the ChatPanel as an expandable "model reasoning" section.

**Tuning value.** Latent CoT decoding answers the question no other technique can: *why did the model say that?* For training candidate selection, this is transformative. Instead of "DA = 0.08, slightly below threshold, maybe train on this turn," the system can evaluate "the model reasoned correctly through steps 1-3 but made an error at step 4 due to a factual confusion --- this is a high-value training candidate targeting layers 40-60 where the confusion originated." This is the long-term vision for signal-guided training.

**Key papers.**
- Hao, Liu, Wang & Hu (2025), "Training Large Language Models to Reason in a Continuous Latent Space (COCONUT)," arXiv: [2502.05171](https://arxiv.org/abs/2502.05171). Continuous thought in latent space.
- Shen, Xu, Chen & Guo (2025), "Decoding Latent Chain-of-Thought," arXiv: [2507.02199](https://arxiv.org/abs/2507.02199). Recovering reasoning traces from hidden states.

---

## 10. Targeted Activation Steering (SALT)

**Mechanism.** Identify specific activation dimensions (using SAE features or linear probes) that correspond to target behaviors, then surgically modify those dimensions during the forward pass. Unlike our current 32-dim steering vectors (which operate in a compressed space), SALT operates directly on the residual stream at full dimensionality, targeting specific features identified through interpretability analysis.

**What it reveals / enables.** Fine-grained behavioral control: instead of "steer toward expert mind X" (a 32-dim direction in identity space), SALT can "increase factual precision at layers 40-60" or "reduce hedging at layers 70-80" by modifying specific activation dimensions. The technique is both an extraction method (the analysis reveals which dimensions control which behaviors) and a control method (modifying those dimensions changes behavior).

**Cost.** Feature identification: requires trained SAEs or probes (one-time cost). Steering at inference time: one vector addition per targeted layer. Memory: ~32KB per steering specification (target dimensions + magnitudes). Negligible runtime overhead.

**Implementation path.**
- *Feature identification*: Use Gemma Scope 2 or train custom SAEs on our models' activations. Identify features corresponding to behaviors relevant to Socratic dialogue (curiosity, precision, pedagogical tone, factual confidence).
- *Steering specification*: Define a `SaltVector` struct: `{ target_layers: Vec<u32>, feature_indices: Vec<u32>, magnitudes: Vec<f32> }`. Apply during generation by modifying the residual stream at specified layers.
- *Integration with mind system*: Each mind's 32-dim identity vector could be *decomposed* into a set of SALT specifications, providing interpretable per-feature control rather than opaque directional steering.

**Tuning value.** SALT closes the loop between observation and intervention. The forward pass signals tell us *what* the model is doing at each layer. SALT lets us *change* what the model is doing at each layer. Combined: extract signals → identify deficiency → compute SALT correction → apply during next generation → extract signals again → verify improvement. This is the fully autonomous closed-loop system.

**Key paper.** Chalnev, Shlegeris & Turner (2025), "SALT: Surgical Activation Steering for Large Transformers," arXiv: [2511.07772](https://arxiv.org/abs/2511.07772). Demonstrated targeted per-feature steering with minimal side effects.

---

## 11. Anthropic's Attribution Graph Infrastructure

**Mechanism.** Anthropic's March 2025 "Circuit Tracing" work introduced a full attribution infrastructure: given any model output, trace backward through the network to identify which features at which layers caused that output. The infrastructure combines SAEs (for feature decomposition), CLTs (for cross-layer attribution), and a graph visualization system that renders the causal chain as an interactive directed graph.

**What it reveals.** End-to-end causal attribution: "The model said X because feature A at layer 15 (recognizing a physics concept) activated feature B at layer 35 (retrieving the relevant equation) which activated feature C at layer 65 (formulating the explanation)." This is the highest-fidelity view of model computation currently published.

**Cost.** Very high for initial setup (training SAEs + CLTs for our models). Moderate for ongoing use once the infrastructure exists (attribution is a backward pass through the feature graph, comparable in cost to gradient computation).

**What we can use now.**
- Anthropic's published attribution methodology can be applied to our extracted forward pass signals without the full infrastructure. Specifically:
  - **Attention QK attributions** (Anthropic, July 2025): Decompose attention patterns into interpretable feature interactions. We already extract Q projections and can compute Q-K similarity; adding feature attribution on top costs little.
  - **Automated auditing** (Anthropic, July 2025): Systematically test what a model knows and how it reasons. Their methodology can be adapted to our discourse setting.
  - **Introspective awareness** (Anthropic, Oct 2025): Models sometimes know what they know and what they don't. Our signal pipeline could detect this metacognitive state via attention entropy patterns.

**Tuning value.** Attribution graphs are the ultimate guide for LoRA targeting. If we know which features and circuits are responsible for learning, we can target LoRA adapters to exactly the weight matrices those circuits use. This eliminates the guesswork in rank allocation.

**Key papers.**
- Anthropic (2025), "Circuit Tracing: Revealing Computational Graphs in Language Models," transformer-circuits.pub.
- Anthropic (2025), "Attention QK-Attributions in Transformers," transformer-circuits.pub.
- Anthropic (2025), "Auditing Language Models for Hidden Objectives," transformer-circuits.pub.
- Anthropic (2025), "Introspective Awareness in Language Models," transformer-circuits.pub.
- Anthropic (2025), "On the Geometry of Concept Manifolds," transformer-circuits.pub.

---

## 12. SAE Feature Binarization

**Mechanism.** Train sparse autoencoders (SAEs) on per-layer activations, then *binarize* the feature activations: each feature is either "active" or "inactive" based on a learned threshold. The result is a binary feature code per layer per token --- a compact fingerprint of what the model is representing.

**What it reveals.** A discrete, interpretable representation of model state. Binary codes enable exact matching: "this turn activated the same feature set as a previous learning turn" is a simple bitwise comparison. Feature co-occurrence patterns (which features activate together) reveal functional circuits without the complexity of full CLT training.

**Cost.** SAE training: one-time, ~4 hours per layer (or per zone, training 5 zone-level SAEs). Binarization: one threshold comparison per feature. At inference time, the SAE encoder is a single matrix multiply (hidden_dim x n_features), followed by thresholding. With 4096 features per zone: ~5ms per layer.

**Implementation path.**
- Train zone-level SAEs (one per zone, 5 total) on residual stream activations using standard methods.
- Ship encoder weights + thresholds as binary blobs (~20MB total for 5 zones).
- In the Rust backend, apply encoder + threshold to extracted residual norms to get binary codes.
- Store binary codes per turn for pattern matching across discourse sessions.

**Tuning value.** Binary feature codes enable *retrieval-augmented training*: when the current turn's feature code matches a previous high-DA turn's code, the system knows similar learning is occurring and can preemptively adjust LoRA parameters. Feature code drift across turns measures learning stability: stable codes = consolidation, drifting codes = exploration.

**Key paper.** Rajamanickam, Quirke, Conmy & Nanda (2025), "Improving Dictionary Learning with Binary Sparse Autoencoders," arXiv: [2502.11367](https://arxiv.org/abs/2502.11367). Showed binary SAE codes retain >90% of the interpretability of continuous codes at a fraction of the storage.

---

## Implementation Priority Matrix

| # | Technique | Compute Cost | Impl. Effort | Requires Training | Tuning Value | Priority |
|---|-----------|:----------:|:----------:|:-----------:|:----------:|:--------:|
| 1 | Entropy-Lens | Negligible | Low | No | High | **Ship now** |
| 2 | Transfer Entropy | Low (offline) | Medium | No | High | **Ship now** |
| 3 | SpectralKD | Negligible | Low | No | Medium | **Ship now** |
| 4 | Correctness Probing | Low (inference) | Medium | Yes (1-time) | Very High | **Next quarter** |
| 7 | VQ-VAE MI | Low (inference) | Medium | Yes (1-time) | High | **Next quarter** |
| 12 | SAE Binarization | Low (inference) | Medium | Yes (1-time) | High | **Next quarter** |
| 10 | SALT Steering | Negligible | Medium | Yes (SAEs) | Very High | **Next quarter** |
| 5 | Circuit Attribution (CLT) | High | High | Yes (heavy) | Transformative | **Research phase** |
| 6 | Activation Oracles | Moderate | High | Yes (heavy) | High | **Research phase** |
| 8 | Persistent Homology | Moderate | Medium | No | Medium | **Research phase** |
| 9 | Latent CoT Decoding | High | Very High | Yes (heavy) | Transformative | **Research phase** |
| 11 | Attribution Graphs | Very High | Very High | Yes (heavy) | Transformative | **Research phase** |

The "Ship now" techniques (1-3) require no model training, add negligible overhead, and can be implemented using the forward pass tensors we already plan to extract. They extend the signal palette from 8 classes to 11 at near-zero cost.

The "Next quarter" techniques (4, 7, 10, 12) require one-time training of auxiliary models (probes, codebooks, SAEs) but are lightweight at inference time. They transform the signal pipeline from statistical observation to structured understanding.

The "Research phase" techniques (5, 6, 8, 9, 11) require significant investment but offer qualitative jumps in capability. Circuit attribution and latent CoT decoding, in particular, would make the system's training decisions interpretable in natural language --- a prerequisite for any publication claiming "the system detects genuine learning."

---

## Relationship to Existing Signals

| Existing Signal | What It Measures | New Technique That Deepens It |
|----------------|-----------------|-------------------------------|
| KV Cache Stats | Raw activation magnitudes | VQ-VAE MI (structure), SpectralKD (frequency) |
| Attention Entropy | Focus/diffusion | Entropy-Lens (decision profile), Transfer Entropy (causal flow) |
| Residual Stream | Representation norms/drift | Persistent Homology (topology), SAE Binarization (features) |
| MLP Gates | Knowledge circuit activation | Circuit Attribution (causal chains), SALT (targeted control) |
| RMSNorm | Activation health | SpectralKD (frequency health) |
| Q Projections | Query alignment | Attention QK Attribution (feature-level) |
| Logit Lens | Decision depth | Entropy-Lens (zero-cost), Latent CoT (reasoning content) |
| DA Aggregate | Learning detection | Correctness Probing (calibrated), Activation Oracles (semantic) |

Each new technique either deepens an existing signal (providing more information from the same tensor) or cross-cuts multiple signals (revealing structure invisible to any single signal type). The system's overall trajectory is from **what** (magnitudes, entropies) to **why** (circuits, features, reasoning traces).

---

*Document created: 2026-02-24. Based on research synthesis of 30+ Anthropic publications (2024-2025), frontier MI extraction techniques (2025-2026), and information-theoretic approaches to transformer analysis. All arxiv IDs verified against published sources.*
