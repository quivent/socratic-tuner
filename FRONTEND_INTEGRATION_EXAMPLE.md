# Frontend Integration Example for Episodic Memory

## API Integration (JavaScript/Svelte)

### 1. Add Memory API Functions

```javascript
// src/lib/api.js (or create if it doesn't exist)
import { invoke } from '@tauri-apps/api/tauri';

/**
 * Store a turn in episodic memory
 * @param {string} turnId - ID of the turn to store
 * @returns {Promise<void>}
 */
export async function storeTurnMemory(turnId) {
    return await invoke('store_turn_memory', { turnId });
}

/**
 * Retrieve memories relevant to a prompt
 * @param {string} prompt - The prompt to find memories for
 * @param {number} topK - Number of memories to retrieve (default: 5)
 * @returns {Promise<Array>} Array of RetrievedTurn objects
 */
export async function retrieveMemories(prompt, topK = 5) {
    return await invoke('retrieve_memories', { prompt, topK });
}

/**
 * Get episodic memory statistics
 * @returns {Promise<Object>} Memory statistics
 */
export async function getMemoryStats() {
    return await invoke('get_memory_stats');
}

/**
 * Format memories as context string
 * @param {Array} memories - Array of RetrievedTurn objects
 * @param {boolean} full - Whether to include full responses (default: false)
 * @returns {Promise<string>} Formatted context string
 */
export async function formatMemoryContext(memories, full = false) {
    return await invoke('format_memory_context', { memories, full });
}

/**
 * Check if embedding server is available
 * @returns {Promise<boolean>}
 */
export async function checkEmbeddingServer() {
    return await invoke('check_embedding_server');
}
```

### 2. Integrate into DiscourseRunner Component

```svelte
<!-- src/components/DiscourseRunner.svelte -->
<script>
    import { retrieveMemories, storeTurnMemory, formatMemoryContext } from '$lib/api';

    let currentTopic = '';
    let retrievedMemories = [];
    let memoryContext = '';
    let showMemories = false;

    // At session start, retrieve relevant memories
    async function onSessionStart() {
        if (!currentTopic) return;

        try {
            // Retrieve top 5 most similar memories
            retrievedMemories = await retrieveMemories(currentTopic, 5);

            if (retrievedMemories.length > 0) {
                // Format as context
                memoryContext = await formatMemoryContext(retrievedMemories, false);
                showMemories = true;

                console.log(`Retrieved ${retrievedMemories.length} memories for session`);
            }
        } catch (error) {
            console.error('Failed to retrieve memories:', error);
        }
    }

    // After each turn, check if it should be stored
    async function onTurnComplete(turn) {
        try {
            // Quality is computed server-side
            // Turns with quality > 0.5 are stored automatically
            await storeTurnMemory(turn.id);

            console.log(`Stored turn ${turn.id} in episodic memory`);
        } catch (error) {
            // Not critical - just log
            console.warn('Failed to store turn in memory:', error);
        }
    }

    // Inject memory context into prompt (optional)
    function buildPromptWithContext(userPrompt) {
        if (memoryContext) {
            return memoryContext + userPrompt;
        }
        return userPrompt;
    }
</script>

<div class="discourse-runner">
    {#if showMemories && retrievedMemories.length > 0}
        <div class="memory-panel">
            <h3>Relevant Memories ({retrievedMemories.length})</h3>
            {#each retrievedMemories as memory, i}
                <div class="memory-item">
                    <div class="memory-header">
                        Memory {i + 1}
                        <span class="similarity">Similarity: {memory.similarity.toFixed(2)}</span>
                        <span class="quality">Quality: {memory.quality_score.toFixed(2)}</span>
                    </div>
                    <div class="memory-response">
                        {memory.response.substring(0, 200)}...
                    </div>
                </div>
            {/each}
        </div>
    {/if}

    <!-- Rest of your discourse runner UI -->
</div>

<style>
    .memory-panel {
        background: #f5f5f5;
        border: 1px solid #ddd;
        border-radius: 8px;
        padding: 16px;
        margin-bottom: 20px;
    }

    .memory-item {
        background: white;
        border: 1px solid #e0e0e0;
        border-radius: 4px;
        padding: 12px;
        margin-bottom: 8px;
    }

    .memory-header {
        font-weight: 600;
        margin-bottom: 8px;
        display: flex;
        gap: 12px;
        align-items: center;
    }

    .similarity {
        background: #4caf50;
        color: white;
        padding: 2px 8px;
        border-radius: 12px;
        font-size: 0.85em;
    }

    .quality {
        background: #2196f3;
        color: white;
        padding: 2px 8px;
        border-radius: 12px;
        font-size: 0.85em;
    }

    .memory-response {
        color: #666;
        font-size: 0.9em;
        line-height: 1.4;
    }
</style>
```

