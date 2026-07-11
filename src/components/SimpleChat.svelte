<script>
  // ── Simpleton — Bare-bones chat with Character System ──
  // Zero pipeline dependencies: no discourse API, no Tauri invoke, no signal extraction.
  // Just raw fetch + SSE to any OpenAI-compatible server.
  // Ported from Camel — adapted for Gemma Studio (Svelte 4, JS).

  import { onMount, onDestroy } from 'svelte';
  import { currentView } from '../lib/stores.js';
  import { CHARACTERS } from '../lib/simpleton-characters.js';

  // ── Per-character chat history ──
  let chatHistories = {};

  // ── Character state ──
  let activeCharId = 'simpleton';
  let showBio = false;
  let showFirstPerson = false;
  $: activeChar = CHARACTERS.find(c => c.id === activeCharId) || CHARACTERS[0];

  // ── Server targets ──
  // Default: local MLX on 8741 (matches Gemma Studio's inference server)
  const LOCAL_URL = 'http://localhost:8000';
  let serverTargets = [
    { label: 'Local', url: LOCAL_URL },
  ];

  // Load saved servers from localStorage (same key as Servers page fleet)
  function loadSavedServers() {
    try {
      const raw = localStorage.getItem('socratic-remote-servers');
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          return parsed.map(s => ({
            label: s.alias || s.name || s.host || s.url,
            url: s.url || `http://${s.host}:${s.port || 8000}`,
          }));
        }
      }
    } catch {}
    return [];
  }

  function refreshServerTargets() {
    const saved = loadSavedServers();
    serverTargets = [
      { label: 'Local', url: LOCAL_URL },
      ...saved,
    ];
  }

  // State
  let showInfo = false;
  let serverUrl = LOCAL_URL;
  let urlOverride = '';
  let editingUrl = false;
  let messages = [];
  let input = '';
  let streaming = false;
  let streamTokens = '';
  let error = '';
  let model = '';
  let latencyMs = null;
  let tokensReceived = 0;
  let tokPerSec = 0;
  let promptTokens = 0;
  let completionTokens = 0;
  let connectionStatus = 'unknown'; // 'unknown' | 'ok' | 'error'

  // Derived
  $: activeUrl = urlOverride || serverUrl;
  $: activeTarget = serverTargets.find(t => t.url === activeUrl) || null;
  $: charLabel = activeCharId === 'simpleton' ? 'Simpleton' : activeChar.tab;

  $: displayModel = (() => {
    if (!model) return '';
    const parts = model.split('/').filter(Boolean);
    const last = parts[parts.length - 1];
    return (last === 'current' ? parts[parts.length - 2] : last) || model;
  })();

  // ── Character switching ──
  function selectCharacter(charId) {
    if (charId === activeCharId) {
      showBio = !showBio;
      return;
    }
    if (messages.length > 0) {
      chatHistories[activeCharId] = [...messages];
    }
    activeCharId = charId;
    showBio = false;
    const saved = chatHistories[charId];
    if (saved && saved.length > 0) {
      messages = [...saved];
    } else {
      messages = [];
      const char = CHARACTERS.find(c => c.id === charId);
      if (char?.greeting) {
        messages = [{ role: 'assistant', content: char.greeting }];
      }
    }
    error = '';
    streamTokens = '';
    streaming = false;
    tokPerSec = 0;
    promptTokens = 0;
    completionTokens = 0;
    latencyMs = null;
    tokensReceived = 0;
  }

  // ── Server switching ──
  function switchServer(url) {
    urlOverride = url;
    model = '';
    connectionStatus = 'unknown';
    error = '';
    testConnection();
  }

  // ── Connection test ──
  async function testConnection() {
    error = '';
    connectionStatus = 'unknown';
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 5000);
    try {
      const res = await fetch(`${activeUrl}/v1/models`, { signal: controller.signal });
      clearTimeout(timer);
      if (!res.ok) {
        connectionStatus = 'error';
        error = `GET /v1/models returned HTTP ${res.status}`;
        return;
      }
      const data = await res.json();
      const models = data.data || data.models || [];
      if (models.length === 0) {
        connectionStatus = 'error';
        error = 'Server reachable but no models loaded';
        return;
      }
      model = models[0]?.id || models[0]?.name || '';
      connectionStatus = 'ok';
    } catch (e) {
      clearTimeout(timer);
      connectionStatus = 'error';
      if (e instanceof DOMException && e.name === 'AbortError') {
        error = 'Hang on \u2014 server is still warming up';
      } else {
        error = `Cannot reach server: ${String(e).replace('TypeError: ', '')}`;
      }
    }
  }

  // ── Send message ──
  async function send() {
    const text = input.trim();
    if (!text || streaming) return;

    error = '';
    input = '';
    messages = [...messages, { role: 'user', content: text }];

    if (!model) {
      try {
        const res = await fetch(`${activeUrl}/v1/models`, { signal: AbortSignal.timeout(5000) });
        const data = await res.json();
        const models = data.data || data.models || [];
        model = models[0]?.id || models[0]?.name || 'default';
      } catch {
        model = 'default';
      }
    }

    streaming = true;
    streamTokens = '';
    tokensReceived = 0;
    tokPerSec = 0;
    promptTokens = 0;
    completionTokens = 0;
    const t0 = performance.now();

    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 60000);

    // Build message array with system prompt pre-context
    const apiMessages = [];
    if (activeChar.systemPrompt) {
      apiMessages.push({ role: 'system', content: activeChar.systemPrompt });
    }
    for (const m of messages) {
      if (m.role !== 'system') {
        apiMessages.push({ role: m.role, content: m.content });
      }
    }

    try {
      const res = await fetch(`${activeUrl}/v1/chat/completions`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          model,
          messages: apiMessages,
          stream: true,
          max_tokens: 4096,
        }),
        signal: controller.signal,
      });

      clearTimeout(timer);

      if (!res.ok) {
        const body = await res.text().catch(() => '');
        error = `HTTP ${res.status}: ${body.slice(0, 200)}`;
        streaming = false;
        return;
      }

      const contentType = res.headers.get('content-type') || '';

      if (!contentType.includes('text/event-stream')) {
        const data = await res.json();
        const content = data.choices?.[0]?.message?.content || '';
        latencyMs = performance.now() - t0;
        tokensReceived = data.usage?.completion_tokens || (content ? 1 : 0);
        completionTokens = tokensReceived;
        promptTokens = data.usage?.prompt_tokens || 0;
        if (latencyMs > 0 && tokensReceived > 0) tokPerSec = tokensReceived / (latencyMs / 1000);
        messages = [...messages, { role: 'assistant', content }];
        connectionStatus = 'ok';
        streaming = false;
        streamTokens = '';
        return;
      }

      const reader = res.body?.getReader();
      if (!reader) {
        error = 'No response body';
        streaming = false;
        return;
      }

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
          const payload = line.slice(6).trim();
          if (payload === '[DONE]') continue;
          try {
            const chunk = JSON.parse(payload);
            const delta = chunk.choices?.[0]?.delta?.content;
            if (delta) {
              streamTokens += delta;
              tokensReceived++;
            }
            if (chunk.usage) {
              promptTokens = chunk.usage.prompt_tokens || 0;
              completionTokens = chunk.usage.completion_tokens || 0;
              const elapsed = (performance.now() - t0) / 1000;
              if (elapsed > 0 && completionTokens > 0) tokPerSec = completionTokens / elapsed;
            }
          } catch { /* partial JSON */ }
        }
      }

      latencyMs = performance.now() - t0;
      if (completionTokens === 0) completionTokens = tokensReceived;
      if (latencyMs > 0 && completionTokens > 0) tokPerSec = completionTokens / (latencyMs / 1000);
      messages = [...messages, { role: 'assistant', content: streamTokens }];
      connectionStatus = 'ok';
    } catch (e) {
      clearTimeout(timer);
      latencyMs = performance.now() - t0;
      if (e instanceof DOMException && e.name === 'AbortError') {
        error = 'Request timed out (60s)';
      } else {
        error = `Fetch error: ${String(e).replace('TypeError: ', '')}`;
      }
      if (streamTokens) {
        messages = [...messages, { role: 'assistant', content: streamTokens + '\n\n[interrupted]' }];
      }
      connectionStatus = 'error';
    } finally {
      streaming = false;
      streamTokens = '';
    }
  }

  function clear() {
    messages = [];
    chatHistories[activeCharId] = [];
    error = '';
    latencyMs = null;
    tokensReceived = 0;
    tokPerSec = 0;
    promptTokens = 0;
    completionTokens = 0;
  }

  function handleKeydown(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      send();
    }
  }

  // ── Lifecycle ──
  let retryTimer = null;
  let inputEl;
  let messagesEl;

  onMount(() => {
    refreshServerTargets();
    testConnection();
    retryTimer = setInterval(() => {
      if (connectionStatus !== 'ok') testConnection();
      else if (retryTimer) { clearInterval(retryTimer); retryTimer = null; }
    }, 5000);

    // Listen for server list changes
    window.addEventListener('storage', onStorage);
    window.addEventListener('focus', onFocus);

    // Focus input
    if (inputEl) inputEl.focus();
  });

  onDestroy(() => {
    if (retryTimer) clearInterval(retryTimer);
    window.removeEventListener('storage', onStorage);
    window.removeEventListener('focus', onFocus);
  });

  function onStorage(e) {
    if (e.key === 'socratic-remote-servers') refreshServerTargets();
  }
  function onFocus() {
    refreshServerTargets();
  }

  // Scroll to bottom on new messages
  $: if ((messages.length > 0 || streamTokens) && messagesEl) {
    // Tick to let DOM update
    setTimeout(() => messagesEl?.scrollTo({ top: messagesEl.scrollHeight, behavior: 'smooth' }), 0);
  }
