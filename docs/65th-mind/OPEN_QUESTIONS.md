# 65th Mind: Open Questions

Every unresolved question, contradiction, and decision point. Organized by severity.

---

## Critical: Must Resolve Before Next Version

### OQ-1: The Epistemic Circularity Problem

**The problem**: The DA signal is `0.5 * quality + 0.25 * novelty + 0.25 * coherence`, where quality = dopamine_peak from KV cache, novelty = ach_peak, coherence = serotonin_score. These are the model's own internal activations while generating its own response. The model grades its own homework.

**Why it matters**: The training loop could converge to a fixed point that produces high DA but says nothing useful. A confidently wrong response gets high DA, gets weighted heavily, gets trained on. The loop reinforces whatever the model already does well by its own measure.

**Proposed solutions**:
1. **Human feedback** — `emergent_turn_binary` (thumbs up/down) and `emergent_turn_rated` (1-5) commands exist but aren't wired into the main discourse loop. DA comes from KV cache, not from the user.
2. **Cross-mind disagreement** — If Shannon and Feynman give different answers to the same prompt, the disagreement itself is informative. The system doesn't do multi-mind evaluation on the same prompt today.
3. **Response matrix** (ARCHITECTURE.md) — 1,024 canonical questions create an external coordinate system. The hardest version of this solution.
4. **Held-out evaluation** — Generate on unseen prompts, measure factual accuracy or consistency with prior answers.

**Status**: Identified in REDESIGN.md. No implementation work started on any solution.

**Decision needed**: Which solution(s) to pursue? They're not mutually exclusive. Human feedback is the cheapest to wire in. Response matrix is the most rigorous but costs ~14 days of automated evaluation to bootstrap.

---

### OQ-2: Which Architecture Are We Building?

**The contradiction**: Documentation describes 5 different architectures:

| Version | Parameters | Dimensions | Training Signal | Document |
|---------|-----------|------------|-----------------|----------|
| v1 (current) | 41K | 32 | DA from KV cache | README.md |
| v2 (scaled minimal) | 41K | 32 | Supervised regression | IDENTITY_MODEL_SCALED.md |
| v3 (scaled medium) | 2.65M | 512 | Supervised | IDENTITY_MODEL_SCALED.md |
| v4 (Socratic) | 1.33M | 256 | DA from discourse | IDENTITY_MODEL_SOCRATIC.md |
| v5 (response matrix) | 2.6-4.5M | 1024 | Canonical questions + REINFORCE | ARCHITECTURE.md |

**Status**: v1 is implemented. v5 is proposed. v2-v4 are dead branches in the docs.

**Decision needed**: Is the next step v5 (response matrix), or iterative improvements to v1? If v5, the project needs 1,024 questions chosen before anything else can happen. If iterative, wire in human feedback (OQ-1, option 1) as the minimum viable fix.

---

### OQ-3: The 32-Dimension Bottleneck

**The problem**: 32 dimensions is enough to separate 64 points (routing), but it can't represent what makes Feynman *Feynman*. REDESIGN.md argues persuasively that cognitive style includes hundreds of axes: problem decomposition, analogy preference, uncertainty tolerance, aesthetic judgment, teaching mode, etc.

**The tension**: The current router uses 32-dim `MindVector = [f32; 32]`. Changing this touches every mind vector (all 64), every test, every serialization format. It's a breaking change.

**Proposed solutions**:
1. **Keep 32 for routing, add richer space for identity** — Two separate embedding spaces (already exists: GeniusMatrix is 64x64, router is 64x32)
2. **Response matrix approach** — 1024-dim question-space replaces 32-dim routing
3. **Expand incrementally** — The emergent model already has `MAX_DIMENSIONS` capacity; let it grow beyond 32

**Status**: The GeniusMatrix already provides a 64-dim space. The NeurotransmitterModel's steering output is 256-dim. Only routing is 32-dim. The question is whether routing needs to be richer or whether 32 is sufficient for its purpose (selecting which minds to activate).

**Decision needed**: Is 32-dim routing the bottleneck, or is the bottleneck elsewhere (training signal, data, model capacity)?

---

## Important: Should Resolve Before Shipping

### OQ-4: Human Feedback Integration

**Current state**: Three feedback commands exist:
- `emergent_turn_binary` — Thumbs up (0.85) / down (0.15) mapped to quality
- `emergent_turn_rated` — 1-5 rating mapped to 0.1-0.9
- `emergent_turn` — Direct quality/novelty/coherence triple

None are wired into the main discourse loop in DiscourseRunner.svelte. When the user has a conversation, DA comes entirely from KV cache signals.

**What's needed**: A UI element (thumbs up/down, star rating, or both) after each response, with the rating flowing into the TrainingLoop's DA computation alongside the automated signal.

**Proposed weighting** (from ARCHITECTURE.md):
```
quality = α × human_rating + β × cross_mind_agreement + γ × da_signal
Default: α=0.50, β=0.30, γ=0.20
If no human rating: β=0.60, γ=0.40
```

**Status**: Backend complete. Frontend integration not started.

---

### OQ-5: KV Cache Signal Extraction is Partially Placeholder

**Current state**: `generation.rs` contains `placeholder_signals()` that generates synthetic signals when real KV cache extraction is not wired. The real `compute_signals_from_kv()` path works but requires the MLX server to expose `/v1/kv_cache`.

