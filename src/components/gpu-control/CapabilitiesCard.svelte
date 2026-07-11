<script>
  export let manifest = null;

  $: signalTypes = manifest?.signals?.types || [];
  $: caps = manifest?.capabilities || {};
  $: capEntries = [
    { label: 'Adapters', active: caps.adapters },
    { label: 'Training', active: caps.training },
    { label: 'LoRA Hot-Load', active: caps.lora_hot_load },
    { label: 'Steering', active: caps.steering },
    { label: 'Sessions', active: caps.sessions },
  ];
</script>

<div class="card">
  <div class="card-header">
    <span class="card-title">Capabilities</span>
    <span class="signal-count">{signalTypes.length} signals</span>
  </div>

  {#if signalTypes.length > 0}
    <div class="signals-section">
      <span class="section-label">Signal Types</span>
      <div class="badges">
        {#each signalTypes as sig}
          <span class="badge signal">{sig.replace('_', ' ')}</span>
        {/each}
      </div>
    </div>
  {/if}

  <div class="caps-section">
    <span class="section-label">Features</span>
    <div class="badges">
      {#each capEntries as cap}
        <span class="badge" class:active={cap.active} class:inactive={!cap.active}>
          {cap.label}
        </span>
      {/each}
    </div>
  </div>

  <div class="meta-section">
    {#if manifest?.backend}
      <div class="meta-row">
        <span class="meta-label">Backend</span>
        <span class="meta-value">{manifest.backend}</span>
      </div>
    {/if}
    {#if manifest?.fork}
      <div class="meta-row">
        <span class="meta-label">Fork</span>
        <span class="meta-value">{manifest.fork}</span>
      </div>
    {/if}
    {#if manifest?.precision}
      <div class="meta-row">
        <span class="meta-label">Precision</span>
        <span class="meta-value">{manifest.precision}</span>
      </div>
    {/if}
    <div class="meta-row">
      <span class="meta-label">Manifest</span>
      <span class="meta-value">v{manifest?.version || '?'}</span>
    </div>
    {#if manifest?.last_deploy}
      <div class="meta-row">
        <span class="meta-label">Last Deploy</span>
        <span class="meta-value">{manifest.last_deploy}</span>
      </div>
    {/if}
  </div>
</div>

<style>
  .card {
    background: var(--bg-secondary);
    border: 1px solid var(--border-primary);
    border-radius: 8px;
    padding: 16px;
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .card-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .signal-count {
    font-size: 11px;
    color: var(--accent-primary);
    font-family: monospace;
  }

  .section-label {
    display: block;
    font-size: 10px;
    color: var(--text-disabled);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 6px;
  }

  .signals-section {
    margin-bottom: 12px;
  }

  .caps-section {
    margin-bottom: 12px;
  }

  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .badge {
    font-size: 10px;
    padding: 2px 8px;
    border-radius: 3px;
    white-space: nowrap;
  }

  .badge.signal {
    background: rgba(var(--accent-primary-rgb), 0.12);
    color: var(--accent-primary);
    border: 1px solid rgba(var(--accent-primary-rgb), 0.25);
  }

  .badge.active {
    background: rgba(76, 175, 80, 0.12);
    color: #4CAF50;
    border: 1px solid rgba(76, 175, 80, 0.25);
  }

  .badge.inactive {
    background: var(--bg-tertiary);
    color: var(--text-disabled);
    border: 1px solid var(--border-primary);
  }

  .meta-section {
    border-top: 1px solid var(--border-primary);
    padding-top: 10px;
  }

  .meta-row {
    display: flex;
    justify-content: space-between;
    margin-bottom: 4px;
  }

  .meta-label {
    font-size: 11px;
    color: var(--text-muted);
  }

  .meta-value {
    font-size: 11px;
    color: var(--text-secondary);
    font-family: monospace;
  }
</style>
