# Action Plan: Persisting Socratic Learning

## The Core Problem

**What works:** Learning happens during sessions. The model's behavior visibly changes as dialogue progresses. The KV cache accumulates context that shapes responses.

**What's missing:** When the session ends, the KV cache is discarded. The learning is lost.

**The goal:** Extract the "learning signal" from the KV cache and apply it to model weights (via LoRA) so that learning persists across sessions.

---

## The Insight

The KV cache is a **record of what the model attended to and computed** during the session. It contains:
- Keys: What the model was looking for at each layer
- Values: What it found and passed forward

When Socratic dialogue produces learning, that learning is *encoded* in the KV cache patterns. The question is: **How do we extract weight updates from KV patterns?**

---

## Priority 1: Fix the LoRA Update Mechanism

### Current Problem

The current code does this:
```python
proj.lora_a = proj.lora_a + d  # d is a scalar
proj.lora_b = proj.lora_b + d
```

This adds the **same number** to every element of the LoRA matrices. It's not targeted learning - it's a uniform bias shift.

### What We Need

The update should reflect **what changed** in the KV cache during learning. Options:

**Option A: Gradient-like updates from KV deltas**
```python
# Compute how KV changed during dialogue
kv_before = snapshot_at_turn_1
kv_after = snapshot_at_turn_N
kv_delta = kv_after - kv_before

# Use delta to shape weight update
# Layers with large KV change → larger weight change
for layer_idx, layer in enumerate(model.layers):
    layer_delta = compute_layer_contribution(kv_delta, layer_idx)
    # Apply structured update, not scalar
    proj.lora_a = proj.lora_a + outer_product_update(layer_delta)
```

**Option B: Hebbian-style "what fired together" updates**
```python
# Keys that co-activated with high-quality responses
# should strengthen their connections
for layer in model.layers:
    k = cache[layer].keys   # What we looked for
    v = cache[layer].values # What we found

    # Hebbian: strengthen connections that were active together
    hebbian_delta = k.T @ v * learning_rate
    proj.lora_b = proj.lora_b + project_to_lora_space(hebbian_delta)
```

**Option C: Distillation from KV to weights**
```python
# The KV cache "knows" something the base weights don't
# Train weights to reproduce KV behavior without the cache

# Forward pass WITH cache (good behavior)
output_with_cache = model(input, cache=learned_cache)

# Forward pass WITHOUT cache (baseline)
output_without_cache = model(input, cache=fresh_cache)

# Update weights to minimize difference
loss = mse(output_with_cache, output_without_cache)
loss.backward()  # This gives real gradients for LoRA
```

### Recommendation

**Start with Option C (Distillation)**. It's the most principled:
1. The cached session represents "good" behavior
2. We want the base model to learn that behavior
3. Standard gradient descent can optimize for this

---

## Priority 2: Validate That Weight Updates Persist

### Experiment: Before/After/Restore Test

```
1. Fresh model → Run prompt A → Record response R1
2. Run Socratic session (5 turns)
3. Apply weight update from session
4. Save weights
5. Fresh model → Load saved weights → Run prompt A → Record response R2
6. Compare R1 vs R2

If R1 ≠ R2 → Learning persisted
If R1 = R2 → Weight update had no effect
```

### Metrics to Track

| Metric | What it measures |
|--------|------------------|
| Response similarity (R1 vs R2) | Did anything change? |
| Perplexity on Socratic prompts | Does model "expect" the dialogue style? |
| Question-asking rate | Does model ask more questions? |
| Hedging language | Does model show more epistemic humility? |

---

## Priority 3: Understand What the KV Cache Actually Encodes

Before we can extract learning from KV, we need to understand what's in there.

### Experiment: KV Cache Archaeology

```python
# After a learning session, analyze the cache

for layer_idx in range(80):
    keys = cache[layer_idx].keys
    values = cache[layer_idx].values

    # What's the "signature" of this layer's learning?
    key_norm = norm(keys)
    value_norm = norm(values)
    kv_correlation = correlation(keys, values)

    # How did it change from start to end of session?
    early_tokens = slice(0, 100)
    late_tokens = slice(-100, None)

    drift = cosine_distance(values[early_tokens], values[late_tokens])
```

