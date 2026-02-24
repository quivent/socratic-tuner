<script>
  export let compareAdapters;
  export let formatDelta;
</script>

<div class="compare-panel">
  <h4>Comparison</h4>
  <table class="compare-table">
    <thead>
      <tr>
        <th></th>
        {#each compareAdapters as adapter}
          <th>{adapter.name}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      <tr>
        <td>Turns</td>
        {#each compareAdapters as adapter}
          <td>{adapter.turn_count}</td>
        {/each}
      </tr>
      <tr>
        <td>Total Delta</td>
        {#each compareAdapters as adapter}
          <td>{formatDelta(adapter.total_delta)}</td>
        {/each}
      </tr>
      <tr>
        <td>Delta/Turn</td>
        {#each compareAdapters as adapter}
          <td>{formatDelta(adapter.total_delta / (adapter.turn_count || 1))}</td>
        {/each}
      </tr>
      <tr>
        <td>Created</td>
        {#each compareAdapters as adapter}
          <td class="date-cell">{new Date(adapter.created_at).toLocaleDateString()}</td>
        {/each}
      </tr>
    </tbody>
  </table>
</div>

<style>
  .compare-panel {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    margin-top: 16px;
  }

  h4 {
    margin: 0 0 12px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .compare-table {
    width: 100%;
    border-collapse: collapse;
  }

  .compare-table th,
  .compare-table td {
    padding: 8px;
    text-align: center;
    border: 1px solid #1a1a24;
    font-size: 12px;
  }

  .compare-table th {
    background: rgba(255, 255, 255, 0.02);
    color: #ccc;
  }

  .compare-table td:first-child {
    text-align: left;
    color: #888;
  }

  .compare-table td {
    color: #4a9;
    font-family: monospace;
  }

  .date-cell {
    font-family: inherit !important;
    color: #666 !important;
  }
</style>
