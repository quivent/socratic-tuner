<script>
  /**
   * VmMapExplorer — Scan, sort, group, and tag IOAccelerator memory regions.
   * Calls Rust backend via Tauri invoke.
   *
   * Auto-scans on mount: this page's entire purpose is showing live memory
   * data, so it should never open empty waiting on manual clicks. Find PID
   * + Scan are still available as buttons for re-running after the target
   * process restarts (new PID) or to change filters.
   */
  import { onMount } from 'svelte';
  import { invoke } from '../lib/invoke.js';

  // State
  let pid = '';
  let filterLabel = 'IOAccelerator';
  let minSizeMb = 0;
  let regions = [];
  let groups = [];
  let totalMb = 0;
  let tags = {};
  let scanning = false;
  let error = '';
  let sortMode = 'size'; // 'size' | 'address'

  // Tagging state
  let tagLayer = 1;
  let tagComp = 'gate';

  // Architecture reference
  const GEMMA_REF = `Gemma 4 31B — 60 Layers
10 Full Global Attention (every 6th)
50 Local/Sliding Window

Per-Layer MLP (GeGLU):
  gate_proj: 4608×36864 ≈ 324 MB
  up_proj:   4608×36864 ≈ 324 MB
  down_proj: 36864×4608 ≈ 324 MB

Per-Layer Attention:
  q/k/v/o:   4608×4608  ≈ 40 MB each

Expect: ~180 large blocks (gate+up+down × 60)
        ~240 medium blocks (q/k/v/o × 60)`;

  onMount(async () => {
    await findPid();
    if (pid) await scan();
  });

  async function findPid() {
    const found = await invoke('vmmap_find_pid', { port: 8000 });
    if (found) {
      pid = String(found);
    } else {
      error = 'No process found on port 8000';
    }
  }

  async function scan() {
    if (!pid) { error = 'Enter a PID'; return; }
    scanning = true;
    error = '';
    try {
      const result = await invoke('vmmap_scan_regions', {
        pid: parseInt(pid),
        filterLabel,
        minSizeMb: parseFloat(minSizeMb) || 0,
      });
      regions = result.regions;
      groups = result.groups;
      totalMb = result.total_mb;
    } catch (e) {
      error = String(e);
      regions = [];
      groups = [];
    }
    scanning = false;
    await refreshTags();
  }

  async function refreshTags() {
    try {
      tags = await invoke('vmmap_get_tags');
    } catch { tags = {}; }
  }

  async function tagRegion(address, sizeMb, label) {
    try {
      await invoke('vmmap_tag_region', {
        layer: tagLayer,
        component: tagComp,
        address, sizeMb, label,
      });
      // Auto-advance
      if (tagComp === 'gate') tagComp = 'up';
      else if (tagComp === 'up') tagComp = 'down';
      else { tagComp = 'gate'; tagLayer = Math.min(tagLayer + 1, 60); }
      await refreshTags();
    } catch (e) { error = String(e); }
  }

  async function batchTag(groupAddresses) {
    try {
      const count = await invoke('vmmap_batch_tag', {
        component: tagComp,
        startLayer: tagLayer,
        addresses: groupAddresses,
        sizeMb: 0,
        label: filterLabel,
      });
      tagLayer = Math.min(tagLayer + count, 60);
      await refreshTags();
    } catch (e) { error = String(e); }
  }

  async function clearTags() {
    await invoke('vmmap_clear_tags');
    tags = {};
  }

  $: sortedRegions = sortMode === 'size'
    ? [...regions].sort((a, b) => b.size_mb - a.size_mb)
    : [...regions].sort((a, b) => {
        const aInt = parseInt(a.address, 16);
        const bInt = parseInt(b.address, 16);
        return aInt - bInt;
      });

  $: taggedAddresses = new Set(Object.values(tags).map(t => t.address));
  $: tagCount = Object.keys(tags).length;
</script>

