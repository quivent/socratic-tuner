# UI Component Visual Reference

## Component Layouts

### 1. SteeringControls Component

```
┌─────────────────────────────────────────────┐
│ 🎯 Steering Vector        ● ACTIVE         │ ← Header with status
├─────────────────────────────────────────────┤
│                                             │
│ Quality Threshold                           │
│ ─────●─────────────────── 0.60             │ ← Threshold slider
│                                             │
│ ┌─────────────────────────────────────────┐│
│ │ ⚡ Extract from Session                  ││ ← Extract button
│ └─────────────────────────────────────────┘│
│                                             │
│ Vector: discourse_123_vector.npz            │ ← Vector info
│                                             │
│ Scale: 1.5x                                 │
│ ───────●────────────────                   │ ← Scale slider
│                                             │
│ ┌──────────────┐  ┌────┐                   │
│ │   Disable    │  │ 🔄 │                   │ ← Toggle + refresh
│ └──────────────┘  └────┘                   │
└─────────────────────────────────────────────┘
```

**Colors**:
- Border: Blue (#4169E1)
- Header background: rgba(65, 105, 225, 0.1)
- Active status: Green (#32CD32) with glow
- Inactive status: Gray (#888)

---

### 2. MemoryPanel Component

```
┌─────────────────────────────────────────────┐
│ 🧠 Episodic Memory              [🔄]        │ ← Header with refresh
├─────────────────────────────────────────────┤
│  📚 42 memories    ⭐ 68%                   │ ← Stats bar
├─────────────────────────────────────────────┤
│                                             │
│ ┌─────────────────────────────────────────┐│
│ │ [87% match]               [Q: 72%]      ││ ← Memory item
│ │                                         ││
│ │ Q: What is the purpose of...?          ││
│ │ A: The purpose is to enable neural...  ││
│ │                                         ││
│ │ 💛 0.65  🔵 0.45  ❤️ 0.34              ││ ← Signals
│ │ 2026-01-18 19:30                       ││
│ └─────────────────────────────────────────┘│
│                                             │
│ ┌─────────────────────────────────────────┐│
│ │ [73% match]               [Q: 68%]      ││
│ │ ...                                     ││
│ └─────────────────────────────────────────┘│
│                                             │
│ ... (up to 5 memories)                      │
│                                             │
└─────────────────────────────────────────────┘
```

**Colors**:
- Border: Purple (#9370DB)
- Header background: rgba(147, 112, 219, 0.1)
- Similarity badges:
  - 87% match: Green background
  - 73% match: Yellow background
  - <50%: Orange/gray
- Memory items: Purple-tinted background

---

### 3. ControlPanel - Updated Consolidation Result

```
┌─────────────────────────────────────────────┐
│ 💾 Consolidation                            │
├─────────────────────────────────────────────┤
│                                             │
│ Mode: [DA-Weighted ▼]                       │
│                                             │
│ DA Threshold: 0.50                          │
│ ────●─────────────────────                 │
│                                             │
│ ☑ GABA Gate (only consolidate during...)   │
│                                             │
│ ┌─────────────────────────────────────────┐│
│ │ ⚡ Run Consolidation                     ││
│ └─────────────────────────────────────────┘│
│                                             │
│ ┌─────────────────────────────────────────┐│
│ │ ✓                                       ││
│ │ Turns Used:           15                ││ ← NEW: Real metrics
│ │ Before Perplexity:    12.45             ││
│ │ After Perplexity:     10.23             ││
│ │ Improvement:          +17.8%  ✓         ││ ← Green if positive
│ │                                         ││
│ │ Parent: previous_adapter_001            ││
│ └─────────────────────────────────────────┘│
└─────────────────────────────────────────────┘
```

**New Elements**:
- Metrics display with labeled rows
- Improvement percentage in green if positive
- Parent adapter lineage
- Structured layout instead of single line

---

### 4. DiscourseRunner - With Memory Sidebar

```
┌───────────────────────────────────────────────────────────────────┐
│ Discourse Runner                   Turns: 8  Delta: 0.002    [👁️] │
├────────────────────────────────────┬──────────────────────────────┤
│                                    │                              │
│  Turn 1           delta=0.00012    │  🧠 Episodic Memory          │
│  ┌──┐                              │  ────────────────────────    │
│  │Q │ What is dopamine?            │  📚 42  ⭐ 68%              │
│  └──┘                              │                              │
│  ┌──┐                              │  [Search results...]         │
│  │A │ Dopamine is a...             │                              │
│  └──┘                              │  ┌────────────────────────┐  │
│  💛DA:0.76 🔵GABA:0.45 ...         │  │ [87%]        [Q: 72%]  │  │
│                                    │  │ Q: Similar question?   │  │
│  Turn 2           delta=0.00034    │  │ A: Previous answer...  │  │
│  ...                               │  │ 💛 0.65  🔵 0.45       │  │
│                                    │  └────────────────────────┘  │
│  ┌────────────────────────────┐   │                              │
│  │ Type your question...      │   │  (More memories...)          │
│  │                            │   │                              │
│  └────────────────────────────┘   │                              │
│       [Send]                       │                              │
└────────────────────────────────────┴──────────────────────────────┘
     ↑ Messages column (flex: 1)           ↑ Memory sidebar (320px)
```

**Layout**:
- Two-column layout when memories shown
- Messages column takes remaining space
- Memory sidebar fixed 320px width
- Toggle button in header hides/shows sidebar

---

### 5. ControlPanel Grid - New Panels

**Updated Grid Layout** (3 columns on desktop):

```
┌─────────────┬─────────────┬─────────────┐
│   Server    │     NT      │   Phase     │
│   Status    │   Focus     │             │
├─────────────┼─────────────┼─────────────┤
│Consolidation│  Adapters   │ Experiments │
│             │             │             │
├─────────────┼─────────────┼─────────────┤
│  Steering   │   Memory    │     ...     │ ← NEW PANELS
│  Controls   │   Panel     │             │
└─────────────┴─────────────┴─────────────┘
```

**Each panel**:
- Equal height in grid
- Scrollable if content overflows
- Consistent styling
- 16px gap between panels

---

## Color Palette Reference

### Component Colors

| Component | Primary | Border | Active | Inactive |
|-----------|---------|--------|--------|----------|
| Steering | #4169E1 (Blue) | #4169E1 | #32CD32 (Green) | #888 (Gray) |
| Memory | #9370DB (Purple) | #9370DB | - | - |
| Training | #9C27B0 (Purple) | - | #4a9 (Teal) | - |

### Signal Colors (from neurotransmitters.js)

| Signal | Color | Icon |
|--------|-------|------|
| Dopamine | #FFD700 (Gold) | 💛 |
| GABA | #4169E1 (Blue) | 🔵 |
| NE | #DC143C (Crimson) | ❤️ |
| ACh | #32CD32 (Lime) | 💚 |
| Serotonin | #9370DB (Purple) | 💜 |
| Glutamate | #FFA500 (Orange) | 🧡 |

### Quality/Similarity Colors

| Range | Color | Hex |
|-------|-------|-----|
| ≥70% | Green | #32CD32 |
| ≥50% | Yellow | #FFD700 |
| ≥30% | Orange | #FFA500 |
| <30% | Gray | #888 |

---

## Typography

### Headers
- Panel titles: 14px, uppercase, #fff
- Section headers: 12px, uppercase, #888
- Icons: 16px (in headers)

### Body Text
- Regular: 12px, #ccc
- Labels: 11px, uppercase, #666
- Monospace values: 11-12px, monospace, #4a9

### Metrics Display
- Labels: 11px, #888
- Values: 11-12px, monospace, bold
- Improvement: 11px, green (#32CD32) if positive

---

## Spacing

- Panel padding: 16px
- Grid gap: 16px
- Element gap: 8-12px
- Slider height: 4px
- Button padding: 8-10px vertical, 12-16px horizontal

---

## Animations

### Transitions
```css
transition: all 0.2s;  /* Standard */
transition: transform 0.1s;  /* Buttons */
```

### Spinners
```css
@keyframes spin {
  to { transform: rotate(360deg); }
}
/* Duration: 1s linear infinite */
```

### Hover Effects
```css
transform: translateY(-1px);  /* Buttons */
transform: rotate(90deg);  /* Refresh icons */
box-shadow: 0 4px 12px rgba(...);  /* Elevation */
```

---

## Interactive States

### Buttons

**Default**:
- Background: #1a1a24 or gradient
- Border: 1px solid #333
- Text: #888 or #fff

**Hover**:
- Border color: Component color
- Transform: translateY(-1px)
- Box shadow: Added glow

**Active/Selected**:
- Background: Tinted with component color
- Border: Component color
- Text: Component color

**Disabled**:
- Opacity: 0.5
- Cursor: not-allowed
- No hover effects

### Sliders

**Track**:
- Background: #1a1a24
- Height: 4px
- Border radius: 2px

**Thumb**:
- Size: 14x14px
- Background: Component color
- Border radius: 50%
- Cursor: pointer

---

## Status Indicators

### Steering Status
```
○ INACTIVE  ← Gray, normal background
● ACTIVE    ← Green, glowing background
```

### Training Status
```
[Spinner] Consolidating...
✓ Consolidated successfully
✗ Consolidation failed
```

### Memory Loading
```
[Spinner] Searching memories...
🔍 No relevant memories found
```

---

## Responsive Breakpoints

```css
/* Desktop (3 columns) */
@media (min-width: 1401px) { ... }

/* Tablet (2 columns) */
@media (max-width: 1400px) { ... }

/* Mobile (1 column) */
@media (max-width: 900px) { ... }
```

---

## Z-Index Layers

```
Base: 0
Panels: 1
Modals/Overlays: 100
Tooltips: 200
```

---

## Accessibility

### Focus States
- All interactive elements have visible focus
- Focus ring: 2px solid component color
- Focus offset: 2px

### Color Contrast
- All text meets WCAG AA (4.5:1)
- Important elements meet AAA (7:1)
- Color is not sole indicator

### Screen Readers
- All buttons have aria-label or text
- Status changes announced
- Error messages read aloud
