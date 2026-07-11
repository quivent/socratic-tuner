<script>
  import { createEventDispatcher } from 'svelte';
  import { dotColor, badgeLabel } from './serverUtils.js';

  const dispatch = createEventDispatcher();

  /** @type {import('./serverUtils.js').UnifiedServer} */
  export let server;
  export let expanded = false;
  export let activeId = null;

  // MLX expanded state
  let starting = false;
  let stopping = false;

  // Remote expanded state
  let probing = false;
  let probeResult = null;
  let verifying = false;
  let verifyResult = null;

  function toggle() {
    expanded = !expanded;
    dispatch('toggle', { id: server.id, expanded });
  }

  function use() {
    dispatch('use', { server });
  }

  function remove() {
    dispatch('remove', { server });
  }

  async function startMLX() {
    starting = true;
    dispatch('startMlx', { server });
    // Parent handles the actual invoke; we just track UI state
    // The poll cycle will flip starting→online
    setTimeout(() => { starting = false; }, 15000);
  }

  async function stopMLX() {
    stopping = true;
    dispatch('stopMlx', { server });
    setTimeout(() => { stopping = false; }, 5000);
  }

  function probe() {
    probing = true;
    probeResult = null;
    dispatch('probe', { server });
  }

  function verify() {
    verifying = true;
    verifyResult = null;
    dispatch('verify', { server });
  }

  // Allow parent to push probe/verify results
  export function setProbeResult(r) { probing = false; probeResult = r; }
  export function setVerifyResult(r) { verifying = false; verifyResult = r; }
  export function clearLoading() { starting = false; stopping = false; }

  $: isActive = activeId === server.id;
  $: dot = dotColor(server.status);
  $: badge = badgeLabel(server.type);
  $: modelShort = server.model ? server.model.replace(/^.*\//, '').replace(/\.gguf$/i, '').slice(0, 28) : null;
</script>

<!-- Collapsed row -->
<button class="card" class:expanded class:active={isActive} on:click={toggle}>
  <span class="dot" style="background:{dot}; box-shadow: 0 0 6px {dot}"></span>
  <span class="name">{server.name}</span>
  <span class="host">{server.host}:{server.port}</span>
  {#if modelShort}
    <span class="model">{modelShort}</span>
  {:else}
    <span class="model muted">&mdash;</span>
  {/if}
  <span class="badge">{badge}</span>
  {#if isActive}
    <span class="active-tag">ACTIVE</span>
  {/if}
  <span class="chevron" class:open={expanded}>&#9662;</span>
</button>

<!-- Expanded detail -->
{#if expanded}
  <div class="detail">
    {#if server.type === 'mlx'}
      <!-- MLX expanded -->
      <div class="detail-row">
        <span class="label">Backend</span>
        <span class="val">{server.meta.backend || 'socratic'}</span>
        {#if server.meta.speculative}
          <span class="tag-spec">Speculative</span>
        {/if}
        {#if server.gpu}
          <span class="val muted" style="margin-left:auto">{server.gpu}</span>
        {/if}
      </div>
      <div class="detail-row">
        {#if server.status === 'online'}
          <button class="btn-action warn" on:click|stopPropagation={stopMLX} disabled={stopping}>
            {stopping ? 'Stopping...' : 'Stop'}
          </button>
        {:else}
          <button class="btn-action" on:click|stopPropagation={startMLX} disabled={starting || server.status === 'starting'}>
            {starting || server.status === 'starting' ? 'Starting...' : 'Start'}
          </button>
        {/if}
        <button class="btn-action accent" on:click|stopPropagation={use}>Use</button>
      </div>

    {:else if server.type === 'ollama'}
      <!-- Ollama expanded -->
      <div class="detail-row">
        <span class="label">Models</span>
        <span class="val">{server.meta.modelCount || 0} available</span>
      </div>
      {#if server.meta.models?.length > 0}
        <div class="model-list">
          {#each server.meta.models.slice(0, 5) as m}
            <span class="model-tag">{m.name} ({(m.size / 1e9).toFixed(1)}GB)</span>
          {/each}
        </div>
      {/if}
      <div class="detail-row">
        <button class="btn-action accent" on:click|stopPropagation={use}>Use</button>
      </div>

    {:else if server.type === 'vllm'}
      <!-- vLLM expanded -->
      <div class="detail-row">
        <span class="label">Models</span>
        <span class="val">{server.meta.models?.length || 0} loaded</span>
      </div>
      <div class="detail-row">
        <button class="btn-action accent" on:click|stopPropagation={use}>Use</button>
      </div>

    {:else}
      <!-- Remote expanded -->
      {#if probeResult}
        <div class="probe-row">
          <span class="ep" class:ok={probeResult.health}>&#10003; /health</span>
          <span class="ep" class:ok={probeResult.chat}>&#10003; /v1/chat</span>
          <span class="ep" class:ok={probeResult.internals}>&#10003; /internals</span>
          <span class="ep" class:ok={probeResult.adapters}>&#10003; /adapters</span>
        </div>
      {/if}
      <div class="detail-row">
        {#if server.gpu}
          <span class="val">{server.gpu}</span>
        {/if}
        {#if server.meta.region}
          <span class="val muted">{server.meta.region}</span>
        {/if}
        {#if server.meta.cost_per_hour}
          <span class="val cost">${server.meta.cost_per_hour}/hr</span>
        {/if}
      </div>
      <div class="detail-row">
        <button class="btn-action" on:click|stopPropagation={verify} disabled={verifying}>
          {verifying ? 'Verifying...' : 'Verify'}
        </button>
        <button class="btn-action accent" on:click|stopPropagation={use}>Use</button>
        <button class="btn-action remove" on:click|stopPropagation={remove} title="Remove">&times;</button>
      </div>
      {#if verifyResult}
        <div class="verify-row">
          <span class="sig" class:good={verifyResult.signal_count >= 5}>{verifyResult.signal_count}/9 signals</span>
          <span class="sig" class:good={verifyResult.adapter_endpoints}>{verifyResult.adapter_endpoints ? 'Adapters OK' : 'No adapters'}</span>
        </div>
      {/if}
    {/if}
  </div>
{/if}

<style>
  /* ── Card row (collapsed) ── */
  .card {
    display: flex; align-items: center; gap: 8px;
    width: 100%; height: 40px; padding: 0 12px;
    background: var(--bg-tertiary); border: 1px solid var(--border-muted);
    border-radius: 6px; cursor: pointer; text-align: left;
    transition: all 0.12s;
  }
  .card:hover { background: var(--bg-elevated); border-color: var(--border-secondary); }
  .card.expanded { border-radius: 6px 6px 0 0; border-bottom-color: transparent; }
  .card.active { border-color: var(--accent-primary); }

  .dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }

  .name {
    font-size: 12px; font-weight: 600; color: var(--text-primary);
    white-space: nowrap; min-width: 80px;
  }
  .host {
    font-size: 11px; font-family: monospace; color: var(--text-muted);
    white-space: nowrap;
  }
  .model {
    font-size: 11px; color: var(--text-secondary);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
    flex: 1; min-width: 0;
  }
  .model.muted { color: var(--text-disabled); }
  .badge {
    font-size: 9px; padding: 2px 6px; border-radius: 3px;
    background: rgba(255,255,255,0.05); color: var(--text-disabled);
    text-transform: uppercase; letter-spacing: 0.3px; flex-shrink: 0;
  }
  .active-tag {
    font-size: 8px; padding: 2px 5px; border-radius: 3px;
    background: rgba(var(--accent-primary-rgb), 0.15);
    color: var(--accent-primary); font-weight: 700; flex-shrink: 0;
  }
  .chevron {
    font-size: 9px; color: var(--text-disabled);
    transition: transform 0.15s; flex-shrink: 0;
  }
  .chevron.open { transform: rotate(180deg); }

  /* ── Expanded detail ── */
  .detail {
    padding: 8px 12px 10px;
    background: var(--bg-tertiary); border: 1px solid var(--border-muted);
    border-top: none; border-radius: 0 0 6px 6px;
    display: flex; flex-direction: column; gap: 6px;
  }
  .detail-row {
    display: flex; align-items: center; gap: 8px;
    font-size: 11px;
  }
  .label {
    color: var(--text-disabled); font-size: 9px; text-transform: uppercase;
    letter-spacing: 0.3px; min-width: 50px;
  }
  .val { color: var(--text-secondary); }
  .val.muted { color: var(--text-disabled); }
  .cost { color: var(--accent-warning); }
  .tag-spec {
    font-size: 9px; padding: 1px 5px; border-radius: 3px;
    background: rgba(var(--accent-primary-rgb), 0.1); color: var(--accent-primary);
  }

  /* Model list for ollama */
  .model-list {
    display: flex; flex-wrap: wrap; gap: 4px;
  }
  .model-tag {
    font-size: 10px; padding: 2px 6px; border-radius: 3px;
    background: rgba(255,255,255,0.04); color: var(--text-muted);
    font-family: monospace;
  }

  /* Buttons */
  .btn-action {
    padding: 4px 12px; border-radius: 4px; cursor: pointer;
    font-size: 10px; font-weight: 500;
    border: 1px solid var(--border-secondary);
    background: var(--bg-secondary); color: var(--text-muted);
    transition: all 0.12s;
  }
  .btn-action:hover:not(:disabled) { background: var(--bg-elevated); color: var(--text-primary); }
  .btn-action:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn-action.accent {
    border-color: var(--accent-primary);
    color: var(--accent-primary);
    background: rgba(var(--accent-primary-rgb), 0.08);
  }
  .btn-action.accent:hover:not(:disabled) { background: rgba(var(--accent-primary-rgb), 0.18); }
  .btn-action.warn:hover:not(:disabled) { color: #f87171; border-color: #f87171; }
  .btn-action.remove {
    padding: 4px 8px; font-size: 14px; line-height: 1;
    margin-left: auto;
  }
  .btn-action.remove:hover:not(:disabled) { color: #f87171; border-color: #f87171; }

  /* Probe/verify results */
  .probe-row, .verify-row {
    display: flex; gap: 10px; font-size: 10px;
  }
  .ep { color: var(--text-disabled); }
  .ep.ok { color: #4ade80; }
  .sig { color: var(--text-disabled); font-family: monospace; }
  .sig.good { color: #4ade80; }
</style>
