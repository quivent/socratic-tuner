# Transformer Visuals - Quick Reference Card

## Access
**Location**: Sidebar → Reference → 🔮 Visuals

## Mouse Controls
| Action | Control |
|--------|---------|
| **Rotate** | Left-click + drag |
| **Pan** | Right-click + drag |
| **Zoom** | Scroll wheel |
| **Reset** | "Reset Camera" button |

## 6 Visualizations

### 🔤 Token → Vector Flow
**Shows**: Word → Token ID → Embedding Matrix → Vector (8,192 dims)
**Key Insight**: How discrete words become continuous numbers
**Look For**: Yellow highlighted row = the word's vector

---

### 👁️ Attention (Q, K, V)
**Shows**: Q·K^T → Softmax → Weights·V → Output
**Key Insight**: Attention is just matrix multiplication
**Colors**: Red=Q, Green=K, Blue=V, Orange=Scores, Cyan=Output

---

### 🔗 Grouped Query Attention
**Shows**: 64 Q heads sharing 8 KV heads
**Key Insight**: 8× memory savings with GQA
**Layout**: Inner circle=8 KV, Outer circle=64 Q

---

### 📚 Layer Structure
**Shows**: 80 layers color-coded by neurotransmitter zone
**Key Insight**: Different layers do different jobs
**Zones**:
- Red (0-10): Glutamate (activation)
- Blue (10-20): GABA (inhibition)
- Green (20-50): ACh (learning)
- Orange (50-70): NE (amplification)
- Purple (70-80): Dopamine (output)

---

### 💾 KV Cache Growth
**Shows**: Memory accumulating token-by-token
**Key Insight**: Cache grows linearly with sequence length
**Animated**: Watch green (K) and blue (V) cubes grow
**Stats**: Token count, shape [80, seq, 8, 128], memory (MB)

---

### 🔍 Single Head Detail
**Shows**: One attention head's full computation
**Key Insight**: Q·K scores → weighted sum of V → output
**Layout**:
- Front: Q vector (red bars)
- Middle: K vectors (green) + Attention scores (orange)
- Back: V vectors (blue)
- Right: Output (cyan)

---

## Architecture Info (Llama 3.3 70B)
- **Layers**: 80
- **Q Heads**: 64
- **KV Heads**: 8 (GQA!)
- **Head Dim**: 128
- **Hidden Size**: 8,192 (64 × 128)
- **Vocab Size**: 128,256
- **Max Context**: 131,072 tokens

---

## Learning Path

**Beginners**:
1. Token Flow
2. Single Head Detail
3. Attention Mechanism

**Intermediate**:
1. Attention Mechanism
2. GQA
3. KV Cache

**Advanced**:
1. Single Head Detail (verify understanding)
2. Layers (biological mapping)
3. KV Cache (production memory estimation)

---

## Color Code
- **Red**: Query (Q)
- **Green**: Key (K)
- **Blue**: Value (V)
- **Orange**: Attention scores
- **Purple**: Dopamine zone (L70-80)
- **Cyan**: Outputs

---

## Math Formulas

### Attention
```
Scores = Q @ K^T
Weights = Softmax(Scores)
Output = Weights @ V
```

### KV Cache Memory
```
Size = layers × seq_len × heads × head_dim × 2 × bytes
     = 80 × seq_len × 8 × 128 × 2 × 2 bytes
     = 327,680 bytes per token
     = 320 KB per token
```

### Hidden Size
```
hidden_size = num_heads × head_dim
8,192 = 64 × 128 ✓
```

### GQA Sharing
```
Q_heads / KV_heads = sharing_ratio
64 / 8 = 8:1
```

---

## Tips

**Can't see labels?**
- Zoom in closer
- Check the description overlay (bottom)

**Slow performance?**
- Turn off "Animate"
- Close other apps

**Lost orientation?**
- Click "Reset Camera"

**Want to learn more?**
- Read the description overlay for each concept
- See VISUALS_USER_GUIDE.md for details

---

## Common Questions

**Why 64 Q heads but only 8 KV heads?**
GQA optimization - 8× memory savings!

**What's head_dim vs hidden_size?**
head_dim = 128 (per head)
hidden_size = 8,192 (total = 64 × 128)

**Why does KV cache grow so fast?**
4D tensor: [80 layers, seq_len, 8 heads, 128 dims]
= ~320 KB per token!

**What are neurotransmitter zones?**
Research mapping transformer layers to brain chemistry:
- Glutamate = activation
- GABA = inhibition
- ACh = learning
- NE = amplification
- DA = output

---

**Version**: 1.0
**Component**: TransformerVisuals.svelte
**Updated**: January 17, 2026
