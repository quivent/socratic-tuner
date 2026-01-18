# Transformer Visuals Tab - Documentation

## Overview

The **Visuals** tab provides interactive 3D visualizations of transformer architecture concepts, helping users understand how Llama 3.3 70B processes information at a spatial and mathematical level.

**Location:** Reference section in the sidebar (crystal ball icon: 🔮)

## Features

### Interactive 3D Visualizations

The tab includes six distinct visualization concepts:

#### 1. Token → Vector Flow (🔤)

**Purpose:** Demonstrates how natural language becomes numerical representations.

**Visualization:**
- Input word "Hello" as a 3D box
- Arrow showing conversion to token ID (31373)
- Embedding matrix (128,256 × 8,192) with highlighted selection row
- Output vector (8,192 dimensions) shown as 64 sampled bars with positive/negative values

**Educational Value:**
- Shows embedding lookup as matrix indexing
- Visualizes the dimensionality explosion from discrete tokens to continuous vectors
- Color-codes positive (green) and negative (red) vector components

**Implementation:** `~/Eigen/socratic-tuner/src/components/TransformerVisuals.svelte` lines 187-256

---

#### 2. Attention Mechanism (Q, K, V) (👁️)

**Purpose:** Shows the core attention computation flow.

**Visualization:**
- Three 3D matrices representing Query (red), Key (green), Value (blue)
- Dimensions displayed: Q [8, 64, 128], K [8, 8, 128], V [8, 8, 128]
- Flow: Q @ K^T → Attention Scores (orange) → Softmax (magenta) → Output (cyan)
- Arrows show data flow through computation stages

**Educational Value:**
- Makes the abstract "attention" mechanism concrete
- Shows how matrix multiplication produces attention scores
- Demonstrates softmax normalization
- Visualizes weighted value summation

**Implementation:** Lines 258-315

---

#### 3. Grouped Query Attention (GQA) (🔗)

**Purpose:** Explains how KV head sharing reduces memory by 8×.

**Visualization:**
- 8 KV heads (large green spheres) arranged in inner circle
- 64 Q heads (small red spheres) arranged in outer circle
- Lines connecting each Q head to its corresponding KV head (8:1 ratio)

**Educational Value:**
- Shows the spatial relationship between Q and KV heads
- Visualizes the 8:1 sharing pattern
- Demonstrates why GQA reduces KV cache size by 8× compared to multi-head attention

**Implementation:** Lines 317-378

---

#### 4. Layer Structure (80 layers) (📚)

**Purpose:** Shows the full 80-layer stack with neurotransmitter zone mapping.

**Visualization:**
- 80 stacked layers (color-coded by zone)
- **Glutamate (red):** Layers 0-10 - Raw activation
- **GABA (blue):** Layers 10-20 - Inhibition zone
- **ACh (green):** Layers 20-50 - Learning/processing
- **NE (orange):** Layers 50-70 - Amplification
- **Dopamine (magenta):** Layers 70-80 - Output (36.2% of behavioral change)

**Educational Value:**
- Shows the scale of the model (80 layers tall)
- Maps biological neurotransmitter zones to architectural regions
- Based on empirical research showing layer-specific behavioral effects

**Implementation:** Lines 380-427

---

#### 5. KV Cache Growth (💾)

**Purpose:** Demonstrates memory growth as sequence length increases.

**Visualization:**
- Animated visualization showing K (green) and V (blue) cache cubes accumulating
- 8 sample layers shown
- 8 heads per layer
- Displays: current token count, cache shape, memory usage in MB

**Educational Value:**
- Makes "cache" concrete - it's stored vectors
- Shows quadratic growth relationship
- Displays real memory calculations (80 layers × seq_len × 8 heads × 128 dim × 2 bytes × 2)
- Animation shows progressive token-by-token growth

**Implementation:** Lines 429-474

---

#### 6. Single Head Detail (🔍)

**Purpose:** Zooms into one attention head to show vector-level operations.

**Visualization:**
- Q vector for current position (red bars, 128 dims sampled to 16)
- K vectors for all 8 positions (green bars)
- Attention scores showing Q·K dot products (orange bars with varying heights)
- V vectors for all positions (blue bars)
- Output vector as weighted sum (cyan bars)

**Educational Value:**
- Shows attention at the vector level
- Visualizes dot product as score computation
- Demonstrates how attention weights combine V vectors
- Peak score at position 3 shows attention focus

**Implementation:** Lines 476-548

---

## Controls

### Camera Controls
- **Left Click + Drag:** Rotate camera around the scene
- **Right Click + Drag:** Pan camera position
- **Scroll Wheel:** Zoom in/out
- **Reset Camera:** Button resets to concept-specific optimal viewpoint

### Animation Toggle
- Checkbox enables/disables animation
- Currently only affects KV Cache visualization (shows growth)

### Concept Selection
Click any concept button to switch visualizations. Each concept has preset camera position optimized for viewing.

---

## Technical Architecture

### Dependencies
- **Three.js** (`three`) - WebGL 3D rendering engine
- **OrbitControls** - Camera control utilities
- **Svelte** - Reactive UI framework

