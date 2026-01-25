# Parameter Dissection: Biological Wave Propagation

A first-principles analysis of every parameter in the `bio_propagate.py` system.

---

## Executive Summary

The biological propagation system computes weight deltas using the formula:

```
delta[j] = sum_i(C[i,j] * f(fire[i])) * g[j] * lr
```

Where:
- `C[i,j]` = connectivity matrix (alpha*VV + beta*KK + gamma*KV) * distance_decay
- `f(x)` = firing transform with threshold/saturation
- `g[j]` = zone-specific gain for layer j

**Critical Finding**: Due to row normalization, the system currently acts as a **fixed 8x amplifier** regardless of connectivity weights. The ratio V6/V1 varies only 1.7% across diverse prompts.

---

## Parameter Analysis

### 1. Connectivity Weights: alpha, beta, gamma

#### Theoretical Justification
| Parameter | Symbol | Default | Biological Analogy |
|-----------|--------|---------|-------------------|
| alpha | VV | 0.3 | Value-value similarity: functional similarity between layers |
| beta | KK | 0.3 | Key-key similarity: query pattern similarity |
| gamma | KV | 0.4 | Cross-correlation: information flow direction |

These model the idea that neural connectivity depends on:
- **Functional similarity** (VV): Layers that produce similar outputs should influence each other
- **Input pattern similarity** (KK): Layers that attend to similar things are related
- **Information routing** (KV): How queries in one layer relate to answers in another

#### Actual Mathematical Effect

```python
C = alpha * VV + beta * KK + gamma * KV  # Before normalization
C = C / row_sum(C)                        # After normalization (the killer)
```

**The Problem**: Row normalization destroys any effect these weights have on the *magnitude* of propagation. They only affect the *direction* (which layers influence which).

With normalization:
- alpha=0.5, beta=0.3, gamma=0.2 produces the **same total delta** as
- alpha=0.2, beta=0.2, gamma=0.6

Only the *distribution* among layers changes, not the total.

#### Isolation Experiment

```python
# Ablation: Compare different weight combinations with normalization OFF
configs = [
    ("vv_dominant", 0.8, 0.1, 0.1),  # Pure value similarity
    ("kk_dominant", 0.1, 0.8, 0.1),  # Pure key similarity
    ("kv_dominant", 0.1, 0.1, 0.8),  # Pure cross-correlation
    ("balanced", 0.33, 0.33, 0.34),  # Equal weights
]

# For each config:
# 1. Compute connectivity matrix with normalize="none"
# 2. Measure: which layers receive highest deltas?
# 3. Compare top-10 layers across configs
# 4. Compute correlation between configs
```

**Predicted Behavior**:
- With normalization=full: All configs produce identical total delta
- With normalization=none: KV-dominant should produce asymmetric flow; VV/KK produce symmetric flow

**Value Ranges**:
| Range | Behavior |
|-------|----------|
| Sum < 1 | No mathematical issue, but wastes potential signal |
| Sum = 1 | Standard (but arbitrary convention) |
| Sum > 1 | Amplification before normalization (irrelevant if normalized) |
| Any negative | Inhibitory connectivity (invert flow direction) |

---

### 2. Distance Decay: tau

#### Theoretical Justification
Models the biological principle that **nearby neurons connect more strongly** than distant ones. In cortex, lateral connections decay exponentially with distance.

```
decay[i,j] = exp(-|i - j| / tau)
```

#### Actual Mathematical Effect

tau controls the "radius of influence":
- **tau = 10**: Only ~10 neighboring layers significantly influence each other
- **tau = 20** (default): ~20 layer radius
- **tau = 80**: All layers equally connected (no locality)

At layer distance `d`, the decay factor is `exp(-d/tau)`:
| Distance | tau=10 | tau=20 | tau=40 | tau=80 |
|----------|--------|--------|--------|--------|
| 10 layers | 0.37 | 0.61 | 0.78 | 0.88 |
| 20 layers | 0.14 | 0.37 | 0.61 | 0.78 |
| 40 layers | 0.02 | 0.14 | 0.37 | 0.61 |

**Key Insight**: For an 80-layer model, tau=20 means layers 60+ are almost disconnected from layers 0-20.

#### Isolation Experiment

```python
# Ablation: tau sweep
taus = [5, 10, 20, 40, 80, 160]

for tau in taus:
    # 1. Inject signal ONLY in layer 0 (fire[0] = 1.0, others = 0)
    # 2. Propagate with this tau
    # 3. Measure delta at layers 10, 20, 40, 60, 80
    # 4. Plot decay curve
```

