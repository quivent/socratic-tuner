# Experiment Protocol: Validating Signal-Weighted Socratic Training

**Protocol Version:** 1.0
**Date:** 2026-01-24
**Principal Investigator:** [To be assigned]
**Status:** Pre-registration Draft

---

## Executive Summary

This protocol defines a rigorous experimental framework for testing whether neurotransmitter-analog signal weighting during Socratic fine-tuning produces superior learning outcomes compared to uniform weighting approaches. The core hypothesis is that selectively weighting training examples by dopamine signal (reward/improvement indicator) while gating by GABA signal (consolidation readiness) outperforms naive uniform weighting on identical training data.

The protocol addresses three levels of validation:
1. **Signal Validity**: Do the extracted signals predict meaningful learning events?
2. **Training Efficacy**: Does signal-weighted training outperform uniform training?
3. **Generalization**: Do improvements transfer to held-out tasks and domains?

---

## 1. Background and Hypotheses

### 1.1 System Architecture

The Socratic Tuner extracts signals from Llama model KV cache during generation using the V8 zone mapping:

| Zone | Layers | Signal | Biological Analog | Computation |
|------|--------|--------|-------------------|-------------|
| GLU | 0-9 | Encoding strength | Glutamate | sum(mean_abs_v[0:10]) |
| GABA | 10-19 | Consolidation gate | GABA | delta(mean_abs_v[10:20]) |
| NE | 20-34 | Amplification | Norepinephrine | max(mean_abs[20:35]) |
| ACh | 35-49 | Attention focus | Acetylcholine | 1 - avg_sparsity[35:50] |
| 5-HT | 50-64 | Stability | Serotonin | 1 / (1 + variance) |
| DA | 65-79 | Reward/improvement | Dopamine | delta(mean_abs_v[65:80]) |

### 1.2 Primary Hypothesis (H1)

Signal-weighted Socratic training produces adapters with:
- Lower perplexity on held-out evaluation sets
- Higher accuracy on downstream reasoning tasks
- Better generalization to novel domains

compared to uniform-weighted training on identical data.

### 1.3 Secondary Hypotheses

**H2 (Signal Predictivity):** Dopamine zone activation (positive delta in layers 65-79) predicts turns that human annotators label as "breakthrough" moments.

**H3 (GABA Gating):** Excluding turns with high GABA signal (|delta| > threshold) improves training efficiency without sacrificing quality.

**H4 (Zone Contribution):** Late layers (DA zone) contribute more predictive power than early layers (GLU zone) for identifying high-value training examples.

---

## 2. Baseline Establishment

### 2.1 Sample Size Determination

**Power Analysis Parameters:**
- Target effect size: Cohen's d = 0.5 (medium effect)
- Alpha (Type I error rate): 0.05
- Power (1 - Type II error rate): 0.80
- Design: Paired comparison (same data, different weighting)

**Required Sample Size:**
Using G*Power for paired t-test:
- Minimum: 34 conversations per condition
- Recommended: 50 conversations (accounts for 30% attrition/invalid sessions)

**Turn Count per Conversation:**
- Minimum: 15 turns (sufficient for signal trajectory measurement)
- Maximum: 50 turns (computational feasibility on 70B model)
- Target: 25-35 turns per conversation

**Total Turns:** 50 conversations x 30 turns = 1,500 turns minimum

### 2.2 Corpus Design

#### 2.2.1 Domain Distribution

The corpus must span multiple domains to test generalization. Allocate conversations:

| Domain | Conversations | Rationale |
|--------|---------------|-----------|
| Mathematical Reasoning | 12 | Tests formal logic, symbolic manipulation |
| Scientific Explanation | 10 | Tests causal reasoning, domain knowledge |
| Code Generation/Debug | 8 | Tests procedural thinking, debugging |
| Philosophical Inquiry | 8 | Tests abstract reasoning, nuance |
| Creative Problem-Solving | 6 | Tests lateral thinking |
| Meta-cognitive Discussion | 6 | Tests self-modeling capability |

Total: 50 conversations

#### 2.2.2 Difficulty Stratification

Within each domain:
- 40% introductory (model can handle without scaffolding)
- 40% intermediate (requires Socratic guidance)
- 20% advanced (near model capability limits)

#### 2.2.3 Prompt Generation Protocol

To ensure reproducibility and eliminate experimenter bias:

1. **Seed Prompts:** Use validated prompt sets from existing benchmarks (GSM8K, MATH, HumanEval, etc.) as conversation starters
2. **Socratic Continuation:** Human operators use structured rubric for follow-up questions
3. **Blinding:** Operators are blind to signal values during conversation
4. **Recording:** Full conversation transcripts with timestamps

### 2.3 Data Identity Guarantee

Critical: Both conditions must train on IDENTICAL data.

