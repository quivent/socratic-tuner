# Signal Extraction Levels

Five preset levels control which signals the inference server extracts during generation. Higher levels extract more data but take longer.

## Level Comparison

| Level | KV Cache | Logprobs | Attention | Residual | Gate | RMS | Q-Proj | Entropy Lens | Spectral | Logit Lens |
|-------|----------|----------|-----------|----------|------|-----|--------|-------------|----------|------------|
| **Minimal** | - | - | - | - | - | - | - | - | - | - |
| **Light** | yes | - | - | - | - | - | - | - | - | - |
| **Standard** | yes | top-5 | yes | yes | - | - | - | yes | - | - |
| **Full** | yes | top-10 | yes | yes | yes | yes | yes | yes | yes | - |
| **Research** | yes | top-10 | yes | yes | yes | yes | yes | yes | yes | yes |

## Timing Estimates

Measured on Llama 3.3 70B (Q4\_K\_M) on NVIDIA GH200 480GB, `--flash-attn off`, context 131072, parallel 2. Prompt ~50 tokens, response ~200 tokens.

| Level | Inference Time | Per-Turn Packet | 20-Turn Session |
|-------|---------------|----------------|-----------------|
| **Minimal** | 5-8 s | ~3 KB | ~60 KB |
| **Light** | 10-15 s | ~18 KB | ~360 KB |
| **Standard** | 45-75 s | ~35 KB | ~700 KB |
| **Full** | 90-120 s | ~50 KB | ~1 MB |
| **Research** | 120-180 s | ~56 KB | ~1.1 MB |

## Packet Size Breakdown (Standard Level)

Each turn saved as JSON contains:

| Component | Size | Notes |
|-----------|------|-------|
| `prompt` | ~50-500 B | User's question |
| `response` | ~1-5 KB | Model's response text |
| `signals` | ~400 B | 12 aggregate values + 5-zone summary |
| `layer_stats` | ~32 KB | 80 layers x 13 fields (Standard) |
| `metadata` | ~60 B | da, da\_z, elapsed, timestamp, tps, turn\_idx |
| **Total** | **~35 KB** | |

At Full/Research level, `layer_stats` grows to ~46-52 KB (19-21 fields per layer).

## Signal Cost Breakdown

What each extraction costs in time:

| Signal | Time Cost | What It Measures |
|--------|-----------|-----------------|
| Text generation | 5-8 s | Baseline prefill + decode |
| KV cache stats | 3-5 s | K/V tensor norms, sparsity (80 layers) |
| Logprobs | 1-2 s | Top-k token probabilities |
| Attention entropy | 10-15 s | Attention distribution entropy (requires `--flash-attn off`) |
| Residual norms | 3-5 s | Residual stream magnitude and cosine similarity |
| Entropy lens | 5-10 s | Per-layer entropy of logit distribution |
| Gate sparsity | 2-3 s | MLP gating activation sparsity |
| RMS norm scale | 1-2 s | LayerNorm scaling factors |
| Q-proj / Q-K cosine | 3-5 s | Query projection norm, query-key alignment |
| Spectral (FFT) | 5-8 s | Radix-2 FFT on 8192-dim residual vectors |
| Logit lens | 15-30 s | Full unembedding matrix multiply per layer |

## Forward Pass Compute Budget

Llama 3.3 70B executes ~140 billion floating-point operations per token. The standard approximation is 2N FLOPs/token where N = parameter count; for 70.6B parameters that gives ~141B FLOPs.

### Per-Layer Breakdown (80 layers)

| Component | Dimensions | FLOPs/token |
|-----------|-----------|-------------|
| Q projection | 8192 x 8192 | 134M |
| K projection (GQA, 8 heads) | 8192 x 1024 | 16.8M |
| V projection (GQA, 8 heads) | 8192 x 1024 | 16.8M |
| Output projection | 8192 x 8192 | 134M |
| FFN gate (SwiGLU) | 8192 x 28672 | 470M |
| FFN up | 8192 x 28672 | 470M |
| FFN down | 28672 x 8192 | 470M |
| **Per-layer total** | | **~1.71B** |

### Full Model

| Component | FLOPs/token |
|-----------|-------------|
| 80 layers x 1.71B | ~137B |
| LM head (8192 x 128256) | ~2.1B |
| **Grand total** | **~139B** |

This is the baseline compute for text generation alone. Signal extraction adds overhead on top: reading KV tensors, computing entropy over attention distributions, running FFT on residual vectors, and (at Research level) multiplying through the unembedding matrix at every layer.

The GQA (Grouped Query Attention) architecture is visible in the K/V projections: 8 KV heads vs 64 Q heads, so K and V projections are 8x smaller than Q. This is why K tensor statistics are naturally noisier per-head than Q statistics in our signal extraction.

