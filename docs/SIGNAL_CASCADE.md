# Signal Cascade: 28.6M to 1

The full measurement surface of a Llama 3.3 70B forward pass, decomposed into 20 capture thresholds. Each level removes one component; the information loss reflects what unique questions become unanswerable.

**Hardware**: NVIDIA GH200 480GB, `--flash-attn off`, 80 layers, S=1 decode step.

All numbers are exact from `SIGNAL_LEVELS.md` per-signal accounting. Information retention estimates are based on the unique contribution of each signal type to forward-pass interpretability — not proportional to data volume, because summary statistics are efficient compressions of high-dimensional distributions.

---

## The Cascade

| # | Level | Values | Delta | What's Captured | What's Lost (vs previous) | Info Retained | Time |
|---|-------|-------:|------:|-----------------|---------------------------|:------------:|------|
| 1 | **Research: All 9 signals, 80 layers** | 28,636,160 | — | Every observable: KV tensors, attention weights, residual streams, gate activations, norms, Q-K projections, logit lens, entropy lens, spectral FFT | — | **100%** | 120-180s |
| 2 | **Drop Logit Lens** | 17,720,320 | -10,915,840 | 8 signals. Entropy lens still gives per-layer certainty distribution | Per-layer token prediction (which token does layer L think is next). Confidence onset tracking | **95%** | 90-120s |
| 3 | **Drop Spectral** | 16,737,280 | -983,040 | 7 signals. Residual norm still captures activation magnitude | Frequency-domain analysis of residual vectors. Spectral centroid, bandwidth, rolloff | **92%** | 80-110s |
| 4 | **Drop Q-Projection** | 16,000,000 | -737,280 | 6 signals. Attention entropy partially captures Q-K alignment | Query-key cosine similarity. Direct measurement of how well queries match keys | **90%** | 75-100s |
| 5 | **Drop RMS Norm** | 14,689,280 | -1,310,720 | 5 signals. Residual norm captures related scale information | Normalization gain control. Pre-attention and pre-FFN scaling factors | **89%** | 65-90s |
| 6 | **Drop Gate (= Standard)** | 12,395,520 | -2,293,760 | KV cache + Attention + Residual + Entropy Lens | MLP routing selectivity. How much of the 28,672-dim gate vector is active | **85%** | 45-75s |
| 7 | **Drop Entropy Lens** | 1,479,680 | -10,915,840 | KV cache + Attention + Residual. No unembedding multiplies — only native activations | Per-layer information narrowing. The entropy profile slope — where the model commits to an answer. Single most informative depth signal | **68%** | 15-25s |
| 8 | **Drop Residual** | 168,960 | -1,310,720 | KV cache + Attention only | Representation drift (cosine similarity between layers). How much the model transforms meaning through depth | **57%** | 12-18s |
| 9 | **Drop Attention (= Light)** | 163,840 | -5,120 | KV cache only, all 80 layers | Attention entropy — how focused or diffuse attention is. Head-level distribution shape | **45%** | 10-15s |
| 10 | **KV cache, every 2nd layer** | 81,920 | -81,920 | KV cache, 40 layers (step=2) | Half the spatial resolution. Fine-grained layer transitions become invisible | **42%** | 8-12s |
| 11 | **KV cache, every 8th layer** | 20,480 | -61,440 | KV cache, 10 layers (step=8). Zone boundaries approximate | 7 of every 8 layers. Cross-zone gradients become blocky. Can't distinguish individual layer behavior | **37%** | 6-10s |
| 12 | **KV cache, 2 layers** | 4,096 | -16,384 | One early, one late layer sample | Almost all spatial structure. Can distinguish "early vs late" but nothing about the 78 layers in between | **28%** | 5-8s |
| 13 | **KV cache, single layer** | 2,048 | -2,048 | 1,024 K values + 1,024 V values from one layer | All depth information. A single snapshot of one layer out of 80 | **22%** | 5-7s |
| 14 | **JSON response: all scalars** | 1,920 | -128 | 24 summary statistics × 80 layers. Means, entropies, norms, cosines, sparsities, spectral features — the sufficient statistics | All raw tensor values. Individual element distributions. Head-level granularity. But summary stats capture the distributional shape efficiently | **35%** | — |
| 15 | **After Rust merge** | 1,600 | -320 | 20 fields × 80 layers. Current stored representation | `max_entropy`, `recency_ratio`, `mean_activation`, `gate_entropy` — 4 free fields discarded at merge | **33%** | — |
| 16 | **Zone signal profiles** | 180 | -1,420 | 18 signals × 5 zones × (mean, std). Zone-level distributional character | Individual layer identity. Layer 42 vs layer 43 is gone — only "what does the ACh zone look like" remains | **25%** | — |
| 17 | **Per-turn aggregates** | 19 | -161 | 7 forward-pass aggregates + 5 zone means + 5 core signals + 2 DA values | All spatial structure. Zone differences invisible. One number per signal for the whole 80-layer stack | **15%** | — |
| 18 | **DA sources** | 9 | -10 | 9 normalized composites: kv_activity, novelty, coherence, attention_focus, structural_drift, gate_selectivity, decision_depth, entropy_slope, spectral_complexity | Individual signal identity. Only interpretable composites remain | **10%** | — |
| 19 | **Current DA formula** | 3 | -6 | quality, novelty, coherence | 6 DA sources: focus, drift, selectivity, depth, slope, complexity. Two-thirds of the learning indicators | **5%** | — |
| 20 | **DA score** | 1 | -2 | A single scalar: did learning happen? | All dimensionality. Can't distinguish *how* or *where* learning occurred. Binary-ish threshold signal | **2%** | — |

