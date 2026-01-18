# V8 Integration Architecture

## Component Hierarchy

```
Tauri App
├─ Rust Backend (src-tauri/)
│  └─ commands/mod.rs
│     └─ get_experiment_definitions()
│        ├─ V8_EXP_1 ─┐
│        ├─ V8_EXP_2  ├─ category: "v8-concept"
│        ├─ V8_EXP_3  │
│        └─ V8_EXP_4 ─┘
│
└─ Svelte Frontend (src/)
   ├─ lib/neurotransmitters.js
   │  ├─ V8_ZONES (5 zone definitions)
   │  ├─ getZoneColorForLayer(layer)
   │  └─ getZoneForLayer(layer)
   │
   └─ components/
      ├─ ExperimentPanel.svelte
      │  ├─ Category filter: ['v8-concept', ...]
      │  ├─ Category icons: { 'v8-concept': '🧬', ... }
      │  ├─ Category colors: { 'v8-concept': '#9370DB', ... }
      │  └─ Conditional rendering:
      │     ├─ if category === 'v8-concept'
      │     │  └─ <V8DetailView />
      │     └─ else
      │        └─ Standard V7 detail view
      │
      └─ V8DetailView.svelte (NEW)
         ├─ Architecture Overview (4 cards)
         ├─ Zone Visualizer (5 colored bars)
         ├─ Per-Head Heatmap (80×64 grid)
         ├─ Concept Boundary Monitor
         ├─ GABA Gate Display
         └─ Configuration Parameters (3-column grid)
```

## Data Flow

### Backend → Frontend (Experiment Definitions)

```
Rust: get_experiment_definitions()
  ↓
Returns Vec<ExperimentDefinition>
  ↓
Tauri IPC
  ↓
JavaScript: getExperimentDefinitions()
  ↓
Svelte Store: experimentDefinitions
  ↓
ExperimentPanel.svelte renders experiments
```

### User Interaction Flow

```
User clicks V8 experiment
  ↓
ExperimentPanel.selectDefinition(def)
  ↓
view = 'details'
  ↓
Check: definition.category === 'v8-concept'?
  ├─ Yes: Render V8DetailView
  │   ├─ Load V8_ZONES from neurotransmitters.js
  │   ├─ Generate mock per-head data
  │   ├─ Animate concept boundary detection
  │   ├─ Display GABA gate status
  │   └─ Show configuration parameters
  └─ No: Render standard V7 detail view
```

## File Structure

```
socratic-tuner/
├─ src-tauri/
│  └─ src/
│     └─ commands/
│        └─ mod.rs                    [MODIFIED]
│           ├─ Added V8_EXP_1
│           ├─ Added V8_EXP_2
│           ├─ Added V8_EXP_3
│           └─ Added V8_EXP_4
│
├─ src/
│  ├─ lib/
│  │  └─ neurotransmitters.js        [MODIFIED]
│  │     ├─ Added V8_ZONES
│  │     ├─ Added getZoneColorForLayer()
│  │     └─ Added getZoneForLayer()
│  │
│  └─ components/
│     ├─ ExperimentPanel.svelte      [MODIFIED]
│     │  ├─ Import V8_ZONES
│     │  ├─ Import V8DetailView
│     │  ├─ Add 'v8-concept' category
│     │  └─ Conditional V8 rendering
│     │
│     └─ V8DetailView.svelte         [NEW - 804 lines]
│        ├─ Architecture cards
│        ├─ Zone visualizer
│        ├─ Per-head heatmap
│        ├─ Boundary monitor
│        ├─ GABA gate display
│        └─ Config parameters
│
├─ V8_INTEGRATION_SUMMARY.md         [NEW]
├─ V8_QUICK_REFERENCE.md             [NEW]
└─ V8_ARCHITECTURE.md                [NEW - this file]
```

## Component API

### V8DetailView Props

```javascript
export let definition;  // ExperimentDefinition object
```

**Required fields in definition:**
- `id`: string (e.g., "V8_EXP_1")
- `name`: string (experiment name)
- `description`: string (experiment description)
- `category`: string (must be "v8-concept")
- `signals`: string[] (signal names)

