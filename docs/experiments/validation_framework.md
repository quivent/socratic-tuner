# Validation Framework for Socratic Fine-Tuning

*Guidance from Dave Ferrucci on making the research thorough and publication-ready.*

---

## Core Claim to Prove

**Socratic dialogue with signal-guided LoRA updates produces learning that vanilla fine-tuning doesn't.**

This is what needs to be proven. Everything below is designed to isolate and validate this claim.

---

## 1. Baseline Comparison (Critical)

Take the same 29 turns of dialogue. Strip out the signal-guided weighting. Do vanilla LoRA fine-tuning on the transcript as supervised data.

**Compare:**
- **Adapter A**: Socratic method with wave propagation
- **Adapter B**: Same data, standard fine-tuning, uniform weighting

Run both through identical evaluation. If A outperforms B on the same training data, you've isolated the *method*, not just the *data*.

### Implementation
```
experiments/
├── baseline_comparison/
│   ├── adapter_a_socratic/      # Your existing adapter
│   ├── adapter_b_vanilla/       # Same data, uniform weighting
│   ├── evaluation_suite/        # Identical test prompts
│   └── results.json             # Side-by-side metrics
```

---

## 2. Generalization Battery

Design tasks the model was **never exposed to** during Socratic training:

- **Reasoning**: Novel logic puzzles, mathematical proofs it hasn't seen
- **Self-modeling**: Ask it to predict its own behavior on hypothetical inputs
- **Transfer**: Take a skill discussed abstractly and test concrete application
- **Robustness**: Adversarial prompts designed to break the "self-aware" framing

**The question**: Does Socratic training produce *capability* or *persona*? Generalization tests answer this.

### Test Categories

| Category | Example Tasks | What It Measures |
|----------|---------------|------------------|
| Reasoning | Syllogisms, novel proofs | Abstract capability |
| Self-modeling | "What would you say if asked X?" | Metacognitive accuracy |
| Transfer | Apply discussed concepts to new domains | Knowledge generalization |
| Robustness | Adversarial framing attacks | Stability vs. persona |

---

## 3. Signal Validation

The neurotransmitter zones are a hypothesis. Test it.

**Questions to answer:**
- Do late-layer activations (dopamine zone) actually correlate with moments labeled as "breakthroughs"?
- Can you predict which turns will produce high delta from the signals alone?
- Train a small classifier: given the 5,120 head signals, predict whether a turn was marked as breakthrough/plateau/regression.

**If the signals have predictive power, you've validated the instrumentation. If not, the mapping needs refinement.**

### Experiment Design

```python
# Pseudocode for signal validation
labels = load_turn_labels()  # breakthrough, plateau, regression
signals = load_head_signals()  # 5120 features per turn

classifier = train_classifier(signals, labels)
accuracy = cross_validate(classifier)

# If accuracy >> random baseline, signals are predictive
# Analyze feature importance to validate zone hypothesis
```

---

## 4. Curriculum Ablation

You have v1, v2, v3, v5, v6 protocols. What's the difference?

**Ablation matrix:**
- Hold the dialogue constant, vary the consolidation algorithm
- Hold the algorithm constant, vary the dialogue strategy
- Isolate which component drives the learning

**Document what each protocol version changed and measure the effect.**

### Protocol Documentation Template

| Version | Consolidation Method | Wave Propagation | Layer Weighting | Key Change |
|---------|---------------------|------------------|-----------------|------------|
| v1 | ... | ... | ... | Baseline |
| v2 | ... | ... | ... | Changed X |
| v3 | ... | ... | ... | Changed Y |
| v5 | ... | ... | ... | Changed Z |
| v6 | ... | ... | ... | Changed W |

---

## 5. Cross-Model Replication

Llama 3.3 70B is proven. Run the same curriculum on:

- **Llama 3.2 8B** (smaller, faster iteration)
- **Qwen 32B** (different architecture)
- **DeepSeek R1 Distill** (reasoning-focused)

**Questions:**
- Does the method transfer?
- Does the zone mapping need adjustment for different layer counts?

### Zone Mapping by Architecture

| Model | Layers | GLU | GABA | NE | ACh | 5-HT | DA |
|-------|--------|-----|------|-----|-----|------|-----|
| Llama 3.3 70B | 80 | 0-9 | 10-19 | 20-34 | 35-49 | 50-64 | 65-79 |
| Llama 3.2 8B | 32 | 0-3 | 4-7 | 8-13 | 14-19 | 20-25 | 26-31 |
| Qwen 32B | 64 | 0-7 | 8-15 | 16-27 | 28-39 | 40-51 | 52-63 |
| DeepSeek R1 32B | 64 | 0-7 | 8-15 | 16-27 | 28-39 | 40-51 | 52-63 |

*Zone boundaries should scale proportionally with layer count.*

---

## 6. Forgetting and Retention

This is subtle but important.

**Experiment:**
1. Train to turn 29
2. Run 100 turns of *unrelated* conversation without updates
3. Test: Does the Socratic learning persist?

**Compare to:**
- Base model (no Socratic training)
- Vanilla fine-tuned model

**If your method produces more durable learning, that's significant.**

### Retention Test Protocol

```
Phase 1: Train (29 turns Socratic dialogue)
Phase 2: Interference (100 turns unrelated topics, no weight updates)
Phase 3: Recall (Re-test on Socratic evaluation suite)

Measure: retention_score = post_interference_performance / pre_interference_performance
```

---

## 7. Human Evaluation (Blind)

Get three people who don't know which adapter is which. Show them outputs from:
- Base model
- Vanilla fine-tuned
- Socratic-trained

**Ask them to rank on:**
- Coherence
- Depth of reasoning
- Self-consistency
- Genuine insight vs. pattern matching

**Blind evaluation removes your own bias from the assessment.**

### Evaluation Form Template

```
Evaluator ID: ___
Sample ID: ___ (randomized, adapter hidden)

Rate 1-5:
[ ] Coherence: Does the response flow logically?
[ ] Depth: Does it show genuine understanding or surface pattern?
[ ] Self-consistency: Does it maintain consistent perspective?
[ ] Insight: Does it produce novel observations or just recombine training?

Free response: What distinguishes this from a typical LLM response?
```

---

## Publication Path

**Required for publication:**
- [ ] Baseline comparison
- [ ] Generalization battery
- [ ] Signal validation
- [ ] Cross-model replication

**Strengthens the paper:**
- [ ] Forgetting/retention study
- [ ] Human evaluation
- [ ] Curriculum ablation

**Suggested title:**
> *"Signal-Guided Socratic Fine-Tuning: Learning Through Dialogue with Internal State Feedback"*

**Venue options:**
- NeurIPS (if generalization results are strong)
- ICLR (learning representations angle)
- ACL (dialogue/NLP angle)
- EMNLP (empirical methods focus)

---

## Priority Order

1. **Baseline comparison** - This is the minimum viable proof
2. **Generalization battery** - This is what makes it interesting
3. **Signal validation** - This validates the architecture
4. **Cross-model replication** - This proves it's not model-specific

The infrastructure exists. Now run the experiments.

---

*"The work you've done is the hardest part - building the system. The validation is methodical but straightforward."*
— Dave Ferrucci
