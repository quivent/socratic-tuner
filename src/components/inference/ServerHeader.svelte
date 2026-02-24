<script>
  export let serverStatus = 'stopped';
  export let modelName = 'Not loaded';
  export let draftModelName = null;
</script>

<header class="monitor-header">
  <div class="header-left">
    <h1>Socratic MLX Server</h1>
    <p class="tagline">Real-time transformer internal state extraction</p>
  </div>
  <div class="server-status-panel">
    <div class="status-row">
      <span class="status-dot" class:online={serverStatus === 'running'}></span>
      <span class="status-text">
        {#if serverStatus === 'running'}
          Connected
        {:else if serverStatus === 'error'}
          Error
        {:else}
          Offline
        {/if}
      </span>
    </div>
    {#if serverStatus === 'running'}
      <div class="model-info">
        <div class="model-row">
          <span class="model-label">Target:</span>
          <span class="model-name">{modelName}</span>
        </div>
        {#if draftModelName}
          <div class="model-row draft">
            <span class="model-label">Draft:</span>
            <span class="model-name">{draftModelName}</span>
          </div>
        {/if}
      </div>
    {/if}
  </div>
</header>

<style>
  .monitor-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 1.5rem;
    padding-bottom: 1rem;
    border-bottom: 2px solid #333;
  }

  .header-left h1 {
    margin: 0;
    font-size: 1.75rem;
    font-weight: 700;
    background: linear-gradient(135deg, #4CAF50, #2196F3);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .tagline {
    margin: 0.5rem 0 0;
    color: #888;
    font-size: 0.95rem;
  }

  .server-status-panel {
    background: #1e1e1e;
    border: 1px solid #333;
    border-radius: 12px;
    padding: 1rem 1.5rem;
    min-width: 200px;
  }

  .status-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.5rem;
  }

  .status-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--status-stopped);
  }

  .status-dot.online {
    background: var(--status-running);
    box-shadow: 0 0 8px rgba(var(--accent-success-rgb), 0.5);
    animation: pulse 2s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.6; }
  }

  .status-text {
    font-weight: 600;
    font-size: 0.9rem;
  }

  .model-info {
    border-top: 1px solid #333;
    padding-top: 0.5rem;
    margin-top: 0.5rem;
  }

  .model-row {
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
    padding: 0.25rem 0;
  }

  .model-label { color: #888; }

  .model-name {
    font-weight: 600;
    color: var(--status-running);
  }

  .model-row.draft .model-name { color: #9C27B0; }
</style>