**Impact**: If placeholder signals are being used in production, the entire measurement pipeline is measuring noise. DA computed from placeholders is random. Training candidates selected by random DA are random. The loop produces nothing.

**Status**: This is listed in README.md "Known Issues." The Candle inference engine (`instrumented_llama.rs`) guarantees KV access. The MLX path may or may not expose it depending on server implementation.

**Decision needed**: Is the current deployment using real KV signals or placeholders? If placeholders, everything downstream of measurement is invalidated. Switch to Candle for signal extraction, or confirm MLX server exposes KV cache.

---

### OQ-6: NeurotransmitterModel Capacity Limits

**Current state**: Fixed-size tensors mean the model has hard limits on `MAX_CONCEPTS`, `MAX_DIMENSIONS`, and `MAX_VOCAB`. When capacity is reached, no new concepts or dimensions can emerge. The `emergent_vocab_info` command exposes current utilization.

**What are the limits?** The constants are defined in the `emergent_mind` crate but aren't documented in any of the 15 docs I read.

**Decision needed**: What happens when the model fills up? Options:
1. Stop learning (current behavior)
2. Evict lowest-weight concepts/dimensions
3. Grow the tensors (requires architecture change)
4. Start a new model and transfer learned structure

---

### OQ-7: EmergentMind.svelte Decomposition

**Current state**: 2,843 lines. The `emergent-mind/` subfolder has 7 sub-components, but the parent still holds too much logic. By the project's own convention (sub-folder when 3+ related sub-components), this should have been decomposed further.

**Impact**: Not a functional issue. It's a maintenance and readability problem. New contributors can't navigate the component.

---

## Design Questions: For the Response Matrix Future

### OQ-8: Token Embedding Path

**The tradeoff** (from ARCHITECTURE.md):

| Option | Parameters | Quality | Coupling |
|--------|-----------|---------|----------|
| Concept tokenizer (4,096 concepts) | ~1M | Lossy (4K bottleneck) | None |
| BPE + learned embeddings | ~8M | High fidelity | None |
| LLM's own embeddings | 0 | Highest | Couples to specific LLM |

Option 3 is the most elegant but couples the 65th Mind to whichever LLM is running. If the LLM changes, the question embeddings must be retrained.

**Decision needed**: Is LLM coupling acceptable? The current system already couples to specific models (KV cache layout is model-specific). If coupling is accepted, Option 3 is clearly best.

---

### OQ-9: Response Matrix Maintenance

**The problem**: As minds evolve (system prompts change, LoRA adapters accumulate), R drifts. The matrix was scored at time T but the minds at time T+N are different.

**Options**:
1. Periodically re-collect R (expensive but clean — 65,536 pairs)
2. Smoothly update from new discourse (cheap but risks drift)
3. Track versions of R and let the model learn the mapping from versioned data

**Status**: Not addressed in any document.

---

### OQ-10: Innovation Residual Sizing

**The question** (from ARCHITECTURE.md): The residual MLP is 1024 → 512 → 1024 (~1M parameters). If pure mind composition is sufficient, these are wasted parameters. Could start with a smaller bottleneck (1024 → 128 → 1024) and grow only if composition proves insufficient.

**Status**: Can't answer without experiments. Need to build the response matrix, train the model, and measure whether the residual contributes.

---

### OQ-11: Cross-Attention Pooling

**The question**: Sum over tokens (current design) vs max vs learned pooling. Sum treats all tokens equally after softmax. Max picks the single most relevant token per question. Learned pooling adds parameters but can weight tokens by importance.

**Status**: Needs ablation study. Can't answer from theory.

---

### OQ-12: Choosing the 1,024 Questions

**The bottleneck for the response matrix approach**. From ARCHITECTURE.md:

Requirements per question:
1. Discriminate (different minds score differently)
2. Stabilize (same mind scores consistently across sessions)
3. Ground (defensible score, human-ratable)

Question generation algorithm:
1. Generate 5,000+ candidates (mine the minds, adversarial pairs, open-ended probing)
2. Score sample (16/64 minds per question, discard low-variance)
3. Full score survivors (all questions x 64 minds)
4. Greedy selection maximizing discrimination × (1 - redundancy)
5. Validate effective rank ≥ 50

**Status**: Algorithm designed. Zero questions generated. This is ~14 days of compute before anything else can happen.

---

## Resolved (For the Record)

### RQ-1: Training Time

**Was**: SPECIFICATION.md claimed "2 minutes." SOCRATIC.md claimed "discourses ARE the training" (hours).

**Resolution**: Both are correct for their contexts. Supervised bootstrap on pre-collected data = minutes. Socratic training from live discourse = hours/days. They're different training phases, not contradictions.

### RQ-2: 41K vs Larger Models

**Was**: Multiple docs proposed different parameter counts.

**Resolution**: 41K is what's implemented. Larger models are proposals for future versions. The current system works at 41K. Whether it works *well enough* is OQ-1 (epistemic circularity).

### RQ-3: Emergence vs Pre-definition

**Was**: EMERGENT.md says "nothing pre-defined." ARCHITECTURE.md says "pre-define 1024 concepts."

**Resolution**: These are different systems. The current implementation (EMERGENT) lets concepts emerge from bigrams. The proposed redesign (ARCHITECTURE) uses pre-defined canonical questions as the coordinate system. The redesign replaces emergence with grounded measurement. Both are valid approaches to different problems.
