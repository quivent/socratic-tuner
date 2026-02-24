<script>
  /**
   * KVCacheManager - Mind KV cache pool management
   *
   * Visibility and control over the tiered hot/warm mind pool:
   * memory budget usage, load/evict actions, router status.
   */

  import { onMount, onDestroy } from 'svelte';
  import { MINDS } from '../lib/minds/index.js';
  import {
    kvSystemStatus, kvLoadMind, kvEvictMind,
    kvGetMindInfo, kvListWarm,
    kvRouterSave, kvRouterClear, kvClearAll
  } from '../lib/api.js';
  import SystemStatus from './kv-cache-manager/SystemStatus.svelte';
  import MindPoolList from './kv-cache-manager/MindPoolList.svelte';
  import MindDetail from './kv-cache-manager/MindDetail.svelte';
  import RouterStatus from './kv-cache-manager/RouterStatus.svelte';

  let showHelp = false;
  let systemStatus = null;
  let warmMindIds = [];
  let selectedMindId = null;
  let selectedMindInfo = null;
  let loading = false;
  let error = null;
  let pollInterval = null;

  async function refresh() {
    try {
      systemStatus = await kvSystemStatus();
      warmMindIds = await kvListWarm();
      error = null;

      // Refresh selected mind detail if still exists
      if (selectedMindId) {
        const info = await kvGetMindInfo(selectedMindId);
        selectedMindInfo = info || null;
        if (!info) selectedMindId = null;
      }
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    refresh();
    pollInterval = setInterval(refresh, 3000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });

  async function handleSelect(mindId) {
    if (selectedMindId === mindId) {
      selectedMindId = null;
      selectedMindInfo = null;
      return;
    }

    selectedMindId = mindId;
    try {
      selectedMindInfo = await kvGetMindInfo(mindId);
    } catch (e) {
      selectedMindInfo = null;
    }
  }

  async function handleLoad(mindId) {
    loading = true;
    try {
      await kvLoadMind(mindId);
      await refresh();
    } catch (e) {
      error = 'Load failed: ' + String(e);
    } finally {
      loading = false;
    }
  }

  async function handleEvict(mindId) {
    loading = true;
    try {
      await kvEvictMind(mindId);
      if (selectedMindId === mindId) {
        selectedMindInfo = await kvGetMindInfo(mindId);
      }
      await refresh();
    } catch (e) {
      error = 'Evict failed: ' + String(e);
    } finally {
      loading = false;
    }
  }

  async function handleRouterSave() {
    try {
      await kvRouterSave();
      await refresh();
    } catch (e) {
      error = 'Router save failed: ' + String(e);
    }
  }

  async function handleRouterClear() {
    try {
      await kvRouterClear();
      await refresh();
    } catch (e) {
      error = 'Router clear failed: ' + String(e);
    }
  }

  async function handleClearAll() {
    if (!confirm('Clear all KV caches? This will evict all hot minds.')) return;
    loading = true;
    try {
      await kvClearAll();
      selectedMindId = null;
      selectedMindInfo = null;
      await refresh();
    } catch (e) {
      error = 'Clear failed: ' + String(e);
    } finally {
      loading = false;
    }
  }

  function getMindMeta(id) {
    return MINDS.find(m => m.id === id) || null;
  }
</script>

<div class="kv-cache-manager">
  <div class="header">
    <h3>KV Cache</h3>
    <div class="actions">
      {#if loading}
        <span class="loading-indicator">Working...</span>
      {/if}
      <button class="help-btn" class:active={showHelp} on:click={() => showHelp = !showHelp}>?</button>
      <button class="clear-btn" on:click={handleClearAll}>Clear All</button>
    </div>
  </div>

  {#if showHelp}
    <div class="help-panel">
      <div class="help-title">How KV Cache Works</div>
      <div class="help-flow">
        <div class="flow-step">
          <span class="step-num">1</span>
          <div class="step-text">
            <strong>Discourse starts</strong> — a random mind is selected (e.g. Shannon).
            The mind's identity loads as a system prompt.
          </div>
        </div>
        <div class="flow-arrow">|</div>
        <div class="flow-step">
          <span class="step-num">2</span>
          <div class="step-text">
            <strong>You send a prompt</strong> — Rust sends it to the Socratic server
            (127.0.0.1:8081) with <code>session_id</code> = the mind's ID.
          </div>
        </div>
        <div class="flow-arrow">|</div>
        <div class="flow-step">
          <span class="step-num">3</span>
          <div class="step-text">
            <strong>Server preserves the KV cache</strong> — MLX creates a prompt_cache
            for that session. On the next turn with the same mind, cached tokens
            are reused instead of recomputed.
          </div>
        </div>
        <div class="flow-arrow">|</div>
        <div class="flow-step">
          <span class="step-num">4</span>
          <div class="step-text">
            <strong>Mind appears here</strong> — after generation, the mind registers
            in this pool as <em>warm</em>. Use Load to promote to hot (Rust-side memory).
          </div>
        </div>
        <div class="flow-arrow">|</div>
        <div class="flow-step">
          <span class="step-num">5</span>
          <div class="step-text">
            <strong>Session TTL: 5 minutes</strong> — the server evicts unused session
            caches after 5 min. Run another turn to keep a mind's cache alive.
          </div>
        </div>
      </div>
      <div class="help-note">
        <strong>Hot</strong> = KV data in Rust memory (fast).
        <strong>Warm</strong> = registered, cache on server or disk.
        The pool budget (60GB / 25 hot) controls how many minds fit in memory simultaneously.
      </div>
    </div>
  {/if}

  {#if error}
    <div class="error-bar">{error}</div>
  {/if}

  <div class="content">
    {#if systemStatus}
      <SystemStatus memory={systemStatus.memory} />

      <div class="pool-layout">
        <div class="pool-main">
          <MindPoolList
            hotMinds={systemStatus.hot_minds}
            warmMinds={warmMindIds}
            selectedId={selectedMindId}
            onSelect={handleSelect}
            onLoad={handleLoad}
            onEvict={handleEvict}
          />
        </div>

        {#if selectedMindInfo}
          <div class="pool-side">
            <MindDetail
              mind={selectedMindInfo}
              mindMeta={getMindMeta(selectedMindInfo.id)}
              onEvict={handleEvict}
              onLoad={handleLoad}
            />
          </div>
        {/if}
      </div>

      <RouterStatus
        router={systemStatus.router}
        onSave={handleRouterSave}
        onClear={handleRouterClear}
      />
    {:else if !error}
      <div class="loading-state">Loading KV cache status...</div>
    {/if}
  </div>
</div>

<style>
  .kv-cache-manager {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
  }

  h3 {
    margin: 0;
    font-size: 14px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .loading-indicator {
    font-size: 11px;
    color: #fa0;
    animation: pulse 1s ease-in-out infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.4; }
  }

  .help-btn {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: 1px solid #333;
    background: #1a1a24;
    color: #888;
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
    transition: all 0.15s;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .help-btn:hover, .help-btn.active {
    border-color: #4a9;
    color: #4a9;
    background: rgba(68, 170, 153, 0.1);
  }

  .help-panel {
    padding: 16px;
    background: rgba(68, 170, 153, 0.05);
    border-bottom: 1px solid rgba(68, 170, 153, 0.15);
  }

  .help-title {
    font-size: 12px;
    font-weight: bold;
    color: #4a9;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 12px;
  }

  .help-flow {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .flow-step {
    display: flex;
    gap: 10px;
    align-items: flex-start;
  }

  .step-num {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: rgba(68, 170, 153, 0.2);
    color: #4a9;
    font-size: 11px;
    font-weight: bold;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .step-text {
    font-size: 11px;
    color: #aaa;
    line-height: 1.5;
  }

  .step-text strong {
    color: #ccc;
  }

  .step-text code {
    font-size: 10px;
    background: rgba(255, 255, 255, 0.08);
    padding: 1px 4px;
    border-radius: 2px;
    color: #4a9;
  }

  .flow-arrow {
    color: #333;
    text-align: center;
    font-size: 10px;
    padding-left: 5px;
  }

  .help-note {
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid rgba(255, 255, 255, 0.05);
    font-size: 10px;
    color: #888;
    line-height: 1.5;
  }

  .help-note strong {
    color: #ccc;
  }

  .clear-btn {
    padding: 5px 12px;
    border-radius: 4px;
    font-size: 11px;
    cursor: pointer;
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
    transition: all 0.15s;
  }

  .clear-btn:hover {
    border-color: #f44;
    color: #f44;
    background: rgba(244, 68, 68, 0.1);
  }

  .error-bar {
    padding: 8px 16px;
    background: rgba(244, 68, 68, 0.1);
    border-bottom: 1px solid rgba(244, 68, 68, 0.3);
    font-size: 11px;
    color: #f44;
  }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .pool-layout {
    display: flex;
    gap: 16px;
  }

  .pool-main {
    flex: 1;
    min-width: 0;
  }

  .pool-side {
    width: 300px;
    flex-shrink: 0;
  }

  .loading-state {
    text-align: center;
    padding: 40px;
    color: #666;
    font-size: 13px;
  }
</style>