### 3. Add Memory Statistics Dashboard

```svelte
<!-- src/components/MemoryStats.svelte -->
<script>
    import { onMount } from 'svelte';
    import { getMemoryStats } from '$lib/api';

    let stats = {
        total_memories: 0,
        total_with_embeddings: 0,
        avg_quality: 0,
        storage_size_mb: 0
    };

    onMount(async () => {
        await loadStats();
    });

    async function loadStats() {
        try {
            stats = await getMemoryStats();
        } catch (error) {
            console.error('Failed to load memory stats:', error);
        }
    }
</script>

<div class="memory-stats">
    <h3>Episodic Memory Statistics</h3>
    <div class="stats-grid">
        <div class="stat-item">
            <div class="stat-label">Total Memories</div>
            <div class="stat-value">{stats.total_memories}</div>
        </div>
        <div class="stat-item">
            <div class="stat-label">With Embeddings</div>
            <div class="stat-value">{stats.total_with_embeddings}</div>
        </div>
        <div class="stat-item">
            <div class="stat-label">Avg Quality</div>
            <div class="stat-value">{stats.avg_quality.toFixed(2)}</div>
        </div>
        <div class="stat-item">
            <div class="stat-label">Storage (MB)</div>
            <div class="stat-value">{stats.storage_size_mb.toFixed(1)}</div>
        </div>
    </div>
    <button on:click={loadStats}>Refresh</button>
</div>

<style>
    .memory-stats {
        background: white;
        border: 1px solid #ddd;
        border-radius: 8px;
        padding: 20px;
    }

    .stats-grid {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
        gap: 16px;
        margin: 16px 0;
    }

    .stat-item {
        text-align: center;
        padding: 16px;
        background: #f9f9f9;
        border-radius: 4px;
    }

    .stat-label {
        color: #666;
        font-size: 0.9em;
        margin-bottom: 8px;
    }

    .stat-value {
        font-size: 2em;
        font-weight: 600;
        color: #333;
    }

    button {
        margin-top: 12px;
        padding: 8px 16px;
        background: #2196f3;
        color: white;
        border: none;
        border-radius: 4px;
        cursor: pointer;
    }

    button:hover {
        background: #1976d2;
    }
</style>
```

## Usage Flow

1. **Session Start**:
   - User enters topic/question
   - Frontend calls `retrieveMemories(topic, 5)`
   - Displays retrieved memories in panel
   - Optionally injects context into first prompt

2. **During Discourse**:
   - Each turn completes
   - Frontend calls `storeTurnMemory(turn.id)`
   - Server computes quality (DA × (1-GABA) × NE)
   - Only stores if quality > 0.5

3. **Memory Panel**:
   - Shows similarity score (0-1)
   - Shows quality score (0-1)
   - Shows truncated response preview
   - User can expand to see full memory

## Type Definitions (TypeScript)

```typescript
interface RetrievedTurn {
    turn_id: string;
    discourse_id: string;
    turn_idx: number;
    prompt: string;
    response: string;
    signals: TurnSignals;
    quality_score: number;
    similarity: number;
    delta: number;
}

interface MemoryStats {
    total_memories: number;
    total_with_embeddings: number;
    avg_quality: number;
    storage_size_mb: number;
}
```

## Testing

1. Start MLX server with embeddings endpoint
2. Run discourse and complete several turns
3. Check SQLite database for stored embeddings
4. Start new session with related topic
5. Verify memories are retrieved and displayed

## Performance Notes

- Embedding generation: ~50-200ms per turn
- Storage: ~10-50ms per turn
- Retrieval: O(N) in number of stored turns
  - 100 turns: ~10-20ms
  - 1000 turns: ~50-100ms
  - 10000 turns: ~500ms-1s (consider ANN algorithms)

## Future Enhancements

1. **Contextual Injection**: Automatically prepend memories to prompts
2. **Memory Filtering**: Filter by discourse, date range, quality
3. **Memory Visualization**: Graph similar memories
4. **Feedback Loop**: Let users mark helpful memories
5. **Cross-Session Themes**: Identify recurring topics
