# Experiment Gaps: Critical Analysis and Alternative Designs

## Executive Summary

After reviewing `run_experiments.py`, `test_ratio_variance.py`, `test_normalization_modes.py`, `test_adaptive_gains.py`, and `bio_propagate.py`, I have identified significant gaps in experimental coverage, methodological concerns, and alternative experiments that would provide stronger evidence for the claims being made.

**Key Finding:** The current experiments demonstrate that the system *works mechanically* but do not establish that it *works meaningfully*. We have shown that V6 amplifies signals by ~8x and that zone gains modulate distribution, but we have not shown that this produces better learning outcomes, that the neurotransmitter mapping is valid, or that the biological framing provides predictive power beyond simpler alternatives.

---

## Part 1: What We Did NOT Test

### 1.1 Downstream Learning Outcomes

**Gap:** No experiments measure whether the biological propagation actually improves learning.

**What we tested:** Signal magnitude, zone distribution, ratio stability
**What we did NOT test:**
- Does V6 produce better task performance than V1?
- Does V6 produce faster convergence?
- Does V6 generalize better to held-out data?
- Does V6 resist catastrophic forgetting better?

**Why this matters:** We show V6 is "stronger" (8x more delta), but stronger is not necessarily better. Higher learning rates can destabilize training. We have no evidence that the biological structure improves outcomes.

**Alternative Experiment:**
```
EXPERIMENT: Downstream Performance Comparison

Setup:
1. Task: Socratic dialogue quality (rated by GPT-4 or human eval)
2. Baseline: V1 linear propagation at LR=8e-5 (matched magnitude)
3. Treatment: V6 biological propagation at LR=1e-5
4. Control: No learning (frozen weights)

Protocol:
- 100 multi-turn dialogues on philosophy/reasoning topics
- Measure: Response coherence, argument depth, consistency across turns
- Pre/post quality scores for each method

Hypothesis to test: V6 produces qualitatively different (not just stronger) learning
Falsification: If V1@8x-LR matches V6@1x-LR, biological structure adds no value
```

### 1.2 Zone Mapping Validation

**Gap:** The neurotransmitter zone assignments (GLU=0-10, GABA=10-20, etc.) are assumed, never validated.

**What we assumed:** Layers 70-80 function like dopaminergic reward circuits
**What we did NOT test:**
- Do these layers actually behave differently during reward-relevant tasks?
- Does manipulating "DA zone" selectively affect reward-like behaviors?
- Are the zone boundaries meaningful or arbitrary?

**Why this matters:** If the zone assignments are wrong, the entire biological framing is a fiction layered on top of a simple layer-weighted learning rate.

**Alternative Experiments:**
```
EXPERIMENT A: Causal Zone Ablation

Protocol:
1. Lesion study: Zero out learning in each zone individually
2. Task: Mixed battery (factual recall, reasoning, emotional response)
3. Measure: Which zone ablations affect which task types?

Prediction if zones are real:
- DA ablation impairs reward/preference learning
- ACh ablation impairs attention-requiring tasks
- GLU ablation impairs basic encoding

Falsification: If ablations show no task-specific effects, zones are arbitrary
```

```
EXPERIMENT B: Zone Activation Profiling

Protocol:
1. Run 100 prompts across categories: factual, emotional, reasoning, creative
2. Measure activation variance per zone for each category
3. Test: Do "DA layers" show elevated activity during reward-relevant prompts?

Prediction if zones are real:
- Emotional/reward prompts -> high DA zone variance
- Attention-demanding prompts -> high ACh zone variance

Falsification: If activation patterns don't differ by prompt type, zones don't map to function
```

### 1.3 Hebbian Learning Validity

**Gap:** The "fire together, wire together" claim is central but untested.

**What we assume:** Co-activation patterns in the KV cache reflect meaningful associations worth strengthening
**What we did NOT test:**
- Do layers that co-activate during correct responses differ from incorrect responses?
- Does strengthening co-activation actually improve subsequent accuracy?
- Is there any correlation between KV similarity and semantic relatedness?

