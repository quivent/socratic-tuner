<script>
  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import { slide } from 'svelte/transition';
  import { ttGetDaConfig, ttSetDaConfig, ttPreviewDa, ttRecomputeDa } from '../../lib/torchTunerApi.js';
  import PipelineView from './research/PipelineView.svelte';
  import LayerHeatmap from './research/LayerHeatmap.svelte';
  import FormulaEditor from './research/FormulaEditor.svelte';
  import DaPreview from './research/DaPreview.svelte';

  export let turns = [];

  const dispatch = createEventDispatcher();
  const NUM_LAYERS = 80;

  // ── State ──────────────────────────────────────────────────────────
  let daConfig = null;
  let appliedConfig = null;   // snapshot at last apply / load
  let preview = null;
  let loading = false;
  let error = null;
  let errorTimer = null;

  // Section open/closed state
  let deltasOpen = false;
  let historyOpen = false;
  let hypothesisOpen = false;
  let testOpen = false;

  // ── Derived: config state ─────────────────────────────────────────
  $: dirty = daConfig && appliedConfig && !configsEqual(daConfig, appliedConfig);

  $: configSummary = daConfig
    ? `Train when z > ${daConfig.k_factor?.toFixed(1)}σ (min ${daConfig.min_turns} turns)`
    : '...';

  // ── Derived: latest turn data ─────────────────────────────────────
  $: latestTurn = turns.length > 0 ? turns[turns.length - 1] : null;
  $: latestStats = latestTurn?.layer_stats ?? {};

  // Layer means array
  $: layerMeans = Array.from({ length: NUM_LAYERS }, (_, i) => latestStats[i]?.mean ?? 0);

  // Activation strip metrics
  $: stripMax = Math.max(...layerMeans, 1e-10);
  $: peakLayer = (() => {
    let maxVal = 0, maxIdx = 0;
    for (let i = 0; i < layerMeans.length; i++) {
      if (layerMeans[i] > maxVal) { maxVal = layerMeans[i]; maxIdx = i; }
    }
    return { idx: maxIdx, val: maxVal };
  })();
  $: activeCount = layerMeans.filter(v => v > 1e-8).length;
  $: spread = (() => {
    if (layerMeans.length === 0) return 0;
    const mean = layerMeans.reduce((s, v) => s + v, 0) / layerMeans.length;
    const variance = layerMeans.reduce((s, v) => s + (v - mean) ** 2, 0) / layerMeans.length;
    return Math.sqrt(variance);
  })();

  // ── Derived: turn deltas ──────────────────────────────────────────
  $: deltas = (() => {
    if (turns.length < 2) return [];
    const curr = turns[turns.length - 1].layer_stats;
    const prev = turns[turns.length - 2].layer_stats;
    if (!curr || !prev) return [];
    const result = [];
    for (let i = 0; i < NUM_LAYERS; i++) {
      const c = curr[i]?.mean ?? 0;
      const p = prev[i]?.mean ?? 0;
      if (p < 1e-10 && c < 1e-10) continue;
      const base = Math.max(p, 1e-10);
      const pct = ((c - p) / base) * 100;
      if (Math.abs(pct) > 5) {
        result.push({ layer: i, prev: p, curr: c, pct });
      }
    }
    result.sort((a, b) => Math.abs(b.pct) - Math.abs(a.pct));
    return result.slice(0, 20);
  })();

  // Trainable count for Test & Apply badge
  $: trainableCount = turns.filter(t => (t.da_z ?? 0) > (daConfig?.k_factor ?? 1.5)).length;

  // ── Lifecycle ──────────────────────────────────────────────────────

  onMount(async () => {
    try {
      daConfig = await ttGetDaConfig();
      appliedConfig = structuredClone(daConfig);
    } catch (e) {
      showError(e);
    }
  });

  onDestroy(() => {
    if (errorTimer) clearTimeout(errorTimer);
  });

  // ── Handlers ───────────────────────────────────────────────────────

  async function handleConfigChange(event) {
    daConfig = event.detail;
    if (turns.length === 0) return;
    try {
      preview = await ttPreviewDa(daConfig);
    } catch (e) {
      showError(e);
    }
  }

  async function handleApply() {
    if (!daConfig) return;
    loading = true;
    error = null;
    try {
      await ttSetDaConfig(daConfig);
      await ttRecomputeDa();
      appliedConfig = structuredClone(daConfig);
      preview = null;
      dispatch('configApplied');
    } catch (e) {
      showError(e);
    } finally {
      loading = false;
    }
  }

  // ── Utilities ──────────────────────────────────────────────────────

  function showError(e) {
    error = typeof e === 'string' ? e : (e?.message || String(e));
    if (errorTimer) clearTimeout(errorTimer);
    errorTimer = setTimeout(() => { error = null; }, 8000);
  }

  function fmt(v) {
    return v != null ? v.toFixed(2) : '?';
  }

  function configsEqual(a, b) {
    if (!a || !b) return false;
    return a.k_factor === b.k_factor && a.min_turns === b.min_turns;
  }

  // Tooltip state for activation strip
  let stripTooltip = null;
  let stripTooltipX = 0;
  let stripTooltipY = 0;

  function handleStripEnter(e, idx) {
    const stat = latestStats[idx];
    stripTooltip = {
      layer: idx,
      mean: stat?.mean ?? 0,
      mean_abs_k: stat?.mean_abs_k ?? stat?.mean ?? 0,
      mean_abs_v: stat?.mean_abs_v ?? 0,
      max_abs: stat?.max_abs ?? 0,
      std_dev: stat?.std_dev ?? 0,
      sparsity: stat?.sparsity ?? 0,
    };
    const rect = e.currentTarget.closest('.activation-strip')?.getBoundingClientRect();
    if (rect) {
      stripTooltipX = e.clientX - rect.left;
      stripTooltipY = e.clientY - rect.top;
    }
  }

  function handleStripMove(e) {
    const rect = e.currentTarget.closest('.activation-strip')?.getBoundingClientRect();
    if (rect) {
      stripTooltipX = e.clientX - rect.left;
      stripTooltipY = e.clientY - rect.top;
    }
  }

  function handleStripLeave() {
    stripTooltip = null;
  }