### V8DetailView Events

```javascript
dispatch('start');  // Emitted when "Start V8 Experiment" button clicked
```

**Usage in parent:**
```svelte
<V8DetailView definition={selectedDefinition} on:start={startExperiment} />
```

## Styling Architecture

### Color Palette

```javascript
// V8 Category
v8_category: '#9370DB'  // Medium Purple

// Neurotransmitter Zones
glu_zone:  '#32CD32'  // Lime Green
gaba_zone: '#4169E1'  // Royal Blue
ach_zone:  '#FFD700'  // Gold
ne_zone:   '#DC143C'  // Crimson
da_zone:   '#9370DB'  // Medium Purple

// Status Colors
gaba_pass: '#4a9'     // Teal
gaba_fail: '#DC143C'  // Crimson
waiting:   '#888'     // Gray
```

### Layout Grid System

```css
/* Architecture Overview */
.arch-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 12px;
}

/* Configuration Parameters */
.config-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 16px;
}

/* Per-Head Heatmap */
.heatmap-grid {
  display: grid;
  grid-template-columns: repeat(64, 1fr);  /* 64 heads */
  grid-template-rows: repeat(80, 1fr);     /* 80 layers */
  gap: 1px;
  width: 320px;
  height: 400px;
}
```

## State Management

### V8DetailView Internal State

```javascript
// Configuration (loaded from v8.toml structure)
let v8Config = {
  unit: { type: 'head', count: 5120 },
  model: { layers: 80, heads: 64, head_dim: 128, lora_rank: 32 },
  boundaries: { type: 'concept', detection: 'attention', ... },
  neuromodulation: { enable: true, zones: V8_ZONES, ... },
  update: { rule: 'hebbian_modulated', learning_rate: 1e-6, ... }
};

// Mock per-head data (80 layers × 64 heads)
let perHeadData = Array(80).fill(null).map(() =>
  Array(64).fill(0).map(() => Math.random() * 0.5)
);

// Concept boundary state
let conceptBoundaryDetected = false;
let gabaGateStatus = 'waiting';  // 'waiting' | 'passed' | 'failed'
let currentConceptProgress = 0;  // 0-100%
```

### Animation Cycle

```javascript
onMount(() => {
  const interval = setInterval(() => {
    // Increment progress
    currentConceptProgress = (currentConceptProgress + 5) % 100;

    // Trigger boundary detection at 100%
    if (currentConceptProgress === 0) {
      conceptBoundaryDetected = true;
      gabaGateStatus = Math.random() > 0.5 ? 'passed' : 'failed';

      // Reset after 2 seconds
      setTimeout(() => {
        conceptBoundaryDetected = false;
        gabaGateStatus = 'waiting';
      }, 2000);
    }
  }, 200);  // Update every 200ms

  return () => clearInterval(interval);
});
```

## Zone Mapping Logic

### Layer → Zone

```javascript
function getZoneForLayer(layer) {
  if (layer < 10) return 'glu';   // Layers 0-9
  if (layer < 20) return 'gaba';  // Layers 10-19
  if (layer < 50) return 'ach';   // Layers 20-49
  if (layer < 70) return 'ne';    // Layers 50-69
  return 'da';                     // Layers 70-79
}
```

### Layer → Color

```javascript
function getZoneColorForLayer(layer) {
  if (layer < 10) return '#32CD32';  // Green
  if (layer < 20) return '#4169E1';  // Blue
  if (layer < 50) return '#FFD700';  // Yellow
  if (layer < 70) return '#DC143C';  // Red
  return '#9370DB';                   // Purple
}
```

## Per-Head Heatmap Architecture

### Data Structure

```javascript
// 2D array: [layer][head] → activation
perHeadData: number[][]  // 80 × 64

// Example access:
const activation = perHeadData[layerIdx][headIdx];
```

### Rendering Strategy