**Alternative Experiment:**
```
EXPERIMENT: Correct vs Incorrect Co-activation Patterns

Protocol:
1. Generate 200 question-answer pairs with known correct answers
2. Run model, record which answers are correct/incorrect
3. Extract connectivity matrices for correct vs incorrect trials
4. Compare: Do correct trials have different connectivity structure?

Prediction if Hebbian learning is valid:
- Correct trials should show tighter/different connectivity patterns
- Reinforcing "correct" patterns should improve accuracy

Falsification: If connectivity is identical regardless of correctness, we're reinforcing noise
```

### 1.4 Temporal Dynamics

**Gap:** All experiments use single-prompt or sequential-prompt designs. No true temporal analysis.

**What we tested:** Static snapshots and turn-by-turn accumulation
**What we did NOT test:**
- How does connectivity evolve WITHIN a response generation?
- Are there oscillatory patterns (like biological brain waves)?
- Does early vs late firing carry different information?

**Alternative Experiment:**
```
EXPERIMENT: Token-by-Token Dynamics

Protocol:
1. For a single prompt, extract KV cache state at each generated token
2. Compute connectivity matrix evolution over 100 tokens
3. Measure: Stability, drift, oscillation, phase transitions

Questions:
- Does connectivity stabilize or keep changing?
- Are there critical points where structure shifts?
- Should we propagate once or continuously?
```

### 1.5 Model Architecture Dependence

**Gap:** All experiments use a single model (Llama-3.3-70B-4bit).

**What we did NOT test:**
- Does V6/V1 ratio change with model size? (7B vs 70B)
- Do zone mappings work for models with different layer counts? (32, 40, 80 layers)
- Is the effect real or an artifact of this specific model/quantization?

**Alternative Experiment:**
```
EXPERIMENT: Model Generalization

Protocol:
1. Run identical experiments on:
   - Llama-3.2-1B (16 layers)
   - Llama-3.2-8B (32 layers)
   - Llama-3.3-70B (80 layers)
2. Adjust zone boundaries proportionally (or test if proportional scaling works)
3. Compare V6/V1 ratios and variance patterns

Falsification: If results don't transfer across models, the approach is overfit to Llama-70B
```

---

## Part 2: Experimental Design Flaws and Confounds

### 2.1 Confound: Learning Rate and Magnitude Conflation

**Problem:** V6 produces 8x more delta than V1. All comparisons are at equal LR, so we're comparing different effective learning rates.

**Confounded claim:** "V6 is better than V1"
**Actual claim:** "V6 at LR=1e-5 is different from V1 at LR=1e-5"

**Fix:** Always include V1 at 8x learning rate as a control. The real question is whether V6's *structure* matters, not its *magnitude*.

### 2.2 Confound: Prompt Selection Bias

**Problem:** Prompts in `test_ratio_variance.py` and `test_adaptive_gains.py` are hand-selected. Results may not generalize.

Current prompts:
- 10 prompts, chosen for "diversity"
- No systematic sampling
- No coverage analysis

**Fix:**
```
Better prompt selection:
1. Sample 100 prompts from standardized benchmarks (MMLU, HellaSwag, etc.)
2. Include prompts that caused model errors (adversarial)
3. Include prompts with known ground truth for validation
4. Report results with confidence intervals
```

### 2.3 Confound: Response Length Variability

**Problem:** Experiments generate variable numbers of tokens (50 max, stop at EOS). Different response lengths create different cache states.

**Impact:** A prompt that generates 10 tokens has very different connectivity from one that generates 50 tokens. We're comparing apples and oranges.

**Fix:**
```
Control for response length:
1. Generate fixed token count for all prompts (e.g., always 50 tokens)
2. Or: normalize metrics by token count
3. Or: stratify analysis by response length buckets
```

### 2.4 Confound: Cache Accumulation in Multi-Turn

**Problem:** In `experiment_4_multi_turn`, the cache accumulates across turns. Each turn builds on prior context.

**Impact:** We can't tell if changes are due to learning or context accumulation.

**Fix:**
```
Disentangle learning from context:

Condition A: Learn + accumulate (current)
Condition B: Learn + reset cache between turns
Condition C: No learn + accumulate (context only)
Condition D: No learn + reset (pure per-turn baseline)

Compare A-C to isolate learning effect from context effect
```