### Observable Activations: The Measurement Surface

**14,718,208 + 10,240S** data points per token, where S = sequence length.

At decode (S=1): **14,728,448**. At typical context (S=2,048): **35,689,408**.

Those ~140B FLOPs are multiply-accumulate operations that collapse into far fewer output values. A matrix multiply [M x K] x [K x N] performs 2MKN FLOPs but produces only M x N results. The total number of intermediate activation values — the things we can actually observe — is:

**Per layer (fixed-size tensors):**

| Tensor | Shape | Values |
|--------|-------|--------|
| RMS norm (pre-attn) | [8192] | 8,192 |
| Q projection | [64 heads x 128] | 8,192 |
| K projection | [8 heads x 128] | 1,024 |
| V projection | [8 heads x 128] | 1,024 |
| Attention output (W x V) | [64 x 128] | 8,192 |
| Output projection | [8192] | 8,192 |
| Residual (post-attn) | [8192] | 8,192 |
| RMS norm (pre-FFN) | [8192] | 8,192 |
| Gate projection | [28672] | 28,672 |
| Up projection | [28672] | 28,672 |
| SiLU(gate) | [28672] | 28,672 |
| Gate x Up | [28672] | 28,672 |
| Down projection | [8192] | 8,192 |
| Residual (post-FFN) | [8192] | 8,192 |
| **Per-layer fixed** | | **182,272** |

**Per layer (sequence-length-dependent):**

| Tensor | Shape | Values |
|--------|-------|--------|
| Attention logits (QK^T/sqrt(d)) | [64 heads x S] | 64S |
| Attention weights (softmax) | [64 heads x S] | 64S |
| **Per-layer variable** | | **128S** |

**Full model total:** `80 x (182,272 + 128S) + 8,192 + 128,256`

| Scenario | Seq Length | Total Activations | Ratio (FLOPs:Values) |
|----------|-----------|-------------------|---------------------|
| Single decode step | S = 1 | **14.7M** | 9,500 : 1 |
| Short context | S = 512 | **20.0M** | 7,000 : 1 |
| Typical prompt | S = 2,048 | **35.7M** | 3,900 : 1 |
| Long context | S = 8,192 | **98.6M** | 1,400 : 1 |
| Max context (131K) | S = 131,072 | **1.36B** | 103 : 1 |

At max context, the attention weight matrices alone contain 1.3B values — nearly 10x the fixed activations.

### Per-Signal Extraction: Exact Data Point Accounting

Each of our 9 signal extraction modifications reads raw tensor data from GPU memory, applies a reduction, and returns a fixed number of scalars per layer in the JSON response. All counts are **per layer** unless noted.

#### 1. KV Cache (`layer_stats`) — enabled at Light+

| | |
|---|---|
| **GPU read** | K tensor: [8 heads x 128 dim x S] = **1,024S** values |
| | V tensor: [8 heads x 128 dim x S] = **1,024S** values |
| **Total read** | **2,048S per layer** |
| **Reduction** | mean(\|K\|), mean(\|V\|), max(\|K,V\|), std(K,V), count(\|x\|<eps)/total |
| **Server returns** | 5 scalars: `mean_abs_k`, `mean_abs_v`, `max_abs`, `std_dev`, `sparsity` |
| **Rust stores** | 6 fields: mean, max, mean\_abs\_k, mean\_abs\_v, std\_dev, sparsity |

#### 2. Attention Entropy (`attention_stats`) — enabled at Standard+

| | |
|---|---|
| **GPU read** | Attention weights (kq\_soft\_max): [64 heads x S] = **64S** values |
| **Total read** | **64S per layer** |
| **Reduction** | Per-head Shannon entropy: -sum(p log p); mean and max across 64 heads; sum of last 10% positions |
| **Server returns** | 3 scalars: `mean_entropy`, `max_entropy`, `recency_ratio` |
| **Rust stores** | 1 field: attn\_entropy (from mean\_entropy). max\_entropy and recency\_ratio dropped at merge |

#### 3. Residual Stream (`residual_stats`) — enabled at Standard+

| | |
|---|---|
| **GPU read** | Current residual: [8192] = **8,192** values |
| | Previous layer residual: [8192] = **8,192** values |
| **Total read** | **16,384 per layer** |
| **Reduction** | L2 norm: sqrt(sum(x^2)); cosine similarity: dot(prev,curr) / (norm(prev) * norm(curr)) |
| **Server returns** | 2 scalars: `activation_norm`, `cosine_sim` |
| **Rust stores** | 2 fields: residual\_norm, residual\_cosine |

