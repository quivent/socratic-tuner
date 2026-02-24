<script>
  import { ZONE_COLORS, ZONE_RANGES } from '../../../lib/zoneConstants.js';
  import { ttGetZones, ttSetZones, ttRecomputeDa } from '../../../lib/torchTunerApi.js';
  import { createEventDispatcher } from 'svelte';

  export let turn = null;
  export let daConfig = null;

  const dispatch = createEventDispatcher();
  const NUM_LAYERS = 80;

  // Stage expand state
  let expanded = { inference: false, kvcache: false, zones: false, sources: false, da: false };

  // Zone editor state
  let editingZones = false;
  let editZones = [];
  let zoneError = null;

  function toggle(stage) {
    expanded[stage] = !expanded[stage];
    expanded = expanded;
  }

  // ── Derived values ──────────────────────────────────────────────────

  // Inference stage
  $: tps = turn?.tokens_per_second ?? 0;
  $: elapsed = turn?.elapsed ?? 0;

  // KV Cache stage
  $: layerCount = turn ? Object.keys(turn.layer_stats || {}).length : 0;

  // Raw signal values
  $: rawNovelty = turn?.signals?.novelty ?? 0;
  $: rawEntropy = turn?.signals?.entropy ?? 0;
  $: rawConfidence = turn?.signals?.confidence ?? 0;

  // DA — always red (dopamine zone color)
  $: da = turn?.da ?? 0;
  $: daZ = turn?.da_z ?? 0;
  $: kFactor = daConfig?.k_factor ?? 1.5;
  $: daColor = '#f87171';

  // Per-zone means from layer_stats (for the zone strip)
  $: zoneMeans = ZONE_RANGES.map(z => {
    let sum = 0, count = 0;
    if (turn?.layer_stats) {
      for (let i = z.start; i < z.end; i++) {
        const s = turn.layer_stats[i];
        if (s) { sum += s.mean ?? 0; count++; }
      }
    }
    return { ...z, mean: count > 0 ? sum / count : 0 };
  });

  // Named zone means for display
  $: daZoneMean = zoneMeans.find(z => z.name === 'DA')?.mean ?? 0;
  $: achZoneMean = zoneMeans.find(z => z.name === 'ACh')?.mean ?? 0;

  // ── Helper functions ────────────────────────────────────────────────

  function fmtSig(v) {
    if (v == null) return '?';
    const a = Math.abs(v);
    if (a >= 0.01) return v.toFixed(4);
    if (a >= 0.001) return v.toFixed(5);
    if (a === 0) return '0';
    return v.toExponential(2);
  }

  function fmt(v, d = 5) { return v != null ? v.toFixed(d) : '?'; }

  // ── Zone editor ─────────────────────────────────────────────────────

  function startEditZones() {
    editZones = ZONE_RANGES.map(z => ({ name: z.name, start: z.start, end: z.end }));
    editingZones = true;
    zoneError = null;
  }

  function cancelEditZones() {
    editingZones = false;
    zoneError = null;
  }

  async function saveZones() {
    zoneError = null;
    // Validate: no gaps, no overlaps, covers 0-80
    editZones.sort((a, b) => a.start - b.start);
    if (editZones[0]?.start !== 0) { zoneError = 'First zone must start at 0'; return; }
    const last = editZones[editZones.length - 1];
    if (last?.end !== 80) { zoneError = 'Last zone must end at 80'; return; }
    for (let i = 1; i < editZones.length; i++) {
      if (editZones[i].start !== editZones[i - 1].end) {
        zoneError = `Gap/overlap between ${editZones[i - 1].name} and ${editZones[i].name}`;
        return;
      }
    }
    try {
      await ttSetZones(editZones);
      await ttRecomputeDa();
      editingZones = false;
      dispatch('zonesChanged');
    } catch (e) {
      zoneError = String(e?.message || e);
    }
  }

  function resetZones() {
    editZones = ZONE_RANGES.map(z => ({ name: z.name, start: z.start, end: z.end }));
    zoneError = null;
  }
</script>

