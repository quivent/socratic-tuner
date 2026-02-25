<script>
  /**
   * SessionBrowser.svelte — List, load, and delete saved session files.
   *
   * Dispatches:
   *   sessionLoaded: { turns, sessionId, model, filename }
   */

  import { createEventDispatcher, onMount } from 'svelte';
  import {
    ttListSavedSessions, ttLoadSavedSession, ttDeleteSavedSession
  } from '../../lib/torchTunerApi.js';

  export let open = false;

  const dispatch = createEventDispatcher();

  let sessions = [];
  let loading = false;
  let loadingFile = null;
  let error = null;

  $: if (open) refresh();

  async function refresh() {
    loading = true;
    error = null;
    try {
      sessions = await ttListSavedSessions();
    } catch (e) {
      error = e.toString();
      sessions = [];
    } finally {
      loading = false;
    }
  }

  async function handleLoad(filename) {
    loadingFile = filename;
    error = null;
    try {
      const result = await ttLoadSavedSession(filename);
      dispatch('sessionLoaded', {
        sessionId: result.session_id,
        model: result.model,
        turns: result.turns,
        filename,
      });
      open = false;
    } catch (e) {
      error = e.toString();
    } finally {
      loadingFile = null;
    }
  }

  async function handleDelete(filename) {
    try {
      await ttDeleteSavedSession(filename);
      sessions = sessions.filter(s => s.filename !== filename);
    } catch (e) {
      error = e.toString();
    }
  }

  function fmtSize(bytes) {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  function fmtDate(iso) {
    if (!iso) return '\u2014';
    try {
      const d = new Date(iso);
      return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
        + ' ' + d.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
    } catch {
      return iso.slice(0, 16);
    }
  }

  function fmtDa(v) {
    if (v == null || v === 0) return '\u2014';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    return v.toExponential(2);
  }
</script>

{#if open}
  <div class="session-browser">
    <div class="sb-header">
      <span class="sb-title">Saved Sessions</span>
      <button class="sb-close" on:click={() => open = false}>&times;</button>
    </div>

    {#if loading}
      <div class="sb-loading">Loading...</div>
    {:else if error}
      <div class="sb-error">{error}</div>
    {:else if sessions.length === 0}
      <div class="sb-empty">No saved sessions found.</div>
    {:else}
      <div class="sb-list">
        {#each sessions as s}
          <div class="sb-item" class:auto={s.auto_saved}>
            <div class="sb-row-main">
              <span class="sb-date">{fmtDate(s.created)}</span>
              <span class="sb-turns">{s.total_turns} turn{s.total_turns !== 1 ? 's' : ''}</span>
              <span class="sb-da" style="color: #f87171">DA: {fmtDa(s.avg_da)}</span>
              <span class="sb-size">{fmtSize(s.size_bytes)}</span>
            </div>
            <div class="sb-row-meta">
              {#if s.auto_saved}<span class="sb-tag auto">auto</span>{/if}
              {#if s.model}<span class="sb-model" title={s.model}>{s.model.split('/').pop().slice(0, 30)}</span>{/if}
            </div>
            <div class="sb-row-actions">
              <button
                class="sb-load"
                on:click={() => handleLoad(s.filename)}
                disabled={loadingFile != null}
              >
                {loadingFile === s.filename ? 'Loading...' : 'Load'}
              </button>
              <button class="sb-delete" on:click={() => handleDelete(s.filename)} title="Delete">&times;</button>
            </div>
          </div>
        {/each}
      </div>
    {/if}

    <div class="sb-footer">
      <span class="sb-count">{sessions.length} session{sessions.length !== 1 ? 's' : ''}</span>
      <button class="sb-refresh" on:click={refresh}>Refresh</button>
    </div>
  </div>
{/if}

<style>
  .session-browser {
    border: 1px solid var(--border-secondary);
    border-radius: 6px;
    background: var(--bg-tertiary);
    animation: fadeIn 0.15s;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    max-height: 300px;
  }

  .sb-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border-primary);
    background: var(--bg-secondary);
  }

  .sb-title {
    font-size: 11px;
    font-weight: 700;
    color: var(--text-secondary);
  }

  .sb-close {
    background: none;
    border: none;
    color: var(--text-muted);
    font-size: 16px;
    cursor: pointer;
    padding: 0 4px;
    line-height: 1;
  }

  .sb-close:hover { color: var(--text-primary); }

  .sb-loading, .sb-empty, .sb-error {
    padding: 16px;
    text-align: center;
    font-size: 11px;
    color: var(--text-muted);
  }

  .sb-error { color: #f87171; }

  .sb-list {
    overflow-y: auto;
    flex: 1;
    min-height: 0;
  }

  .sb-item {
    padding: 6px 10px;
    border-bottom: 1px solid var(--border-primary);
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .sb-item:last-child { border-bottom: none; }

  .sb-item:hover { background: rgba(255, 255, 255, 0.02); }

  .sb-row-main {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    font-family: monospace;
  }

  .sb-date { color: var(--text-secondary); min-width: 100px; }
  .sb-turns { color: var(--text-muted); }
  .sb-da { font-weight: 600; }
  .sb-size { color: var(--text-disabled); margin-left: auto; font-size: 10px; }

  .sb-row-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 9px;
  }

  .sb-tag {
    padding: 1px 4px;
    border-radius: 2px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .sb-tag.auto {
    background: rgba(251, 191, 36, 0.15);
    color: #fbbf24;
  }

  .sb-model {
    color: var(--text-disabled);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sb-row-actions {
    display: flex;
    gap: 4px;
    margin-top: 2px;
  }

  .sb-load {
    padding: 2px 10px;
    border: 1px solid #60a5fa;
    border-radius: 3px;
    background: rgba(96, 165, 250, 0.1);
    color: #60a5fa;
    font-size: 10px;
    font-weight: 600;
    cursor: pointer;
  }

  .sb-load:hover:not(:disabled) { background: rgba(96, 165, 250, 0.2); }
  .sb-load:disabled { opacity: 0.3; cursor: not-allowed; }

  .sb-delete {
    padding: 2px 6px;
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    background: none;
    color: var(--text-disabled);
    font-size: 12px;
    cursor: pointer;
  }

  .sb-delete:hover { color: #f87171; border-color: #f87171; }

  .sb-footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 4px 10px;
    border-top: 1px solid var(--border-primary);
    background: var(--bg-secondary);
  }

  .sb-count {
    font-size: 10px;
    color: var(--text-disabled);
  }

  .sb-refresh {
    padding: 2px 8px;
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    background: var(--bg-tertiary);
    color: var(--text-muted);
    font-size: 10px;
    cursor: pointer;
  }

  .sb-refresh:hover { color: var(--text-secondary); }

  @keyframes fadeIn {
    from { opacity: 0; transform: translateY(4px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>
