<script>
  /**
   * GemmaChat — the Gemma page.
   *
   * A focused conversation surface for the locally-running Gemma 4 31B served by
   * mlx_lm (OpenAI-compatible, streaming) on 127.0.0.1:8000. Beyond plain chat it
   * offers Socratic dialogue modes, sampling presets, curated subjects and a
   * one-click self-refine action — small, high-value affordances grounded in the
   * Socratic method and recent Socratic-prompting research (see lib/socratic-chat.js).
   */
  import { onMount, tick } from 'svelte';
  import { marked } from 'marked';
  import {
    CHAT_MODES, SAMPLING_PRESETS, SUBJECTS,
    selectPreferredModel, refinePrompt, getMode,
  } from '../lib/socratic-chat.js';
  import { candleGenerateWithSignals, candleListModels } from '../lib/api.js';
  import { signalServerHealth, signalServerGenerate, DEFAULT_SIGNAL_SERVER } from '../lib/signal-server.js';
  import { aggregateTrajectory } from '../lib/socratic-instrument.js';
  import { ZONE_COLORS, ZONE_NAMES } from '../lib/neurotransmitters.js';

  const DEFAULT_ENDPOINT = 'http://localhost:8000/v1/chat/completions';

  marked.setOptions({ breaks: true, gfm: true });

  let messages = [];
  let inputText = '';
  let streaming = false;
  let connected = false;
  let error = '';
  let chatContainer;
  let inputEl;

  // Connection / model
  let endpoint = DEFAULT_ENDPOINT;
  let model = '';            // detected running Gemma 4 31B (for display)
  let modelOverride = '';    // '' = use whatever mlx_lm currently has loaded (no reload)
  let availableModels = [];
  let showSettings = false;

  // Socratic controls
  let modeId = 'companion';
  let presetId = 'balanced';
  let maxTokens = 4096;

  // Instrumented bridge: when a signal producer is up, route through it and
  // show a per-answer signal readout; otherwise use plain mlx_lm streaming.
  // Prefer the unified signal server on :8000; fall back to the in-app candle path.
  let instrumented = false;
  let instrumentedAvailable = false;
  let signalSource = null; // 'mlx' | 'candle' | null

  $: mode = getMode(modeId);
  $: temperature = (SAMPLING_PRESETS.find((p) => p.id === presetId) || SAMPLING_PRESETS[1]).temperature;
  $: modelShort = (modelOverride || model) ? (modelOverride || model).split('/').pop() : '';

  onMount(async () => {
    await checkConnection();
    if (await signalServerHealth(DEFAULT_SIGNAL_SERVER).then(() => true).catch(() => false)) {
      signalSource = 'mlx';
    } else if (await candleListModels().then(() => true).catch(() => false)) {
      signalSource = 'candle';
    } else {
      signalSource = null;
      instrumented = false;
    }
    instrumentedAvailable = signalSource !== null;
  });

  function slopeGlyph(s) {
    return s > 0.05 ? '▲' : s < -0.05 ? '▼' : '▬';
  }

  /** Reduce a full trajectory aggregate to the few channels worth showing inline. */
  function summarizeSignals(agg) {
    const pick = (c) => (agg[c] ? { mean: agg[c].mean, slope: agg[c].slope } : null);
    let domZone = null;
    let domVal = -Infinity;
    for (const z of ['glu', 'gaba', 'ne', 'ach', 'serotonin', 'da']) {
      if (agg[z] && agg[z].mean > domVal) { domVal = agg[z].mean; domZone = z; }
    }
    return {
      entropy: pick('entropy'),
      confidence: pick('confidence'),
      dominantZone: domZone
        ? { name: ZONE_NAMES[domZone] || domZone, slope: agg[domZone].slope, color: ZONE_COLORS[domZone] || '#888' }
        : null,
    };
  }

  async function checkConnection() {
    const base = endpoint.replace('/v1/chat/completions', '');
    try {
      const res = await fetch(`${base}/v1/models`, { signal: AbortSignal.timeout(3000) });
      if (res.ok) {
        const data = await res.json();
        availableModels = data.data || [];
        // Lock onto the running Gemma 4 31B rather than blindly taking data[0],
        // which on mlx_lm can request a *different* cached model and force a reload.
        model = selectPreferredModel(availableModels);
        connected = true;
        error = '';
      } else {
        connected = false;
        error = `Server responded ${res.status}`;
      }
    } catch {
      connected = false;
      error = `Cannot reach ${base}`;
    }
  }

  function renderMarkdown(text) {
    try {
      return marked.parse(text || '');
    } catch {
      return text || '';
    }
  }

  async function sendMessage(text) {
    const content = (text ?? inputText).trim();
    if (!content || streaming || !connected) return;

    inputText = '';
    messages = [...messages, { role: 'user', content }];
    await scrollToBottom();

    messages = [...messages, { role: 'assistant', content: '' }];
    streaming = true;
    error = '';

    // Instrumented path: route through the candle backend to capture per-token
    // signals, then attach a compact signature to the answer for inline display.
    if (instrumented && instrumentedAvailable) {
      const chatMsgs = [
        { role: 'system', content: mode.system },
        ...messages.slice(0, -1).map((m) => ({ role: m.role, content: m.content })),
      ];
      try {
        const res = signalSource === 'mlx'
          ? await signalServerGenerate(DEFAULT_SIGNAL_SERVER, chatMsgs, { maxTokens, temperature, signalLevel: 'zones' })
          : await candleGenerateWithSignals(chatMsgs, maxTokens, temperature, 0.9);
        messages[messages.length - 1].content = res?.text || '';
        messages[messages.length - 1].signals = summarizeSignals(aggregateTrajectory(res?.token_internals || []));
        messages = messages;
      } catch (e) {
        error = String(e);
        if (messages[messages.length - 1].content === '') messages = messages.slice(0, -1);
      }
      streaming = false;
      await scrollToBottom();
      return;
    }

    const body = {
      messages: [
        { role: 'system', content: mode.system },
        ...messages.slice(0, -1).map((m) => ({ role: m.role, content: m.content })),
      ],
      temperature,
      max_tokens: maxTokens,
      stream: true,
    };
    // Only pin a model when the user explicitly overrides it. Otherwise we let
    // mlx_lm answer with whatever it currently has loaded — sending a divergent
    // model id would force a costly reload of the running server.
    if (modelOverride) body.model = modelOverride;

    try {
      const res = await fetch(endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}: ${await res.text()}`);

      const reader = res.body.getReader();
      const decoder = new TextDecoder();
      let buffer = '';

      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        buffer += decoder.decode(value, { stream: true });
        const lines = buffer.split('\n');
        buffer = lines.pop() || '';
        for (const line of lines) {
          if (!line.startsWith('data: ')) continue;
          const data = line.slice(6);
          if (data === '[DONE]') break;
          try {
            const parsed = JSON.parse(data);
            const delta = parsed.choices?.[0]?.delta?.content;
            if (delta) {
              messages[messages.length - 1].content += delta;
              messages = messages;
              await scrollToBottom();
            }
          } catch {}
        }
      }
    } catch (e) {
      error = e.message;
      if (messages[messages.length - 1].content === '') {
        messages = messages.slice(0, -1);
      }
    }

    streaming = false;
    await scrollToBottom();
  }

  /** Socratic self-refine on the latest answer (arXiv:2511.10621). */
  function refineLast() {
    if (streaming || !connected) return;
    if (messages.length === 0 || messages[messages.length - 1].role !== 'assistant') return;
    sendMessage(refinePrompt());
  }

  function useSubject(subject) {
    if (subject.mode) modeId = subject.mode;
    inputText = subject.prompt;
    tick().then(() => {
      if (inputEl) {
        inputEl.focus();
        // Place caret at the end so partial prompts (e.g. "I believe that ") continue naturally.
        inputEl.setSelectionRange(inputText.length, inputText.length);
      }
    });
  }

  async function scrollToBottom() {
    await tick();
    if (chatContainer) chatContainer.scrollTop = chatContainer.scrollHeight;
  }

  function clearChat() {
    messages = [];
    error = '';
  }

  function handleKeydown(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      sendMessage();
    }
  }

  $: canRefine =
    !streaming &&
    connected &&
    messages.length > 0 &&
    messages[messages.length - 1].role === 'assistant' &&
    messages[messages.length - 1].content;
</script>

<div class="gc-container">
  <!-- Header -->
  <div class="gc-header">
    <div class="gc-title">
      <span class="gc-icon">{mode.glyph}</span>
      <div class="gc-title-text">
        <h2>Gemma 4 31B</h2>
        <span class="gc-sub">Socratic dialogue · local mlx_lm</span>
      </div>
      <div class="gc-status" class:gc-connected={connected}>
        {connected ? '● Live' : '○ Offline'}
        {#if modelShort}<span class="gc-model" title={model}>{modelShort}</span>{/if}
      </div>
    </div>
    <div class="gc-actions">
      <button class="gc-btn" on:click={checkConnection} title="Reconnect to mlx_lm">↻</button>
      {#if instrumentedAvailable}
        <button class="gc-btn" class:gc-btn-active={instrumented} on:click={() => (instrumented = !instrumented)} title="Route through the instrumented backend and show per-answer signals">⚗ Signals</button>
      {/if}
      <button class="gc-btn" on:click={clearChat} disabled={messages.length === 0}>Clear</button>
      <button class="gc-btn" class:gc-btn-active={showSettings} on:click={() => (showSettings = !showSettings)} title="Settings">⚙</button>
    </div>
  </div>

  <!-- Mode + preset toolbar -->
  <div class="gc-toolbar">
    <div class="gc-modes" role="group" aria-label="Dialogue mode">
      {#each CHAT_MODES as m}
        <button
          class="gc-chip"
          class:gc-chip-active={modeId === m.id}
          title={m.blurb}
          on:click={() => (modeId = m.id)}
        >
          <span class="gc-chip-glyph">{m.glyph}</span>{m.label}
        </button>
      {/each}
    </div>
    <div class="gc-presets" role="group" aria-label="Sampling preset">
      {#each SAMPLING_PRESETS as p}
        <button
          class="gc-preset"
          class:gc-preset-active={presetId === p.id}
          title={`${p.blurb} · temp ${p.temperature}`}
          on:click={() => (presetId = p.id)}
        >{p.label}</button>
      {/each}
    </div>
  </div>

  <!-- Active mode hint -->
  <div class="gc-mode-hint"><span class="gc-mode-glyph">{mode.glyph}</span>{mode.blurb}</div>

  <!-- Settings -->
  {#if showSettings}
    <div class="gc-settings">
      <div class="gc-setting">
        <label for="gc-endpoint">Endpoint</label>
        <input id="gc-endpoint" type="text" bind:value={endpoint} on:blur={checkConnection} />
      </div>
      <div class="gc-setting">
        <label for="gc-model">Model {availableModels.length ? `(${availableModels.length} available)` : ''}</label>
        {#if availableModels.length}
          <select id="gc-model" bind:value={modelOverride}>
            <option value="">Loaded model{model ? ` — ${model.split('/').pop()}` : ''} (no reload)</option>
            {#each availableModels as m}<option value={m.id}>{m.id}</option>{/each}
          </select>
        {:else}
          <input id="gc-model" type="text" bind:value={modelOverride} placeholder="loaded model (leave blank)" />
        {/if}
      </div>
      <div class="gc-setting">
        <label for="gc-maxtok">Max Tokens</label>
        <input id="gc-maxtok" type="number" bind:value={maxTokens} min="256" max="32768" step="256" />
      </div>
    </div>
  {/if}

  <!-- Messages -->
  <div class="gc-messages" bind:this={chatContainer}>
    {#if messages.length === 0}
      <div class="gc-welcome">
        <div class="gc-welcome-mark">{mode.glyph}</div>
        <h1 class="gc-welcome-title">Think out loud, together.</h1>
        <p class="gc-welcome-lede">
          A local conversation with Gemma 4 31B, running on your own silicon through mlx_lm.
          Ask plainly, or choose a Socratic stance and let the questions do the work — the aim is
          not a quick answer but a clearer one.
        </p>

        {#if !connected}
          <div class="gc-welcome-offline">
            Waiting for gemma at <code>{endpoint.replace('/v1/chat/completions', '')}</code> · press ↻ to reconnect.
          </div>
        {/if}

        {#each SUBJECTS as section}
          <div class="gc-subject-group">
            <div class="gc-subject-label">{section.group}</div>
            <div class="gc-subject-grid">
              {#each section.items as s}
                <button class="gc-subject" on:click={() => useSubject(s)} disabled={!connected} title={s.hint || s.prompt}>
                  <span class="gc-subject-glyph">{s.glyph}</span>
                  <span class="gc-subject-title">{s.title}</span>
                </button>
              {/each}
            </div>
          </div>
        {/each}
      </div>
    {/if}

    {#each messages as msg, i}
      <div class="gc-msg gc-msg-{msg.role}">
        <div class="gc-msg-label">{msg.role === 'user' ? 'You' : 'Gemma'}</div>
        <div class="gc-msg-content">
          {#if msg.content}
            {#if msg.role === 'assistant'}
              {@html renderMarkdown(msg.content)}
            {:else}
              {msg.content}
            {/if}
          {:else if streaming && i === messages.length - 1}
            <span class="gc-cursor">▊</span>
          {/if}
        </div>
        {#if msg.signals}
          <div class="gc-sig">
            {#if msg.signals.entropy}<span class="gc-sig-item" title="mean predictive entropy · within-turn slope">entropy {msg.signals.entropy.mean.toFixed(2)} {slopeGlyph(msg.signals.entropy.slope)}</span>{/if}
            {#if msg.signals.confidence}<span class="gc-sig-item" title="mean token confidence · slope">conf {(msg.signals.confidence.mean * 100).toFixed(0)}% {slopeGlyph(msg.signals.confidence.slope)}</span>{/if}
            {#if msg.signals.dominantZone}<span class="gc-sig-item" style="color: {msg.signals.dominantZone.color}" title="dominant neurotransmitter zone">◆ {msg.signals.dominantZone.name} {slopeGlyph(msg.signals.dominantZone.slope)}</span>{/if}
          </div>
        {/if}
      </div>
    {/each}

    {#if canRefine}
      <div class="gc-refine-row">
        <button class="gc-refine" on:click={refineLast} title="Socratic self-refine: critique and improve the last answer">
          ↻ Refine last answer
        </button>
      </div>
    {/if}
  </div>

  {#if error}
    <div class="gc-error">{error}</div>
  {/if}

  <!-- Input -->
  <div class="gc-input-area">
    <textarea
      bind:this={inputEl}
      bind:value={inputText}
      on:keydown={handleKeydown}
      placeholder={connected ? `Message Gemma — ${mode.label} mode…` : 'Waiting for mlx_lm at ' + endpoint}
      disabled={!connected || streaming}
      rows="1"
    ></textarea>
    <button class="gc-send" on:click={() => sendMessage()} disabled={!connected || streaming || !inputText.trim()}>
      {streaming ? '…' : '↑'}
    </button>
  </div>
</div>

<style>
  .gc-container {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  }

  /* Header */
  .gc-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 14px 20px;
    background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }
  .gc-title { display: flex; align-items: center; gap: 12px; }
  .gc-icon { font-size: 22px; color: var(--accent-primary, #4a9); }
  .gc-title-text { display: flex; flex-direction: column; }
  .gc-title h2 { margin: 0; font-size: 15px; font-weight: 600; color: var(--text-primary, #fff); }
  .gc-sub { font-size: 10px; color: var(--text-disabled, #666); letter-spacing: 0.3px; }
  .gc-status { font-size: 11px; color: var(--accent-error, #f44); display: flex; align-items: center; gap: 8px; margin-left: 8px; }
  .gc-connected { color: var(--accent-primary, #4a9); }
  .gc-model { color: var(--text-disabled, #666); font-family: monospace; font-size: 10px; max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .gc-actions { display: flex; gap: 6px; }
  .gc-btn {
    padding: 5px 12px; background: var(--bg-tertiary, #1a1a24);
    border: 1px solid var(--border-secondary, #333); border-radius: 5px;
    color: var(--text-muted, #888); font-size: 11px; cursor: pointer;
  }
  .gc-btn:hover:not(:disabled) { background: var(--bg-hover, rgba(255,255,255,0.05)); color: var(--text-secondary, #ccc); }
  .gc-btn:disabled { opacity: 0.4; cursor: default; }
  .gc-btn-active { border-color: var(--accent-primary, #4a9); color: var(--accent-primary, #4a9); }

  /* Toolbar */
  .gc-toolbar {
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
    padding: 10px 20px; background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24); flex-wrap: wrap;
  }
  .gc-modes { display: flex; gap: 6px; flex-wrap: wrap; }
  .gc-chip {
    display: inline-flex; align-items: center; gap: 6px;
    padding: 5px 11px; border-radius: 999px; cursor: pointer; font-size: 12px;
    background: var(--bg-tertiary, #1a1a24); border: 1px solid var(--border-secondary, #333);
    color: var(--text-muted, #888); transition: all 0.12s;
  }
  .gc-chip:hover { color: var(--text-secondary, #ccc); border-color: var(--text-muted, #888); }
  .gc-chip-active {
    background: rgba(var(--accent-primary-rgb, 68,170,153), 0.15);
    border-color: var(--accent-primary, #4a9); color: var(--accent-primary, #4a9);
  }
  .gc-chip-glyph { font-size: 12px; }
  .gc-presets { display: flex; gap: 4px; }
  .gc-preset {
    padding: 5px 10px; border-radius: 5px; cursor: pointer; font-size: 11px;
    background: var(--bg-tertiary, #1a1a24); border: 1px solid var(--border-secondary, #333);
    color: var(--text-muted, #888);
  }
  .gc-preset:hover { color: var(--text-secondary, #ccc); }
  .gc-preset-active { border-color: var(--accent-warning, #fa0); color: var(--accent-warning, #fa0); }

  .gc-mode-hint {
    padding: 7px 20px; font-size: 11px; color: var(--text-disabled, #777);
    background: var(--bg-primary, #08080c); border-bottom: 1px solid var(--border-primary, #1a1a24);
    display: flex; align-items: center; gap: 8px;
  }
  .gc-mode-glyph { color: var(--accent-primary, #4a9); }

  /* Settings */
  .gc-settings {
    padding: 12px 20px; background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
    display: flex; flex-direction: column; gap: 8px;
  }
  .gc-setting label { font-size: 10px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.5px; margin-bottom: 4px; display: block; }
  .gc-setting input, .gc-setting select {
    width: 100%; padding: 8px 10px; background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-secondary, #333); border-radius: 5px;
    color: var(--text-secondary, #ccc); font-size: 12px; font-family: monospace; box-sizing: border-box;
  }
  .gc-setting input:focus, .gc-setting select:focus { outline: none; border-color: var(--accent-primary, #4a9); }

  /* Messages */
  .gc-messages { flex: 1; overflow-y: auto; padding: 20px; display: flex; flex-direction: column; gap: 16px; }

  /* Welcome / landing */
  .gc-welcome { max-width: 720px; margin: 24px auto; text-align: center; display: flex; flex-direction: column; align-items: center; }
  .gc-welcome-mark { font-size: 40px; color: var(--accent-primary, #4a9); opacity: 0.9; margin-bottom: 10px; }
  .gc-welcome-title { margin: 0 0 10px; font-size: 26px; font-weight: 600; color: var(--text-primary, #fff); letter-spacing: -0.2px; }
  .gc-welcome-lede { margin: 0 0 22px; font-size: 14px; line-height: 1.65; color: var(--text-muted, #999); max-width: 600px; }
  .gc-welcome-offline {
    font-size: 12px; color: var(--accent-warning, #fa0); margin-bottom: 20px;
    background: rgba(var(--accent-warning-rgb, 255,170,0), 0.08); border: 1px solid rgba(var(--accent-warning-rgb, 255,170,0), 0.25);
    border-radius: 6px; padding: 8px 12px;
  }
  .gc-welcome-offline code { font-family: monospace; }

  .gc-subject-group { width: 100%; margin-bottom: 18px; text-align: left; }
  .gc-subject-label { font-size: 10px; text-transform: uppercase; letter-spacing: 0.6px; color: var(--text-disabled, #666); margin-bottom: 8px; }
  .gc-subject-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); gap: 8px; }
  .gc-subject {
    display: flex; align-items: center; gap: 10px; text-align: left;
    padding: 11px 13px; border-radius: 9px; cursor: pointer;
    background: var(--bg-secondary, #0d0d12); border: 1px solid var(--border-primary, #1a1a24);
    color: var(--text-secondary, #ccc); transition: all 0.12s;
  }
  .gc-subject:hover:not(:disabled) { border-color: var(--accent-primary, #4a9); background: var(--bg-tertiary, #1a1a24); transform: translateY(-1px); }
  .gc-subject:disabled { opacity: 0.4; cursor: default; }
  .gc-subject-glyph { font-size: 16px; flex-shrink: 0; }
  .gc-subject-title { font-size: 12.5px; line-height: 1.3; }

  /* Message bubbles */
  .gc-msg { max-width: 85%; }
  .gc-msg-user { align-self: flex-end; }
  .gc-msg-assistant { align-self: flex-start; max-width: 90%; }
  .gc-msg-label { font-size: 10px; color: var(--text-disabled, #666); margin-bottom: 4px; text-transform: uppercase; letter-spacing: 0.5px; }
  .gc-msg-user .gc-msg-label { text-align: right; }
  .gc-msg-content { padding: 12px 16px; border-radius: 12px; font-size: 14px; line-height: 1.55; word-break: break-word; }
  .gc-msg-user .gc-msg-content {
    background: rgba(var(--accent-primary-rgb, 68,170,153), 0.18);
    color: var(--text-primary, #fff); border-bottom-right-radius: 4px; white-space: pre-wrap;
  }
  .gc-msg-assistant .gc-msg-content {
    background: var(--bg-tertiary, #1a1a24); color: var(--text-secondary, #ccc);
    border-bottom-left-radius: 4px; border: 1px solid var(--border-primary, #1a1a24);
  }
  /* Markdown inside assistant bubbles */
  .gc-msg-assistant .gc-msg-content :global(p) { margin: 0 0 10px; }
  .gc-msg-assistant .gc-msg-content :global(p:last-child) { margin-bottom: 0; }
  .gc-msg-assistant .gc-msg-content :global(h1),
  .gc-msg-assistant .gc-msg-content :global(h2),
  .gc-msg-assistant .gc-msg-content :global(h3) { font-size: 14px; color: var(--text-primary, #fff); margin: 12px 0 6px; }
  .gc-msg-assistant .gc-msg-content :global(ul),
  .gc-msg-assistant .gc-msg-content :global(ol) { margin: 6px 0 10px; padding-left: 20px; }
  .gc-msg-assistant .gc-msg-content :global(li) { margin: 3px 0; }
  .gc-msg-assistant .gc-msg-content :global(code) {
    font-family: 'JetBrains Mono', monospace; font-size: 12.5px;
    background: var(--bg-primary, #08080c); padding: 1px 5px; border-radius: 4px;
  }
  .gc-msg-assistant .gc-msg-content :global(pre) {
    background: var(--bg-primary, #08080c); border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px; padding: 12px; overflow-x: auto; margin: 8px 0;
  }
  .gc-msg-assistant .gc-msg-content :global(pre code) { background: none; padding: 0; }
  .gc-msg-assistant .gc-msg-content :global(strong) { color: var(--text-primary, #fff); }
  .gc-msg-assistant .gc-msg-content :global(a) { color: var(--accent-primary, #4a9); }
  .gc-msg-assistant .gc-msg-content :global(blockquote) {
    margin: 8px 0; padding: 4px 12px; border-left: 3px solid var(--accent-primary, #4a9); color: var(--text-muted, #999);
  }

  .gc-cursor { animation: blink 0.8s infinite; color: var(--accent-primary, #4a9); }
  @keyframes blink { 0%, 100% { opacity: 1; } 50% { opacity: 0; } }

  .gc-sig { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 6px; }
  .gc-sig-item {
    font-size: 10px; font-family: 'JetBrains Mono', monospace; color: var(--text-disabled, #777);
    background: var(--bg-secondary, #0d0d12); border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 4px; padding: 2px 7px;
  }

  .gc-refine-row { align-self: flex-start; }
  .gc-refine {
    padding: 6px 12px; border-radius: 999px; cursor: pointer; font-size: 11px;
    background: var(--bg-tertiary, #1a1a24); border: 1px dashed var(--border-secondary, #333);
    color: var(--text-muted, #888);
  }
  .gc-refine:hover { border-color: var(--accent-primary, #4a9); color: var(--accent-primary, #4a9); border-style: solid; }

  .gc-error {
    padding: 8px 20px; background: rgba(244, 68, 68, 0.08);
    color: var(--accent-error, #f44); font-size: 12px; border-top: 1px solid rgba(244, 68, 68, 0.25);
  }

  /* Input */
  .gc-input-area {
    display: flex; align-items: flex-end; padding: 14px 20px; gap: 10px;
    background: var(--bg-secondary, #0d0d12); border-top: 1px solid var(--border-primary, #1a1a24);
  }
  .gc-input-area textarea {
    flex: 1; padding: 12px 16px; background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-secondary, #333); border-radius: 12px;
    color: var(--text-primary, #fff); font-size: 14px;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    resize: none; min-height: 20px; max-height: 160px; line-height: 1.4;
  }
  .gc-input-area textarea:focus { outline: none; border-color: var(--accent-primary, #4a9); }
  .gc-input-area textarea:disabled { opacity: 0.5; }
  .gc-send {
    width: 38px; height: 38px; border-radius: 50%; border: none;
    background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c);
    font-size: 18px; font-weight: 700; cursor: pointer;
    display: flex; align-items: center; justify-content: center; flex-shrink: 0;
  }
  .gc-send:hover:not(:disabled) { opacity: 0.85; }
  .gc-send:disabled { background: var(--bg-tertiary, #1a1a24); color: var(--text-disabled, #666); cursor: default; }
</style>