#### 4. MLP Gate (`gate_stats`) — enabled at Full+

| | |
|---|---|
| **GPU read** | Gate activations after SiLU: [28672] = **28,672** values |
| **Total read** | **28,672 per layer** |
| **Reduction** | count(\|silu(gate)\| < 0.01) / total; mean(\|silu(gate)\|); Shannon entropy of 20-bin histogram |
| **Server returns** | 3 scalars: `sparsity`, `mean_activation`, `gate_entropy` |
| **Rust stores** | 1 field: gate\_sparsity (from sparsity). mean\_activation and gate\_entropy dropped at merge |

#### 5. RMS Norm (`rmsnorm_stats`) — enabled at Full+

| | |
|---|---|
| **GPU read** | Pre-attention norm input: [8192] = **8,192** values |
| | Pre-FFN norm input: [8192] = **8,192** values |
| **Total read** | **16,384 per layer** |
| **Reduction** | RMS: sqrt(mean(x^2)) for each |
| **Server returns** | 2 scalars: `rms_pre_attn`, `rms_pre_ffn` |
| **Rust stores** | 1 field: rms\_scale = (rms\_pre\_attn + rms\_pre\_ffn) / 2. Two values averaged into one |

#### 6. Q Projection (`q_proj_stats`) — enabled at Full+

| | |
|---|---|
| **GPU read** | Q vectors: [64 heads x 128 dim] = **8,192** values |
| | K vectors: [8 heads x 128 dim] = **1,024** values |
| **Total read** | **9,216 per layer** |
| **Reduction** | mean(L2 norm per head); GQA-aware cosine sim: mean(dot(q,k) / (norm(q) * norm(k))) across head groups |
| **Server returns** | 2 scalars: `q_norm`, `q_k_cosine` |
| **Rust stores** | 2 fields: q\_proj\_norm, q\_k\_cosine |

#### 7. Logit Lens (`logit_lens_stats`) — enabled at Research only

| | |
|---|---|
| **GPU read** | Residual at layer: [8192] = **8,192** values |
| **Computed** | residual x unembedding matrix [8192 x 128256] = **128,256** logit values |
| **Total read + computed** | **136,448 per layer** (plus weight matrix access) |
| **Additional FLOPs** | 8,192 x 128,256 x 2 = **2.1B per layer** |
| **Reduction** | argmax(softmax(logits)); softmax(logits)[argmax] |
| **Server returns** | 2 scalars: `top_token`, `top_confidence` |
| **Rust stores** | 2 fields: logit\_top\_token (i32), logit\_confidence |

#### 8. Entropy Lens (`entropy_lens_stats`) — enabled at Standard+

| | |
|---|---|
| **GPU read** | Residual at layer: [8192] = **8,192** values |
| **Computed** | residual x unembedding matrix = **128,256** logit values (shared with logit lens if both enabled) |
| **Total read + computed** | **136,448 per layer** |
| **Additional FLOPs** | **2.1B per layer** (shared with logit lens if both enabled) |
| **Reduction** | Shannon entropy: -sum(p log p) where p = softmax(logits); layer-to-layer derivative |
| **Server returns** | 2 scalars: `entropy`, `entropy_derivative` |
| **Rust stores** | 2 fields: entropy\_lens, entropy\_lens\_deriv |

#### 9. Spectral Analysis (`spectral_stats`) — enabled at Full+

| | |
|---|---|
| **GPU read** | Residual at layer: [8192] = **8,192** values |
| **Computed** | Radix-2 FFT -> [4096] magnitude bins = **4,096** values |
| **Total read + computed** | **12,288 per layer** |
| **Reduction** | Centroid: sum(freq \* mag) / sum(mag); bandwidth: weighted std around centroid; rolloff: freq at 85% cumulative energy |
| **Server returns** | 3 scalars: `centroid`, `bandwidth`, `rolloff` |
| **Rust stores** | 3 fields: spectral\_centroid, spectral\_bandwidth, spectral\_rolloff |

### Aggregate Totals

**Server sends per layer** (Research level, all 9 types):

| Signal Type | Scalars Returned | Enabled At |
|-------------|-----------------|------------|
| KV Cache | 5 | Light+ |
| Attention | 3 | Standard+ |
| Residual | 2 | Standard+ |
| Gate | 3 | Full+ |
| RMS Norm | 2 | Full+ |
| Q Projection | 2 | Full+ |
| Logit Lens | 2 | Research |
| Entropy Lens | 2 | Standard+ |
| Spectral | 3 | Full+ |
| **Total per layer** | **24** | |

**x 80 layers = 1,920 scalars in JSON response**