**Procedure:**
1. Collect all 50 conversations with full signal recording
2. Export to canonical JSONL format with structure:
```json
{
  "conversation_id": "uuid",
  "domain": "mathematical_reasoning",
  "turns": [
    {
      "turn_idx": 0,
      "user_prompt": "...",
      "model_response": "...",
      "signals": {
        "gaba_mean": 0.42,
        "dopamine_peak": 0.67,
        "ne_mean": 0.55,
        "ach_peak": 0.73,
        "glutamate_mean": 0.81,
        "serotonin_score": 0.58,
        "consolidation_weight": 0.71
      },
      "layer_distribution": [...],
      "delta": 0.12
    }
  ]
}
```
3. Hash the corpus file (SHA-256) and record in experiment log
4. Both training conditions load from this identical frozen file

---

## 3. Signal Validation Experiment

### 3.1 Objective

Before testing training efficacy, validate that the extracted signals carry meaningful information about learning quality.

### 3.2 Turn Labeling Protocol

#### 3.2.1 Human Annotation

**Annotator Requirements:**
- Minimum 3 annotators per turn (for inter-rater reliability)
- PhD-level expertise in relevant domain OR
- Demonstrable expertise through qualification test

**Labeling Categories:**

| Label | Definition | Signal Hypothesis |
|-------|------------|-------------------|
| **Breakthrough** | Turn represents genuine insight, novel connection, or capability demonstration | High DA delta (> 0.3) |
| **Plateau** | Turn is competent but routine, no new learning evident | Low DA delta (near 0) |
| **Regression** | Turn shows confusion, error, or capability degradation | Negative DA delta |
| **Consolidation** | Turn synthesizes previous insights, "crystallizes" understanding | Negative GABA delta, stable DA |

**Annotation Interface:**
- Show turn in context (previous 3 turns visible)
- Blind to signal values
- Force single-label selection
- Optional confidence rating (1-5)
- Free-text justification required for Breakthrough/Regression labels

#### 3.2.2 Automated Proxy Labels

For scaling beyond human annotation:

1. **Perplexity Delta:** Compute perplexity on held-out prompts before/after each turn
   - Decrease > 5%: Positive proxy
   - Increase > 5%: Negative proxy

2. **Downstream Task Score:** On subset of conversations (n=10), administer identical probe tasks after each turn
   - Score improvement: Positive proxy
   - Score degradation: Negative proxy

3. **Response Quality Metrics:**
   - Coherence score (via separate LLM judge)
   - Factual accuracy (on verifiable claims)
   - Reasoning chain validity (for math/logic domains)

### 3.3 Classifier Architecture

#### 3.3.1 Feature Space

**Per-Turn Features (Input Dimension: 5,126):**
- Zone signals: 6 aggregated values (GLU, GABA, NE, ACh, 5-HT, DA)
- Per-head signals: 5,120 values (80 layers x 64 heads)
- Temporal context: Previous turn signals (6 values)

**Reduced Feature Space (for interpretability):**
- Zone signals only: 6 values
- Zone signals + deltas: 12 values

#### 3.3.2 Model Specifications

Train three classifier architectures for robustness:

1. **Logistic Regression (Baseline)**
   - L2 regularization, C = {0.01, 0.1, 1.0, 10.0}
   - Feature scaling: StandardScaler

2. **Random Forest**
   - Trees: 100, 500
   - Max depth: 5, 10, None
   - Min samples leaf: 1, 5, 10

3. **Gradient Boosting (XGBoost)**
   - Learning rate: 0.01, 0.1
   - Max depth: 3, 5, 7
   - Subsample: 0.8

#### 3.3.3 Evaluation Protocol

**Cross-Validation:**
- 5-fold stratified CV
- Hold out 20% of conversations entirely for final test
- Stratify by domain and label distribution

**Metrics:**

| Metric | Success Criterion | Interpretation |
|--------|-------------------|----------------|
| AUC-ROC | > 0.70 | Signals discriminate above chance |
| AUC-ROC | > 0.80 | Strong discrimination |
| AUC-ROC | > 0.90 | Excellent discrimination |
| F1 (Breakthrough class) | > 0.50 | Practical utility for filtering |
| Inter-rater Agreement (Kappa) | > 0.60 | Reliable human labels |

**Minimum AUC for Proceeding:**
- If AUC-ROC < 0.65: Signal extraction methodology requires revision
- If 0.65 <= AUC-ROC < 0.75: Proceed with caution, note limitation
- If AUC-ROC >= 0.75: Signal validation successful

### 3.4 Feature Importance Analysis

**Objective:** Determine which signals/zones carry predictive power.

**Methods:**
1. **Permutation Importance:** Per-feature, per-zone
2. **SHAP Values:** For tree-based models
3. **Ablation:** Train with single zones removed

**Expected Result (if H4 holds):**
- DA zone features have highest importance
- GABA zone features have significant importance for Consolidation class
- GLU zone features have lower importance

---

### 3.5 Information-Theoretic Analysis (Shannon Protocol)

**Objective:** Quantify the actual information content of each signal zone using entropy and mutual information, rather than relying solely on discriminative classifiers.

*"Before optimizing, measure the entropy. Before filtering, find the channel capacity."* — Shannon

#### 3.5.1 Per-Zone Entropy

For each neurotransmitter zone Z ∈ {GLU, GABA, NE, ACh, 5-HT, DA}:

```python
import numpy as np
from scipy.stats import entropy

def compute_zone_entropy(zone_signals, n_bins=50):
    """
    Compute Shannon entropy of a zone's signal distribution.

    Args:
        zone_signals: Array of signal values across all turns
        n_bins: Discretization bins for continuous signals

    Returns:
        H(Z): Entropy in bits
    """
    # Discretize continuous signal into bins
    hist, _ = np.histogram(zone_signals, bins=n_bins, density=True)
    hist = hist[hist > 0]  # Remove zero bins

    # Normalize to probability distribution
    p = hist / hist.sum()

    # Shannon entropy: H = -Σ p(x) log₂ p(x)
    return entropy(p, base=2)
```

**Interpretation:**
| Entropy (bits) | Meaning |
|----------------|---------|
| < 2.0 | Low variability - signal is concentrated, possibly useful |
| 2.0 - 4.0 | Moderate variability - signal carries information |
| > 4.0 | High variability - potentially noisy, needs investigation |

**Expected Ordering (if signals are informative):**
- H(DA) should be moderate (distinguishes breakthrough from plateau)
- H(GABA) should show bimodal distribution (consolidation vs. active learning)
- H(GLU) may be high (encoding varies widely)

#### 3.5.2 Mutual Information: Signal → Learning Outcome

The key question: How many bits of information does each zone carry about learning quality?

```python
from sklearn.metrics import mutual_info_score

def compute_mutual_information(zone_signals, labels, n_bins=20):
    """
    Compute mutual information between zone signal and learning outcome.

    I(Z; Y) = H(Y) - H(Y|Z)

    Args:
        zone_signals: Array of signal values
        labels: Array of {Breakthrough, Plateau, Regression, Consolidation}

    Returns:
        I(Z; Y): Mutual information in bits
    """
    # Discretize signal
    signal_bins = np.digitize(zone_signals,
                              bins=np.linspace(zone_signals.min(),
                                             zone_signals.max(),
                                             n_bins))

    # Convert labels to integers
    label_map = {'Breakthrough': 0, 'Plateau': 1, 'Regression': 2, 'Consolidation': 3}
    label_ints = np.array([label_map[l] for l in labels])

    return mutual_info_score(signal_bins, label_ints) / np.log(2)  # Convert to bits
```

**Success Criteria:**

| Zone | Minimum I(Z; Y) | Interpretation |
|------|-----------------|----------------|
| DA | > 0.3 bits | DA carries substantial learning information |
| GABA | > 0.2 bits | GABA distinguishes consolidation states |
| NE | > 0.1 bits | NE provides amplification signal |
| ACh | > 0.1 bits | ACh indicates attention focus |
| 5-HT | > 0.05 bits | 5-HT provides stability signal |
| GLU | > 0.05 bits | GLU indicates encoding strength |

**Critical Test:** If I(DA; Y) < 0.1 bits, the dopamine zone carries negligible information about learning outcomes, and the entire signal hypothesis is suspect.

#### 3.5.3 Minimum Description Length Analysis

How much can we compress the training data while preserving learning signal?

```python
def compute_mdl_compression(turns, signal_threshold):
    """
    Compute compression ratio using signal-based filtering.

    MDL principle: The best model minimizes description length.

    Args:
        turns: All training turns with signals
        signal_threshold: DA threshold for inclusion

    Returns:
        Compression ratio, bits saved, effective information rate
    """
    # Raw corpus size (all turns)
    raw_size = len(turns)
    raw_bits = sum(len(t.response.encode('utf-8')) * 8 for t in turns)

    # Filtered corpus (signal-selected turns)
    filtered = [t for t in turns if t.signals.dopamine_peak >= signal_threshold]
    filtered_size = len(filtered)
    filtered_bits = sum(len(t.response.encode('utf-8')) * 8 for t in filtered)

    # Compression ratio
    compression_ratio = raw_size / filtered_size if filtered_size > 0 else float('inf')

    # Bits saved
    bits_saved = raw_bits - filtered_bits

    # Information rate (useful bits per turn)
    # Approximated by weighted sum of DA signals
    info_rate = sum(t.signals.dopamine_peak for t in filtered) / filtered_size

    return {
        'compression_ratio': compression_ratio,
        'bits_saved': bits_saved,
        'filtered_turns': filtered_size,
        'information_rate': info_rate
    }
```

**Interpretation:**
- Compression ratio of 2.0 = 50% of turns carry useful signal
- Compression ratio of 5.0 = 20% of turns carry useful signal
- Compression ratio of 10.0 = Only 10% of turns matter (high noise)

**Shannon's Bound:** The optimal compression ratio is bounded by:
```
R_optimal = H(useful) / H(total)
```

If we achieve compression without perplexity degradation, the removed turns were noise.

#### 3.5.4 Channel Capacity Estimation

What is the maximum rate at which learning information can flow through each zone?

