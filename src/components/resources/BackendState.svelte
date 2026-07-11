<script>
  /**
   * BackendState — Cards showing sizes of major Rust-side data structures.
   * All data passed as props from parent (single poll loop).
   */

  export let ttState = null;       // resource_tt_state_size
  export let trainingStats = null;  // training_loop_stats
  export let kvStats = null;        // kv_get_stats
  export let inferenceStatus = null;// get_inference_status

  function fmtKB(kb) {
    if (kb == null) return '—';
    if (kb >= 1024) return (kb / 1024).toFixed(1) + ' MB';
    return kb + ' KB';
  }
</script>

<section class="backend-state">
  <div class="section-header">
    <h2>Backend State</h2>
  </div>

  <div class="cards">
    <!-- Torch Tuner -->
    <div class="card">
      <h3>Torch Tuner</h3>
      {#if ttState}
        <div class="stat-row">
          <span class="label">Turns</span>
          <span class="value">{ttState.turns_count}</span>
        </div>
        <div class="stat-row">
          <span class="label">Messages</span>
          <span class="value">{ttState.messages_count}</span>
        </div>
        <div class="stat-row">
          <span class="label">Turns memory</span>
          <span class="value">{fmtKB(ttState.turns_memory_kb)}</span>
        </div>
        <div class="stat-row">
          <span class="label">Messages memory</span>
          <span class="value">{fmtKB(ttState.messages_memory_kb)}</span>
        </div>
      {:else}
        <div class="no-data">No data</div>
      {/if}
    </div>

    <!-- Training Loop -->
    <div class="card">
      <h3>Training Loop</h3>
      {#if trainingStats}
        <div class="stat-row">
          <span class="label">Candidates</span>
          <span class="value">{trainingStats.candidate_count ?? trainingStats.candidates ?? 0}</span>
        </div>
        <div class="stat-row">
          <span class="label">Batch ready</span>
          <span class="value">{trainingStats.batch_ready ? 'Yes' : 'No'}</span>
        </div>
        <div class="stat-row">
          <span class="label">Total observed</span>
          <span class="value">{trainingStats.total_observed ?? 0}</span>
        </div>
      {:else}
        <div class="no-data">No data</div>
      {/if}
    </div>

    <!-- KV Cache -->
    <div class="card">
      <h3>KV Cache</h3>
      {#if kvStats}
        <div class="stat-row">
          <span class="label">Hot minds</span>
          <span class="value">{kvStats.hot_count ?? 0}</span>
        </div>
        <div class="stat-row">
          <span class="label">Warm minds</span>
          <span class="value">{kvStats.warm_count ?? 0}</span>
        </div>
        <div class="stat-row">
          <span class="label">Memory used</span>
          <span class="value">{fmtKB((kvStats.memory_used_bytes ?? 0) / 1024)}</span>
        </div>
        <div class="stat-row">
          <span class="label">Budget</span>
          <span class="value">{fmtKB((kvStats.budget_bytes ?? 0) / 1024)}</span>
        </div>
      {:else}
        <div class="no-data">No data</div>
      {/if}
    </div>

    <!-- Inference Server -->
    <div class="card">
      <h3>Inference Server</h3>
      {#if inferenceStatus}
        <div class="stat-row">
          <span class="label">Status</span>
          <span class="value status" class:running={inferenceStatus.server_status === 'running'}>
            {inferenceStatus.server_status || 'stopped'}
          </span>
        </div>
        {#if inferenceStatus.loaded_model}
          <div class="stat-row">
            <span class="label">Model</span>
            <span class="value truncate">{inferenceStatus.loaded_model}</span>
          </div>
        {/if}
        {#if inferenceStatus.tokens_per_second}
          <div class="stat-row">
            <span class="label">Tokens/sec</span>
            <span class="value">{inferenceStatus.tokens_per_second.toFixed(1)}</span>
          </div>
        {/if}
      {:else}
        <div class="no-data">No data</div>
      {/if}
    </div>
  </div>
</section>

<style>
  .backend-state {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 16px;
  }

  .section-header {
    margin-bottom: 12px;
  }

  h2 {
    margin: 0;
    font-size: 15px;
    color: var(--text-primary, #fff);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 12px;
  }

  .card {
    background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 6px;
    padding: 12px;
  }

  .card h3 {
    margin: 0 0 8px 0;
    font-size: 12px;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .stat-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 3px 0;
    font-size: 12px;
  }

  .label {
    color: var(--text-muted, #888);
  }

  .value {
    font-family: monospace;
    color: var(--text-primary, #fff);
    font-weight: 500;
  }

  .value.status {
    color: var(--text-muted, #888);
  }

  .value.status.running {
    color: var(--accent-success, #4CAF50);
  }

  .truncate {
    max-width: 120px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10px;
  }

  .no-data {
    padding: 8px 0;
    color: var(--text-disabled, #666);
    font-size: 11px;
    text-align: center;
  }
</style>