### File Structure
```
src/components/TransformerVisuals.svelte (main component)
  ├── Scene initialization (lines 66-99)
  ├── Rendering pipeline (lines 101-548)
  │   ├── Token flow
  │   ├── Attention mechanism
  │   ├── GQA
  │   ├── Layer structure
  │   ├── KV cache
  │   └── Single head
  ├── Animation loop (lines 580-600)
  └── UI controls (lines 625-755)
```

### Architecture Constants (Llama 3.3 70B)
```javascript
{
  embeddingDim: 8192,       // Hidden dimension
  numLayers: 80,            // Total layers
  numQHeads: 64,            // Query heads
  numKVHeads: 8,            // KV heads (GQA)
  headDim: 128,             // Dimension per head
  vocabSize: 128256,        // Total tokens
  maxSeqLen: 131072         // Max sequence length
}
```

### Performance Optimizations
1. **Geometry Reuse:** Geometries created once, disposed on cleanup
2. **Efficient Culling:** Scene fog helps with distant object rendering
3. **Sampling:** Large dimensions (8192) sampled for visualization (64-128 elements)
4. **Conditional Rendering:** Only active concept rendered, others cleared
5. **RequestAnimationFrame:** Smooth 60fps animation loop
6. **Damped Controls:** Smooth camera movement with inertia

---

## Integration with App

### App.svelte Changes
**File:** `~/Eigen/socratic-tuner/src/App.svelte`

1. **Import:** Line 31
   ```javascript
   import TransformerVisuals from './components/TransformerVisuals.svelte';
   ```

2. **Navigation:** Line 47
   ```javascript
   { id: 'visuals', name: 'Visuals', icon: '🔮', section: 'Reference' }
   ```

3. **Rendering:** Lines 239-240
   ```javascript
   {:else if $currentView === 'visuals'}
     <TransformerVisuals />
   ```

### Package.json Dependencies
**File:** `~/Eigen/socratic-tuner/package.json`

Added dependencies:
```json
{
  "three": "^0.171.0",
  "@types/three": "^0.171.0"
}
```

---

## Educational Use Cases

### For ML Beginners
- **Start with:** Token → Vector Flow (shows how words become numbers)
- **Then:** Attention Mechanism (shows the core transformer operation)
- **Finally:** Layer Structure (shows how it all stacks up)

### For ML Practitioners
- **Focus on:** GQA (understand memory savings), KV Cache (understand inference costs)
- **Deep dive:** Single Head Detail (vector-level understanding)

### For Research
- **Study:** Layer zones mapped to neurotransmitters
- **Explore:** How Socratic finetuning targets specific layer ranges
- **Understand:** Why layers 70-80 account for 36.2% of behavioral change

---

## Future Enhancements

### Potential Additions
1. **LoRA Adapter Visualization:** Show low-rank matrices in specific layers
2. **Attention Pattern Heatmaps:** Real attention weights from inference
3. **Gradient Flow:** Show backpropagation through layers during training
4. **Activation Patterns:** Display actual neuron activations
5. **Comparative Models:** Side-by-side 1B, 3B, 70B architecture comparison
6. **Speculative Decoding:** Show draft model (1B) + verifier (70B) interaction

### Performance Improvements
1. **WebGL Instancing:** For KV cache cubes (reduce draw calls)
2. **Level of Detail (LOD):** Simplify distant geometry
3. **Web Workers:** Offload computations from main thread
4. **Texture-based Labels:** Higher quality text rendering

### Interactive Features
1. **Click to Inspect:** Click on layers/heads for detailed info panels
2. **Parameter Sliders:** Adjust sequence length, number of heads dynamically
3. **Real-time Inference:** Connect to MLX backend, visualize live inference
4. **Annotation Mode:** Add custom notes to visualization scenes

---

## Troubleshooting

### Canvas Not Rendering
- Check browser WebGL support: visit `chrome://gpu` or `about:gpu`
- Try disabling hardware acceleration in browser settings
- Update graphics drivers

### Performance Issues
- Reduce animation complexity (disable animation toggle)
- Close other browser tabs
- Check GPU usage in Activity Monitor

### Build Errors
```bash
# Reinstall dependencies
npm install three @types/three

# Clear cache and rebuild
rm -rf node_modules dist
npm install
npm run build
```

### Missing Concept
If a concept doesn't load:
1. Check browser console for errors
2. Verify Three.js loaded: `window.THREE` should exist
3. Try resetting camera

---

## Research References

This visualization is based on:

1. **Llama 3.3 Architecture:** Meta AI technical report (December 2024)
2. **Layer Zone Research:** `docs/04-research/identity/LAYER_PROPAGATION_NEUROTRANSMITTER_MAPPING.md`
3. **GQA Implementation:** `docs/04-research/identity/KV_CACHE_TECHNICAL_ANALYSIS.md`
4. **Dopamine Zone Findings:** Discourse 2 experiments showing 36.2% effect concentration in layers 71-80

---

## Contact

For questions or issues with the Visuals tab:
- Check project documentation: `socratic-tuner/README.md`
- Review experiment findings: `docs/04-research/experiments/`
- Examine model architecture: `src/lib/models.js`

---

**Last Updated:** 2026-01-17
**Version:** 1.0.0
**Component:** `src/components/TransformerVisuals.svelte`