**Rust stores per layer** (after merge, some fields dropped or averaged):

| Signal Type | Fields Stored | Dropped |
|-------------|--------------|---------|
| KV Cache | 6 (mean, max, mean\_abs\_k, mean\_abs\_v, std\_dev, sparsity) | — |
| Attention | 1 (attn\_entropy) | max\_entropy, recency\_ratio |
| Residual | 2 (residual\_norm, residual\_cosine) | — |
| Gate | 1 (gate\_sparsity) | mean\_activation, gate\_entropy |
| RMS Norm | 1 (rms\_scale = avg of 2) | individual pre\_attn/pre\_ffn |
| Q Projection | 2 (q\_proj\_norm, q\_k\_cosine) | — |
| Logit Lens | 2 (logit\_confidence, logit\_top\_token) | — |
| Entropy Lens | 2 (entropy\_lens, entropy\_lens\_deriv) | — |
| Spectral | 3 (spectral\_centroid/bandwidth/rolloff) | — |
| **Total per layer** | **20** | **4 dropped** |

**x 80 layers = 1,600 scalars stored** (+ zone string and head\_count metadata per layer)

**Rust then aggregates 1,600 per-layer scalars into 7 per-turn values:**

| Aggregate | Computation | Source |
|-----------|------------|--------|
| attn\_entropy | mean across 80 layers | attn\_entropy |
| attn\_recency | (placeholder, not yet computed) | — |
| residual\_drift | 1 - mean(cosine\_sim) across 80 layers | residual\_cosine |
| gate\_sparsity | mean across 80 layers | gate\_sparsity |
| decision\_depth | first layer with confidence > 0.5, normalized [0,1] | logit\_confidence |
| entropy\_profile\_slope | linear regression slope of entropy vs layer | entropy\_lens |
| spectral\_complexity | mean(centroid \* bandwidth) across 80 layers | spectral\_centroid, spectral\_bandwidth |

**Total per turn stored in TtTurnData:**
- 1,600 per-layer scalars (80 x 20 numeric fields)
- 5 zone summary values
- 5 core aggregates (quality, novelty, coherence, entropy, confidence)
- 7 forward-pass aggregates (above)
- 2 DA values (da, da\_z)
- **= 1,619 data points per turn**

### GPU Read Volume (what the extraction actually touches)

Per layer at Research level:

| Signal | Fixed | Variable (x S) |
|--------|-------|----------------|
| KV Cache | — | 2,048S |
| Attention | — | 64S |
| Residual | 16,384 | — |
| Gate | 28,672 | — |
| RMS Norm | 16,384 | — |
| Q Projection | 9,216 | — |
| Logit Lens | 136,448 | — |
| Entropy Lens | 136,448 | — |
| Spectral | 12,288 | — |
| **Per-layer total** | **355,840** | **2,112S** |

Note: Entropy Lens and Logit Lens share the unembedding multiply when both enabled; counted separately here as worst case.

**Full extraction (80 layers + LM head output):**

`80 x (355,840 + 2,112S) + 128,256` = **28,595,456 + 168,960S**

| Seq Length | Values Read | Scalars Stored | Compression |
|-----------|------------|---------------|-------------|
| S = 1 (decode) | **28.8M** | 1,619 | 17,760 : 1 |
| S = 512 | **115.1M** | 1,619 | 71,100 : 1 |
| S = 2,048 | **374.7M** | 1,619 | 231,400 : 1 |
| S = 131,072 (max ctx) | **22.2B** | 1,619 | 13,700,000 : 1 |

### The Compression Pipeline

```
~140B FLOPs per token (forward pass compute)
  → 14.7M activation values produced (decode)
  → 28.8M values read by extraction (1.96x — extra unembedding multiplies)
  → 1,920 scalars returned in JSON (9 signal arrays x 80 layers)
  → 1,600 per-layer scalars stored (4 dropped per layer at merge)
  → 19 per-turn aggregates + DA
  → 1 DA score
```

At Research level the extraction adds ~168B additional FLOPs (80 unembedding multiplies at 2.1B each), roughly doubling the base forward pass compute budget. When entropy lens and logit lens share the unembedding multiply, actual overhead is ~84B additional FLOPs.

## Data Capture by Level

Each level reads an increasing fraction of the **14,728,448** observable activation values produced by a single forward pass (at decode, S=1). Some levels also compute additional derived values (unembedding multiplies for lens signals, FFT for spectral).

### GPU Values Read per Level (at decode S=1)