```python
def estimate_channel_capacity(zone_signals, labels, noise_estimate=0.1):
    """
    Estimate channel capacity for signal → learning outcome.

    C = max I(X; Y) over all input distributions

    For discrete memoryless channel:
    C = log₂(|output alphabet|) - H(noise)

    Args:
        zone_signals: Signal values
        labels: Learning outcome labels
        noise_estimate: Estimated noise level (from baseline)

    Returns:
        Estimated channel capacity in bits per turn
    """
    # Output alphabet size (4 labels)
    output_size = 4

    # Maximum possible information
    max_info = np.log2(output_size)  # 2 bits

    # Noise entropy (from misclassification rate)
    noise_entropy = -noise_estimate * np.log2(noise_estimate + 1e-10) \
                    - (1 - noise_estimate) * np.log2(1 - noise_estimate + 1e-10)

    # Channel capacity
    capacity = max_info - noise_entropy

    return capacity
```

**Interpretation:**
- Capacity of 2.0 bits = Perfect signal (no noise)
- Capacity of 1.0 bits = Can distinguish 2 states reliably
- Capacity of 0.5 bits = Noisy but useful
- Capacity < 0.3 bits = Severely limited, near noise floor

#### 3.5.5 Noise Floor Estimation

Identify the portion of each signal that is noise vs. actionable information.

```python
def estimate_noise_floor(zone_signals, labels):
    """
    Estimate noise floor by comparing signal variance within vs. across labels.

    Noise ratio = within-class variance / total variance

    Args:
        zone_signals: Signal values
        labels: Learning outcome labels

    Returns:
        noise_ratio: 0 = pure signal, 1 = pure noise
        signal_to_noise_ratio: SNR in dB
    """
    from scipy.stats import f_oneway

    # Group signals by label
    groups = {}
    for signal, label in zip(zone_signals, labels):
        groups.setdefault(label, []).append(signal)

    # Within-class variance
    within_var = np.mean([np.var(g) for g in groups.values()])

    # Total variance
    total_var = np.var(zone_signals)

    # Between-class variance
    between_var = total_var - within_var

    # Noise ratio
    noise_ratio = within_var / total_var if total_var > 0 else 1.0

    # SNR in dB
    snr_db = 10 * np.log10(between_var / within_var) if within_var > 0 else float('inf')

    return {
        'noise_ratio': noise_ratio,
        'snr_db': snr_db,
        'within_variance': within_var,
        'between_variance': between_var
    }
```

**Success Criteria:**

| Zone | Maximum Noise Ratio | Minimum SNR |
|------|---------------------|-------------|
| DA | < 0.7 | > 3 dB |
| GABA | < 0.8 | > 1 dB |
| Others | < 0.9 | > 0 dB |

If noise_ratio > 0.9 for all zones, signals are indistinguishable from noise.

#### 3.5.6 Summary Metrics Table

After running all information-theoretic analyses, produce:

| Zone | H(Z) | I(Z;Y) | Capacity | SNR (dB) | Noise Ratio | Verdict |
|------|------|--------|----------|----------|-------------|---------|
| GLU | ? | ? | ? | ? | ? | Signal/Noise |
| GABA | ? | ? | ? | ? | ? | Signal/Noise |
| NE | ? | ? | ? | ? | ? | Signal/Noise |
| ACh | ? | ? | ? | ? | ? | Signal/Noise |
| 5-HT | ? | ? | ? | ? | ? | Signal/Noise |
| DA | ? | ? | ? | ? | ? | Signal/Noise |

**Verdict Criteria:**
- **Signal**: I(Z;Y) > 0.1 bits AND noise_ratio < 0.8
- **Weak Signal**: I(Z;Y) > 0.05 bits OR noise_ratio < 0.9
- **Noise**: I(Z;Y) < 0.05 bits AND noise_ratio > 0.9

#### 3.5.7 Integration with Training

If Shannon analysis reveals low mutual information:

1. **Reconsider zone boundaries**: Layer assignments may be incorrect
2. **Aggregate differently**: Mean vs. max vs. delta may matter
3. **Add temporal context**: Information may be in signal trajectories, not point values
4. **Accept limit**: Some zones may simply not carry learning information

If Shannon analysis confirms high mutual information:

1. **Weight by I(Z;Y)**: Zones with higher MI get higher training weight
2. **Threshold by capacity**: Only include turns above noise floor
3. **Compress by MDL**: Remove turns that add bits without information

---

## 4. Comparative Training Experiment

### 4.1 Conditions

#### 4.1.1 Condition A: Uniform Weighting (Baseline)

```python
# Pseudocode for uniform weighting
def compute_weight_uniform(turn):
    return 1.0  # All turns weighted equally

training_data = [
    (turn.prompt, turn.response, weight=1.0)
    for turn in corpus
]
```

No filtering, no signal-based selection.

#### 4.1.2 Condition B: DA-Weighted (Primary Experimental)

```python
# Pseudocode for DA-weighted
def compute_weight_da(turn, config):
    return turn.signals.dopamine_peak * config.nt_weights.dopamine

training_data = [
    (turn.prompt, turn.response, weight=compute_weight_da(turn))
    for turn in corpus
    if turn.signals.dopamine_peak >= config.threshold  # Optional filtering
]
```

Turns weighted by dopamine signal; optionally filtered by threshold.

#### 4.1.3 Condition C: GABA-Gated (Secondary Experimental)

