<script>
  /**
   * SystemMemory — Memory bar + watchdog status badge + toggle.
   * Receives memory and watchdog data as props (parent polls).
   */

  import MemoryBar from 'macos-memory-monitor/svelte/MemoryBar.svelte';
  import { setWatchdogEnabled } from '../../lib/resourceApi.js';

  export let memory = null;
  export let watchdog = null;

  const levelColors = {
    OK: '#4CAF50',
    WARN: '#fa0',
    DANGER: '#f44',
    CRITICAL: '#d00',
  };

  async function toggleWatchdog() {
    if (!watchdog) return;
    try {
      await setWatchdogEnabled(!watchdog.enabled);
    } catch (e) {
      console.error('Failed to toggle watchdog:', e);
    }
  }
</script>

<section class="system-memory">
  <div class="section-header">
    <h2>System Memory</h2>
    {#if watchdog}
      <span class="badge" style="background: {levelColors[watchdog.alert_level] || '#666'}">
        {watchdog.alert_level || 'UNKNOWN'}
      </span>
    {/if}
  </div>

  {#if memory}
    <MemoryBar {memory} />
  {:else}
    <div class="placeholder">Loading memory stats...</div>
  {/if}

  {#if watchdog}
    <div class="watchdog-row">
      <span class="label">Memory watchdog auto-kill</span>
      <button class="toggle-btn" class:active={watchdog.enabled} on:click={toggleWatchdog}>
        {watchdog.enabled ? 'ON' : 'OFF'}
      </button>
      <span class="mem-pct">{(watchdog.memory_pressure_pct ?? 0).toFixed(1)}% pressure</span>
    </div>
  {/if}
</section>

<style>
  .system-memory {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 16px;
  }

  .section-header {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 12px;
  }

  h2 {
    margin: 0;
    font-size: 15px;
    color: var(--text-primary, #fff);
  }

  .badge {
    font-size: 10px;
    font-weight: 700;
    padding: 2px 8px;
    border-radius: 4px;
    color: #000;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .watchdog-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 12px;
    font-size: 12px;
    color: var(--text-muted, #888);
  }

  .toggle-btn {
    font-size: 10px;
    padding: 2px 10px;
    border: 1px solid var(--border-secondary, #333);
    border-radius: 4px;
    background: var(--bg-tertiary, #1a1a24);
    color: var(--text-muted, #888);
    cursor: pointer;
  }

  .toggle-btn.active {
    background: rgba(76, 175, 80, 0.2);
    border-color: #4CAF50;
    color: #4CAF50;
  }

  .mem-pct {
    margin-left: auto;
    font-family: monospace;
    font-size: 11px;
  }

  .label {
    color: var(--text-secondary, #ccc);
  }

  .placeholder {
    padding: 20px;
    text-align: center;
    color: var(--text-muted, #888);
    font-size: 12px;
  }
</style>
