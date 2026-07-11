<script>
  /**
   * ProcessTable — ML process table with kill buttons.
   * Receives processes from parent (via watchdog status).
   */

  import { terminateProcess } from '../../lib/resourceApi.js';

  export let processes = [];

  let killing = {};

  async function killProcess(pid) {
    killing[pid] = true;
    try {
      await terminateProcess(pid);
    } catch (e) {
      console.error(`Failed to kill PID ${pid}:`, e);
    }
    // Parent will refresh on next poll cycle
    setTimeout(() => { killing[pid] = false; }, 2000);
  }

  function fmtMB(bytes) {
    if (bytes == null) return '—';
    return (bytes / (1024 * 1024)).toFixed(0);
  }
</script>

<section class="process-table">
  <div class="section-header">
    <h2>ML Processes</h2>
    <span class="count">{processes.length}</span>
  </div>

  {#if processes.length === 0}
    <div class="empty">No ML processes detected</div>
  {:else}
    <table>
      <thead>
        <tr>
          <th>Process</th>
          <th>PID</th>
          <th class="right">Memory (MB)</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each processes as proc}
          <tr>
            <td class="name">{proc.name || 'unknown'}</td>
            <td class="pid">{proc.pid}</td>
            <td class="right mono">{fmtMB(proc.memory_bytes ?? proc.memory)}</td>
            <td>
              <button
                class="kill-btn"
                disabled={killing[proc.pid]}
                on:click={() => killProcess(proc.pid)}
              >
                {killing[proc.pid] ? '...' : 'Kill'}
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<style>
  .process-table {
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

  .count {
    font-size: 11px;
    padding: 1px 7px;
    border-radius: 10px;
    background: var(--bg-tertiary, #1a1a24);
    color: var(--text-muted, #888);
    font-family: monospace;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }

  th {
    text-align: left;
    padding: 6px 8px;
    color: var(--text-muted, #888);
    font-weight: 600;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  td {
    padding: 6px 8px;
    color: var(--text-secondary, #ccc);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .name {
    font-weight: 500;
    color: var(--text-primary, #fff);
  }

  .pid {
    font-family: monospace;
    color: var(--text-muted, #888);
  }

  .right {
    text-align: right;
  }

  .mono {
    font-family: monospace;
  }

  .kill-btn {
    font-size: 10px;
    padding: 2px 8px;
    border: 1px solid var(--accent-error, #f44);
    border-radius: 3px;
    background: transparent;
    color: var(--accent-error, #f44);
    cursor: pointer;
    transition: background 0.15s;
  }

  .kill-btn:hover:not(:disabled) {
    background: rgba(244, 68, 68, 0.15);
  }

  .kill-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .empty {
    padding: 20px;
    text-align: center;
    color: var(--text-muted, #888);
    font-size: 12px;
  }
</style>