| Level | GPU Values Read | % of Observable (14.7M) | Stored | Compression |
|-------|----------------|------------------------|--------|-------------|
| **Minimal** | 0 | 0% | 7 | text-only |
| **Light** | 163,840 | 1.1% | 492 | 333 : 1 |
| **Standard** | 12,395,520 | 84.2% | 895 | 13,849 : 1 |
| **Full** | 17,720,320 | 120.3% | 1,457 | 12,162 : 1 |
| **Research** | 28,764,416 | 195.3% | 1,619 | 17,766 : 1 |

> Full and Research exceed 100% of native observable activations because entropy lens and logit lens **create** 128,256 new values per layer via unembedding matrix multiply. These computed values don't exist in the forward pass — the extraction generates them to measure predictive confidence.

### Category Read Volume (GPU values x 80 layers, at S=1)

| Category | Per-Layer Read | Total Read (x80) | Stored | Enabled At |
|----------|---------------|-------------------|--------|------------|
| KV Cache | 2,048 | 163,840 | 480 | Light+ |
| Attention | 64 | 5,120 | 80 | Standard+ |
| Residual | 16,384 | 1,310,720 | 160 | Standard+ |
| Entropy Lens | 136,448 | 10,915,840 | 160 | Standard+ |
| MLP / Gate | 28,672 | 2,293,760 | 80 | Full+ |
| RMS Norm | 16,384 | 1,310,720 | 80 | Full+ |
| Q Projection | 9,216 | 737,280 | 160 | Full+ |
| Spectral | 12,288 | 983,040 | 240 | Full+ |
| Logit Lens | 136,448 | 10,915,840 | 160 | Research |
| **Total** | **357,952** | **28,636,160** | **1,600** | |
| + Aggregates | — | — | 19 | varies |
| **Grand total** | | **28,764,416** | **1,619** | |

### What Each Category Reads vs Stores

| Category | Read | Stored | Ratio | What's Lost |
|----------|------|--------|-------|-------------|
| KV Cache | 163,840 | 480 | 341:1 | Individual K/V element values → 6 summary statistics per layer |
| Attention | 5,120 | 80 | 64:1 | Per-head attention distributions → 1 mean entropy per layer |
| Residual | 1,310,720 | 160 | 8,192:1 | Full 8192-dim vectors → 2 scalars (norm, cosine) per layer |
| Entropy Lens | 10,915,840 | 160 | 68,224:1 | 128K logit values → 2 scalars (entropy, derivative) per layer |
| Gate | 2,293,760 | 80 | 28,672:1 | 28672-dim gate vector → 1 sparsity fraction per layer |
| RMS Norm | 1,310,720 | 80 | 16,384:1 | Two 8192-dim norm inputs → 1 averaged RMS scale per layer |
| Q Projection | 737,280 | 160 | 4,608:1 | Q+K projections → 2 scalars (norm, Q-K cosine) per layer |
| Spectral | 983,040 | 240 | 4,096:1 | 8192 residual + 4096 FFT bins → 3 spectral features per layer |
| Logit Lens | 10,915,840 | 160 | 68,224:1 | 128K logit values → 2 scalars (top token, confidence) per layer |

## Pipeline Redesign: Intermediate Representations

### The Problem

The current pipeline has a catastrophic information bottleneck between per-layer data and DA:

```
CURRENT:  28.8M GPU reads → 1,920 JSON → 1,600 stored → 5 zone means → 3 sources → 1 DA
                                            ↑ drop 320     ↑ use only 1       ↑ identity
                                                             of 20 fields       quality = da
```

Four specific destructions:

1. **Merge drops 320 scalars**: `max_entropy`, `recency_ratio`, `mean_activation`, `gate_entropy` — computed on GPU, sent in JSON, thrown away at Rust merge. These are FREE data.

2. **Zone aggregation uses only `ls.mean`**: `zone_mean_from_layers()` computes mean of the KV cache `mean` field (1 of 20 fields per layer). The other 19 fields — attention entropy, residual cosine, gate sparsity, all spectral data, both lens signals — are stored per-layer but **never zone-aggregated**. We have zone-level spatial structure for all 9 signal types but only examine 1.

3. **Forward-pass aggregates erase spatial structure**: `aggregate_forward_pass()` computes mean of each signal across ALL 80 layers. High attention entropy in the DA zone (layers 70-80) is averaged together with low entropy in GLU (layers 0-10). The zone boundaries — the central organizing principle of the neurotransmitter model — are completely ignored during forward-pass aggregation.

4. **DA formula ignores most signals**: `compute_da_raw()` = mean of `ls.mean` for layers 70-80. `quality = da` (literally identical). The 7 forward-pass aggregates (`attn_entropy`, `residual_drift`, `gate_sparsity`, `decision_depth`, `entropy_profile_slope`, `spectral_complexity`) are computed and stored in `TtTurnSignals` but DON'T feed into the primary DA formula. They sit orphaned.

