<script>
  import { onMount, onDestroy } from 'svelte';
  import { MODELS } from '../lib/models.js';

  // Server state
  let serverStatus = 'stopped';
  let serverInfo = {
    model: null,
    draftModel: null,
    speculativeEnabled: false
  };

  // Generation state
  let prompt = 'What is the relationship between attention mechanisms and memory in transformer models?';
  let maxTokens = 50;
  let isGenerating = false;
  let generationMode = 'standard'; // 'standard' or 'speculative'
  let numDraftTokens = 4;

  // Results
  let generationResult = null;
  let tokenInternals = [];
  let zoneStats = null;
  let kvCacheData = null;

  // Live streaming
  let streamingTokens = [];
  let currentEntropy = 0;
  let currentConfidence = 0;

  let pollInterval;

  onMount(() => {
    checkServerStatus();
    pollInterval = setInterval(checkServerStatus, 3000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });

  async function checkServerStatus() {
    try {
      const response = await fetch('http://127.0.0.1:8082/health');
      if (response.ok) {
        const data = await response.json();
        serverStatus = 'running';
        serverInfo = {
          model: data.model,
          draftModel: data.draft_model || null,
          speculativeEnabled: data.speculative_enabled || false
        };
      } else {
        serverStatus = 'error';
      }
    } catch (err) {
      serverStatus = 'stopped';
      serverInfo = { model: null, draftModel: null, speculativeEnabled: false };
    }
  }

  async function generate() {
    if (isGenerating || serverStatus !== 'running') return;

    isGenerating = true;
    generationResult = null;
    tokenInternals = [];
    zoneStats = null;
    kvCacheData = null;
    streamingTokens = [];

    const endpoint = generationMode === 'speculative'
      ? 'http://127.0.0.1:8082/v1/speculative/completions'
      : 'http://127.0.0.1:8082/v1/chat/completions';

    const body = {
      messages: [{ role: 'user', content: prompt }],
      max_tokens: maxTokens,
      return_kv_cache: true
    };

    if (generationMode === 'speculative') {
      body.num_draft_tokens = numDraftTokens;
    }

    try {
      const startTime = performance.now();
      const response = await fetch(endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body)
      });

      if (response.ok) {
        const data = await response.json();
        const elapsed = (performance.now() - startTime) / 1000;

        generationResult = {
          text: data.choices?.[0]?.message?.content || '',
          tokens: data.usage?.completion_tokens || 0,
          elapsed,
          tps: (data.usage?.completion_tokens || 0) / elapsed,
          speculative: data.speculative || null
        };

        // Extract internals
        if (data.internals) {
          tokenInternals = data.internals.tokens || [];
          zoneStats = data.internals.zone_summary || null;
        }

        if (data.kv_cache) {
          kvCacheData = data.kv_cache;
        }
      }
    } catch (err) {
      console.error('Generation error:', err);
    }

    isGenerating = false;
  }

  function getZoneColor(zone) {
    const colors = {
      glu: '#E91E63',
      gaba: '#3F51B5',
      ach: '#009688',
      ne: '#FF9800',
      da: '#9C27B0'
    };
    return colors[zone.toLowerCase()] || '#666';
  }

  function formatZoneName(zone) {
    const names = {
      glu: 'Glutamate',
      gaba: 'GABA',
      ach: 'Acetylcholine',
      ne: 'Norepinephrine',
      da: 'Dopamine'
    };
    return names[zone.toLowerCase()] || zone;
  }

  function getEntropyColor(entropy) {
    if (entropy < 1) return '#4CAF50';
    if (entropy < 2) return '#8BC34A';
    if (entropy < 3) return '#FFC107';
    if (entropy < 4) return '#FF9800';
    return '#f44336';
  }

  $: modelName = serverInfo.model?.split('/').pop() || 'Not loaded';
  $: draftModelName = serverInfo.draftModel?.split('/').pop() || null;
</script>

