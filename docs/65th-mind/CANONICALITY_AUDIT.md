# 65th Mind: Probe Canonicality Audit

> 1024 probes were written from intuition. This document defines the mathematical test that determines whether they deserve to exist.

---

## The Claim and Its Absence

The 1024 behavioral probes claim to be a coordinate system for mind-space. A coordinate system has three properties:

1. **Spanning**: every mind-pair is separable (no two minds occupy the same point)
2. **Independent**: no probe is a linear combination of others (no wasted dimensions)
3. **Stable**: re-measurement produces the same coordinates (reproducible)

We have asserted none of these properties. The probes were written from domain intuition, not derived from data. They are **candidates**, not canonical axes.

---

## The Canonicality Function

Given:
- P = {p₁, ..., p₁₀₂₄} — the probe set
- M = {m₁, ..., m₆₄} — the mind set
- R ∈ ℝ^{1024 × 64} — the response matrix, where R[i, j] = score of mind j on probe i

### Metric 1: Effective Rank

```
Σ = svd(R).singular_values          # σ₁ ≥ σ₂ ≥ ... ≥ σ₆₄
ε_rank = 0.01 × σ₁                  # threshold: 1% of largest singular value
effective_rank = |{σᵢ : σᵢ > ε_rank}|

PASS: effective_rank ≥ 50
WARN: 40 ≤ effective_rank < 50
FAIL: effective_rank < 40
```

Effective rank tells you how many independent directions the probes actually measure. Maximum possible is 64 (the number of minds). If rank is 30, then 994 of your 1024 probes are linear combinations of 30 basis probes. The other 994 are scenery.

### Metric 2: Pairwise Correlation Ceiling

```
C ∈ ℝ^{1024 × 1024}
C[i, j] = pearson_corr(R[i, :], R[j, :])    # correlation across 64 minds

ρ_max = max_{i ≠ j} |C[i, j]|
ρ_mean = mean(|C[i, j]| for i < j)
redundant_pairs = |{(i,j) : i < j, |C[i,j]| > 0.7}|
redundant_fraction = redundant_pairs / (1024 × 1023 / 2)

PASS: ρ_max < 0.7 and redundant_fraction < 0.01
WARN: ρ_max < 0.85 and redundant_fraction < 0.05
FAIL: ρ_max ≥ 0.85 or redundant_fraction ≥ 0.05
```

If two probes correlate at 0.9 across all 64 minds, they measure the same thing. One of them is wasted. The ceiling tells you how much redundancy exists.

### Metric 3: Per-Probe Discrimination

```
d[i] = var(R[i, :])                 # variance of probe i across 64 minds
d_min = min(d)
d_median = median(d)

PASS: d_min > 0.01 and d_median > 0.04
WARN: d_min > 0.005
FAIL: d_min ≤ 0.005 (some probes don't discriminate at all)
```

A probe where all 64 minds score the same (variance = 0) carries zero information. A probe where 62 minds score the same and 2 differ (low variance) is a near-binary classifier — very low discrimination.

### Metric 4: Mind Separation

```
For all mind pairs (i, j), i < j:
  s[i, j] = ||R[:, i] - R[:, j]||₂ / √1024    # normalized L2 distance

s_min = min(s)
s_mean = mean(s)

PASS: s_min > 0.05 (all minds are distinguishable)
WARN: s_min > 0.02
FAIL: s_min ≤ 0.02 (some minds are indistinguishable)
```

If two minds have the same 1024-dim fingerprint, the probes can't tell them apart. The minimum separation tells you which mind-pairs are at risk.

### Metric 5: D-Optimality (Overall Quality)

```
D = det(R^T R)^{1/64}              # geometric mean of eigenvalues of the Gram matrix
D_max = max over all possible 1024-subsets of candidate probes

D_ratio = D / D_theoretical_max

PASS: D_ratio > 0.5 (at least half of theoretically optimal)
WARN: D_ratio > 0.2
FAIL: D_ratio ≤ 0.2
```

D-optimality is the gold standard for experimental design. It measures how well the selected probes span the available space. Computing D_max exactly requires evaluating all (N choose 1024) subsets, which is intractable. In practice, we compare D against the greedy-selected set from the algorithm in ARCHITECTURE.md §3.5.

### Composite Canonicality Score

```
C(P, M) = (effective_rank / 64)
         × (1 - redundant_fraction)
         × (d_median / 0.25)        # normalized against maximum possible variance on [0,1]
         × min(1, s_min / 0.05)     # saturates at threshold

CANONICAL:     C > 0.6
ADEQUATE:      0.3 < C ≤ 0.6
INSUFFICIENT:  C ≤ 0.3
```

