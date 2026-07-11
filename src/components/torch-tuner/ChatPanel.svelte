<script>
  import { createEventDispatcher, onDestroy } from 'svelte';
  import { ttAsk } from '../../lib/torchTunerApi.js';
  import { listen } from '../../lib/invoke.js';
  import { ZONE_COLORS, ZONE_RANGES, zoneForLayer } from '../../lib/zoneConstants.js';
  import { torchTunerPhase } from '../../lib/stores.js';

  export let turns = [];
  export let connected = false;
  export let asking = false;
  export let kFactor = 1.5;
  export let sigConfig = null; // SignalConfig from backend — controls which signals show

  const dispatch = createEventDispatcher();
  let question = '';
  let pendingQuestion = '';

  let verbosity = 'normal'; // 'compact' | 'normal' | 'verbose'

  // Wall-clock elapsed seconds (updates every 1s while asking)
  let elapsedSec = 0;
  let timerInterval = null;
  function startTimer() {
    elapsedSec = 0;
    timerInterval = setInterval(() => { elapsedSec += 1; }, 1000);
  }
  function stopTimer() {
    if (timerInterval) { clearInterval(timerInterval); timerInterval = null; }
  }
  onDestroy(() => stopTimer());

  // Pipeline stages — honest representation of what actually happens
  const STAGES = [
    { key: 'send',     label: 'Send to server' },
    { key: 'server',   label: 'Prefill + decode + extract signals' },
    { key: 'parse',    label: 'Parse response + compute aggregates' },
  ];
  let stageStatus = {}; // key → 'pending' | 'active' | 'done'

  // Signal extraction manifest — all 9 types we extract from the forward pass.
  // `configKey` maps to the SignalConfig boolean that enables each signal.
  const SIGNAL_MANIFEST = [
    { key: 'layer_stats',       label: 'KV cache stats',            short: 'KV',   color: '#4ade80', field: 'layer_stats',            configKey: 'kv_cache' },
    { key: 'attn_stats',        label: 'Attention entropy + Q-K',   short: 'Attn',  color: '#fb923c', field: 'attn_entropy',           configKey: 'attention' },
    { key: 'residual_stats',    label: 'Residual stream drift',     short: 'Res',   color: '#a78bfa', field: 'residual_drift',          configKey: 'residual' },
    { key: 'gate_stats',        label: 'MLP gate sparsity',         short: 'Gate',  color: '#2dd4bf', field: 'gate_sparsity',           configKey: 'gate' },
    { key: 'rmsnorm_stats',     label: 'RMSNorm scales',            short: 'RMS',   color: '#94a3b8', field: null,                      configKey: 'rmsnorm' },
    { key: 'q_proj_stats',      label: 'Q projection + Q-K cosine', short: 'QProj', color: '#f472b6', field: null,                      configKey: 'q_proj' },
    { key: 'logit_lens_stats',  label: 'Logit lens (decision depth)',short: 'LogL',  color: '#fbbf24', field: 'decision_depth',          configKey: 'logit_lens' },
    { key: 'entropy_lens_stats',label: 'Entropy lens (surprise)',    short: 'EntL',  color: '#e879f9', field: 'entropy_profile_slope',   configKey: 'entropy_lens' },
    { key: 'spectral_stats',    label: 'Spectral FFT analysis',     short: 'Spec',  color: '#38bdf8', field: 'spectral_complexity',     configKey: 'spectral' },
  ];

  // Filter manifest to only show signals enabled in the current config
  $: activeManifest = sigConfig
    ? SIGNAL_MANIFEST.filter(m => sigConfig[m.configKey])
    : SIGNAL_MANIFEST;

  // Track which signals populated after response
  let signalResults = null; // null during inference, object after

  // Track real-time phase events from the server (SSE via Tauri events)
  let phaseHits = new Set(); // phases reported by server so far

  // Streaming token state — response text builds live during generation
  let streamText = '';
  let streamTokens = 0;
  let streamTps = 0;

  // Real-time log lines from the Rust backend
  let logLines = [];

  // Network request lifecycle — structured events from tt-net
  let netStatus = null; // { phase, url, method, elapsed, status, error, content_type, first_byte }

  function checkSignalResults(turn) {
    if (!turn) return null;
    const results = {};
    const ls = turn.layer_stats || [];
    const sig = turn.signals || {};
    for (const m of activeManifest) {
      if (m.key === 'layer_stats') {
        results[m.key] = { populated: ls.length > 0, count: ls.length };
      } else if (m.key === 'attn_stats') {
        const has = ls.some(l => l?.attn_entropy != null);
        results[m.key] = { populated: has, value: sig.attn_entropy };
      } else if (m.key === 'residual_stats') {
        const has = ls.some(l => l?.residual_norm != null);
        results[m.key] = { populated: has, value: sig.residual_drift };
      } else if (m.key === 'gate_stats') {
        const has = ls.some(l => l?.gate_sparsity != null);
        results[m.key] = { populated: has, value: sig.gate_sparsity };
      } else if (m.key === 'rmsnorm_stats') {
        const has = ls.some(l => l?.rms_scale != null);
        results[m.key] = { populated: has };
      } else if (m.key === 'q_proj_stats') {
        const has = ls.some(l => l?.q_proj_norm != null);
        results[m.key] = { populated: has };
      } else if (m.key === 'logit_lens_stats') {
        const has = ls.some(l => l?.logit_confidence != null);
        results[m.key] = { populated: has, value: sig.decision_depth };
      } else if (m.key === 'entropy_lens_stats') {
        const has = ls.some(l => l?.entropy_lens != null);
        results[m.key] = { populated: has, value: sig.entropy_profile_slope };
      } else if (m.key === 'spectral_stats') {
        const has = ls.some(l => l?.spectral_centroid != null);
        results[m.key] = { populated: has, value: sig.spectral_complexity };
      }
    }
    return results;
  }

  function resetStages() {
    stageStatus = {};
    for (const s of STAGES) stageStatus[s.key] = 'pending';
    signalResults = null;
    phaseHits = new Set();
    streamText = '';
    streamTokens = 0;
    streamTps = 0;
    logLines = [];
    netStatus = null;
  }

  function setStage(key, status) {
    stageStatus[key] = status;
    stageStatus = stageStatus; // trigger reactivity
    // Broadcast active phase to shared store (Signal Atlas consumes this)
    if (status === 'active') torchTunerPhase.set(key);
  }

  const QUICK_PROMPTS = [
    { label: 'Explain entropy', text: 'Explain the concept of entropy in information theory.' },
    { label: 'Teach backprop', text: 'Teach me backpropagation from first principles.' },
    { label: 'Socratic method', text: 'What is the Socratic method and why is it effective for learning?' },
    { label: 'Attention mechanism', text: 'How does the attention mechanism in transformers work?' },
    { label: 'Bayes theorem', text: 'Walk me through Bayes\' theorem with an intuitive example.' },
    { label: 'Eigenvalues', text: 'What are eigenvalues and eigenvectors, and why do they matter?' },
  ];

  function usePrompt(text) {
    question = text;
    handleSubmit();
  }


  // DA zone color — always red
  const DA_COLOR = ZONE_COLORS.DA; // #f87171

  function fmtSig(v) {
    if (v == null) return '—';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.01) return v.toFixed(5);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(6);
    return v.toExponential(2);
  }

  function getLayerMeans(turn) {
    return Array.from({length: 80}, (_, i) => {
      const s = turn.layer_stats[i];
      if (!s) return 0;
      // Use mean_abs_k if available (more meaningful), fall back to mean
      return s.mean_abs_k ?? s.mean ?? 0;
    });
  }

  function getZoneSummary(turn) {
    // Compute zone averages from layer_stats (same data source as sparkline)
    // so the numbers match the visual bars
    return ZONE_RANGES.map(z => {
      let sum = 0, count = 0;
      for (let i = z.start; i < z.end; i++) {
        const s = turn.layer_stats?.[i];
        if (s) {
          sum += s.mean_abs_k ?? s.mean ?? 0;
          count++;
        }
      }
      const val = count > 0 ? sum / count : 0;
      return { name: z.name, val, color: ZONE_COLORS[z.name] };
    });
  }

  function getMaxVal(layerMeans) {
    return Math.max(...layerMeans, 1e-20);
  }

  async function handleSubmit() {
    if (!question.trim() || !connected || asking) return;
    const q = question.trim();
    question = '';
    pendingQuestion = q;
    asking = true;
    resetStages();
    startTimer();

    // Listen for real-time events from the Rust backend
    let unlisten = null;
    let unlistenLog = null;
    let unlistenToken = null;
    let unlistenNet = null;
    try {
      unlisten = await listen('tt-phase', (event) => {
        const phase = event.payload;
        phaseHits.add(phase);
        phaseHits = phaseHits; // trigger reactivity

        // Update pipeline stage based on phase
        if (phase === 'generate') {
          torchTunerPhase.set('server');
        }
      });
      unlistenLog = await listen('tt-log', (event) => {
        logLines = [...logLines, event.payload];
      });
      unlistenToken = await listen('tt-token', (event) => {
        const { text, tokens, tps } = event.payload;
        streamText += text;
        streamTokens = tokens;
        streamTps = tps;
      });
      unlistenNet = await listen('tt-net', (event) => {
        netStatus = event.payload;
      });
    } catch (_) {
      // listen not available outside Tauri — continue without
    }

    // Stage 1: Send to server (instant — request leaves)
    setStage('send', 'active');
    await new Promise(r => setTimeout(r, 0));
    setStage('send', 'done');

    // Stage 2: Server does prefill + decode + KV extraction (the blocking call)
    setStage('server', 'active');
    let turn;
    try {
      turn = await ttAsk(q);
    } catch (e) {
      stopTimer();
      torchTunerPhase.set(null);
      if (unlisten) unlisten();
      if (unlistenLog) unlistenLog();
      if (unlistenToken) unlistenToken();
      if (unlistenNet) unlistenNet();
      asking = false;
      pendingQuestion = '';
      dispatch('error', e.toString());
      return;
    }
    setStage('server', 'done');
    if (unlisten) unlisten();
    if (unlistenLog) unlistenLog();
    if (unlistenToken) unlistenToken();
    if (unlistenNet) unlistenNet();

    // Stage 3: Response arrived — aggregates already computed by Rust backend
    setStage('parse', 'active');
    signalResults = checkSignalResults(turn);
    await new Promise(r => setTimeout(r, 0));
    setStage('parse', 'done');
    torchTunerPhase.set(null);

    stopTimer();
    dispatch('turn', turn);
    asking = false;
    pendingQuestion = '';
  }

  function handleCancel() {
    stopTimer();
    torchTunerPhase.set(null);
    asking = false;
    pendingQuestion = '';
    dispatch('error', 'Cancelled by user (server may still be generating)');
  }

  function handleKeydown(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSubmit();
    }
  }

  function scrollToBottom(node) {
    return {
      update() {
        node.scrollTop = node.scrollHeight;
      }
    };
  }

