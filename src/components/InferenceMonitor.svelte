<script>
  import { onMount, onDestroy } from 'svelte';
  import { candleStatus, candleGenerateWithSignals, candleGetZones } from '../lib/api.js';

  // Sub-components
  import ServerHeader from './inference/ServerHeader.svelte';
  import FeaturesBanner from './inference/FeaturesBanner.svelte';
  import GenerationControls from './inference/GenerationControls.svelte';
  import GenerationResult from './inference/GenerationResult.svelte';
  import ZoneSummary from './inference/ZoneSummary.svelte';
  import TokenInternals from './inference/TokenInternals.svelte';
  import KVCacheViz from './inference/KVCacheViz.svelte';
  import ArchitectureDiagram from './inference/ArchitectureDiagram.svelte';
  import EmptyState from './inference/EmptyState.svelte';

  // Server state
  let serverStatus = 'stopped';
  let serverInfo = { model: null, draftModel: null, speculativeEnabled: false, adapterLoaded: false };

  // Generation state
  let prompt = 'What is the relationship between attention mechanisms and memory in transformer models?';
  let maxTokens = 50;
  let isGenerating = false;
  let generationMode = 'standard';
  let numDraftTokens = 4;

  // Results
  let generationResult = null;
  let tokenInternals = [];
  let zoneStats = null;
  let kvCacheData = null;

  // Fallback: try Python HTTP server if candle engine has no model loaded
  let useFallbackHttp = false;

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
      // Primary: check candle engine via Tauri invoke
      const status = await candleStatus();
      if (status.model_loaded) {
        serverStatus = 'running';
        serverInfo = {
          model: status.model_info?.model_id || 'Candle model',
          draftModel: null,
          speculativeEnabled: false,
          adapterLoaded: status.adapter_loaded || false
        };
        useFallbackHttp = false;
        return;
      }
    } catch {
      // candleStatus not available (shouldn't happen in Tauri)
    }

    // Fallback: check Python HTTP server
    try {
      const response = await fetch('http://127.0.0.1:8082/health');
      if (response.ok) {
        const data = await response.json();
        serverStatus = 'running';
        serverInfo = {
          model: data.model,
          draftModel: data.draft_model || null,
          speculativeEnabled: data.speculative_enabled || false,
          adapterLoaded: false
        };
        useFallbackHttp = true;
        return;
      }
    } catch {
      // Python server not running either
    }

    serverStatus = 'stopped';
    serverInfo = { model: null, draftModel: null, speculativeEnabled: false, adapterLoaded: false };
    useFallbackHttp = false;
  }

  async function handleGenerate(event) {
    const { prompt: p, maxTokens: mt, generationMode: gm, numDraftTokens: ndt } = event.detail;
    if (isGenerating || serverStatus !== 'running') return;

    isGenerating = true;
    generationResult = null;
    tokenInternals = [];
    zoneStats = null;
    kvCacheData = null;

    try {
      if (!useFallbackHttp) {
        // Use candle engine via Tauri invoke — no HTTP needed
        await generateWithCandle(p, mt);
      } else {
        // Fallback to Python HTTP server
        await generateWithHttp(p, mt, gm, ndt);
      }
    } catch (err) {
      console.error('Generation error:', err);
    }

    isGenerating = false;
  }

  async function generateWithCandle(p, mt) {
    const startTime = performance.now();
    const messages = [{ role: 'user', content: p }];

    const data = await candleGenerateWithSignals(messages, mt, 0.7, 0.9);
    const elapsed = (performance.now() - startTime) / 1000;

    generationResult = {
      text: data.text || '',
      tokens: data.token_count || 0,
      elapsed,
      tps: data.tokens_per_second || ((data.token_count || 0) / elapsed),
      speculative: null
    };

    if (data.token_internals) {
      tokenInternals = data.token_internals;
    }

    if (data.zone_summary) {
      zoneStats = data.zone_summary;
    }
  }

  async function generateWithHttp(p, mt, gm, ndt) {
    const endpoint = gm === 'speculative'
      ? 'http://127.0.0.1:8082/v1/speculative/completions'
      : 'http://127.0.0.1:8082/v1/chat/completions';

    const body = {
      messages: [{ role: 'user', content: p }],
      max_tokens: mt,
      return_kv_cache: true
    };

    if (gm === 'speculative') {
      body.num_draft_tokens = ndt;
    }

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

      if (data.internals) {
        tokenInternals = data.internals.tokens || [];
        zoneStats = data.internals.zone_summary || null;
      }

      if (data.kv_cache) {
        kvCacheData = data.kv_cache;
      }
    }
  }

  $: modelName = serverInfo.model?.split('/').pop() || 'Not loaded';
  $: draftModelName = serverInfo.draftModel?.split('/').pop() || null;
</script>

<div class="inference-monitor">
  <ServerHeader {serverStatus} {modelName} {draftModelName} />

  <FeaturesBanner speculativeEnabled={serverInfo.speculativeEnabled} />

  <div class="main-content">
    <section class="control-panel">
      <h2>Generation</h2>
      <GenerationControls
        bind:prompt
        bind:maxTokens
        bind:generationMode
        bind:numDraftTokens
        {isGenerating}
        {serverStatus}
        speculativeEnabled={serverInfo.speculativeEnabled}
        on:generate={handleGenerate}
      />
      <GenerationResult result={generationResult} />
    </section>

    <section class="internals-panel">
      <h2>Extracted Internal State</h2>
      {#if !generationResult}
        <EmptyState />
      {:else}
        <ZoneSummary stats={zoneStats} />
        <TokenInternals tokens={tokenInternals} />
        <KVCacheViz data={kvCacheData} />
      {/if}
    </section>
  </div>

  <ArchitectureDiagram
    {modelName}
    modelLoaded={!!serverInfo.model}
    {draftModelName}
    speculativeEnabled={serverInfo.speculativeEnabled}
    {numDraftTokens}
  />
</div>

<style>
  .inference-monitor {
    padding: 1.5rem;
    max-width: 1600px;
    margin: 0 auto;
    color: #e0e0e0;
  }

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

  .internals-panel {
    min-height: 400px;
  }

  @media (max-width: 1000px) {
    .main-content { grid-template-columns: 1fr; }
  }
</style>