**Predicted Behavior**:
- tau=5: Signal stays in first 10 layers
- tau=80: Signal spreads uniformly

**Value Ranges**:
| Range | Behavior |
|-------|----------|
| tau < 5 | Extremely local; zones become isolated |
| tau ~ 20 | Moderate locality; some cross-zone influence |
| tau > 80 | Essentially global connectivity |
| tau -> inf | Distance has no effect |

---

### 3. Firing Transform: threshold, sharpness, max_fire

#### Theoretical Justification

Models action potential dynamics:
- **threshold**: Resting potential must be exceeded to fire
- **sharpness**: How sudden the transition from rest to active
- **max_fire**: Refractory period limits maximum firing rate

```python
f(x) = max_fire * sigmoid(sharpness * (x - threshold))
```

#### Actual Mathematical Effect

The sigmoid creates a **soft threshold**:

| raw activation | threshold=0.01, sharpness=10 | Effect |
|----------------|------------------------------|--------|
| 0.005 | 0.38 | Sub-threshold but not zero |
| 0.01 | 0.50 | At threshold |
| 0.02 | 0.62 | Just above threshold |
| 0.10 | 0.71 | Strong activation |
| 0.50 | 0.99 | Near saturation |

**Critical Observation**: The default sharpness=10 is actually quite gentle. A "true" threshold would need sharpness > 50.

#### Isolation Experiment

```python
# Ablation 1: Threshold effect
thresholds = [0.0, 0.005, 0.01, 0.02, 0.05, 0.1]

for thresh in thresholds:
    # 1. Apply transform to raw firing
    # 2. Count: how many layers have fire > 0.1?
    # 3. Measure sparsity

# Ablation 2: Sharpness effect (fix threshold=0.01)
sharpnesses = [1, 5, 10, 20, 50, 100]

for sharp in sharpnesses:
    # 1. Plot firing_transform curve
    # 2. Measure: spread of output values (variance)
    # 3. At sharpness=100, is it essentially a hard threshold?

# Ablation 3: Max_fire effect
max_fires = [0.5, 1.0, 2.0, 5.0]

# This is just a scalar multiplier - no interaction with other params
```

**Predicted Behavior**:
- threshold >> typical_activation: Everything becomes sparse (most layers silent)
- sharpness -> infinity: Becomes hard threshold (binary on/off)
- max_fire: Pure scalar, same as multiplying learning rate

**Redundancy Analysis**:
> **max_fire is redundant with learning rate**
>
> `delta = C @ fire * lr` where `fire = max_fire * sigmoid(...)`
>
> This equals `delta = C @ sigmoid(...) * (max_fire * lr)`
>
> So `max_fire * lr` is a single effective parameter.

**Value Ranges**:
| Parameter | Safe Range | Extreme Behavior |
|-----------|-----------|------------------|
| threshold | 0.0 - 0.1 | High = sparse activation |
| sharpness | 5 - 50 | High = binary on/off; Low = linear |
| max_fire | 0.5 - 2.0 | Just scales output (redundant with lr) |

---

### 4. Zone Gains: zone_gains dict

#### Theoretical Justification

Models neurotransmitter-specific modulation:

| Zone | Layers | Neurotransmitter | Role | Default Gain |
|------|--------|------------------|------|--------------|
| GLU | 0-10 | Glutamate | Encoding | 1.0 |
| GABA | 10-20 | GABA | Inhibition | 0.8 |
| ACh | 20-50 | Acetylcholine | Attention | 1.2 |
| NE | 50-70 | Norepinephrine | Arousal | 1.1 |
| DA | 70-80 | Dopamine | Reward/Identity | 1.5 |

#### Actual Mathematical Effect

```python
delta_final[j] = delta_base[j] * zone_gain[zone_of(j)]
```

This is a **pure multiplicative scaling**. If DA gain = 3.5, then layers 70-80 receive 3.5x the delta they would otherwise receive.

**Empirical Finding**: In 70B models, the DA zone naturally concentrates ~36% of signal despite being only 12.5% of layers. This justifies the higher DA gain.

#### Isolation Experiment