<div class="pipeline-view">
  {#if !turn}
    <div class="empty-msg">No turn data — ask a question first</div>
  {:else}
    <div class="pipeline-stages">
      <!-- ── INFERENCE ─────────────────────────────────────── -->
      <button class="stage" on:click={() => toggle('inference')}>
        <div class="stage-header">INFERENCE</div>
        <div class="stage-value">{fmt(tps, 1)} tok/s</div>
        <div class="stage-sub">{fmt(elapsed, 2)}s</div>
      </button>
      <div class="arrow">&#8594;</div>

      <!-- ── KV CACHE ──────────────────────────────────────── -->
      <button class="stage" on:click={() => toggle('kvcache')}>
        <div class="stage-header">KV CACHE</div>
        <div class="stage-value">{layerCount} layers</div>
        <div class="stage-sub">last-tok</div>
      </button>
      <div class="arrow">&#8594;</div>

      <!-- ── ZONES ─────────────────────────────────────────── -->
      <button class="stage" on:click={() => toggle('zones')}>
        <div class="stage-header">ZONES</div>
        <div class="zone-strip-mini">
          {#each zoneMeans as z}
            <div class="zone-bar-mini" style="flex: {z.end - z.start}; background: {ZONE_COLORS[z.name]}; opacity: {0.3 + Math.min(z.mean * 20, 0.7)}"></div>
          {/each}
        </div>
        <div class="stage-sub">{ZONE_RANGES.length} zones</div>
      </button>
      <div class="arrow">&#8594;</div>

      <!-- ── SOURCES ───────────────────────────────────────── -->
      <button class="stage" on:click={() => toggle('sources')}>
        <div class="stage-header">SOURCES</div>
        <div class="stage-value trio">
          <span style="color:#f87171">DA={fmtSig(daZoneMean)}</span>
          <span style="color:#fb923c">N={fmt(rawNovelty, 3)}</span>
          <span style="color:#60a5fa">ACh={fmtSig(achZoneMean)}</span>
        </div>
      </button>
      <div class="arrow">&#8594;</div>

      <!-- ── DA ────────────────────────────────────────────── -->
      <button class="stage da-stage" on:click={() => toggle('da')} style="--da-color: {daColor}">
        <div class="stage-header">DA</div>
        <div class="stage-value da-value" style="color: {daColor}">{fmtSig(da)}</div>
        <div class="stage-sub" style="color: {daColor}">{daZ > kFactor ? `${daZ.toFixed(1)}σ TRAIN` : `${daZ.toFixed(1)}σ`}</div>
      </button>
    </div>

    <!-- ── Expanded detail panels ──────────────────────────── -->

    {#if expanded.inference}
      <div class="detail-panel">
        <div class="detail-title">INFERENCE DETAILS</div>
        <div class="detail-row"><span>Tokens/sec</span><span class="mono">{fmt(tps, 1)}</span></div>
        <div class="detail-row"><span>Elapsed</span><span class="mono">{fmt(elapsed, 2)}s</span></div>
        <div class="detail-row"><span>Turn index</span><span class="mono">{turn.turn_idx}</span></div>
      </div>
    {/if}

    {#if expanded.kvcache}
      <div class="detail-panel">
        <div class="detail-title">KV CACHE DETAILS</div>
        <div class="detail-row"><span>Layers with data</span><span class="mono">{layerCount} / {NUM_LAYERS}</span></div>
        <div class="detail-row"><span>Extraction mode</span><span class="mono">zones (last-token-only)</span></div>
        <div class="detail-row"><span>Signal level</span><span class="mono">zones (skip per-head)</span></div>
      </div>
    {/if}

    {#if expanded.zones}
      <div class="detail-panel">
        <div class="detail-title">ZONE MAPPING</div>
        <div class="zone-strip-full">
          {#each ZONE_RANGES as z, i}
            <div class="zone-bar-full" style="flex: {z.end - z.start}; background: {ZONE_COLORS[z.name]}">
              <span class="zone-bar-label">{z.name}</span>
              <span class="zone-bar-range">{z.start}-{z.end}</span>
            </div>
          {/each}
        </div>
        <div class="zone-table">
          {#each zoneMeans as z}
            <div class="detail-row">
              <span>
                <span class="zone-dot" style="background: {ZONE_COLORS[z.name]}"></span>
                {z.name} [{z.start}-{z.end}]
              </span>
              <span class="mono">{fmt(z.mean, 5)}</span>
            </div>
          {/each}
        </div>
        {#if !editingZones}
          <button class="small-btn" on:click={startEditZones}>Edit Zones</button>
        {:else}
          <div class="zone-editor">
            <div class="detail-title" style="margin-top: 4px">ZONE EDITOR</div>
            {#each editZones as z, i}
              <div class="zone-edit-row">
                <span class="zone-edit-name" style="color: {ZONE_COLORS[z.name]}">{z.name}</span>
                <input type="number" min="0" max="80" class="zone-edit-input"
                       bind:value={editZones[i].start} />
                <span class="zone-edit-sep">-</span>
                <input type="number" min="0" max="80" class="zone-edit-input"
                       bind:value={editZones[i].end} />
              </div>
            {/each}
            {#if zoneError}
              <div class="zone-error">{zoneError}</div>
            {/if}
            <div class="zone-edit-actions">
              <button class="small-btn" on:click={saveZones}>Save</button>
              <button class="small-btn dim" on:click={resetZones}>Reset</button>
              <button class="small-btn dim" on:click={cancelEditZones}>Cancel</button>
            </div>
          </div>
        {/if}
      </div>
    {/if}

    {#if expanded.sources}
      <div class="detail-panel">
        <div class="detail-title">SOURCE DECOMPOSITION (raw zone means)</div>
        <div class="source-detail">
          <div class="source-header" style="color: #f87171">DA (Dopamine) [70-80]</div>
          <div class="detail-row"><span>Zone mean</span><span class="mono">{fmtSig(daZoneMean)}</span></div>
        </div>
        <div class="source-detail">
          <div class="source-header" style="color: #60a5fa">ACh (Acetylcholine) [20-50]</div>
          <div class="detail-row"><span>Zone mean</span><span class="mono">{fmtSig(achZoneMean)}</span></div>
        </div>
        <div class="source-detail">
          <div class="source-header" style="color: #fb923c">Novelty (N)</div>
          <div class="detail-row"><span>Source</span><span class="mono">CV(entropy) = &sigma;(H)/&mu;(H)</span></div>
          <div class="detail-row"><span>Raw value</span><span class="mono">{fmtSig(rawNovelty)}</span></div>
          <div class="detail-row"><span>Avg entropy</span><span class="mono">{fmtSig(rawEntropy)}</span></div>
          <div class="detail-row"><span>Avg confidence</span><span class="mono">{fmtSig(rawConfidence)}</span></div>
        </div>
      </div>
    {/if}

    {#if expanded.da}
      <div class="detail-panel">
        <div class="detail-title">DA COMPUTATION</div>
        <div class="da-equation">
          DA = zone_mean(layers 70-80)
        </div>
        <div class="da-result">
          = <span class="mono" style="color: {daColor}; font-weight: 700">{fmtSig(da)}</span>
        </div>
        <div class="detail-row">
          <span>Z-score</span>
          <span class="mono" style="color: {daColor}">{daZ.toFixed(2)}σ</span>
        </div>
        <div class="detail-row">
          <span>Sensitivity</span>
          <span class="mono">{kFactor.toFixed(1)}σ</span>
        </div>
        <div class="detail-row">
          <span>Trainable?</span>
          <span class="mono" style="color: {daColor}">{daZ > kFactor ? 'YES' : 'NO'}</span>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .pipeline-view {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .empty-msg {
    font-size: 10px;
    font-family: monospace;
    color: var(--text-disabled, #666);
    padding: 6px 0;
    text-align: center;
  }

  /* ── Pipeline stages (horizontal flow) ─────────────────────── */
  .pipeline-stages {
    display: flex;
    align-items: stretch;
    gap: 0;
    overflow-x: auto;
    padding: 2px 0;
  }

  .stage {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    padding: 4px 3px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 3px;
    cursor: pointer;
    transition: all 0.12s ease;
    text-align: center;
  }

  .stage:hover {
    background: rgba(255, 255, 255, 0.05);
    border-color: rgba(255, 255, 255, 0.12);
  }

  .da-stage {
    border-color: var(--da-color, #4ade80);
    border-width: 1px;
  }

  .arrow {
    display: flex;
    align-items: center;
    font-size: 10px;
    color: var(--text-disabled, #555);
    padding: 0 1px;
    flex-shrink: 0;
  }

  .stage-header {
    font-size: 7px;
    font-weight: 700;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .stage-value {
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: 9px;
    color: var(--text-primary, #eee);
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }

  .stage-value.trio {
    display: flex;
    flex-direction: column;
    gap: 0;
    font-size: 8px;
    font-weight: 500;
    line-height: 1.3;
  }

  .stage-sub {
    font-size: 7px;
    color: var(--text-disabled, #666);
    font-family: monospace;
  }

  .da-value {
    font-size: 12px;
    font-weight: 800;
  }

  /* ── Zone mini-strip ───────────────────────────────────────── */
  .zone-strip-mini {
    display: flex;
    width: 100%;
    height: 6px;
    border-radius: 1px;
    overflow: hidden;
    gap: 0;
  }

  .zone-bar-mini {
    min-width: 0;
  }

  /* ── Zone full strip ───────────────────────────────────────── */
  .zone-strip-full {
    display: flex;
    width: 100%;
    height: 22px;
    border-radius: 2px;
    overflow: hidden;
    gap: 0;
    margin-bottom: 4px;
  }

  .zone-bar-full {
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    opacity: 0.75;
    position: relative;
  }

  .zone-bar-label {
    font-size: 7px;
    font-weight: 700;
    color: #000;
    text-shadow: 0 0 2px rgba(255,255,255,0.5);
    line-height: 1;
  }

  .zone-bar-range {
    font-size: 6px;
    color: rgba(0,0,0,0.6);
    line-height: 1;
  }

  /* ── Detail panels (expanded content) ──────────────────────── */
  .detail-panel {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid rgba(255, 255, 255, 0.06);
    border-radius: 3px;
    padding: 4px 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .detail-title {
    font-size: 8px;
    font-weight: 700;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .detail-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 9px;
    color: var(--text-secondary, #aaa);
    gap: 8px;
  }

  .detail-row span:first-child {
    color: var(--text-muted, #888);
    font-size: 8px;
  }

  .mono {
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-variant-numeric: tabular-nums;
  }

  /* ── Zone dot ──────────────────────────────────────────────── */
  .zone-dot {
    display: inline-block;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    margin-right: 3px;
    vertical-align: middle;
  }

  /* ── Source detail ──────────────────────────────────────────── */
  .source-detail {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: 2px 0;
  }

  .source-detail + .source-detail {
    border-top: 1px solid rgba(255, 255, 255, 0.04);
    padding-top: 3px;
  }

  .source-header {
    font-size: 9px;
    font-weight: 700;
    font-family: monospace;
  }

  /* ── Normalization detail ──────────────────────────────────── */
  .norm-transform {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: 2px 0;
  }

  .norm-row {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 9px;
    color: var(--text-secondary, #aaa);
  }

  .norm-arrow {
    color: var(--text-disabled, #555);
  }

  .norm-note {
    font-size: 7px;
    color: var(--text-disabled, #555);
  }

  .norm-formula-sub {
    font-family: monospace;
    font-size: 7px;
    color: var(--text-disabled, #666);
    padding-left: 16px;
    margin-top: -1px;
    margin-bottom: 1px;
  }

  .mini-sigmoid {
    display: flex;
    justify-content: center;
    padding: 2px 0;
    background: rgba(0, 0, 0, 0.15);
    border-radius: 2px;
    border: 1px solid rgba(255, 255, 255, 0.04);
  }

  /* ── DA equation ───────────────────────────────────────────── */
  .da-equation {
    font-family: monospace;
    font-size: 10px;
    color: var(--text-secondary, #aaa);
    text-align: center;
    padding: 3px 0;
    background: rgba(74, 222, 128, 0.04);
    border-radius: 2px;
  }

  .da-w {
    color: #facc15;
    font-weight: 600;
  }

  .da-result {
    font-family: monospace;
    font-size: 9px;
    color: var(--text-secondary, #aaa);
    text-align: center;
    padding-bottom: 2px;
  }

  /* ── Zone editor ───────────────────────────────────────────── */
  .zone-editor {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding-top: 2px;
    border-top: 1px solid rgba(255, 255, 255, 0.06);
  }

  .zone-edit-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .zone-edit-name {
    font-family: monospace;
    font-size: 9px;
    font-weight: 700;
    min-width: 30px;
  }

  .zone-edit-input {
    width: 36px;
    font-family: monospace;
    font-size: 9px;
    color: var(--text-primary, #eee);
    background: var(--bg-input, var(--bg-primary, #0d0d0d));
    border: 1px solid var(--border-primary, #333);
    border-radius: 2px;
    padding: 1px 3px;
    text-align: center;
    -moz-appearance: textfield;
  }

  .zone-edit-input::-webkit-inner-spin-button,
  .zone-edit-input::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  .zone-edit-sep {
    font-size: 9px;
    color: var(--text-disabled, #555);
  }

  .zone-edit-actions {
    display: flex;
    gap: 4px;
    padding-top: 2px;
  }

  .zone-error {
    font-size: 8px;
    color: #f87171;
    font-family: monospace;
  }

  .small-btn {
    font-size: 8px;
    font-family: monospace;
    color: var(--text-secondary, #aaa);
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 2px;
    padding: 2px 6px;
    cursor: pointer;
    transition: all 0.12s ease;
  }

  .small-btn:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--text-primary, #eee);
  }

  .small-btn.dim {
    color: var(--text-disabled, #666);
  }
</style>
