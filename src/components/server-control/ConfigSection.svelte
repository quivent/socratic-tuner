<script>
  export let selectedEngine = 'mlx';
  export let engines = {};
  export let serverConfig = { host: '127.0.0.1', port: 8080 };
  export let genParams = { temperature: 0.7, topP: 0.9, topK: 40, maxTokens: 2048 };
  export let mlxConfig = { quantization: '4bit', kvCacheQuantization: false, useMetalCompiler: true, extractInternals: true };
  export let ollamaConfig = { numGpu: -1, keepAlive: '5m', numCtx: 4096, numBatch: 512 };
  export let vllmConfig = { tensorParallelSize: 1, gpuMemoryUtilization: 0.9, maxModelLen: 4096, quantization: 'none', enforceEager: false };
  export let isRunning = false;

  let showAdvanced = false;
</script>

<section class="config-section">
  <h2>Configuration</h2>

  <div class="config-group">
    <span class="group-label">Server</span>
    <div class="input-row">
      <input type="text" bind:value={serverConfig.host} placeholder="127.0.0.1" disabled={isRunning} class="host-input" aria-label="Server host" />
      <span class="port-sep">:</span>
      <input type="number" bind:value={serverConfig.port} min="1024" max="65535" disabled={isRunning} class="port-input" aria-label="Server port" />
    </div>
  </div>

  <div class="config-group">
    <span class="group-label">Generation</span>
    <div class="param-grid">
      <div class="param">
        <span class="param-label">Temperature</span>
        <input type="range" min="0" max="2" step="0.1" bind:value={genParams.temperature} />
        <span class="param-value">{genParams.temperature}</span>
      </div>
      <div class="param">
        <span class="param-label">Top P</span>
        <input type="range" min="0" max="1" step="0.05" bind:value={genParams.topP} />
        <span class="param-value">{genParams.topP}</span>
      </div>
      <div class="param">
        <span class="param-label">Top K</span>
        <input type="range" min="1" max="100" step="1" bind:value={genParams.topK} />
        <span class="param-value">{genParams.topK}</span>
      </div>
      <div class="param">
        <span class="param-label">Max Tokens</span>
        <input type="range" min="256" max="8192" step="256" bind:value={genParams.maxTokens} />
        <span class="param-value">{genParams.maxTokens}</span>
      </div>
    </div>
  </div>

  <button class="advanced-toggle" on:click={() => showAdvanced = !showAdvanced}>
    <span class="toggle-arrow">{showAdvanced ? '▼' : '▶'}</span>
    {engines[selectedEngine].name} Settings
  </button>

  {#if showAdvanced}
    <div class="advanced-panel">
      {#if selectedEngine === 'mlx'}
        <div class="setting-row">
          <span>Quantization</span>
          <select bind:value={mlxConfig.quantization} disabled={isRunning}>
            <option value="4bit">4-bit</option>
            <option value="8bit">8-bit</option>
            <option value="none">None (FP16)</option>
          </select>
        </div>
        <div class="setting-row">
          <span>Extract Internals</span>
          <label class="toggle-small">
            <input type="checkbox" bind:checked={mlxConfig.extractInternals} />
            <span class="toggle-track-small"></span>
          </label>
        </div>
        <div class="setting-row">
          <span>KV Cache Quantization</span>
          <label class="toggle-small">
            <input type="checkbox" bind:checked={mlxConfig.kvCacheQuantization} />
            <span class="toggle-track-small"></span>
          </label>
        </div>

      {:else if selectedEngine === 'ollama'}
        <div class="setting-row">
          <span>GPU Layers</span>
          <input type="number" bind:value={ollamaConfig.numGpu} min="-1" max="100" class="small-input" />
          <span class="hint-inline">-1 = auto</span>
        </div>
        <div class="setting-row">
          <span>Context Length</span>
          <input type="number" bind:value={ollamaConfig.numCtx} min="512" max="131072" step="512" class="small-input" />
        </div>
        <div class="setting-row">
          <span>Batch Size</span>
          <input type="number" bind:value={ollamaConfig.numBatch} min="1" max="2048" class="small-input" />
        </div>
        <div class="setting-row">
          <span>Keep Alive</span>
          <select bind:value={ollamaConfig.keepAlive}>
            <option value="5m">5 minutes</option>
            <option value="30m">30 minutes</option>
            <option value="1h">1 hour</option>
            <option value="-1">Forever</option>
          </select>
        </div>

      {:else if selectedEngine === 'vllm'}
        <div class="setting-row">
          <span>Tensor Parallel</span>
          <input type="number" bind:value={vllmConfig.tensorParallelSize} min="1" max="8" class="small-input" />
        </div>
        <div class="setting-row">
          <span>GPU Memory %</span>
          <input type="range" min="0.5" max="0.99" step="0.01" bind:value={vllmConfig.gpuMemoryUtilization} />
          <span class="param-value">{(vllmConfig.gpuMemoryUtilization * 100).toFixed(0)}%</span>
        </div>
        <div class="setting-row">
          <span>Max Model Length</span>
          <input type="number" bind:value={vllmConfig.maxModelLen} min="512" max="131072" step="512" class="small-input" />
        </div>
        <div class="setting-row">
          <span>Quantization</span>
          <select bind:value={vllmConfig.quantization}>
            <option value="none">None</option>
            <option value="awq">AWQ</option>
            <option value="gptq">GPTQ</option>
            <option value="squeezellm">SqueezeLLM</option>
          </select>
        </div>
      {/if}
    </div>
  {/if}
</section>

<style>
  .config-section { background: #1e1e1e; border-radius: 10px; padding: 1.25rem; }
  h2 { margin: 0 0 1rem; font-size: 0.8rem; font-weight: 600; color: #666; text-transform: uppercase; letter-spacing: 0.05em; }

  .config-group { margin-bottom: 1.25rem; }
  .config-group > label, .config-group > .group-label { display: block; font-size: 0.75rem; color: #666; margin-bottom: 0.5rem; text-transform: uppercase; }

  .input-row { display: flex; align-items: center; gap: 0.25rem; }
  .host-input { flex: 1; padding: 0.6rem; background: #252525; border: 1px solid #444; border-radius: 6px; color: #e0e0e0; font-size: 0.85rem; }
  .port-sep { color: #555; }
  .port-input { width: 80px; padding: 0.6rem; background: #252525; border: 1px solid #444; border-radius: 6px; color: #e0e0e0; font-size: 0.85rem; text-align: center; }

  .param-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; }
  .param { display: flex; flex-direction: column; gap: 0.25rem; }
  .param-label { font-size: 0.7rem; color: #888; }
  .param input[type="range"] { width: 100%; height: 4px; -webkit-appearance: none; background: #333; border-radius: 2px; }
  .param input[type="range"]::-webkit-slider-thumb { -webkit-appearance: none; width: 12px; height: 12px; background: #4CAF50; border-radius: 50%; cursor: pointer; }
  .param-value { font-size: 0.7rem; color: #4CAF50; font-weight: 600; text-align: right; }

  .advanced-toggle { width: 100%; display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem; background: #252525; border: none; border-radius: 6px; color: #888; font-size: 0.8rem; cursor: pointer; }
  .advanced-toggle:hover { background: #2a2a2a; }
  .toggle-arrow { font-size: 0.65rem; color: #555; }

  .advanced-panel { margin-top: 0.75rem; padding: 0.75rem; background: #1a1a1a; border-radius: 6px; }
  .setting-row { display: flex; align-items: center; gap: 1rem; padding: 0.5rem 0; border-bottom: 1px solid #252525; }
  .setting-row:last-child { border-bottom: none; }
  .setting-row > span:first-child { flex: 1; font-size: 0.8rem; color: #888; }
  .setting-row select { padding: 0.4rem 0.6rem; background: #252525; border: 1px solid #444; border-radius: 4px; color: #e0e0e0; font-size: 0.8rem; }
  .setting-row .small-input { width: 80px; padding: 0.4rem; background: #252525; border: 1px solid #444; border-radius: 4px; color: #e0e0e0; font-size: 0.8rem; text-align: center; }
  .hint-inline { font-size: 0.65rem; color: #555; }

  .toggle-small { display: flex; align-items: center; cursor: pointer; }
  .toggle-small input { display: none; }
  .toggle-track-small { width: 28px; height: 16px; background: #333; border-radius: 8px; position: relative; transition: background 0.2s; }
  .toggle-track-small::after { content: ''; position: absolute; width: 12px; height: 12px; background: #888; border-radius: 50%; top: 2px; left: 2px; transition: transform 0.2s; }
  .toggle-small input:checked + .toggle-track-small { background: #4CAF50; }
  .toggle-small input:checked + .toggle-track-small::after { transform: translateX(12px); background: white; }

  @media (max-width: 800px) {
    .param-grid { grid-template-columns: 1fr; }
  }
</style>