```python
# Ablation: Zone gain sweep
experiments = [
    {"all_ones": {"GLU": 1, "GABA": 1, "ACh": 1, "NE": 1, "DA": 1}},  # baseline
    {"da_only": {"GLU": 1, "GABA": 1, "ACh": 1, "NE": 1, "DA": 5}},   # DA boost
    {"ach_only": {"GLU": 1, "GABA": 1, "ACh": 3, "NE": 1, "DA": 1}},  # ACh boost
    {"gaba_inhibit": {"GLU": 1, "GABA": -0.5, "ACh": 1, "NE": 1, "DA": 1}},  # Inhibition
]

for name, gains in experiments:
    # 1. Propagate with these gains
    # 2. Measure: what fraction of total delta is in each zone?
    # 3. Verify linear relationship (2x gain -> 2x zone contribution)
```

**Predicted Behavior**:
- Zone gains have a **perfectly linear** effect on zone contribution
- Negative gains invert the delta direction (inhibitory)
- The ratio DA/GLU scales exactly with DA_gain/GLU_gain (assuming equal base connectivity)

**Value Ranges**:
| Range | Behavior |
|-------|----------|
| gain = 0 | Zone produces zero delta (silenced) |
| 0 < gain < 1 | Zone is dampened |
| gain = 1 | No modulation |
| gain > 1 | Zone is amplified |
| gain < 0 | Zone is inverted (inhibitory) |

---

### 5. Adaptive Gains: adaptive_gains, adaptive_strength

#### Theoretical Justification

Static gains don't respond to content. Adaptive gains make the system **content-responsive**:
- Zones with high variance (actively processing) get boosted
- Zones with low variance (steady state) get dampened

This models **arousal modulation**: Active processing should trigger stronger learning.

#### Actual Mathematical Effect

```python
# For each zone:
cv_ratio = zone_coefficient_of_variation / mean_cv

# Adaptive multiplier:
multiplier = 1.0 + adaptive_strength * (cv_ratio - 1.0)

# Final gain:
final_gain = base_gain * multiplier
```

| Zone State | cv_ratio | strength=1 multiplier | strength=2 multiplier |
|------------|----------|----------------------|----------------------|
| Average variance | 1.0 | 1.0 | 1.0 |
| High variance (2x) | 2.0 | 2.0 | 3.0 |
| Low variance (0.5x) | 0.5 | 0.5 | 0.0 |

**Empirical Finding**: The DA zone (layers 70-80) has **lower** variance than average. With adaptive gains, DA gets **dampened**, not boosted. This contradicts the goal of emphasizing identity learning.

#### Isolation Experiment

```python
# Ablation: Adaptive strength sweep
strengths = [0.0, 0.5, 1.0, 1.5, 2.0]

# Use diverse prompts to maximize content variance
prompts = [
    "What is 2+2?",                    # Simple factual
    "Explain quantum entanglement",    # Complex scientific
    "Write a poem about loss",         # Emotional creative
]

for strength in strengths:
    for prompt in prompts:
        # 1. Compute V6/V1 ratio
        # 2. Record DA multiplier
        # 3. Record ACh multiplier

# Metrics:
# - CV of V6/V1 ratio across prompts (should increase with strength)
# - DA zone contribution (watch for unintended dampening)
```

**Predicted Behavior**:
- strength=0: No adaptation, fixed amplifier behavior
- strength=1: Moderate content-responsiveness (CV increases ~2x)
- strength=2: Strong adaptation but may over-dampen stable zones (DA)

**Value Ranges**:
| Range | Behavior |
|-------|----------|
| strength = 0 | No adaptation (static gains) |
| strength = 1 | Linear scaling with variance |
| strength = 2 | Quadratic-like sensitivity |
| strength > 2 | High instability, dramatic swings |

---

### 6. Normalization Mode: normalize_connectivity

#### Theoretical Justification

Three modes control how the connectivity matrix is normalized:
- **"full"**: Row-normalize entire matrix (stable but fixed amplification)
- **"none"**: No normalization (connectivity magnitude affects learning)
- **"zone"**: Normalize within zones only (hybrid)

#### Actual Mathematical Effect

| Mode | Effect | V6/V1 Ratio | Content-Responsive? |
|------|--------|-------------|---------------------|
| "full" | Each row sums to 1.0 | Fixed ~8x | No (CV ~1.7%) |
| "none" | Raw similarity values | Variable | Slightly (CV ~2%) |
| "zone" | Rows sum to 1.0 within zones | Explodes (~100x) | No |

