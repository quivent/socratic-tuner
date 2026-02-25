<script>
  import { createEventDispatcher, onMount } from 'svelte';
  import { ttSetThreshold } from '../../lib/torchTunerApi.js';

  export let connected = false;
  export let turns = [];
  export let threshold = 0.6;
  export const status = null;

  const dispatch = createEventDispatcher();

  // ── Derived state ──────────────────────────────────────────
  $: highDaTurns = turns.filter(t => t.da >= threshold);
  $: highDaCount = highDaTurns.length;
  $: belowCount = turns.length - highDaCount;
  $: hasTurns = turns.length > 0;

  // Session elapsed time
  let sessionStart = null;
  let elapsed = '00:00:00';
  let elapsedInterval = null;

  // Last refresh timestamp
  let lastRefresh = null;
  $: lastRefreshText = lastRefresh
    ? lastRefresh.toLocaleTimeString('en-US', { hour12: false, hour: '2-digit', minute: '2-digit', second: '2-digit' })
    : '--:--:--';

  // Approximate signal data size (rough: ~200 bytes per turn of signal data)
  $: dataKB = turns.length > 0
    ? Math.max(1, Math.round(turns.length * 0.2))
    : 0;

  // Direct numeric input value (kept in sync with slider)
  let thresholdInput = threshold.toFixed(2);
  $: thresholdInput = threshold.toFixed(2);

  // ── Slider tick marks ──────────────────────────────────────
  const ticks = Array.from({ length: 10 }, (_, i) => (i + 1) * 0.1);

  // ── Elapsed timer ──────────────────────────────────────────
  function updateElapsed() {
    if (!sessionStart) { elapsed = '00:00:00'; return; }
    const diff = Math.floor((Date.now() - sessionStart) / 1000);
    const h = String(Math.floor(diff / 3600)).padStart(2, '0');
    const m = String(Math.floor((diff % 3600) / 60)).padStart(2, '0');
    const s = String(diff % 60).padStart(2, '0');
    elapsed = `${h}:${m}:${s}`;
  }

  onMount(() => {
    sessionStart = Date.now();
    elapsedInterval = setInterval(updateElapsed, 1000);
    return () => { if (elapsedInterval) clearInterval(elapsedInterval); };
  });

  // ── Handlers ───────────────────────────────────────────────
  function handleSliderInput(e) {
    const val = parseFloat(e.target.value);
    threshold = val;
    dispatch('thresholdChanged', val);
    ttSetThreshold(val);
  }

  function handleNumericInput(e) {
    const raw = e.target.value.replace(/[^0-9.]/g, '');
    let val = parseFloat(raw);
    if (isNaN(val)) return;
    val = Math.max(0.1, Math.min(1.0, val));
    val = Math.round(val * 100) / 100;
    threshold = val;
    thresholdInput = val.toFixed(2);
    dispatch('thresholdChanged', val);
    ttSetThreshold(val);
  }

  function handleNumericKeydown(e) {
    if (e.key === 'Enter') {
      e.target.blur();
      handleNumericInput(e);
    }
  }

  function handleRefresh() {
    lastRefresh = new Date();
    dispatch('refresh');
  }
</script>

