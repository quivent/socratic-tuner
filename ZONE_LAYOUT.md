# Neurotransmitter Zone Layout

## Visual Layer Map (80 Layers Total)

```
Layer Range  | Zone              | Color            | Icon | System Function
-------------|-------------------|------------------|------|------------------
0-9   (10)   | Glutamate Zone    | White   #FFFFFF  | ✨   | Base Activation
10-19 (10)   | GABA Zone         | Blue    #4169E1  | 🌊   | Inhibition/Filter
20-34 (15)   | Norepinephrine    | Red     #DC143C  | 🎯   | Signal Amplification
35-49 (15)   | Acetylcholine     | Green   #32CD32  | 🧠   | Focus/Attention
50-64 (15)   | Serotonin         | Purple  #9370DB  | ☯️   | Stability/Coherence
65-79 (15)   | Dopamine          | Gold    #FFD700  | ⚡   | Reward/Metacognition
```

## Heatmap Grid Layout (8×10)

```
Row 1: [L1  L2  L3  L4  L5  L6  L7  L8  L9  L10 ]  ← Glutamate (White)
       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  Zone Boundary
Row 2: [L11 L12 L13 L14 L15 L16 L17 L18 L19 L20 ]  ← GABA (Blue)
       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  Zone Boundary
Row 3: [L21 L22 L23 L24 L25 L26 L27 L28 L29 L30 ]  ← Norepinephrine
Row 4: [L31 L32 L33 L34 L35 L36 L37 L38 L39 L40 ]     (Red)
       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  Zone Boundary
Row 5: [L41 L42 L43 L44 L45 L46 L47 L48 L49 L50 ]  ← Acetylcholine
       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━     (Green)
Row 6: [L51 L52 L53 L54 L55 L56 L57 L58 L59 L60 ]  ← Serotonin
       ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━     (Purple)
Row 7: [L61 L62 L63 L64 L65 L66 L67 L68 L69 L70 ]  ← Dopamine
Row 8: [L71 L72 L73 L74 L75 L76 L77 L78 L79 L80 ]     (Gold)
```

## Zone Boundary Layers

Strong visual borders appear at these layer indices:
- **Layer 10**: Glutamate → GABA transition
- **Layer 20**: GABA → Norepinephrine transition
- **Layer 35**: Norepinephrine → Acetylcholine transition
- **Layer 50**: Acetylcholine → Serotonin transition
- **Layer 65**: Serotonin → Dopamine transition

## GABA Gate Activation

The GABA gate indicator activates when:

**In SignalMonitor**: `gaba_signal > 0.7`
- Real-time signal exceeds threshold
- Pulsing blue border overlay
- "🌊 GABA GATE" badge displayed

**In LayerHeatmap**: `gaba_zone_activation > 15%`
- Combined percentage across layers 10-19 exceeds 15%
- Animated badge in header
- Indicates learning suppression

## Biological Analogs

| Zone           | Biological Function                | Computational Analog                    |
|----------------|------------------------------------|-----------------------------------------|
| Glutamate      | Primary excitatory neurotransmitter| Raw activation magnitude                |
| GABA           | Primary inhibitory neurotransmitter| Clarity, noise filtering                |
| Norepinephrine | Alertness, attention               | Signal amplification, focus             |
| Acetylcholine  | Learning, memory consolidation     | Attention to context, retrieval         |
| Serotonin      | Mood stability, patience           | Sustained coherence, low variance       |
| Dopamine       | Reward, motivation                 | Insight spikes, improvement trajectory  |

## Per-Head Heatmap Structure

```
        Head 1  Head 2  ...  Head 64
Layer 1   █       █            █
Layer 2   █       █            █
  ...
Layer 80  █       █            █

Total cells: 80 × 64 = 5,120

Each cell colored by:
1. Zone color (based on layer)
2. Intensity (based on activation value 0-1)
```

## Color Intensity Scale

For all visualizations, activation intensity is mapped as:

```
0.0 ────────────────> 1.0
Dark Zone Color     Bright Zone Color

Example for GABA zone (#4169E1):
  0.0: rgba(65, 105, 225, 0.2)  ← Very dim blue
  0.5: rgba(65, 105, 225, 0.6)  ← Medium blue
  1.0: rgba(65, 105, 225, 1.0)  ← Full bright blue
```

## Usage in Code

```javascript
import { getZoneForLayer, V8_ZONES } from '../lib/neurotransmitters.js';

// Get zone for a layer (0-indexed)
const zone = getZoneForLayer(25);  // Returns 'ne' (Norepinephrine)

// Get zone info
const zoneInfo = V8_ZONES[zone];
console.log(zoneInfo.name);   // "Norepinephrine Zone"
console.log(zoneInfo.color);  // "#DC143C"
console.log(zoneInfo.layers); // [20, 35]
```

## Grid Positioning

The 8×10 grid maps to rows as follows:

| Row | Layers   | Primary Zone        |
|-----|----------|---------------------|
| 1   | 1-10     | Glutamate           |
| 2   | 11-20    | GABA                |
| 3   | 21-30    | Norepinephrine      |
| 4   | 31-40    | NE/ACh transition   |
| 5   | 41-50    | Acetylcholine       |
| 6   | 51-60    | Serotonin           |
| 7   | 61-70    | Serotonin/Dopamine  |
| 8   | 71-80    | Dopamine            |

Note: Rows 3-4 span NE zone, rows 6-7 span 5-HT and DA zones.

---

**Reference**: V8 Concept Boundary Learning architecture
**Model**: 80-layer transformer with per-head neurotransmitter computation
