# Real KV Cache Signal Flow

```
┌─────────────────────────────────────────────────────────────────────────┐
│                          USER SENDS PROMPT                               │
│                      "Explain wave propagation"                          │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                    send_prompt() Command                                 │
│  Location: src-tauri/src/commands/mod.rs (or signals_integration.rs)   │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
                    ┌────────────────┐
                    │ MLX Running?   │
                    └───────┬────────┘
                            │
                ┌───────────┴───────────┐
                │ YES                   │ NO
                ▼                       ▼
┌──────────────────────────────┐  ┌──────────────────────┐
│  MLX chat_complete_with_kv() │  │  send_prompt_mock()  │
│  Location: src/mlx.rs        │  │  Returns mock data   │
└──────────┬───────────────────┘  └──────────────────────┘
           │
           ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                         MLX SERVER (HTTP)                                │
│  POST /v1/chat/completions                                              │
│  Body: { "messages": [...], "return_kv_cache": true }                   │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                      MLX GENERATION + KV EXTRACTION                      │
│  1. Run Llama-3.2-1B-Instruct-4bit                                      │
│  2. Extract KV cache from 80 layers                                     │
│  3. Return: { "text": "...", "kv_cache": { ... } }                      │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                  ChatCompletionWithKV Response                           │
│  {                                                                       │
│    text: "Wave propagation...",                                         │
│    kv_cache: {                                                           │
│      keys: [ [f32; seq*64*128], ... ],  // 80 layers                   │
│      values: [ [f32; seq*64*128], ... ]                                 │
│    },                                                                    │
│    num_heads: 64,                                                        │
│    head_dim: 128                                                         │
│  }                                                                       │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│          extract_kv_cache_from_mlx() → KVCache                          │
│  Location: src/signals.rs                                               │
│  Parses nested arrays into structured KVCache                           │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│          compute_layer_signals(&KVCache) → Vec<LayerSignals>            │
│  Location: src/signals.rs                                               │
│                                                                          │
│  For each layer (0-79):                                                 │
│    • mean_abs_k: mean(|keys|)                                           │
│    • mean_abs_v: mean(|values|)                                         │
│    • max_abs: max(|keys|, |values|)                                     │
│    • sparsity: fraction near zero                                       │
│    • std_dev: activation variance                                       │
│                                                                          │
│  Result: [                                                               │
│    LayerSignals { layer: 0, mean_abs_v: 0.23, ... },                   │
│    LayerSignals { layer: 1, mean_abs_v: 0.25, ... },                   │
│    ...                                                                   │
│    LayerSignals { layer: 79, mean_abs_v: 1.47, ... }  ← Late layers!   │
│  ]                                                                       │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│    compute_zone_signals(&[LayerSignals], prev) → ZoneSignals           │
│  Location: src/signals.rs                                               │
│                                                                          │
│  V8 NEUROTRANSMITTER ZONE MAPPING:                                      │
│                                                                          │
│  ┌─────────────────────────────────────────────────────────────┐        │
│  │ GLU (layers 0-10):   sum(mean_abs[0:10])        = 2.3      │        │
│  │ GABA (layers 10-20): delta(mean_abs[10:20])     = -0.15 ✓  │        │
│  │ ACh (layers 20-50):  1 - avg_sparsity[20:50]    = 0.72     │        │
│  │ NE (layers 50-70):   max(mean_abs[50:70])       = 1.23     │        │
│  │ DA (layers 70-80):   delta(mean_abs[70:80])     = +0.31    │        │
│  └─────────────────────────────────────────────────────────────┘        │
│                                                                          │
│  GABA negative = CONSOLIDATING ← Good!                                  │
│  DA positive = IMPROVING ← Learning!                                    │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│       zone_to_neurotransmitter(&ZoneSignals) → NeurotransmitterSignals │
│  Location: src/signals.rs                                               │
│                                                                          │
│  Convert V8 zones to legacy format:                                     │
│    • glutamate: normalize(glu, 0-10)                                    │
│    • gaba: normalize(|gaba|, 0-1)  // Abs for display                  │
│    • dopamine: normalize(da.max(0), 0-1)                                │
│    • ne: normalize(ne, 0-5)                                             │
│    • ach: ach (already 0-1)                                             │
│    • serotonin: 1 / (1 + |gaba|)  // Stability                         │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                    Compute Layer Distribution                            │
│  Location: send_prompt()                                                │
│                                                                          │
│  Total = sum(mean_abs_v[0:79])                                          │
│  Percentages = [ (layer_i / total) * 100 for all layers ]              │
│                                                                          │
│  Result: [ 0.8%, 0.9%, ..., 2.1%, 2.3%, 2.4% ]                         │
│          └─ Early layers      └─ LATE LAYERS (70-80) ──┘               │
│                                                                          │
│  Top 10: [(79, 2.4%), (78, 2.3%), ..., (70, 2.0%)]                     │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                       Save to Database                                   │
│  Location: src/db/mod.rs                                                │
│                                                                          │
│  TurnSignals {                                                           │
│    turn_idx: 5,                                                          │
│    gaba_mean: 0.15,      // From zone.gaba (abs)                        │
│    dopamine_peak: 0.31,  // From zone.da                                │
│    ne_mean: 1.23,        // From zone.ne                                │
│    ach_peak: 0.72,       // From zone.ach                               │
│    glutamate_mean: 0.23, // From zone.glu / 10                          │
│    serotonin_score: 0.87,// Stability                                   │
│    consolidation_weight: 1.0  // GABA negative → full weight            │
│  }                                                                       │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                    Return to Frontend                                    │
│  GenerationResponse {                                                    │
│    turn_idx: 5,                                                          │
│    response: "Wave propagation...",                                     │
│    signals: AggregatedSignals { ... },                                  │
│    layer_distribution: LayerDistribution { ... },                       │
│    token_signals: [NeurotransmitterSignals { ... }, ...]               │
│  }                                                                       │
└────────────────────────────┬────────────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                        FRONTEND DISPLAY                                  │
│                                                                          │
│  SignalMonitor.svelte:                                                   │
│    ┌──────────────────────────────────────────────────────────────┐     │
│    │ Oscilloscope View:                                           │     │
│    │  DA: ████████████░░░░░░░░░ (spike at insight)               │     │
│    │  GABA: ░░░░░░░░░░░░░░░░░ (low = consolidating) ✓            │     │
│    │  NE: ████████████████░░░░ (high = focused)                  │     │
│    │  ACh: ███████████░░░░░░░ (retrieval active)                 │     │
│    │  GLU: ████████░░░░░░░░░ (encoding)                          │     │
│    │  5HT: ████████████████░░ (stable)                           │     │
│    └──────────────────────────────────────────────────────────────┘     │
│                                                                          │
│  LayerHeatmap.svelte:                                                    │
│    ┌──────────────────────────────────────────────────────────────┐     │
│    │ 80-Layer Distribution:                                       │     │
│    │  L1-10:  ░░░░░░░░░░ (0.8% each - GLU zone)                  │     │
│    │  L11-20: ░░░░░░░░░░ (1.0% each - GABA zone)                 │     │
│    │  L21-50: ░░░░░░░░░░ (1.2% each - ACh zone)                  │     │
│    │  L51-70: █░░░░░░░░░ (1.5% each - NE zone)                   │     │
│    │  L71-80: █████████░ (2.2% each - DA zone) ← Concentrated!   │     │
│    │                                                               │     │
│    │  Top 10: L79 L78 L77 L76 L75 L74 L73 L72 L71 L70            │     │
│    └──────────────────────────────────────────────────────────────┘     │
└─────────────────────────────────────────────────────────────────────────┘

NOTES:
• Real data shows late-layer concentration (research validated)
• GABA negative delta = concept solidifying (V8 gate)
• DA positive delta = improvement (reward signal)
• All signals now computed from actual KV cache, not mock random data
• Falls back to mock if MLX not running or KV extraction fails
```

## Per-Head Granularity (Future)

```
compute_per_head_signals(&KVCache) → 5120 signals (80 layers × 64 heads)

LayerHeatmap.svelte could show:
┌─────────────────────────────────────────────────────────────────────┐
│ Head Activity (64 heads × 80 layers):                               │
│                                                                      │
│ L79: ███████████████████████████████░░░░░░░░░░░ (heads 40-55 fire) │
│ L78: ████████████████████████░░░░░░░░░░░░░░░░░ (heads 35-50 fire) │
│ L77: ████████████████████░░░░░░░░░░░░░░░░░░░░░ (heads 30-45 fire) │
│ ...                                                                  │
│ L20: ░░░░░████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░ (sparse)            │
│ L10: ░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░ (very sparse)       │
└─────────────────────────────────────────────────────────────────────┘

Enables:
• V8_EXP_2: Compare per-head (5120) vs per-layer (80) credit assignment
• Identify which specific heads learn which concepts
• More precise LoRA updates (weight per head, not per layer)
```
