<script>
  /**
   * MemoryPanel - Episodic memory retrieval and display
   *
   * Features:
   * - Auto-search memories based on current prompt
   * - Display similar memories with quality scores
   * - Show neurotransmitter signal patterns from memories
   * - Memory statistics
   */

  import { onMount } from 'svelte';
  import { retrieveMemories, getMemoryStats, storeTurnMemory } from '../lib/api';
  import { retrievedMemories, memoryStats } from '../lib/stores';
  import { NEUROTRANSMITTERS } from '../lib/neurotransmitters';

  export let currentPrompt = '';
  export let autoSearch = true;

  let loading = false;
  let error = null;
  let searchDebounce;

  onMount(async () => {
    await refreshStats();
  });

  async function refreshStats() {
    try {
      const stats = await getMemoryStats();
      memoryStats.set(stats);
    } catch (e) {
      console.warn('Could not fetch memory stats:', e);
    }
  }

  async function searchMemories() {
    if (!currentPrompt || currentPrompt.length < 10) {
      retrievedMemories.set([]);
      return;
    }

    loading = true;
    error = null;

    try {
      const memories = await retrieveMemories(currentPrompt, 5);
      retrievedMemories.set(memories);
    } catch (e) {
      error = e.toString();
      console.error('Memory search failed:', e);
    } finally {
      loading = false;
    }
  }

  // Auto-search when prompt changes
  $: if (autoSearch && currentPrompt) {
    clearTimeout(searchDebounce);
    searchDebounce = setTimeout(searchMemories, 500);
  }

  function formatDate(timestamp) {
    return new Date(timestamp).toLocaleString();
  }

  function getQualityColor(quality) {
    if (quality >= 0.7) return '#32CD32';
    if (quality >= 0.5) return '#FFD700';
    if (quality >= 0.3) return '#FFA500';
    return '#888';
  }

  function truncateText(text, maxLength = 150) {
    if (text.length <= maxLength) return text;
    return text.slice(0, maxLength) + '...';
  }
</script>

