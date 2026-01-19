# Frontend Updates: Real Training, Steering, and Memory

## Summary

Updated the Svelte frontend to display real training metrics, steering vector controls, and episodic memory retrieval.

## New Components Created

### 1. SteeringControls.svelte (`/src/components/SteeringControls.svelte`)

**Features:**
- Extract steering vectors from discourse sessions
- Apply/remove steering vectors with adjustable scale (0.1x - 3.0x)
- Real-time status display (ACTIVE/INACTIVE)
- Quality threshold control for extraction
- Auto-apply after extraction
- Error handling and status refresh

**API Endpoints Used:**
- `extractSteeringVector(discourseId, qualityThreshold)` - Extract vector from session
- `applySteeringVector(vectorPath, scale)` - Apply vector with scale
- `removeSteeringVector()` - Remove active vector
- `getSteeringStatus()` - Get current status

**Visual Design:**
- Blue theme (#4169E1)
- Green active indicator (#32CD32)
- Compact panel layout
- Smooth animations

### 2. MemoryPanel.svelte (`/src/components/MemoryPanel.svelte`)

**Features:**
- Auto-search memories based on current prompt (debounced 500ms)
- Display top 5 similar memories
- Show quality scores and similarity percentages
- Display neurotransmitter signals from memories (DA, GABA, NE)
- Memory statistics (total count, average quality)
- Timestamp display
- Truncated text preview (prompt: 100 chars, response: 150 chars)

**API Endpoints Used:**
- `retrieveMemories(prompt, topK)` - Search for similar memories
- `getMemoryStats()` - Get memory database statistics
- `storeTurnMemory(turnId)` - Store turn in memory (optional)

**Visual Design:**
- Purple theme (#9370DB)
- Similarity badges (green > 70%, yellow > 50%, orange > 30%)
- Fading opacity for lower-ranked results
- Scrollable memory list

## Modified Components

### 3. api.js (`/src/lib/api.js`)

**Added Sections:**

```javascript
// TRAINING - Updated signature
export async function triggerConsolidation(discourseId, adapterName, parentAdapterId = null)
// Returns: {
//   adapter_id, adapter_path, turns_used,
//   before_perplexity, after_perplexity, improvement,
//   parent_adapter
// }

// STEERING VECTORS
export async function extractSteeringVector(discourseId, qualityThreshold = 0.6)
export async function applySteeringVector(vectorPath, scale = 1.0)
export async function removeSteeringVector()
export async function getSteeringStatus()

// EPISODIC MEMORY
export async function storeTurnMemory(turnId)
export async function retrieveMemories(prompt, topK = 5)
export async function getMemoryStats()
```

### 4. stores.js (`/src/lib/stores.js`)

**Added Stores:**

```javascript
// Steering state
export const steeringActive = writable(false);
export const steeringScale = writable(1.0);
export const currentSteeringVector = writable(null);

// Memory state
export const retrievedMemories = writable([]);
export const memoryStats = writable({ total: 0, avgQuality: 0 });

// Training state
export const lastTrainingResult = writable(null);
export const trainingInProgress = writable(false);
```

### 5. ControlPanel.svelte (`/src/components/ControlPanel.svelte`)

**Changes:**
1. Import new components: `SteeringControls`, `MemoryPanel`
2. Import new stores: `lastTrainingResult`, `trainingInProgress`
3. Updated `runConsolidation()` to set training result stores
4. Added real metrics display in consolidation result:
   - Turns Used
   - Before Perplexity
   - After Perplexity
   - Improvement Percentage (with color coding)
   - Parent Adapter (if exists)
5. Added two new panel sections in the grid:
   - Steering Controls panel
   - Memory Panel
6. Added styling for metrics display

**Updated Consolidation Result Display:**
```svelte
<div class="metrics-display">
  <div class="metric-row">Turns Used: {turns_used}</div>
  <div class="metric-row">Before Perplexity: {before_perplexity}</div>
  <div class="metric-row">After Perplexity: {after_perplexity}</div>
  <div class="metric-row improvement positive">
    Improvement: {improvement * 100}%
  </div>
</div>
```

### 6. TrainingReports.svelte (`/src/components/TrainingReports.svelte`)

**Changes:**
1. Import `lastTrainingResult`, `activeDiscourse` stores
2. Added reactive statement to append new training results:
   - Creates new run entry when `$lastTrainingResult` updates
   - Includes real metrics: turns_used, before/after perplexity, improvement
   - Auto-selects new run
3. Prepared structure for real perplexity metrics display

### 7. DiscourseRunner.svelte (`/src/components/DiscourseRunner.svelte`)

**Changes:**
1. Import `MemoryPanel` component
2. Import `retrievedMemories` store
3. Added memory sidebar toggle button in header
4. Added `showMemories` state (default: true)
5. Updated layout to two-column:
   - Main messages column (flex: 1)
   - Memory sidebar (320px width)
6. Memory panel displays and auto-searches based on current input
7. Optional memory storage after turn completion (commented out)

**Layout Structure:**
```
┌─────────────────────────────────────────┐
│ Header [Toggle Memories Button]        │
├──────────────────────┬──────────────────┤
│                      │                  │
│  Messages            │  Memory Panel    │
│  (chat interface)    │  (auto-search)   │
│                      │                  │
│  Input Area          │                  │
└──────────────────────┴──────────────────┘
```

## API Contract

### Expected Backend Responses

#### Consolidation (triggerConsolidation)
```json
{
  "adapter_id": "string",
  "adapter_path": "string",
  "turns_used": 15,
  "before_perplexity": 12.45,
  "after_perplexity": 10.23,
  "improvement": 0.178,
  "parent_adapter": "parent_id" // optional
}
```

#### Steering Status (getSteeringStatus)
```json
{
  "active": true,
  "vector_path": "/path/to/vector.npz",
  "scale": 1.5
}
```

#### Memory Retrieval (retrieveMemories)
```json
[
  {
    "prompt": "What is...?",
    "response": "The answer is...",
    "similarity": 0.87,
    "quality_score": 0.72,
    "signals": {
      "dopamine_peak": 0.65,
      "gaba_mean": 0.45,
      "ne_mean": 0.34
    },
    "timestamp": "2026-01-18T19:30:00Z" // optional
  }
]
```

#### Memory Stats (getMemoryStats)
```json
{
  "total": 245,
  "avgQuality": 0.68
}
```

## UI/UX Features

### Steering Controls
- Visual feedback for active/inactive state
- Smooth scale adjustment (0.1 - 3.0x)
- Quality threshold slider (0.1 - 1.0)
- Automatic status refresh
- Clear error messaging

### Memory Panel
- Auto-search on typing (debounced)
- Minimum 10 characters to search
- Similarity-based ranking
- Quality color coding
- Signal visualization
- Graceful empty states

### Training Metrics
- Real perplexity measurements
- Improvement percentage calculation
- Visual improvement indicator (green if positive)
- Parent adapter lineage tracking

## File Structure

```
socratic-tuner/
├── src/
│   ├── components/
│   │   ├── SteeringControls.svelte     [NEW]
│   │   ├── MemoryPanel.svelte          [NEW]
│   │   ├── ControlPanel.svelte         [MODIFIED]
│   │   ├── TrainingReports.svelte      [MODIFIED]
│   │   └── DiscourseRunner.svelte      [MODIFIED]
│   └── lib/
│       ├── api.js                       [MODIFIED]
│       └── stores.js                    [MODIFIED]
└── FRONTEND_UPDATES_SUMMARY.md         [NEW]
```

## Integration Points

### In ControlPanel:
- SteeringControls receives `discourseId={$activeDiscourse?.id}`
- MemoryPanel receives `currentPrompt=""` (static, not searching)
- Both components appear as new panel sections in the grid

### In DiscourseRunner:
- MemoryPanel receives `currentPrompt={inputText}` and `autoSearch={true}`
- Memory panel appears in sidebar (toggleable)
- Auto-searches as user types their prompt

## Visual Themes

| Component | Primary Color | Border Color | Active Color |
|-----------|---------------|--------------|--------------|
| Steering  | #4169E1 (Blue) | #4169E1 | #32CD32 (Green) |
| Memory    | #9370DB (Purple) | #9370DB | - |
| Training  | #9C27B0 (Purple) | - | #4a9 (Teal) |

## Testing Checklist

- [ ] Steering vector extraction works with real discourse
- [ ] Steering vector apply/remove toggles correctly
- [ ] Scale adjustment updates applied vector
- [ ] Memory search returns relevant results
- [ ] Memory stats display correctly
- [ ] Training shows real perplexity metrics
- [ ] Improvement percentage calculated correctly
- [ ] Memory panel auto-searches on input
- [ ] Memory sidebar toggles in DiscourseRunner
- [ ] All error states display properly

## Next Steps

1. Backend must implement the new API endpoints
2. Test real training flow with perplexity calculation
3. Test steering vector extraction from high-quality turns
4. Test memory retrieval with vector embeddings
5. Add memory storage trigger (currently commented out)
6. Consider adding batch memory storage option
7. Add export functionality for training reports

## Performance Considerations

- Memory search is debounced (500ms) to reduce API calls
- Memory panel limits to top 5 results
- Component-level state management
- Efficient store subscriptions
- CSS transitions for smooth UX
