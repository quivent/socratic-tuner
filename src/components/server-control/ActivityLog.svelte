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
  .log-section { padding: 0; overflow: hidden; background: #1e1e1e; border-radius: 10px; }
  .log-toggle { width: 100%; display: flex; align-items: center; gap: 0.5rem; padding: 1rem; background: none; border: none; color: #888; font-size: 0.8rem; cursor: pointer; }
  .log-toggle:hover { background: #252525; }
  .toggle-arrow { font-size: 0.65rem; color: #555; }
  .log-count { margin-left: auto; padding: 0.15rem 0.5rem; background: #333; border-radius: 8px; font-size: 0.7rem; }
  .log-container { max-height: 150px; overflow-y: auto; padding: 0 1rem 1rem; font-family: monospace; font-size: 0.7rem; }
  .log-empty { color: #555; font-style: italic; }
  .log-entry { display: flex; gap: 0.75rem; padding: 0.3rem 0; border-bottom: 1px solid #252525; }
  .log-time { color: #555; min-width: 60px; }
  .log-msg { color: #888; }
  .log-entry.success .log-msg { color: #4CAF50; }
  .log-entry.error .log-msg { color: #f44336; }
  .log-entry.warning .log-msg { color: #FFC107; }
</style>