<div class="memory-panel">
  <div class="header">
    <h3>
      <span class="icon">🧠</span>
      Episodic Memory
    </h3>
    <button class="refresh-btn" on:click={refreshStats} title="Refresh stats">
      🔄
    </button>
  </div>

  <div class="stats">
    <div class="stat-item">
      <span class="stat-icon">📚</span>
      <span class="stat-value">{$memoryStats.total || 0}</span>
      <span class="stat-label">Memories</span>
    </div>
    <div class="stat-item">
      <span class="stat-icon">⭐</span>
      <span class="stat-value">{(($memoryStats.avgQuality || 0) * 100).toFixed(0)}%</span>
      <span class="stat-label">Avg Quality</span>
    </div>
  </div>

  {#if currentPrompt && currentPrompt.length < 10}
    <div class="hint">
      <p>Enter at least 10 characters to search memories...</p>
    </div>
  {:else if loading}
    <div class="loading">
      <div class="loading-spinner"></div>
      <p>Searching memories...</p>
    </div>
  {:else if error}
    <div class="error-message">
      <span class="error-icon">⚠️</span>
      {error}
    </div>
  {:else if $retrievedMemories.length > 0}
    <div class="memories">
      {#each $retrievedMemories as memory, i}
        <div class="memory-item" style="opacity: {1 - i * 0.12}">
          <div class="memory-header">
            <div class="similarity-badge" style="background: {getQualityColor(memory.similarity)}">
              {(memory.similarity * 100).toFixed(0)}% match
            </div>
            <div class="quality-badge" style="color: {getQualityColor(memory.quality_score)}">
              Q: {(memory.quality_score * 100).toFixed(0)}%
            </div>
          </div>

          <div class="memory-content">
            <div class="memory-prompt">
              <strong>Q:</strong> {truncateText(memory.prompt, 100)}
            </div>
            <div class="memory-response">
              <strong>A:</strong> {truncateText(memory.response, 150)}
            </div>
          </div>

          <div class="memory-signals">
            <div class="signal-badge" style="color: #FFD700">
              <span class="signal-icon">{NEUROTRANSMITTERS.dopamine.icon}</span>
              <span class="signal-value">{memory.signals.dopamine_peak.toFixed(2)}</span>
            </div>
            <div class="signal-badge" style="color: #4169E1">
              <span class="signal-icon">{NEUROTRANSMITTERS.gaba.icon}</span>
              <span class="signal-value">{memory.signals.gaba_mean.toFixed(2)}</span>
            </div>
            <div class="signal-badge" style="color: #DC143C">
              <span class="signal-icon">{NEUROTRANSMITTERS.ne.icon}</span>
              <span class="signal-value">{memory.signals.ne_mean.toFixed(2)}</span>
            </div>
          </div>

          {#if memory.timestamp}
            <div class="memory-meta">
              <span class="timestamp">{formatDate(memory.timestamp)}</span>
            </div>
          {/if}
        </div>
      {/each}
    </div>
  {:else}
    <div class="empty">
      <div class="empty-icon">🔍</div>
      <p>No relevant memories found</p>
    </div>
  {/if}
</div>

<style>
  .memory-panel {
    background: #0d0d12;
    border: 1px solid #9370DB;
    border-radius: 8px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    max-height: 400px;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    background: rgba(147, 112, 219, 0.1);
    border-bottom: 1px solid #9370DB;
  }

  .header h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
    font-size: 14px;
    color: #fff;
  }

  .icon {
    font-size: 16px;
  }

  .refresh-btn {
    width: 28px;
    height: 28px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    cursor: pointer;
    font-size: 14px;
    transition: all 0.2s;
  }

  .refresh-btn:hover {
    border-color: #9370DB;
    transform: rotate(90deg);
  }

  .stats {
    display: flex;
    gap: 16px;
    padding: 12px 16px;
    background: rgba(255, 255, 255, 0.02);
    border-bottom: 1px solid #1a1a24;
  }

  .stat-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    flex: 1;
  }

  .stat-icon {
    font-size: 16px;
  }

  .stat-value {
    font-size: 16px;
    font-weight: bold;
    color: #9370DB;
    font-family: monospace;
  }

  .stat-label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .hint,
  .loading,
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 24px;
    color: #666;
    text-align: center;
  }

  .hint p,
  .loading p,
  .empty p {
    margin: 0;
    font-size: 12px;
  }

  .loading-spinner {
    width: 24px;
    height: 24px;
    border: 3px solid rgba(147, 112, 219, 0.3);
    border-top-color: #9370DB;
    border-radius: 50%;
    animation: spin 1s linear infinite;
    margin-bottom: 12px;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .empty-icon {
    font-size: 32px;
    margin-bottom: 8px;
    opacity: 0.5;
  }

  .error-message {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 16px;
    padding: 10px 12px;
    background: rgba(244, 68, 68, 0.1);
    border: 1px solid #f44;
    border-radius: 6px;
    color: #f44;
    font-size: 11px;
  }

  .error-icon {
    font-size: 14px;
  }

  .memories {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .memory-item {
    background: rgba(147, 112, 219, 0.05);
    border: 1px solid rgba(147, 112, 219, 0.2);
    border-radius: 6px;
    padding: 12px;
    transition: all 0.2s;
  }

  .memory-item:hover {
    background: rgba(147, 112, 219, 0.08);
    border-color: rgba(147, 112, 219, 0.4);
  }

  .memory-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  .similarity-badge {
    padding: 3px 8px;
    border-radius: 10px;
    font-size: 10px;
    font-weight: bold;
    color: #000;
  }

  .quality-badge {
    font-size: 10px;
    font-weight: bold;
    font-family: monospace;
  }

  .memory-content {
    margin-bottom: 8px;
  }

  .memory-prompt,
  .memory-response {
    font-size: 11px;
    line-height: 1.4;
    margin-bottom: 4px;
  }

  .memory-prompt {
    color: #888;
  }

  .memory-prompt strong,
  .memory-response strong {
    color: #9370DB;
    margin-right: 4px;
  }

  .memory-response {
    color: #ccc;
  }

  .memory-signals {
    display: flex;
    gap: 12px;
    padding-top: 8px;
    border-top: 1px solid rgba(255, 255, 255, 0.05);
  }

  .signal-badge {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 10px;
    font-family: monospace;
  }

  .signal-icon {
    font-size: 12px;
  }

  .signal-value {
    font-weight: bold;
  }

  .memory-meta {
    margin-top: 6px;
    padding-top: 6px;
    border-top: 1px solid rgba(255, 255, 255, 0.05);
  }

  .timestamp {
    font-size: 9px;
    color: #555;
  }
</style>
