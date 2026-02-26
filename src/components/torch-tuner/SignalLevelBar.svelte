<script>
  /**
   * SignalLevelBar — segmented toggle showing signal extraction levels
   * with approximate gzip sizes and colored signal category dots.
   *
   * Two axes:
   * - Breadth (top row): Min → Light → Std → Full → Research (which signals)
   * - Depth (bottom row): Zones → Summary → Heads → Sampled → Raw (how much per signal)
   */
  import { createEventDispatcher } from 'svelte';

  export let preset = 'standard';
  export let depth = 'summary';
  export let expanded = false;

  const dispatch = createEventDispatcher();

  // Signal category colors (from SignalLevelsDashboard constants)
  const SIG_CATS = {
    kv:          { label: 'KV',          color: '#4ade80' },
    attn:        { label: 'Attn',        color: '#fb923c' },
    residual:    { label: 'Residual',    color: '#a78bfa' },
    gate:        { label: 'Gate',        color: '#2dd4bf' },
    rmsnorm:     { label: 'RMS',         color: '#94a3b8' },
    q_proj:      { label: 'QPrj',        color: '#60a5fa' },
    logit_lens:  { label: 'LogitL',      color: '#fbbf24' },
    entropy_lens:{ label: 'EntL',        color: '#e879f9' },
    spectral:    { label: 'Spec',        color: '#38bdf8' },
  };

  // Breadth axis: which signal categories each preset includes + approximate gzip size
  const LEVELS = [
    { key: 'minimal',  label: 'Min',      size: '~1 KB',  cats: [] },
    { key: 'light',    label: 'Light',    size: '~4 KB',  cats: ['kv'] },
    { key: 'standard', label: 'Std',      size: '~7 KB',  cats: ['kv', 'attn', 'residual'] },
    { key: 'full',     label: 'Full',     size: '~10 KB', cats: ['kv', 'attn', 'residual', 'gate', 'rmsnorm', 'q_proj'] },
    { key: 'research', label: 'Research', size: '~11 KB', cats: ['kv', 'attn', 'residual', 'gate', 'rmsnorm', 'q_proj', 'logit_lens', 'entropy_lens', 'spectral'] },
  ];

  // Depth axis: how much data per signal
  const DEPTHS = [
    { key: 'zones',   label: 'Zones',   size: '~1 KB',  enabled: true },
    { key: 'summary', label: 'Summary', size: '~8 KB',  enabled: true },
    { key: 'heads',   label: 'Heads',   size: '~15 KB', enabled: false },
    { key: 'sampled', label: 'Sampled', size: '~80 KB', enabled: false },
    { key: 'raw',     label: 'Raw',     size: '~40 MB', enabled: false },
  ];

  function selectLevel(key) {
    dispatch('presetChange', key);
  }

  function selectDepth(key) {
    dispatch('depthChange', key);
  }

  function toggleExpand() {
    dispatch('expandToggle');
  }
</script>

<div class="bar-container">
  <!-- Breadth row -->
  <div class="level-bar">
    {#each LEVELS as level}
      <button
        class="level-seg"
        class:active={preset === level.key}
        on:click={() => selectLevel(level.key)}
        title={level.cats.length > 0 ? level.cats.map(c => SIG_CATS[c].label).join(', ') : 'No signals'}
      >
        <span class="level-label">{level.label}</span>
        <span class="level-size">{level.size}</span>
        {#if level.cats.length > 0}
          <span class="level-dots">
            {#each level.cats as cat}
              <span class="dot" style="background: {SIG_CATS[cat].color}" title={SIG_CATS[cat].label}></span>
            {/each}
          </span>
        {/if}
      </button>
    {/each}
    <button
      class="expand-btn"
      class:open={expanded}
      on:click={toggleExpand}
      title="Granular signal controls"
    >{expanded ? '▾' : '▸'}</button>
  </div>

  <!-- Depth row -->
  <div class="depth-bar">
    <span class="depth-label">Depth</span>
    {#each DEPTHS as d}
      <button
        class="depth-seg"
        class:active={depth === d.key}
        class:disabled={!d.enabled}
        disabled={!d.enabled}
        on:click={() => d.enabled && selectDepth(d.key)}
        title={d.enabled ? `${d.label}: ${d.size} per turn` : `${d.label}: requires server support (Phase 2-3)`}
      >
        <span class="depth-name">{d.label}</span>
        <span class="depth-size">{d.size}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .bar-container {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .level-bar {
    display: flex;
    align-items: stretch;
    border-radius: 3px;
    overflow: hidden;
    border: 1px solid var(--border-secondary);
    height: 36px;
  }

  .level-seg {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1px;
    padding: 2px 8px;
    border: none;
    border-right: 1px solid var(--border-secondary);
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
    font-size: 9px;
    transition: all 0.15s;
    min-width: 52px;
  }

  .level-seg:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .level-seg.active {
    background: rgba(96, 165, 250, 0.12);
    color: #60a5fa;
    border-bottom: 2px solid #60a5fa;
  }

  .level-label {
    font-weight: 600;
    font-size: 9px;
    line-height: 1;
  }

  .level-size {
    font-size: 8px;
    opacity: 0.6;
    line-height: 1;
  }

  .level-dots {
    display: flex;
    gap: 2px;
    margin-top: 1px;
    line-height: 1;
  }

  .dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .expand-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0 6px;
    border: none;
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
    font-size: 9px;
    transition: all 0.15s;
  }

  .expand-btn:hover, .expand-btn.open {
    color: #60a5fa;
    background: rgba(96, 165, 250, 0.08);
  }

  /* Depth bar */
  .depth-bar {
    display: flex;
    align-items: center;
    gap: 0;
    border-radius: 3px;
    overflow: hidden;
    border: 1px solid var(--border-secondary);
    height: 22px;
  }

  .depth-label {
    font-family: monospace;
    font-size: 8px;
    font-weight: 600;
    color: var(--text-disabled);
    padding: 0 6px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    background: var(--bg-tertiary);
    height: 100%;
    display: flex;
    align-items: center;
    border-right: 1px solid var(--border-secondary);
    flex-shrink: 0;
  }

  .depth-seg {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 8px;
    border: none;
    border-right: 1px solid var(--border-secondary);
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
    font-size: 8px;
    transition: all 0.15s;
    height: 100%;
    flex: 1;
    justify-content: center;
  }

  .depth-seg:last-child { border-right: none; }

  .depth-seg:hover:not(.disabled) {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .depth-seg.active {
    background: rgba(168, 85, 247, 0.12);
    color: #a855f7;
    border-bottom: 2px solid #a855f7;
  }

  .depth-seg.disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .depth-name {
    font-weight: 600;
    font-size: 8px;
  }

  .depth-size {
    font-size: 7px;
    opacity: 0.6;
  }
</style>
