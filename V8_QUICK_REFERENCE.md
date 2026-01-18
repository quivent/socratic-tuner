# V8 Quick Reference Guide

## What is V8?

V8 is the **Concept-Boundary Hebbian Learning** experiment series that introduces:

1. **Per-head signals**: 5,120 units (64 heads × 80 layers) instead of V7's 80 per-layer
2. **Concept boundaries**: Consolidate when concepts complete, not at arbitrary turn boundaries
3. **Hebbian update**: `Δw = η × DA × NE × activation` (gated by GABA)
4. **Neurotransmitter zones**: Layer-specific functional zones (GLU, GABA, ACh, NE, DA)

## UI Access

### Navigate to V8 Experiments

1. Open Socratic Tuner app
2. Go to **Experiments** panel
3. Look for category: **🧬 V8: Concept-Boundary Learning (1-4)**
4. Four experiments available:
   - **V8_EXP_1**: Concept Detection Validation
   - **V8_EXP_2**: Per-Head vs Per-Layer Comparison
   - **V8_EXP_3**: GABA Gate Validation
   - **V8_EXP_4**: Full Hebbian + Neuromodulation Stack

### View Experiment Details

Click any V8 experiment to see:

1. **Architecture Overview** (4 cards)
   - Signal Granularity: Per-Head (5,120 units)
   - Boundary Type: Concept
   - Update Rule: Hebbian + Neuromodulation
   - Learning Rate: 1e-6

2. **Neurotransmitter Zones** (visual bar chart)
   - GLU (L0-10): Green - Base Activation
   - GABA (L10-20): Blue - Inhibition/Filtering
   - ACh (L20-50): Yellow - Focus/Attention
   - NE (L50-70): Red - Signal Amplification
   - DA (L70-80): Purple - Reward/Metacognition

3. **Per-Head Heatmap** (80 × 64 grid)
   - 5,120 cells showing activation per head
   - Hover for layer/head/activation details
   - Zone-colored borders

4. **Concept Boundary Monitor**
   - Real-time detection status
   - Progress bar to next boundary check
   - Detection methods: Topic Shift, Attention Closure, Resolution Markers

5. **GABA Gate Status**
   - Pass/Fail indicator
   - Requires negative GABA delta (inhibition increased = filtering worked)
   - Failed concepts not consolidated (prevents noise)

6. **Configuration Parameters**
   - Model specs (layers, heads, dimensions)
   - Boundary detection settings
   - Update rule components

## Key Differences: V7 vs V8

| Feature | V7 | V8 |
|---------|----|----|
| **Granularity** | 80 units (per-layer) | 5,120 units (per-head) |
| **Boundaries** | Turn-based | Concept-based |
| **Update Timing** | After each turn | When concept completes |
| **Credit Assignment** | Layer-level | Head-level |
| **GABA Role** | Consolidation quality | Gate (must pass to consolidate) |
| **Zone Mapping** | Implicit | Explicit (5 zones) |

## Neurotransmitter Zone Details