<div class="vm-container">
  <div class="vm-main">
    <!-- Header -->
    <div class="vm-header">
      <h2>VMMap Explorer — IOAccelerator Memory Regions</h2>
      <span class="vm-tag-count">{tagCount}/180 tagged</span>
    </div>

    <!-- Controls -->
    <div class="vm-controls">
      <input type="text" bind:value={pid} placeholder="PID" class="input-pid" />
      <button on:click={findPid}>Find :8000</button>
      <button on:click={scan} disabled={scanning}>{scanning ? 'Scanning...' : 'Scan'}</button>
      <input type="text" bind:value={filterLabel} placeholder="Label filter" class="input-filter" />
      <input type="number" bind:value={minSizeMb} placeholder="Min MB" class="input-min" />
      <button class:active={sortMode==='size'} on:click={() => sortMode='size'}>Size ↓</button>
      <button class:active={sortMode==='address'} on:click={() => sortMode='address'}>Addr ↑</button>
    </div>

    <!-- Tag controls -->
    <div class="vm-tag-controls">
      <span class="tag-label">Tag →</span>
      <input type="number" bind:value={tagLayer} min="1" max="60" class="input-layer" />
      <select bind:value={tagComp}>
        <option value="gate">gate</option>
        <option value="up">up</option>
        <option value="down">down</option>
      </select>
      <button class="btn-clear" on:click={clearTags}>Clear All Tags</button>
    </div>

    {#if error}
      <div class="vm-error">{error}</div>
    {/if}

    <!-- Summary -->
    {#if regions.length > 0}
      <div class="vm-summary">
        {regions.length} regions | {totalMb} MB total |
        Groups: {groups.map(g => `${g.count}×${g.size_mb}MB`).slice(0, 5).join(', ')}
      </div>
    {/if}

    <!-- Results table -->
    <div class="vm-table">
      <div class="vm-table-header">
        <span class="col-idx">#</span>
        <span class="col-label">Label</span>
        <span class="col-addr">Address</span>
        <span class="col-size">Size (MB)</span>
        <span class="col-action"></span>
      </div>
      <div class="vm-table-body">
        {#each sortedRegions as region, idx}
          {@const isTagged = taggedAddresses.has(region.address)}
          <div class="vm-row" class:vm-row-tagged={isTagged}>
            <span class="col-idx">{idx + 1}</span>
            <span class="col-label">{region.label} {isTagged ? '●' : ''}</span>
            <span class="col-addr">0x{region.address}</span>
            <span class="col-size" class:size-large={region.size_mb >= 200} class:size-med={region.size_mb >= 100 && region.size_mb < 200}>
              {region.size_mb.toFixed(1)}
            </span>
            <span class="col-action">
              <button class="btn-tag" on:click={() => tagRegion(region.address, region.size_mb, region.label)}>Tag</button>
            </span>
          </div>
        {/each}
      </div>
    </div>
  </div>

  <!-- Sidebar -->
  <div class="vm-sidebar">
    <div class="vm-ref">
      <h3>Architecture</h3>
      <pre>{GEMMA_REF}</pre>
    </div>

    <!-- Groups -->
    {#if groups.length > 0}
      <div class="vm-groups">
        <h3>Size Groups</h3>
        {#each groups as group}
          <div class="group-row">
            <span class="group-count">{group.count}×</span>
            <span class="group-size">{group.size_mb} MB</span>
            {#if group.hint}<span class="group-hint">{group.hint}</span>{/if}
            <button class="btn-batch" on:click={() => batchTag(group.addresses)}>Batch Tag</button>
          </div>
        {/each}
      </div>
    {/if}

    <!-- Current tags -->
    <div class="vm-tags">
      <h3>Tagged ({tagCount})</h3>
      <div class="tag-list">
        {#each Object.entries(tags).sort() as [slot, info]}
          <div class="tag-entry">
            <span class="tag-slot">{slot}</span>
            <span class="tag-addr">0x{info.address.slice(0, 10)}...</span>
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .vm-container {
    height: 100%;
    display: flex;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    font-family: 'JetBrains Mono', monospace;
    font-size: 12px;
  }

  .vm-main { flex: 1; display: flex; flex-direction: column; overflow: hidden; }

  .vm-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 12px 16px; background: var(--bg-secondary, #0d0d12); border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  .vm-header h2 { margin: 0; font-size: 14px; color: var(--accent-primary, #4a9); }
  .vm-tag-count { color: var(--accent-primary, #4a9); font-size: 11px; }

  .vm-controls, .vm-tag-controls {
    display: flex; align-items: center; gap: 6px;
    padding: 8px 16px; background: var(--bg-secondary, #0d0d12); border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .vm-tag-controls { border-bottom: 1px solid var(--border-secondary, #333); background: var(--bg-tertiary, #1a1a24); }
  .tag-label { color: var(--accent-warning, #fa0); font-weight: 600; }

  input, select {
    background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333); border-radius: 4px;
    padding: 4px 8px; color: var(--text-primary, #fff); font-size: 11px; font-family: inherit;
  }
  .input-pid { width: 70px; }
  .input-filter { width: 120px; }
  .input-min { width: 60px; }
  .input-layer { width: 50px; }

  button {
    padding: 4px 10px; border-radius: 4px; cursor: pointer;
    font-size: 10px; font-weight: 600; border: 1px solid var(--border-secondary, #333);
    background: var(--bg-tertiary, #1a1a24); color: var(--text-muted, #888); transition: all 0.1s;
  }
  button:hover { background: var(--bg-hover, rgba(255,255,255,0.08)); color: var(--text-secondary, #ccc); }
  button.active { background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); border-color: var(--accent-primary, #4a9); }
  button:disabled { opacity: 0.4; cursor: default; }
  .btn-clear { border-color: var(--accent-error, #f44); color: var(--accent-error, #f44); }
  .btn-clear:hover { background: rgba(244, 68, 68, 0.12); }
  .btn-tag { padding: 2px 6px; font-size: 9px; }
  .btn-batch { padding: 2px 6px; font-size: 9px; background: rgba(76, 175, 80, 0.12); color: var(--accent-success, #4CAF50); border-color: var(--accent-success, #4CAF50); }

  .vm-error { padding: 6px 16px; background: rgba(244, 68, 68, 0.08); color: var(--accent-error, #f44); font-size: 11px; }
  .vm-summary { padding: 6px 16px; color: var(--accent-primary, #4a9); font-size: 11px; }

  .vm-table { flex: 1; display: flex; flex-direction: column; overflow: hidden; }
  .vm-table-header {
    display: flex; padding: 6px 16px; background: var(--bg-tertiary, #1a1a24);
    border-bottom: 1px solid var(--border-secondary, #333); font-size: 10px; color: var(--accent-primary, #4a9); font-weight: 700;
  }
  .vm-table-body { overflow-y: auto; flex: 1; }
  .vm-row {
    display: flex; padding: 4px 16px; border-bottom: 1px solid var(--bg-secondary, #0d0d12);
    cursor: pointer; transition: background 0.1s;
  }
  .vm-row:hover { background: var(--bg-tertiary, #1a1a24); }
  .vm-row:nth-child(even) { background: rgba(255,255,255,0.015); }
  .vm-row-tagged { border-left: 2px solid var(--accent-primary, #4a9); }

  .col-idx { width: 40px; color: var(--text-disabled, #666); }
  .col-label { flex: 1; }
  .col-addr { width: 150px; color: var(--text-disabled, #666); font-family: monospace; }
  .col-size { width: 80px; text-align: right; }
  .col-action { width: 50px; text-align: right; }
  .size-large { color: var(--accent-success, #4CAF50); font-weight: 600; }
  .size-med { color: var(--accent-warning, #fa0); }

  /* Sidebar */
  .vm-sidebar {
    width: 280px; background: var(--bg-secondary, #0d0d12); border-left: 1px solid var(--border-primary, #1a1a24);
    overflow-y: auto; padding: 12px; display: flex; flex-direction: column; gap: 12px;
  }
  .vm-sidebar h3 { margin: 0 0 6px; font-size: 11px; color: var(--text-muted, #888); }

  .vm-ref pre {
    margin: 0; font-size: 10px; color: var(--text-disabled, #666); line-height: 1.4;
    white-space: pre-wrap;
  }

  .vm-groups, .vm-tags {
    background: var(--bg-tertiary, #1a1a24); border: 1px solid var(--border-secondary, #333); border-radius: 6px; padding: 8px;
  }
  .group-row {
    display: flex; align-items: center; gap: 6px; margin-bottom: 4px; font-size: 10px;
  }
  .group-count { color: var(--accent-warning, #fa0); font-weight: 600; }
  .group-size { color: var(--text-secondary, #ccc); }
  .group-hint { color: var(--accent-success, #4CAF50); font-style: italic; flex: 1; }

  .tag-list { max-height: 200px; overflow-y: auto; }
  .tag-entry { display: flex; gap: 8px; font-size: 10px; padding: 2px 0; }
  .tag-slot { color: var(--accent-primary, #4a9); }
  .tag-addr { color: var(--text-disabled, #666); }
</style>
