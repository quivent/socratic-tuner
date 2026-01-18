# Visuals Tab - Quick Reference

## What You'll See

### 🔤 Token → Vector Flow
```
   "Hello"  ──>  [31373]  ──>  ┌─────────────┐  ──>  ┌─┬─┬─┬─┬─┐
   (word)        (token ID)     │ Embedding   │       │█│ │█│█│ │  (8192 dims)
                                │ Matrix      │       │ │█│ │ │█│
                                │ 128K × 8192 │       │█│█│█│ │ │
                                └─────────────┘       └─┴─┴─┴─┴─┘
                                     (yellow row highlighted)
```

**Key Insight:** One word → One row lookup → 8,192 numbers

---

### 👁️ Attention Mechanism (Q, K, V)
```
   ┌───┐     ┌───┐
   │ Q │  ×  │K^T│  =  ┌─────────┐  softmax  ┌─────────┐     ┌───┐
   │64 │     │ 8 │     │ Scores  │  ──────>  │ Weights │  ×  │ V │  =  Output
   │hds│     │hds│     │ Matrix  │           │ Matrix  │     │ 8 │
   └───┘     └───┘     └─────────┘           └─────────┘     │hds│
                                                               └───┘
```

**Key Insight:** Q·K^T scores → Softmax weights → Weight·V output

---

### 🔗 Grouped Query Attention
```
                    Q Heads (64 total)
              ○ ○ ○ ○ ○ ○ ○ ○ ○ ○ ○ ○
            ○                           ○
          ○        ● ● ● ● ● ● ● ●       ○
         ○          KV Heads (8)          ○
         ○         (Inner Circle)         ○
          ○                              ○
            ○                          ○
              ○ ○ ○ ○ ○ ○ ○ ○ ○ ○ ○ ○

        Each KV head serves 8 Q heads (8:1 ratio)
```

**Key Insight:** 8× memory reduction vs full multi-head attention

---

### 📚 Layer Structure (80 Layers)
```
    Layer 80  ███████████████ Dopamine (Output)
    Layer 70  ███████████████
              ███████████████ NE (Amplification)
    Layer 50  ███████████████
              ███████████████
              ███████████████
              ███████████████ ACh (Learning)
    Layer 20  ███████████████
              ███████████████
    Layer 10  ███████████████ GABA (Inhibition)
              ███████████████ Glutamate (Activation)
    Layer 0   ███████████████

    Zones:
    ▓ Layers 0-10:   Glutamate (Red)      - Raw activation
    ▓ Layers 10-20:  GABA (Blue)          - Inhibition
    ▓ Layers 20-50:  ACh (Green)          - Learning
    ▓ Layers 50-70:  NE (Orange)          - Amplification
    ▓ Layers 70-80:  Dopamine (Magenta)   - Output (36.2% effect)
```

**Key Insight:** Different layers serve different computational purposes

---

### 💾 KV Cache Growth
```
    Token 1:   █ (K)  █ (V)
    Token 2:   █ █    █ █
    Token 3:   █ █ █  █ █ █
    Token 4:   █ █ █ █  █ █ █ █
    ...
    Token 32:  ████████████████████████████████

    Shape: [80 layers × 32 tokens × 8 heads × 128 dim]
    Memory: ~655 MB (at 2K tokens), ~2.6 GB (at 8K tokens)
```

**Key Insight:** Cache grows linearly with tokens, memory cost is significant

---

### 🔍 Single Head Detail
```
    Q Vector (128 dims):
    ┌─┬─┬─┬─┬─┬─┬─┬─┐
    │█│ │█│█│ │█│█│ │  (current position)
    └─┴─┴─┴─┴─┴─┴─┴─┘

    K Vectors (8 positions):
    Pos 0: ┌┬┬┬┬┬┬┬┐
    Pos 1: ┌┬┬┬┬┬┬┬┐
    Pos 2: ┌┬┬┬┬┬┬┬┐
    Pos 3: ┌┬┬┬┬┬┬┬┐  <- Highest score (attending here)
    Pos 4: ┌┬┬┬┬┬┬┬┐
    ...

    Attention Scores (Q·K):
    ▂▄▆█▆▄▂▁  (peak at position 3)

    V Vectors weighted by scores → Output
```