### Redesigned Pipeline

```
PROPOSED:

  28.8M GPU reads
    ↓ server-side reduction (9 categories × 80 layers)
  1,920 per-layer scalars (JSON response)
    ↓ stop dropping — preserve all 24 server fields
  1,920 per-layer scalars stored [Tier A: Per-Layer Matrix]
    ↓ zone-aggregate ALL 20 signal types (not just mean)
  180 per-zone signal profiles [Tier B: Zone × Signal Matrix]
    ↓ compute cross-layer profile statistics
  16 signal profiles [Tier C: Layer Profiles]
    ↓ combine signals into interpretable composites
  10 signal composites [Tier D: Composites]
    ↓ expand from 3 to 9 independent sources
  9 DA sources [Tier E: Sources]
    ↓ weighted combination
  1 DA score [Tier F: Learning Signal]
```

### Tier A: Per-Layer Matrix (1,920 scalars — was 1,600)

Stop dropping 4 fields per layer at merge. Keep everything the server sends:

| Signal Type | Fields Stored | Previously Dropped |
|-------------|--------------|-------------------|
| KV Cache | 6 | — |
| Attention | **3** (was 1) | ~~max\_entropy, recency\_ratio~~ now kept |
| Residual | 2 | — |
| Gate | **3** (was 1) | ~~mean\_activation, gate\_entropy~~ now kept |
| RMS Norm | **2** (was 1) | keep both pre\_attn and pre\_ffn separately |
| Q Projection | 2 | — |
| Logit Lens | 2 | — |
| Entropy Lens | 2 | — |
| Spectral | 3 | — |
| **Total per layer** | **25** (was 20) | **+5 recovered** |

**x 80 layers = 2,000 scalars** (+400 recovered from data we already extract)

### Tier B: Zone Signal Profiles (180 scalars — NEW)

For each of 5 zones, compute mean AND standard deviation of every signal type within that zone's layer range. This is the single most valuable missing intermediate — it answers "what does [signal] look like in [zone]?"

| Signal | GLU (0-10) | GABA (10-20) | ACh (20-50) | NE (50-70) | DA (70-80) |
|--------|-----------|-------------|-------------|-----------|-----------|
| kv\_mean | mean, std | mean, std | mean, std | mean, std | mean, std |
| kv\_abs\_k | mean, std | mean, std | mean, std | mean, std | mean, std |
| kv\_abs\_v | mean, std | mean, std | mean, std | mean, std | mean, std |
| kv\_sparsity | mean, std | mean, std | mean, std | mean, std | mean, std |
| attn\_entropy | mean, std | mean, std | mean, std | mean, std | mean, std |
| attn\_max\_entropy | mean, std | mean, std | mean, std | mean, std | mean, std |
| residual\_norm | mean, std | mean, std | mean, std | mean, std | mean, std |
| residual\_cosine | mean, std | mean, std | mean, std | mean, std | mean, std |
| gate\_sparsity | mean, std | mean, std | mean, std | mean, std | mean, std |
| rms\_pre\_attn | mean, std | mean, std | mean, std | mean, std | mean, std |
| rms\_pre\_ffn | mean, std | mean, std | mean, std | mean, std | mean, std |
| q\_proj\_norm | mean, std | mean, std | mean, std | mean, std | mean, std |
| q\_k\_cosine | mean, std | mean, std | mean, std | mean, std | mean, std |
| logit\_confidence | mean, std | mean, std | mean, std | mean, std | mean, std |
| entropy\_lens | mean, std | mean, std | mean, std | mean, std | mean, std |
| entropy\_deriv | mean, std | mean, std | mean, std | mean, std | mean, std |
| spectral\_centroid | mean, std | mean, std | mean, std | mean, std | mean, std |
| spectral\_bandwidth | mean, std | mean, std | mean, std | mean, std | mean, std |

18 signals × 5 zones × 2 stats = **180 scalars** (1.4 KB)

This matrix lets us ask: "Is attention entropy in the DA zone higher than in GLU? Is residual drift concentrated in NE? Is gate sparsity uniform across zones or stratified?" — questions we cannot answer with current pipeline.

### Tier C: Cross-Layer Profiles (16 scalars — NEW)

Capture the SHAPE of how signals evolve across the full 80-layer depth. These are depth-aware statistics that no per-zone aggregation captures:

| Profile | Computation | Interpretation |
|---------|------------|---------------|
| entropy\_slope | Linear regression of entropy\_lens vs layer | Negative = retrieval, near-zero = reasoning |
| entropy\_curvature | 2nd derivative of entropy profile | Concave up = accelerating narrowing |
| entropy\_inflection | Layer where entropy derivative changes sign | Where the model "commits" to an answer |
| confidence\_slope | Linear regression of logit\_confidence vs layer | How quickly confidence builds |
| confidence\_onset | First layer where confidence > 0.5 | Early = recall, late = synthesis |
| residual\_drift\_slope | Trend of 1-cosine across layers | Accelerating drift = deep transformation |
| residual\_max\_layer | Layer with largest representation shift | Where the model changes its mind most |
| attn\_entropy\_trend | Linear regression of attn\_entropy vs layer | Focusing or defocusing with depth |
| gate\_sparsity\_trend | Linear regression of gate\_sparsity vs layer | MLP selectivity pattern |
| spectral\_centroid\_drift | Change in spectral centroid from layer 0 to 79 | Frequency content evolution |
| kv\_energy\_trend | Trend of (mean\_abs\_k + mean\_abs\_v) across layers | KV cache utilization pattern |
| zone\_gradient\_0 | Signal discontinuity at GLU→GABA boundary (layer 10) | Zone transition sharpness |
| zone\_gradient\_1 | Signal discontinuity at GABA→ACh boundary (layer 20) | |
| zone\_gradient\_2 | Signal discontinuity at ACh→NE boundary (layer 50) | |
| zone\_gradient\_3 | Signal discontinuity at NE→DA boundary (layer 70) | |
| depth\_asymmetry | Skewness of mean signal across layers | Early-heavy vs late-heavy processing |

**16 scalars** (128 bytes)

### Tier D: Signal Composites (10 scalars — NEW)

Interpretable cross-signal combinations. Each answers a specific question about the forward pass:

| Composite | Formula | Question Answered |
|-----------|---------|------------------|
| **information\_gain** | \|entropy\_slope\| × confidence\_delay | How much did the model learn in this pass? |
| **attention\_focus** | mean(q\_k\_cosine) / mean(attn\_entropy) | How targeted was the attention? |
| **representation\_stability** | 1 - residual\_drift | How much meaning was preserved through layers? |
| **gate\_selectivity** | mean(gate\_sparsity) × std(gate\_sparsity\_per\_zone) | How selective AND variable was MLP routing? |
| **zone\_stratification** | CV(zone\_kv\_means across 5 zones) | Are zones differentiated or homogeneous? |
| **spectral\_coherence** | mean(centroid) / mean(bandwidth) | Narrow, focused frequency response? |
| **kv\_utilization** | 1 - mean(kv\_sparsity) | How much of KV cache is active? |
| **layer\_consensus** | 1 - var(layer-to-layer cosine similarity) | Do adjacent layers agree? |
| **decision\_confidence\_ratio** | logit\_confidence[79] / logit\_confidence[0] | Final vs initial confidence |
| **novelty\_quality\_product** | novelty × da\_raw | Are novel responses also high-quality? |

**10 scalars** (80 bytes)

### Tier E: DA Sources (9 scalars — expanded from 3)

Currently: `quality` (= da\_raw), `novelty` (entropy CV), `coherence` (ACh zone mean) → DA

Each of these 9 sources is an independently meaningful learning indicator. The current 3 are renamed and joined by 6 new ones. Each is normalized to [0, 1]:

| Source | Current? | Normalization | Interpretation |
|--------|----------|--------------|---------------|
| **kv\_activity** | was quality/da\_raw | raw KV mean, DA zone | Overall KV cache engagement in decision layers |
| **novelty** | existing | CV(token entropy), passthrough | Response unpredictability |
| **coherence** | existing | KV mean, ACh zone (layers 20-50) | Semantic consistency |
| **attention\_focus** | new (from aggregate) | attn\_entropy / 5.0, clamped [0,1] | Attention distribution breadth |
| **structural\_drift** | new (from aggregate) | 1 - mean(cosine\_sim), already [0,1] | Representation transformation depth |
| **gate\_selectivity** | new (from aggregate) | (gate\_sparsity - 0.5) / 0.4, clamped | MLP routing specificity |
| **decision\_depth** | new (from aggregate) | first layer at conf>0.5 / 80, [0,1] | Recall (0) vs reasoning (1) |
| **entropy\_slope** | new (from aggregate) | already computed, normalize by range | Information narrowing rate |
| **spectral\_complexity** | new (from aggregate) | centroid × bandwidth, normalize | Frequency structure richness |

The enhanced DA formula becomes a 9-input weighted sum with configurable weights:

```
DA = w₁·kv_activity + w₂·novelty + w₃·coherence + w₄·attention_focus
   + w₅·structural_drift + w₆·gate_selectivity + w₇·decision_depth
   + w₈·entropy_slope + w₉·spectral_complexity
```