### GLU Zone (Layers 0-10)
- **System**: Base Activation
- **Color**: Green (#32CD32)
- **Computation**: `sum(activation[0:10])` - baseline firing
- **Function**: Raw excitation, input processing

### GABA Zone (Layers 10-20)
- **System**: Inhibition/Filtering
- **Color**: Blue (#4169E1)
- **Computation**: `delta(activation[10:20])` - NEGATIVE = good
- **Function**: Noise suppression, signal cleanup
- **Critical**: Negative delta required for consolidation gate

### ACh Zone (Layers 20-50)
- **System**: Focus/Attention
- **Color**: Yellow (#FFD700)
- **Computation**: `attention_entropy[20:50]` - low = focused
- **Function**: Attentional modulation, context selection

### NE Zone (Layers 50-70)
- **System**: Signal Amplification
- **Color**: Red (#DC143C)
- **Computation**: `peak(activation[50:70])` - signal strength
- **Function**: Clarity enhancement, noise filtering

### DA Zone (Layers 70-80)
- **System**: Reward/Metacognition
- **Color**: Purple (#9370DB)
- **Computation**: `delta(activation[70:80])` - metacognitive shift
- **Function**: Insight detection, learning signal

## Update Rule

### Hebbian Component
"Neurons that fire together, wire together"
```
Δw_base = activation[L][H] × activation[L'][H']
```

### Neuromodulation
Modulate Hebbian update by system-wide signals:
```
Δw = η × DA × NE × Δw_base
```

Where:
- `η` = learning rate (1e-6)
- `DA` = dopamine signal from layers 70-80 (reward/insight)
- `NE` = norepinephrine signal from layers 50-70 (amplification)
- `Δw_base` = Hebbian correlation

### GABA Gate
Only apply update if GABA gate passes:
```
if GABA_delta < 0:  # Inhibition increased
    apply_update(Δw)
else:  # Noise not filtered
    skip_update()
```

## Concept Boundary Detection

### Methods
1. **Topic Shift**: New noun phrase or subject introduced
2. **Attention Closure**: Later tokens attend strongly back to concept start
3. **Resolution Markers**: Words like "so", "therefore", "thus", "because"

### Parameters
- `closure_threshold`: 0.3 (attention weight threshold)
- `min_tokens`: 50 (minimum tokens before checking)
- `max_tokens`: 500 (force boundary after this many)

### Example: "Hippo Joke" Problem

❌ **Wrong** (turn-based consolidation):
```
Turn 1: "Why did the hippopotamus..."  [consolidate] ❌ incomplete
Turn 2: "...go to the doctor?"         [consolidate] ❌ incomplete
Turn 3: "Because he was feeling a little hippo!" [consolidate] ✓
```

✓ **Right** (concept-based consolidation):
```
Turn 1-3: "Why did the hippopotamus...go to the doctor?
           Because he was feeling a little hippo!"
[concept complete, consolidate now] ✓
```

## Per-Head Signals

### Why Per-Head?
- Finer-grained credit assignment
- Heads specialize for different functions
- 64× more resolution than per-layer
- Better tracks which computations matter

### Dimensions
- **Layers**: 80
- **Heads per layer**: 64
- **Total units**: 5,120
- **Head dimension**: 128
- **KV heads** (GQA): 8

### Visualization
- Heatmap: 80 rows × 64 columns
- Color intensity: activation magnitude
- Border color: neurotransmitter zone
- Hover: layer/head index + activation value

## Metrics

| Metric | Target | Description |
|--------|--------|-------------|
| **Concept Retention** | >60% | % of concepts recalled in next session |
| **Head Sparsity** | <20% | % of heads with non-trivial updates |
| **GABA Gate Rate** | ~50% | % of concepts passing GABA gate |
| **DA Activation Rate** | ~30% | % of concepts with DA > threshold |
| **Coherence Score** | ±10% | Perplexity on held-out text |

## Current Status

### Implemented (UI Only)
- ✅ V8 experiment definitions
- ✅ V8 detail view with all visualizations
- ✅ Zone mapping and color coding
- ✅ Per-head heatmap (mock data)
- ✅ Concept boundary monitor (simulated)
- ✅ GABA gate display (simulated)
- ✅ Configuration parameter display

### Not Yet Implemented (Backend)
- ⏸ Actual per-head signal capture
- ⏸ Real concept boundary detection
- ⏸ GABA gate computation
- ⏸ Hebbian update computation
- ⏸ V8 experiment execution

### Mock Data
All visualizations currently use simulated data for demonstration.

## Color Coding

| Element | Color | Hex |
|---------|-------|-----|
| V8 Category | Purple | #9370DB |
| GLU Zone | Green | #32CD32 |
| GABA Zone | Blue | #4169E1 |
| ACh Zone | Yellow | #FFD700 |
| NE Zone | Red | #DC143C |
| DA Zone | Purple | #9370DB |
| GABA Pass | Teal | #4a9 |
| GABA Fail | Crimson | #DC143C |

## File Locations

### Implementation Files
- **Backend**: `src-tauri/src/commands/mod.rs`
- **Frontend (lib)**: `src/lib/neurotransmitters.js`
- **Frontend (panel)**: `src/components/ExperimentPanel.svelte`
- **Frontend (detail)**: `src/components/V8DetailView.svelte`

### Documentation
- **Design spec**: `docs/04-research/experiments/V8_CONCEPT_BOUNDARY_LEARNING.md`
- **Configuration**: `experiments/configs/v8.toml`
- **Integration summary**: `socratic-tuner/V8_INTEGRATION_SUMMARY.md`
- **This guide**: `socratic-tuner/V8_QUICK_REFERENCE.md`

## Usage Tips

### Viewing Zone Mappings
- Look at the colored bar chart in experiment details
- Each zone has proportional width (GLU: 10 layers, ACh: 30 layers, etc.)
- Icons help identify zones quickly

### Understanding the Heatmap
- Darker cells = lower activation
- Brighter cells = higher activation
- Zone colors on borders help locate functional regions
- Hover to see exact values

### Interpreting GABA Gate
- **Waiting** (⏳): Accumulating concept data
- **Passed** (✓, green): Negative delta, consolidation proceeding
- **Failed** (✗, red): Positive delta, concept filtered as noise

### Concept Boundary Progress
- Progress bar shows token accumulation
- Boundary detected when concept completes
- Multiple detection methods work in parallel

## Next Steps

To implement V8 execution:
1. Add per-head signal capture to Python backend
2. Implement concept boundary detection algorithm
3. Compute GABA delta from layer activations
4. Integrate Hebbian update rule with neuromodulation
5. Connect to MLX server for real inference
6. Add experiment result tracking and visualization

---

*Last updated: 2026-01-17*
*V8 UI integration complete, backend pending*
