<script>
  import { createEventDispatcher } from 'svelte';

  export let connected = false;
  export let connecting = false;
  export let modelName = null;
  export let sessionId = '';
  export let serverUrl = '';
  export let turns = [];
  export let threshold = 0.10;
  export let status = null;
  export let saving = false;
  export let resetting = false;

  const dispatch = createEventDispatcher();

  let editingUrl = false;
  let urlInput = '';

  // ── Derived state ──────────────────────────────────────────

  $: avgDa = status?.avg_da ?? (turns.length > 0
    ? turns.reduce((sum, t) => sum + t.da, 0) / turns.length
    : 0);
  $: turnCount = status?.turn_count ?? turns.length;
  $: highCount = status?.high_count ?? turns.filter(t => t.da >= threshold).length;
  $: highPct = turnCount > 0 ? (highCount / turnCount * 100) : 0;
  $: trend = status?.trend ?? null;
  $: trendDelta = status?.trend_delta ?? null;

  // ── Model name cleanup ─────────────────────────────────────

  function shortModel(name) {
    if (!name) return 'NO MODEL';
    const base = name.split('/').pop() || name;
    return base
      .replace(/-Instruct/i, '')
      .replace(/-(\d+)bit/i, '')
      .replace(/[-_]?(bf16|fp16|4bit|8bit|awq|gptq|gguf|mlx)/gi, '')
      .replace(/-/g, ' ')
      .replace(/\s+/g, ' ')
      .trim();
  }

  // ── DA threshold color logic ───────────────────────────────

  function daColor(_da) { return '#f87171'; }

  // ── Trend arrow ────────────────────────────────────────────

  function trendArrow(t) {
    if (t === 'up') return '\u25B2';
    if (t === 'down') return '\u25BC';
    return '\u25C6';
  }

  function trendColor(t) {
    if (t === 'up') return 'var(--clr-da-high)';
    if (t === 'down') return 'var(--clr-da-low)';
    return 'var(--text-disabled)';
  }

  // ── Connection state label ─────────────────────────────────

  $: connLabel = connected ? 'ONLINE' : connecting ? 'LINKING' : 'OFFLINE';

  // ── URL editing ────────────────────────────────────────────

  function startEditUrl() {
    urlInput = serverUrl;
    editingUrl = true;
  }

  function saveUrl() {
    const newUrl = urlInput.trim();
    if (!newUrl) return;
    editingUrl = false;
    dispatch('urlChange', newUrl);
  }

  function cancelEditUrl() {
    editingUrl = false;
  }

  function handleUrlKeydown(e) {
    if (e.key === 'Enter') saveUrl();
    if (e.key === 'Escape') cancelEditUrl();
  }
</script>