```python
# Pseudocode for GABA-gated
def should_include(turn, config):
    return turn.signals.gaba_mean < config.gaba_threshold

training_data = [
    (turn.prompt, turn.response, weight=compute_weight_da(turn))
    for turn in corpus
    if should_include(turn)
]
```

DA-weighted but gated by GABA (exclude high-GABA turns).

#### 4.1.4 Condition D: Full Socratic (Combined)

```python
# Pseudocode for full Socratic method
def compute_socratic_weight(turn, config):
    base = turn.signals.dopamine_peak * config.nt_weights.dopamine
    base += turn.signals.ne_mean * config.nt_weights.ne
    base += turn.signals.ach_peak * config.nt_weights.ach
    base -= turn.signals.gaba_mean * config.nt_weights.gaba * 0.5
    return max(0, base)

training_data = [
    (turn.prompt, turn.response, weight=compute_socratic_weight(turn))
    for turn in corpus
    if compute_socratic_weight(turn) > config.threshold
]
```

Multi-signal weighting with GABA gating.

### 4.2 Training Parameters

**Fixed Across All Conditions:**

| Parameter | Value | Rationale |
|-----------|-------|-----------|
| Base Model | Llama 3.3 70B 4-bit | Sufficient capacity, production-relevant |
| LoRA Rank | 8 | Balance expressivity vs. efficiency |
| LoRA Alpha | 16 | Standard 2x rank |
| Target Modules | q_proj, v_proj | Attention-focused adaptation |
| Learning Rate | 1e-5 | Conservative for 70B |
| Batch Size | 4 | Memory constraint on M3 Max |
| Gradient Accumulation | 4 | Effective batch = 16 |
| Warmup Steps | 50 | 5% of typical training |
| Max Steps | 1000 | Sufficient for convergence on corpus size |
| Optimizer | AdamW | Standard |
| Weight Decay | 0.01 | Regularization |

**Seeds:** Train each condition with 5 random seeds (42, 123, 456, 789, 1337)

### 4.3 Evaluation Metrics

#### 4.3.1 Perplexity (Primary)

**Held-Out Set:** 20% of turns reserved, never seen during training

Compute per-condition:
- Mean perplexity on held-out prompts
- Perplexity by domain
- Perplexity by difficulty tier

#### 4.3.2 Downstream Task Accuracy

**Reasoning Benchmarks:**

| Benchmark | Size | Metric | Domain |
|-----------|------|--------|--------|
| GSM8K-subset | 100 | Accuracy | Math |
| MATH-subset | 50 | Accuracy | Advanced Math |
| ARC-Challenge | 100 | Accuracy | Science |
| HellaSwag-subset | 100 | Accuracy | Commonsense |
| HumanEval-subset | 50 | pass@1 | Code |

All subsets are held-out, never mentioned in training conversations.

**Evaluation Protocol:**
1. Load base model + trained adapter
2. Generate responses (temperature=0.0 for determinism)
3. Score via exact match or execution (code)
4. Report mean and 95% CI across seeds

#### 4.3.3 Generalization Metrics

**Novel Domain Transfer:**
Select 3 domains NOT represented in training:
- Legal reasoning
- Medical diagnosis
- Game theory

For each:
- 20 evaluation prompts
- Score via LLM-as-judge (GPT-4 or Claude)
- Rubric: coherence, accuracy, depth

**Self-Modeling Accuracy:**
- 10 prompts of form: "If I asked you [X], what would you say?"
- Compare predicted response to actual response
- Score: semantic similarity (embedding cosine), exact match rate

### 4.4 Statistical Analysis

**Primary Comparison:** Condition B vs. Condition A (DA-weighted vs. Uniform)

