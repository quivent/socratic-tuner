# Transformer Visuals - User Guide

## Quick Start

1. **Open the Visuals tab**: Click the 🔮 icon in the sidebar under "Reference"
2. **Select a concept**: Click any of the 6 concept buttons in the left panel
3. **Interact with the 3D view**:
   - **Rotate**: Left-click and drag
   - **Pan**: Right-click and drag
   - **Zoom**: Scroll wheel
4. **Read the description**: Check the overlay at the bottom for explanations

## The 6 Visualizations

### 🔤 Token → Vector Flow
**Purpose**: Understand how words become numbers

**What you'll see**:
- A word ("Hello") on the left
- Its token ID (31373)
- The embedding matrix (128K vocab × 8K dimensions)
- A highlighted row showing the lookup
- The final vector (8,192 numbers)

**Key insight**: Every word in your vocabulary maps to a unique vector of numbers. This is how language becomes math.

**Look for**: The yellow highlighted row in the embedding matrix - this is the specific vector that represents "Hello"

---

### 👁️ Attention Mechanism (Q, K, V)
**Purpose**: Understand how attention works mathematically

**What you'll see**:
- Red box (Q - Query): "What am I looking for?"
- Green box (K - Key): "What information is available?"
- Blue box (V - Value): "What information do I retrieve?"
- Orange matrix: Attention scores (Q @ K^T)
- Purple matrix: Normalized weights (Softmax)
- Cyan box: Final output (Weights @ V)

**Key insight**: Attention is just matrix multiplication. Q asks questions, K provides keys, V holds values. The scores tell you what to pay attention to.

**Math flow**:
1. Multiply Q × K^T → get scores
2. Apply softmax → get weights (sum to 1.0)
3. Multiply weights × V → get output

---

### 🔗 Grouped Query Attention (GQA)
**Purpose**: See how Llama saves memory with GQA

**What you'll see**:
- Inner circle: 8 large green spheres (KV heads)
- Outer circle: 64 small red spheres (Q heads)
- Lines connecting Q heads to their KV head

**Key insight**: Instead of having 64 separate KV heads (expensive!), we share 8 KV heads among 64 Q heads. This reduces memory by 8× with minimal quality loss.

**Math**: 64 Q heads ÷ 8 KV heads = 8 Q heads per KV head

**Why this matters**: This is why Llama 3.3 70B can run on consumer hardware. Without GQA, the KV cache would be 8× larger!

---

### 📚 Layer Structure (80 layers)
**Purpose**: See the full transformer stack and neurotransmitter zones

**What you'll see**:
- 80 horizontal boxes stacked vertically
- Color-coded by neurotransmitter zone:
  - **Red (L0-10)**: Glutamate - Raw activation
  - **Blue (L10-20)**: GABA - Inhibition/sharpening
  - **Green (L20-50)**: Acetylcholine - Learning
  - **Orange (L50-70)**: Norepinephrine - Amplification
  - **Purple (L70-80)**: Dopamine - Output formation

**Key insight**: Different layers do different jobs. Early layers activate features, middle layers learn patterns, late layers form the output.

**Research finding**: In Llama 3.3 70B, layers 70-80 (dopamine zone) contain 36.2% of all behavioral changes during finetuning!

**Camera tip**: Zoom out to see the full stack, zoom in to examine individual layers

---

### 💾 KV Cache Growth
**Purpose**: Watch memory grow as the model processes tokens

**What you'll see**:
- Green cubes: K (Key) cache growing
- Blue cubes: V (Value) cache growing
- Animation shows cache building token by token
- Live stats: token count, shape, memory usage

**Key insight**: The KV cache stores past keys and values so you don't recompute them. But it grows linearly with sequence length!

**Math**: Cache size = layers × seq_len × heads × head_dim × 2 (K+V) × bytes_per_value

**Watch the memory counter**: At 32 tokens with 8 layers shown, you're already using megabytes. Imagine this at 128K tokens across all 80 layers!

**Why this matters**: Understanding KV cache growth is crucial for:
- Choosing context lengths
- Estimating memory requirements
- Optimizing batch sizes

---

### 🔍 Single Head Detail
**Purpose**: Zoom into one attention head to see the computation

**What you'll see**:
- **Front left**: Q vector (128 dimensions, showing 16 samples)
- **Middle**: K vectors for 8 sequence positions
- **Center**: Attention score bars (heights show Q·K dot products)
- **Middle back**: V vectors for 8 sequence positions
- **Right**: Output vector (weighted sum of V vectors)

**Key insight**: Each head computes its own attention independently. The Q vector is compared (dot product) against all K vectors to get scores. High scores mean "pay attention here". These scores weight the V vectors to produce output.

**Example**: If position 3 has the highest attention score (tallest orange bar), the output will mostly come from V[3].