```svelte
<div class="heatmap-grid">
  {#each perHeadData as layerHeads, layerIdx}
    {#each layerHeads as activation, headIdx}
      {@const zoneColor = getZoneColorForLayer(layerIdx)}
      <div
        class="head-cell"
        style="
          background: rgba({activation*255}, {activation*153}, {activation*153}, {0.3 + activation*0.7});
          border-color: {zoneColor}20
        "
        title="L{layerIdx + 1} H{headIdx + 1}: {activation.toFixed(3)}"
      ></div>
    {/each}
  {/each}
</div>
```

### Cell Coloring Algorithm

```javascript
// Activation-based intensity
const r = Math.floor(activation * 255);
const g = Math.floor(activation * 153);
const b = Math.floor(activation * 153);
const opacity = 0.3 + activation * 0.7;

// Result: Dark (low activation) → Bright (high activation)
// With reddish-teal gradient
```

## Zone Visualizer Architecture

### Bar Chart Structure

```svelte
<div class="zone-bars">
  {#each Object.entries(V8_ZONES) as [key, zone]}
    <div
      class="zone-bar"
      style="
        flex: {zone.layers[1] - zone.layers[0]};
        background: linear-gradient(180deg, {zone.color}40, {zone.color}20);
        border-left: 3px solid {zone.color};
      "
    >
      <div class="zone-info">
        <span class="zone-icon">{zone.icon}</span>
        <span class="zone-name">{zone.name}</span>
        <span class="zone-layers">L{zone.layers[0]}-{zone.layers[1]}</span>
        <span class="zone-system">{zone.system}</span>
      </div>
    </div>
  {/each}
</div>
```

### Proportional Width Calculation

```
Zone width = (zone.layers[1] - zone.layers[0]) / 80 * 100%

GLU:  (10 - 0)  / 80 = 12.5%
GABA: (20 - 10) / 80 = 12.5%
ACh:  (50 - 20) / 80 = 37.5%
NE:   (70 - 50) / 80 = 25.0%
DA:   (80 - 70) / 80 = 12.5%
```

Using CSS flexbox with `flex: {width}` creates proportional bars.

## GABA Gate Logic

### Status States

```javascript
// State machine
const states = {
  waiting: {
    color: '#888',
    icon: '⏳',
    text: 'Waiting for Boundary',
    background: 'rgba(255, 255, 255, 0.03)',
    border: '#333'
  },
  passed: {
    color: '#4a9',
    icon: '✓',
    text: 'Passed - Consolidating',
    background: 'rgba(74, 153, 153, 0.15)',
    border: '#4a9'
  },
  failed: {
    color: '#DC143C',
    icon: '✗',
    text: 'Failed - Noise Filtered',
    background: 'rgba(220, 20, 60, 0.15)',
    border: '#DC143C'
  }
};
```

### Transition Logic

```javascript
// On concept boundary detection
if (conceptBoundaryDetected) {
  // Compute GABA delta
  const gaba_start = mean(activation[10:20][:midpoint]);
  const gaba_end = mean(activation[10:20][midpoint:]);
  const gaba_delta = gaba_end - gaba_start;

  // Gate decision
  if (gaba_delta < 0) {
    gabaGateStatus = 'passed';   // Inhibition increased
  } else {
    gabaGateStatus = 'failed';   // Noise not filtered
  }
}
```

## Concept Boundary Monitor

### Progress Tracking

```javascript
// Linear progress to boundary check
currentConceptProgress: 0-100%

// Boundary check triggers at 100%
if (currentConceptProgress === 0) {  // Rolled over
  conceptBoundaryDetected = true;
  // ... check attention/topic/resolution
}
```

### Detection Methods Display

```svelte
<div class="detection-methods">
  <div class="method">
    <span class="method-name">Topic Shift</span>
    <span class="method-status">Enabled</span>
  </div>
  <div class="method">
    <span class="method-name">Attention Closure</span>
    <span class="method-status">Enabled (θ=0.3)</span>
  </div>
  <div class="method">
    <span class="method-name">Resolution Markers</span>
    <span class="method-status">Enabled</span>
  </div>
</div>
```

## Future Backend Integration Points

