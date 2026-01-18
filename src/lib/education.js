/**
 * Educational Module: Comprehensive Transformer Architecture & Training Guide
 *
 * Visual diagrams and explanations covering:
 * - Core Architecture (Layers, Attention, KV Cache, Parameters)
 * - Tokenization & Embeddings
 * - Position Encoding (RoPE)
 * - Attention Variants (MHA, GQA, MQA, Flash Attention)
 * - Normalization (RMSNorm, LayerNorm)
 * - Activation Functions
 * - Quantization
 * - Speculative Decoding
 * - Sampling Methods
 * - Training Mechanics (LoRA, Gradients, Loss)
 * - MLX / Apple Silicon Optimization
 * - Neurotransmitter Mapping (Research Hypothesis)
 */

// ===========================================================================
// PART 1: CORE DIAGRAMS
// ===========================================================================

export const DIAGRAMS = {

  transformer_overview: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     TRANSFORMER ARCHITECTURE (70B)                          │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   INPUT TOKENS                                                              │
│        │                                                                    │
│        ▼                                                                    │
│   ┌─────────┐                                                               │
│   │ EMBED   │  Vocabulary → Vectors (128,256 tokens → 8192-dim)             │
│   └────┬────┘                                                               │
│        │                                                                    │
│        ▼                                                                    │
│   ╔═════════════════════════════════════════════════════════════════════╗   │
│   ║                      TRANSFORMER BLOCKS                              ║   │
│   ║                         (80 layers)                                  ║   │
│   ║  ┌─────────────────────────────────────────────────────────────┐    ║   │
│   ║  │  Layer 0-9:   Glutamate Zone (raw encoding, +1.6%)          │    ║   │
│   ║  └─────────────────────────────────────────────────────────────┘    ║   │
│   ║  ┌─────────────────────────────────────────────────────────────┐    ║   │
│   ║  │  Layer 10-19: GABA Zone (inhibition, -2.5%)  ◄─ NEGATIVE!   │    ║   │
│   ║  └─────────────────────────────────────────────────────────────┘    ║   │
│   ║  ┌─────────────────────────────────────────────────────────────┐    ║   │
│   ║  │  Layer 20-49: ACh Zone (learning/processing, +26%)          │    ║   │
│   ║  └─────────────────────────────────────────────────────────────┘    ║   │
│   ║  ┌─────────────────────────────────────────────────────────────┐    ║   │
│   ║  │  Layer 50-69: NE Zone (amplification, +38%)                 │    ║   │
│   ║  └─────────────────────────────────────────────────────────────┘    ║   │
│   ║  ┌─────────────────────────────────────────────────────────────┐    ║   │
│   ║  │  Layer 70-79: DA Zone (output, +36%) ◄─ BEHAVIORAL CHANGE   │    ║   │
│   ║  └─────────────────────────────────────────────────────────────┘    ║   │
│   ╚═════════════════════════════════════════════════════════════════════╝   │
│        │                                                                    │
│        ▼                                                                    │
│   ┌─────────┐                                                               │
│   │ OUTPUT  │  Vectors → Vocabulary (predict next token)                    │
│   └─────────┘                                                               │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  attention_mechanism: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     MULTI-HEAD ATTENTION                                    │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   Input: Hidden state (8192 dimensions for 70B)                             │
│                                                                             │
│   ┌───────────────────────────────────────────────────────────────────┐     │
│   │                    QUERY, KEY, VALUE                               │     │
│   │                                                                    │     │
│   │    Q = input × W_q     K = input × W_k     V = input × W_v        │     │
│   │    (what I seek)       (what I offer)      (my content)           │     │
│   │                                                                    │     │
│   └───────────────────────────────────────────────────────────────────┘     │
│                                                                             │
│   Split into 8 KV heads (for 70B):                                          │
│                                                                             │
│   ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐  │
│   │Head 0│ │Head 1│ │Head 2│ │Head 3│ │Head 4│ │Head 5│ │Head 6│ │Head 7│  │
│   │128dim│ │128dim│ │128dim│ │128dim│ │128dim│ │128dim│ │128dim│ │128dim│  │
│   └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘ └──┬───┘  │
│      │        │        │        │        │        │        │        │       │
│      └────────┴────────┴────────┴────────┴────────┴────────┴────────┘       │
│                                   │                                         │
│                                   ▼                                         │
│   ┌───────────────────────────────────────────────────────────────────┐     │
│   │              ATTENTION COMPUTATION                                 │     │
│   │                                                                    │     │
│   │    Attention = softmax(Q × K^T / √d_k) × V                        │     │
│   │                                                                    │     │
│   │    "How much should each past token influence the current one?"   │     │
│   │                                                                    │     │
│   └───────────────────────────────────────────────────────────────────┘     │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  kv_cache: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     KV CACHE - THE MEMORY                                   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   During generation, we cache K and V so we don't recompute them:           │
│                                                                             │
│   CONVERSATION: "The cat sat on the mat. It was"                            │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  KV CACHE STRUCTURE (per layer)                                      │   │
│   │                                                                      │   │
│   │  Token 0: "The"   ──► K₀[128] V₀[128]                               │   │
│   │  Token 1: "cat"   ──► K₁[128] V₁[128]                               │   │
│   │  Token 2: "sat"   ──► K₂[128] V₂[128]                               │   │
│   │  Token 3: "on"    ──► K₃[128] V₃[128]                               │   │
│   │  Token 4: "the"   ──► K₄[128] V₄[128]                               │   │
│   │  Token 5: "mat"   ──► K₅[128] V₅[128]                               │   │
│   │  Token 6: "."     ──► K₆[128] V₆[128]                               │   │
│   │  Token 7: "It"    ──► K₇[128] V₇[128]                               │   │
│   │  Token 8: "was"   ──► K₈[128] V₈[128]  ◄── NEW (only compute this)  │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   MEMORY REQUIREMENTS (70B @ 2K context):                                   │
│                                                                             │
│   Cache Size = layers × heads × head_dim × seq_len × 2 × bytes              │
│              = 80 × 8 × 128 × 2048 × 2 × 2 (fp16)                           │
│              = ~655 MB                                                      │
│                                                                             │
│   ┌────────────┬────────────┬────────────┐                                  │
│   │  Model     │  @ 2K ctx  │  @ 8K ctx  │                                  │
│   ├────────────┼────────────┼────────────┤                                  │
│   │  1B        │  65 MB     │  260 MB    │                                  │
│   │  3B        │  115 MB    │  460 MB    │                                  │
│   │  70B       │  655 MB    │  2.6 GB    │                                  │
│   └────────────┴────────────┴────────────┘                                  │
│                                                                             │
│   KV CACHE IS WHERE SIGNALS LIVE - it's the model's "working memory"        │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  speculative_decoding: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     SPECULATIVE DECODING                                    │
│                  "System 1 drafts, System 2 verifies"                       │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Large models are slow (memory-bound, not compute-bound)          │
│   SOLUTION: Use a small fast model to draft, large model to verify          │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STEP 1: Initial Token                                               │   │
│   │                                                                      │   │
│   │  User: "Explain quantum computing"                                   │   │
│   │            │                                                         │   │
│   │            ▼                                                         │   │
│   │  ┌──────────────┐                                                    │   │
│   │  │  TARGET (70B) │ ──► "Quantum" (first token + hidden state)        │   │
│   │  └──────────────┘                                                    │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                          │                                                  │
│                          ▼                                                  │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STEP 2: Draft Generation (System 1 - Fast, Intuitive)               │   │
│   │                                                                      │   │
│   │  ┌─────────────┐                                                     │   │
│   │  │  DRAFT (1B)  │ ──► "computing" "uses" "qubits" "instead" "of"     │   │
│   │  └─────────────┘      (generates K draft tokens quickly)             │   │
│   │                                                                      │   │
│   │  Time: ~5ms per token × 5 = 25ms                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                          │                                                  │
│                          ▼                                                  │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STEP 3: Verification (System 2 - Slow, Deliberate)                  │   │
│   │                                                                      │   │
│   │  ┌──────────────┐                                                    │   │
│   │  │  TARGET (70B) │ ──► Verify ALL drafts in ONE forward pass         │   │
│   │  └──────────────┘                                                    │   │
│   │                                                                      │   │
│   │  Draft:  "computing" "uses"  "qubits" "instead" "of"                 │   │
│   │  Target: "computing" "uses"  "qubits" "rather"   ✗                   │   │
│   │             ✓          ✓        ✓        ✗                           │   │
│   │                                                                      │   │
│   │  Accept first 3, reject at "instead" (target wanted "rather")        │   │
│   │  Time: ~100ms (same as generating 1 token!)                          │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   SPEEDUP CALCULATION:                                                      │
│                                                                             │
│   Without spec decoding: 5 tokens × 100ms = 500ms                           │
│   With spec decoding:    25ms (draft) + 100ms (verify) = 125ms              │
│   Speedup: 4x (when 3/5 accepted = 60% acceptance rate)                     │
│                                                                             │
│   HYPOTHESIS: Socratic-finetuned draft → better acceptance → more speedup  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  rope_encoding: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     RoPE: ROTARY POSITION EMBEDDING                         │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Transformers have no inherent sense of position                  │
│   "The cat sat on the mat" vs "mat the on sat cat The" look the same!      │
│                                                                             │
│   SOLUTION: Encode position by ROTATING query/key vectors                   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  INTUITION: Each position has a unique rotation angle                │   │
│   │                                                                      │   │
│   │  Position 0:  ──────►    (0° rotation)                               │   │
│   │  Position 1:  ────►      (θ rotation)                                │   │
│   │  Position 2:  ──►        (2θ rotation)                               │   │
│   │  Position 3:  ►          (3θ rotation)                               │   │
│   │       ...                                                            │   │
│   │  Position n:  ◄──        (nθ rotation)                               │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   WHY ROTATION WORKS:                                                       │
│                                                                             │
│   Q_pos_m · K_pos_n = f(m - n)                                              │
│                                                                             │
│   The dot product between rotated Q and K depends ONLY on their             │
│   relative position (m - n), not absolute positions!                        │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  MATHEMATICAL FORM:                                                  │   │
│   │                                                                      │   │
│   │  For each pair of dimensions (2i, 2i+1):                             │   │
│   │                                                                      │   │
│   │  ┌      ┐   ┌                    ┐ ┌      ┐                          │   │
│   │  │ q'₂ᵢ │   │ cos(mθᵢ) -sin(mθᵢ)│ │ q₂ᵢ  │                          │   │
│   │  │      │ = │                    │ │      │                          │   │
│   │  │q'₂ᵢ₊₁│   │ sin(mθᵢ)  cos(mθᵢ)│ │q₂ᵢ₊₁ │                          │   │
│   │  └      ┘   └                    ┘ └      ┘                          │   │
│   │                                                                      │   │
│   │  θᵢ = 10000^(-2i/d)  (different frequency per dimension pair)        │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   BENEFITS OF RoPE:                                                         │
│   • Relative position encoding (generalizes to longer sequences)            │
│   • No learned parameters (pure mathematical transform)                     │
│   • Can extend context with techniques like NTK-aware scaling               │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  sampling_methods: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     SAMPLING METHODS                                        │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   After the model outputs logits, how do we pick the next token?            │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  RAW LOGITS → PROBABILITIES                                          │   │
│   │                                                                      │   │
│   │  logits = [2.1, 1.5, 0.3, -0.5, -1.2, ...]  (128,256 values)         │   │
│   │                     │                                                │   │
│   │                     ▼ softmax                                        │   │
│   │  probs  = [0.35, 0.19, 0.06, 0.03, 0.01, ...] (sum = 1.0)            │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   TEMPERATURE (t)                                                           │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   probs = softmax(logits / t)                                               │
│                                                                             │
│   t = 0.1 (cold):  [0.92, 0.06, 0.01, ...]  ← Very deterministic            │
│   t = 1.0 (normal):[0.35, 0.19, 0.06, ...]  ← Balanced                      │
│   t = 2.0 (hot):   [0.22, 0.18, 0.12, ...]  ← Very random                   │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   TOP-K SAMPLING                                                            │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   Keep only top K tokens, zero out the rest, renormalize                    │
│                                                                             │
│   top_k = 3:  [0.35, 0.19, 0.06, 0, 0, ...]  → [0.58, 0.32, 0.10, 0, ...]   │
│                 ▲     ▲     ▲                                               │
│                 └─────┴─────┴── only these 3 considered                     │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   TOP-P (NUCLEUS) SAMPLING                                                  │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   Keep tokens until cumulative probability exceeds p                        │
│                                                                             │
│   top_p = 0.9:                                                              │
│   Token:    A      B      C      D      E      F    ...                     │
│   Prob:   0.35 + 0.19 + 0.06 + 0.05 + 0.05 + 0.04  ...                     │
│   Cumul:  0.35   0.54   0.60   0.65   0.70   0.74  → 0.90 ← stop here       │
│                                                                             │
│   More adaptive than top-k: uses fewer tokens when confident,               │
│   more tokens when uncertain.                                               │
│                                                                             │
│   ═══════════════════════════════════════════════════════════════════════   │
│   MIN-P SAMPLING (New!)                                                     │
│   ═══════════════════════════════════════════════════════════════════════   │
│                                                                             │
│   Keep tokens with prob >= min_p × max_prob                                 │
│                                                                             │
│   min_p = 0.1, max_prob = 0.35:                                             │
│   Threshold = 0.035                                                         │
│   Keep: [0.35, 0.19, 0.06, 0.05, 0.05, 0.04]  (all >= 0.035)               │
│   Drop: [0.03, 0.02, ...]  (below threshold)                                │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  quantization: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     QUANTIZATION                                            │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: 70B parameters × 2 bytes (FP16) = 140 GB ← Doesn't fit!          │
│   SOLUTION: Use fewer bits per parameter                                    │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  PRECISION LEVELS                                                    │   │
│   │                                                                      │   │
│   │  FP32:  ████████████████████████████████  32 bits  (280 GB for 70B) │   │
│   │  FP16:  ████████████████                  16 bits  (140 GB)          │   │
│   │  INT8:  ████████                           8 bits  (70 GB)           │   │
│   │  INT4:  ████                               4 bits  (35 GB)           │   │
│   │  INT2:  ██                                 2 bits  (17.5 GB)         │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   HOW IT WORKS (INT4 Example):                                              │
│                                                                             │
│   Original FP16: [-0.234, 0.891, -0.012, 0.456, ...]                        │
│                           │                                                 │
│                           ▼ quantize                                        │
│   INT4 (0-15):   [   3,     14,      7,     11,   ...]                      │
│   + Scale:       0.0625                                                     │
│   + Zero point:  8                                                          │
│                                                                             │
│   Reconstruct: (int4 - zero) × scale ≈ original                             │
│                (3 - 8) × 0.0625 = -0.3125 ≈ -0.234                          │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  QUALITY vs SIZE TRADEOFF                                            │   │
│   │                                                                      │   │
│   │  FP16:  ████████████████████  Quality: 100%   Size: 140 GB          │   │
│   │  INT8:  ███████████████████   Quality: ~99%   Size: 70 GB           │   │
│   │  INT4:  █████████████████     Quality: ~95%   Size: 35 GB           │   │
│   │  INT2:  ████████████          Quality: ~80%   Size: 17.5 GB         │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   MLX QUANTIZATION:                                                         │
│   • Group quantization: different scale per group of weights                │
│   • 4-bit is the sweet spot for M4 (fits 70B in 128GB unified memory)       │
│   • Quantize weights, keep activations in higher precision                  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  lora_detailed: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     LoRA: LOW-RANK ADAPTATION                               │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Full finetuning 70B = updating 70 billion parameters             │
│            Needs 100s of GB of optimizer state + gradients                  │
│                                                                             │
│   INSIGHT: Weight updates have low intrinsic rank                           │
│            ΔW can be approximated by A × B where A, B are small             │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  ORIGINAL WEIGHT MATRIX                                              │   │
│   │                                                                      │   │
│   │  W_q: [8192 × 8192] = 67 million parameters (frozen)                 │   │
│   │                                                                      │   │
│   │  ┌──────────────────────────────────────────────────────────────┐    │   │
│   │  │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│    │   │
│   │  │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│    │   │
│   │  │░░░░░░░░░░░░░░░░░░ 67M FROZEN PARAMS ░░░░░░░░░░░░░░░░░░░░░░░░░│    │   │
│   │  │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│    │   │
│   │  │░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│    │   │
│   │  └──────────────────────────────────────────────────────────────┘    │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                              │                                              │
│                              ▼                                              │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  LoRA DECOMPOSITION                                                  │   │
│   │                                                                      │   │
│   │  W_new = W_frozen + α × (A × B)                                      │   │
│   │                                                                      │   │
│   │  ┌────┐         ┌──────────────────────────────────────────────┐     │   │
│   │  │    │    A    │                                              │     │   │
│   │  │    │ [8192   │    B [16 × 8192] = 131K trainable            │     │   │
│   │  │    │  × 16]  │                                              │     │   │
│   │  │    │         └──────────────────────────────────────────────┘     │   │
│   │  │    │  131K                                                        │   │
│   │  │    │trainable                                                     │   │
│   │  │    │         Result: [8192 × 8192] = full-rank update!            │   │
│   │  │    │                                                              │   │
│   │  └────┘                                                              │   │
│   │                                                                      │   │
│   │  Total trainable: 131K + 131K = 262K per layer                       │   │
│   │  vs Original: 67M per layer                                          │   │
│   │  Reduction: 99.6%!                                                   │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   KEY PARAMETERS:                                                           │
│   • rank (r): Size of inner dimension (8, 16, 32, 64)                       │
│   • alpha (α): Scaling factor (usually α = r or 2r)                         │
│   • target_modules: Which weights to adapt (q_proj, v_proj, etc.)          │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  gradient_descent: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     GRADIENT DESCENT & BACKPROPAGATION                      │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   GOAL: Minimize loss by adjusting weights                                  │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  THE LOSS LANDSCAPE                                                  │   │
│   │                                                                      │   │
│   │  Loss                                                                │   │
│   │   ▲                                                                  │   │
│   │   │    ╱╲                                                            │   │
│   │   │   ╱  ╲      ╱╲                                                   │   │
│   │   │  ╱    ╲    ╱  ╲                                                  │   │
│   │   │ ●start ╲  ╱    ╲                                                 │   │
│   │   │  ↘      ╲╱      ╲                                                │   │
│   │   │   ↘              ╲    ╱                                          │   │
│   │   │    ↘→→→→→●        ╲  ╱                                           │   │
│   │   │          minimum   ╲╱                                            │   │
│   │   └───────────────────────────────────────────────────────►          │   │
│   │                                                   Weights            │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   THE GRADIENT tells us which direction is "downhill":                      │
│                                                                             │
│   ∂Loss/∂w = How much loss changes when we nudge weight w                   │
│                                                                             │
│   UPDATE RULE:                                                              │
│   w_new = w_old - learning_rate × gradient                                  │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  BACKPROPAGATION (Chain Rule)                                        │   │
│   │                                                                      │   │
│   │  input → layer1 → layer2 → ... → layer80 → output → loss            │   │
│   │                                                                      │   │
│   │  Forward:  ──────────────────────────────────────────────►           │   │
│   │  Backward: ◄──────────────────────────────────────────────           │   │
│   │                                                                      │   │
│   │  ∂Loss/∂w₁ = ∂Loss/∂out × ∂out/∂layer80 × ... × ∂layer2/∂w₁        │   │
│   │                                                                      │   │
│   │  Each layer passes gradients to the previous layer                   │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   WHY LoRA HELPS:                                                           │
│   • Only compute gradients for A and B (small)                              │
│   • Original weights frozen (no gradient storage needed)                    │
│   • Memory: 70B full ≈ 500GB vs LoRA ≈ 20GB                                │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  mlx_architecture: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     MLX & APPLE SILICON ARCHITECTURE                        │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   TRADITIONAL GPU (NVIDIA):                                                 │
│   ┌────────────────┐         ┌────────────────┐                             │
│   │      CPU       │◄─PCIe──►│      GPU       │                             │
│   │    (32 GB)     │ ~32GB/s │   (80 GB HBM)  │                             │
│   └────────────────┘         └────────────────┘                             │
│                                                                             │
│   Problem: Data must copy between CPU ↔ GPU memory                          │
│                                                                             │
│   APPLE SILICON (M4 Max/Ultra):                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │                    UNIFIED MEMORY (128 GB)                           │   │
│   │   ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────────────────────┐   │   │
│   │   │   CPU   │ │   GPU   │ │  Neural │ │    Shared Memory Pool    │   │   │
│   │   │ Cores   │ │ Cores   │ │ Engine  │ │ (~400 GB/s bandwidth)   │   │   │
│   │   └────┬────┘ └────┬────┘ └────┬────┘ │                         │   │   │
│   │        │           │           │      │  ████████████████████   │   │   │
│   │        └───────────┴───────────┴──────┤  █ Model Weights ████   │   │   │
│   │                                       │  ████████████████████   │   │   │
│   │              ALL ACCESS SAME MEMORY   │  █ KV Cache █████████   │   │   │
│   │              NO COPYING NEEDED!       │  ████████████████████   │   │   │
│   │                                       └─────────────────────────┘   │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   MLX FRAMEWORK ADVANTAGES:                                                 │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  • Lazy evaluation: Build compute graph, execute efficiently        │   │
│   │  • Unified arrays: Same array works on CPU and GPU                  │   │
│   │  • NumPy-like API: Familiar interface                               │   │
│   │  • Metal backend: Optimized for Apple GPU architecture              │   │
│   │  • Quantization: First-class 4-bit support                          │   │
│   │  • LoRA: Native efficient implementation                             │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   70B @ 4-BIT ON M4 MAX (128GB):                                            │
│                                                                             │
│   Model weights:  35 GB                                                     │
│   KV cache (8K):  2.6 GB                                                    │
│   LoRA adapters:  0.5 GB                                                    │
│   Overhead:       5 GB                                                      │
│   ─────────────────────                                                     │
│   Total:          ~43 GB  ← Fits comfortably!                               │
│                                                                             │
│   Remaining:      85 GB for other apps, larger context, etc.                │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  neurotransmitter_mapping: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     NEUROTRANSMITTER → SIGNAL MAPPING                       │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   BIOLOGY                          TRANSFORMER                              │
│   ────────                         ───────────                              │
│                                                                             │
│   ┌─────────────────────┐          ┌─────────────────────────────────┐      │
│   │ GLUTAMATE           │          │ GLUTAMATE (GLU)                  │      │
│   │ Primary excitation  │    ═══►  │ mean(|KV cache values|)          │      │
│   │ "I'm activated"     │          │ Raw firing magnitude              │      │
│   └─────────────────────┘          │ High = lots happening             │      │
│                                    └─────────────────────────────────┘      │
│                                                                             │
│   ┌─────────────────────┐          ┌─────────────────────────────────┐      │
│   │ GABA                │          │ GABA                             │      │
│   │ Primary inhibition  │    ═══►  │ 1.0 / (1.0 + entropy + var)      │      │
│   │ "Calm down"         │          │ Clarity, consolidation STATE     │      │
│   │ Raises threshold    │          │ High = clear signal, not noisy   │      │
│   └─────────────────────┘          └─────────────────────────────────┘      │
│                                                                             │
│   ┌─────────────────────┐          ┌─────────────────────────────────┐      │
│   │ DOPAMINE            │          │ DOPAMINE (DA)                    │      │
│   │ Reward prediction   │    ═══►  │ fire[t] - fire[t-1]              │      │
│   │ "Better than        │          │ Improvement trajectory            │      │
│   │  expected!"         │          │ High = insight, breakthrough      │      │
│   └─────────────────────┘          └─────────────────────────────────┘      │
│                                                                             │
│   ┌─────────────────────┐          ┌─────────────────────────────────┐      │
│   │ NOREPINEPHRINE      │          │ NOREPINEPHRINE (NE)              │      │
│   │ Alertness, focus    │    ═══►  │ |fire - baseline|                │      │
│   │ "Pay attention!"    │          │ Deviation = salience              │      │
│   │ Signal clarity      │          │ High = focused, efficient         │      │
│   └─────────────────────┘          └─────────────────────────────────┘      │
│                                                                             │
│   ┌─────────────────────┐          ┌─────────────────────────────────┐      │
│   │ ACETYLCHOLINE       │          │ ACETYLCHOLINE (ACh)              │      │
│   │ Learning, memory    │    ═══►  │ distant_attention / recent       │      │
│   │ "Remember this"     │          │ Looking at past context          │      │
│   │ Focus consolidation │          │ High = retrieval, learning mode   │      │
│   └─────────────────────┘          └─────────────────────────────────┘      │
│                                                                             │
│   ┌─────────────────────┐          ┌─────────────────────────────────┐      │
│   │ SEROTONIN           │          │ SEROTONIN (5-HT)                 │      │
│   │ Mood, stability     │    ═══►  │ 1.0 / (1.0 + variance(GABA))     │      │
│   │ "Everything is OK"  │          │ Sustained clarity over time       │      │
│   │ Satiation           │          │ High = stable, ready to freeze    │      │
│   └─────────────────────┘          └─────────────────────────────────┘      │
│                                                                             │
│   WARNING: These are ANALOGIES, not proven mappings!                        │
│   See: docs/04-research/MEASUREMENT_CLAIM_GAP_ANALYSIS.md                  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  three_phase_learning: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     THREE-PHASE LEARNING MODEL                              │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PHASE 1: ENCODING                                                         │
│   ─────────────────                                                         │
│   "Input arrives, patterns form in KV cache"                                │
│                                                                             │
│   ┌─────────────────────────────────────────────┐                          │
│   │  ACTIVE:     GLU ⚡  ACh 🧠  NE 🎯           │                          │
│   │  SUPPRESSED: GABA 🌊                         │                          │
│   │                                              │                          │
│   │  User: "What is the relationship between    │                          │
│   │         topology and memory?"                │                          │
│   │              │                               │                          │
│   │              ▼                               │                          │
│   │  [KV CACHE FILLS WITH PATTERNS]             │                          │
│   │  [WEIGHTS ARE PLASTIC]                      │                          │
│   └─────────────────────────────────────────────┘                          │
│                            │                                                │
│                            ▼                                                │
│   PHASE 2: EVALUATION                                                       │
│   ───────────────────                                                       │
│   "Which patterns were improving? Mark them."                               │
│                                                                             │
│   ┌─────────────────────────────────────────────┐                          │
│   │  ACTIVE:     DA ⚡  NE 🎯  5-HT ☯️            │                          │
│   │  NEUTRAL:    GLU ✨  GABA 🌊                 │                          │
│   │                                              │                          │
│   │  [MODEL GENERATES RESPONSE]                 │                          │
│   │              │                               │                          │
│   │              ▼                               │                          │
│   │  "Topology IS memory. The shape encodes..."  │                          │
│   │              │                               │                          │
│   │              ▼                               │                          │
│   │  DA SPIKE DETECTED ──► Mark for retention   │                          │
│   └─────────────────────────────────────────────┘                          │
│                            │                                                │
│                            ▼                                                │
│   PHASE 3: CONSOLIDATION                                                    │
│   ──────────────────────                                                    │
│   "Gate on GABA (clarity), freeze patterns into weights"                    │
│                                                                             │
│   ┌─────────────────────────────────────────────┐                          │
│   │  ACTIVE:     GABA 🌊  5-HT ☯️                │                          │
│   │  SUPPRESSED: GLU ✨                          │                          │
│   │                                              │                          │
│   │  IF GABA > threshold (clarity achieved):    │                          │
│   │              │                               │                          │
│   │              ▼                               │                          │
│   │  [WAVE PROPAGATION]                         │                          │
│   │  [DA-WEIGHTED PATTERNS → LoRA WEIGHTS]      │                          │
│   │  [PLASTICITY DECREASES]                     │                          │
│   └─────────────────────────────────────────────┘                          │
│                                                                             │
│   KEY INSIGHT: Learning during high-GABA = amnesia (benzodiazepine effect)  │
│   GABA is consolidation STATE, not consolidation SIGNAL                     │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  parameters: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     PARAMETERS - THE KNOWLEDGE                              │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   Parameters are the WEIGHTS the model learned during training.             │
│   They don't change during inference (unless we finetune).                  │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  WHERE THE 70B PARAMETERS LIVE                                       │   │
│   │                                                                      │   │
│   │  Embedding:          ~1B params  (vocab × hidden)                    │   │
│   │  Attention (per layer):                                              │   │
│   │    - W_q: 8192 × 8192  = 67M                                        │   │
│   │    - W_k: 8192 × 1024  = 8M   (grouped query attention)             │   │
│   │    - W_v: 8192 × 1024  = 8M                                         │   │
│   │    - W_o: 8192 × 8192  = 67M                                        │   │
│   │  FFN (per layer):                                                    │   │
│   │    - W_gate: 8192 × 28672 = 235M                                    │   │
│   │    - W_up:   8192 × 28672 = 235M                                    │   │
│   │    - W_down: 28672 × 8192 = 235M                                    │   │
│   │  × 80 layers = ~69B params                                          │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  LORA FINETUNING - What We Actually Update                           │   │
│   │                                                                      │   │
│   │  Original:  W (8192 × 8192 = 67M params)                            │   │
│   │                                                                      │   │
│   │  LoRA:      W + A × B                                                │   │
│   │             └─────┬─────┘                                           │   │
│   │                   │                                                  │   │
│   │             A: 8192 × 16   = 131K params  ◄─ TRAINABLE              │   │
│   │             B: 16 × 8192   = 131K params  ◄─ TRAINABLE              │   │
│   │                                                                      │   │
│   │  We update ~0.4% of parameters, preserve 99.6% of knowledge          │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  tokenization: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     VOCABULARY & TOKENIZATION                               │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   Text is converted to tokens (integers) using BPE tokenizer:               │
│                                                                             │
│   "Hello world!"                                                            │
│        │                                                                    │
│        ▼                                                                    │
│   ┌─────────┬─────────┬─────────┬─────────┐                                │
│   │  Hello  │  ␣world │    !    │  <EOS>  │                                │
│   │  15496  │  1917   │   0     │  128009 │                                │
│   └─────────┴─────────┴─────────┴─────────┘                                │
│                                                                             │
│   LLAMA 3 VOCABULARY:                                                       │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  Total tokens:     128,256                                           │   │
│   │                                                                      │   │
│   │  0-127:            ASCII characters                                  │   │
│   │  128-1000:         Common byte pairs                                 │   │
│   │  1000-100000:      Words and subwords                                │   │
│   │  100000-128000:    Special tokens, rare words                        │   │
│   │  128000-128009:    Special tokens (<|begin|>, <|end|>, etc.)        │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   EFFICIENCY MATTERS:                                                       │
│                                                                             │
│   "The quick brown fox"                                                     │
│   └──┬──┘└───┬───┘└──┬──┘└─┬─┘                                             │
│      │       │       │     │                                                │
│      1       1       1     1   = 4 tokens (efficient)                       │
│                                                                             │
│   "Supercalifragilisticexpialidocious"                                      │
│   └──┬──┘└──┬──┘└──┬──┘└──┬──┘└──┬──┘└──┬──┘                              │
│      │      │      │      │      │      │                                   │
│      1      1      1      1      1      1   = 6+ tokens (less common word)  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  model_comparison: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     MODEL SIZE COMPARISON                                   │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   ┌───────────────────────────────────────────────────────────────────┐     │
│   │  LLAMA 3.2 1B          LLAMA 3.2 3B           LLAMA 3.1 70B       │     │
│   │  (September 2024)      (September 2024)       (July 2024)         │     │
│   └───────────────────────────────────────────────────────────────────┘     │
│                                                                             │
│   LAYERS:                                                                   │
│                                                                             │
│   1B:  ████████████████                                    16 layers       │
│                                                                             │
│   3B:  ████████████████████████████                        28 layers       │
│                                                                             │
│   70B: ████████████████████████████████████████████████████████████████    │
│         ████████████████████████████████████████          80 layers       │
│                                                                             │
│   LAYER ZONES (normalized):                                                 │
│                                                                             │
│   1B:   │GLU│GABA│────ACh────│──NE──│─DA─│                                 │
│         0   2   4           10      13   16                                 │
│                                                                             │
│   3B:   │GLU│GABA│────ACh─────│───NE───│─DA─│                              │
│         0   3   7            17       24   28                               │
│                                                                             │
│   70B:  │GLU──│GABA──│───────ACh──────│─────NE─────│──DA──│                │
│         0    10     20               50           70     80                 │
│                                                                             │
│   TRAINING SPEED:                                                           │
│                                                                             │
│   1B:  ═══▶ Seconds     (Fast iteration, hypothesis testing)               │
│   3B:  ═══════▶ 10s     (Balanced speed/capability)                        │
│   70B: ════════════════▶ Minutes  (Full capability)                        │
│                                                                             │
│   SPECULATIVE DECODING:                                                     │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────┐      │
│   │  USER PROMPT                                                     │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  [70B] generates ONE token + hidden state                        │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  [1B] generates 5 DRAFT tokens (fast, intuitive = System 1)      │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  [70B] verifies all 5 in ONE pass (deliberate = System 2)        │      │
│   │       │                                                          │      │
│   │       ▼                                                          │      │
│   │  Accept matching prefix (~60-70% acceptance rate)                │      │
│   └─────────────────────────────────────────────────────────────────┘      │
│                                                                             │
│   HYPOTHESIS: Socratic-finetuned 1B → better drafts → higher acceptance    │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  flash_attention: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     FLASH ATTENTION                                         │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Standard attention is O(n²) in memory                            │
│                                                                             │
│   Standard: Store full n×n attention matrix                                 │
│   8K context → 64M attention weights PER HEAD PER LAYER                     │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  STANDARD ATTENTION                                                  │   │
│   │                                                                      │   │
│   │  1. Compute Q×K^T → [8192, 8192] attention scores                    │   │
│   │  2. Store entire matrix in HBM                                       │   │
│   │  3. Apply softmax                                                    │   │
│   │  4. Multiply by V                                                    │   │
│   │                                                                      │   │
│   │  Memory: O(n²)  ← BOTTLENECK                                         │   │
│   │  HBM reads: Many                                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  FLASH ATTENTION (Tiled, Fused)                                      │   │
│   │                                                                      │   │
│   │  ┌─────┬─────┬─────┬─────┐                                          │   │
│   │  │Tile │Tile │Tile │Tile │  Process in tiles that fit in SRAM       │   │
│   │  │ 0,0 │ 0,1 │ 0,2 │ 0,3 │                                          │   │
│   │  ├─────┼─────┼─────┼─────┤                                          │   │
│   │  │Tile │Tile │Tile │Tile │  Never materialize full matrix           │   │
│   │  │ 1,0 │ 1,1 │ 1,2 │ 1,3 │                                          │   │
│   │  ├─────┼─────┼─────┼─────┤                                          │   │
│   │  │Tile │Tile │Tile │Tile │  Fuse softmax with matmul                 │   │
│   │  │ 2,0 │ 2,1 │ 2,2 │ 2,3 │                                          │   │
│   │  └─────┴─────┴─────┴─────┘                                          │   │
│   │                                                                      │   │
│   │  Memory: O(n)  ← Linear!                                             │   │
│   │  Speedup: 2-4x on GPU                                                │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   KEY INSIGHT: Softmax can be computed incrementally!                       │
│                                                                             │
│   Online softmax: Keep running max and sum, adjust as new tiles arrive     │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  rmsnorm: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     RMSNorm (Root Mean Square Normalization)                │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   PROBLEM: Activations can grow or shrink across layers                     │
│   SOLUTION: Normalize to unit RMS, scale with learned γ                     │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  LAYER NORM (Original Transformers)                                  │   │
│   │                                                                      │   │
│   │  LayerNorm(x) = γ × (x - μ) / √(σ² + ε) + β                         │   │
│   │                                                                      │   │
│   │  • Computes mean (μ) and variance (σ²)                               │   │
│   │  • Centers data (subtract mean)                                      │   │
│   │  • Normalizes (divide by std)                                        │   │
│   │  • Scale (γ) and shift (β) with learned params                       │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  RMSNorm (Llama, Modern LLMs)                                        │   │
│   │                                                                      │   │
│   │  RMSNorm(x) = γ × x / √(mean(x²) + ε)                                │   │
│   │                                                                      │   │
│   │  • Only computes RMS (root mean square)                              │   │
│   │  • NO mean subtraction, NO β                                         │   │
│   │  • Simpler, faster, works just as well                               │   │
│   │                                                                      │   │
│   │  Compute:  RMS = √(Σxᵢ²/n)                                          │   │
│   │  Output:   x̂ᵢ = γᵢ × xᵢ / RMS                                        │   │
│   │                                                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   WHY RMSNorm?                                                              │
│   • 15-20% faster than LayerNorm                                            │
│   • Fewer parameters (no β)                                                 │
│   • Empirically works just as well for LLMs                                 │
│   • Pre-norm architecture: normalize BEFORE attention/FFN                   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`,

  activation_functions: `
┌─────────────────────────────────────────────────────────────────────────────┐
│                     ACTIVATION FUNCTIONS                                    │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│   WHY NONLINEARITY? Without it, deep networks = one linear layer            │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  ReLU (Rectified Linear Unit)                                        │   │
│   │                                                                      │   │
│   │  f(x) = max(0, x)           │       ╱                                │   │
│   │                             │      ╱                                 │   │
│   │  Simple, fast               │     ╱                                  │   │
│   │  Problem: "dying ReLU"      │    ╱                                   │   │
│   │  (negative inputs = 0)      ─────┼─────                              │   │
│   │                                  │                                   │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  GeLU (Gaussian Error Linear Unit)                                   │   │
│   │                                                                      │   │
│   │  f(x) = x × Φ(x)            │       ╱                                │   │
│   │  Φ = Gaussian CDF           │     ─╱                                 │   │
│   │                             │    ╱                                   │   │
│   │  Smooth, differentiable     │  ─╱                                    │   │
│   │  Used in: GPT, BERT         ──┼───                                   │   │
│   │                              ╱│                                      │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
│   ┌─────────────────────────────────────────────────────────────────────┐   │
│   │  SiLU / Swish (Llama uses this!)                                     │   │
│   │                                                                      │   │
│   │  f(x) = x × σ(x)            │       ╱                                │   │
│   │  σ = sigmoid                │     ─╱                                 │   │
│   │                             │   ─╱                                   │   │
│   │  Self-gated, smooth         │  ╱                                     │   │
│   │  Used in: Llama, Mistral    ──┼──                                    │   │
│   │                             ╱ │                                      │   │
│   │  Llama FFN:                ╱  │                                      │   │
│   │  out = SiLU(W_gate × x) × (W_up × x)                                │   │
│   │          ↑                    ↑                                      │   │
│   │       gating              linear                                     │   │
│   └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
`
};

// ===========================================================================
// PART 2: COMPREHENSIVE CONCEPT EXPLANATIONS
// ===========================================================================

export const CONCEPTS = {
  layers: {
    name: 'Transformer Layers',
    shortDescription: 'Stacked processing units that transform input step by step',
    fullDescription: `
Each layer in a transformer performs the same operations:
1. Self-attention: "Which other tokens should I pay attention to?"
2. Feed-forward: "Now that I've gathered info, how do I transform it?"

LAYER STRUCTURE:
Each transformer layer contains:
• Pre-normalization (RMSNorm) - stabilize inputs
• Multi-head self-attention - gather context from other tokens
• Residual connection - add input back to output
• Pre-normalization (RMSNorm) - stabilize again
• Feed-forward network (FFN) - transform each token independently
• Residual connection - add attention output back

WHY RESIDUAL CONNECTIONS?
Without residuals, gradients vanish in deep networks. With residuals,
gradients can flow directly through skip connections. The network
learns to add small refinements to the identity function.

LAYER DEPTH AND ABSTRACTION:
Deeper layers capture more abstract features:
- Early layers (0-20%): syntax, grammar, local patterns
- Middle layers (20-60%): semantics, meaning, concepts
- Late layers (60-100%): task-specific behavior, output formatting

In Llama 3.1 70B, there are 80 layers. Our research suggests different
layers serve neurotransmitter-like functions:
- Layers 0-10: Raw encoding (Glutamate zone) - initial activation
- Layers 10-20: Signal filtering (GABA zone) - shows NEGATIVE delta
- Layers 20-50: Learning/processing (ACh zone) - core reasoning
- Layers 50-70: Amplification (NE zone) - signal strengthening
- Layers 70-80: Output/behavior (DA zone) - 36% of total effect

SCALING CONSIDERATIONS:
More layers = more capacity, but diminishing returns.
1B model: 16 layers (fast, limited reasoning)
3B model: 28 layers (good balance)
70B model: 80 layers (deep reasoning, slow)

The depth allows the model to "think through" complex problems,
with each layer refining the representation.
`,
    diagram: 'transformer_overview'
  },

  attention: {
    name: 'Attention Mechanism',
    shortDescription: 'How the model decides which tokens to focus on',
    fullDescription: `
Attention allows each token to look at all previous tokens and decide
which ones are relevant for predicting the next token.

THE INTUITION:
Imagine reading "The cat sat on the mat. It was..."
To predict what "It" refers to, we need to look back and find "cat".
Attention computes this automatically.

KEY COMPONENTS:
- Query (Q): "What am I looking for?"
- Key (K): "What do I offer?"
- Value (V): "What's my content?"

THE FORMULA:
Attention = softmax(Q × K^T / √d) × V

Step by step:
1. Q × K^T: Compare every query with every key (similarity scores)
2. √d: Scale down to prevent extreme values (d = head dimension)
3. softmax: Convert to probabilities (must sum to 1)
4. × V: Weighted sum of values based on attention weights

MULTI-HEAD ATTENTION:
Instead of one big attention, use multiple "heads" in parallel.
Each head can attend to different aspects:
- Head 1 might track subject-verb agreement
- Head 2 might track pronouns and referents
- Head 3 might track semantic relationships

Llama 3 70B has:
- 64 query heads (grouped into 8 groups)
- 8 key-value heads (shared across groups)
- 128 dimensions per head
- Total: 64 × 128 = 8192 hidden dimension

GROUPED QUERY ATTENTION (GQA):
Standard: Every query head has its own K, V
GQA: Multiple query heads share K, V

Why? Memory efficiency! KV cache is the main memory bottleneck.
8 KV heads instead of 64 = 8x smaller cache.
Quality loss is minimal - different queries can still attend differently.

CAUSAL MASKING:
For language generation, tokens can only attend to earlier tokens.
This is enforced by setting future attention weights to -∞ before softmax.
`,
    diagram: 'attention_mechanism'
  },

  kv_cache: {
    name: 'KV Cache',
    shortDescription: 'Memory that stores Key/Value states for efficient generation',
    fullDescription: `
During autoregressive generation, we predict one token at a time.
Without caching, we'd recompute attention for ALL previous tokens
every time we generate a new token.

THE PROBLEM:
Generate "Hello world, how are you today?"
Token 1 "Hello": Compute attention (1 token)
Token 2 "world": Compute attention (2 tokens) - redo "Hello"!
Token 3 ",": Compute attention (3 tokens) - redo both!
...this is O(n²) computation for n tokens

THE SOLUTION - KV CACHE:
Store the Key and Value vectors for all past tokens.
When generating new tokens, only compute Q, K, V for the NEW token.
Then reuse cached K, V for the attention computation.

With cache:
Token 1: Compute K₁, V₁, store in cache
Token 2: Compute K₂, V₂, attend using [K₁,K₂], [V₁,V₂]
Token 3: Compute K₃, V₃, attend using [K₁,K₂,K₃], [V₁,V₂,V₃]
...this is O(n) computation for n tokens

THIS IS WHERE OUR SIGNALS LIVE.
The KV cache is the model's "working memory" - it contains the
current context in a form the model can attend to.

When we detect "neurotransmitter signals", we're measuring
properties of these cached values:
- Magnitude → Glutamate (raw firing)
- Entropy → GABA (clarity vs confusion)
- Changes → Dopamine (improvement)
- Patterns → NE (focus), ACh (retrieval)

MEMORY REQUIREMENTS:
Cache Size = layers × kv_heads × head_dim × seq_len × 2 × bytes

For 70B at 8K context (fp16):
= 80 × 8 × 128 × 8192 × 2 × 2
= ~2.6 GB just for KV cache!

CACHE EVICTION STRATEGIES:
When context exceeds limit:
- Sliding window: Drop oldest tokens
- Attention sink: Keep first few tokens + recent
- Dynamic: Drop low-attention tokens
`,
    diagram: 'kv_cache'
  },

  speculative_decoding: {
    name: 'Speculative Decoding',
    shortDescription: 'Use fast draft model to speed up generation',
    fullDescription: `
PROBLEM: Large models are slow because they're memory-bound.
A 70B model at 4-bit = 35GB. Each token needs to read all 35GB.
Memory bandwidth (~400 GB/s) limits us to ~11 tokens/second.

KEY INSIGHT: Verification is nearly free!
Verifying 5 tokens takes the same time as generating 1 token.
The model can process them all in a single forward pass.

THE SOLUTION - SPECULATIVE DECODING:
1. Small model (1B) drafts K tokens quickly (~5ms each)
2. Large model (70B) verifies all K in one pass (~100ms)
3. Accept matching prefix, reject from first mismatch

SYSTEM 1 / SYSTEM 2 ANALOGY:
- Draft model = System 1 (fast, intuitive, often right)
- Target model = System 2 (slow, deliberate, authoritative)

The draft model's job isn't to be perfect - just to be right
often enough that we save time overall.

SPEEDUP CALCULATION:
Without spec decoding: K tokens × 100ms = K×100ms
With spec decoding: K×5ms (draft) + 100ms (verify) = K×5+100ms

If acceptance rate is A, expected tokens per round = K × A + 1
Speedup ≈ (K × A + 1) / (K × 5ms/100ms + 1)

At 60% acceptance, 5 draft tokens:
Expected tokens per round = 5 × 0.6 + 1 = 4
Time per round = 25ms + 100ms = 125ms
Effective: 4 tokens / 125ms = 32 tok/s
Baseline: 1 token / 100ms = 10 tok/s
Speedup: 3.2x

SOCRATIC HYPOTHESIS:
A finetuned draft model that "thinks like" the target model
should produce better drafts → higher acceptance → more speedup.

This is why we finetune the 1B on the 70B's behavior patterns.
`,
    diagram: 'speculative_decoding'
  },

  rope: {
    name: 'RoPE Position Encoding',
    shortDescription: 'Encode position by rotating query/key vectors',
    fullDescription: `
PROBLEM: Transformers have no inherent sense of position.
"The cat sat on the mat" looks identical to "mat the on sat cat The"
without position information!

SOLUTIONS EVOLVED:
1. Learned position embeddings (BERT, GPT-2)
   - Add learned vectors for each position
   - Problem: Fixed maximum length

2. Sinusoidal embeddings (original Transformer)
   - Use sin/cos functions at different frequencies
   - Problem: Added to input, not to attention

3. RoPE (Rotary Position Embedding) - Modern approach
   - Rotate Q and K based on position
   - Relative positions encoded in dot product
   - Can extrapolate to longer sequences

HOW ROPE WORKS:
Each dimension pair (2i, 2i+1) is rotated by angle m×θᵢ
where m is the position and θᵢ = 10000^(-2i/d)

The magic: When computing Q·K (dot product):
R(m)q · R(n)k = q·k × cos(m-n) + ...

The attention score depends only on RELATIVE position (m-n),
not absolute positions! This is why it generalizes better.

FREQUENCY INTUITION:
Different dimension pairs rotate at different speeds:
- Low dimensions: slow rotation (capture distant relationships)
- High dimensions: fast rotation (capture local patterns)

Like Fourier analysis, but learned by the model.

EXTENDING CONTEXT:
RoPE can be modified to handle longer sequences:
- NTK-aware scaling: Adjust base frequency
- YaRN: Scale different frequency bands differently
- Dynamic scaling: Adjust based on sequence length

This is how 8K models can be extended to 128K context.
`,
    diagram: 'rope_encoding'
  },

  sampling: {
    name: 'Sampling Methods',
    shortDescription: 'How to pick the next token from probability distribution',
    fullDescription: `
The model outputs logits (raw scores) for all 128K tokens.
How do we choose which token to actually generate?

GREEDY DECODING (temperature = 0):
Always pick the highest probability token.
Pros: Deterministic, fast
Cons: Repetitive, boring, can get stuck in loops

TEMPERATURE SAMPLING:
Divide logits by temperature before softmax.
- T < 1: Sharper distribution (more deterministic)
- T = 1: Original distribution
- T > 1: Flatter distribution (more random)

probs = softmax(logits / temperature)

At T=0.1: The top token dominates
At T=2.0: Even unlikely tokens have a chance

TOP-K SAMPLING:
Keep only the K highest-probability tokens, zero out the rest.
Then sample from the remaining K.

Pros: Prevents completely random outputs
Cons: Fixed K doesn't adapt to confidence

TOP-P (NUCLEUS) SAMPLING:
Keep tokens until cumulative probability exceeds P.
Then sample from this "nucleus" of likely tokens.

If top token has 80% probability and P=0.9:
Only need top 2-3 tokens to exceed 90%.

If top token has 20% probability and P=0.9:
Need many tokens to reach 90%.

This adapts to model confidence - uses fewer tokens when
confident, more when uncertain.

MIN-P SAMPLING:
Keep tokens with probability >= min_p × max_probability.
Relative threshold, not absolute.

If max prob is 0.4 and min_p is 0.1:
Keep all tokens with prob >= 0.04

COMBINING METHODS:
Often use temperature + top_p together:
1. Scale logits by temperature
2. Apply top-p to filter
3. Sample from result

Recommended starting points:
- Creative writing: T=0.8, top_p=0.95
- Code generation: T=0.2, top_p=0.9
- Factual QA: T=0.1, top_p=0.9
`,
    diagram: 'sampling_methods'
  },

  quantization: {
    name: 'Quantization',
    shortDescription: 'Reduce precision to fit large models in memory',
    fullDescription: `
PROBLEM: 70B parameters × 2 bytes (FP16) = 140 GB
Even with 128GB memory, we need room for KV cache, activations, etc.

SOLUTION: Use fewer bits per parameter.

PRECISION LEVELS:
- FP32 (32-bit float): Full precision, 4 bytes each
- FP16 (16-bit float): Half precision, 2 bytes each
- INT8 (8-bit int): 1 byte each, ~1% quality loss
- INT4 (4-bit int): 0.5 bytes each, ~5% quality loss

QUANTIZATION FORMULA:
Original value (float): v
Quantized (int): q = round((v - zero_point) / scale)
Reconstructed: v' = q × scale + zero_point

The scale and zero_point are stored alongside quantized values.

GROUP QUANTIZATION:
Instead of one scale for all weights, use one scale per group
(e.g., every 64 or 128 weights). Better accuracy at small cost.

For 4-bit with group size 64:
- 64 weights × 4 bits = 256 bits = 32 bytes
- Plus 2 bytes for scale (FP16)
- Plus 2 bytes for zero point
- Effective: ~4.5 bits per weight

WHAT TO QUANTIZE:
- Weights: Yes! They're fixed, can quantize once
- KV Cache: Sometimes (saves memory, slight quality loss)
- Activations: Usually keep in FP16 (changes every forward pass)

MLX 4-BIT PERFORMANCE:
70B 4-bit on M4 Max (128GB):
- Model size: ~35 GB
- Inference speed: ~15 tok/s
- Quality: ~95% of FP16

This is the sweet spot for local inference!

QUANTIZATION-AWARE TRAINING (QAT):
Train knowing the model will be quantized.
Simulates quantization during training, so the model
learns weights that quantize well.
Better than post-training quantization (PTQ).
`,
    diagram: 'quantization'
  },

  lora: {
    name: 'LoRA Finetuning',
    shortDescription: 'Efficient finetuning by learning low-rank updates',
    fullDescription: `
PROBLEM: Full finetuning 70B requires:
- 140 GB for weights (FP16)
- 280 GB for gradients
- 140 GB for optimizer state (AdamW)
Total: ~560 GB - doesn't fit anywhere!

KEY INSIGHT (from LoRA paper):
Weight updates during finetuning have low "intrinsic rank".
The change ΔW can be approximated by A × B where A and B are small.

THE LORA METHOD:
Original: out = x × W (W is frozen, never updated)
LoRA:     out = x × W + x × A × B (only A, B are trained)

Matrix sizes:
W: [d × d] = e.g., [8192 × 8192] = 67M params (frozen)
A: [d × r] = e.g., [8192 × 16] = 131K params (trained)
B: [r × d] = e.g., [16 × 8192] = 131K params (trained)

PARAMETER REDUCTION:
Original training: 67M parameters
LoRA training: 262K parameters
Reduction: 99.6%!

KEY HYPERPARAMETERS:
- rank (r): Bottleneck dimension (8, 16, 32, 64)
  Higher = more capacity, more memory
- alpha (α): Scaling factor, usually α = r or 2r
  Final update = (α/r) × A × B
- target_modules: Which layers to adapt
  Common: q_proj, v_proj (attention projections)
  More aggressive: all linear layers

INITIALIZATION:
A: Gaussian initialization
B: Zero initialization
This means LoRA starts as identity (no change to original).

MERGING ADAPTERS:
After training, can merge: W_new = W + (α/r) × A × B
Now runs at full speed with no adapter overhead!

ADAPTER STACKING:
Can load multiple adapters for different tasks.
Blend with weights: out = x × W + w₁×A₁×B₁ + w₂×A₂×B₂

SOCRATIC FINETUNING:
We use LoRA to train on patterns detected during discourse.
DA-weighted updates target specific layer behaviors.
`,
    diagram: 'lora_detailed'
  },

  gradients: {
    name: 'Gradient Descent',
    shortDescription: 'How models learn by following the gradient downhill',
    fullDescription: `
GOAL: Find weights that minimize loss (prediction error).

THE LOSS FUNCTION:
For language models, typically cross-entropy loss:
Loss = -log(probability of correct next token)

If model predicts correct token with 90% probability:
Loss = -log(0.9) = 0.105 (low, good!)

If model predicts correct token with 10% probability:
Loss = -log(0.1) = 2.303 (high, bad!)

THE GRADIENT:
∂Loss/∂w tells us: "If I nudge weight w up a tiny bit,
how much does the loss change?"

- Positive gradient: increasing w increases loss → decrease w
- Negative gradient: increasing w decreases loss → increase w

UPDATE RULE:
w_new = w_old - learning_rate × gradient

The learning rate controls step size:
- Too high: Overshoot, unstable
- Too low: Slow convergence
- Just right: Steady improvement

BACKPROPAGATION:
Compute gradients efficiently using the chain rule.

Forward pass: input → layer1 → layer2 → ... → output → loss
Backward pass: Propagate gradients back through each layer

∂Loss/∂w₁ = ∂Loss/∂out × ∂out/∂layer_n × ... × ∂layer₂/∂w₁

Each layer computes its local gradient and passes it backward.

OPTIMIZER (AdamW):
Simple gradient descent is slow. AdamW improves it:
- Momentum: Average gradients over time (reduces noise)
- Adaptive LR: Different learning rates per parameter
- Weight decay: Regularization to prevent overfitting

LORA GRADIENTS:
Only compute gradients for A and B matrices:
∂Loss/∂A = (∂Loss/∂out) × (x × B^T)
∂Loss/∂B = (A^T × x^T) × (∂Loss/∂out)

Original weights W are frozen - no gradient needed!
This is why LoRA is so memory efficient.
`,
    diagram: 'gradient_descent'
  },

  mlx: {
    name: 'MLX & Apple Silicon',
    shortDescription: 'Apple\'s ML framework optimized for unified memory',
    fullDescription: `
WHY APPLE SILICON FOR LLMs?

Traditional GPU Setup (NVIDIA):
- Separate CPU memory (32-64GB)
- Separate GPU memory (24-80GB HBM)
- PCIe bus between them (~32 GB/s)
- Must copy data between CPU and GPU

Apple Silicon Architecture:
- Unified memory pool (up to 192GB on M2 Ultra)
- CPU, GPU, Neural Engine share same memory
- Memory bandwidth: ~400 GB/s
- No copying needed!

M4 MAX SPECIFICATIONS:
- 40 GPU cores
- 128GB unified memory
- ~400 GB/s memory bandwidth
- 16-core CPU (12 performance + 4 efficiency)

WHY THIS MATTERS FOR LLMs:
LLM inference is memory-bandwidth bound, not compute bound.
Each token generation reads entire model from memory.

70B at 4-bit = 35GB
@ 400 GB/s bandwidth: 35/400 = 87.5ms minimum per token
That's ~11 tokens/second theoretical maximum

In practice, we get ~15 tok/s due to prefetch and caching.

MLX FRAMEWORK FEATURES:
- Lazy evaluation: Build compute graph, execute efficiently
- Unified arrays: Same array works on CPU and GPU
- Automatic differentiation: Gradients computed automatically
- Native quantization: First-class 4-bit, 8-bit support
- LoRA implementation: Efficient adapter training

MEMORY BUDGET (70B on 128GB):
Model weights (4-bit): 35 GB
KV cache (8K context): 2.6 GB
LoRA adapters: 0.5 GB
Gradients + optimizer: 5 GB
Working memory: 5 GB
─────────────────────────
Total: ~48 GB

Remaining: 80 GB for OS, apps, larger context!

This is why M4 Max is ideal for Socratic Tuner:
Can run 70B + train LoRA + visualize signals simultaneously.
`,
    diagram: 'mlx_architecture'
  },

  parameters: {
    name: 'Parameters (Weights)',
    shortDescription: 'The learned knowledge stored in the model',
    fullDescription: `
Parameters are the numbers the model learned during training.
They don't change during inference - the model uses them to
compute outputs, but doesn't modify them.

WHERE PARAMETERS LIVE:

1. EMBEDDING LAYER (~1B params)
Converts token IDs to vectors.
vocab_size × hidden_dim = 128,256 × 8192 = 1.05B

2. ATTENTION (per layer)
- W_q: hidden × hidden = 8192 × 8192 = 67M
- W_k: hidden × kv_dim = 8192 × 1024 = 8M (GQA)
- W_v: hidden × kv_dim = 8192 × 1024 = 8M
- W_o: hidden × hidden = 8192 × 8192 = 67M
Total per layer: ~150M

3. FEED-FORWARD (per layer)
- W_gate: hidden × ffn = 8192 × 28672 = 235M
- W_up: hidden × ffn = 8192 × 28672 = 235M
- W_down: ffn × hidden = 28672 × 8192 = 235M
Total per layer: ~705M

4. LAYER NORMS (per layer)
- 2 × RMSNorm = 2 × 8192 = 16K
Negligible compared to others

TOTAL FOR 70B:
- Embedding: 1B
- 80 layers × (150M + 705M) = 68.4B
- Output projection: 1B
Total: ~70B parameters

WHAT PARAMETERS ENCODE:
- Embeddings: Word meanings, token relationships
- Attention weights: How to find relevant context
- FFN weights: Pattern matching and transformation
- The weights encode "knowledge" learned from training data

FINETUNING CHANGES PARAMETERS:
When we train, we update parameters to change behavior.
- Full finetuning: Update all 70B (requires 500GB+ memory)
- LoRA: Add small matrices, only train those (20GB memory)

The key insight: We can modify behavior by changing
a tiny fraction of parameters (0.1-1%) while keeping
the vast majority frozen.
`,
    diagram: 'parameters'
  },

  vocabulary: {
    name: 'Vocabulary & Tokens',
    shortDescription: 'How text is converted to numbers the model understands',
    fullDescription: `
The model works with tokens (integers), not raw text.
A tokenizer converts text → tokens and back.

BYTE PAIR ENCODING (BPE):
The algorithm behind modern tokenizers:
1. Start with individual bytes as vocabulary
2. Find most common pair of tokens
3. Merge into new token, add to vocabulary
4. Repeat until vocabulary size reached

Example evolution:
"the" → ['t','h','e'] → ['th','e'] → ['the']

LLAMA 3 VOCABULARY:
Total: 128,256 tokens

- 0-255: Single bytes (UTF-8 compatible)
- 256-1000: Common byte pairs
- 1000-100000: Words and subwords
- 100000-128000: Rare words, special tokens
- 128000-128009: Control tokens

SPECIAL TOKENS:
<|begin_of_text|>: Start of sequence
<|end_of_text|>: End of sequence
<|eot_id|>: End of turn (in chat)
<|start_header_id|>: Begin role header
<|end_header_id|>: End role header

EFFICIENCY MATTERS:
Common words = fewer tokens = faster processing

"The quick brown fox" = 4 tokens
- Each common word is a single token

"Supercalifragilisticexpialidocious" = 6+ tokens
- Rare word split into subword units

Technical terms often tokenize poorly:
"PyTorch" might be ['Py', 'Tor', 'ch'] = 3 tokens

UNICODE HANDLING:
BPE operates on bytes, not characters.
This means ANY text can be tokenized:
- Chinese: 汉字 = bytes → tokens
- Emoji: 👍 = bytes → tokens
- Code: symbols handled correctly

TOKENIZATION ARTIFACTS:
Leading space matters: " hello" ≠ "hello"
This is why prompts sometimes need careful formatting.

The tokenizer is a separate model file (tokenizer.json)
that must match the model's training tokenizer.
`,
    diagram: 'tokenization'
  },

  neurotransmitters: {
    name: 'Neurotransmitter Mapping',
    shortDescription: 'Biological analogies for transformer signals',
    fullDescription: `
We hypothesize that transformer activations can be mapped to
neurotransmitter-like signals. THIS IS SPECULATIVE RESEARCH.

GLUTAMATE (GLU): Raw Excitation
Biology: Primary excitatory neurotransmitter
Transformer: mean(|KV cache values|)
Meaning: How much activity is happening
High: Lots of activation, processing many patterns
Low: Quiet, minimal activation

GABA: Inhibition, Clarity
Biology: Raises activation threshold, prevents over-excitation
Transformer: 1.0 / (1.0 + entropy + variance)
Meaning: Signal clarity, NOT the consolidation signal itself
High: Clear, focused signal
Low: Noisy, confused state
WARNING: GABA is consolidation STATE, not TRIGGER

DOPAMINE (DA): Reward, Improvement
Biology: Reward prediction error ("better than expected!")
Transformer: fire[t] - fire[t-1] (change over time)
Meaning: Things are improving
High: Insight detected, breakthrough moment
Low: No improvement or degradation

NOREPINEPHRINE (NE): Focus, Efficiency
Biology: Alertness, signal-to-noise ratio
Transformer: |fire - baseline| (deviation from normal)
Meaning: Paying attention to something specific
High: Focused processing, efficient attention
Low: Diffuse, unfocused state

ACETYLCHOLINE (ACh): Learning, Retrieval
Biology: Memory consolidation, attention modulation
Transformer: distant_attention / recent_attention
Meaning: Looking at past context
High: Retrieval mode, learning active
Low: Present-focused

SEROTONIN (5-HT): Stability
Biology: Mood regulation, satiation
Transformer: 1.0 / (1.0 + variance(GABA over time))
Meaning: Sustained clarity
High: Stable state, ready to consolidate
Low: Fluctuating, unsettled

CRITICAL CAVEAT:
These are ANALOGIES, not proven mappings!
We measure correlations, not causation.
See MEASUREMENT_CLAIM_GAP_ANALYSIS.md for limitations.
`,
    diagram: 'neurotransmitter_mapping'
  },

  three_phase: {
    name: 'Three-Phase Learning',
    shortDescription: 'Encoding → Evaluation → Consolidation cycle',
    fullDescription: `
Our unified theory proposes three phases during learning:

PHASE 1: ENCODING
What happens: Input arrives, patterns form in KV cache
Active signals: GLU (excitation), ACh (learning), NE (focus)
Suppressed: GABA (no inhibition during intake)
Weight state: Plastic, ready to change

The model is "taking in" new information, filling the KV cache
with patterns from the input. Like waking attention in biology.

PHASE 2: EVALUATION
What happens: Model generates response, evaluates quality
Active signals: DA (reward), NE (salience), 5-HT (stability)
Neutral: GLU, GABA

The model is determining which patterns were "good" - which led
to improved predictions. Dopamine marks these moments.

Key insight: The DA spike identifies WHAT to remember,
not WHEN to remember it.

PHASE 3: CONSOLIDATION
What happens: Patterns freeze into weight updates
Active signals: GABA (clarity), 5-HT (stability)
Suppressed: GLU (reduce new input)

IF and only IF GABA exceeds threshold (clarity achieved):
- Wave propagation applies updates
- DA-weighted patterns → LoRA weights
- Plasticity decreases

BENZODIAZEPINE INSIGHT:
Benzos enhance GABA → amnesia during HIGH GABA.
This seems paradoxical if GABA triggers consolidation.

Resolution: GABA is consolidation STATE (clarity achieved),
not consolidation SIGNAL (trigger to consolidate).

Learning DURING high GABA = can't form new memories
High GABA AFTER encoding = consolidation proceeds

TIMING MATTERS:
Encode → Evaluate → Consolidate must happen in order.
GABA must be LOW during encoding (intake new patterns)
GABA must be HIGH during consolidation (freeze patterns)

This is why Socratic dialogue alternates question/answer:
Question = encoding phase
Answer = evaluation phase
Pause = consolidation phase
`,
    diagram: 'three_phase_learning'
  },

  flash_attention: {
    name: 'Flash Attention',
    shortDescription: 'Memory-efficient attention using tiling',
    fullDescription: `
PROBLEM: Standard attention is O(n²) in memory.
8K context = 8K × 8K = 64M attention weights per head per layer.
For 70B with 64 heads × 80 layers = 327 billion attention weights!

MEMORY HIERARCHY:
GPU has fast SRAM (cache, ~20MB) and slow HBM (main memory, 80GB).
Standard attention:
1. Compute full Q×K^T matrix in HBM
2. Load into SRAM for softmax
3. Store result back to HBM
4. Load again for V multiplication

This causes many HBM reads/writes (slow!).

FLASH ATTENTION INSIGHT:
Never materialize the full N×N attention matrix!
Process in tiles that fit in SRAM.

TILED COMPUTATION:
Divide Q, K, V into blocks that fit in fast SRAM.
For each block of Q:
  For each block of K, V:
    Compute partial attention
    Accumulate result using online softmax

ONLINE SOFTMAX TRICK:
Softmax = exp(x - max) / sum(exp(x - max))
Can compute incrementally:
- Track running max
- Track running sum of exp(x - running_max)
- Adjust when new max found

This allows computing exact softmax without storing full matrix.

MEMORY: O(N) instead of O(N²)
SPEEDUP: 2-4x on GPU (fewer HBM accesses)

FLASH ATTENTION 2 IMPROVEMENTS:
- Better parallelism across sequence length
- Reduced non-matmul FLOPs
- Better work partitioning

FLASH ATTENTION 3:
- Uses Tensor Cores more efficiently
- Pipelining between warps
- Even faster on modern GPUs

MLX EQUIVALENT:
MLX uses Metal's SIMD groups similarly.
Automatic fusion of attention operations.
Benefits from unified memory (no CPU-GPU copies).
`,
    diagram: 'flash_attention'
  },

  rmsnorm: {
    name: 'RMSNorm',
    shortDescription: 'Simplified layer normalization for LLMs',
    fullDescription: `
PROBLEM: Activations can explode or vanish across layers.
Without normalization, deep networks become unstable.

LAYER NORM (Original):
LayerNorm(x) = γ × (x - μ) / √(σ² + ε) + β

Steps:
1. Compute mean μ = mean(x)
2. Compute variance σ² = mean((x - μ)²)
3. Center: x - μ
4. Normalize: divide by √(σ² + ε)
5. Scale and shift: γ × normalized + β

RMSNORM (Modern LLMs):
RMSNorm(x) = γ × x / √(mean(x²) + ε)

Differences:
- NO mean subtraction (skip centering)
- NO β (no learned bias)
- Just scale by RMS (root mean square)

WHY SIMPLER IS BETTER:
1. 15-20% faster (fewer operations)
2. Fewer parameters (no β)
3. Works just as well empirically
4. Easier to parallelize

The key insight: For transformers, centering doesn't help much.
The residual connections already provide implicit centering.

PRE-NORM ARCHITECTURE:
Original transformer: post-norm (normalize after sublayer)
Modern LLMs: pre-norm (normalize before sublayer)

Pre-norm block:
1. x₁ = x + Attention(RMSNorm(x))
2. x₂ = x₁ + FFN(RMSNorm(x₁))

Benefits of pre-norm:
- More stable training
- Better gradient flow
- Can train deeper networks

The residual connection happens AFTER normalization,
so the unnormalized residual flows through.

IMPLEMENTATION:
def rmsnorm(x, gamma, eps=1e-5):
    rms = sqrt(mean(x ** 2) + eps)
    return gamma * x / rms

Very simple, very fast!
`,
    diagram: 'rmsnorm'
  },

  activation_functions: {
    name: 'Activation Functions',
    shortDescription: 'Nonlinearities that give networks their power',
    fullDescription: `
WHY NONLINEARITY?
Without activation functions:
layer1(layer2(x)) = W2 × W1 × x = W_combined × x

Any number of linear layers = one linear layer!
Nonlinearity allows networks to learn complex patterns.

RELU (Rectified Linear Unit):
f(x) = max(0, x)

Pros: Simple, fast, no vanishing gradient for x > 0
Cons: "Dying ReLU" - if x < 0 always, gradient = 0

Used in: Early CNNs, older architectures

GELU (Gaussian Error Linear Unit):
f(x) = x × Φ(x) where Φ is Gaussian CDF

Approximation: f(x) ≈ 0.5x(1 + tanh(√(2/π)(x + 0.044715x³)))

Pros: Smooth, differentiable everywhere
Cons: More computation than ReLU

Used in: GPT, BERT, early transformers

SILU / SWISH (Llama's choice):
f(x) = x × σ(x) where σ is sigmoid

Also written: f(x) = x / (1 + exp(-x))

Pros:
- Self-gated (input determines its own gating)
- Smooth, differentiable
- Non-monotonic (small negatives are slightly negative)

Cons: Slightly slower than ReLU

LLAMA FFN STRUCTURE:
output = W_down(SiLU(W_gate(x)) × W_up(x))

The gating structure:
- W_gate generates gating signal
- SiLU activates the gate
- W_up generates content
- Element-wise multiply gates the content
- W_down projects back

This "gated linear unit" (GLU) variant is powerful because
the model learns what information to pass through.

CHOOSING ACTIVATIONS:
- Image models: Often ReLU or variants (fast)
- Language models: Usually SiLU or GELU (quality)
- The specific choice matters less than architecture
`,
    diagram: 'activation_functions'
  },

  model_sizes: {
    name: 'Model Size Comparison',
    shortDescription: 'Compare 1B, 3B, and 70B model characteristics',
    fullDescription: `
MODEL SPECIFICATIONS:

LLAMA 3.2 1B:
- Parameters: 1.24 billion
- Layers: 16
- Hidden dim: 2048
- Attention heads: 32 (query), 8 (KV)
- FFN dim: 8192
- Context: 128K tokens
- Memory (4-bit): ~0.7 GB

LLAMA 3.2 3B:
- Parameters: 3.21 billion
- Layers: 28
- Hidden dim: 3072
- Attention heads: 24 (query), 8 (KV)
- FFN dim: 8192
- Context: 128K tokens
- Memory (4-bit): ~1.8 GB

LLAMA 3.1 70B:
- Parameters: 70.6 billion
- Layers: 80
- Hidden dim: 8192
- Attention heads: 64 (query), 8 (KV)
- FFN dim: 28672
- Context: 128K tokens
- Memory (4-bit): ~35 GB

LAYER ZONE MAPPING:
Normalizing to percentages of depth:

Glutamate zone: 0-12% (raw encoding)
- 1B: layers 0-2
- 3B: layers 0-3
- 70B: layers 0-10

GABA zone: 12-25% (inhibition, filtering)
- 1B: layers 2-4
- 3B: layers 3-7
- 70B: layers 10-20

ACh zone: 25-62% (learning, processing)
- 1B: layers 4-10
- 3B: layers 7-17
- 70B: layers 20-50

NE zone: 62-87% (amplification)
- 1B: layers 10-14
- 3B: layers 17-24
- 70B: layers 50-70

DA zone: 87-100% (output, behavior)
- 1B: layers 14-16
- 3B: layers 24-28
- 70B: layers 70-80

USE CASES:
1B: Fast iteration, drafting, hypothesis testing
3B: Balance of speed and capability
70B: Full reasoning, complex tasks

SPECULATIVE DECODING:
1B drafts for 70B verification
Goal: 1B learns 70B's patterns
Better drafts → higher acceptance → faster overall
`,
    diagram: 'model_comparison'
  }
};

// ===========================================================================
// PART 3: LEARNING PATH AND HELPERS
// ===========================================================================

export const LEARNING_PATH = [
  { concept: 'vocabulary', reason: 'How text becomes numbers' },
  { concept: 'layers', reason: 'How the model processes information' },
  { concept: 'attention', reason: 'How the model focuses on relevant tokens' },
  { concept: 'kv_cache', reason: 'Where signals live (working memory)' },
  { concept: 'parameters', reason: 'What finetuning actually changes' },
  { concept: 'lora', reason: 'How we efficiently finetune' },
  { concept: 'gradients', reason: 'How learning actually works' },
  { concept: 'sampling', reason: 'How tokens are chosen during generation' },
  { concept: 'rope', reason: 'How position is encoded' },
  { concept: 'flash_attention', reason: 'How attention is made efficient' },
  { concept: 'rmsnorm', reason: 'How activations stay stable' },
  { concept: 'activation_functions', reason: 'What gives networks their power' },
  { concept: 'quantization', reason: 'How to fit large models in memory' },
  { concept: 'mlx', reason: 'Apple Silicon architecture and MLX' },
  { concept: 'speculative_decoding', reason: 'How to speed up generation' },
  { concept: 'neurotransmitters', reason: 'Our theoretical framework' },
  { concept: 'three_phase', reason: 'The complete learning model' },
  { concept: 'model_sizes', reason: 'Comparing model capabilities' }
];

/**
 * Get diagram by name
 */
export function getDiagram(name) {
  return DIAGRAMS[name] || '';
}

/**
 * Get concept explanation
 */
export function getConcept(name) {
  return CONCEPTS[name];
}

/**
 * Get all diagram names
 */
export function getDiagramNames() {
  return Object.keys(DIAGRAMS);
}

/**
 * Get all concept names
 */
export function getConceptNames() {
  return Object.keys(CONCEPTS);
}

/**
 * Search concepts by keyword
 */
export function searchConcepts(query) {
  const lowerQuery = query.toLowerCase();
  return Object.entries(CONCEPTS)
    .filter(([key, concept]) =>
      concept.name.toLowerCase().includes(lowerQuery) ||
      concept.shortDescription.toLowerCase().includes(lowerQuery) ||
      concept.fullDescription.toLowerCase().includes(lowerQuery)
    )
    .map(([key]) => key);
}