---

## Key Observations

### The Two Cliffs

The cascade has two sharp information cliffs:

1. **Level 7: Dropping entropy lens** (-17 percentage points). The entropy profile is the single most informative depth signal — it tells you WHERE in the 80-layer stack the model narrows from uncertainty to commitment. No other signal captures this. Losing it is like removing the depth gauge from a submarine.

2. **Level 9: Dropping attention** (-12 percentage points from level 8). Without attention entropy, you only know activation magnitudes, not how they're being used. It's the difference between knowing a muscle is flexing and knowing what it's reaching for.

### The Compression Paradox (Level 14)

Level 14 (1,920 JSON scalars) retains **more information** than Level 13 (2,048 raw KV values from a single layer). This is because:

- 1,920 scalars = summary statistics of ALL 9 signal types across ALL 80 layers
- 2,048 values = raw K and V tensors from ONE layer of ONE signal type

Summary statistics of diverse signals beat raw values of a narrow slice. The compression ratio is 14,915:1 but the information ratio is only ~2.9:1. This is the power of choosing the right summary statistics.

### Where We Are vs Where We Could Be

| Pipeline Stage | Current | Redesign (Tier A-F) | Delta |
|---------------|---------|--------------------:|------:|
| Per-layer stored | 1,600 | 2,000 | +400 (free — already extracted) |
| Zone profiles | 0 | 180 | +180 (computed from stored data) |
| Cross-layer profiles | 2 | 16 | +14 |
| Signal composites | 0 | 10 | +10 |
| DA sources | 3 | 9 | +6 |
| **Total per turn** | **1,619** | **2,216** | **+597 (+37%)** |

The redesign recovers information we already extract and throw away. Zero additional GPU cost.

### The 6-Minute Question

At Research level (Level 1), a single prompt takes ~6 minutes and reads 28.6M values. At Standard (Level 6), it takes ~60 seconds and reads 12.4M. The ratio is 6:1 in time but only 2.3:1 in data volume — because 76% of the Research-level time is spent on the unembedding matrix multiplies for logit lens and entropy lens.

If entropy lens is essential (Level 7 is a cliff), but logit lens is expendable (Level 2 loses only 5%), then Standard level (which includes entropy lens but not logit lens) is the optimal operating point for most sessions.

---

## The Full Compression Pipeline

```
141,000,000,000  FLOPs per token (forward pass compute)
     14,728,448  observable activation values produced (S=1 decode)
     28,636,160  values read by signal extraction (1.95x — lens signals create new values)
          1,920  scalars in server JSON response
          1,600  scalars stored after Rust merge (4 dropped per layer)
            180  zone × signal profile values (Tier B, not yet implemented)
             19  per-turn aggregate values
              9  DA sources (expanded, not yet implemented)
              3  current DA formula inputs
              1  DA score
```

Each line is a compression of the line above. The total pipeline compression from FLOPs to DA is **141 billion : 1**.

---

## Methodology

Information retention percentages are estimates, not Shannon-theoretic calculations. They reflect:

1. **Unique contribution**: What questions become unanswerable when this signal is removed?
2. **Correlation structure**: Signals that are highly correlated with remaining signals contribute less unique information when dropped.
3. **Sufficient statistics**: Mean, variance, and entropy of a distribution capture 60-80% of its information content for most practical questions about neural network behavior.
4. **Spatial structure value**: Knowing layer-by-layer behavior is more valuable than knowing the global mean, because the zone model (GLU→GABA→ACh→NE→DA) assigns different functional roles to different depth regions.

The estimates are conservative — actual information retention may be higher at the summary statistic levels, because neural network activations have significant internal redundancy that summary statistics exploit.

---

*Derived from [SIGNAL_LEVELS.md](SIGNAL_LEVELS.md) and live capture data (2026-02-25).*
*GH200 server: 198.51.100.1:8000, Llama 3.3 70B Q4_K_M, socratic-kv-signals fork.*