</script>

<div class="simpleton">
  <!-- Character tabs -->
  <nav class="char-tabs">
    {#each CHARACTERS as char (char.id)}
      <button
        class="char-tab"
        class:active={char.id === activeCharId}
        on:click={() => selectCharacter(char.id)}
        title={char.name}
      >
        <span class="tab-emoji">{char.emoji}</span>
        <span class="tab-label">{char.tab}</span>
      </button>
    {/each}
  </nav>

  <!-- Identity panel (shown when clicking active tab) -->
  {#if showBio}
    <div class="bio-panel">
      <div class="bio-header">
        <span class="bio-emoji">{activeChar.emoji}</span>
        <span class="bio-name">{activeChar.name}</span>
        <div class="bio-tabs">
          <button class="bio-tab" class:active={!showFirstPerson} on:click={() => showFirstPerson = false}>Bio</button>
          <button class="bio-tab" class:active={showFirstPerson} on:click={() => showFirstPerson = true}>Voice</button>
        </div>
        <button class="btn-sm" on:click={() => showBio = false}>close</button>
      </div>
      <div class="bio-text">{showFirstPerson ? (activeChar.identity || activeChar.bio) : activeChar.bio}</div>
    </div>
  {/if}

  <!-- Status bar -->
  <header class="status-bar">
    <div class="status-left">
      <div class="pill"
        class:pill-ok={connectionStatus === 'ok' && !streaming}
        class:pill-gen={streaming}
        class:pill-err={connectionStatus === 'error'}
      >
        <span class="dot"></span>
        <span class="label">
          {#if streaming}Generating{:else if connectionStatus === 'ok'}Connected{:else if connectionStatus === 'error'}Offline{:else}Connecting{/if}
        </span>
      </div>
      {#if editingUrl}
        <input
          class="url-edit"
          type="text"
          bind:value={urlOverride}
          placeholder={serverUrl}
          on:keydown={(e) => { if (e.key === 'Enter') { editingUrl = false; testConnection(); } if (e.key === 'Escape') { editingUrl = false; urlOverride = ''; } }}
        />
        <button class="btn-sm" on:click={() => { editingUrl = false; testConnection(); }}>Set</button>
        <button class="btn-sm cancel" on:click={() => { editingUrl = false; urlOverride = ''; }}>Cancel</button>
      {:else}
        <div class="server-targets">
          {#each serverTargets as target}
            <button
              class="target-btn"
              class:target-active={activeUrl === target.url}
              on:click={() => switchServer(target.url)}
              title={target.url}
            >{target.label}</button>
          {/each}
        </div>
        {#if displayModel}
          <span class="model">{displayModel}</span>
        {/if}
        <button class="btn-sm" on:click={() => editingUrl = true}>URL</button>
      {/if}
      <button class="info-btn" on:click={() => showInfo = !showInfo} title="What is this?">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="14" height="14"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>
      </button>
    </div>
    <div class="status-right">
      {#if tokPerSec > 0}
        <span class="stat">{tokPerSec.toFixed(1)} tok/s</span>
      {/if}
      {#if completionTokens > 0}
        <span class="stat dim">{promptTokens}p / {completionTokens}c</span>
      {/if}
      <button class="btn-sm clear" on:click={clear} disabled={messages.length === 0 && !error}>Clear</button>
    </div>
  </header>

  <!-- Setup banner (shown when offline and not streaming) -->
  {#if connectionStatus === 'error' && !streaming}
    <div class="setup-banner">
      <div class="setup-left">
        <span class="setup-dot"></span>
        <div class="setup-text">
          <span class="setup-title">No Server Connected</span>
          <span class="setup-detail">{error || 'Start a local server or connect a remote GPU'}</span>
        </div>
      </div>
      <div class="setup-actions">
        <button class="setup-btn primary" on:click={() => currentView.set('servers')}>Servers</button>
        <button class="setup-btn" on:click={testConnection}>Retry</button>
      </div>
    </div>
  {/if}

  <!-- Error bar (shown only when connected but got a transient error) -->
  {#if error && connectionStatus === 'ok'}
    <div class="error-bar">
      <span class="error-text">{error}</span>
      <button class="btn-sm" on:click={() => error = ''}>dismiss</button>
    </div>
  {/if}

  <!-- Info bar -->
  {#if showInfo}
    <div class="info-bar">
      <span class="info-text">
        Bare-metal chat — bypasses the entire Gemma Studio pipeline.
        Direct <code>fetch()</code> to <code>{activeUrl}/v1/chat/completions</code> with SSE streaming.
        If this works but Discourse doesn't, the bug is in the pipeline.
      </span>
      <button class="btn-sm" on:click={() => showInfo = false}>got it</button>
    </div>
  {/if}

  <!-- Messages -->
  <div class="chat-view" bind:this={messagesEl}>
    {#if messages.length === 0 && !streaming}
      <div class="empty">
        <div class="empty-emoji">{activeChar.emoji}</div>
        <div class="empty-logo">{activeChar.name.toUpperCase()}</div>
      </div>
    {/if}

    {#each messages as msg, i (i)}
      <div class="message" class:user={msg.role === 'user'} class:assistant={msg.role === 'assistant'}>
        <span class="role">{msg.role === 'user' ? 'You' : charLabel}</span>
        <span class="msg-body">{msg.content}</span>
      </div>
    {/each}

    {#if streaming && streamTokens}
      <div class="message assistant generating">
        <span class="role">{charLabel}</span>
        <span class="msg-body">{streamTokens}</span>
      </div>
    {:else if streaming}
      <div class="message assistant generating">
        <span class="role">{charLabel}</span>
        <span class="thinking">
          <span class="tdot"></span>
          <span class="tdot"></span>
          <span class="tdot"></span>
        </span>
      </div>
    {/if}
  </div>

  <!-- Input -->
  <div class="input-bar">
    <textarea
      bind:this={inputEl}
      bind:value={input}
      placeholder={connectionStatus !== 'ok' && !streaming ? 'Waiting for server...' : `Message ${charLabel}...`}
      on:keydown={handleKeydown}
      disabled={streaming}
      rows="1"
    ></textarea>
    <button class="send" on:click={send} disabled={streaming || !input.trim()}>Send</button>
  </div>
</div>

<style>
  /* ── Scoped theme — uses Gemma Studio CSS vars where possible ── */
  .simpleton {
    --bg: var(--bg-primary, #1a1a1a);
    --bg-sec: var(--bg-secondary, #212121);
    --bg-surface: var(--bg-tertiary, #2a2a2a);
    --bg-elev: var(--bg-elevated, #333333);
    --bg-inp: var(--bg-input, #212121);
    --text: var(--text-primary, #e8e8e8);
    --text-sec: var(--text-secondary, #b0b0b0);
    --text-dim: var(--text-muted, #808080);
    --accent: var(--accent-primary, #4a9eff);
    --accent-hover: #6cb3ff;
    --accent-dim: #1d2230;
    --green: var(--accent-success, #4ade80);
    --green-dim: #1a2620;
    --red: var(--accent-error, #ef4444);
    --red-dim: #2a1a1a;
    --border: var(--border-secondary, #3a3a3a);
    --border-subtle: var(--border-primary, #2e2e2e);
    --user-bg: #1d2433;
    --mono: 'SF Mono', 'Fira Code', 'Consolas', 'Monaco', monospace;
    --sans: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    --radius: 4px;
    --transition: 100ms ease;

    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg);
    color: var(--text);
    font-family: var(--sans);
    font-size: 14px;
    -webkit-font-smoothing: antialiased;
    overflow: hidden;
  }

  /* ── Character tabs ── */
  .char-tabs {
    display: flex;
    gap: 0;
    padding: 0;
    background: #0a0a0e;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
    overflow-x: auto;
  }
  .char-tabs::-webkit-scrollbar { display: none; }

  .char-tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 16px;
    background: transparent;
    border: none;
    border-bottom: 2px solid transparent;
    color: var(--text-dim);
    font-family: var(--sans);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: all var(--transition);
    white-space: nowrap;
    flex-shrink: 0;
  }
  .char-tab:hover {
    color: var(--text-sec);
    background: #1e1e1e;
  }
  .char-tab.active {
    color: var(--text);
    border-bottom-color: var(--accent);
    background: var(--bg);
  }
  .tab-emoji { font-size: 14px; }
  .tab-label { letter-spacing: 0.3px; }

  /* ── Bio panel ── */
  .bio-panel {
    padding: 12px 16px;
    background: #1e1e1e;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
    max-height: 200px;
    overflow-y: auto;
  }
  .bio-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 8px;
  }
  .bio-emoji { font-size: 20px; }
  .bio-name {
    font-weight: 600;
    font-size: 14px;
    color: var(--text);
    flex: 1;
  }
  .bio-tabs {
    display: flex;
    gap: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }
  .bio-tab {
    padding: 2px 10px;
    background: transparent;
    border: none;
    color: var(--text-dim);
    font-size: 10px;
    font-weight: 500;
    cursor: pointer;
    transition: all var(--transition);
  }
  .bio-tab:not(:last-child) { border-right: 1px solid var(--border); }
  .bio-tab.active { background: var(--bg-surface); color: var(--text); }
  .bio-tab:hover:not(.active) { color: var(--text-sec); }
  .bio-text {
    font-size: 12px;
    line-height: 1.6;
    color: var(--text-sec);
    white-space: pre-wrap;
  }

  /* ── Status bar ── */
  .status-bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 16px;
    background: var(--bg);
    border-bottom: 1px solid var(--border-subtle);
    font-size: 12px;
    flex-shrink: 0;
  }
  .status-left, .status-right { display: flex; align-items: center; gap: 10px; }

  .pill {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border-radius: 20px;
    border: 1px solid var(--border);
    background: var(--bg-sec);
    transition: var(--transition);
  }
  .pill-ok { border-color: #1f3a28; background: var(--green-dim); }
  .pill-gen { border-color: #1f2a3a; background: var(--accent-dim); }
  .pill-err { border-color: #3a1f1f; background: var(--red-dim); }

  .dot {
    width: 6px; height: 6px; border-radius: 50%;
    background: var(--text-dim); flex-shrink: 0;
  }
  .pill-ok .dot { background: var(--green); }
  .pill-gen .dot { background: var(--accent); animation: pulse 1.2s ease-in-out infinite; }
  .pill-err .dot { background: var(--red); }

  .label { color: var(--text-sec); font-size: 11px; font-weight: 500; }
  .pill-ok .label { color: var(--green); }
  .pill-gen .label { color: var(--accent); }
  .pill-err .label { color: var(--red); }

  .model { color: var(--text-sec); font-family: var(--mono); font-size: 11px; }
  .stat { color: var(--text-sec); font-family: var(--mono); font-size: 11px; }
  .stat.dim { color: var(--text-dim); }

  .btn-sm {
    padding: 2px 8px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text-dim);
    font-size: 10px;
    cursor: pointer;
    transition: var(--transition);
  }
  .btn-sm:hover:not(:disabled) { color: var(--text); border-color: var(--accent); }
  .btn-sm:disabled { opacity: 0.3; cursor: default; }
  .btn-sm.cancel:hover { color: var(--red); border-color: var(--red); }
  .btn-sm.clear:hover:not(:disabled) { color: var(--red); border-color: var(--red); }

  .server-targets {
    display: flex;
    gap: 3px;
  }
  .target-btn {
    font-size: 10px;
    padding: 2px 8px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text-dim);
    cursor: pointer;
    font-weight: 500;
    transition: var(--transition);
  }
  .target-btn:hover {
    color: var(--text);
    border-color: var(--accent);
  }
  .target-btn.target-active {
    background: color-mix(in srgb, var(--accent) 15%, transparent);
    border-color: var(--accent);
    color: var(--accent);
  }

  .info-btn {
    display: flex; align-items: center; justify-content: center;
    width: 22px; height: 22px; border-radius: var(--radius);
    border: 1px solid var(--border);
    background: transparent; color: var(--text-dim);
    cursor: pointer; transition: var(--transition);
  }
  .info-btn:hover { color: var(--accent); border-color: var(--accent); }

  .url-edit {
    font-family: var(--mono); font-size: 11px;
    padding: 2px 8px; border-radius: var(--radius);
    border: 1px solid var(--accent); background: var(--bg-inp);
    color: var(--text); min-width: 180px; outline: none;
  }

  /* ── Setup banner ── */
  .setup-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 16px;
    background: var(--red-dim);
    border-bottom: 1px solid #3a2020;
    flex-shrink: 0;
  }
  .setup-left {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: 1;
    min-width: 0;
  }
  .setup-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--red);
    flex-shrink: 0;
  }
  .setup-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }
  .setup-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text);
  }
  .setup-detail {
    font-size: 11px;
    color: var(--text-dim);
    font-family: var(--mono);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .setup-actions {
    display: flex;
    gap: 6px;
    flex-shrink: 0;
  }
  .setup-btn {
    padding: 4px 12px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text-sec);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition: all var(--transition);
    white-space: nowrap;
  }
  .setup-btn:hover {
    color: var(--text);
    border-color: var(--accent);
  }
  .setup-btn.primary {
    border-color: var(--accent);
    color: var(--accent);
    background: var(--accent-dim);
  }
  .setup-btn.primary:hover {
    background: #2a3548;
  }

  /* ── Error & info bars ── */
  .error-bar {
    display: flex; align-items: center; gap: 8px;
    padding: 6px 16px;
    background: var(--red-dim);
    border-bottom: 1px solid #3a2020;
    flex-shrink: 0;
  }
  .error-text { font-family: var(--mono); font-size: 11px; color: var(--red); flex: 1; }

  .info-bar {
    display: flex; align-items: center; gap: 8px;
    padding: 6px 16px;
    background: var(--accent-dim);
    border-bottom: 1px solid #2a3040;
    flex-shrink: 0;
  }
  .info-text { font-size: 11px; color: var(--text-sec); line-height: 1.5; flex: 1; }
  .info-text code {
    font-family: var(--mono); font-size: 10px;
    padding: 1px 4px; border-radius: 3px;
    background: #1d2230; color: var(--accent);
  }

  /* ── Chat view ── */
  .chat-view {
    flex: 1; overflow-y: auto; padding: 16px;
    display: flex; flex-direction: column; gap: 8px;
    background: var(--bg);
  }
  .chat-view::-webkit-scrollbar { width: 6px; }
  .chat-view::-webkit-scrollbar-track { background: transparent; }
  .chat-view::-webkit-scrollbar-thumb { background: var(--border); border-radius: 3px; }
  .chat-view::-webkit-scrollbar-thumb:hover { background: var(--text-dim); }

  .empty {
    flex: 1; display: flex; flex-direction: column;
    align-items: center; justify-content: center; gap: 8px;
  }
  .empty-emoji { font-size: 48px; }
  .empty-logo {
    font-family: var(--mono); font-size: 28px; font-weight: 700;
    color: var(--text-dim); letter-spacing: 4px;
  }

  .message {
    padding: 10px 14px;
    border-radius: var(--radius);
    max-width: 85%;
    line-height: 1.6;
    white-space: pre-wrap;
    word-wrap: break-word;
    font-size: 14px;
  }
  .message.user {
    align-self: flex-end;
    background: var(--user-bg);
    border: 1px solid #2a3548;
  }
  .message.assistant {
    align-self: flex-start;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
  }
  .message.generating {
    border-color: #2a3548;
  }

  .role {
    display: block; font-size: 10px; font-weight: 600;
    color: var(--text-dim); text-transform: uppercase;
    letter-spacing: 0.8px; margin-bottom: 4px;
  }
  .message.user .role { color: var(--accent); }
  .msg-body { color: var(--text); }

  /* Thinking dots */
  .thinking {
    display: inline-flex; align-items: center; gap: 5px; padding: 2px 4px;
  }
  .tdot {
    width: 4px; height: 4px; border-radius: 50%;
    background: var(--text-dim);
    animation: pulse 1.4s ease-in-out infinite;
  }
  .tdot:nth-child(2) { animation-delay: 0.2s; }
  .tdot:nth-child(3) { animation-delay: 0.4s; }

  @keyframes pulse {
    0%, 80%, 100% { opacity: 0.25; transform: scale(1); }
    40% { opacity: 1; transform: scale(1.3); }
  }

  /* ── Input bar ── */
  .input-bar {
    display: flex; gap: 8px; padding: 12px 16px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg); flex-shrink: 0;
  }
  textarea {
    flex: 1; background: var(--bg-inp);
    border: 1px solid var(--border); border-radius: var(--radius);
    color: var(--text); font-family: var(--sans); font-size: 14px;
    padding: 10px 12px; resize: none; outline: none;
    min-height: 38px; max-height: 120px;
    transition: border-color var(--transition);
  }
  textarea:focus { border-color: var(--accent); }
  textarea::placeholder { color: var(--text-dim); }
  textarea:disabled { opacity: 0.4; }

  .send {
    background: var(--bg-surface); color: var(--text-sec);
    border: 1px solid var(--border); border-radius: var(--radius);
    padding: 10px 18px; font-size: 13px; font-weight: 500;
    cursor: pointer; flex-shrink: 0;
    transition: all var(--transition);
  }
  .send:hover:not(:disabled) {
    background: var(--bg-elev); color: var(--text); border-color: var(--accent);
  }
  .send:disabled { opacity: 0.3; cursor: default; }

  ::selection { background: #2a4060; }
</style>
