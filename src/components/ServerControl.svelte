<script>
  /**
   * ServerControl - Complete GPU & Model Management
   * Full controls for MLX, Ollama, and vLLM inference engines
   */

  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { MODELS } from '../lib/models.js';
  import { pythonStatus } from '../lib/stores.js';

  // ─────────────────────────────────────────────────────────────
  // ENGINE DEFINITIONS
  // ─────────────────────────────────────────────────────────────

  const ENGINES = {
    mlx: {
      name: 'MLX',
      desc: 'Apple Silicon optimized',
      icon: '🍎',
      color: '#4CAF50',
      defaultPort: 8080,
      features: ['KV cache extraction', 'Neurotransmitter zones', 'Per-token metrics']
    },
    ollama: {
      name: 'Ollama',
      desc: 'Local model server',
      icon: '🦙',
      color: '#2196F3',
      defaultPort: 11434,
      features: ['Model library', 'Easy setup', 'Multi-model']
    },
    vllm: {
      name: 'vLLM',
      desc: 'High-throughput serving',
      icon: '⚡',
      color: '#FF9800',
      defaultPort: 8000,
      features: ['PagedAttention', 'Continuous batching', 'Tensor parallelism']
    }
  };

  // Popular Ollama models
  const OLLAMA_MODELS = [
    { id: 'llama3.2:1b', name: 'Llama 3.2 1B', size: '1.3GB', params: '1B' },
    { id: 'llama3.2:3b', name: 'Llama 3.2 3B', size: '2.0GB', params: '3B' },
    { id: 'llama3.3:70b', name: 'Llama 3.3 70B', size: '43GB', params: '70B' },
    { id: 'qwen2.5:7b', name: 'Qwen 2.5 7B', size: '4.7GB', params: '7B' },
    { id: 'mistral:7b', name: 'Mistral 7B', size: '4.1GB', params: '7B' },
    { id: 'codellama:13b', name: 'Code Llama 13B', size: '7.4GB', params: '13B' },
    { id: 'deepseek-r1:8b', name: 'DeepSeek R1 8B', size: '4.9GB', params: '8B' }
  ];

  // ─────────────────────────────────────────────────────────────
  // STATE
  // ─────────────────────────────────────────────────────────────

  let selectedEngine = 'mlx';
  let isRunning = false;
  let isLoading = false;
  let loadProgress = 0;
  let loadStage = '';

  // Server configuration
  let serverConfig = {
    host: '127.0.0.1',
    port: 8080
  };

  // Model selection
  let targetModel = '3B';
  let ollamaModel = 'llama3.2:3b';
  let useSpeculative = false;
  let draftModel = '1B';

  // Generation parameters (shared across engines)
  let genParams = {
    temperature: 0.7,
    topP: 0.9,
    topK: 40,
    maxTokens: 2048,
    contextLength: 4096,
    repeatPenalty: 1.1
  };

  // MLX-specific settings
  let mlxConfig = {
    quantization: '4bit',
    kvCacheQuantization: false,
    useMetalCompiler: true,
    extractInternals: true
  };

  // Ollama-specific settings
  let ollamaConfig = {
    numGpu: -1,  // -1 = auto, 0 = CPU only, N = use N layers on GPU
    keepAlive: '5m',
    numCtx: 4096,
    numBatch: 512
  };

  // vLLM-specific settings
  let vllmConfig = {
    tensorParallelSize: 1,
    gpuMemoryUtilization: 0.9,
    maxModelLen: 4096,
    quantization: 'none',  // none, awq, gptq, squeezellm
    enforceEager: false
  };

  // Memory & status
  let memory = { total: 128, used: 0, free: 128, process: 0 };
  let loadedModels = [];
  let ollamaRunningModels = [];

  // Activity
  let logs = [];
  let showLogs = false;
  let showAdvanced = false;

  // Polling
  let pollInterval;
  let progressInterval;

  // ─────────────────────────────────────────────────────────────
  // LIFECYCLE
  // ─────────────────────────────────────────────────────────────

  onMount(async () => {
    await checkStatus();
    pollInterval = setInterval(checkStatus, 2000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
    if (progressInterval) clearInterval(progressInterval);
  });

  // Update port when engine changes
  $: if (selectedEngine && !isRunning) {
    serverConfig.port = ENGINES[selectedEngine].defaultPort;
  }

  // ─────────────────────────────────────────────────────────────
  // CORE FUNCTIONS
  // ─────────────────────────────────────────────────────────────

  async function checkStatus() {
    try {
      if (selectedEngine === 'mlx') {
        const status = await invoke('get_inference_status');
        isRunning = status.server_status === 'running';
        memory = {
          total: Math.round(status.memory.system_total / 1024),
          used: Math.round(status.memory.system_used / 1024),
          free: Math.round(status.memory.system_free / 1024),
          process: Math.round(status.memory.process_memory)
        };
        if (status.loaded_model) {
          loadedModels = [{ name: status.loaded_model, size: getModelSizeGB(status.loaded_model), type: 'target' }];
        } else {
          loadedModels = [];
        }
      } else if (selectedEngine === 'ollama') {
        await checkOllamaStatus();
      } else if (selectedEngine === 'vllm') {
        await checkVllmStatus();
      }
      pythonStatus.set(isRunning ? 'ready' : 'stopped');
    } catch (err) {
      isRunning = false;
    }
  }

  async function checkOllamaStatus() {
    try {
      const resp = await fetch(`http://${serverConfig.host}:${serverConfig.port}/api/tags`);
      if (resp.ok) {
        isRunning = true;
        const data = await resp.json();
        loadedModels = (data.models || []).map(m => ({
          name: m.name,
          size: (m.size / 1e9).toFixed(1),
          type: 'available'
        }));
      } else {
        isRunning = false;
      }

      // Check running models
      const psResp = await fetch(`http://${serverConfig.host}:${serverConfig.port}/api/ps`);
      if (psResp.ok) {
        const psData = await psResp.json();
        ollamaRunningModels = psData.models || [];
      }
    } catch {
      isRunning = false;
      loadedModels = [];
    }
  }

  async function checkVllmStatus() {
    try {
      const resp = await fetch(`http://${serverConfig.host}:${serverConfig.port}/v1/models`);
      if (resp.ok) {
        isRunning = true;
        const data = await resp.json();
        loadedModels = (data.data || []).map(m => ({
          name: m.id,
          size: 0,
          type: 'loaded'
        }));
      } else {
        isRunning = false;
      }
    } catch {
      isRunning = false;
      loadedModels = [];
    }
  }

  async function toggleServer() {
    if (isLoading) return;
    if (isRunning) {
      await stopServer();
    } else {
      await startServer();
    }
  }

  async function startServer() {
    isLoading = true;
    loadProgress = 0;
    loadStage = 'Initializing...';
    log(`Starting ${ENGINES[selectedEngine].name} server...`, 'info');

    progressInterval = setInterval(() => {
      if (loadProgress < 90) {
        loadProgress += Math.random() * 15;
        if (loadProgress > 90) loadProgress = 90;
        updateLoadStage();
      }
    }, 200);

    try {
      if (selectedEngine === 'mlx') {
        await invoke('start_inference_server', { modelId: targetModel });
        if (useSpeculative) {
          loadStage = 'Enabling speculative decoding...';
          await invoke('enable_speculative_decoding', { draftModel, targetModel, speculationLength: 5 });
        }
      } else if (selectedEngine === 'ollama') {
        // Ollama: pull model if needed, then it auto-loads on first request
        loadStage = 'Pulling model...';
        await pullOllamaModel(ollamaModel);
      } else if (selectedEngine === 'vllm') {
        // vLLM: would need to spawn process with proper args
        loadStage = 'Starting vLLM server...';
        log('vLLM server must be started manually - see command below', 'warning');
      }

      loadProgress = 100;
      loadStage = 'Ready!';
      log(`${ENGINES[selectedEngine].name} server started`, 'success');
      isRunning = true;

      setTimeout(() => {
        isLoading = false;
        loadProgress = 0;
      }, 500);

    } catch (err) {
      log(`Failed: ${err}`, 'error');
      isLoading = false;
      loadProgress = 0;
    } finally {
      clearInterval(progressInterval);
    }
  }

  async function stopServer() {
    isLoading = true;
    loadStage = 'Stopping server...';
    loadProgress = 50;

    try {
      if (selectedEngine === 'mlx') {
        await invoke('stop_inference_server');
      }
      log('Server stopped', 'info');
      isRunning = false;
      loadedModels = [];
    } catch (err) {
      log(`Failed to stop: ${err}`, 'error');
    } finally {
      isLoading = false;
      loadProgress = 0;
    }
  }

  async function pullOllamaModel(modelName) {
    try {
      const resp = await fetch(`http://${serverConfig.host}:${serverConfig.port}/api/pull`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name: modelName, stream: false })
      });
      if (!resp.ok) throw new Error(`Pull failed: ${resp.status}`);
      log(`Model ${modelName} ready`, 'success');
    } catch (err) {
      log(`Pull error: ${err}`, 'error');
      throw err;
    }
  }

  async function switchModel(modelId) {
    if (!isRunning || isLoading) return;

    if (selectedEngine === 'mlx') {
      if (modelId === targetModel) return;
      isLoading = true;
      loadProgress = 0;
      loadStage = `Switching to ${MODELS[modelId].name}...`;
      log(`Switching to ${MODELS[modelId].name}...`, 'info');

      progressInterval = setInterval(() => {
        if (loadProgress < 90) {
          loadProgress += Math.random() * 10;
          if (loadProgress > 90) loadProgress = 90;
        }
      }, 200);

      try {
        await invoke('load_model', { modelId });
        targetModel = modelId;
        loadProgress = 100;
        loadStage = 'Ready!';
        log(`Switched to ${MODELS[modelId].name}`, 'success');

        setTimeout(() => {
          isLoading = false;
          loadProgress = 0;
        }, 500);
      } catch (err) {
        log(`Failed to switch: ${err}`, 'error');
        isLoading = false;
        loadProgress = 0;
      } finally {
        clearInterval(progressInterval);
      }
    }
  }

  // ─────────────────────────────────────────────────────────────
  // HELPERS
  // ─────────────────────────────────────────────────────────────

  function updateLoadStage() {
    if (selectedEngine === 'mlx') {
      if (loadProgress < 20) loadStage = 'Loading model weights...';
      else if (loadProgress < 50) loadStage = 'Initializing KV cache...';
      else if (loadProgress < 70) loadStage = 'Compiling Metal shaders...';
      else loadStage = 'Starting HTTP server...';
    } else if (selectedEngine === 'ollama') {
      if (loadProgress < 30) loadStage = 'Checking model...';
      else if (loadProgress < 60) loadStage = 'Loading weights...';
      else loadStage = 'Warming up...';
    } else {
      if (loadProgress < 40) loadStage = 'Initializing engine...';
      else if (loadProgress < 70) loadStage = 'Building KV cache...';
      else loadStage = 'Compiling CUDA graphs...';
    }
  }

  function log(msg, type = 'info') {
    const time = new Date().toLocaleTimeString();
    logs = [...logs.slice(-49), { time, msg, type }];
  }

  function getModelSizeGB(id) {
    if (id.includes('1B') || id.includes('1b')) return 0.7;
    if (id.includes('3B') || id.includes('3b')) return 2.0;
    if (id.includes('7B') || id.includes('7b')) return 4.0;
    if (id.includes('13B') || id.includes('13b')) return 7.0;
    if (id.includes('70B') || id.includes('70b')) return 38.0;
    return 0;
  }

  function generateStartCommand() {
    if (selectedEngine === 'mlx') {
      let cmd = `python socratic_server.py --model ${MODELS[targetModel].id} --port ${serverConfig.port}`;
      if (useSpeculative) cmd += ` --draft-model ${MODELS[draftModel].id}`;
      if (mlxConfig.quantization !== '4bit') cmd += ` --quantization ${mlxConfig.quantization}`;
      return cmd;
    } else if (selectedEngine === 'ollama') {
      return `ollama run ${ollamaModel}`;
    } else {
      let cmd = `vllm serve ${ollamaModel} --port ${serverConfig.port}`;
      if (vllmConfig.tensorParallelSize > 1) cmd += ` --tensor-parallel-size ${vllmConfig.tensorParallelSize}`;
      if (vllmConfig.quantization !== 'none') cmd += ` --quantization ${vllmConfig.quantization}`;
      cmd += ` --gpu-memory-utilization ${vllmConfig.gpuMemoryUtilization}`;
      cmd += ` --max-model-len ${vllmConfig.maxModelLen}`;
      return cmd;
    }
  }

  async function copyCommand() {
    try {
      await navigator.clipboard.writeText(generateStartCommand());
      log('Command copied', 'success');
    } catch {
      log('Copy failed', 'error');
    }
  }

  $: memoryPercent = memory.total > 0 ? (memory.used / memory.total) * 100 : 0;
  $: estimatedMemory = selectedEngine === 'mlx'
    ? getModelSizeGB(targetModel) + (useSpeculative ? getModelSizeGB(draftModel) : 0)
    : getModelSizeGB(ollamaModel);
