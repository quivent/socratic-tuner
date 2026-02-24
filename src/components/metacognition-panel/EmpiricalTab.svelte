<script>
  export let empiricalStatus;
  export let turnComparisons;
  export let getLevelStyle;
  export let getSparkline;
  export let onStartSession;
  export let onLoadComparisons;
  export let onExportSession;
  export let onClearSession;
</script>

<div class="empirical-tab">
  <div class="session-controls">
    {#if empiricalStatus.active}
      <div class="session-info">
        <span class="session-label">Session:</span>
        <span class="session-id">{empiricalStatus.session_id?.slice(0, 8)}...</span>
        <span class="session-turns">Turns: {empiricalStatus.turn_count}</span>
      </div>
      <div class="session-actions">
        <button on:click={onLoadComparisons}>Refresh</button>
        <button on:click={onExportSession}>Export</button>
        <button class="danger" on:click={onClearSession}>Clear</button>
      </div>
    {:else}
      <button class="start-btn" on:click={onStartSession}>
        Start Empirical Session
      </button>
    {/if}
  </div>

  {#if turnComparisons.length > 0}
    <div class="comparison-table">
      <table>
        <thead>
          <tr>
            <th>Turn</th>
            <th>LoRA Mag</th>
            <th>SVD K</th>
            <th>SVD V</th>
            <th>Metacog</th>
            <th>Level</th>
          </tr>
        </thead>
        <tbody>
          {#each turnComparisons as tc}
            <tr>
              <td>{tc.turn}</td>
              <td>{tc.total_lora_magnitude.toFixed(4)}</td>
              <td>{tc.avg_k_energy.toFixed(3)}</td>
              <td>{tc.avg_v_energy.toFixed(3)}</td>
              <td>{tc.metacog_aggregate.toFixed(2)}</td>
              <td><span style={getLevelStyle(tc.metacog_level)}>{tc.metacog_level}</span></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <div class="trend-charts">
      <div class="chart-card">
        <h4>LoRA Magnitude</h4>
        <svg viewBox="0 0 100 30" preserveAspectRatio="none">
          <path d={getSparkline(turnComparisons, 'total_lora_magnitude')} fill="none" stroke="#4D96FF" stroke-width="1.5"/>
        </svg>
      </div>
      <div class="chart-card">
        <h4>Metacog Score</h4>
        <svg viewBox="0 0 100 30" preserveAspectRatio="none">
          <path d={getSparkline(turnComparisons, 'metacog_aggregate')} fill="none" stroke="#9B59B6" stroke-width="1.5"/>
        </svg>
      </div>
    </div>
  {:else}
    <p class="empty-state">No empirical data yet. Start a session and run dialogues.</p>
  {/if}
</div>

<style>
  .session-controls {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px;
    background: #1a1a24;
    border-radius: 8px;
    margin-bottom: 16px;
  }

  .session-info {
    display: flex;
    gap: 12px;
    align-items: center;
    font-size: 13px;
  }

  .session-label { color: #888; }
  .session-id { font-family: monospace; color: #9B59B6; }
  .session-turns { color: #27ae60; }

  .session-actions {
    display: flex;
    gap: 8px;
  }

  .session-actions button,
  .start-btn {
    padding: 6px 12px;
    background: #333;
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .session-actions button:hover,
  .start-btn:hover { background: #444; }

  .session-actions button.danger { background: #c0392b; }
  .start-btn { background: #9B59B6; }

  .comparison-table {
    overflow-x: auto;
    margin-bottom: 16px;
  }

  .comparison-table table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }

  .comparison-table th,
  .comparison-table td {
    padding: 8px;
    text-align: left;
    border-bottom: 1px solid #333;
  }

  .comparison-table th {
    color: #888;
    font-weight: 500;
  }

  .trend-charts {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .chart-card {
    background: #1a1a24;
    border-radius: 8px;
    padding: 12px;
  }

  .chart-card h4 {
    margin: 0 0 8px 0;
    font-size: 12px;
    color: #888;
  }

  .chart-card svg {
    width: 100%;
    height: 40px;
  }

  .empty-state {
    text-align: center;
    color: #666;
    padding: 32px;
  }
</style>
