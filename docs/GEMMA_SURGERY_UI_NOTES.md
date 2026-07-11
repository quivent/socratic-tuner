# GemmaSurgery UI Improvements

## Progress Assessment: ~60% to research-grade

**What's working:**
- Progressive disclosure layer groups
- Layer semantics (attention type, function descriptions)
- Quick action presets
- MLP projection selector (gate/up/down)
- Layer heatmap overview
- Delta percentage indicators
- Experiment notes field
- History with undo

**Remaining gaps (critical → nice-to-have):**

### Critical
1. **Chat-surgery connection** — Can't ask Gemma about effects of changes
2. **Semantic search** — Can't search by function ("reasoning", "attention")

### High priority
3. **Before/after visualization** — No way to compare runs
4. **Annotation persistence** — Notes not saved with history
5. **Batch layer selection** — Can't select multiple layers at once

### Nice to have
6. **Attention head detail** — Only local/global, not which heads
7. **Safety visualization** — No indication of dangerous changes
8. **Export/import configs** — No way to save experiments

## Research Applied

### Iteration 1: Core UI Principles
- **Nielsen's Heuristics**: Visibility, error prevention, user control
- **Progressive Disclosure**: 60 layers → 3 groups, expandable
- **Shneiderman's Rules**: Consistency, feedback, closure

### Iteration 2: Layer Semantics
- Transformer architecture: alternating attention/MLP
- Gemma 4: 50% local (4K window), 50% global attention
- Layer functions: surface → syntax → semantics → reasoning → output
- Visual icons: ⟐ (local), ⟡ (global)

### Iteration 3: Research Laboratory Features
- **Quick actions**: One-click presets for common operations
- **MLP projections**: Gate/Up/Down selector for GeGLU
- **Heatmap**: Visual overview of all 60 layers at once
- **Delta indicators**: Show % change from baseline
- **Experiment notes**: Document what each change does

## Implementation Details

### Quick Actions
```javascript
const quickActions = [
  { name: 'Boost Reasoning', desc: 'Enhance layers 31-40 (multi-hop, logic)' },
  { name: 'Dampen Attention', desc: 'Reduce all local attention layers' },
  { name: 'Enhance Coherence', desc: 'Strengthen late layers for planning' },
  { name: 'Reset All', desc: 'Return all multipliers to 1.0' }
];
```

### Layer Heatmap
- 60-cell grid showing all layers at once
- Color-coded: local (yellow border), global (teal border)
- Background: green (boosted), red (dampened)
- Hover: show layer number, value, function

### Delta Indicators
- Show percentage change from baseline (1.0)
- Green for positive, red for negative
- Only shown when modified

## Next Steps

1. **Connect chat to surgery** — Add system prompt context about current multipliers
2. **Semantic search** — Parse search terms like "reasoning" to find layers 31-40
3. **Persist annotations** — Save notes with history entries
4. **Batch selection** — Shift+click or checkbox to select multiple layers