**Key Finding**: The connectivity structure between layers is **baked into the model during pre-training**. Normalization mode has minimal effect because the underlying similarity structure doesn't change much between prompts.

#### Isolation Experiment

```python
# Already performed (see EXPERIMENT_FINDINGS.md)
# Result: CV varies from 1.1% to 1.9% across modes
# None of them are truly content-responsive
```

---

### 7. Learning Rate: lr

#### Theoretical Justification
Standard learning rate - scales all deltas uniformly.

#### Actual Mathematical Effect
```python
delta = C @ fire * lr
```

Pure scalar multiplier. Affects:
- Magnitude of all weight updates
- Speed of learning
- Risk of instability

**Redundancy**: Combined with max_fire, forms a single effective scale parameter.

#### Value Ranges
| Range | Behavior |
|-------|----------|
| lr < 1e-7 | Too slow to learn |
| lr ~ 1e-6 | Conservative |
| lr ~ 1e-5 | Standard |
| lr ~ 5e-5 | Aggressive |
| lr > 1e-4 | Risk of instability |

---

## Redundancy Analysis

### Identified Redundancies

1. **max_fire and lr**
   - Both are pure scalar multipliers
   - Effective parameter: `scale = max_fire * lr`
   - **Recommendation**: Fix max_fire=1.0, vary only lr

2. **alpha, beta, gamma (with normalization)**
   - With normalize="full", these only affect *direction*, not magnitude
   - Total propagation is identical regardless of weights
   - **Recommendation**: Either remove normalization or fix weights

3. **zone_gains and lr**
   - Zone gains are per-zone scalars
   - Could be absorbed into a single per-zone lr
   - But zone gains are conceptually useful for interpretability
   - **Recommendation**: Keep separate for clarity

### Parameters with Independent Effects

| Parameter | Unique Effect |
|-----------|---------------|
| tau | Spatial locality of propagation |
| threshold | Sparsity of activation |
| sharpness | Softness of threshold |
| adaptive_strength | Content-responsiveness |
| normalize_connectivity | Total magnitude control |

---

## Proposed Ablation Experiments

### Experiment 1: Connectivity Weight Independence (Normalization OFF)

**Goal**: Determine if alpha/beta/gamma have any effect when normalization is disabled.

```python
def experiment_connectivity_independence():
    configs = [
        (0.8, 0.1, 0.1),  # VV dominant
        (0.1, 0.8, 0.1),  # KK dominant
        (0.1, 0.1, 0.8),  # KV dominant
        (0.33, 0.33, 0.34),  # Balanced
    ]

    for alpha, beta, gamma in configs:
        params = BioParams(
            alpha=alpha, beta=beta, gamma=gamma,
            normalize_connectivity="none",
            lr=1e-5
        )
        # Run on 5 prompts, measure:
        # 1. Total delta
        # 2. Top 10 layers
        # 3. DA/GLU ratio
```

**Hypothesis**: With normalization OFF, different weights should produce different total deltas and different layer distributions.

---

### Experiment 2: Distance Decay Isolation

**Goal**: Characterize exactly how tau affects signal spread.

```python
def experiment_distance_decay():
    taus = [5, 10, 20, 40, 80]

    for tau in taus:
        # 1. Create artificial fire vector: only layer 0 fires
        fire = zeros(80)
        fire[0] = 1.0

        # 2. Compute connectivity with this tau
        # 3. Propagate: delta = C @ fire
        # 4. Plot delta[layer] vs layer distance from 0
        # 5. Fit exponential decay curve
```

**Hypothesis**: The decay curve should follow `exp(-d/tau)` exactly.

---

### Experiment 3: Threshold Sparsity Curve

**Goal**: Map threshold value to activation sparsity.

```python
def experiment_threshold_sparsity():
    thresholds = np.linspace(0, 0.1, 20)

    # Get raw firing from 5 diverse prompts
    for thresh in thresholds:
        # 1. Apply firing_transform with this threshold
        # 2. Count: fraction of layers with fire > 0.01
        # 3. Measure: variance of non-zero fires
```

**Hypothesis**: Sparsity should follow a sigmoid curve as threshold increases.

---

### Experiment 4: Sharpness-to-Threshold Equivalence

**Goal**: Determine if high sharpness + low threshold equals low sharpness + high threshold.

