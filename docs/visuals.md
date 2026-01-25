# Transformer Visuals Reference

Access: Sidebar > Reference > Visuals

## Mouse Controls

| Action | Control |
|--------|---------|
| Rotate | Left-click + drag |
| Pan | Right-click + drag |
| Zoom | Scroll wheel |
| Reset | "Reset Camera" button |

## 6 Visualizations

### Token -> Vector Flow
Shows: Word -> Token ID -> Embedding Matrix -> Vector (8,192 dims)
Key insight: How discrete words become continuous numbers

### Attention (Q, K, V)
Shows: Q*K^T -> Softmax -> Weights*V -> Output
Colors: Red=Q, Green=K, Blue=V, Orange=Scores, Cyan=Output

### Grouped Query Attention
Shows: 64 Q heads sharing 8 KV heads
Key insight: 8x memory savings with GQA
Layout: Inner circle=8 KV, Outer circle=64 Q

### Layer Structure
Shows: 80 layers color-coded by neurotransmitter zone
Zones:
- Red (0-10): Glutamate (activation)
- Blue (10-20): GABA (inhibition)
- Green (20-50): ACh (learning)
- Orange (50-70): NE (amplification)
- Purple (70-80): Dopamine (output)

### KV Cache Growth
Shows: Memory accumulating token-by-token
Key insight: Cache grows linearly with sequence length
Stats: Token count, shape [80, seq, 8, 128], memory (MB)

### Single Head Detail
Shows: One attention head's full computation
Layout: Q vector (front) -> K vectors + scores (middle) -> V vectors (back) -> Output (right)

## Architecture (Llama 3.3 70B)

- Layers: 80
- Q Heads: 64
- KV Heads: 8 (GQA)
- Head Dim: 128
- Hidden Size: 8,192 (64 x 128)
- Vocab Size: 128,256
- Max Context: 131,072 tokens

## Math

### Attention
```
Scores = Q @ K^T
Weights = Softmax(Scores)
Output = Weights @ V
```

### KV Cache Memory
```
Size = layers x seq_len x heads x head_dim x 2 x bytes
     = 80 x seq_len x 8 x 128 x 2 x 2 bytes
     = ~320 KB per token
```

### GQA Sharing
```
Q_heads / KV_heads = 64 / 8 = 8:1
```

## Color Code

- Red: Query (Q)
- Green: Key (K)
- Blue: Value (V)
- Orange: Attention scores
- Purple: Dopamine zone (L70-80)
- Cyan: Outputs