</script>

<div class="research-panel">
  <!-- ── Error bar ──────────────────────────────────────────────── -->
  {#if error}
    <div class="error-bar">
      <span class="error-text">{error}</span>
      <button class="error-dismiss" on:click={() => { error = null; }}>x</button>
    </div>
  {/if}

  <!-- ═══ Section 0: DA Pipeline (always visible) ═══ -->
  <div class="section">
    <div class="section-header-static">
      <span class="section-title">DA PIPELINE</span>
      {#if latestTurn}
        <span class="section-badge">
          DA = {latestTurn.da.toFixed(6)} | z={latestTurn.da_z?.toFixed(1) ?? '0.0'}σ | {(latestTurn.da_z ?? 0) > (daConfig?.k_factor ?? 1.5) ? 'TRAIN' : 'skip'}
        </span>
      {:else}
        <span class="section-badge dim">No data</span>
      {/if}
    </div>
    <div style="padding: 2px 6px 4px;">
      <PipelineView turn={latestTurn} daConfig={daConfig} />
    </div>
  </div>

  <!-- ═══ Section 1: Layer Activation Strip (always visible) ═══ -->
  <div class="section">
    <div class="section-header-static">
      <span class="section-title">LAYER ACTIVATION</span>
      {#if latestTurn}
        <span class="section-badge">
          Peak: L{peakLayer.idx} ({peakLayer.val.toFixed(4)}) | {activeCount}/{NUM_LAYERS} | σ {spread.toFixed(4)}
        </span>
      {:else}
        <span class="section-badge dim">No data</span>
      {/if}
    </div>
    <div class="activation-strip" role="presentation" on:mouseleave={handleStripLeave}>
      {#each layerMeans as val, idx}
        {@const alpha = stripMax > 1e-10 ? Math.min(val / stripMax, 1) : 0}
        <div
          class="strip-cell"
          style="opacity: {0.05 + alpha * 0.95}"
          role="presentation"
          on:mouseenter={(e) => handleStripEnter(e, idx)}
          on:mousemove={handleStripMove}
        ></div>
      {/each}
      {#if stripTooltip}
        <div class="strip-tooltip"
             style="left: {stripTooltipX + 10}px; top: {stripTooltipY - 60}px">
          <div class="tt-header">Layer {stripTooltip.layer}</div>
          <div class="tt-row"><span>mean_abs_k</span><span>{stripTooltip.mean_abs_k.toFixed(5)}</span></div>
          <div class="tt-row"><span>mean_abs_v</span><span>{stripTooltip.mean_abs_v.toFixed(5)}</span></div>
          <div class="tt-row"><span>max_abs</span><span>{stripTooltip.max_abs.toFixed(5)}</span></div>
          <div class="tt-row"><span>std_dev</span><span>{stripTooltip.std_dev.toFixed(5)}</span></div>
          <div class="tt-row"><span>sparsity</span><span>{stripTooltip.sparsity.toFixed(4)}</span></div>
        </div>
      {/if}
    </div>
  </div>

  <!-- ═══ Section 2: Turn Deltas ═══ -->
  <div class="section">
    <button class="section-header" on:click={() => deltasOpen = !deltasOpen}>
      <span class="chevron" class:open={deltasOpen}>▾</span>
      <span class="section-title">TURN DELTAS</span>
      <span class="section-badge">
        {#if turns.length < 2}
          First turn — no comparison
        {:else}
          {deltas.length} layers Δ>5%
        {/if}
      </span>
    </button>
    {#if deltasOpen}
      <div class="section-body" transition:slide|local={{ duration: 120 }}>
        {#if turns.length < 2}
          <div class="empty-msg">Need at least 2 turns to compute deltas.</div>
        {:else if deltas.length === 0}
          <div class="empty-msg">No layers changed more than 5%.</div>
        {:else}
          <table class="delta-table">
            <thead>
              <tr>
                <th>Layer</th>
                <th>Prev</th>
                <th>Curr</th>
                <th>Δ%</th>
              </tr>
            </thead>
            <tbody>
              {#each deltas as d}
                <tr>
                  <td class="mono">L{d.layer}</td>
                  <td class="mono">{d.prev.toFixed(5)}</td>
                  <td class="mono">{d.curr.toFixed(5)}</td>
                  <td class="mono" class:delta-up={d.pct > 0} class:delta-down={d.pct < 0}>
                    {d.pct > 0 ? '+' : ''}{d.pct.toFixed(1)}%
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
    {/if}
  </div>

  <!-- ═══ Section 3: Layer History ═══ -->
  <div class="section">
    <button class="section-header" on:click={() => historyOpen = !historyOpen}>
      <span class="chevron" class:open={historyOpen}>▾</span>
      <span class="section-title">LAYER HISTORY</span>
      <span class="section-badge">{turns.length} turns recorded</span>
    </button>
    {#if historyOpen}
      <div class="section-body" transition:slide|local={{ duration: 120 }}>
        <LayerHeatmap {turns} useZoneColors={false} />
      </div>
    {/if}
  </div>

  <!-- ═══ Section 4: Signal Hypothesis ═══ -->
  <div class="section">
    <button class="section-header" on:click={() => hypothesisOpen = !hypothesisOpen}>
      <span class="chevron" class:open={hypothesisOpen}>▾</span>
      <span class="section-title">SIGNAL HYPOTHESIS</span>
      <span class="section-badge">
        {configSummary}
        {#if dirty}
          <span class="sync-badge modified">MODIFIED</span>
        {:else if appliedConfig}
          <span class="sync-badge synced">SYNCED</span>
        {/if}
      </span>
    </button>
    {#if hypothesisOpen}
      <div class="section-body" transition:slide|local={{ duration: 120 }}>
        {#if daConfig}
          <FormulaEditor {daConfig} on:change={handleConfigChange} />
        {:else}
          <div class="empty-msg">Loading DA config...</div>
        {/if}
      </div>
    {/if}
  </div>

  <!-- ═══ Section 5: Test & Apply ═══ -->
  <div class="section">
    <button class="section-header" on:click={() => testOpen = !testOpen}>
      <span class="chevron" class:open={testOpen}>▾</span>
      <span class="section-title">TEST & APPLY</span>
      <span class="section-badge">{trainableCount}/{turns.length} above {(daConfig?.k_factor ?? 1.5).toFixed(1)}σ</span>
    </button>
    {#if testOpen}
      <div class="section-body" transition:slide|local={{ duration: 120 }}>
        <DaPreview {turns} {preview} kFactor={daConfig?.k_factor ?? 1.5} {loading} on:apply={handleApply} />
      </div>
    {/if}
  </div>
</div>

<style>
  /* ── Panel root ─────────────────────────────────────────────────── */
  .research-panel {
    display: flex;
    flex-direction: column;
    gap: 0;
    height: 100%;
    min-height: 0;
    overflow-y: auto;
  }

  /* ── Error bar ──────────────────────────────────────────────────── */
  .error-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 3px 6px;
    background: rgba(248, 113, 113, 0.12);
    border-bottom: 1px solid rgba(248, 113, 113, 0.25);
    flex-shrink: 0;
  }

  .error-text {
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 9px;
    color: #f87171;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .error-dismiss {
    font-size: 9px;
    font-family: monospace;
    color: #f87171;
    background: none;
    border: none;
    cursor: pointer;
    padding: 0 2px;
    line-height: 1;
    flex-shrink: 0;
    opacity: 0.6;
  }

  .error-dismiss:hover {
    opacity: 1;
  }

  /* ── Sections ───────────────────────────────────────────────────── */
  .section {
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .section-header-static {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 6px;
    background: var(--bg-tertiary, #1a1a24);
    gap: 8px;
    min-height: 22px;
  }

  .section-header {
    display: flex;
    align-items: center;
    width: 100%;
    padding: 4px 6px;
    background: var(--bg-tertiary, #1a1a24);
    border: none;
    cursor: pointer;
    gap: 6px;
    min-height: 22px;
    text-align: left;
    transition: background 0.1s;
  }

  .section-header:hover {
    background: var(--bg-secondary, #22222e);
  }

  .chevron {
    font-size: 10px;
    color: var(--text-muted, #888);
    transition: transform 0.12s;
    transform: rotate(-90deg);
    flex-shrink: 0;
    width: 10px;
    display: inline-block;
  }

  .chevron.open {
    transform: rotate(0deg);
  }

  .section-title {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    letter-spacing: 0.8px;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    flex-shrink: 0;
  }

  .section-badge {
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 9px;
    color: var(--text-secondary, #aaa);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-left: auto;
  }

  .section-badge.dim {
    color: var(--text-disabled, #555);
  }

  .section-body {
    padding: 4px 6px 4px;
  }

  /* ── Sync badges (inline in section badge) ──────────────────────── */
  .sync-badge {
    font-size: 7px;
    font-family: monospace;
    font-weight: 700;
    letter-spacing: 0.5px;
    text-transform: uppercase;
    padding: 0 4px;
    line-height: 14px;
    border-radius: 2px;
    white-space: nowrap;
    margin-left: 4px;
    display: inline-block;
    vertical-align: middle;
  }

  .sync-badge.modified {
    color: #facc15;
    background: rgba(250, 204, 21, 0.1);
    border: 1px solid rgba(250, 204, 21, 0.25);
  }

  .sync-badge.synced {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.08);
    border: 1px solid rgba(74, 222, 128, 0.2);
  }

  /* ── Activation strip ───────────────────────────────────────────── */
  .activation-strip {
    display: flex;
    padding: 2px 6px 4px;
    gap: 0;
    position: relative;
  }

  .strip-cell {
    flex: 1;
    height: 20px;
    background: rgba(220, 220, 230, 1);
    cursor: crosshair;
    min-width: 0;
  }

  .strip-cell:hover {
    outline: 1px solid rgba(255, 255, 255, 0.5);
    outline-offset: -1px;
    z-index: 1;
  }

  /* ── Strip tooltip ──────────────────────────────────────────────── */
  .strip-tooltip {
    position: absolute;
    background: var(--bg-primary, #0d0d0d);
    border: 1px solid var(--border-primary, #444);
    padding: 5px 7px;
    font-size: 9px;
    font-family: monospace;
    color: var(--text-primary, #eee);
    border-radius: 3px;
    pointer-events: none;
    white-space: nowrap;
    z-index: 20;
    box-shadow: 0 2px 6px rgba(0,0,0,0.5);
    min-width: 130px;
  }

  .tt-header {
    font-weight: 700;
    font-size: 10px;
    margin-bottom: 3px;
    padding-bottom: 2px;
    border-bottom: 1px solid var(--border-secondary, #333);
    color: var(--text-secondary, #ccc);
  }

  .tt-row {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    line-height: 1.5;
  }

  .tt-row span:first-child {
    color: var(--text-muted, #888);
  }

  .tt-row span:last-child {
    font-variant-numeric: tabular-nums;
  }

  /* ── Delta table ────────────────────────────────────────────────── */
  .delta-table {
    width: 100%;
    border-collapse: collapse;
    font-family: monospace;
    font-size: 9px;
  }

  .delta-table th {
    font-size: 8px;
    font-weight: 600;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    letter-spacing: 0.3px;
    text-align: left;
    padding: 2px 6px;
    border-bottom: 1px solid var(--border-secondary, #333);
  }

  .delta-table td {
    padding: 1px 6px;
    color: var(--text-secondary, #aaa);
    line-height: 1.6;
  }

  .delta-table tr:hover td {
    background: rgba(255, 255, 255, 0.03);
  }

  .mono {
    font-variant-numeric: tabular-nums;
  }

  .delta-up {
    color: #4ade80 !important;
  }

  .delta-down {
    color: #f87171 !important;
  }

  /* ── Empty message ──────────────────────────────────────────────── */
  .empty-msg {
    font-size: 10px;
    font-family: monospace;
    color: var(--text-disabled, #666);
    padding: 6px 0;
  }
</style>
