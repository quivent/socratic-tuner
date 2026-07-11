<script>
  export let logs = [];
  let showLogs = false;
</script>

<section class="log-section">
  <button class="log-toggle" on:click={() => showLogs = !showLogs}>
    <span class="toggle-arrow">{showLogs ? '▼' : '▶'}</span>
    Activity Log
    {#if logs.length > 0}<span class="log-count">{logs.length}</span>{/if}
  </button>
  {#if showLogs}
    <div class="log-container">
      {#each logs as entry}
        <div class="log-entry" class:error={entry.type === 'error'} class:success={entry.type === 'success'} class:warning={entry.type === 'warning'}>
          <span class="log-time">{entry.time}</span>
          <span class="log-msg">{entry.msg}</span>
        </div>
      {:else}
        <span class="log-empty">No activity yet</span>
      {/each}
    </div>
  {/if}
</section>

<style>
  .log-section { padding: 0; overflow: hidden; background: #1e1e1e; border-radius: 6px; }
  .log-toggle { width: 100%; display: flex; align-items: center; gap: 5px; padding: 6px 10px; background: none; border: none; color: #888; font-size: 11px; cursor: pointer; }
  .log-toggle:hover { background: #252525; }
  .toggle-arrow { font-size: 9px; color: #555; }
  .log-count { margin-left: auto; padding: 1px 6px; background: #333; border-radius: 6px; font-size: 10px; }
  .log-container { max-height: 120px; overflow-y: auto; padding: 0 10px 8px; font-family: monospace; font-size: 10px; }
  .log-empty { color: #555; font-style: italic; }
  .log-entry { display: flex; gap: 8px; padding: 2px 0; border-bottom: 1px solid #252525; }
  .log-time { color: #555; min-width: 55px; }
  .log-msg { color: #888; }
  .log-entry.success .log-msg { color: #4CAF50; }
  .log-entry.error .log-msg { color: #f44336; }
  .log-entry.warning .log-msg { color: #FFC107; }
</style>