**Key Insight:** Dot product determines "attention" - which positions matter

---

## Control Reference

### Mouse Controls
| Action | Result |
|--------|--------|
| Left Click + Drag | Rotate camera around scene |
| Right Click + Drag | Pan camera (move viewpoint) |
| Scroll Up/Down | Zoom in/out |

### Buttons
| Button | Function |
|--------|----------|
| Concept Buttons | Switch between visualizations |
| Reset Camera | Return to optimal viewpoint |
| Animate Toggle | Enable/disable animations (KV cache) |

---

## Architecture Quick Facts

**Llama 3.3 70B Instruct:**
- **Parameters:** 70 billion
- **Layers:** 80
- **Hidden Size:** 8,192
- **Q Heads:** 64
- **KV Heads:** 8 (GQA)
- **Head Dimension:** 128
- **Vocabulary:** 128,256 tokens
- **Max Sequence:** 131,072 tokens

**Memory at 8K Context:**
- **KV Cache:** ~2.6 GB
- **Model (4-bit):** ~35 GB
- **Total:** ~38 GB

---

## Learning Path

**Beginner (10 minutes):**
1. Token Flow (2 min) - How words become vectors
2. Attention (5 min) - Core mechanism
3. Layers (3 min) - How it stacks

**Intermediate (20 minutes):**
1. GQA (5 min) - Memory optimization
2. KV Cache (10 min) - Inference costs
3. Single Head (5 min) - Vector operations

**Advanced (30 minutes):**
1. All concepts (10 min each)
2. Focus on layer zones
3. Understand neurotransmitter mapping
4. Connect to Socratic finetuning research

---

## Mathematical Formulas

### Attention (per head)
```
Attention(Q, K, V) = softmax(Q·K^T / √d_k) · V

Where:
  Q: [seq_len, d_k]  (d_k = 128 for Llama)
  K: [seq_len, d_k]
  V: [seq_len, d_k]
```

### Memory (KV Cache)
```
Memory = layers × seq_len × kv_heads × head_dim × 2 × bytes_per_param

For Llama 3.3 70B at 8K tokens (FP16):
= 80 × 8192 × 8 × 128 × 2 × 2 bytes
= 2.6 GB
```

### Multi-Head to GQA Reduction
```
Standard Multi-Head: 64 KV heads
GQA: 8 KV heads

Reduction = 64 / 8 = 8× memory savings
```

---

## Color Coding

| Color | Meaning | Used For |
|-------|---------|----------|
| Red | Query / Glutamate | Q matrices, activation layers |
| Green | Key / ACh | K matrices, learning layers |
| Blue | Value / GABA | V matrices, inhibition layers |
| Orange | Scores / NE | Attention scores, amplification |
| Magenta | Weights / Dopamine | Softmax weights, output layers |
| Cyan | Output | Final attention output |
| Yellow | Highlight | Selected rows, emphasis |

---

## Comparison: 1B vs 3B vs 70B

| Feature | 1B | 3B | 70B |
|---------|----|----|-----|
| Layers | 16 | 28 | 80 |
| Hidden Size | 2048 | 3072 | 8192 |
| KV Heads | 8 | 8 | 8 |
| Q Heads | 32 | 32 | 64 |
| GABA Zone | 2 layers | 4 layers | 10 layers |
| KV Cache (8K) | 260 MB | 460 MB | 2.6 GB |

**Insight:** Larger models have:
- More layers (more computation depth)
- Wider hidden states (more features)
- Better zone differentiation (GABA: 2→4→10 layers)

---

## Navigation

To access Visuals tab:
1. Open Socratic Tuner app
2. Look in sidebar under **Reference** section
3. Click **🔮 Visuals**
4. Select a concept from the left panel
5. Interact with 3D visualization

---

**Pro Tip:** Start with Token Flow, then move clockwise through concepts. Each builds on the previous one's intuition.
