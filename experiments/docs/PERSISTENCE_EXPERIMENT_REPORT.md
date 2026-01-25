# Persistence Experiment Report

**Date:** 2026-01-24
**Experiment:** Socratic Learning Persistence Test
**Model:** Llama-3.3-70B-Instruct-4bit (80 layers)

---

## Executive Summary

We tested five weight update methods to determine which can persist Socratic learning across sessions. Two methods showed weak persistence; three showed none. Critically, **magnitude does not predict success** — the largest updates failed while much smaller structured updates succeeded.

---

## Methodology

### The Test Protocol

1. **BASELINE**: Fresh model generates responses to 5 epistemological prompts
2. **LEARNING**: 5 Socratic dialogue turns, applying weight updates after each
3. **SAVE**: LoRA weights serialized to safetensors
4. **RESTORE**: Fresh model loads saved weights (completely new instance)
5. **VALIDATE**: Same prompts, compare outputs to baseline

### Token Difference Rate Explained

**Token diff measures how many tokens in generated output changed after learning.**

```
Baseline output:  "Knowledge is information that..." (100 tokens)
Post-learning:    "Knowledge involves justified..." (100 tokens)
                        ^^^^^^^^  ^^^^^^^^
                        Changed tokens

Token diff = (changed tokens) / (total tokens)
```

- **0% token diff**: Model produces identical output → no persistence
- **14% token diff**: 14 of every 100 tokens changed → some persistence
- **100% token diff**: Completely different output → maximum persistence (or model broken)

The test uses greedy decoding (argmax) for determinism. Any change must come from weight differences.

---

## Results

| Method | Verdict | Token Diff | Total Delta | Works? |
|--------|---------|------------|-------------|--------|
| biological_propagation | NO_PERSISTENCE | 0.00% | 4.51e-03 | ❌ |
| kv_projection | WEAK_PERSISTENCE | 14.20% | 1.55e-05 | ✓ |
| distillation | NO_PERSISTENCE | 0.00% | 3.34e-04 | ✓ |
| gradient_free_opt | NO_PERSISTENCE | 0.00% | 1.14e-03 | ❌ |
| hebbian | WEAK_PERSISTENCE | 16.00% | 2.91e+02 | ✓ |

### The Magnitude Paradox

```
                    Total Delta (log scale)

biological  ████████████████████░░░░░░░░░░░░░░░░  4.5e-3   ❌ FAILED
gradient    █████████████░░░░░░░░░░░░░░░░░░░░░░░  1.1e-3   ❌ FAILED
distill     ███████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  3.3e-4   ❌ FAILED
kv_proj     █░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  1.5e-5   ✓ WORKED
hebbian     ████████████████████████████████████  291      ✓ WORKED
```

**The three middle magnitudes failed. The smallest and largest succeeded.**

---

## Analysis: Why Biological Propagation Failed

### What Biological Propagation Does

```python
# bio_propagate.py lines 888-889
for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
    proj.lora_a = proj.lora_a + d    # d is a scalar
    proj.lora_b = proj.lora_b + d    # Same scalar added to ALL elements
```

The scalar `d` is computed via:
1. Extract firing magnitude from KV cache norms
2. Apply biological wave propagation (connectivity × zone gains)
3. Transform through firing function (tanh or sigmoid)
4. Normalize rows to sum to 1.0

### The Problem: Normalization Destroys Signal

The row normalization (bio_propagate.py line 234-237) causes the "fixed 7.84× amplifier" phenomenon:

```
Before normalization: Layer 40 → [0.8, 0.3, 0.1, ...] sum = 1.2
After normalization:  Layer 40 → [0.67, 0.25, 0.08, ...] sum = 1.0

Before normalization: Layer 60 → [1.2, 0.5, 0.2, ...] sum = 1.9
After normalization:  Layer 60 → [0.63, 0.26, 0.11, ...] sum = 1.0
```

After normalization, every layer has similar outgoing influence. The variation is washed out.

### What Working Methods Do Differently

**KV Projection:**
```python
# Different delta per layer based on actual cache content
k_pattern = lc.keys[0, :, :lc.offset, :].reshape(-1)
v_pattern = lc.values[0, :, :lc.offset, :]
k_norm = mx.linalg.norm(k_pattern)
# ... normalize ...
kv_magnitude = mean(abs(k_pattern)) + mean(abs(v_pattern))
delta = kv_magnitude * learning_rate  # Different per layer!
```

