<script>
  import { createEventDispatcher, onDestroy } from 'svelte';
  import { ttAsk } from '../../lib/torchTunerApi.js';
  import { ZONE_COLORS, ZONE_RANGES, zoneForLayer } from '../../lib/zoneConstants.js';

  export let turns = [];
  export let connected = false;
  export let asking = false;
  export let kFactor = 1.5;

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

  // Pipeline stages: each transitions pending → active (orange) → done (green)
  const STAGES = [
    { key: 'prompt',   label: 'Pass prompt' },
    { key: 'generate', label: 'Generate tokens' },
    { key: 'extract',  label: 'Extract KV cache' },
    { key: 'signals',  label: 'Compute zone signals' },
    { key: 'da',       label: 'Compute DA & z-score' },
  ];
  let stageStatus = {}; // key → 'pending' | 'active' | 'done'

  function resetStages() {
    stageStatus = {};
    for (const s of STAGES) stageStatus[s.key] = 'pending';
  }

  function setStage(key, status) {
    stageStatus[key] = status;
    stageStatus = stageStatus; // trigger reactivity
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
    if (abs >= 0.001) return v.toFixed(4);
    if (abs >= 0.0001) return v.toFixed(5);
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

    // Stage 1: Pass prompt (instant)
    setStage('prompt', 'active');
    await new Promise(r => setTimeout(r, 0));
    setStage('prompt', 'done');

    // Stage 2: Generate tokens (the long one — server-side)
    setStage('generate', 'active');
    let turn;
    try {
      turn = await ttAsk(q);
    } catch (e) {
      stopTimer();
      asking = false;
      pendingQuestion = '';
      dispatch('error', e.toString());
      return;
    }
    setStage('generate', 'done');

    // Stage 3: Extract KV cache (done server-side, returned with response)
    setStage('extract', 'active');
    await new Promise(r => setTimeout(r, 0));
    setStage('extract', 'done');

    // Stage 4: Compute zone signals
    setStage('signals', 'active');
    await new Promise(r => setTimeout(r, 0));
    setStage('signals', 'done');

    // Stage 5: Compute DA & z-score
    setStage('da', 'active');
    await new Promise(r => setTimeout(r, 0));
    setStage('da', 'done');

    stopTimer();
    dispatch('turn', turn);
    asking = false;
    pendingQuestion = '';
  }

  function handleCancel() {
    stopTimer();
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
          <span class="role llama" style="color: {DA_COLOR}">Llama</span>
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
            {#if sig.attn_entropy != null || sig.residual_drift != null || sig.gate_sparsity != null}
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
        <div class="stage-pipeline">
          <div class="stage-header">
            <span class="elapsed">{elapsedSec}s</span>
            <button class="cancel-btn" on:click={handleCancel}>Cancel</button>
          </div>
          {#each STAGES as stage}
            {@const s = stageStatus[stage.key] || 'pending'}
            <div class="stage-row" class:stage-active={s === 'active'} class:stage-done={s === 'done'}>
              <span class="stage-icon">
                {#if s === 'done'}&#10003;{:else if s === 'active'}&#9679;{:else}&#9675;{/if}
              </span>
              <span class="stage-label">{stage.label}</span>
              {#if s === 'active'}<span class="stage-spinner"></span>{/if}
            </div>
          {/each}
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

  .hidden { display: none; }

  .footer-stat {
    color: var(--text-disabled);
    margin-left: auto;
  }

  /* Truncated text in compact mode */
  .text.truncated {
    display: -webkit-box;
    -webkit-line-clamp: 1;
    -webkit-box-orient: vertical;
    overflow: hidden;
    opacity: 0.7;
  }
</style>
