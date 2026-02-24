# Academic Landscape: Cross-Calibrating Socratic Tuner Against the Research Frontier

This document positions the Socratic Tuner's forward pass signal instrumentation system within the broader mechanistic interpretability and adaptive fine-tuning research landscape. We trace the intellectual lineage of each subsystem -- zone-mapped signal extraction from KV caches, attention entropy analysis, residual stream monitoring, LoRA-based adaptive training, and neurotransmitter-analog modeling -- to the foundational and frontier papers that inform our design. The goal is not merely citation but cross-calibration: understanding where our system extends existing work, where it diverges, and where genuinely novel territory begins.

---

## 1. Mechanistic Interpretability: The Theoretical Foundation

The entire premise of extracting meaningful signals from a transformer's forward pass rests on the hypothesis that internal representations are structured, decomposable, and interpretable. This hypothesis has been progressively validated by a decade of work.

**Rai, Zhou, Feng, Saparov & Yao (2024)** provide the most comprehensive task-centric survey of mechanistic interpretability (MI) for transformer-based language models, organizing the field around three pillars: features, circuits, and universality. Their taxonomy -- covering probing, causal intervention, activation patching, and circuit discovery -- maps directly onto the analytical vocabulary we use when deciding which transformer layers carry which signals. (arXiv: [2407.02646](https://arxiv.org/abs/2407.02646))

**Bereska & Gavves (2024)** frame MI explicitly through the lens of AI safety, arguing that reverse-engineering computational mechanisms into human-understandable algorithms provides the granular, causal understanding required for alignment. Their treatment of scalability challenges -- the gap between toy-model interpretability and production-scale models -- is directly relevant to our system, which must extract zone signals from 80-layer models in real time. (arXiv: [2404.14082](https://arxiv.org/abs/2404.14082))

The conceptual foundation for understanding *why* signals are extractable from individual neurons and layer ranges comes from **Elhage, Hume, Olsson, Schiefer, Henighan, Kravec, Hatfield-Dodds, Lasenby, Drain, Chen, Grosse, McCandlish, Kaplan, Amodei, Wattenberg & Olah (2022)** at Anthropic. Their "Toy Models of Superposition" demonstrates that neural networks pack multiple features into individual neurons via superposition, but crucially shows that this superposition has geometric structure -- features organize along polytope faces -- meaning that even polysemantic neurons carry decodable information. This validates our approach of reading aggregate statistics from layer ranges rather than requiring per-neuron monosemanticity. (arXiv: [2209.10652](https://arxiv.org/abs/2209.10652))

**Cunningham, Ewart, Riggs, Huben & Sharkey (2023)** demonstrated that sparse autoencoders can recover monosemantic features from language model activations, providing a practical decomposition method. While our system does not use SAEs directly (we operate on raw KV cache statistics), their work validates the premise that interpretable structure exists in the activation space we are reading from. (arXiv: [2309.08600](https://arxiv.org/abs/2309.08600))

**Templeton, Conerly, Marcus, Lindsey, Bricken, Chen, Pearce, Citro, Ameisen, Jones, Cunningham, Turner, McDougall, MacDiarmid, Freeman, Sumers, Rees, Batson, Jermyn, Carter, Olah & Henighan (2024)** at Anthropic scaled sparse autoencoders to Claude 3 Sonnet, extracting tens of millions of features that proved to be multilingual, multimodal, and highly abstract. Their "Scaling Monosemanticity" work is the strongest evidence to date that meaningful feature structure persists at production scale -- the exact regime where our signal extraction operates. ([Transformer Circuits, 2024](https://transformer-circuits.pub/2024/scaling-monosemanticity/))

### Key Research Groups

- **Anthropic Mechanistic Interpretability Team**: Chris Olah, Nelson Elhage, Catherine Olsson, Tristan Hume, Tom Conerly, Adly Templeton, Trenton Bricken. The foundational group for circuits-level interpretability.
- **Neel Nanda** (Google DeepMind): Creator of TransformerLens, leading researcher on grokking, induction heads, and sparse autoencoders (Gemma Scope, Gated SAEs). Former Anthropic.
- **Jacob Steinhardt** (UC Berkeley, Statistics & EECS): Co-designed MMLU, co-authored Concrete Problems in AI Safety, co-founded Transluce. Research spans interpretability, robustness, and alignment.
- **David Bau** (Northeastern University, Khoury College): Pioneer of model editing (ROME, MEMIT, UCE). Funded by Open Philanthropy for mechanistic interpretability research.

---

## 2. Attention Analysis: Entropy as a Diagnostic

Our system computes attention entropy across layer ranges as a primary signal source. The theoretical and empirical grounding for this comes from three distinct research threads.

**Zhai, Likhomanenko, Littwin, Busbridge, Ramapuram, Zhang, Gu & Susskind (2023)** demonstrated that attention entropy serves as a reliable proxy for training stability in transformers. They showed that low attention entropy correlates with training instability (oscillating loss or divergence) and proposed sigma-reparameterization to prevent entropy collapse. Their finding that attention entropy tracks model health across architectures and tasks validates our use of entropy statistics as zone-level health indicators. Published at ICML 2023. (arXiv: [2303.06296](https://arxiv.org/abs/2303.06296))

**Choi, Son, Kim & Kim (2025)** introduced HIES (Head Importance-Entropy Score), integrating head importance scores with attention entropy for transformer pruning. Their key insight -- that entropy and importance provide complementary evidence about per-head contribution -- parallels our approach of combining entropy with other KV cache statistics to compute zone-level aggregates. (arXiv: [2510.13832](https://arxiv.org/abs/2510.13832))

**Zhang, Wang, Huang, Fang, Zhang, Deng, Li & Yu (2024)** identified that irregularly high attention entropy is a key factor in performance degradation during parallel context encoding. Their methods for reducing entropy through attention sinks and selective mechanisms directly inform our understanding of what anomalous entropy readings mean in the context of Socratic dialogue. Published at ACL 2025. (arXiv: [2412.16545](https://arxiv.org/abs/2412.16545))

**Olsson, Elhage, Nanda, Joseph, DasSarma, Henighan, Mann, Askell, Bai, Chen, Conerly, Drain, Ganguli, Hatfield-Dodds, Hernandez, Johnston, Jones, Kernion, Lovitt, Ndousse, Amodei, Brown, Clark, Kaplan, McCandlish & Olah (2022)** at Anthropic presented the landmark induction heads paper, providing six lines of evidence that induction heads are the mechanistic source of in-context learning. The precise temporal correlation they found -- induction heads developing at exactly the point of a sudden increase in in-context learning ability -- is the archetype for the kind of signal-to-learning correlation our DA pipeline attempts to detect. (arXiv: [2209.11895](https://arxiv.org/abs/2209.11895))

---

## 3. Residual Stream and Representation Analysis

The residual stream -- the additive pathway through which information flows across transformer layers -- is the physical substrate our zone model partitions. Understanding its information dynamics is essential.

**Yu, Yang, Liu & Ananiadou (2023)** explored how the residual stream carries predictions across layers, analyzing subvalue contributions from both attention and FFN modules. Their finding that all layers and modules contribute to next-word prediction -- not just final layers -- validates our decision to instrument the full 80-layer depth rather than reading only from output layers. (arXiv: [2312.12141](https://arxiv.org/abs/2312.12141))

**Gurnee & Tegmark (2023)** discovered that large language models learn linear representations of space and time in their residual streams, identifying individual "space neurons" and "time neurons." Their work demonstrates that the residual stream contains structured, semantically meaningful representations at a granularity that justifies zone-level signal extraction. Published at ICLR 2024. (arXiv: [2310.02207](https://arxiv.org/abs/2310.02207))

**Lawson, Farnik, Houghton & Aitchison (2024)** introduced multi-layer SAEs (MLSAEs) trained on residual stream activations across all transformer layers simultaneously. Their surprising finding -- that individual latents are often active at a single layer for a given token but may activate at different layers for different tokens -- suggests that our fixed zone boundaries (GLU 0-10, GABA 10-20, ACh 20-50, NE 50-70, DA 70-80) capture functional specialization that is real but more fluid than a rigid mapping implies. (arXiv: [2409.04185](https://arxiv.org/abs/2409.04185))

**Ferrando, Sarti, Bisazza & Costa-jussa (2024)** provide a concise technical primer on interpretability techniques for decoder-only transformers, covering both the component-level mechanics (attention heads, MLP blocks, layer norms) and the interpretability methods (probing, causal intervention, logit lens). This serves as the reference implementation guide for anyone building instrumentation on top of transformer internals. (arXiv: [2405.00208](https://arxiv.org/abs/2405.00208))

**Miao, Cho & Ungar (2026)** introduced CORAL (Correctness-Optimized Residual Activation Lens), using regularized MLP probes on residual activations for inference-time steering. Their demonstration of 10% accuracy improvements and 50% ECE reduction through residual stream probing validates that distributed correctness signals are extractable from the same activation space our system instruments. (arXiv: [2602.06022](https://arxiv.org/abs/2602.06022))

---

## 4. MLP/Gate Analysis

Our GLU zone (layers 0-10) is named for the Gated Linear Unit activations that dominate early transformer layers. Understanding what MLP and gating layers compute is critical to interpreting signals from this zone.

**Geva, Schuster, Berant & Levy (2021)** established the foundational metaphor: transformer feed-forward layers operate as key-value memories, where keys correlate with textual patterns and values induce output distributions. Their finding that lower layers capture shallow patterns while upper layers learn semantic ones directly motivates our zone hierarchy -- GLU (shallow/structural) through DA (deep/semantic). Published at EMNLP 2021. (arXiv: [2012.14913](https://arxiv.org/abs/2012.14913))

**Gerstner & Schutze (2025)** examined cosine similarity between input and output weights of gated neurons (SwiGLU/GeGLU), identifying "enrichment neurons" (which amplify detected directions) and "depletion neurons" (which reduce them). Their finding that enrichment neurons dominate in early-middle layers while depletion dominates in later layers maps suggestively onto our zone model: GLU/GABA zones may be enrichment-dominated (building up representations) while NE/DA zones may be depletion-dominated (refining and selecting). Analyzed across 12 models. (arXiv: [2505.17936](https://arxiv.org/abs/2505.17936))

**Qiu, Wang, Zheng, Huang, Wen, Yang, Men, Yu, Huang, Huang, Liu, Zhou & Lin (2025)** demonstrated that applying head-specific sigmoid gates after scaled dot-product attention consistently improves performance, training stability, and scaling properties. Selected as a NeurIPS 2025 Oral (top 1.5%), with the technique subsequently integrated into the Qwen3-Next architecture. Their finding that gating mechanisms eliminate "attention sinks" is relevant to our interpretation of anomalous low-entropy signals in early layers. (arXiv: [2505.06708](https://arxiv.org/abs/2505.06708))

---

## 5. The Logit Lens Family

The logit lens and its descendants represent the most direct precedent for our approach: projecting intermediate transformer states into interpretable spaces.

**nostalgebraist (2020)** introduced the logit lens on LessWrong, applying the final-layer unembedding matrix to intermediate layer activations to decode what the model "believes" at each processing step. This blog post launched an entire research direction and is the conceptual ancestor of our per-layer signal extraction. ([LessWrong, 2020](https://www.lesswrong.com/posts/AcKRB8wDpdaN6v6ru/interpreting-gpt-the-logit-lens))

**Belrose, Ostrovsky, McKinney, Furman, Smith, Halawi, Biderman & Steinhardt (2023)** refined the logit lens into the "Tuned Lens" by training affine probes at each layer, making predictions more reliable and unbiased. Tested on models up to 20B parameters. Their demonstration that latent prediction trajectories can detect malicious inputs with high accuracy suggests our zone signals could serve a similar anomaly-detection function. Published at CoNLL 2023. (arXiv: [2303.08112](https://arxiv.org/abs/2303.08112))

**Katz, Belinkov, Geva & Wolf (2024)** extended interpretability to the backward pass with the "Backward Lens," proving that gradient matrices can be decomposed as low-rank linear combinations of forward and backward pass inputs. Winner of an EMNLP 2024 Best Paper Award. Their work suggests that gradient-space projections could complement our forward-pass-only signal extraction. (arXiv: [2402.12865](https://arxiv.org/abs/2402.12865))

**Wang (2025)** developed LogitLens4LLMs, extending the original logit lens technique to modern architectures (Llama 3.1, Qwen 2.5) with component-specific hooks for both attention and MLP outputs. This toolkit demonstrates the engineering feasibility of full-stack layer-wise analysis at production scale with low inference overhead -- the same engineering challenge we face. (arXiv: [2503.11667](https://arxiv.org/abs/2503.11667))

---

## 6. KV Cache Research

Our signal extraction pipeline reads directly from the KV cache. The academic KV cache literature focuses primarily on efficiency (compression, eviction, quantization), but several papers reveal properties of the cache that inform our signal interpretation.

**Zhang, Sheng, Zhou, Chen, Zheng, Cai, Song, Tian, Re, Barrett, Wang & Chen (2023)** introduced H2O (Heavy-Hitter Oracle), demonstrating that a small portion of KV cache tokens contribute most of the attention value. Their "heavy hitter" concept -- that attention mass concentrates on specific tokens -- is directly relevant to our attention entropy calculations, where low entropy indicates heavy-hitter dominance. Published at NeurIPS 2023. (arXiv: [2306.14048](https://arxiv.org/abs/2306.14048))

**Li, Huang, Yang, Venkitesh, Locatelli, Ye, Cai, Lewis & Chen (2024)** introduced SnapKV, demonstrating that each attention head consistently focuses on specific prompt features during generation. This consistency property is what makes our zone-level signal extraction reliable across turns: if heads were chaotic, zone aggregates would be meaningless. Published at NeurIPS 2024. (arXiv: [2404.14469](https://arxiv.org/abs/2404.14469))

**Xiao, Tian, Chen, Han & Lewis (2023)** discovered "attention sinks" -- the phenomenon that retaining KV entries for initial tokens is critical for stable generation. StreamingLLM demonstrated stable language modeling with up to 4 million tokens. Their attention sink concept explains anomalous signals we observe in the first few positions of our KV cache reads. Published at ICLR 2024. (arXiv: [2309.17453](https://arxiv.org/abs/2309.17453))

**Li, Li, Tian, Tang, Xu, Chen, Hu, Dong, Li & Chen (2024)** provide the most comprehensive survey of KV cache management, categorizing strategies into token-level (selection, merging, quantization, low-rank decomposition), model-level (architectural innovations), and system-level (memory management, scheduling) optimizations. Accepted at TMLR 2025. Our system occupies a unique position in their taxonomy: we use the KV cache not for efficiency but as a signal source. (arXiv: [2412.19442](https://arxiv.org/abs/2412.19442))

**arXiv 2601.20326 (2025)** ("Beyond Speedup -- Utilizing KV Cache for Sampling and Reasoning") is the closest academic work to our KV-cache-as-signal-source approach. The authors propose treating KV caches as lightweight representations for downstream tasks, demonstrating Chain-of-Embedding and adaptive fast/slow thinking switching. Published at ICLR 2026. Their framing of KV caches as "a free, effective substrate" for reasoning validates our core architectural decision. (arXiv: [2601.20326](https://arxiv.org/abs/2601.20326))

---

## 7. Causal Tracing and Circuit Discovery

While our system extracts statistical aggregates rather than performing causal interventions, the circuit discovery literature provides the theoretical justification for treating specific layer ranges as functionally specialized.

**Meng, Bau, Mitchell & Finn (2022)** developed ROME (Rank-One Model Editing), using causal tracing to demonstrate that factual associations are stored in localized, directly-editable computations within middle-layer feed-forward modules. Their finding of localized storage is the strongest evidence that our zone model's assumption -- different layer ranges serve different functions -- is grounded in the model's actual computational structure. Published at NeurIPS 2022. (arXiv: [2202.05262](https://arxiv.org/abs/2202.05262))

**Wang, Variengien, Conmy, Shlegeris & Steinhardt (2022)** reverse-engineered the Indirect Object Identification (IOI) circuit in GPT-2 Small, identifying 26 attention heads grouped into 7 functional classes. This remains the largest end-to-end circuit reverse-engineering in the wild. Their path patching methodology demonstrates that specific attention heads can be classified by function -- exactly the premise underlying our zone-to-function mapping. (arXiv: [2211.00593](https://arxiv.org/abs/2211.00593))

**Conmy, Mavor-Parker, Lynch, Heimersheim & Garriga-Alonso (2023)** automated circuit discovery with ACDC, which rediscovered 5/5 component types in the Greater-Than circuit by selecting 68 of 32,000 edges. NeurIPS 2023 Spotlight. Their work shows that functional circuits are sparse and discoverable, suggesting that our zone-level aggregates, while coarser than circuit-level analysis, capture real functional boundaries. (arXiv: [2304.14997](https://arxiv.org/abs/2304.14997))

**Geiger, Ibeling, Zur, Chaudhary, Chauhan, Huang, Arora, Wu, Goodman, Potts & Icard (2025)** established causal abstraction as the theoretical foundation for mechanistic interpretability, providing precise formalizations for polysemantic neurons, the linear representation hypothesis, modular features, and graded faithfulness. Published in JMLR Volume 26. Their framework unifies activation patching, causal tracing, sparse autoencoders, concept erasure, and steering -- all methods our system either uses or could incorporate. (arXiv: [2301.04709](https://arxiv.org/abs/2301.04709))

---

## 8. LoRA and Adaptive Fine-Tuning

Our training pipeline produces LoRA adapters from signal-detected learning events. The LoRA family is the enabling technology.

**Hu, Shen, Wallis, Allen-Zhu, Li, Wang, Wang & Chen (2022)** introduced LoRA, demonstrating that freezing pre-trained weights and injecting trainable low-rank decomposition matrices achieves performance on par with full fine-tuning while reducing trainable parameters by 10,000x. Published at ICLR 2022. This is the foundation of our entire training subsystem. (arXiv: [2106.09685](https://arxiv.org/abs/2106.09685))

**Zhang, Chen, Bukharin, Karampatziakis, He, Cheng, Chen & Zhao (2023)** developed AdaLoRA, which adaptively allocates rank budget across weight matrices based on importance scoring via singular value decomposition. Published at ICLR 2023. AdaLoRA's principle -- that different weight matrices deserve different adaptation budgets -- directly informs our potential for signal-guided rank allocation, where zone activity could determine which layers receive higher LoRA ranks. (arXiv: [2303.10512](https://arxiv.org/abs/2303.10512))

**Liu, Wang, Yin, Molchanov, Wang, Cheng & Chen (2024)** introduced DoRA, decomposing pre-trained weights into magnitude and direction components and applying LoRA only to the directional update. ICML 2024 Oral. DoRA's weight decomposition parallels our signal decomposition: both seek to separate what changes (direction/signal) from how much it changes (magnitude/amplitude). (arXiv: [2402.09353](https://arxiv.org/abs/2402.09353))

**Qing, Gao, Zhou, Diao, Yang & Vosoughi (2024)** developed AlphaLoRA, using Heavy-Tailed Self-Regularization theory to allocate LoRA experts per layer based on training quality. Their finding that layer training quality varies significantly across layers is the LoRA-side evidence for what our zone model assumes: different layer ranges have different learning dynamics. (arXiv: [2410.10054](https://arxiv.org/abs/2410.10054))

**Huang & Balestriero (2024)** introduced ALLoRA, eliminating LoRA's dropout and scaling factor in favor of adaptive per-parameter learning rates. Their analysis of LoRA's initialization pathology (B initialized at zero creating slow training dynamics) is relevant to our adapter training, where signal-detected learning events may require rapid adaptation incompatible with slow-start dynamics. (arXiv: [2410.09692](https://arxiv.org/abs/2410.09692))

---

## 9. Neuromodulation in AI

Our zone model is named after biological neurotransmitter systems (GLU, GABA, ACh, NE, DA). This naming is not decorative -- it reflects a genuine hypothesis that transformer layer ranges exhibit functional analogs to neuromodulatory systems. The academic literature on neuromodulation in AI is sparse but growing.

**Mei, Rodriguez-Garcia, Takeuchi, Wainstein, Hubig, Mohsenzadeh & Ramaswamy (2025)** provide the most directly relevant work: a comprehensive study of how dopamine, acetylcholine, serotonin, and noradrenaline dynamics can improve adaptive and continuous learning in artificial neural networks. Their case study demonstrating DA-driven reward processing and NA-based cognitive flexibility in a Go/No-Go task mirrors our DA-as-learning-detector and NE-as-novelty-detector design. This paper is the closest academic validation of our neurotransmitter-analog architecture. (arXiv: [2501.06762](https://arxiv.org/abs/2501.06762))

**Tang, Zhang, Xu, Chen, Cheng, Leng, Guo & He (2023)** proposed Neuro-Modulated Hebbian Learning (NHL) for fully test-time adaptation. Their approach -- using competitive lateral inhibition and feedback neuro-modulation to enable unsupervised online adaptation -- parallels our signal-driven training decisions, where the DA aggregate acts as the neuro-modulatory feedback that determines whether a turn triggers LoRA training. Published at CVPR 2023. (arXiv: [2303.00914](https://arxiv.org/abs/2303.00914))

**arXiv 2206.12520 (2022)** demonstrates neuromodulated synaptic plasticity in spiking neural networks, showing that neuroscience-derived learning rules can be trained via meta-learning (learning to learn through gradient descent). While operating in a different computational paradigm (SNNs vs. transformers), the core principle -- that neuromodulation enables online learning adaptation -- is the same principle our system implements at the zone level. (arXiv: [2206.12520](https://arxiv.org/abs/2206.12520))

**Wang, Guo, Qiang, Li, Zheng, Xiong & Hua (2024)** introduced NeuronML (Neuromodulated Meta-Learning), modeling flexible network structure in meta-learning with bi-level optimization. Their formalization of three required properties -- frugality, plasticity, and sensitivity -- maps onto our zone model's implicit assumptions: GLU/GABA provide structural frugality, ACh provides plasticity, and NE/DA provide sensitivity. (arXiv: [2411.06746](https://arxiv.org/abs/2411.06746))

---

## 10. Steering Vectors

Our system produces 32-dimensional steering vectors from mind parameter matrices. The academic steering vector literature provides the theoretical framework.

**Zou, Phan, Chen, Campbell, Guo, Ren, Pan, Yin, Mazeika, Dombrowski, Goel, Li, Byun, Wang, Mallen, Basart, Koyejo, Song, Fredrikson, Kolter & Hendrycks (2023)** introduced Representation Engineering (RepE), taking a top-down approach that places population-level representations at the center of analysis. RepE methods for monitoring and manipulating cognitive phenomena (honesty, harmlessness, power-seeking) provide the theoretical grounding for our mind steering vectors, which modulate model cognition toward specific expert perspectives. (arXiv: [2310.01405](https://arxiv.org/abs/2310.01405))

**Turner, Thiergart, Leech, Udell, Vazquez, Mini & MacDiarmid (2023)** introduced Activation Addition (ActAdd), computing steering vectors from contrast pairs and adding them during the forward pass. Their key distinctions -- computed rather than learned, operating on activation space rather than weight space, requiring as few as 2 samples -- describe exactly the regime our mind steering vectors operate in. Each mind's 32-dim vector is a pre-computed steering direction applied at inference time. (arXiv: [2308.10248](https://arxiv.org/abs/2308.10248))

---

## 11. Where Socratic Tuner Fits: The Synthesis

Surveying the landscape reveals that our system occupies a genuinely novel intersection. No existing published work combines all three of our core capabilities:

**(a) Real-time forward pass signal extraction during dialogue.** The logit lens family (nostalgebraist, Belrose et al., Katz et al.) projects intermediate states for interpretation, but as post-hoc analysis tools, not as real-time instrumentation driving system behavior. CORAL (Miao et al., 2026) uses residual activations for steering but not for learning detection. The "Beyond Speedup" KV cache paper (2601.20326) treats caches as representations but for sampling/reasoning, not for neurotransmitter-analog signal extraction.

**(b) Neurotransmitter-analog zone mapping.** Mei et al. (2025) is the only paper that models multiple neuromodulators (DA, ACh, NA, 5-HT) in artificial learning systems, and they operate at the network architecture level, not as a layer-range mapping onto transformer internals. Our 5-zone model (GLU, GABA, ACh, NE, DA mapped to transformer layers 0-80) has no direct precedent.

**(c) Signal-driven LoRA training decisions.** AdaLoRA (Zhang et al., 2023) and AlphaLoRA (Qing et al., 2024) allocate adaptation budgets based on layer importance, but the importance signal comes from gradient statistics or weight matrix properties, not from forward-pass neurotransmitter analogs. No existing work uses a DA-like aggregate computed from KV cache entropy, coherence, and novelty to trigger fine-tuning.

The closest individual papers to our overall system are:
- **Mei et al. (2025)** for the multi-neuromodulator framework applied to learning
- **arXiv 2601.20326** for KV cache reuse beyond efficiency
- **Turner et al. (2023)** for inference-time steering via computed vectors
- **AdaLoRA** for signal-guided adaptation budget allocation

But none of these combine real-time signal extraction, zone-mapped neurotransmitter analogs, and signal-driven training into a unified dialogue system. The Socratic Tuner is best characterized as **applied mechanistic interpretability for continuous learning**: using the theoretical tools developed by the MI community not to understand a model post-hoc but to drive a live training loop.

---

## 12. Key Research Groups and Authors

### Mechanistic Interpretability
| Group | Key Researchers | Affiliation | Focus |
|-------|----------------|-------------|-------|
| Anthropic MI | Chris Olah, Nelson Elhage, Catherine Olsson, Tom Conerly, Adly Templeton, Trenton Bricken | Anthropic | Circuits, superposition, SAEs, monosemanticity |
| Neel Nanda Lab | Neel Nanda | Google DeepMind | TransformerLens, grokking, induction heads, Gemma Scope |
| Steinhardt Group | Jacob Steinhardt, Kevin Wang, Nora Belrose | UC Berkeley | Tuned Lens, IOI circuit, robustness, Transluce |
| Bau Lab | David Bau, Kevin Meng | Northeastern University | ROME, MEMIT, UCE, model editing |
| Geiger Group | Atticus Geiger, Zhengxuan Wu | Stanford / Pr(Ai)2R | Causal abstraction, DAS, interchange intervention |

### Attention and Residual Stream
| Group | Key Researchers | Affiliation | Focus |
|-------|----------------|-------------|-------|
| Apple ML | Shuangfei Zhai, Jason Ramapuram | Apple | Attention entropy, sigma-reparameterization |
| MIT/Tegmark | Wes Gurnee, Max Tegmark | MIT | Spatial/temporal representations in LLMs |
| UPC/Groningen | Javier Ferrando, Gabriele Sarti, Arianna Bisazza | UPC Barcelona / Groningen | Transformer inner workings primer |

### KV Cache
| Group | Key Researchers | Affiliation | Focus |
|-------|----------------|-------------|-------|
| FMInference | Zhenyu Zhang, Beidi Chen | CMU / Meta | H2O heavy-hitter oracle |
| Song Han Lab | Guangxuan Xiao, Song Han | MIT | StreamingLLM, attention sinks |
| SnapKV | Yuhong Li, Deming Chen | UIUC | KV cache compression |

### LoRA Family
| Group | Key Researchers | Affiliation | Focus |
|-------|----------------|-------------|-------|
| Microsoft Research | Edward Hu, Yelong Shen, Weizhu Chen | Microsoft | Original LoRA |
| NVIDIA Research | Shih-Yang Liu, Pavlo Molchanov | NVIDIA | DoRA weight decomposition |
| Georgia Tech | Qingru Zhang, Tuo Zhao | Georgia Tech | AdaLoRA adaptive budget |

### Neuromodulation in AI
| Group | Key Researchers | Affiliation | Focus |
|-------|----------------|-------------|-------|
| Multi-neuromodulator | Jie Mei, Srikanth Ramaswamy | Various | DA/ACh/NA/5-HT dynamics in ANNs |
| NHL | Tang et al. | Various | Hebbian neuro-modulated test-time adaptation |
| NeuronML | Jingyao Wang, Hui Xiong | Various | Neuromodulated meta-learning |

---

## Summary Table: Socratic Tuner Subsystems Mapped to Academic Literature

| Socratic Tuner Subsystem | Function | Most Relevant Papers | arXiv IDs |
|--------------------------|----------|---------------------|-----------|
| **Zone Model** (5 zones, 80 layers) | Layer-range functional partitioning | Geva et al. 2021 (FFN as KV memories); Gerstner & Schutze 2025 (enrichment/depletion by layer); Meng et al. 2022 (localized factual storage) | 2012.14913, 2505.17936, 2202.05262 |
| **KV Cache Signal Extraction** | Raw signal source from forward pass | H2O (Zhang et al. 2023); SnapKV (Li et al. 2024); Beyond Speedup (2601.20326); StreamingLLM (Xiao et al. 2023) | 2306.14048, 2404.14469, 2601.20326, 2309.17453 |
| **Attention Entropy** | Per-head entropy as zone signal component | Zhai et al. 2023 (entropy collapse); Zhang et al. 2024 (entropy as key factor); Olsson et al. 2022 (induction heads) | 2303.06296, 2412.16545, 2209.11895 |
| **DA Aggregate** (learning detector) | `0.5*f(Q) + 0.25*N + 0.25*f(C)` | Mei et al. 2025 (multi-neuromodulator dynamics); Tang et al. 2023 (NHL feedback modulation) | 2501.06762, 2303.00914 |
| **Residual Stream Monitoring** | Cross-layer representation tracking | Yu et al. 2023 (residual stream subvalues); Gurnee & Tegmark 2023 (space/time); Lawson et al. 2024 (multi-layer SAEs); CORAL 2026 | 2312.12141, 2310.02207, 2409.04185, 2602.06022 |
| **Logit Lens Integration** | Layer-wise prediction decoding | nostalgebraist 2020; Belrose et al. 2023 (Tuned Lens); Katz et al. 2024 (Backward Lens); Wang 2025 (LogitLens4LLMs) | --, 2303.08112, 2402.12865, 2503.11667 |
| **LoRA Training Pipeline** | Signal-triggered adapter generation | Hu et al. 2022 (LoRA); Zhang et al. 2023 (AdaLoRA); Liu et al. 2024 (DoRA); Qing et al. 2024 (AlphaLoRA) | 2106.09685, 2303.10512, 2402.09353, 2410.10054 |
| **Steering Vectors** (32-dim mind identity) | Inference-time cognition modulation | Zou et al. 2023 (RepE); Turner et al. 2023 (ActAdd) | 2310.01405, 2308.10248 |
| **Circuit-Level Validation** | Theoretical grounding for zone boundaries | Conmy et al. 2023 (ACDC); Wang et al. 2022 (IOI); Geiger et al. 2025 (Causal Abstraction) | 2304.14997, 2211.00593, 2301.04709 |
| **Superposition/Feature Theory** | Why zone-level aggregates are meaningful | Elhage et al. 2022 (Toy Models); Cunningham et al. 2023 (SAEs); Templeton et al. 2024 (Scaling Monosemanticity) | 2209.10652, 2309.08600, -- |

---

*Last updated: 2026-02-23. This document covers 40+ papers across 10 research areas. The Socratic Tuner's unique contribution lies at the intersection of real-time mechanistic interpretability, neurotransmitter-analog modeling, and signal-driven adaptive fine-tuning -- a combination without direct precedent in the published literature.*