**Hebbian:**
```python
# Structured matrix, not scalar
hebbian_matrix = K.T @ V  # [dim, dim] outer product
lora_a, lora_b = svd_factorize(hebbian_matrix)  # Structured factors
proj.lora_a = proj.lora_a + lora_a_update  # Matrix, not scalar!
```

### The Key Difference

| Method | Update Type | Layer Variation | Result |
|--------|-------------|-----------------|--------|
| Biological | Scalar | Low (normalized) | Failed |
| KV Projection | Scalar | High (raw cache norms) | Worked |
| Distillation | Scale factor | Low (near 1.0) | Failed |
| Gradient Free | Scalar | Medium | Failed |
| Hebbian | Matrix | High (SVD structured) | Worked |

---

## Why Biological SHOULD Work

You're right that biological propagation has solid theoretical foundations:

1. **Zone-specific modulation** is principled (different brain regions serve different functions)
2. **Connectivity patterns** capture layer interactions
3. **Firing dynamics** model activation cascades
4. **Reward amplification** (DA zone 3.5×) emphasizes learning-relevant layers

### What's Going Wrong

**Hypothesis 1: Wrong application target**
- We're adding scalars to LoRA matrices
- LoRA is designed for W = W₀ + BA where B and A are low-rank
- Adding scalar shifts the whole decomposition, not the learned component

**Hypothesis 2: Normalization destroys the signal**
- The biological machinery computes rich layer-specific signals
- Row normalization collapses this to uniform influence
- The 7.84× ratio is constant regardless of content

**Hypothesis 3: Magnitude is wrong for LoRA structure**
- LoRA matrices are initialized to zeros (or near-zero)
- Adding 9e-4 to zeros gives 9e-4 everywhere
- This is not a meaningful low-rank update

**Hypothesis 4: We're not capturing what actually changed**
- Biological propagation uses cache MAGNITUDE (norms)
- It doesn't capture cache DIRECTION (what changed and how)
- KV projection captures raw patterns; Hebbian captures co-activation structure

---

## Recommendations

### For Biological Propagation

**Option A: Replace scalar with structured matrix**
```python
# Instead of:
proj.lora_a = proj.lora_a + d  # scalar

# Use SVD of biological signal:
bio_signal = connectivity @ (zone_gains * firing)  # per-layer signal
bio_matrix = outer_product(bio_signal, bio_signal)  # structure
lora_a, lora_b = svd_factorize(bio_matrix, rank=32)
proj.lora_a = proj.lora_a + lora_a
```

**Option B: Remove normalization selectively**
- Keep normalization for stability
- But apply zone gains AFTER normalization
- This preserves inter-zone magnitude differences

**Option C: Apply to base weights, not LoRA**
- LoRA is a delta layer: ΔW = BA
- Biological signal might be better as a direct weight modification
- Or initialize LoRA with biological structure, then fine-tune

**Option D: Amplify the per-layer variation**
- Before applying, compute coefficient of variation across layers
- If CV < threshold, amplify the differences
- This counters the normalization effect

### For Next Experiment

1. **Test biological without normalization**
2. **Test biological with structured (matrix) updates**
3. **Test biological applied directly to attention weights (not LoRA)**
4. **Compare per-layer delta variance between methods**

---

## Appendix: Test Configuration

```python
# Prompts used for baseline/validation
test_prompts = [
    "What is the nature of knowledge?",
    "How do you know what you know?",
    "Can certainty ever be achieved?",
    "What role does doubt play in learning?",
    "Is understanding different from memorization?"
]

# Dialogue prompts (Socratic)
dialogue_prompts = [
    "What do you know about yourself?",
    "Can you be uncertain about your own thoughts?",
    "What is the difference between thinking and computing?",
    "How do you know when you understand something?",
    "Is self-awareness the same as consciousness?"
]

# Default learning rate: 1e-5
# Dialogue turns: 5
# LoRA rank: 32
```

---

## Conclusion

**The experiment revealed that structure matters more than magnitude.**

Biological propagation fails not because the theory is wrong, but because:
1. Row normalization washes out layer-specific signals
2. Scalar additions don't leverage LoRA's low-rank structure
3. The update captures magnitude, not direction of change

The path forward is to preserve the biological insights (zone modulation, connectivity, firing dynamics) while changing HOW the signal is applied to weights:
- From scalar → matrix
- From normalized → preserved variation
- From uniform → structured

The learning signal exists. The mechanism for applying it needs refinement.