### 2.5 Flaw: No Statistical Significance Testing

**Problem:** No experiments report confidence intervals, p-values, or effect sizes.

**Example:** CV of 1.7% vs 5.8% is reported as "3x more variable" but:
- Is this difference statistically significant?
- How much variance comes from prompt sampling?
- What's the test-retest reliability?

**Fix:**
```
Statistical rigor:
1. Run each experiment 5+ times with different random seeds
2. Report mean +/- std for all metrics
3. Use permutation tests or bootstrap for significance
4. Calculate effect sizes (Cohen's d)
5. Correct for multiple comparisons when testing many prompts
```

### 2.6 Flaw: No Negative Controls

**Problem:** We test V1 vs V6 but never test obviously wrong approaches.

**Missing controls:**
- Random connectivity matrix (shuffled zone assignments)
- Inverted zone gains (suppress DA, boost GLU)
- Uniform random deltas (no signal structure)

**Why this matters:** If inverted zones work equally well, the neurotransmitter mapping is meaningless.

**Fix:**
```
Negative control experiment:

Conditions:
1. V6 correct zones: GLU=0-10, GABA=10-20, ..., DA=70-80
2. V6 shuffled zones: Random layer-to-zone assignment
3. V6 inverted gains: DA=0.5, GLU=3.5 (opposite of theory)
4. V6 random: Random deltas with same magnitude distribution

If (1) doesn't outperform (2), (3), (4), the biological mapping adds no value.
```

---

## Part 3: What Would Falsify Our Conclusions?

### 3.1 Current Claim: "Biological propagation amplifies learning signals"

**Would be falsified if:**
- V1 at matched magnitude produces identical downstream outcomes
- The 8x amplification is an artifact of normalization, not biological structure
- Removing any "biological" component (zones, connectivity, firing transform) preserves the 8x

### 3.2 Current Claim: "Zone gains control learning distribution"

**Would be falsified if:**
- Random zone assignments produce the same distribution control
- Zone gain effects don't transfer to different models
- Zone boundaries are arbitrary (e.g., 0-15 works as well as 0-10 for GLU)

### 3.3 Current Claim: "Adaptive gains make the system content-responsive"

**Would be falsified if:**
- Adaptive gains don't improve downstream task performance
- The increased CV is just noise amplification
- Different prompts within the same category show the same CV as across categories

### 3.4 Current Claim: "The DA zone handles reward/identity"

**Would be falsified if:**
- Ablating DA zone doesn't selectively impair reward-related tasks
- DA zone activation doesn't correlate with reward-relevant prompt features
- Any 10-layer block in the network shows similar behavior

---

## Part 4: Alternative Experiments with Higher Information Value

### 4.1 CRITICAL: The "Simpler Alternative" Test

**Motivation:** The biological propagation adds significant complexity. Does it add value over simpler alternatives?

```
EXPERIMENT: Complexity vs Benefit

Alternatives to test (ordered by complexity):
1. Uniform: Apply same delta to all layers
2. Linear gradient: Delta increases linearly with depth
3. V1: KV similarity * firing
4. V1 + layer weighting: V1 with hand-tuned per-layer LR
5. V6 zones only: V1 + zone gains (no connectivity matrix)
6. V6 full: Current biological propagation

For each, measure:
- Downstream task performance (not just delta magnitude)
- Compute cost
- Stability over training

Question: What's the simplest approach that achieves 90% of V6's benefit?
If (5) matches (6), the connectivity computation is wasted effort.
```

### 4.2 CRITICAL: Closed-Loop Learning Validation

**Motivation:** We measure signals but never close the loop on learning.

```
EXPERIMENT: Does Learning Actually Learn?

Protocol:
1. Define target behavior: "Respond with exactly one sentence"
2. Run 50 Socratic dialogues with live V6 learning
3. Measure: Does the model increasingly produce single-sentence responses?

Variants:
- Target: "Always include a question in responses"
- Target: "Match the user's formality level"
- Target: "Acknowledge uncertainty explicitly"

Success criterion: Measurable behavioral change in target direction
Failure criterion: No behavioral change, or random drift
```

### 4.3 Information-Theoretic Validation

