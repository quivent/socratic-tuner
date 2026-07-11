<script>
  /**
   * SocraticInstrument — runs the mode × probe sweep against the instrumented
   * (candle) backend and visualizes each Socratic mode's signal signature next
   * to its a-priori hypothesis. See lib/socratic-instrument.js for the science.
   */
  import { onMount } from 'svelte';
  import { CHAT_MODES, getMode } from '../lib/socratic-chat.js';
  import {
    runSweep, HYPOTHESES, PROBES, ALL_CHANNELS, UNCERTAINTY_CHANNELS,
  } from '../lib/socratic-instrument.js';
  import { candleGenerateWithSignals, candleListModels } from '../lib/api.js';
  import { signalServerHealth, signalServerGenerate, DEFAULT_SIGNAL_SERVER } from '../lib/signal-server.js';
  import { ZONE_COLORS, ZONE_NAMES } from '../lib/neurotransmitters.js';

  let backend = 'checking'; // 'checking' | 'ready' | 'unavailable'
  let backendMsg = '';
  let running = false;
  let progress = { done: 0, total: 0, modeId: '', probeId: '' };
  let result = null; // { signatures, baseline, scores, runs }
  let maxTokens = 160;
  let showMethod = false;

  // Signal source: the mlx signal server (HTTP) is preferred; the in-app candle
  // path is the fallback. Both emit the same {text, token_internals} shape.
  let serverUrl = DEFAULT_SIGNAL_SERVER;
  let serverAvailable = false;
  let candleAvailable = false;
  let source = 'mlx'; // 'mlx' | 'candle'

  const CHANNEL_LABEL = {
    entropy: 'Entropy', perplexity: 'Perplexity', confidence: 'Confidence',
    glu: 'Glutamate', gaba: 'GABA', ne: 'Norepinephrine', ach: 'Acetylcholine',
    serotonin: 'Serotonin', da: 'Dopamine',
  };

  function channelColor(c) {
    if (UNCERTAINTY_CHANNELS.includes(c)) {
      return c === 'confidence' ? '#4CAF50' : c === 'entropy' ? '#FF9800' : '#FFC107';
    }
    return ZONE_COLORS[c] || '#888';
  }

  async function detectSources() {
    backend = 'checking';
    [serverAvailable, candleAvailable] = await Promise.all([
      signalServerHealth(serverUrl).then(() => true).catch(() => false),
      candleListModels().then(() => true).catch(() => false),
    ]);
    if (serverAvailable) source = 'mlx';
    else if (candleAvailable) source = 'candle';
    backend = serverAvailable || candleAvailable ? 'ready' : 'unavailable';
    backendMsg = backend === 'unavailable' ? 'No signal producer reachable.' : '';
  }
  onMount(detectSources);

  async function runInstrument() {
    if (running || backend !== 'ready') return;
    running = true;
    result = null;
    progress = { done: 0, total: CHAT_MODES.length * PROBES.length, modeId: '', probeId: '' };
    const generate = (messages) =>
      source === 'mlx'
        ? signalServerGenerate(serverUrl, messages, { maxTokens, temperature: 0.7, signalLevel: 'zones' })
        : candleGenerateWithSignals(messages, maxTokens, 0.7, 0.9);
    try {
      result = await runSweep({ generate, onProgress: (p) => (progress = p) });
    } catch (e) {
      backendMsg = String(e);
      backend = 'unavailable';
    }
    running = false;
  }

  // Channels that actually appeared in the sweep (in canonical order).
  $: presentChannels = result
    ? ALL_CHANNELS.filter((c) => Object.values(result.signatures).some((s) => s[c]))
    : [];

  // Per-channel min/max of the mean across modes, for bar normalization.
  $: channelRange = (() => {
    const r = {};
    if (!result) return r;
    for (const c of presentChannels) {
      const vals = Object.values(result.signatures).map((s) => s[c]?.mean).filter((v) => typeof v === 'number');
      r[c] = { min: Math.min(...vals), max: Math.max(...vals) };
    }
    return r;
  })();

  function barPct(c, v) {
    const r = channelRange[c];
    if (!r || r.max === r.min) return 50;
    return ((v - r.min) / (r.max - r.min)) * 100;
  }
  function slopeGlyph(slope) {
    if (slope > 0.05) return '▲';
    if (slope < -0.05) return '▼';
    return '▬';
  }
  function fmt(v, p = 2) { return typeof v === 'number' ? v.toFixed(p) : '–'; }

  // Order modes with companion (baseline) first.
  $: orderedModes = CHAT_MODES.slice().sort((a, b) => (a.id === 'companion' ? -1 : b.id === 'companion' ? 1 : 0));