**Questions to answer:**
- Which layers show the most drift during learning?
- Is the drift random or structured?
- Do certain layers "lead" (change first) while others "follow"?

---

## Priority 4: Zone Mapping Validation (Lower Priority)

The zone mapping (Glutamate, GABA, Acetylcholine, etc.) is assumed but unvalidated. However, this is **less urgent** than fixing persistence.

**Why it can wait:** Even if the zones are wrong, if we can persist learning, we can iterate on the mapping. Without persistence, nothing matters.

**When to revisit:** After we have a working persistence mechanism, run ablation studies:
- Shuffled zones vs default zones
- Continuous depth weighting vs discrete zones
- Data-driven clustering

---

## Priority 5: Negative Controls and Validation

Once persistence works, add controls:

| Control | Purpose |
|---------|---------|
| Random weight updates | Baseline for "does structure matter?" |
| Inverted zone gains | Does biological mapping help or hurt? |
| V1 at matched magnitude | Is biological structure better than simple scaling? |
| Fresh model on same prompts | Is change due to learning or prompt? |

---

## Immediate Next Steps

### Step 1: Implement Distillation-Based Weight Update
Create a function that:
1. Takes a "learned" KV cache from a session
2. Runs the same prompts with fresh cache
3. Computes gradient to make fresh model match cached model
4. Applies gradient to LoRA weights

### Step 2: Create Persistence Test
Script that:
1. Measures baseline behavior
2. Runs learning session
3. Saves weights
4. Loads weights into fresh model
5. Measures post-learning behavior
6. Reports delta

### Step 3: KV Cache Analysis Tool
Script that:
1. Loads saved KV cache
2. Visualizes layer-by-layer statistics
3. Identifies which layers changed most during learning
4. Suggests which layers to prioritize for weight updates

---

## The Big Picture

```
┌─────────────────────────────────────────────────────────────────┐
│                    SOCRATIC LEARNING LOOP                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│   SESSION START                                                  │
│        │                                                         │
│        ▼                                                         │
│   ┌─────────┐    Socratic     ┌─────────┐                       │
│   │  Fresh  │───dialogue───▶  │ Learned │  ← Learning happens   │
│   │  Cache  │    (N turns)    │  Cache  │    HERE (observed)    │
│   └─────────┘                 └────┬────┘                       │
│                                    │                             │
│                                    ▼                             │
│                          ┌─────────────────┐                    │
│                          │ Extract Signal  │  ← WE ARE HERE     │
│                          │ from KV Delta   │    (need to build) │
│                          └────────┬────────┘                    │
│                                   │                              │
│                                   ▼                              │
│                          ┌─────────────────┐                    │
│                          │  Update LoRA    │  ← Current method  │
│                          │    Weights      │    is broken       │
│                          └────────┬────────┘                    │
│                                   │                              │
│                                   ▼                              │
│                          ┌─────────────────┐                    │
│                          │  Save Weights   │  ← Need to verify  │
│                          │  to Disk        │    this works      │
│                          └────────┬────────┘                    │
│                                   │                              │
│   SESSION END ────────────────────┘                              │
│                                                                  │
│   NEXT SESSION                                                   │
│        │                                                         │
│        ▼                                                         │
│   ┌─────────────────┐                                           │
│   │  Load Weights   │  ← Model starts with prior learning       │
│   │  + Fresh Cache  │                                           │
│   └─────────────────┘                                           │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

The gap is in the middle: **Extract Signal → Update Weights**. That's where we need to focus.

---

## Summary

| Priority | Task | Status |
|----------|------|--------|
| 1 | Fix LoRA update mechanism (distillation) | **TODO** |
| 2 | Build persistence validation test | **TODO** |
| 3 | KV cache analysis tools | **TODO** |
| 4 | Zone mapping validation | Defer |
| 5 | Negative controls | Defer |

The learning is real. The persistence is broken. Fix the bridge between KV cache and weights.