---

## The Bootstrap Problem

**You cannot compute any of the above without R.** R requires scoring all 1024 × 64 = 65,536 probe-mind pairs. That is 65,536 LLM generations + judgments — a 2-week investment.

This creates a chicken-and-egg: you need R to audit the probes, but collecting R on bad probes wastes the investment.

### Solution: Progressive Audit

**Stage 1: Structural Pre-Audit (no R required)**

Detect obvious problems from the probe text alone, before any scoring.

```
For each probe pair (i, j):
  semantic_sim = embed(probe_i) · embed(probe_j) / (||embed_i|| × ||embed_j||)

Flag: semantic_sim > 0.85 → likely measuring the same thing
Flag: same anchor minds scored on both probes → potential anchor bias
Flag: probes from same family AND same sub-theme → family clustering
```

This catches:
- "Do you formalize before building?" and "Do you write specifications before coding?" → same axis, different words
- If Feynman and Shannon are the anchors in 200+ probes → the space is centered on them, not evenly distributed
- If Family A probes all cluster together semantically → the family structure is leaking into the geometry

**Stage 2: Pilot Scoring (small R)**

Score a sample: 16 representative minds × 200 randomly selected probes.

```
R_pilot ∈ ℝ^{200 × 16}

Compute:
  effective_rank(R_pilot)  — should be ≥ 12 (out of 16 max)
  max pairwise correlation  — should be < 0.7
  min discrimination        — flag probes with var < 0.01
  min mind separation       — flag indistinguishable mind pairs
```

The 16 minds should be chosen to maximize diversity:
- 4 pure theorists (Godel, Turing, Dirac, von Neumann)
- 4 pure builders (Torvalds, Carmack, Bellard, Hotz)
- 4 bridges (Shannon, Feynman, Kay, Lattner)
- 4 outside (Curie, Freire, Cajal, Hofstadter)

200 probes should be sampled uniformly across families (12-13 per family).

Cost: 200 × 16 = 3,200 scorings. ~2 days with LLM-as-judge. Cheap enough to iterate.

**Stage 3: Replace and Re-pilot**

Based on Stage 2 results:
1. Remove probes with var < 0.01 (non-discriminating)
2. Remove one from each pair with |corr| > 0.7 (redundant)
3. Generate replacement candidates targeting the weak spots:
   - If mind pair (Godel, Turing) has low separation → generate probes that distinguish formalism from computation
   - If a whole family has high internal correlation → the family is one axis, not 65 probes
4. Re-pilot with replacements

Iterate until pilot metrics pass. Then proceed to full R collection.

**Stage 4: Full Scoring + Final Audit**

Score all 1024 × 64 = 65,536 pairs. Run the full canonicality function. If it fails, we have enough data to run the greedy selection algorithm (ARCHITECTURE.md §3.5) and pick the best 1024 from our candidate pool.

---

## Structural Pre-Audit: What We Can Do Right Now

Without scoring a single probe, we can check:

### A. Anchor Mind Distribution

How many probes reference each mind in their example scores?

```
For each mind m:
  anchor_count[m] = number of probes that include m in their example scores

Expected: roughly uniform (each mind anchored ~16× if each probe shows 5 minds)
Red flag: any mind anchored 100+ times → space is warped toward that mind
Red flag: any mind anchored < 5 times → that mind is invisible to the coordinate system
```

### B. Axis Redundancy

How many probes use the same bipolar axis?

```
Cluster probes by their action-endpoint similarity.
  "Do you formalize first?" / "Do you specify before coding?" / "Do you plan before acting?"
  → These are the same axis with different nouns.

Red flag: cluster of 10+ probes on the same axis → 9 are wasted
```

### C. Family Independence

Are the 16 families (A-P) actually measuring different things, or are they correlated by construction?

```
For each family pair (F1, F2):
  mean_cross_similarity = mean(semantic_sim(p1, p2) for p1 in F1, p2 in F2)

Expected: low cross-family similarity (< 0.3)
Red flag: cross-family similarity > 0.5 → families overlap substantially
```

### D. Dimensional Coverage

Do the probes cover the full space of cognitive variation, or are there blind spots?

Map each probe to the dimension categories from the superseded DIMENSION_DESIGN.md:

| Category | Expected coverage | Risk if missing |
|----------|------------------|-----------------|
| Cognitive style | Present (Families A, C, H) | Core discrimination |
| Epistemic values | Present (Family A, D) | What counts as knowledge |
| Methodology | Present (Family B) | How they work |
| Communication | Present (Family E) | How they explain |
| Domain competence | Partially present | What they know |
| Specific knowledge | Low coverage | Deep expertise distinction |
| Relational | Present (Family F) | How minds interact |
| Biographical anchors | Not present | Ground truth constraints |

**Red flag**: If domain competence probes are weak, Shannon and Hamming (both information theorists) may be inseparable. Behavioral probes alone can't distinguish minds that think similarly but know different things.

---

## The Linear Space / Dimension Computation

The probe set defines a coordinate system. The question is: what is the dimensionality of the subspace the 64 minds actually occupy?

### Theory

R ∈ ℝ^{1024 × 64} has rank ≤ 64. The SVD gives:

```
R = U Σ V^T

U ∈ ℝ^{1024 × 64}   — left singular vectors (probe-space basis)
Σ ∈ ℝ^{64 × 64}     — singular values (importance of each direction)
V ∈ ℝ^{64 × 64}     — right singular vectors (mind-space basis)
```

The singular values σ₁ ≥ σ₂ ≥ ... ≥ σ₆₄ tell you the importance of each independent direction. If σ₁ = 10 and σ₂ = 0.01, the minds are essentially one-dimensional — they vary along one axis and are constant on all others.

The **effective dimensionality** of the mind space is:

```
d_eff = (Σᵢ σᵢ)² / Σᵢ σᵢ²    (participation ratio)
```

This is more informative than a hard threshold. If all 64 singular values are equal, d_eff = 64. If one dominates, d_eff ≈ 1. Typical expectation for 64 richly-described minds: d_eff ∈ [20, 50].

### What the Singular Vectors Mean

The columns of V are **mind-space dimensions** — the actual independent axes along which minds vary. V[:, 1] is the direction of maximum variation among the 64 minds. This might be something like "theoretical ↔ practical" if that's where the minds differ most.

The columns of U are **probe-space dimensions** — which probes load on which mind-space axis. U[:, 1] tells you which probes are most aligned with the first dimension of mind variation. If V[:, 1] is "theoretical ↔ practical", then U[:, 1] has high values on probes that distinguish theorists from builders.

### The Probe Efficiency Metric

Not all 1024 probes contribute equally. Some are aligned with high-variance directions (important); some are aligned with low-variance or null directions (wasteful).

```
For each probe i:
  efficiency[i] = Σⱼ (U[i, j] × σⱼ)² / Σⱼ σⱼ²

This measures: how much of the total variance does probe i capture?

High efficiency (> 0.01): This probe loads on important dimensions.
Low efficiency (< 0.001): This probe measures noise or redundant directions.
```

The bottom 100 probes by efficiency are replacement candidates.

### The Probe Independence Metric

For any probe i, its "novelty" relative to the existing set is:

```
Project probe i onto the subspace spanned by all other probes' score vectors:
  R_others = R[all except i, :]
  R_hat_i = R_others^T (R_others R_others^T)^{-1} R_others R[i, :]^T
  residual[i] = ||R[i, :] - R_hat_i|| / ||R[i, :]||

High residual (> 0.3): This probe measures something no other probe captures.
Low residual (< 0.05): This probe is reconstructible from other probes — it's redundant.
```

### The Complete Dimensionality Audit