<div class="bar">
  <!-- ── Connection indicator ──────────────────────────────── -->
  <div class="section conn-section">
    <span class="led" class:led-on={connected} class:led-warn={connecting} class:led-off={!connected && !connecting}></span>
    <span class="lbl">{connLabel}</span>
  </div>

  <span class="divider"></span>

  <!-- ── Model info ────────────────────────────────────────── -->
  <div class="section model-section">
    <span class="lbl">MODEL</span>
    <span class="val mono truncate" title={modelName || ''}>{shortModel(modelName)}</span>
  </div>

  <span class="divider"></span>

  <!-- ── Server URL ────────────────────────────────────────── -->
  <div class="section url-section">
    {#if editingUrl}
      <!-- svelte-ignore a11y-autofocus -->
      <input
        class="url-input"
        type="text"
        bind:value={urlInput}
        on:keydown={handleUrlKeydown}
        placeholder="http://127.0.0.1:8081"
        autofocus
      />
      <button class="ctrl-btn" on:click={saveUrl} title="Confirm URL">&crarr;</button>
      <button class="ctrl-btn" on:click={cancelEditUrl} title="Cancel">&times;</button>
    {:else}
      <button class="url-display" on:click={startEditUrl} title="Click to edit server URL">
        {serverUrl || 'no url'}
      </button>
    {/if}
  </div>

  <span class="divider"></span>

  <!-- ── Session register ──────────────────────────────────── -->
  <div class="section session-section">
    <span class="lbl">SESSION</span>
    <span class="val mono">{sessionId ? sessionId.slice(0, 12) : '\u2014'}</span>
    <span class="sep-dot"></span>
    <span class="lbl">TURNS</span>
    <span class="val mono">{turnCount}</span>
    <span class="sep-dot"></span>
    <span class="lbl">HIGH</span>
    <span class="val mono" style="color: {highCount > 0 ? 'var(--clr-da-high)' : 'var(--text-disabled)'}">{highCount}/{turnCount}</span>
    <span class="val pct" style="color: {highCount > 0 ? 'var(--clr-da-high)' : 'var(--text-disabled)'}">{highPct.toFixed(0)}%</span>
  </div>

  <span class="divider"></span>

  <!-- ── DA telemetry strip ────────────────────────────────── -->
  <div class="section da-section">
    <span class="lbl">DA</span>
    <span class="val mono da-val" style="color: {daColor(avgDa)}">{avgDa.toFixed(4)}</span>
    {#if trend}
      <span class="trend" style="color: {trendColor(trend)}" title="Trend: {trend} ({trendDelta != null ? trendDelta.toFixed(4) : '?'})">
        {trendArrow(trend)}
        {#if trendDelta != null}
          <span class="trend-delta">{Math.abs(trendDelta).toFixed(4)}</span>
        {/if}
      </span>
    {/if}
    <span class="sep-dot"></span>
    <span class="lbl">THR</span>
    <span class="val mono">{threshold.toFixed(2)}</span>
  </div>

  <!-- Spacer pushes controls right -->
  <div class="spacer"></div>

  <!-- ── Control pushbuttons ───────────────────────────────── -->
  <div class="section ctrl-section">
    {#if !connected && !connecting}
      <button class="ctrl-btn connect-btn" on:click={() => dispatch('connect')} title="Connect to server">
        &#9654;
      </button>
    {/if}
    <button class="ctrl-btn" on:click={() => dispatch('refresh')} title="Refresh (Cmd+Shift+R)">
      &#x21bb;
    </button>
    <button class="ctrl-btn" on:click={() => dispatch('save')} disabled={saving || turns.length === 0} title="Save session">
      {#if saving}&#x2026;{:else}&#x1F4BE;{/if}
    </button>
    <button class="ctrl-btn reset-btn" on:click={() => dispatch('reset')} disabled={resetting} title="Reset session">
      {#if resetting}&#x2026;{:else}&#x21BA;{/if}
    </button>
  </div>
</div>

<style>
  /* ── Custom properties (scoped) ──────────────────────────── */
  .bar {
    --clr-da-high: #4ade80;
    --clr-da-mid: #facc15;
    --clr-da-low: #f87171;
    --bar-h: 28px;
    --font-mono: 'SF Mono', 'Menlo', 'Consolas', monospace;
    --lbl-size: 8px;
    --val-size: 10px;
  }

  /* ── Bar container ───────────────────────────────────────── */
  .bar {
    display: flex;
    align-items: center;
    height: var(--bar-h);
    max-height: var(--bar-h);
    padding: 0 10px;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-primary);
    flex-shrink: 0;
    gap: 0;
    overflow: hidden;
    user-select: none;
  }

  /* ── Sections ────────────────────────────────────────────── */
  .section {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 5px;
    height: 100%;
    flex-shrink: 0;
    white-space: nowrap;
  }

  /* ── Vertical dividers ───────────────────────────────────── */
  .divider {
    width: 1px;
    height: 16px;
    background: var(--border-secondary);
    flex-shrink: 0;
  }

  /* Dot separator within sections */
  .sep-dot {
    width: 2px;
    height: 2px;
    border-radius: 50%;
    background: var(--text-disabled);
    flex-shrink: 0;
    margin: 0 2px;
  }

  /* ── Labels (8px uppercase) ──────────────────────────────── */
  .lbl {
    font-size: var(--lbl-size);
    font-weight: 600;
    letter-spacing: 0.5px;
    text-transform: uppercase;
    color: var(--text-disabled);
    line-height: 1;
  }

  /* ── Values (10-11px monospace, tabular nums) ─────────────── */
  .val {
    font-size: var(--val-size);
    color: var(--text-primary);
    line-height: 1;
  }

  .mono {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
  }

  .truncate {
    max-width: 140px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .pct {
    font-size: 9px;
    color: var(--text-muted);
    margin-left: 1px;
  }

  /* ── LED indicator ───────────────────────────────────────── */
  .led {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .led-on {
    background: var(--clr-da-high);
    box-shadow: 0 0 4px var(--clr-da-high), 0 0 8px rgba(74, 222, 128, 0.3);
  }

  .led-warn {
    background: var(--clr-da-mid);
    box-shadow: 0 0 4px var(--clr-da-mid);
    animation: blink 1.2s ease-in-out infinite;
  }

  .led-off {
    background: #555;
    box-shadow: inset 0 1px 2px rgba(0,0,0,0.4);
  }

  @keyframes blink {
    0%, 100% { opacity: 0.3; }
    50% { opacity: 1; }
  }

  /* ── Connection section ──────────────────────────────────── */
  .conn-section .lbl {
    font-size: 9px;
    letter-spacing: 0.8px;
  }

  /* ── DA telemetry ────────────────────────────────────────── */
  .da-val {
    font-size: 11px;
    font-weight: 700;
  }

  .trend {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    font-size: 8px;
    line-height: 1;
  }

  .trend-delta {
    font-family: var(--font-mono);
    font-variant-numeric: tabular-nums;
    font-size: 9px;
  }

  /* ── Spacer ──────────────────────────────────────────────── */
  .spacer {
    flex: 1;
    min-width: 4px;
  }

  /* ── URL display ─────────────────────────────────────────── */
  .url-section {
    min-width: 0;
    flex-shrink: 1;
  }

  .url-display {
    background: none;
    border: none;
    color: var(--text-disabled);
    font-family: var(--font-mono);
    font-size: 9px;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    padding: 2px 4px;
    border-radius: 2px;
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    line-height: 1;
  }

  .url-display:hover {
    background: var(--bg-tertiary, rgba(255,255,255,0.04));
    color: var(--text-muted);
  }

  .url-input {
    background: var(--bg-primary);
    border: 1px solid var(--accent-primary);
    border-radius: 2px;
    padding: 1px 6px;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 9px;
    width: 180px;
    height: 20px;
    outline: none;
  }

  /* ── Control pushbuttons ─────────────────────────────────── */
  .ctrl-section {
    gap: 3px;
  }

  .ctrl-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    padding: 0;
    background: var(--bg-tertiary, rgba(255,255,255,0.04));
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--text-muted);
    font-size: 11px;
    cursor: pointer;
    transition: background 0.12s, color 0.12s, border-color 0.12s;
    line-height: 1;
    flex-shrink: 0;
  }

  .ctrl-btn:hover:not(:disabled) {
    background: var(--bg-elevated, rgba(255,255,255,0.08));
    color: var(--text-primary);
    border-color: var(--text-disabled);
  }

  .ctrl-btn:active:not(:disabled) {
    background: rgba(255,255,255,0.12);
  }

  .ctrl-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }

  .reset-btn {
    color: var(--clr-da-low);
    border-color: rgba(248, 113, 113, 0.25);
  }

  .reset-btn:hover:not(:disabled) {
    background: rgba(248, 113, 113, 0.1);
    color: var(--clr-da-low);
    border-color: rgba(248, 113, 113, 0.5);
  }

  .connect-btn {
    color: var(--accent-primary);
    border-color: var(--accent-primary);
  }

  .connect-btn:hover {
    background: rgba(99, 102, 241, 0.15);
  }

  /* ── Model section ───────────────────────────────────────── */
  .model-section .val {
    font-weight: 600;
    font-size: 10px;
  }
</style>