**Math details**:
- Dot product Q·K tells you similarity
- Softmax converts similarities to probabilities
- Weighted sum of V vectors based on probabilities
- Output is the "attended" representation

---

## Understanding the Architecture Info

In the left panel, you'll see Llama 3.3 70B specs:

- **Layers**: 80 transformer blocks
- **Q Heads**: 64 query heads per layer
- **KV Heads**: 8 key-value heads (GQA!)
- **Head Dim**: 128 numbers per head
- **Hidden Size**: 8,192 total dimensions (64 heads × 128 dims)

**Quick math check**: 64 Q heads × 128 dim = 8,192 hidden size ✓

## Tips for Learning

### For Complete Beginners
1. Start with **Token → Vector Flow** to understand embeddings
2. Move to **Single Head Detail** to see attention in action
3. Then **Attention Mechanism** to see the full Q/K/V pipeline
4. Finally **GQA** and **Layers** to understand the architecture

### For Intermediate Users
1. **Attention Mechanism** shows the math clearly
2. **GQA** explains the memory optimization
3. **KV Cache** shows why memory matters
4. **Layers** maps to the neurotransmitter research

### For Advanced Users
1. Use **Single Head Detail** to verify your understanding of attention
2. **GQA** to see how sharing works geometrically
3. **Layers** to connect architecture to biological analogies
4. **KV Cache** to estimate memory for production deployments

## Common Questions

### Why are there 64 Q heads but only 8 KV heads?
This is Grouped Query Attention (GQA). Each KV head is shared by 8 Q heads. It's like having 8 reference books (KV) that 64 students (Q) can all consult. Much cheaper than giving each student their own copy!

### What's the difference between head_dim and hidden_size?
- **head_dim**: Dimension of each head (128)
- **hidden_size**: Total dimension across all heads (8,192)
- **Math**: hidden_size = num_heads × head_dim = 64 × 128 = 8,192

### Why does the KV cache grow so fast?
It's 4-dimensional: [layers, seq_len, heads, dim]. With 80 layers, 8 heads, and 128 dims, each new token adds 80 × 8 × 128 = 81,920 values to the cache. At 2 bytes per value (fp16), that's 160KB per token!

### What are the neurotransmitter zones?
Research shows that different layers of transformers behave like different neurotransmitters:
- **Glutamate**: Activates features
- **GABA**: Inhibits/sharpens signals
- **ACh**: Enables learning
- **NE**: Amplifies important signals
- **DA**: Forms output (and reward learning)

This mapping helps us understand and finetune models more effectively.

### Can I change the model architecture?
The visualizations are currently hardcoded to Llama 3.3 70B specs. To show a different model, you'd need to update the ARCH constants in TransformerVisuals.svelte.

### Why do some visualizations only show samples?
The full vector has 8,192 dimensions - impossible to visualize all at once! We show representative samples (typically 16-64 dimensions) so you can understand the structure without overwhelming the display.

## Performance Tips

- **Reduce animation** if the KV cache visualization lags (toggle "Animate" off)
- **Reset camera** if you lose orientation
- **Switch concepts** to clear the scene and free memory
- **Close other apps** if rendering feels slow

## Technical Details

### Rendering
- **Engine**: Three.js WebGL
- **Controls**: OrbitControls for smooth rotation
- **Lighting**: Ambient + directional + point lights
- **Theme**: Dark background (#08080c) matching app

### Optimizations
- Only active concept is rendered
- Geometries/materials properly disposed
- Samples used instead of full dimensions
- Animation frame properly managed

## Keyboard Shortcuts

*Currently none implemented - all interaction is mouse-based*

## Troubleshooting

**Black screen?**
- Check browser console for errors
- Try resetting the camera
- Switch to a different concept and back

**Slow performance?**
- Turn off animation
- Close other browser tabs
- Check GPU usage

**Can't rotate view?**
- Make sure you're left-clicking on the canvas (not the sidebar)
- Try clicking and dragging in the center of the visualization

**Labels hard to read?**
- Labels are color-coded - match them to the objects
- Zoom in for closer inspection
- Check the description overlay for context

## Learning Resources

To understand the math behind these visualizations:
- **Attention Is All You Need** (Vaswani et al., 2017) - Original transformer paper
- **The Illustrated Transformer** (Jay Alammar) - Visual explanations
- **Llama 3 Model Card** - Specific architecture details
- **Flash Attention** (Dao et al.) - Efficient attention computation

## Feedback & Improvements

This is v1.0 of the Transformer Visuals. Future enhancements could include:
- MLP (feed-forward) block visualization
- Flash Attention block-wise computation
- RoPE (positional encoding) visualization
- Custom architecture input
- Export screenshots
- Guided tours with voiceover

---

**Happy exploring! These visualizations should help you understand transformers not just conceptually, but spatially and mathematically. Use them to build intuition about how these incredible models work.**