</script>

<div class="si">
  <header class="si-header">
    <div class="si-title">
      <span class="si-icon">⚗</span>
      <div>
        <h2>Socratic Instrument</h2>
        <span class="si-sub">Mode → neurotransmitter / uncertainty signature</span>
      </div>
    </div>
    <div class="si-controls">
      <div class="si-source">
        {#if serverAvailable}
          <button class="si-src" class:si-src-on={source === 'mlx'} on:click={() => (source = 'mlx')} title={serverUrl}>mlx signal server</button>
        {/if}
        {#if candleAvailable}
          <button class="si-src" class:si-src-on={source === 'candle'} on:click={() => (source = 'candle')}>candle (in-app)</button>
        {/if}
        <span class="si-backend" class:si-ok={backend === 'ready'} class:si-bad={backend === 'unavailable'}>
          {backend === 'ready' ? '● ready' : backend === 'checking' ? '○ checking…' : '○ no source'}
        </span>
        <button class="si-recheck" on:click={detectSources} disabled={running} title="Re-check signal sources">↻</button>
      </div>
      <label class="si-tok">tokens
        <input type="number" bind:value={maxTokens} min="48" max="512" step="16" disabled={running} />
      </label>
      <button class="si-run" on:click={runInstrument} disabled={running || backend !== 'ready'}>
        {running ? `Running ${progress.done}/${progress.total}…` : 'Run sweep'}
      </button>
    </div>
  </header>

  {#if running}
    <div class="si-progress"><div class="si-progress-bar" style="width: {progress.total ? (progress.done / progress.total) * 100 : 0}%"></div></div>
    <div class="si-progress-label">{getMode(progress.modeId).label} · probe “{progress.probeId}”</div>
  {/if}

  {#if backend === 'unavailable'}
    <div class="si-note si-warn">
      No signal producer is reachable. Start the mlx signal server —
      <code>python mlx_signal_server.py --model &lt;model&gt; --port 8001</code> — or run the in-app candle backend.
      The plain mlx_lm chat server on :8000 does <strong>not</strong> emit per-token internals.
      <div class="si-url">
        <input type="text" bind:value={serverUrl} placeholder="http://localhost:8001" />
        <button on:click={detectSources}>Re-check</button>
      </div>
      {#if backendMsg}<div class="si-err">{backendMsg}</div>{/if}
    </div>
  {/if}

  <button class="si-method-toggle" on:click={() => (showMethod = !showMethod)}>
    {showMethod ? '▼' : '▶'} Method & hypotheses
  </button>
  {#if showMethod}
    <div class="si-method">
      <p>
        Each of {PROBES.length} neutral probes is run under every dialogue mode, so the <em>mode</em> is
        the only variable. Per-token uncertainty (entropy · perplexity · confidence) and neurotransmitter-zone
        activations are aggregated into a signature (level + within-turn slope), then compared to the neutral
        <strong>Companion</strong> baseline. Predictions are grounded in Yu &amp; Dayan (2005) — ACh = expected
        uncertainty, NE = unexpected uncertainty — and in the app’s own analogs (GABA = 1/(1+entropy), DA = firing Δ).
      </p>
      <ul>
        {#each Object.entries(HYPOTHESES) as [modeId, h]}
          <li><strong>{getMode(modeId).label}:</strong> {h.rationale}</li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if !result && backend === 'ready' && !running}
    <div class="si-empty">
      <p>Run the sweep to measure how each Socratic stance shapes Gemma’s signals.</p>
      <div class="si-probes">
        {#each PROBES as p}<span class="si-probe">“{p.text}”</span>{/each}
      </div>
    </div>
  {/if}

  {#if result}
    <div class="si-grid">
      {#each orderedModes as m}
        {@const sig = result.signatures[m.id] || {}}
        {@const score = result.scores[m.id]}
        <div class="si-card" class:si-card-baseline={m.id === 'companion'}>
          <div class="si-card-head">
            <span class="si-card-glyph">{m.glyph}</span>
            <span class="si-card-label">{m.label}</span>
            {#if m.id === 'companion'}
              <span class="si-badge si-badge-base">baseline</span>
            {:else if score && score.score !== null}
              <span class="si-badge" class:si-badge-hi={score.score >= 0.75} class:si-badge-mid={score.score >= 0.5 && score.score < 0.75} class:si-badge-lo={score.score < 0.5}>
                {score.checks.filter((c) => c.hit && c.available).length}/{score.checks.filter((c) => c.available).length} predicted
              </span>
            {/if}
          </div>

          <div class="si-channels">
            {#each presentChannels as c}
              {#if sig[c]}
                <div class="si-chan">
                  <span class="si-chan-name" style="color: {channelColor(c)}">{CHANNEL_LABEL[c] || c}</span>
                  <div class="si-bar-track">
                    <div class="si-bar" style="width: {barPct(c, sig[c].mean)}%; background: {channelColor(c)}"></div>
                  </div>
                  <span class="si-chan-val">{fmt(sig[c].mean)}</span>
                  <span class="si-chan-slope" title="within-turn trajectory">{slopeGlyph(sig[c].slope)}</span>
                </div>
              {/if}
            {/each}
          </div>

          {#if score && score.checks.length}
            <div class="si-checks">
              {#each score.checks as chk}
                <span class="si-check" class:si-hit={chk.available && chk.hit} class:si-missc={chk.available && !chk.hit} class:si-na={!chk.available}
                  title={`predicted ${chk.channel} ${chk.stat} ${chk.dir}; observed ${chk.observed}`}>
                  {chk.available ? (chk.hit ? '✓' : '✗') : '·'} {chk.channel}{chk.stat === 'slope' ? ' slope' : ''} {chk.dir}
                </span>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
    </div>

    <div class="si-legend">
      Bars show each channel’s mean, normalized across modes. ▲/▼ mark the within-turn slope (second half − first half).
      ✓/✗ mark whether the a-priori prediction held, relative to the Companion baseline.
    </div>
  {/if}
</div>

<style>
  .si { height: 100%; overflow-y: auto; padding: 16px 20px; background: var(--bg-primary, #08080c); color: var(--text-secondary, #ccc); font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; }
  .si-header { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; margin-bottom: 12px; }
  .si-title { display: flex; align-items: center; gap: 12px; }
  .si-icon { font-size: 24px; color: var(--accent-primary, #4a9); }
  .si-title h2 { margin: 0; font-size: 16px; color: var(--text-primary, #fff); }
  .si-sub { font-size: 11px; color: var(--text-disabled, #666); }
  .si-controls { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .si-source { display: flex; align-items: center; gap: 6px; }
  .si-src { font-size: 10.5px; padding: 4px 9px; border-radius: 999px; cursor: pointer; background: var(--bg-tertiary, #1a1a24); border: 1px solid var(--border-secondary, #333); color: var(--text-muted, #888); }
  .si-src:hover { color: var(--text-secondary, #ccc); }
  .si-src-on { border-color: var(--accent-primary, #4a9); color: var(--accent-primary, #4a9); background: rgba(var(--accent-primary-rgb, 68,170,153), 0.12); }
  .si-recheck { background: none; border: 1px solid var(--border-secondary, #333); border-radius: 5px; color: var(--text-muted, #888); cursor: pointer; font-size: 11px; padding: 3px 7px; }
  .si-recheck:disabled { opacity: 0.4; cursor: default; }
  .si-url { display: flex; gap: 8px; margin-top: 8px; }
  .si-url input { flex: 1; padding: 6px 8px; background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333); border-radius: 5px; color: var(--text-secondary, #ccc); font-size: 11px; font-family: monospace; }
  .si-url button { padding: 6px 12px; border: none; border-radius: 5px; background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); font-size: 11px; font-weight: 600; cursor: pointer; }
  .si-backend { font-size: 11px; color: var(--text-disabled, #666); }
  .si-backend.si-ok { color: var(--accent-primary, #4a9); }
  .si-backend.si-bad { color: var(--accent-error, #f44); }
  .si-tok { font-size: 10px; color: var(--text-disabled, #666); display: flex; align-items: center; gap: 5px; }
  .si-tok input { width: 62px; padding: 4px 6px; background: var(--bg-primary, #08080c); border: 1px solid var(--border-secondary, #333); border-radius: 4px; color: var(--text-secondary, #ccc); font-size: 11px; }
  .si-run { padding: 7px 16px; border: none; border-radius: 6px; background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); font-size: 12px; font-weight: 600; cursor: pointer; }
  .si-run:disabled { background: var(--bg-tertiary, #1a1a24); color: var(--text-disabled, #666); cursor: default; }

  .si-progress { height: 4px; background: var(--bg-tertiary, #1a1a24); border-radius: 2px; overflow: hidden; margin-bottom: 4px; }
  .si-progress-bar { height: 100%; background: var(--accent-primary, #4a9); transition: width 0.2s; }
  .si-progress-label { font-size: 10px; color: var(--text-disabled, #666); margin-bottom: 10px; }

  .si-note { border-radius: 8px; padding: 12px 14px; font-size: 12px; line-height: 1.5; margin-bottom: 12px; }
  .si-warn { background: rgba(var(--accent-warning-rgb, 255,170,0), 0.08); border: 1px solid rgba(var(--accent-warning-rgb, 255,170,0), 0.25); color: var(--text-muted, #999); }
  .si-err { font-family: monospace; font-size: 10px; color: var(--accent-error, #f44); margin-top: 6px; word-break: break-all; }

  .si-method-toggle { background: none; border: none; color: var(--text-muted, #888); font-size: 12px; cursor: pointer; padding: 4px 0; margin-bottom: 6px; }
  .si-method { background: var(--bg-secondary, #0d0d12); border: 1px solid var(--border-primary, #1a1a24); border-radius: 8px; padding: 12px 14px; margin-bottom: 14px; font-size: 12px; line-height: 1.6; color: var(--text-muted, #999); }
  .si-method ul { margin: 8px 0 0; padding-left: 18px; }
  .si-method li { margin: 5px 0; }
  .si-method strong { color: var(--text-secondary, #ccc); }

  .si-empty { color: var(--text-disabled, #666); font-size: 13px; margin: 20px 0; }
  .si-probes { display: flex; flex-direction: column; gap: 6px; margin-top: 10px; }
  .si-probe { font-size: 12px; color: var(--text-muted, #888); font-style: italic; }

  .si-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 12px; margin-top: 8px; }
  .si-card { background: var(--bg-secondary, #0d0d12); border: 1px solid var(--border-primary, #1a1a24); border-radius: 10px; padding: 14px; }
  .si-card-baseline { border-color: var(--border-secondary, #333); background: var(--bg-tertiary, #14141c); }
  .si-card-head { display: flex; align-items: center; gap: 8px; margin-bottom: 10px; }
  .si-card-glyph { font-size: 16px; color: var(--accent-primary, #4a9); }
  .si-card-label { font-size: 13px; font-weight: 600; color: var(--text-primary, #fff); flex: 1; }
  .si-badge { font-size: 10px; padding: 2px 8px; border-radius: 999px; font-weight: 600; }
  .si-badge-base { background: var(--bg-primary, #08080c); color: var(--text-disabled, #666); }
  .si-badge-hi { background: rgba(76,175,80,0.18); color: #4CAF50; }
  .si-badge-mid { background: rgba(255,170,0,0.18); color: #fa0; }
  .si-badge-lo { background: rgba(244,68,68,0.18); color: #f44; }

  .si-channels { display: flex; flex-direction: column; gap: 5px; }
  .si-chan { display: grid; grid-template-columns: 96px 1fr 42px 16px; align-items: center; gap: 8px; }
  .si-chan-name { font-size: 10.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .si-bar-track { height: 7px; background: var(--bg-primary, #08080c); border-radius: 4px; overflow: hidden; }
  .si-bar { height: 100%; border-radius: 4px; min-width: 2px; }
  .si-chan-val { font-size: 10px; font-family: monospace; color: var(--text-muted, #888); text-align: right; }
  .si-chan-slope { font-size: 10px; color: var(--text-muted, #888); text-align: center; }

  .si-checks { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 10px; padding-top: 10px; border-top: 1px solid var(--border-primary, #1a1a24); }
  .si-check { font-size: 9.5px; padding: 2px 6px; border-radius: 4px; background: var(--bg-primary, #08080c); color: var(--text-disabled, #666); }
  .si-hit { color: #4CAF50; background: rgba(76,175,80,0.10); }
  .si-missc { color: #f44; background: rgba(244,68,68,0.10); }
  .si-na { opacity: 0.5; }

  .si-legend { font-size: 10.5px; color: var(--text-disabled, #666); margin-top: 14px; line-height: 1.5; }
</style>