<div class="instrument-bar">
  <!-- ── Action buttons ─────────────────────────────────────── -->
  <div class="btn-group">
    <div class="btn-wrapper">
      <button
        class="inst-btn train"
        disabled={highDaCount === 0 || !connected}
        on:click={() => dispatch('train')}
      >
        <span class="btn-indicator train-dot" class:active={highDaCount > 0 && connected}></span>
        TRAIN<span class="btn-detail">({highDaCount} cand, DA &ge; {threshold.toFixed(2)})</span>
      </button>
      <span class="shortcut-hint">&mdash;</span>
    </div>

    <div class="btn-wrapper">
      <button
        class="inst-btn steer"
        disabled={highDaCount === 0 || !connected}
        on:click={() => dispatch('steer')}
      >
        <span class="btn-indicator steer-dot" class:active={highDaCount > 0 && connected}></span>
        EXTRACT VECTOR<span class="btn-detail">({highDaCount} src)</span>
      </button>
      <span class="shortcut-hint">&mdash;</span>
    </div>

    <div class="btn-wrapper">
      <button
        class="inst-btn neutral"
        disabled={!hasTurns}
        on:click={() => dispatch('save')}
      >
        EXPORT SESSION
      </button>
      <span class="shortcut-hint">&mdash;</span>
    </div>

    <div class="btn-wrapper">
      <button
        class="inst-btn neutral refresh-btn"
        disabled={!connected}
        on:click={handleRefresh}
        title="Refresh data"
      >
        <svg class="refresh-icon" viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.8">
          <path d="M13.5 8a5.5 5.5 0 1 1-1.1-3.3" stroke-linecap="round" stroke-linejoin="round"/>
          <path d="M13.5 3v2h-2" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </button>
      <span class="shortcut-hint mono">{lastRefreshText}</span>
    </div>
  </div>

  <!-- ── Separator ──────────────────────────────────────────── -->
  <div class="v-sep"></div>

  <!-- ── Threshold control ──────────────────────────────────── -->
  <div class="threshold-block">
    <div class="threshold-header">
      <span class="ctrl-label">DA THRESHOLD</span>
    </div>
    <div class="threshold-row">
      <div class="slider-box">
        <input
          type="range"
          min="0.10"
          max="1.00"
          step="0.01"
          value={threshold}
          on:input={handleSliderInput}
          class="threshold-slider"
        />
        <div class="tick-track">
          {#each ticks as t}
            <span class="tick" style="left: {((t - 0.1) / 0.9) * 100}%"></span>
          {/each}
        </div>
      </div>
      <input
        type="text"
        class="threshold-numeric"
        value={thresholdInput}
        on:blur={handleNumericInput}
        on:keydown={handleNumericKeydown}
        maxlength="4"
      />
    </div>
    <div class="threshold-stats">
      <span class="stat-above">{highDaCount}</span>/<span class="stat-total">{turns.length}</span>
      <span class="stat-label">above</span>
    </div>
  </div>

  <!-- ── Separator ──────────────────────────────────────────── -->
  <div class="v-sep"></div>

  <!-- ── Session info strip ─────────────────────────────────── -->
  <div class="session-strip">
    <span class="ctrl-label">SESSION</span>
    <div class="session-cells">
      <div class="session-cell">
        <span class="cell-val mono">{turns.length}</span>
        <span class="cell-label">turns</span>
      </div>
      <div class="session-cell">
        <span class="cell-val mono">{elapsed}</span>
        <span class="cell-label">elapsed</span>
      </div>
      <div class="session-cell">
        <span class="cell-val mono">{dataKB > 0 ? `~${dataKB}KB` : '--'}</span>
        <span class="cell-label">data</span>
      </div>
    </div>
  </div>
</div>

<style>
  /* ── Instrument bar layout ──────────────────────────────── */
  .instrument-bar {
    display: flex;
    align-items: flex-start;
    gap: 0;
    padding: 3px 10px;
    border-bottom: 1px solid var(--border-primary);
    background: var(--bg-secondary);
    min-height: 34px;
    user-select: none;
  }

  /* ── Button group ───────────────────────────────────────── */
  .btn-group {
    display: flex;
    align-items: flex-start;
    gap: 4px;
    flex-shrink: 0;
  }

  .btn-wrapper {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
  }

  /* ── Instrument button base ─────────────────────────────── */
  .inst-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 4px 8px;
    border-radius: 3px;
    font-size: 11px;
    font-weight: 700;
    font-family: inherit;
    letter-spacing: 0.3px;
    cursor: pointer;
    transition: background 0.12s, opacity 0.12s;
    white-space: nowrap;
    line-height: 1.3;
    border: 1px solid;
  }

  .inst-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .btn-detail {
    font-weight: 400;
    font-size: 10px;
    opacity: 0.8;
    font-family: 'SF Mono', 'Cascadia Code', 'Fira Code', monospace;
  }

  /* ── State indicator dots ───────────────────────────────── */
  .btn-indicator {
    display: inline-block;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .train-dot { background: rgba(74, 222, 128, 0.3); }
  .train-dot.active { background: #4ade80; box-shadow: 0 0 4px rgba(74, 222, 128, 0.5); }
  .steer-dot { background: rgba(167, 139, 250, 0.3); }
  .steer-dot.active { background: #a78bfa; box-shadow: 0 0 4px rgba(167, 139, 250, 0.5); }

  /* ── Button color variants ──────────────────────────────── */
  .inst-btn.train {
    background: rgba(74, 222, 128, 0.08);
    color: #4ade80;
    border-color: rgba(74, 222, 128, 0.25);
  }
  .inst-btn.train:hover:not(:disabled) {
    background: rgba(74, 222, 128, 0.18);
  }

  .inst-btn.steer {
    background: rgba(167, 139, 250, 0.08);
    color: #a78bfa;
    border-color: rgba(167, 139, 250, 0.25);
  }
  .inst-btn.steer:hover:not(:disabled) {
    background: rgba(167, 139, 250, 0.18);
  }

  .inst-btn.neutral {
    background: var(--bg-tertiary);
    color: var(--text-secondary);
    border-color: var(--border-secondary);
  }
  .inst-btn.neutral:hover:not(:disabled) {
    background: var(--bg-input, rgba(255, 255, 255, 0.08));
  }

  /* ── Refresh button ─────────────────────────────────────── */
  .refresh-btn {
    padding: 4px 6px;
  }

  .refresh-icon {
    display: block;
  }

  /* ── Shortcut hints ─────────────────────────────────────── */
  .shortcut-hint {
    font-size: 8px;
    color: var(--text-disabled);
    line-height: 1;
    margin-top: 1px;
  }

  .shortcut-hint.mono {
    font-family: 'SF Mono', 'Cascadia Code', 'Fira Code', monospace;
    font-size: 8px;
  }

  /* ── Vertical separator ─────────────────────────────────── */
  .v-sep {
    width: 1px;
    align-self: stretch;
    background: var(--border-primary);
    margin: 0 10px;
    flex-shrink: 0;
  }

  /* ── Threshold control block ────────────────────────────── */
  .threshold-block {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 160px;
    flex-shrink: 0;
  }

  .threshold-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .ctrl-label {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.8px;
    text-transform: uppercase;
    color: var(--text-disabled);
    line-height: 1;
  }

  .threshold-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  /* ── Slider with tick marks ─────────────────────────────── */
  .slider-box {
    position: relative;
    flex: 1;
    height: 14px;
    display: flex;
    align-items: center;
  }

  .threshold-slider {
    width: 100%;
    height: 3px;
    -webkit-appearance: none;
    appearance: none;
    background: var(--border-secondary);
    border-radius: 2px;
    outline: none;
    cursor: pointer;
    margin: 0;
  }

  .threshold-slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #a78bfa;
    border: 1px solid rgba(167, 139, 250, 0.6);
    cursor: pointer;
    box-shadow: 0 0 3px rgba(167, 139, 250, 0.3);
  }

  .threshold-slider::-moz-range-thumb {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #a78bfa;
    border: 1px solid rgba(167, 139, 250, 0.6);
    cursor: pointer;
  }

  .tick-track {
    position: absolute;
    left: 5px;
    right: 5px;
    top: 10px;
    height: 4px;
    pointer-events: none;
  }

  .tick {
    position: absolute;
    width: 1px;
    height: 4px;
    background: var(--text-disabled);
    opacity: 0.4;
  }

  /* ── Numeric input ──────────────────────────────────────── */
  .threshold-numeric {
    width: 36px;
    padding: 2px 3px;
    border: 1px solid var(--border-secondary);
    border-radius: 2px;
    background: var(--bg-input, var(--bg-primary));
    color: var(--text-primary);
    font-size: 11px;
    font-family: 'SF Mono', 'Cascadia Code', 'Fira Code', monospace;
    font-weight: 600;
    text-align: center;
    outline: none;
  }

  .threshold-numeric:focus {
    border-color: #a78bfa;
    box-shadow: 0 0 0 1px rgba(167, 139, 250, 0.3);
  }

  /* ── Threshold stats line ───────────────────────────────── */
  .threshold-stats {
    font-size: 9px;
    font-family: 'SF Mono', 'Cascadia Code', 'Fira Code', monospace;
    color: var(--text-muted);
    line-height: 1;
  }

  .stat-above {
    color: #4ade80;
    font-weight: 600;
  }

  .stat-total {
    color: var(--text-secondary);
  }

  .stat-label {
    color: var(--text-disabled);
    font-family: inherit;
    margin-left: 2px;
  }

  /* ── Session info strip ─────────────────────────────────── */
  .session-strip {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin-left: auto;
    flex-shrink: 0;
  }

  .session-cells {
    display: flex;
    gap: 10px;
  }

  .session-cell {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
  }

  .cell-val {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary);
    line-height: 1.2;
  }

  .cell-label {
    font-size: 8px;
    color: var(--text-disabled);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    line-height: 1;
  }

  .mono {
    font-family: 'SF Mono', 'Cascadia Code', 'Fira Code', monospace;
  }
</style>