</script>

<div class="chat-panel">
  <div class="messages" use:scrollToBottom={turns.length}>
    {#each turns as turn (turn.turn_idx)}
      {@const layerMeans = getLayerMeans(turn)}
      {@const maxVal = getMaxVal(layerMeans)}
      {@const zones = getZoneSummary(turn)}
      {@const daZ = turn.da_z ?? 0}
      {@const isHigh = daZ > kFactor && turn.turn_idx >= 2}
      {@const hasLayers = layerMeans.some(v => v > 0)}
      <div class="turn" class:high-da={isHigh}>
        <div class="user-msg">
          <span class="role you">You</span>
          <span class="text">{turn.prompt}</span>
        </div>
        <div class="assistant-msg" style="border-left-color: {DA_COLOR}">
          <span class="role gemma" style="color: {DA_COLOR}">Gemma</span>
          {#if verbosity === 'compact'}
            <span class="text truncated">{turn.response.split('\n')[0].slice(0, 120)}{turn.response.length > 120 ? '...' : ''}</span>
          {:else}
            <span class="text">{turn.response}</span>
          {/if}
        </div>

        <!-- Signal strip: all 5 zones + DA aggregate + per-token metrics (hidden in compact) -->
        {#if verbosity !== 'compact'}
          {@const sig = turn.signals || {}}
          {@const hasPerToken = (sig.entropy || 0) > 0 || (sig.confidence || 0) > 0}
          <div class="signal-strip">
            <div class="strip-row">
              {#each zones as z}
                <span class="zone-val" style="color: {z.color}">
                  <span class="zone-name">{z.name}</span>
                  <span class="zone-num">{fmtSig(z.val)}</span>
                </span>
              {/each}
              <span class="strip-sep">|</span>
              <span class="zone-val da-final" style="color: {DA_COLOR}">
                <span class="zone-name">DA</span>
                <span class="zone-num">{fmtSig(turn.da)}</span>
              </span>
              <span class="z-score" class:z-high={isHigh} style="color: {DA_COLOR}">{daZ.toFixed(1)}σ</span>
              {#if isHigh}<span class="da-badge high">TRAIN</span>{/if}
              <span class="strip-meta">{turn.tokens_per_second.toFixed(0)} tok/s {turn.elapsed.toFixed(1)}s</span>
            </div>
            <div class="strip-row metrics-row">
              <span class="metric" title="Shannon entropy (per-token avg)">
                <span class="metric-label">H</span>
                <span class="metric-val" class:metric-live={hasPerToken}>{fmtSig(sig.entropy)}</span>
              </span>
              <span class="metric" title="Confidence (chosen token probability avg)">
                <span class="metric-label">C</span>
                <span class="metric-val" class:metric-live={hasPerToken}>{fmtSig(sig.confidence)}</span>
              </span>
              <span class="metric" title="Novelty = CV(entropy) — variability in uncertainty">
                <span class="metric-label">N</span>
                <span class="metric-val" class:metric-live={(sig.novelty || 0) > 0}>{sig.novelty != null ? sig.novelty.toFixed(3) : '—'}</span>
              </span>
              <span class="strip-sep">|</span>
              <span class="metric" title="Quality = DA zone mean">
                <span class="metric-label">Q</span>
                <span class="metric-val">{fmtSig(sig.quality)}</span>
              </span>
              <span class="metric" title="Coherence = ACh zone mean">
                <span class="metric-label">Coh</span>
                <span class="metric-val">{fmtSig(sig.coherence)}</span>
              </span>
              {#if hasPerToken}
                <span class="signal-source" title="Per-token data from logprobs or MLX internals">per-tok</span>
              {:else}
                <span class="signal-source dim" title="Layer-level KV cache only (no per-token data)">layer</span>
              {/if}
            </div>
            {#if sig.attn_entropy != null || sig.residual_drift != null || sig.gate_sparsity != null || sig.decision_depth != null || sig.entropy_profile_slope != null || sig.spectral_complexity != null}
              <div class="strip-row metrics-row fwd-row">
                {#if sig.attn_entropy != null}
                  <span class="metric" title="Attention entropy — higher = exploring novel content">
                    <span class="metric-label">AE</span>
                    <span class="metric-val metric-live">{fmtSig(sig.attn_entropy)}</span>
                  </span>
                {/if}
                {#if sig.residual_drift != null}
                  <span class="metric" title="Residual drift (1 - cosine sim) — higher = deeper transformation">
                    <span class="metric-label">RD</span>
                    <span class="metric-val metric-live">{fmtSig(sig.residual_drift)}</span>
                  </span>
                {/if}
                {#if sig.gate_sparsity != null}
                  <span class="metric" title="MLP gate sparsity — higher = more selective knowledge circuits">
                    <span class="metric-label">GS</span>
                    <span class="metric-val metric-live">{fmtSig(sig.gate_sparsity)}</span>
                  </span>
                {/if}
                {#if sig.decision_depth != null}
                  <span class="metric" title="Decision depth — 0 = early recall, 1 = late reasoning (from logit lens)">
                    <span class="metric-label">DD</span>
                    <span class="metric-val metric-live">{fmtSig(sig.decision_depth)}</span>
                  </span>
                {/if}
                {#if sig.entropy_profile_slope != null}
                  <span class="metric" title="Entropy profile slope — negative = retrieval (narrows early), near-zero = reasoning">
                    <span class="metric-label">EPS</span>
                    <span class="metric-val metric-live">{fmtSig(sig.entropy_profile_slope)}</span>
                  </span>
                {/if}
                {#if sig.spectral_complexity != null}
                  <span class="metric" title="Spectral complexity — FFT-based frequency diversity of activation patterns">
                    <span class="metric-label">SC</span>
                    <span class="metric-val metric-live">{fmtSig(sig.spectral_complexity)}</span>
                  </span>
                {/if}
                <span class="signal-source" title="Forward pass signal instrumentation">fwd</span>
              </div>
            {/if}
          </div>
        {/if}

        <!-- Layer sparkline — verbose only -->
        {#if hasLayers && verbosity === 'verbose'}
          <svg class="sparkline-svg" width="100%" height="20" viewBox="0 0 240 20" preserveAspectRatio="none">
            {#each layerMeans as val, i}
              <rect
                x={i * 3}
                y={20 - (val / maxVal) * 18}
                width="2"
                height={Math.max((val / maxVal) * 18, 0.3)}
                fill={ZONE_COLORS[zoneForLayer(i)]}
                opacity="0.85"
              />
            {/each}
          </svg>
        {/if}
      </div>
    {/each}

    {#if asking && pendingQuestion}
      <div class="turn asking">
        <div class="user-msg">
          <span class="role you">You</span>
          <span class="text">{pendingQuestion}</span>
        </div>

        <!-- Streaming response — show text as it generates -->
        {#if streamText}
          <div class="assistant-msg streaming" style="border-left-color: {DA_COLOR}">
            <span class="role gemma" style="color: {DA_COLOR}">Gemma</span>
            <span class="text">{streamText}<span class="stream-cursor"></span></span>
          </div>
        {/if}

        <div class="stage-pipeline">
          <div class="stage-header">
            <span class="elapsed">{elapsedSec}s</span>
            {#if streamTokens > 0}
              <span class="stream-stats">
                {streamTokens} tok
                {#if streamTps > 0}
                  <span class="stream-tps">{streamTps.toFixed(1)} t/s</span>
                {/if}
              </span>
            {/if}
            <button class="cancel-btn" on:click={handleCancel}>Cancel</button>
          </div>

          <!-- Network activity monitor — prominent HTTP lifecycle -->
          {#if netStatus}
            <div class="net-monitor" class:net-error={netStatus.phase === 'error'}>
              <div class="net-header">
                <span class="net-badge"
                  class:net-connecting={netStatus.phase === 'connecting'}
                  class:net-receiving={netStatus.phase === 'receiving'}
                  class:net-done={netStatus.phase === 'done'}
                  class:net-err={netStatus.phase === 'error'}
                >{netStatus.phase === 'connecting' ? 'CONNECTING'
                  : netStatus.phase === 'receiving' ? 'RECEIVING'
                  : netStatus.phase === 'done' ? 'DONE'
                  : netStatus.phase === 'error' ? 'ERROR'
                  : netStatus.phase?.toUpperCase()}</span>
                <span class="net-method">{netStatus.method}</span>
                <span class="net-url">{netStatus.url}</span>
              </div>
              <div class="net-details">
                {#if netStatus.status}
                  <span class="net-status" class:net-status-ok={netStatus.status >= 200 && netStatus.status < 300}
                    class:net-status-err={netStatus.status >= 400}>{netStatus.status}</span>
                {/if}
                {#if netStatus.content_type && netStatus.content_type !== 'unknown'}
                  <span class="net-ct">{netStatus.content_type.split(';')[0]}</span>
                {/if}
                {#if netStatus.first_byte}
                  <span class="net-timing">TTFB {netStatus.first_byte.toFixed(1)}s</span>
                {/if}
                <span class="net-elapsed">{netStatus.elapsed?.toFixed(1) ?? '0.0'}s</span>
                {#if netStatus.error}
                  <span class="net-error-msg">{netStatus.error}</span>
                {/if}
              </div>
              <!-- Indeterminate progress bar for connecting/receiving phases -->
              {#if netStatus.phase === 'connecting' || netStatus.phase === 'receiving'}
                <div class="net-progress">
                  <div class="net-progress-bar"></div>
                </div>
              {/if}
            </div>
          {/if}

          <!-- Phase 1: Send -->
          <div class="stage-row" class:stage-active={stageStatus['send'] === 'active'} class:stage-done={stageStatus['send'] === 'done'}>
            <span class="stage-icon">
              {#if stageStatus['send'] === 'done'}&#10003;{:else if stageStatus['send'] === 'active'}&#9679;{:else}&#9675;{/if}
            </span>
            <span class="stage-label">Send to server</span>
            {#if stageStatus['send'] === 'active'}<span class="stage-spinner"></span>{/if}
          </div>

          <!-- Phase 2: Server — generation + signal extraction -->
          <div class="stage-row" class:stage-active={stageStatus['server'] === 'active'} class:stage-done={stageStatus['server'] === 'done'}>
            <span class="stage-icon">
              {#if stageStatus['server'] === 'done'}&#10003;{:else if stageStatus['server'] === 'active'}&#9679;{:else}&#9675;{/if}
            </span>
            <span class="stage-label">
              {#if phaseHits.has('generate') && !phaseHits.has('layer_stats') && stageStatus['server'] === 'active'}
                Generating
              {:else if (phaseHits.has('layer_stats') || phaseHits.has('attn_stats')) && stageStatus['server'] === 'active'}
                Extracting signals
              {:else}
                Prefill + decode + extract signals
              {/if}
            </span>
            {#if stageStatus['server'] === 'active'}<span class="stage-spinner"></span>{/if}
          </div>
          {#if stageStatus['server'] === 'active' || stageStatus['server'] === 'done'}
            <div class="signal-manifest">
              {#each activeManifest as sig}
                {@const hit = phaseHits.has(sig.key)}
                {@const result = signalResults?.[sig.key]}
                {@const done = result?.populated}
                {@const miss = result && !result.populated}
                <div class="manifest-row" class:manifest-done={done} class:manifest-hit={hit && !done && !miss} class:manifest-miss={miss} class:manifest-waiting={!hit && !done && !miss}>
                  <span class="manifest-dot" style="background: {sig.color}"></span>
                  <span class="manifest-label">{sig.label}</span>
                  {#if done}
                    <span class="manifest-check" style="color: {sig.color}">&#10003;</span>
                    {#if result.value != null}
                      <span class="manifest-val" style="color: {sig.color}">{fmtSig(result.value)}</span>
                    {:else if result.count != null}
                      <span class="manifest-val" style="color: {sig.color}">{result.count} layers</span>
                    {/if}
                  {:else if miss}
                    <span class="manifest-miss-icon">&#10007;</span>
                  {:else if hit}
                    <span class="manifest-check" style="color: {sig.color}">&#10003;</span>
                  {:else}
                    <span class="manifest-wait">&#8943;</span>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}

          <!-- Phase 3: Parse -->
          <div class="stage-row" class:stage-active={stageStatus['parse'] === 'active'} class:stage-done={stageStatus['parse'] === 'done'}>
            <span class="stage-icon">
              {#if stageStatus['parse'] === 'done'}&#10003;{:else if stageStatus['parse'] === 'active'}&#9679;{:else}&#9675;{/if}
            </span>
            <span class="stage-label">Compute DA + zone aggregates</span>
            {#if stageStatus['parse'] === 'active'}<span class="stage-spinner"></span>{/if}
          </div>

          <!-- Live log output from Rust backend — always visible during inference -->
          {#if logLines.length > 0}
            <div class="log-output" class:log-active={stageStatus['server'] === 'active'}>
              {#each logLines as line, i}
                <div class="log-line" class:log-latest={i === logLines.length - 1}>{line}</div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    {/if}

    {#if !connected}
      <div class="not-connected">Connect to the MLX server to start asking questions.</div>
    {/if}
  </div>

  <div class="input-area">
    <input
      type="text"
      bind:value={question}
      on:keydown={handleKeydown}
      placeholder={connected ? '' : 'Not connected'}
      disabled={!connected || asking}
    />
    <button on:click={handleSubmit} disabled={!connected || asking || !question.trim()}>
      {asking ? '...' : 'Ask'}
    </button>
  </div>
  {#if connected && !asking}
    <div class="quick-prompts">
      {#each QUICK_PROMPTS as p}
        <button class="quick-btn" on:click={() => usePrompt(p.text)}>{p.label}</button>
      {/each}
    </div>
  {/if}
  <div class="footer-bar">
    <div class="verbosity-group">
      {#each ['compact', 'normal', 'verbose'] as level}
        <button class="verbosity-btn" class:active={verbosity === level} on:click={() => verbosity = level}>
          {level[0].toUpperCase() + level.slice(1)}
        </button>
      {/each}
    </div>
    {#if turns.length > 0}
      <span class="footer-stat">{turns.length} turn{turns.length !== 1 ? 's' : ''}</span>
    {/if}
  </div>
</div>

<style>
  .chat-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-secondary);
    border-radius: 8px;
    border: 1px solid var(--border-primary);
  }

  .messages {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .turn {
    border-bottom: 1px solid var(--border-primary);
    padding-bottom: 12px;
  }

  .turn.high-da {
    border-left: 3px solid #f87171;
    padding-left: 12px;
  }

  .user-msg {
    margin-bottom: 8px;
  }

  .assistant-msg {
    margin-bottom: 8px;
    border-left: 3px solid transparent;
    padding-left: 10px;
  }

  .role {
    font-size: 11px;
    font-weight: bold;
    text-transform: uppercase;
    margin-right: 8px;
  }

  .role.you { color: #c084fc; }

  .text {
    font-size: 13px;
    color: var(--text-secondary);
    line-height: 1.5;
    white-space: pre-wrap;
    word-break: break-word;
  }

  /* Signal strip — all 5 zones + DA aggregate + per-token metrics */
  .signal-strip {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px 8px;
    margin-top: 4px;
    background: var(--bg-tertiary);
    border-radius: 4px;
    font-family: monospace;
    font-size: 9px;
  }

  .strip-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .metrics-row {
    border-top: 1px solid var(--border-primary);
    padding-top: 2px;
  }

  .metric {
    display: flex;
    align-items: baseline;
    gap: 2px;
  }

  .metric-label {
    font-weight: 700;
    font-size: 8px;
    color: #94a3b8;
    opacity: 0.8;
  }

  .metric-val {
    font-size: 9px;
    font-variant-numeric: tabular-nums;
    color: #64748b;
  }

  .metric-val.metric-live {
    color: #e2e8f0;
  }

  .signal-source {
    margin-left: auto;
    font-size: 7px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    padding: 1px 4px;
    border-radius: 2px;
    background: rgba(96, 165, 250, 0.12);
    color: #60a5fa;
  }

  .fwd-row {
    border-top-style: dashed;
    border-top-color: rgba(96, 165, 250, 0.15);
  }

  .signal-source.dim {
    background: rgba(100, 116, 139, 0.12);
    color: #64748b;
  }

  .zone-val {
    display: flex;
    align-items: baseline;
    gap: 2px;
  }

  .zone-name {
    font-weight: 700;
    font-size: 8px;
    opacity: 0.8;
  }

  .zone-num {
    font-size: 9px;
    font-variant-numeric: tabular-nums;
  }

  .da-final {
    font-weight: 800;
    font-size: 10px;
  }

  .da-final .zone-num {
    font-size: 10px;
  }

  .strip-sep {
    color: var(--text-disabled);
    font-size: 10px;
  }

  .strip-meta {
    margin-left: auto;
    font-size: 8px;
    color: var(--text-disabled);
  }

  .z-score {
    font-size: 8px;
    font-weight: 600;
    opacity: 0.6;
    font-variant-numeric: tabular-nums;
  }

  .z-score.z-high {
    opacity: 1;
    font-weight: 800;
  }

  .da-badge {
    font-size: 8px;
    font-weight: bold;
    padding: 1px 4px;
    border-radius: 2px;
    text-transform: uppercase;
    letter-spacing: 0.3px;
  }

  .da-badge.high {
    background: rgba(248, 113, 113, 0.15);
    color: #f87171;
    border: 1px solid rgba(248, 113, 113, 0.3);
  }

  .sparkline-svg {
    display: block;
    margin-top: 2px;
    border-radius: 2px;
  }

  /* (phase-indicator replaced by stage-pipeline) */

  /* Stage pipeline — orange active, green done */
  .stage-pipeline {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px 0;
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: 11px;
  }

  .stage-header {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    margin-bottom: 2px;
  }

  .stage-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 0;
    color: var(--text-disabled);
    transition: color 0.2s;
  }

  .stage-row.stage-active {
    color: #f59e0b;
    font-weight: 600;
  }

  .stage-row.stage-done {
    color: #4ade80;
  }

  .stage-icon {
    width: 14px;
    text-align: center;
    font-size: 10px;
  }

  .stage-label {
    font-size: 10px;
  }

  .stage-spinner {
    width: 8px;
    height: 8px;
    border: 1.5px solid rgba(245, 158, 11, 0.3);
    border-top-color: #f59e0b;
    border-radius: 50%;
    animation: spin 0.6s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  /* Streaming response — live text during generation */
  .assistant-msg.streaming {
    opacity: 0.85;
  }

  .stream-cursor {
    display: inline-block;
    width: 2px;
    height: 1em;
    background: #f59e0b;
    margin-left: 1px;
    vertical-align: text-bottom;
    animation: blink-cursor 0.8s step-end infinite;
  }

  @keyframes blink-cursor {
    0%, 100% { opacity: 1; }
    50% { opacity: 0; }
  }

  .stream-stats {
    font-size: 10px;
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-variant-numeric: tabular-nums;
    color: #94a3b8;
  }

  .stream-tps {
    color: #4ade80;
    font-weight: 600;
    margin-left: 4px;
  }

  .elapsed {
    font-size: 11px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    color: #f59e0b;
  }

  .cancel-btn {
    font-size: 9px;
    padding: 2px 8px;
    border-radius: 3px;
    border: 1px solid rgba(248, 113, 113, 0.3);
    background: rgba(248, 113, 113, 0.08);
    color: #f87171;
    cursor: pointer;
    font-family: monospace;
  }

  .cancel-btn:hover {
    background: rgba(248, 113, 113, 0.2);
  }

  /* Signal extraction manifest — expanded during server phase */
  .signal-manifest {
    display: flex;
    flex-direction: column;
    gap: 1px;
    margin: 2px 0 4px 20px;
    padding: 4px 8px;
    background: rgba(15, 15, 25, 0.6);
    border-radius: 4px;
    border-left: 2px solid rgba(245, 158, 11, 0.3);
  }

  .manifest-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 0;
    font-size: 10px;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: var(--text-disabled);
    transition: color 0.2s;
  }

  .manifest-row.manifest-done {
    color: var(--text-secondary);
  }

  .manifest-row.manifest-miss {
    color: #64748b;
    opacity: 0.5;
  }

  .manifest-row.manifest-hit {
    color: var(--text-primary);
  }

  .manifest-row.manifest-waiting {
    color: #f59e0b;
    opacity: 0.7;
  }

  .manifest-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    flex-shrink: 0;
    opacity: 0.8;
  }

  .manifest-label {
    flex: 1;
    font-size: 9px;
  }

  .manifest-check {
    font-size: 10px;
    font-weight: 700;
  }

  .manifest-val {
    font-size: 9px;
    font-variant-numeric: tabular-nums;
    min-width: 50px;
    text-align: right;
  }

  .manifest-miss-icon {
    font-size: 9px;
    color: #64748b;
  }

  .manifest-wait {
    font-size: 12px;
    animation: pulse-wait 1.2s ease-in-out infinite;
  }

  @keyframes pulse-wait {
    0%, 100% { opacity: 0.3; }
    50% { opacity: 0.8; }
  }

  /* Live log output — prominently visible during inference */
  .log-output {
    margin: 4px 0 0 20px;
    padding: 6px 8px;
    background: rgba(10, 10, 18, 0.8);
    border-radius: 4px;
    border-left: 2px solid rgba(100, 116, 139, 0.3);
    max-height: 180px;
    overflow-y: auto;
  }

  .log-output.log-active {
    border-left-color: rgba(245, 158, 11, 0.5);
  }

  .log-line {
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: 10px;
    color: #64748b;
    padding: 2px 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .log-line.log-latest {
    color: #e2e8f0;
    font-weight: 600;
  }

  /* Network activity monitor — prominent HTTP lifecycle */
  .net-monitor {
    margin: 2px 0 6px;
    padding: 6px 8px;
    background: rgba(15, 23, 42, 0.8);
    border-radius: 4px;
    border: 1px solid rgba(96, 165, 250, 0.2);
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: 10px;
  }

  .net-monitor.net-error {
    border-color: rgba(248, 113, 113, 0.4);
    background: rgba(30, 10, 10, 0.8);
  }

  .net-header {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 4px;
  }

  .net-badge {
    font-size: 8px;
    font-weight: 800;
    letter-spacing: 0.5px;
    padding: 1px 5px;
    border-radius: 2px;
    flex-shrink: 0;
  }

  .net-badge.net-connecting {
    background: rgba(251, 191, 36, 0.2);
    color: #fbbf24;
    animation: pulse-net 1.2s ease-in-out infinite;
  }

  .net-badge.net-receiving {
    background: rgba(96, 165, 250, 0.2);
    color: #60a5fa;
    animation: pulse-net 0.8s ease-in-out infinite;
  }

  .net-badge.net-done {
    background: rgba(74, 222, 128, 0.2);
    color: #4ade80;
  }

  .net-badge.net-err {
    background: rgba(248, 113, 113, 0.2);
    color: #f87171;
  }

  @keyframes pulse-net {
    0%, 100% { opacity: 0.7; }
    50% { opacity: 1; }
  }

  .net-method {
    font-weight: 700;
    color: #c084fc;
    font-size: 9px;
  }

  .net-url {
    color: #94a3b8;
    font-size: 9px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }

  .net-details {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .net-status {
    font-weight: 700;
    font-size: 10px;
    padding: 0 3px;
    border-radius: 2px;
  }

  .net-status.net-status-ok {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.1);
  }

  .net-status.net-status-err {
    color: #f87171;
    background: rgba(248, 113, 113, 0.1);
  }

  .net-ct {
    color: #64748b;
    font-size: 9px;
  }

  .net-timing {
    color: #fbbf24;
    font-size: 9px;
    font-weight: 600;
  }

  .net-elapsed {
    color: #94a3b8;
    font-size: 9px;
    font-variant-numeric: tabular-nums;
    margin-left: auto;
  }

  .net-error-msg {
    color: #f87171;
    font-size: 9px;
    margin-top: 2px;
    word-break: break-all;
  }

  .net-progress {
    height: 2px;
    margin-top: 4px;
    background: rgba(96, 165, 250, 0.1);
    border-radius: 1px;
    overflow: hidden;
  }

  .net-progress-bar {
    height: 100%;
    width: 30%;
    background: linear-gradient(90deg, transparent, #60a5fa, transparent);
    border-radius: 1px;
    animation: slide-net 1.5s ease-in-out infinite;
  }

  @keyframes slide-net {
    0% { transform: translateX(-100%); }
    100% { transform: translateX(400%); }
  }

  .not-connected {
    color: var(--text-disabled);
    font-size: 12px;
    text-align: center;
    padding: 40px;
  }

  .input-area {
    display: flex;
    gap: 8px;
    padding: 12px;
    border-top: 1px solid var(--border-primary);
  }

  .input-area input {
    flex: 1;
    background: var(--bg-input);
    border: 1px solid var(--border-secondary);
    border-radius: 6px;
    padding: 10px 14px;
    color: var(--text-primary);
    font-size: 13px;
    outline: none;
  }

  .input-area input:focus {
    border-color: var(--accent-primary);
  }

  .input-area input:disabled {
    opacity: 0.5;
  }

  .input-area button {
    padding: 10px 20px;
    background: var(--accent-primary);
    border: none;
    border-radius: 6px;
    color: var(--bg-primary);
    font-weight: bold;
    font-size: 13px;
    cursor: pointer;
  }

  .input-area button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .input-area button:hover:not(:disabled) {
    filter: brightness(1.1);
  }

  /* Quick prompts — shown when connected with no turns */
  .quick-prompts {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 0 12px 10px;
  }

  .quick-btn {
    font-size: 11px;
    padding: 4px 10px;
    border-radius: 12px;
    border: 1px solid var(--border-secondary);
    background: var(--bg-tertiary);
    color: var(--text-secondary);
    cursor: pointer;
    transition: all 0.15s;
    font-family: inherit;
  }

  .quick-btn:hover {
    border-color: var(--accent-primary);
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  /* Footer bar with verbosity toggle */
  .footer-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 12px;
    border-top: 1px solid var(--border-primary);
    font-family: monospace;
    font-size: 9px;
  }

  .verbosity-group {
    display: flex;
    border-radius: 3px;
    overflow: hidden;
    border: 1px solid var(--border-secondary);
  }

  .verbosity-btn {
    font-size: 9px;
    padding: 2px 8px;
    border: none;
    border-right: 1px solid var(--border-secondary);
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
    transition: all 0.15s;
  }

  .verbosity-btn:last-child {
    border-right: none;
  }

  .verbosity-btn:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .verbosity-btn.active {
    background: rgba(96, 165, 250, 0.15);
    color: #60a5fa;
  }

  .footer-stat {
    color: var(--text-disabled);
    margin-left: auto;
  }

  /* Truncated text in compact mode */
  .text.truncated {
    display: -webkit-box;
    -webkit-line-clamp: 1;
    line-clamp: 1;
    -webkit-box-orient: vertical;
    overflow: hidden;
    opacity: 0.7;
  }
</style>