Default weights TBD — the FormulaEditor in the Workbench already supports weight adjustment; extend it from 3 sliders to 9.

### Tier F: DA Score (1 scalar — same)

Weighted combination of 9 sources. Threshold at 0.10. No change to the concept — but now backed by far richer inputs.

### Size Summary

| Tier | Name | Scalars | Bytes | Delta vs Current |
|------|------|---------|-------|-----------------|
| A | Per-Layer Matrix | 2,000 | 16 KB | +400 (recovered) |
| B | Zone × Signal Profiles | 180 | 1.4 KB | +180 (new) |
| C | Cross-Layer Profiles | 16 | 128 B | +16 (new) |
| D | Signal Composites | 10 | 80 B | +10 (new) |
| E | DA Sources | 9 | 72 B | +6 (expanded) |
| F | DA Score | 1 | 8 B | same |
| **Total** | | **2,216** | **~17.7 KB** | **+597 (+37%)** |

Per-turn JSON packet grows from ~56 KB to ~58 KB (the per-layer matrix is 93% of the packet; adding 200 tier B-E scalars is noise).

A 20-turn session goes from ~1.1 MB to ~1.16 MB.

### What Each Tier Enables

| Tier | What you can examine | Example question |
|------|---------------------|-----------------|
| A | Individual layer behavior | "What happened at layer 42 specifically?" |
| B | Zone-level signal patterns | "Is attention entropy higher in DA than GLU?" |
| C | Depth-dependent dynamics | "Where does the model commit to an answer?" |
| D | Cross-signal correlations | "Are focused responses also stable?" |
| E | Independent learning indicators | "Was this turn novel? Deep? Focused?" |
| F | Combined learning signal | "Should we train on this turn?" |

### Implementation Plan

**Phase 1 — Stop dropping data (Tier A)**
- Modify `merge_forward_pass_signals()` in `torch_tuner.rs` to keep max\_entropy, recency\_ratio, mean\_activation, gate\_entropy
- Add 5 fields to `TtLayerStat`: `attn_max_entropy`, `attn_recency`, `gate_mean_activation`, `gate_entropy`, `rms_pre_ffn` (separate from rms\_pre\_attn)

**Phase 2 — Zone signal profiles (Tier B)**
- Add `TtZoneSignalProfile` struct: `HashMap<String, HashMap<String, (f64, f64)>>` (zone → signal → (mean, std))
- Compute in `build_turn_data()` after `merge_forward_pass_signals()`
- Add to `TtTurnSignals` as `zone_profiles: Option<HashMap<String, ZoneProfile>>`

**Phase 3 — Cross-layer profiles (Tier C)**
- Add `TtLayerProfiles` struct with 16 fields
- Compute from the 80-layer matrix using linear regression, argmax, second derivatives
- Already have `entropy_profile_slope` and `decision_depth` — extend to full set

**Phase 4 — Signal composites (Tier D)**
- Add `TtSignalComposites` struct with 10 fields
- Computed from Tiers B and C outputs — pure arithmetic on already-computed values

**Phase 5 — Expanded DA sources (Tier E)**
- Replace current 3-source model with 9-source model
- Extend `DaWeights` from 5 fields to 9
- Wire FormulaEditor to display and adjust all 9 weights

## Key Notes

- **`--flash-attn off` is mandatory** for attention entropy extraction. Flash attention fuses the kq\_soft\_max tensors, making entropy impossible to compute. This flag is the single largest contributor to Standard+ inference time.
- **Logit lens is the most expensive signal** — it requires a full 80-layer x vocab-size matrix multiply. Only enabled at Research level.
- **Light level is recommended** when you only need DA scoring and zone summaries. It runs 3-5x faster than Standard.
- **All levels produce valid DA scores**. Minimal computes DA from logprob-derived metrics only. Light+ adds KV cache statistics to the DA formula.

## Saved Session Format

Sessions are saved as JSON files in `src-tauri/sessions/`:

```
sessions/
  socratic_20260224_163000.json   # manual save
  auto_20260224_161742.json       # auto-save on reset
```

Each file contains:

```json
{
  "session_id": "socratic-abc123def456",
  "model": "Llama-3.3-70B-Instruct-Q4_K_M",
  "threshold": 0.10,
  "num_layers": 80,
  "zones": { "GLU": {"start": 0, "end": 10}, ... },
  "created": "2026-02-24T16:30:00-05:00",
  "turns": [ ... ],
  "summary": {
    "total_turns": 5,
    "avg_da": 0.0234,
    "high_quality_turns": 1,
    "trained": false
  }
}
```