<div class="inference-monitor">
  <!-- Header with Server Status -->
  <header class="monitor-header">
    <div class="header-left">
      <h1>Socratic MLX Server</h1>
      <p class="tagline">Real-time transformer internal state extraction</p>
    </div>
    <div class="server-status-panel">
      <div class="status-row">
        <span class="status-dot" class:online={serverStatus === 'running'}></span>
        <span class="status-text">
          {#if serverStatus === 'running'}
            Connected
          {:else if serverStatus === 'error'}
            Error
          {:else}
            Offline
          {/if}
        </span>
      </div>
      {#if serverStatus === 'running'}
        <div class="model-info">
          <div class="model-row">
            <span class="model-label">Target:</span>
            <span class="model-name">{modelName}</span>
          </div>
          {#if draftModelName}
            <div class="model-row draft">
              <span class="model-label">Draft:</span>
              <span class="model-name">{draftModelName}</span>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </header>

  <!-- Server Features Banner -->
  <div class="features-banner">
    <div class="feature">
      <span class="feature-icon">🧠</span>
      <span class="feature-text">KV Cache Extraction</span>
    </div>
    <div class="feature">
      <span class="feature-icon">📊</span>
      <span class="feature-text">5-Zone Neurotransmitter Mapping</span>
    </div>
    <div class="feature">
      <span class="feature-icon">⚡</span>
      <span class="feature-text">Per-Token Entropy & Confidence</span>
    </div>
    <div class="feature">
      <span class="feature-icon">🔬</span>
      <span class="feature-text">Layer-by-Layer Analysis</span>
    </div>
    {#if serverInfo.speculativeEnabled}
      <div class="feature speculative">
        <span class="feature-icon">🚀</span>
        <span class="feature-text">Speculative Decoding</span>
      </div>
    {/if}
  </div>

  <div class="main-content">
    <!-- Left Panel: Generation Controls -->
    <section class="control-panel">
      <h2>Generation</h2>

      <div class="input-group">
        <label>Prompt</label>
        <textarea
          bind:value={prompt}
          placeholder="Enter your prompt..."
          disabled={isGenerating}
        ></textarea>
      </div>

      <div class="controls-row">
        <div class="input-group small">
          <label>Max Tokens</label>
          <input type="number" bind:value={maxTokens} min="10" max="500" disabled={isGenerating} />
        </div>

        <div class="input-group small">
          <label>Mode</label>
          <select bind:value={generationMode} disabled={isGenerating || !serverInfo.speculativeEnabled}>
            <option value="standard">Standard</option>
            <option value="speculative" disabled={!serverInfo.speculativeEnabled}>
              Speculative {serverInfo.speculativeEnabled ? '' : '(No draft model)'}
            </option>
          </select>
        </div>

        {#if generationMode === 'speculative'}
          <div class="input-group small">
            <label>Draft Tokens</label>
            <input type="range" bind:value={numDraftTokens} min="1" max="8" disabled={isGenerating} />
            <span class="range-value">{numDraftTokens}</span>
          </div>
        {/if}
      </div>

      <button
        class="generate-btn"
        on:click={generate}
        disabled={isGenerating || serverStatus !== 'running'}
      >
        {#if isGenerating}
          <span class="spinner"></span> Generating...
        {:else}
          ▶ Generate with Internal State Extraction
        {/if}
      </button>

      <!-- Generation Result -->
      {#if generationResult}
        <div class="result-panel">
          <h3>Generated Output</h3>
          <div class="result-text">{generationResult.text}</div>
          <div class="result-stats">
            <div class="stat">
              <span class="stat-value">{generationResult.tokens}</span>
              <span class="stat-label">tokens</span>
            </div>
            <div class="stat">
              <span class="stat-value">{generationResult.tps.toFixed(1)}</span>
              <span class="stat-label">tok/sec</span>
            </div>
            <div class="stat">
              <span class="stat-value">{generationResult.elapsed.toFixed(2)}s</span>
              <span class="stat-label">elapsed</span>
            </div>
            {#if generationResult.speculative}
              <div class="stat highlight">
                <span class="stat-value">{(generationResult.speculative.acceptance_rate * 100).toFixed(0)}%</span>
                <span class="stat-label">accepted</span>
              </div>
            {/if}
          </div>
        </div>
      {/if}
    </section>

    <!-- Right Panel: Internal State Visualization -->
    <section class="internals-panel">
      <h2>Extracted Internal State</h2>

      {#if !generationResult}
        <div class="empty-state">
          <div class="empty-icon">🔍</div>
          <p>Generate text to see real-time internal state extraction</p>
          <ul class="feature-list">
            <li>Per-token entropy and confidence scores</li>
            <li>Neurotransmitter zone activations (GLU, GABA, ACh, NE, DA)</li>
            <li>KV cache statistics per layer</li>
            <li>Attention pattern analysis</li>
          </ul>
        </div>
      {:else}
        <!-- Zone Summary -->
        {#if zoneStats}
          <div class="zone-summary">
            <h3>Neurotransmitter Zone Activity</h3>
            <p class="zone-description">
              Layer activations mapped to neurotransmitter-inspired processing zones
            </p>
            <div class="zone-bars">
              {#each Object.entries(zoneStats) as [zone, value]}
                <div class="zone-row">
                  <div class="zone-label" style="color: {getZoneColor(zone)}">
                    {zone.toUpperCase()}
                  </div>
                  <div class="zone-bar-container">
                    <div
                      class="zone-bar"
                      style="width: {Math.min(Math.abs(value) * 100, 100)}%; background: {getZoneColor(zone)}"
                    ></div>
                  </div>
                  <div class="zone-value">{typeof value === 'number' ? value.toFixed(3) : value}</div>
                  <div class="zone-name">{formatZoneName(zone)}</div>
                </div>
              {/each}
            </div>
          </div>
        {/if}

        <!-- Token-by-Token Internals -->
        {#if tokenInternals.length > 0}
          <div class="token-internals">
            <h3>Per-Token Analysis</h3>
            <div class="token-grid">
              {#each tokenInternals.slice(0, 20) as token, i}
                <div class="token-card">
                  <div class="token-header">
                    <span class="token-idx">#{token.token_idx}</span>
                    <span class="token-text">"{token.token_text}"</span>
                  </div>
                  <div class="token-metrics">
                    <div class="token-metric">
                      <span class="metric-label">Entropy</span>
                      <span class="metric-value" style="color: {getEntropyColor(token.entropy)}">
                        {token.entropy?.toFixed(2) || '-'}
                      </span>
                    </div>
                    <div class="token-metric">
                      <span class="metric-label">Confidence</span>
                      <span class="metric-value">{(token.confidence * 100)?.toFixed(0) || '-'}%</span>
                    </div>
                    <div class="token-metric">
                      <span class="metric-label">Perplexity</span>
                      <span class="metric-value">{token.perplexity?.toFixed(1) || '-'}</span>
                    </div>
                  </div>
                  {#if token.zone_stats}
                    <div class="token-zones">
                      {#each token.zone_stats as zone}
                        <div
                          class="mini-zone"
                          style="background: {getZoneColor(zone.zone_name)}; opacity: {0.3 + zone.mean_abs * 2}"
                          title="{zone.zone_name}: {zone.mean_abs.toFixed(3)}"
                        ></div>
                      {/each}
                    </div>
                  {/if}
                </div>
              {/each}
            </div>
            {#if tokenInternals.length > 20}
              <p class="more-tokens">+ {tokenInternals.length - 20} more tokens</p>
            {/if}
          </div>
        {/if}

        <!-- KV Cache Visualization -->
        {#if kvCacheData && kvCacheData.keys?.length > 0}
          <div class="kv-cache-viz">
            <h3>KV Cache Layer Activations</h3>
            <div class="layer-heatmap">
              {#each kvCacheData.keys[0] || [] as keyVal, layerIdx}
                <div
                  class="layer-cell"
                  style="background: rgba(33, 150, 243, {Math.min(keyVal * 2, 1)})"
                  title="Layer {layerIdx}: K={keyVal.toFixed(3)}, V={kvCacheData.values?.[0]?.[layerIdx]?.toFixed(3) || '-'}"
                >
                  <span class="layer-num">{layerIdx}</span>
                </div>
              {/each}
            </div>
            <div class="heatmap-legend">
              <span>Low activation</span>
              <div class="legend-gradient"></div>
              <span>High activation</span>
            </div>
          </div>
        {/if}
      {/if}
    </section>
  </div>

  <!-- Architecture Diagram -->
  <section class="architecture-section">
    <h2>Server Architecture</h2>
    <div class="architecture-diagram">
      <div class="arch-node input">
        <span class="node-label">Prompt</span>
      </div>
      <div class="arch-arrow">→</div>
      <div class="arch-node model">
        <span class="node-label">{modelName}</span>
        <span class="node-sublabel">{serverInfo.model ? 'Loaded' : 'Not loaded'}</span>
      </div>
      <div class="arch-arrow">→</div>
      <div class="arch-node extractor">
        <span class="node-label">InternalsExtractor</span>
        <span class="node-sublabel">token_callback</span>
      </div>
      <div class="arch-arrow">→</div>
      <div class="arch-outputs">
        <div class="arch-output">Tokens</div>
        <div class="arch-output">KV Cache Stats</div>
        <div class="arch-output">Zone Activations</div>
        <div class="arch-output">Entropy/Confidence</div>
      </div>
    </div>
    {#if serverInfo.speculativeEnabled}
      <div class="speculative-diagram">
        <div class="spec-label">Speculative Decoding Path</div>
        <div class="spec-flow">
          <div class="arch-node draft">
            <span class="node-label">{draftModelName}</span>
            <span class="node-sublabel">Draft Model</span>
          </div>
          <div class="arch-arrow">→ {numDraftTokens} tokens →</div>
          <div class="arch-node model">
            <span class="node-label">Verify</span>
          </div>
          <div class="arch-arrow">→</div>
          <div class="arch-node output">
            <span class="node-label">Accept/Reject</span>
          </div>
        </div>
      </div>
    {/if}
  </section>
</div>

<style>
  .inference-monitor {
    padding: 1.5rem;
    max-width: 1600px;
    margin: 0 auto;
    color: #e0e0e0;
  }

  .monitor-header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 1.5rem;
    padding-bottom: 1rem;
    border-bottom: 2px solid #333;
  }

  .header-left h1 {
    margin: 0;
    font-size: 1.75rem;
    font-weight: 700;
    background: linear-gradient(135deg, #4CAF50, #2196F3);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .tagline {
    margin: 0.5rem 0 0;
    color: #888;
    font-size: 0.95rem;
  }

  .server-status-panel {
    background: #1e1e1e;
    border: 1px solid #333;
    border-radius: 12px;
    padding: 1rem 1.5rem;
    min-width: 200px;
  }

  .status-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.5rem;
  }

  .status-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #666;
  }

  .status-dot.online {
    background: #4CAF50;
    box-shadow: 0 0 8px rgba(76, 175, 80, 0.5);
    animation: pulse 2s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.6; }
  }

  .status-text {
    font-weight: 600;
    font-size: 0.9rem;
  }

  .model-info {
    border-top: 1px solid #333;
    padding-top: 0.5rem;
    margin-top: 0.5rem;
  }

  .model-row {
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
    padding: 0.25rem 0;
  }

  .model-label {
    color: #888;
  }

  .model-name {
    font-weight: 600;
    color: #4CAF50;
  }

  .model-row.draft .model-name {
    color: #9C27B0;
  }

  /* Features Banner */
  .features-banner {
    display: flex;
    gap: 1rem;
    flex-wrap: wrap;
    margin-bottom: 1.5rem;
    padding: 1rem;
    background: linear-gradient(135deg, rgba(33, 150, 243, 0.1), rgba(156, 39, 176, 0.1));
    border: 1px solid #333;
    border-radius: 12px;
  }

  .feature {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    background: rgba(255, 255, 255, 0.05);
    border-radius: 20px;
    font-size: 0.85rem;
  }

  .feature.speculative {
    background: rgba(156, 39, 176, 0.2);
    border: 1px solid #9C27B0;
  }

  .feature-icon {
    font-size: 1.1rem;
  }

  /* Main Content */
  .main-content {
    display: grid;
    grid-template-columns: 1fr 1.5fr;
    gap: 1.5rem;
    margin-bottom: 2rem;
  }

  section {
    background: #1e1e1e;
    border: 1px solid #333;
    border-radius: 12px;
    padding: 1.25rem;
  }

  h2 {
    margin: 0 0 1rem;
    font-size: 1.1rem;
    font-weight: 600;
    color: #aaa;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  h3 {
    margin: 0 0 0.75rem;
    font-size: 0.95rem;
    color: #ccc;
  }

  /* Control Panel */
  .input-group {
    margin-bottom: 1rem;
  }

  .input-group label {
    display: block;
    margin-bottom: 0.5rem;
    font-size: 0.85rem;
    color: #888;
  }

  .input-group textarea {
    width: 100%;
    height: 100px;
    background: #252525;
    border: 1px solid #444;
    border-radius: 8px;
    padding: 0.75rem;
    color: #e0e0e0;
    font-family: inherit;
    resize: vertical;
  }

  .controls-row {
    display: flex;
    gap: 1rem;
    flex-wrap: wrap;
    margin-bottom: 1rem;
  }

  .input-group.small {
    flex: 1;
    min-width: 120px;
  }

  .input-group.small input,
  .input-group.small select {
    width: 100%;
    background: #252525;
    border: 1px solid #444;
    border-radius: 6px;
    padding: 0.5rem;
    color: #e0e0e0;
  }

  .range-value {
    display: inline-block;
    margin-left: 0.5rem;
    padding: 0.25rem 0.5rem;
    background: #9C27B0;
    border-radius: 4px;
    font-weight: 600;
    font-size: 0.8rem;
  }

  .generate-btn {
    width: 100%;
    padding: 1rem;
    background: linear-gradient(135deg, #4CAF50, #45a049);
    border: none;
    border-radius: 8px;
    color: white;
    font-weight: 600;
    font-size: 1rem;
    cursor: pointer;
    transition: all 0.2s;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
  }

  .generate-btn:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(76, 175, 80, 0.3);
  }

  .generate-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .spinner {
    width: 18px;
    height: 18px;
    border: 2px solid rgba(255,255,255,0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  /* Result Panel */
  .result-panel {
    margin-top: 1.5rem;
    padding: 1rem;
    background: #252525;
    border-radius: 8px;
  }

  .result-text {
    padding: 0.75rem;
    background: #1a1a1a;
    border-radius: 6px;
    font-size: 0.9rem;
    line-height: 1.6;
    margin-bottom: 1rem;
    max-height: 150px;
    overflow-y: auto;
  }

  .result-stats {
    display: flex;
    gap: 1.5rem;
  }

  .stat {
    text-align: center;
  }

  .stat-value {
    display: block;
    font-size: 1.25rem;
    font-weight: 700;
    color: #4CAF50;
  }

  .stat-label {
    font-size: 0.75rem;
    color: #888;
    text-transform: uppercase;
  }

  .stat.highlight .stat-value {
    color: #9C27B0;
  }

  /* Internals Panel */
  .internals-panel {
    min-height: 400px;
  }

  .empty-state {
    text-align: center;
    padding: 3rem 2rem;
    color: #666;
  }

  .empty-icon {
    font-size: 3rem;
    margin-bottom: 1rem;
  }

  .feature-list {
    text-align: left;
    margin: 1.5rem auto;
    max-width: 300px;
    list-style: none;
    padding: 0;
  }

  .feature-list li {
    padding: 0.5rem 0;
    padding-left: 1.5rem;
    position: relative;
  }

  .feature-list li::before {
    content: '→';
    position: absolute;
    left: 0;
    color: #4CAF50;
  }

  /* Zone Summary */
  .zone-summary {
    margin-bottom: 1.5rem;
    padding: 1rem;
    background: #252525;
    border-radius: 8px;
  }

  .zone-description {
    font-size: 0.8rem;
    color: #888;
    margin-bottom: 1rem;
  }

  .zone-row {
    display: grid;
    grid-template-columns: 50px 1fr 60px 100px;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0;
  }

  .zone-label {
    font-weight: 700;
    font-size: 0.8rem;
  }

  .zone-bar-container {
    height: 12px;
    background: #333;
    border-radius: 6px;
    overflow: hidden;
  }

  .zone-bar {
    height: 100%;
    border-radius: 6px;
    transition: width 0.3s;
  }

  .zone-value {
    font-size: 0.8rem;
    font-family: monospace;
    color: #aaa;
    text-align: right;
  }

  .zone-name {
    font-size: 0.75rem;
    color: #666;
  }

  /* Token Internals */
  .token-internals {
    margin-bottom: 1.5rem;
  }

  .token-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 0.75rem;
  }

  .token-card {
    background: #252525;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 0.75rem;
  }

  .token-header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 0.5rem;
    padding-bottom: 0.5rem;
    border-bottom: 1px solid #333;
  }

  .token-idx {
    font-size: 0.7rem;
    color: #666;
  }

  .token-text {
    font-size: 0.85rem;
    font-weight: 600;
    color: #e0e0e0;
    max-width: 80px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .token-metrics {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .token-metric {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
  }

  .metric-label {
    color: #888;
  }

  .metric-value {
    font-weight: 600;
  }

  .token-zones {
    display: flex;
    gap: 2px;
    margin-top: 0.5rem;
    padding-top: 0.5rem;
    border-top: 1px solid #333;
  }

  .mini-zone {
    flex: 1;
    height: 6px;
    border-radius: 2px;
  }

  .more-tokens {
    text-align: center;
    color: #666;
    font-size: 0.85rem;
    margin-top: 1rem;
  }

  /* KV Cache Viz */
  .kv-cache-viz {
    padding: 1rem;
    background: #252525;
    border-radius: 8px;
  }

  .layer-heatmap {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .layer-cell {
    width: 32px;
    height: 32px;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.7rem;
    color: white;
    cursor: default;
  }

  .layer-num {
    opacity: 0.8;
  }

  .heatmap-legend {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    margin-top: 1rem;
    font-size: 0.75rem;
    color: #888;
  }

  .legend-gradient {
    width: 100px;
    height: 8px;
    background: linear-gradient(to right, rgba(33, 150, 243, 0.1), rgba(33, 150, 243, 1));
    border-radius: 4px;
  }

  /* Architecture Section */
  .architecture-section {
    background: #1e1e1e;
    border: 1px solid #333;
    border-radius: 12px;
    padding: 1.5rem;
  }

  .architecture-diagram {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 1rem;
    flex-wrap: wrap;
    padding: 1.5rem;
    background: #252525;
    border-radius: 8px;
    margin-bottom: 1rem;
  }

  .arch-node {
    padding: 1rem 1.5rem;
    border-radius: 8px;
    text-align: center;
  }

  .arch-node.input {
    background: #333;
    border: 1px solid #444;
  }

  .arch-node.model {
    background: linear-gradient(135deg, #1976D2, #1565C0);
    border: 1px solid #2196F3;
  }

  .arch-node.extractor {
    background: linear-gradient(135deg, #388E3C, #2E7D32);
    border: 1px solid #4CAF50;
  }

  .arch-node.draft {
    background: linear-gradient(135deg, #7B1FA2, #6A1B9A);
    border: 1px solid #9C27B0;
  }

  .arch-node.output {
    background: #333;
    border: 1px solid #4CAF50;
  }

  .node-label {
    display: block;
    font-weight: 600;
    font-size: 0.9rem;
  }

  .node-sublabel {
    display: block;
    font-size: 0.75rem;
    opacity: 0.7;
    margin-top: 0.25rem;
  }

  .arch-arrow {
    color: #666;
    font-size: 1.5rem;
  }

  .arch-outputs {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .arch-output {
    padding: 0.5rem 1rem;
    background: rgba(76, 175, 80, 0.2);
    border: 1px solid #4CAF50;
    border-radius: 6px;
    font-size: 0.8rem;
  }

  .speculative-diagram {
    padding: 1rem;
    background: rgba(156, 39, 176, 0.1);
    border: 1px solid #9C27B0;
    border-radius: 8px;
  }

  .spec-label {
    font-size: 0.85rem;
    color: #9C27B0;
    margin-bottom: 1rem;
    font-weight: 600;
  }

  .spec-flow {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 1rem;
  }

  /* Responsive */
  @media (max-width: 1000px) {
    .main-content {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 600px) {
    .features-banner {
      justify-content: center;
    }

    .controls-row {
      flex-direction: column;
    }
  }
</style>
