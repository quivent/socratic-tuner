# Forward Pass Signal Instrumentation — Corpus

A collection of scientific documents describing the Socratic Tuner's forward pass signal instrumentation system: what we capture, what it means, what we can do with it, and where it fits in the academic landscape.

## Reading Order

| # | Document | Audience | Summary |
|---|----------|----------|---------|
| 01 | [Signal Taxonomy](01-signal-taxonomy.md) | Engineers, researchers | Complete catalog of 8 signal classes: what tensor each comes from, what statistics we extract, what they mean |
| 02 | [Learning Signatures](02-learning-signatures.md) | Researchers, tuning practitioners | Multi-signal diagnostic patterns: how to distinguish learning from recall from reasoning |
| 03 | [Training Applications](03-training-applications.md) | ML engineers, practitioners | Practical guide: LoRA targeting, candidate scoring, instability detection, enhanced DA formula |
| 04 | [Academic Landscape](04-academic-landscape.md) | Researchers, reviewers | Cross-calibration against 40+ arxiv papers, key authors and groups, where our work fits |
| 05 | [Neurotransmitter Model](05-neurotransmitter-model.md) | Neuroscience-curious, conceptual overview | The zone model: why mapping layers to neurotransmitters works, where it breaks down |
| 06 | [Future Directions](06-future-directions.md) | All | 3D visualization, closed-loop training, adaptive zones, publication potential |
| 07 | [Extraction Frontier](07-extraction-frontier.md) | Researchers, engineers | 12 techniques beyond current instrumentation: entropy profiling, transfer entropy, spectral analysis, circuit attribution, activation oracles, and more |
| 08 | [Signal Atlas](08-signal-atlas.md) | All | Visual reference atlas: all 9 signal types with ASCII diagrams, per-signal deep dives, zone profiles, cross-signal interaction maps, learning patterns, and preset guide |

## Also See

- [Forward Pass Instrumentation](../FORWARD_PASS_INSTRUMENTATION.md) — The original implementation specification (signal semantics, data flow, memory cost, implementation architecture)
- [Signal Pipeline](../socrates-library/02-signal-pipeline.md) — Pre-instrumentation signal pipeline documentation
- [Architecture](../architecture.md) — System-level architecture

## Key Numbers

- **9 signal classes** (2 pre-existing + 7 forward pass, including entropy lens and spectral)
- **80 layers** mapped to 5 neurotransmitter-analog zones
- **~15 MB** extra GPU memory for full instrumentation
- **6 configurable presets** (Minimal, Light, Standard, Full, Research)
- **40+ papers** cross-referenced across 10 research areas
- **183 Rust tests** passing, 0 failures

## System Requirements

Forward pass signals require an instrumented inference server (llama.cpp fork or MLX fork with signal extraction hooks). The system degrades gracefully without instrumentation — all signals are `Option<T>` and the DA formula automatically excludes missing components.