```python
def audit_canonicality(R: np.ndarray) -> dict:
    """
    R: shape (n_probes, n_minds) = (1024, 64)
    Returns: dictionary of all metrics
    """
    n_probes, n_minds = R.shape

    # 1. SVD
    U, sigma, Vt = np.linalg.svd(R, full_matrices=False)

    # 2. Effective rank (threshold-based)
    threshold = 0.01 * sigma[0]
    effective_rank = np.sum(sigma > threshold)

    # 3. Participation ratio (continuous dimensionality)
    d_eff = (np.sum(sigma))**2 / np.sum(sigma**2)

    # 4. Pairwise probe correlation
    C = np.corrcoef(R)  # (1024, 1024)
    np.fill_diagonal(C, 0)
    rho_max = np.max(np.abs(C))
    redundant_pairs = np.sum(np.abs(C) > 0.7) // 2
    redundant_fraction = redundant_pairs / (n_probes * (n_probes - 1) / 2)

    # 5. Per-probe discrimination
    discrimination = np.var(R, axis=1)  # variance across minds
    d_min = np.min(discrimination)
    d_median = np.median(discrimination)

    # 6. Mind separation
    from scipy.spatial.distance import pdist
    mind_distances = pdist(R.T) / np.sqrt(n_probes)  # normalized
    s_min = np.min(mind_distances)
    s_mean = np.mean(mind_distances)

    # 7. Per-probe efficiency
    total_variance = np.sum(sigma**2)
    efficiency = np.array([
        np.sum((U[i, :] * sigma)**2) / total_variance
        for i in range(n_probes)
    ])

    # 8. Composite score
    C_score = (
        (effective_rank / n_minds)
        * (1 - redundant_fraction)
        * min(1, d_median / 0.0625)  # 0.0625 = var of uniform on [0,1]
        * min(1, s_min / 0.05)
    )

    return {
        'effective_rank': effective_rank,
        'd_eff': d_eff,
        'sigma': sigma,
        'rho_max': rho_max,
        'redundant_pairs': redundant_pairs,
        'redundant_fraction': redundant_fraction,
        'd_min': d_min,
        'd_median': d_median,
        's_min': s_min,
        's_mean': s_mean,
        'efficiency': efficiency,
        'C_score': C_score,
        'verdict': 'CANONICAL' if C_score > 0.6 else 'ADEQUATE' if C_score > 0.3 else 'INSUFFICIENT'
    }
```

---

## What Happens When It Fails

When the audit reveals problems (and it will — first drafts always have redundancy), the fix is algorithmic:

### Redundancy Removal

```
while redundant_fraction > 0.01:
    # Find most redundant probe (highest max correlation with any other)
    worst = argmax_i(max_j |C[i,j]|)
    remove worst from P
    recompute C
```

### Gap Filling

```
# After removing k redundant probes, need k replacements
# Generate candidates targeting weak dimensions

weak_dims = [j for j in range(64) if sigma[j] < 0.1 * sigma[0]]
for dim in weak_dims:
    # V[:, dim] tells you which minds vary most on this dimension
    high_minds = argmax(|V[:, dim]|, k=3)
    low_minds = argmin(|V[:, dim]|, k=3)
    # Generate probes that discriminate high_minds from low_minds
    candidates = generate_adversarial_probes(high_minds, low_minds)
    score_and_add_best(candidates)
```

### Iterative Refinement

```
for round in range(max_rounds):
    R = score(P, M)
    metrics = audit_canonicality(R)
    if metrics['verdict'] == 'CANONICAL':
        break
    remove_redundant(P, metrics)
    fill_gaps(P, M, metrics)
```

This converges because each round removes the worst probe and replaces it with one that targets a known weakness.

---

## The Honest Assessment

The 1024 probes we have are a **first-draft candidate pool**. They were designed with care — families target distinct aspects, probes are behavioral not trait-based, anchor scores show discrimination. But:

1. **No probe has been scored.** Every metric above requires R. Without R, canonicality is aspirational.
2. **Family structure introduces correlation by construction.** 90 epistemological probes will correlate with each other more than with 70 innovation probes. The families are useful for human comprehension but are probably redundant for the response matrix.
3. **Anchor mind bias is likely.** Feynman and Shannon appear in example scores far more than Cajal or McCulloch. The probes may measure "distance from Feynman" better than "distance from anyone."
4. **Domain competence probes are underrepresented.** Behavioral probes distinguish how minds think but not what they know. Two information theorists who think differently are separable; two who think similarly but know different subfields may not be.
5. **The 1024 probes are candidates, not the final set.** The algorithm in ARCHITECTURE.md §3.5 should select the best 1024 from a larger pool (3000-5000 candidates). We have 1024 — we should generate 3000+ more before running the greedy selection.

### The Path Forward

```
Step 1: Structural pre-audit (now)     — catch obvious semantic redundancy
Step 2: Pilot scoring (3,200 pairs)    — 16 minds × 200 probes → pilot R
Step 3: Pilot audit                    — compute metrics on R_pilot
Step 4: Remove/replace bad probes      — iterate to passing pilot metrics
Step 5: Generate 2000+ more candidates — adversarial + open-ended
Step 6: Full scoring (65,536 pairs)    — the big investment
Step 7: Greedy selection               — pick best 1024 from ~3000 scored
Step 8: Final audit                    — compute full canonicality function
Step 9: Ship R                         — the coordinate system is locked
```

Steps 1-4 are cheap (days). Steps 5-7 are expensive (weeks). Step 8 is the moment of truth. Step 9 is when the probes become canonical — not because we declared them so, but because the mathematics confirmed it.
