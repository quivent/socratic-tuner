# Streaming UI Usage Guide

## For Users

### What You'll See

When submitting a prompt in the Discourse Runner:

1. **Initial State**
   - Your question appears immediately
   - Model response shows "Generating..." with blinking text

2. **Streaming State** (NEW)
   - Tokens appear one-by-one as if being typed
   - Animated cursor (▊) follows the text
   - Signal monitor shows "STREAMING" indicator in teal
   - Token count increments in real-time
   - Neural signal oscilloscope updates with each token
   - Signal bars animate as values change

3. **Complete State**
   - Cursor disappears
   - Full response visible
   - Final aggregated signals displayed
   - Layer distribution available on click

### Signal Monitor During Streaming

Watch for these live updates:

- **Dopamine (Gold)**: Spikes during insights/novelty
- **GABA (Blue)**: Decreases during clarity/consolidation
- **Norepinephrine (Red)**: Rises with focus/precision
- **Acetylcholine (Green)**: Peaks during retrieval/attention
- **Serotonin (Purple)**: Indicates stability
- **Glutamate (White)**: Shows raw activation

The oscilloscope traces build up in real-time, showing the signal trajectory as generation progresses.

## For Developers

### Using the Streaming API

```javascript
import { sendPromptStreaming } from '../lib/api.js';

await sendPromptStreaming(
  discourseId,
  prompt,
  turnIdx,

  // Called for each token
  (token, signals) => {
    console.log('Token:', token);
    console.log('Signals:', signals);
    // signals = { dopamine, gaba, ne, ach, serotonin, glutamate, ... }
  },

  // Called when complete
  (response) => {
    console.log('Complete:', response);
  },

  // Called on error
  (error) => {
    console.error('Error:', error);
  }
);
```

### Accessing Streaming Stores

```javascript
import {
  streamingTokens,           // Current accumulated text
  currentGenerationSignals,  // Array of per-token signals
  streamingActive            // Boolean flag
} from '../lib/stores.js';

// React to streaming state
$: if ($streamingActive) {
  console.log('Tokens so far:', $streamingTokens);
  console.log('Signals count:', $currentGenerationSignals.length);
}
```

### Backend Response Format

The backend returns:
```javascript
{
  turn_idx: 0,
  response: "Complete response text...",
  signals: {
    dopamine_peak: 0.75,
    gaba_mean: 0.42,
    ne_mean: 0.58,
    ach_peak: 0.63,
    serotonin_score: 0.51,
    glutamate_mean: 0.48,
    consolidation_weight: 0.82
  },
  layer_distribution: {
    percentages: [0.1, 0.2, ...],  // 80 layers
    top_10_layers: [[72, 5.2], [73, 4.8], ...],
    total_delta: 0.0023
  },
  delta: 0.0023,
  token_signals: [
    {
      turn_idx: 0,
      token_idx: 0,
      dopamine: 0.23,
      gaba: 0.51,
      ne: 0.42,
      ach: 0.38,
      serotonin: 0.50,
      glutamate: 0.45,
      entropy: 2.34,
      perplexity: 10.4,
      attention_sparsity: 0.42
    },
    // ... one per token
  ]
}
```

### Customizing Streaming Behavior

#### Adjust Streaming Speed
In `src/lib/api.js`, modify the delay:
```javascript
// Current: 20-50ms per token
await new Promise(resolve =>
  setTimeout(resolve, 20 + Math.random() * 30)
);

// Faster: 5-15ms
await new Promise(resolve =>
  setTimeout(resolve, 5 + Math.random() * 10)
);

// Slower: 50-100ms
await new Promise(resolve =>
  setTimeout(resolve, 50 + Math.random() * 50)
);
```

#### Disable Streaming
To revert to instant display, use the original `sendPrompt()`:
```javascript
import { sendPrompt } from '../lib/api.js';

const response = await sendPrompt(discourse.id, prompt, turnIdx);
```

### Adding New Signal Visualizations

To add real-time visualization for a specific signal:

1. Subscribe to the signal in your component:
```javascript
import { currentSignals } from '../lib/stores.js';

$: dopamineLevel = $currentSignals.dopamine;
```

2. React to changes:
```javascript
$: if (dopamineLevel > 0.7) {
  // Highlight insight spike
  showInsightIndicator = true;
}
```

3. The store updates automatically during streaming via:
```javascript
// In handleSubmit's onToken callback
currentSignals.set({
  dopamine: signals.dopamine,
  gaba: signals.gaba,
  // ...
});
```

### Performance Considerations

- Streaming adds minimal overhead (setTimeout delays only)
- Signal updates are batched by Svelte's reactivity
- Auto-scrolling is debounced (100ms)
- Canvas animations run at 60fps via requestAnimationFrame

### Future True Streaming

To upgrade to backend-driven streaming:

1. Backend: Emit events during generation
```rust
app.emit_all("generation-token", TokenEvent {
  token: chunk.text,
  signals: compute_signals(&chunk)
})?;
```

2. Frontend: Listen for events
```javascript
import { listen } from '@tauri-apps/api/event';

const unlisten = await listen('generation-token', (event) => {
  const { token, signals } = event.payload;
  onToken(token, signals);
});
```

3. Remove simulation timing from `sendPromptStreaming()`

## Troubleshooting

### Tokens Not Appearing
- Check browser console for errors
- Verify `streamingActive` store is true
- Confirm `onToken` callback is firing

### Signals Not Updating
- Ensure `token_signals` array exists in backend response
- Check SignalMonitor canvas is visible
- Verify reactive statements are subscribed to `$currentSignals`

### Performance Issues
- Reduce streaming delay in api.js
- Disable canvas glow effects in SignalMonitor
- Lower maxPoints in SignalMonitor (currently 200)

## Architecture Overview

```
User submits prompt
       ↓
DiscourseRunner.handleSubmit()
       ↓
sendPromptStreaming(callbacks)
       ↓
Backend send_prompt command → Complete response
       ↓
Frontend simulation loop
       ↓
For each token:
  - onToken(token, signals)
  - Update streamingTokens store
  - Update currentSignals store
  - Trigger SignalMonitor redraw
  - Auto-scroll
       ↓
onComplete(response)
       ↓
Final state with all signals
```

## Key Files

- **API**: `~/socratic-tuner/src/lib/api.js`
- **Stores**: `~/socratic-tuner/src/lib/stores.js`
- **UI**: `~/socratic-tuner/src/components/DiscourseRunner.svelte`
- **Visualization**: `~/socratic-tuner/src/components/SignalMonitor.svelte`
- **Backend**: `~/socratic-tuner/src-tauri/src/generation.rs`