**Test:** Paired t-test on perplexity scores across 5 seeds
- If significant (p < 0.05): Report effect size (Cohen's d)
- If not significant: Report observed effect size, power achieved

**Secondary Comparisons:** B vs. C, B vs. D, C vs. D
- Apply Bonferroni correction: alpha = 0.05/3 = 0.0167

**Bayesian Alternative:**
Compute Bayes Factor for each comparison
- BF > 10: Strong evidence for H1
- BF 3-10: Moderate evidence
- BF 1-3: Weak evidence
- BF < 1: Evidence against H1

---

## 5. Ablation Studies

### 5.1 Zone Contribution Isolation

**Objective:** Quantify each zone's contribution to training quality.

**Method:**
For each zone Z in {GLU, GABA, NE, ACh, 5-HT, DA}:
1. Train with weight function excluding Z
2. Compare to full Socratic condition
3. Measure degradation

**Expected Ordering (if hypotheses hold):**
DA removal > GABA removal > NE removal > ACh removal > 5-HT removal > GLU removal

### 5.2 Threshold Sensitivity

**Objective:** Determine optimal thresholds for signal gating.

**Parameters to Sweep:**

| Parameter | Range | Steps |
|-----------|-------|-------|
| DA threshold | [0.0, 0.8] | 0.1 |
| GABA threshold | [0.2, 0.8] | 0.1 |
| Combined weight threshold | [0.0, 0.6] | 0.1 |

**Procedure:**
1. For each threshold combination, train on 20% subset (efficiency)
2. Evaluate on held-out set
3. Plot perplexity vs. threshold
4. Identify knee of curve

**Robustness Check:**
Optimal thresholds from subset should transfer to full corpus within 10% of performance.

### 5.3 Temporal Dynamics

**Objective:** Test whether signal patterns early vs. late in conversation matter differently.

**Conditions:**
- First-third only: Weight based on turns 1-10
- Middle-third: Weight based on turns 11-20
- Last-third: Weight based on turns 21-30
- Full trajectory: Standard weighting

**Hypothesis:** Late-conversation signals are more predictive (learning has occurred).

### 5.4 Model Size Scaling

**Objective:** Test if signal patterns generalize across model scales.

**Models:**
- Llama 3.2 3B (32 layers)
- Llama 3.3 70B (80 layers)

**Zone Mapping Adjustment:**
For 32-layer model, use proportional mapping:
- GLU: 0-3
- GABA: 4-7
- NE: 8-13
- ACh: 14-19
- 5-HT: 20-25
- DA: 26-31

**Prediction:** Effect sizes should be comparable if signal extraction is valid.

---

## 6. Statistical Analysis Plan

### 6.1 Pre-Registration

All hypotheses, sample sizes, and analysis methods specified in this document are pre-registered before data collection. Any deviations will be noted as exploratory.

### 6.2 Multiple Comparison Correction

**Primary Family:** Training condition comparisons (4 conditions = 6 pairwise)
- Method: Bonferroni-Holm (step-down)
- Family-wise alpha: 0.05

**Secondary Family:** Ablation zone comparisons (6 zones)
- Method: Bonferroni-Holm
- Family-wise alpha: 0.05

**Tertiary:** Threshold sensitivity (exploratory, no correction)

### 6.3 Effect Size Standards

| Effect Size (Cohen's d) | Interpretation | Practical Significance |
|-------------------------|----------------|------------------------|
| < 0.2 | Negligible | Not worth pursuing |
| 0.2 - 0.5 | Small | Potentially useful at scale |
| 0.5 - 0.8 | Medium | Practically significant |
| > 0.8 | Large | Major improvement |

**Minimum Reportable Effect:** d = 0.3

### 6.4 Confidence Intervals

All point estimates reported with 95% CI using:
- Bootstrap (10,000 resamples) for non-parametric metrics
- t-distribution for perplexity and accuracy

### 6.5 Power Analysis (Post-Hoc)

If primary hypothesis is not confirmed (p > 0.05):
1. Report observed effect size
2. Compute achieved power
3. Compute sample size required for 80% power at observed effect
4. Assess if effect is practically meaningful even if not significant

---

## 7. Implementation Specifications

### 7.1 Hardware Requirements

**Training:**
- Apple M3 Max (128GB unified memory) or equivalent
- GPU memory: 70B model requires ~45GB at 4-bit
- Training time estimate: ~2 hours per condition

**Evaluation:**
- Same hardware
- Evaluation time estimate: ~30 minutes per benchmark per condition

### 7.2 Software Dependencies

| Component | Version | Purpose |
|-----------|---------|---------|
| MLX | 0.22+ | Apple Silicon ML framework |
| mlx-lm | 0.19+ | LLM fine-tuning |
| socratic_server.py | Custom | KV cache extraction |
| Llama 3.3 70B 4-bit | mlx-community | Base model |

### 7.3 Code Artifacts

All code for this experiment will be versioned at:
`~/socratic-tuner/experiments/signal_validation_v1/`

**Structure:**
```
experiments/signal_validation_v1/
├── corpus/
│   └── conversations.jsonl      # Frozen training data (SHA-256 verified)
├── labeling/
│   ├── annotation_interface/    # Web app for human labeling
│   ├── labels.jsonl             # Human annotations
│   └── agreement.py             # Inter-rater reliability
├── classifiers/
│   ├── train_classifiers.py     # Signal validation models
│   ├── results/                 # AUC, feature importance
│   └── models/                  # Saved sklearn models
├── entropy/
│   ├── shannon_analysis.py      # Information-theoretic analysis
│   ├── mutual_information.py    # I(Z;Y) computation
│   ├── compression_ratio.py     # MDL analysis
│   └── results/                 # Entropy, MI, SNR tables
├── training/
│   ├── run_conditions.py        # Training script
│   ├── configs/                 # Per-condition configs
│   └── checkpoints/             # Saved adapters
├── evaluation/
│   ├── benchmarks/              # Held-out evaluation sets
│   ├── run_evaluation.py        # Evaluation script
│   └── results/                 # Per-condition metrics
├── analysis/
│   ├── statistical_tests.py     # Hypothesis tests
│   ├── figures/                 # Plots for paper
│   └── tables/                  # Result tables
└── README.md                    # Experiment log
```

### 7.4 Data Management

**Storage:**
- Raw conversations: Encrypted at rest
- Trained adapters: `$MODELS_DIR/eigen/adapters/experiment_v1/`
- Results: Git-versioned in experiment directory

**Backup:**
- Daily backup to separate drive during experiment
- Cloud backup (encrypted) after completion

---

## 8. Timeline

| Phase | Duration | Milestone |
|-------|----------|-----------|
| Corpus Collection | 2 weeks | 50 conversations collected, signals recorded |
| Human Labeling | 1 week | All turns labeled, agreement computed |
| Signal Validation | 1 week | Classifiers trained, AUC reported |
| Training Runs | 1 week | All conditions trained (5 seeds each) |
| Evaluation | 1 week | All benchmarks evaluated |
| Ablations | 1 week | Zone and threshold analysis complete |
| Analysis & Writing | 2 weeks | Paper draft complete |

**Total:** 9 weeks

---

## 9. Risk Mitigation

### 9.1 Technical Risks

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Model OOM during training | Medium | High | Reduce batch size, use gradient checkpointing |
| Signal extraction fails | Low | Critical | Validate on subset before full collection |
| Low inter-rater agreement | Medium | High | Use 4+ annotators, consensus resolution |
| Training divergence | Low | Medium | Monitor loss, early stopping |

### 9.2 Validity Threats

| Threat | Type | Mitigation |
|--------|------|------------|
| Experimenter bias in prompts | Internal | Use validated benchmark prompts as seeds |
| Domain confound | Internal | Stratified analysis by domain |
| Memorization vs. learning | Internal | Novel domain transfer tests |
| Model-specific effects | External | Scale ablation (3B vs 70B) |
| Hyperparameter sensitivity | Internal | Fixed hyperparameters, sensitivity analysis |

---

## 10. Success Criteria

### 10.1 Minimum Viable Success

**Discriminative Criteria:**
1. Signal classifier AUC-ROC >= 0.70 (signals carry information)
2. DA-weighted (Condition B) perplexity lower than Uniform (Condition A) at p < 0.05
3. Effect size d >= 0.3 on at least one downstream benchmark

**Information-Theoretic Criteria (Shannon Protocol):**
4. I(DA; Y) >= 0.1 bits (dopamine carries learning information)
5. At least one zone with SNR > 3 dB (signal distinguishable from noise)
6. Compression ratio >= 1.5x without perplexity degradation (redundancy exists)

### 10.2 Full Success

**Discriminative Criteria:**
1. Signal classifier AUC-ROC >= 0.80
2. DA-weighted perplexity lower at p < 0.01 with d >= 0.5
3. Improvement on 3+ downstream benchmarks
4. Generalization to novel domains demonstrated

**Information-Theoretic Criteria (Shannon Protocol):**
5. I(DA; Y) >= 0.3 bits (dopamine is primary information channel)
6. DA zone SNR > 5 dB (clear signal)
7. Compression ratio >= 2.0x (50% of turns are noise)
8. Channel capacity estimate >= 1.0 bit (can reliably distinguish learning states)

### 10.3 Information-Theoretic Failure Modes

**If Shannon criteria fail but discriminative criteria pass:**
- Classifiers may be overfitting to noise
- Effect sizes may not replicate
- Recommend: Increase sample size, add regularization

**If Shannon criteria pass but discriminative criteria fail:**
- Information exists but classifiers can't extract it
- Recommend: Feature engineering, non-linear classifiers

**If both fail:**
- Signal hypothesis is likely false
- Zone boundaries may be incorrect
- Recommend: Revisit layer-to-zone mapping

### 10.4 Publishable Outcome

If minimum success achieved:
- Target: EMNLP 2026 (empirical focus)
- Contribution: Novel signal-guided training methodology with validation

If full success achieved:
- Target: NeurIPS 2026 (broader impact)
- Contribution: Biologically-inspired training signals improve LLM fine-tuning

If Shannon Protocol produces novel findings:
- Target: ICLR 2027 (information-theoretic angle)
- Contribution: Information-theoretic characterization of transformer layer signals during learning

---

## 11. Ethical Considerations

### 11.1 Human Subjects

Annotators are compensated researchers/contractors, not study subjects. No IRB required.

### 11.2 Model Safety

Trained adapters may alter model behavior. All adapters will be:
- Tested for harmful output before release
- Not publicly released until safety evaluation complete
- Documented with training provenance

### 11.3 Environmental Impact

Compute budget for full experiment:
- ~50 GPU-hours (M3 Max equivalent)
- Carbon footprint: Minimal (Apple Silicon efficiency)

---

## 12. Appendices

### Appendix A: Detailed Zone Computation

```python
# V8 Zone Signal Computation (80-layer Llama 3.3)

def compute_zone_signals(layer_signals, prev_layer_signals=None):
    """
    Extract neurotransmitter-analog zone signals from per-layer KV cache statistics.

    Args:
        layer_signals: List of 80 LayerSignals with mean_abs_v, max_abs, sparsity, std_dev
        prev_layer_signals: Previous turn's layer signals for delta computation

    Returns:
        ZoneSignals with glu, gaba, ach, ne, da values
    """

    # GLU (0-9): Encoding strength - sum of mean absolute values
    glu = sum(layer_signals[i].mean_abs_v for i in range(10))

    # GABA (10-19): Consolidation gate - delta from previous turn
    if prev_layer_signals:
        curr_mean = sum(layer_signals[i].mean_abs_v for i in range(10, 20)) / 10
        prev_mean = sum(prev_layer_signals[i].mean_abs_v for i in range(10, 20)) / 10
        gaba = curr_mean - prev_mean  # Negative = consolidation
    else:
        gaba = -sum(layer_signals[i].mean_abs_v for i in range(10, 20)) / 10

    # ACh (20-50): Attention focus - inverse of sparsity
    avg_sparsity = sum(layer_signals[i].sparsity for i in range(20, 50)) / 30
    ach = 1.0 - avg_sparsity  # Low sparsity = high ACh

    # NE (50-70): Amplification - peak activation
    ne = max(layer_signals[i].max_abs for i in range(50, 70))

    # DA (70-80): Reward signal - delta from previous turn
    if prev_layer_signals:
        curr_mean = sum(layer_signals[i].mean_abs_v for i in range(70, 80)) / 10
        prev_mean = sum(prev_layer_signals[i].mean_abs_v for i in range(70, 80)) / 10
        da = curr_mean - prev_mean  # Positive = improvement
    else:
        da = sum(layer_signals[i].mean_abs_v for i in range(70, 80)) / 10

    return ZoneSignals(glu=glu, gaba=gaba, ach=ach, ne=ne, da=da)
```

### Appendix B: Weight Computation Functions

```python
# Training weight computation for each condition

def compute_weight_uniform(turn, config):
    """Condition A: Uniform weighting"""
    return 1.0

def compute_weight_da(turn, config):
    """Condition B: DA-weighted"""
    return turn.signals.dopamine_peak * config.nt_weights.dopamine

def compute_weight_gaba_gated(turn, config):
    """Condition C: GABA-gated DA-weighted"""
    if turn.signals.gaba_mean >= config.gaba_threshold:
        return 0.0  # Gate closed
    return compute_weight_da(turn, config)

def compute_weight_socratic(turn, config):
    """Condition D: Full Socratic weighting"""
    weight = (
        turn.signals.dopamine_peak * config.nt_weights.dopamine +
        turn.signals.ne_mean * config.nt_weights.ne +
        turn.signals.ach_peak * config.nt_weights.ach +
        turn.signals.glutamate_mean * config.nt_weights.glutamate -
        turn.signals.gaba_mean * config.nt_weights.gaba * 0.5
    )
    return max(0.0, weight)
```

### Appendix C: Benchmark Subset Selection

All benchmark subsets selected via stratified random sampling to ensure:
- Difficulty distribution matches original benchmark
- No overlap with training conversation topics
- Sufficient size for statistical power (n >= 50 per benchmark)

Selection procedure:
1. Load full benchmark
2. Remove any items with keyword overlap to training prompts
3. Stratify by difficulty/category
4. Random sample within strata
5. Freeze with seed=42

### Appendix D: Statistical Test Implementations

```python
# Primary analysis: Paired t-test with effect size

from scipy import stats
import numpy as np

def compare_conditions(condition_a_scores, condition_b_scores, alpha=0.05):
    """
    Compare two training conditions using paired t-test.

    Args:
        condition_a_scores: List of perplexity/accuracy values (5 seeds)
        condition_b_scores: List of perplexity/accuracy values (5 seeds)
        alpha: Significance threshold

    Returns:
        dict with t-statistic, p-value, effect size, CI, interpretation
    """
    # Paired t-test
    t_stat, p_value = stats.ttest_rel(condition_a_scores, condition_b_scores)

    # Effect size (Cohen's d for paired samples)
    diff = np.array(condition_a_scores) - np.array(condition_b_scores)
    d = np.mean(diff) / np.std(diff, ddof=1)

    # 95% CI for mean difference
    se = stats.sem(diff)
    ci = stats.t.interval(0.95, len(diff)-1, loc=np.mean(diff), scale=se)

    # Interpretation
    if p_value < alpha:
        if abs(d) >= 0.8:
            interp = "Large significant effect"
        elif abs(d) >= 0.5:
            interp = "Medium significant effect"
        else:
            interp = "Small significant effect"
    else:
        interp = f"Not significant (observed d = {d:.2f})"

    return {
        "t_statistic": t_stat,
        "p_value": p_value,
        "cohens_d": d,
        "ci_95": ci,
        "interpretation": interp
    }
```

---

## Document History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0 | 2026-01-24 | D. Ferrucci (Protocol Design) | Initial protocol |
| 1.1 | 2026-01-24 | C. Shannon (Information Theory) | Added Section 3.5: Information-Theoretic Analysis (Shannon Protocol). Added entropy, mutual information, MDL, channel capacity, and noise floor analysis. Updated success criteria with information-theoretic requirements. |

---

*This protocol is designed to survive hostile review. All methodological choices are justified, all analyses are pre-specified, and all success criteria are defined before data collection.*

*"The fundamental problem of communication is that of reproducing at one point either exactly or approximately a message selected at another point. The semantic aspects of communication are irrelevant to the engineering problem."* — C. Shannon, 1948