### Signal Capture

```python
# Per-head activations (Python backend)
def capture_per_head_activations(kv_cache):
    activations = np.zeros((80, 64))
    for layer in range(80):
        for head in range(64):
            activations[layer][head] = np.mean(np.abs(
                kv_cache[layer][head]
            ))
    return activations
```

### Concept Boundary Detection

```python
# Boundary detection (Python backend)
def detect_concept_boundary(tokens, attention, config):
    # Method 1: Topic shift
    if topic_changed(tokens[-10:], tokens[-20:-10]):
        return True

    # Method 2: Attention closure
    closure = attention[-1, :, :concept_start].sum()
    if closure > config.closure_threshold:
        return True

    # Method 3: Resolution markers
    if any(tokens[-1].lower().startswith(m)
           for m in ["so", "therefore", "thus"]):
        return True

    return False
```

### GABA Gate Computation

```python
# GABA gate (Python backend)
def compute_gaba_gate(activations, concept_span):
    gaba_zone = activations[10:20]  # Layers 10-19
    midpoint = concept_span // 2

    start = gaba_zone[:, :midpoint].mean()
    end = gaba_zone[:, midpoint:].mean()
    delta = end - start

    return delta < 0  # Pass if inhibition increased
```

### Hebbian Update

```python
# Update computation (Python backend)
def compute_v8_update(activations, DA, NE, GABA_passed, learning_rate):
    if not GABA_passed:
        return None  # Gate failed

    delta_weights = np.zeros((80, 64))
    for layer in range(80):
        for head in range(64):
            delta_weights[layer][head] = (
                learning_rate *
                DA *  # Dopamine signal
                NE *  # Norepinephrine signal
                activations[layer][head]  # Hebbian component
            )

    return delta_weights
```

## Testing Strategy

### Unit Tests (Future)

```javascript
// Test zone mapping
test('getZoneForLayer returns correct zones', () => {
  expect(getZoneForLayer(5)).toBe('glu');
  expect(getZoneForLayer(15)).toBe('gaba');
  expect(getZoneForLayer(35)).toBe('ach');
  expect(getZoneForLayer(60)).toBe('ne');
  expect(getZoneForLayer(75)).toBe('da');
});

// Test color mapping
test('getZoneColorForLayer returns zone colors', () => {
  expect(getZoneColorForLayer(5)).toBe('#32CD32');   // GLU green
  expect(getZoneColorForLayer(15)).toBe('#4169E1');  // GABA blue
  expect(getZoneColorForLayer(75)).toBe('#9370DB');  // DA purple
});
```

### Integration Tests (Future)

```javascript
// Test V8 experiment selection
test('selecting V8 experiment shows V8DetailView', async () => {
  const { getByText, container } = render(ExperimentPanel);

  // Click V8 experiment
  await fireEvent.click(getByText('V8_EXP_1'));

  // Check V8DetailView is rendered
  expect(container.querySelector('.v8-detail')).toBeInTheDocument();
  expect(container.querySelector('.per-head-heatmap')).toBeInTheDocument();
});
```

## Performance Considerations

### Heatmap Rendering

- **Grid size**: 5,120 cells (80 × 64)
- **Update frequency**: On demand (not real-time)
- **Hover performance**: CSS transform scale, hardware accelerated
- **Memory**: ~40 KB (5,120 × 8 bytes per float)

### Animation Performance

- **Concept progress**: 200ms interval (5 FPS)
- **GABA gate transitions**: CSS transitions (hardware accelerated)
- **No heavy computations in render loop**

## Accessibility

### Keyboard Navigation

- Tab through experiment cards
- Enter to select experiment
- Tab through configuration items

### Screen Reader Support

- Semantic HTML (h4, section divs)
- Descriptive titles on heatmap cells
- ARIA labels on status indicators (future enhancement)

### Color Blindness

- Zone colors chosen for maximum contrast
- Icons supplement color coding
- Text labels always present

---

*Architecture documented: 2026-01-17*
*V8 UI implementation: Complete*
*Backend integration: Pending*