```python
def experiment_sharpness_threshold():
    # These should NOT be equivalent
    config_a = BioParams(threshold=0.01, sharpness=10)   # Soft threshold at 0.01
    config_b = BioParams(threshold=0.02, sharpness=5)    # Softer threshold at 0.02
    config_c = BioParams(threshold=0.005, sharpness=20)  # Sharper threshold at 0.005

    # Compare firing output distributions
```

**Hypothesis**: The center point of the sigmoid (threshold) and its steepness (sharpness) have independent effects.

---

### Experiment 5: Zone Gain Linearity Verification

**Goal**: Confirm zone gains have perfectly linear effect.

```python
def experiment_zone_linearity():
    da_gains = [1.0, 2.0, 3.0, 4.0, 5.0]

    for da_gain in da_gains:
        gains = {"GLU": 1, "GABA": 1, "ACh": 1, "NE": 1, "DA": da_gain}
        # 1. Propagate
        # 2. Measure DA zone contribution (as fraction of total)
        # 3. Plot DA_contribution vs da_gain
```

**Hypothesis**: Relationship should be perfectly linear (or slightly sub-linear if normalization active).

---

### Experiment 6: Adaptive Gain Inversion Check

**Goal**: Verify that adaptive gains dampen low-variance zones (including DA).

```python
def experiment_adaptive_inversion():
    prompts = [
        "What is 2+2?",
        "Explain consciousness",
        "Write a sonnet",
    ]

    for prompt in prompts:
        # 1. Compute raw firing variance per zone
        # 2. Compute adaptive multipliers at strength=2
        # 3. Record: which zones get boosted, which dampened?
        # 4. Specifically track DA zone
```

**Hypothesis**: DA zone will be dampened (multiplier < 1) because it has lower variance than middle layers.

---

### Experiment 7: Parameter Sensitivity Matrix

**Goal**: Create a full sensitivity matrix showing how each parameter affects key outputs.

```python
def experiment_sensitivity_matrix():
    parameters = {
        'alpha': [0.1, 0.3, 0.5],
        'tau': [10, 20, 40],
        'threshold': [0.0, 0.01, 0.05],
        'sharpness': [5, 10, 20],
        'DA_gain': [1.0, 2.0, 3.5],
        'adaptive_strength': [0, 1, 2],
    }

    # For each parameter:
    # - Vary it while holding others at default
    # - Measure: total_delta, DA/GLU ratio, top_layer, CV across prompts

    # Output: 6x4 matrix of (parameter x output) sensitivities
```

---

## Summary: What Each Parameter Actually Does

| Parameter | Theoretical Purpose | Actual Effect | Independent? |
|-----------|---------------------|---------------|--------------|
| alpha | V-V connectivity | Direction only (if normalized) | No* |
| beta | K-K connectivity | Direction only (if normalized) | No* |
| gamma | K-V cross | Direction only (if normalized) | No* |
| tau | Distance decay | Locality radius | Yes |
| threshold | Min activation | Sparsity control | Yes |
| sharpness | Sigmoid steepness | Softness of threshold | Yes |
| max_fire | Max firing rate | Scale (redundant with lr) | No |
| zone_gains | Per-zone scaling | Linear zone modulation | Yes |
| adaptive_gains | Content-responsive | Variance-based modulation | Yes |
| adaptive_strength | Adaptation intensity | Sensitivity to variance | Yes |
| lr | Learning rate | Global scale | Partial** |
| normalize_connectivity | Magnitude control | Fixed vs variable amplifier | Yes |

\* alpha/beta/gamma are independent of each other but all become irrelevant under full normalization
\*\* lr is partially redundant with max_fire and zone_gains

---

## Recommendations

### For Understanding the System

1. **Disable normalization first** - Run all experiments with `normalize_connectivity="none"` to see true parameter effects
2. **Fix max_fire=1.0** - Eliminate redundancy with lr
3. **Use tau as primary locality control** - It's the only truly independent spatial parameter

### For Practical Use

1. **If you want content-responsiveness**: Use adaptive_gains=True with strength=1.0, but manually boost DA gain to compensate for dampening
2. **If you want predictability**: Use normalize_connectivity="full" with fixed zone_gains
3. **If you want sparse learning**: Increase threshold to 0.05+ with sharpness=20+

### For Future Development

1. Consider **asymmetric connectivity** - Current system treats forward/backward connections identically
2. Consider **temporal dynamics** - Current delta_firing only uses previous step; biological systems have longer memory
3. Consider **cross-zone connectivity modulation** - Currently zones only affect destination gain, not source-destination pair gain