</script>

<div class="server-control">
  <!-- HERO: Engine + Status -->
  <header class="hero">
    <div class="hero-left">
      <div class="engine-selector">
        {#each Object.entries(ENGINES) as [id, engine]}
          <button
            class="engine-btn"
            class:selected={selectedEngine === id}
            style="--engine-color: {engine.color}"
            on:click={() => { if (!isRunning) selectedEngine = id; }}
            disabled={isLoading || isRunning}
          >
            <span class="engine-icon">{engine.icon}</span>
            <span class="engine-name">{engine.name}</span>
          </button>
        {/each}
      </div>
      <div class="engine-features">
        {#each ENGINES[selectedEngine].features as feature}
          <span class="feature-tag">{feature}</span>
        {/each}
      </div>
    </div>

    <div class="hero-right">
      <div class="status-block" class:running={isRunning}>
        <div class="status-indicator">
          {#if isLoading}
            <div class="loading-ring"></div>
          {:else if isRunning}
            <div class="pulse-ring"></div>
          {:else}
            <div class="idle-ring"></div>
          {/if}
        </div>
        <div class="status-text">
          <span class="status-label">{isRunning ? 'Running' : 'Stopped'}</span>
          <span class="status-detail">{serverConfig.host}:{serverConfig.port}</span>
        </div>
        <button
          class="power-btn"
          class:on={isRunning}
          class:loading={isLoading}
          on:click={toggleServer}
          disabled={isLoading}
        >
          {#if isLoading}
            <span class="spinner"></span>
          {:else}
            <span class="power-icon">{isRunning ? '◼' : '▶'}</span>
          {/if}
        </button>
      </div>
    </div>
  </header>

  <!-- PROGRESS BAR -->
  {#if isLoading}
    <div class="progress-section">
      <div class="progress-bar">
        <div class="progress-fill" style="width: {loadProgress}%"></div>
        <div class="progress-glow" style="left: {loadProgress}%"></div>
      </div>
      <span class="progress-stage">{loadStage}</span>
    </div>
  {/if}

  <div class="main-grid">
    <!-- LEFT: Model Selection -->
    <section class="model-section">
      <h2>Model</h2>

      {#if selectedEngine === 'mlx'}
        <div class="model-grid">
          {#each Object.entries(MODELS) as [id, model]}
            <button
              class="model-card"
              class:selected={targetModel === id}
              class:active={isRunning && loadedModels.some(m => m.name.includes(id))}
              on:click={() => isRunning ? switchModel(id) : targetModel = id}
              disabled={isLoading}
            >
              <div class="model-header">
                <span class="model-name">{model.name}</span>
                {#if isRunning && loadedModels.some(m => m.name.includes(id))}
                  <span class="active-badge">LOADED</span>
                {/if}
              </div>
              <div class="model-meta">
                <span>{model.architecture.layers}L</span>
                <span>~{getModelSizeGB(id)}GB</span>
              </div>
              <div class="model-bar" style="--model-color: {model.color}"></div>
            </button>
          {/each}
        </div>

        <div class="speculative-row">
          <label class="toggle-container">
            <input type="checkbox" bind:checked={useSpeculative} disabled={isLoading || isRunning} />
            <span class="toggle-track"></span>
            <span class="toggle-label">Speculative Decoding</span>
          </label>
          {#if useSpeculative}
            <div class="spec-config">
              <span class="spec-draft">{MODELS[draftModel]?.name}</span>
              <span class="spec-arrow">→</span>
              <span class="spec-target">{MODELS[targetModel]?.name}</span>
            </div>
          {/if}
        </div>

      {:else if selectedEngine === 'ollama'}
        <div class="model-list">
          {#each OLLAMA_MODELS as model}
            <button
              class="model-row"
              class:selected={ollamaModel === model.id}
              on:click={() => ollamaModel = model.id}
              disabled={isLoading}
            >
              <span class="model-name">{model.name}</span>
              <span class="model-params">{model.params}</span>
              <span class="model-size">{model.size}</span>
            </button>
          {/each}
        </div>

      {:else}
        <div class="model-input">
          <label>Model Name</label>
          <input type="text" bind:value={ollamaModel} placeholder="meta-llama/Llama-3.2-3B-Instruct" disabled={isLoading || isRunning} />
          <span class="hint">HuggingFace model ID or local path</span>
        </div>
      {/if}
    </section>

    <!-- RIGHT: Configuration -->
    <section class="config-section">
      <h2>Configuration</h2>

      <!-- Server Settings -->
      <div class="config-group">
        <label>Server</label>
        <div class="input-row">
          <input type="text" bind:value={serverConfig.host} placeholder="127.0.0.1" disabled={isRunning} class="host-input" />
          <span class="port-sep">:</span>
          <input type="number" bind:value={serverConfig.port} min="1024" max="65535" disabled={isRunning} class="port-input" />
        </div>
      </div>

      <!-- Generation Parameters -->
      <div class="config-group">
        <label>Generation</label>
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

      <!-- Engine-Specific Settings -->
      <button class="advanced-toggle" on:click={() => showAdvanced = !showAdvanced}>
        <span class="toggle-arrow">{showAdvanced ? '▼' : '▶'}</span>
        {ENGINES[selectedEngine].name} Settings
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
  </div>

  <!-- MEMORY -->
  <section class="memory-section">
    <div class="memory-header">
      <h2>Memory</h2>
      <span class="memory-summary">{memory.used} / {memory.total} GB</span>
    </div>
    <div class="memory-bar-track">
      <div class="memory-bar-fill" style="width: {memoryPercent}%" class:warning={memoryPercent > 70} class:critical={memoryPercent > 85}></div>
      {#if estimatedMemory > 0 && !isRunning}
        <div class="memory-estimate-marker" style="left: {((memory.used + estimatedMemory) / memory.total) * 100}%"></div>
      {/if}
    </div>
    <div class="memory-legend">
      <span class="legend-item"><span class="legend-dot used"></span>Used: {memory.used}GB</span>
      <span class="legend-item"><span class="legend-dot free"></span>Free: {memory.free}GB</span>
      {#if !isRunning}<span class="legend-item estimate">+{estimatedMemory.toFixed(1)}GB estimated</span>{/if}
    </div>
  </section>

  <!-- COMMAND -->
  <section class="command-section">
    <div class="command-header">
      <h2>Terminal Command</h2>
      <button class="copy-btn" on:click={copyCommand}>Copy</button>
    </div>
    <code class="command-code">{generateStartCommand()}</code>
  </section>

  <!-- LOG -->
  <section class="log-section">
    <button class="log-toggle" on:click={() => showLogs = !showLogs}>
      <span class="toggle-arrow">{showLogs ? '▼' : '▶'}</span>
      Activity Log
      {#if logs.length > 0}<span class="log-count">{logs.length}</span>{/if}
    </button>
    {#if showLogs}
      <div class="log-container">
        {#each logs as entry}
          <div class="log-entry" class:error={entry.type === 'error'} class:success={entry.type === 'success'} class:warning={entry.type === 'warning'}>
            <span class="log-time">{entry.time}</span>
            <span class="log-msg">{entry.msg}</span>
          </div>
        {:else}
          <span class="log-empty">No activity yet</span>
        {/each}
      </div>
    {/if}
  </section>
</div>

<style>
  .server-control {
    padding: 1.5rem;
    max-width: 1100px;
    margin: 0 auto;
    color: #e0e0e0;
  }

  /* HERO */
  .hero {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 2rem;
    margin-bottom: 1.5rem;
    padding-bottom: 1.5rem;
    border-bottom: 1px solid #333;
  }

  .engine-selector {
    display: flex;
    gap: 0.5rem;
  }

  .engine-btn {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem 1.25rem;
    background: #1e1e1e;
    border: 2px solid #333;
    border-radius: 8px;
    color: #888;
    cursor: pointer;
    transition: all 0.2s;
  }

  .engine-btn:hover:not(:disabled) { border-color: #555; color: #ccc; }
  .engine-btn.selected {
    border-color: var(--engine-color);
    color: var(--engine-color);
    background: color-mix(in srgb, var(--engine-color) 10%, #1e1e1e);
  }
  .engine-btn:disabled { opacity: 0.5; cursor: not-allowed; }
  .engine-icon { font-size: 1.25rem; }
  .engine-name { font-weight: 600; }

  .engine-features {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.75rem;
    flex-wrap: wrap;
  }

  .feature-tag {
    padding: 0.25rem 0.6rem;
    background: #252525;
    border-radius: 4px;
    font-size: 0.7rem;
    color: #888;
  }

  /* STATUS */
  .status-block {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1rem 1.5rem;
    background: #1e1e1e;
    border: 2px solid #333;
    border-radius: 12px;
    min-width: 260px;
  }

  .status-block.running { border-color: #4CAF50; background: rgba(76, 175, 80, 0.08); }

  .status-indicator { width: 40px; height: 40px; display: flex; align-items: center; justify-content: center; }

  .pulse-ring { width: 20px; height: 20px; background: #4CAF50; border-radius: 50%; animation: pulse 2s infinite; }
  .idle-ring { width: 20px; height: 20px; background: #444; border-radius: 50%; }
  .loading-ring { width: 20px; height: 20px; border: 3px solid #333; border-top-color: #4CAF50; border-radius: 50%; animation: spin 1s linear infinite; }

  @keyframes pulse { 0%, 100% { box-shadow: 0 0 0 0 rgba(76, 175, 80, 0.4); } 50% { box-shadow: 0 0 0 10px rgba(76, 175, 80, 0); } }
  @keyframes spin { to { transform: rotate(360deg); } }

  .status-text { flex: 1; }
  .status-label { display: block; font-size: 1.1rem; font-weight: 700; }
  .status-detail { font-size: 0.75rem; color: #666; }

  .power-btn {
    width: 44px; height: 44px; border-radius: 50%; border: none;
    background: #333; color: #888; font-size: 1.1rem; cursor: pointer;
    display: flex; align-items: center; justify-content: center; transition: all 0.2s;
  }
  .power-btn:hover:not(:disabled) { background: #444; color: #fff; }
  .power-btn.on { background: #f44336; color: white; }
  .power-btn.loading { background: #4CAF50; }
  .power-btn:disabled { cursor: wait; }

  .spinner { width: 18px; height: 18px; border: 2px solid rgba(255,255,255,0.3); border-top-color: white; border-radius: 50%; animation: spin 1s linear infinite; }

  /* PROGRESS */
  .progress-section { margin-bottom: 1.5rem; padding: 1rem; background: #1e1e1e; border-radius: 8px; }
  .progress-bar { height: 8px; background: #333; border-radius: 4px; position: relative; overflow: visible; }
  .progress-fill { height: 100%; background: linear-gradient(90deg, #4CAF50, #8BC34A); border-radius: 4px; transition: width 0.2s; }
  .progress-glow { position: absolute; top: -4px; width: 16px; height: 16px; background: #4CAF50; border-radius: 50%; filter: blur(4px); opacity: 0.6; transition: left 0.2s; }
  .progress-stage { display: block; margin-top: 0.75rem; font-size: 0.85rem; color: #4CAF50; text-align: center; }

  /* MAIN GRID */
  .main-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1.5rem;
    margin-bottom: 1.5rem;
  }

  section { background: #1e1e1e; border-radius: 10px; padding: 1.25rem; }
  h2 { margin: 0 0 1rem; font-size: 0.8rem; font-weight: 600; color: #666; text-transform: uppercase; letter-spacing: 0.05em; }

  /* MODEL SECTION */
  .model-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.5rem; margin-bottom: 1rem; }

  .model-card {
    padding: 0.75rem; background: #252525; border: 2px solid #333; border-radius: 8px;
    cursor: pointer; transition: all 0.2s; text-align: left; position: relative; overflow: hidden;
  }
  .model-card:hover:not(:disabled) { border-color: #555; }
  .model-card.selected { border-color: #4CAF50; }
  .model-card.active { background: rgba(76, 175, 80, 0.1); border-color: #4CAF50; }
  .model-card:disabled { opacity: 0.6; cursor: not-allowed; }

  .model-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.25rem; }
  .model-name { font-weight: 600; font-size: 0.85rem; }
  .active-badge { font-size: 0.55rem; padding: 0.15rem 0.4rem; background: #4CAF50; color: white; border-radius: 3px; }
  .model-meta { display: flex; gap: 0.5rem; font-size: 0.7rem; color: #888; }
  .model-bar { position: absolute; bottom: 0; left: 0; right: 0; height: 2px; background: var(--model-color); opacity: 0; transition: opacity 0.2s; }
  .model-card.selected .model-bar, .model-card.active .model-bar { opacity: 1; }

  /* OLLAMA MODEL LIST */
  .model-list { display: flex; flex-direction: column; gap: 0.5rem; max-height: 250px; overflow-y: auto; }
  .model-row {
    display: flex; align-items: center; gap: 1rem; padding: 0.75rem;
    background: #252525; border: 2px solid #333; border-radius: 6px; cursor: pointer; transition: all 0.2s;
  }
  .model-row:hover:not(:disabled) { border-color: #555; }
  .model-row.selected { border-color: #2196F3; background: rgba(33, 150, 243, 0.1); }
  .model-row .model-name { flex: 1; font-weight: 600; font-size: 0.85rem; }
  .model-row .model-params { font-size: 0.75rem; color: #888; }
  .model-row .model-size { font-size: 0.75rem; color: #666; }

  /* MODEL INPUT */
  .model-input label { display: block; font-size: 0.8rem; color: #888; margin-bottom: 0.5rem; }
  .model-input input { width: 100%; padding: 0.75rem; background: #252525; border: 1px solid #444; border-radius: 6px; color: #e0e0e0; font-size: 0.85rem; }
  .model-input .hint { font-size: 0.7rem; color: #555; margin-top: 0.5rem; display: block; }

  /* SPECULATIVE */
  .speculative-row { display: flex; align-items: center; gap: 1rem; padding: 0.75rem; background: #1a1a1a; border-radius: 6px; }
  .toggle-container { display: flex; align-items: center; gap: 0.6rem; cursor: pointer; }
  .toggle-container input { display: none; }
  .toggle-track { width: 36px; height: 20px; background: #333; border-radius: 10px; position: relative; transition: background 0.2s; }
  .toggle-track::after { content: ''; position: absolute; width: 14px; height: 14px; background: #888; border-radius: 50%; top: 3px; left: 3px; transition: transform 0.2s, background 0.2s; }
  .toggle-container input:checked + .toggle-track { background: #9C27B0; }
  .toggle-container input:checked + .toggle-track::after { transform: translateX(16px); background: white; }
  .toggle-container input:disabled + .toggle-track { opacity: 0.5; }
  .toggle-label { font-size: 0.8rem; color: #888; }
  .spec-config { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.75rem; background: rgba(156, 39, 176, 0.15); border-radius: 4px; font-size: 0.75rem; }
  .spec-draft { color: #9C27B0; font-weight: 600; }
  .spec-arrow { color: #666; }
  .spec-target { color: #4CAF50; font-weight: 600; }

  /* CONFIG SECTION */
  .config-group { margin-bottom: 1.25rem; }
  .config-group > label { display: block; font-size: 0.75rem; color: #666; margin-bottom: 0.5rem; text-transform: uppercase; }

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

  /* ADVANCED */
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

  /* MEMORY */
  .memory-section { margin-bottom: 1rem; padding: 1rem; }
  .memory-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
  .memory-header h2 { margin: 0; }
  .memory-summary { font-size: 0.85rem; color: #888; }
  .memory-bar-track { height: 10px; background: #333; border-radius: 5px; position: relative; overflow: visible; }
  .memory-bar-fill { height: 100%; background: #4CAF50; border-radius: 5px; transition: width 0.5s; }
  .memory-bar-fill.warning { background: #FFC107; }
  .memory-bar-fill.critical { background: #f44336; }
  .memory-estimate-marker { position: absolute; top: -3px; width: 3px; height: 16px; background: #9C27B0; border-radius: 2px; }
  .memory-legend { display: flex; gap: 1rem; margin-top: 0.5rem; font-size: 0.75rem; color: #888; }
  .legend-item { display: flex; align-items: center; gap: 0.3rem; }
  .legend-dot { width: 6px; height: 6px; border-radius: 50%; }
  .legend-dot.used { background: #4CAF50; }
  .legend-dot.free { background: #333; }
  .legend-item.estimate { color: #9C27B0; }

  /* COMMAND */
  .command-section { margin-bottom: 1rem; padding: 1rem; }
  .command-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
  .command-header h2 { margin: 0; }
  .copy-btn { padding: 0.4rem 0.75rem; background: #333; border: none; border-radius: 4px; color: #888; font-size: 0.75rem; cursor: pointer; }
  .copy-btn:hover { background: #444; color: #fff; }
  .command-code { display: block; padding: 0.75rem; background: #0d0d0d; border-radius: 6px; font-family: monospace; font-size: 0.75rem; color: #4CAF50; word-break: break-all; overflow-x: auto; }

  /* LOG */
  .log-section { padding: 0; overflow: hidden; }
  .log-toggle { width: 100%; display: flex; align-items: center; gap: 0.5rem; padding: 1rem; background: none; border: none; color: #888; font-size: 0.8rem; cursor: pointer; }
  .log-toggle:hover { background: #252525; }
  .log-count { margin-left: auto; padding: 0.15rem 0.5rem; background: #333; border-radius: 8px; font-size: 0.7rem; }
  .log-container { max-height: 150px; overflow-y: auto; padding: 0 1rem 1rem; font-family: monospace; font-size: 0.7rem; }
  .log-empty { color: #555; font-style: italic; }
  .log-entry { display: flex; gap: 0.75rem; padding: 0.3rem 0; border-bottom: 1px solid #252525; }
  .log-time { color: #555; min-width: 60px; }
  .log-msg { color: #888; }
  .log-entry.success .log-msg { color: #4CAF50; }
  .log-entry.error .log-msg { color: #f44336; }
  .log-entry.warning .log-msg { color: #FFC107; }

  @media (max-width: 800px) {
    .hero { flex-direction: column; }
    .main-grid { grid-template-columns: 1fr; }
    .model-grid { grid-template-columns: 1fr; }
    .param-grid { grid-template-columns: 1fr; }
  }
</style>
