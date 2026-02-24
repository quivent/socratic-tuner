# 09 — Frontend Architecture

## Overview

59 Svelte components, ~28,700 lines. Single-page app with tab-based navigation.

## Component Hierarchy

```
App.svelte (722 ln) — root router + sidebar nav
├── EmergentMind.svelte (2,843 ln) — master training interface
│   ├── EmergentMindVisuals.svelte (1,921 ln) — 3D observatory
│   ├── StrangeLoops.svelte (927 ln) — Hofstadter self-reference
│   ├── CrossDomainExpertise.svelte (214 ln)
│   ├── EmergentCapabilities.svelte (207 ln)
│   ├── CurriculumWeights.svelte (185 ln)
│   ├── MindComposition.svelte (327 ln)
│   └── GapAnalysis.svelte (134 ln)
├── DiscourseRunner.svelte (986 ln) — chat interface
├── SignalMonitor.svelte (890 ln) — oscilloscope visualization
├── InferenceMonitor.svelte (268 ln) — Candle engine
│   └── inference/ (10 sub-components)
├── ServerControl.svelte (328 ln) — engine lifecycle
│   └── server-control/ (7 sub-components)
├── ControlPanel.svelte (265 ln) — configuration hub
│   └── control-panels/ (7 sub-components)
├── AdapterManager.svelte (826 ln) — LoRA management
├── TransformerVisuals.svelte (893 ln) — layer activation
├── MetacognitionPanel.svelte (930 ln) — self-awareness
├── EmergentModel.svelte (1,199 ln) — concepts/dimensions
├── TrainingReports.svelte (973 ln) — loss curves
├── ExperimentPanel.svelte (552 ln) — F1-F7 falsification
├── BenchmarkPanel.svelte (508 ln) — calibration
├── ModelSelector.svelte (688 ln) — model comparison
├── visuals/ (4 components)
│   ├── VectorDetail.svelte (997 ln) — steering vector inspection
│   ├── MatrixInspector.svelte (958 ln) — mind×dim matrix
│   ├── SpecialtyDimensionMap.svelte (888 ln) — domain heatmap
│   └── Matrix3DViewer.svelte (549 ln) — 3D mind-dim space
└── experimental/ (2 components)
    ├── SteeringControls.svelte (470 ln)
    └── MemoryPanel.svelte (410 ln)
```

## Sub-folder Convention

Create a sub-component folder when a parent has **3+ tightly-coupled sub-components**.

| Convention | Rule |
|------------|------|
| Folder naming | kebab-case matching parent: `ServerControl.svelte` → `server-control/` |
| File naming | PascalCase: `ConfigSection.svelte` |
| Structure | Flat within sub-folder (no nesting) |
| Threshold | 3+ related sub-components |

Current sub-folders: `inference/` (10), `server-control/` (7), `control-panels/` (7), `visuals/` (4), `experimental/` (2).

## Stores (`src/lib/stores.js`, 204 lines)

### Writable Stores (Primary State)

| Store | Default | Purpose |
|-------|---------|---------|
| `currentView` | `'emergent-mind'` | Active tab/route |
| `activeDiscourse` | `null` | Current discourse metadata |
| `discourseTurns` | `[]` | All turns in active discourse |
| `currentSignals` | `{dopamine:0,...}` | Real-time NT signals |
| `signalHistory` | `[]` | Time-series for visualization |
| `isGenerating` | `false` | Generation in progress |
| `streamingTokens` | `''` | Accumulated streaming text |
| `streamingActive` | `false` | Streaming in progress |
| `pythonStatus` | `'stopped'` | Backend lifecycle |
| `activeAdapter` | `null` | `{path, name, metadata}` |
| `steeringActive` | `false` | Steering vector applied |
| `steeringScale` | `1.0` | Steering magnitude |
| `trainingInProgress` | `false` | Training running |

### Metacognition Stores
| Store | Purpose |
|-------|---------|
| `metacognitionMetrics` | Current turn metrics (12 fields) |
| `empiricalSessionData` | KV stats, SVD energy, LoRA magnitudes |
| `metacogHistory` | Metrics over time (max 100 entries) |
| `probeResults` | By-probe, by-category, aggregate |

### Derived Stores
| Store | Formula |
|-------|---------|
| `totalTurns` | `discourseTurns.length` |
| `totalDelta` | `sum(turns.delta)` |
| `avgSignals` | Mean of all turn signals |
| `metacogLevel` | `metrics.level` |
| `metacogTrend` | 5-turn trend: rising/stable/falling |

## API Layer (`src/lib/api.js`, ~1,015 lines)

~80 IPC exports organized by domain:

| Domain | Count | Key Functions |
|--------|-------|--------------|
| Generation | 3 | `sendPrompt`, `sendPromptStreaming` |
| Experiments | 4 | `createExperiment`, `listExperiments` |
| Discourses | 3 | `createDiscourse`, `getDiscourseTurns` |
| Adapters | 5 | `listAdapters`, `loadAdapter`, `exportAdapter` |
| Python lifecycle | 3 | `getPythonStatus`, `startPythonBackend` |
| Inference | 5 | `startInferenceServer`, `setInferenceBackend` |
| Training | 5+ | `setTrainingConfig`, `setNtWeights`, `triggerConsolidation` |
| Steering | 4 | `extractSteeringVector`, `applySteeringVector` |
| Episodic memory | 3 | `storeTurnMemory`, `retrieveMemories` |
| Emergent model | 17 | `emergentSteer`, `emergentTurn`, `emergentStats` |
| Training loop | 12 | `trainingLoopStats`, `trainingLoopTrainLora` |
| Genius matrix | 12 | `geniusStats`, `geniusQuery`, `geniusGetMatrix` |
| Calibrated bench | 14 | `calContractRecord`, `calLearningRecord` |
| Candle inference | 11 | `candleStatus`, `candleGenerate`, `candleGetZones` |

### Streaming Pattern
```javascript
async function sendPromptStreaming(prompt, onToken, onComplete, onError) {
    const response = await invoke('send_prompt', { prompt });
    // Backend returns full response
    // Frontend simulates streaming token-by-token with 20-50ms delay
    for (const token of response.tokens) {
        onToken(token);
        await delay(20);
    }
    onComplete(response);
}
```

## Supporting Libraries

| File | Lines | Purpose |
|------|-------|---------|
| `src/lib/math.js` | — | `cosineSimilarity()` (frontend) |
| `src/lib/neurotransmitters.js` | — | Signal names, colors, zone constants |
| `src/lib/zoneUtils.js` | — | Layer zone boundary helpers |
| `src/lib/experiments.js` | — | F1-F7 experiment definitions |
| `src/lib/models.js` | — | Model catalog |

## Data Flow

```
User types prompt
    → DiscourseRunner reads from stores (activeDiscourse, isGenerating)
    → calls api.sendPromptStreaming()
    → IPC to Rust backend
    → backend computes response + signals
    → response returned to frontend
    → stores updated (discourseTurns, currentSignals, signalHistory)
    → SignalMonitor re-renders from currentSignals store
    → EmergentMind updates from emergentStats()
```

## Known Issues (Not Yet Acted On)

1. `EmergentMind.svelte` (2,843 ln) and `EmergentMindVisuals.svelte` (1,921 ln) should be split into sub-component folders
2. 5 components should have sub-folders per convention but don't
3. Status color logic duplicated 6+ times across components — should be extracted to shared utility