**Motivation:** We claim connectivity captures meaningful relationships. Validate with information theory.

```
EXPERIMENT: Connectivity Information Content

Protocol:
1. For 1000 prompts, compute connectivity matrices
2. Cluster prompts by connectivity similarity
3. Check: Do connectivity clusters align with semantic clusters?

Metrics:
- Normalized Mutual Information between connectivity clusters and topic labels
- Correlation between connectivity distance and embedding distance (semantic)

Prediction: High mutual information if connectivity captures meaning
Falsification: No better than random clustering
```

### 4.4 Intervention Study

**Motivation:** Correlational evidence is weak. We need causal evidence.

```
EXPERIMENT: Steering by Connectivity Manipulation

Protocol:
1. Identify prompts where model gives wrong answer (factual QA)
2. Extract connectivity from correct vs incorrect trials
3. Apply "correct" connectivity pattern to incorrect trials
4. Does this improve accuracy?

Alternatively:
1. Run prompt with and without DA zone gain
2. Measure: Does DA gain actually increase "confidence" or "commitment" in responses?

This moves from "connectivity exists" to "connectivity matters causally"
```

### 4.5 Long-Range Dependency Test

**Motivation:** The tau (distance decay) parameter assumes nearby layers cooperate. Is this true?

```
EXPERIMENT: Distance Decay Validation

Protocol:
1. Analyze co-activation patterns: Do nearby layers actually co-activate more?
2. Test different tau values (5, 20, 80, infinity)
3. Measure: Which tau best predicts actual co-activation?

If optimal tau is very high (no decay), distance decay adds nothing.
If optimal tau varies by task, tau should be adaptive, not fixed.
```

---

## Part 5: Priority Ranking of Missing Experiments

| Priority | Experiment | Effort | Information Value |
|----------|-----------|--------|-------------------|
| 1 | Downstream performance comparison | High | CRITICAL |
| 2 | Simpler alternative test | Medium | CRITICAL |
| 3 | Negative controls (shuffled zones) | Low | HIGH |
| 4 | Model generalization | Medium | HIGH |
| 5 | Closed-loop learning validation | High | HIGH |
| 6 | Zone ablation study | Medium | MEDIUM |
| 7 | Correct vs incorrect connectivity | Medium | MEDIUM |
| 8 | Token-by-token dynamics | Low | MEDIUM |
| 9 | Information-theoretic validation | High | MEDIUM |
| 10 | Statistical significance pass | Low | Required |

---

## Part 6: Concrete Next Steps

### Immediate (before claiming success):

1. **Add negative controls to existing experiments:**
   - Shuffled zone assignments
   - Inverted zone gains
   - Random connectivity matrix
   - ~1 hour of work, high value

2. **Add magnitude-matched V1 baseline:**
   - V1 at LR=8e-5 alongside V6 at LR=1e-5
   - If these match, V6 adds no value
   - ~30 minutes of work, critical

3. **Add statistical significance:**
   - Run each experiment 5x
   - Report mean +/- std
   - ~2 hours of work, required for credibility

### Short-term (before publication/release):

4. **Downstream task evaluation:**
   - Pick 3 measurable tasks (QA accuracy, summarization quality, dialogue coherence)
   - Compare V1 vs V6 on actual outcomes
   - ~1-2 days of work

5. **Model generalization:**
   - Test on Llama-8B and Llama-1B
   - ~1 day of work

### Medium-term (research roadmap):

6. **Zone validation studies** (ablation, activation profiling)
7. **Closed-loop learning experiments**
8. **Information-theoretic analysis**

---

## Conclusion

The current experiments demonstrate mechanical functionality but leave critical questions unanswered:

1. **Does it actually improve learning outcomes?** Unknown.
2. **Is the biological framing meaningful or just metaphor?** Unknown.
3. **Is there a simpler approach with the same benefit?** Untested.
4. **Do results generalize beyond this specific model?** Untested.

Before claiming that biological wave propagation is a valid approach to Socratic learning, we need:
- Downstream performance evidence
- Negative controls showing the structure matters
- Statistical significance
- Model generalization

The current work is a promising prototype, but the experimental evidence is insufficient to support the claims being made. The experiments that would *falsify* the approach have not been run.
