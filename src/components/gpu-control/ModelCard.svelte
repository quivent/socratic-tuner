<script>
  import { createEventDispatcher } from 'svelte';

  export let modelKey = '';
  export let config = {};
  export let status = { online: false, latency_ms: null, adapter_loaded: null };
  export let host = '';

  const dispatch = createEventDispatcher();

  $: contextLabel = config.context_length >= 1024
    ? `${Math.round(config.context_length / 1024)}K`
    : `${config.context_length}`;

  function handleUse() {
    dispatch('use', { host, port: config.port });
  }
</script>

<div class="card" class:online={status.online}>
  <div class="card-header">
    <div class="port-badge">
      <span class="status-dot" class:online={status.online} class:offline={!status.online}></span>
      <span class="port">:{config.port}</span>
    </div>
    <span class="model-key">{modelKey}</span>
  </div>

  <div class="model-name">{config.name}</div>

  <div class="details">
    <div class="detail-row">
      <span class="detail-label">Quant</span>
      <span class="detail-value">Q4_K_M</span>
    </div>
    <div class="detail-row">
      <span class="detail-label">Context</span>
      <span class="detail-value">{contextLabel}</span>
    </div>
    <div class="detail-row">
      <span class="detail-label">GGUF</span>
      <span class="detail-value gguf">{config.gguf}</span>
    </div>
    {#if status.online && status.latency_ms != null}
      <div class="detail-row">
        <span class="detail-label">Latency</span>
        <span class="detail-value">{status.latency_ms}ms</span>
      </div>
    {/if}
    {#if status.adapter_loaded}
      <div class="detail-row">
        <span class="detail-label">Adapter</span>
        <span class="detail-value adapter">{status.adapter_loaded.split('/').pop()}</span>
      </div>
    {/if}
  </div>

  <div class="actions">
    <span class="status-label">{status.online ? 'Online' : 'Offline'}</span>
    <button class="use-btn" on:click={handleUse} disabled={!status.online}>
      Use
    </button>
  </div>
</div>

<style>
  .card {
    background: var(--bg-secondary);
    border: 1px solid var(--border-primary);
    border-radius: 8px;
    padding: 16px;
    transition: border-color 0.2s;
  }

  .card.online {
    border-color: rgba(76, 175, 80, 0.3);
  }

  .card-header {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 10px;
  }

  .port-badge {
    display: flex;
    align-items: center;
    gap: 5px;
    background: var(--bg-tertiary);
    padding: 3px 8px;
    border-radius: 4px;
  }

  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }

  .status-dot.online {
    background: #4CAF50;
    box-shadow: 0 0 6px #4CAF50;
  }

  .status-dot.offline {
    background: #666;
  }

  .port {
    font-size: 12px;
    font-family: monospace;
    color: var(--text-secondary);
  }

  .model-key {
    font-size: 11px;
    color: var(--text-disabled);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .model-name {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
    margin-bottom: 12px;
  }

  .details {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 14px;
  }

  .detail-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .detail-label {
    font-size: 11px;
    color: var(--text-muted);
  }

  .detail-value {
    font-size: 12px;
    font-family: monospace;
    color: var(--text-secondary);
  }

  .detail-value.gguf {
    font-size: 10px;
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .detail-value.adapter {
    color: #c084fc;
  }

  .actions {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding-top: 10px;
    border-top: 1px solid var(--border-primary);
  }

  .status-label {
    font-size: 11px;
    color: var(--text-disabled);
  }

  .use-btn {
    padding: 5px 16px;
    background: rgba(var(--accent-primary-rgb), 0.15);
    border: 1px solid var(--accent-primary);
    border-radius: 4px;
    color: var(--accent-primary);
    cursor: pointer;
    font-size: 12px;
    font-weight: 500;
    transition: all 0.2s;
  }

  .use-btn:hover:not(:disabled) {
    background: rgba(var(--accent-primary-rgb), 0.25);
  }

  .use-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
</style>
