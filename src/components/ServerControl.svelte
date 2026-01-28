<script>
  /**
   * ServerControl - Complete GPU & Model Management
   * Composed of focused sub-components for maintainability.
   */

  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { MODELS } from '../lib/models.js';
  import { pythonStatus } from '../lib/stores.js';

  // Sub-components
  import EngineSelector from './server-control/EngineSelector.svelte';
  import ServerStatusBlock from './server-control/ServerStatusBlock.svelte';
  import ProgressBar from './server-control/ProgressBar.svelte';
  import ModelSection from './server-control/ModelSection.svelte';
  import ConfigSection from './server-control/ConfigSection.svelte';
  import MemoryBar from './server-control/MemoryBar.svelte';
  import CommandDisplay from './server-control/CommandDisplay.svelte';
  import ActivityLog from './server-control/ActivityLog.svelte';

  // Engine definitions
  const MLX_BACKENDS = {
    eigen: { id: 'eigen', name: 'Eigen', desc: 'Fast inference', port: 8000, features: ['Speculative decoding', '1.5x faster', 'Simple CLI'], supportsTraining: false },
    socratic: { id: 'socratic', name: 'Socratic', desc: 'Research features', port: 8080, features: ['Fine-tuning', 'Steering vectors', 'KV cache', 'Embeddings'], supportsTraining: true }
  };

  const ENGINES = {
    mlx: { name: 'MLX', desc: 'Apple Silicon optimized', icon: '🍎', color: '#4CAF50', defaultPort: 8080, features: ['KV cache extraction', 'NT zones', 'Per-token metrics'], backends: MLX_BACKENDS },
    ollama: { name: 'Ollama', desc: 'Local model server', icon: '🦙', color: '#2196F3', defaultPort: 11434, features: ['Model library', 'Easy setup', 'Multi-model'] },
    vllm: { name: 'vLLM', desc: 'High-throughput', icon: '⚡', color: '#FF9800', defaultPort: 8000, features: ['PagedAttention', 'Continuous batching', 'Tensor parallelism'] }
  };

  const OLLAMA_MODELS = [
    { id: 'llama3.2:1b', name: 'Llama 3.2 1B', size: '1.3GB', params: '1B' },
    { id: 'llama3.2:3b', name: 'Llama 3.2 3B', size: '2.0GB', params: '3B' },
    { id: 'llama3.3:70b', name: 'Llama 3.3 70B', size: '43GB', params: '70B' },
    { id: 'qwen2.5:7b', name: 'Qwen 2.5 7B', size: '4.7GB', params: '7B' },
    { id: 'mistral:7b', name: 'Mistral 7B', size: '4.1GB', params: '7B' },
    { id: 'codellama:13b', name: 'Code Llama 13B', size: '7.4GB', params: '13B' },
    { id: 'deepseek-r1:8b', name: 'DeepSeek R1 8B', size: '4.9GB', params: '8B' }
  ];

  // State
  let selectedEngine = 'mlx';
  let selectedMlxBackend = 'socratic';
  let isRunning = false;
  let isLoading = false;
  let loadProgress = 0;
  let loadStage = '';

  let serverConfig = { host: '127.0.0.1', port: 8080 };
  let targetModel = '3B';
  let ollamaModel = 'llama3.2:3b';
  let useSpeculative = false;
  let draftModel = '1B';

  let genParams = { temperature: 0.7, topP: 0.9, topK: 40, maxTokens: 2048, contextLength: 4096, repeatPenalty: 1.1 };
  let mlxConfig = { quantization: '4bit', kvCacheQuantization: false, useMetalCompiler: true, extractInternals: true };
  let ollamaConfig = { numGpu: -1, keepAlive: '5m', numCtx: 4096, numBatch: 512 };
  let vllmConfig = { tensorParallelSize: 1, gpuMemoryUtilization: 0.9, maxModelLen: 4096, quantization: 'none', enforceEager: false };

  let memory = { total: 128, used: 0, free: 128, process: 0, wired: 0, active: 0, inactive: 0, compressed: 0 };
  let loadedModels = [];
  let logs = [];
  let pollInterval;
  let progressInterval;

  onMount(async () => {
    await checkStatus();
    pollInterval = setInterval(checkStatus, 2000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
    if (progressInterval) clearInterval(progressInterval);
  });

  $: if (selectedEngine && !isRunning) {
    serverConfig.port = selectedEngine === 'mlx' ? MLX_BACKENDS[selectedMlxBackend].port : ENGINES[selectedEngine].defaultPort;
  }

  async function checkStatus() {
    try {
      if (selectedEngine === 'mlx') {
        const status = await invoke('get_inference_status');
        isRunning = status.server_status === 'running';
        memory = {
          total: status.memory.system_total,
          used: status.memory.system_used,
          free: status.memory.system_free,
          process: status.memory.process_memory,
          wired: status.memory.wired || 0,
          active: status.memory.active || 0,
          inactive: status.memory.inactive || 0,
          compressed: status.memory.compressed || 0,
          ml_processes: status.memory.ml_processes || []
        };
        loadedModels = status.loaded_model ? [{ name: status.loaded_model, size: getModelSizeGB(status.loaded_model), type: 'target' }] : [];
        if (status.backend) { selectedMlxBackend = status.backend; serverConfig.port = status.server_port || MLX_BACKENDS[status.backend].port; }
        if (status.speculative_enabled !== undefined) useSpeculative = status.speculative_enabled;
      } else if (selectedEngine === 'ollama') {
        await checkOllamaStatus();
      } else if (selectedEngine === 'vllm') {
        await checkVllmStatus();
      }
      pythonStatus.set(isRunning ? 'ready' : 'stopped');
    } catch { isRunning = false; }
  }

  async function checkOllamaStatus() {
    try {
      const resp = await fetch(`http://${serverConfig.host}:${serverConfig.port}/api/tags`);
      if (resp.ok) {
        isRunning = true;
        const data = await resp.json();
        loadedModels = (data.models || []).map(m => ({ name: m.name, size: (m.size / 1e9).toFixed(1), type: 'available' }));
      } else { isRunning = false; }
    } catch { isRunning = false; loadedModels = []; }
  }

  async function checkVllmStatus() {
    try {
      const resp = await fetch(`http://${serverConfig.host}:${serverConfig.port}/v1/models`);
      if (resp.ok) {
        isRunning = true;
        const data = await resp.json();
        loadedModels = (data.data || []).map(m => ({ name: m.id, size: 0, type: 'loaded' }));
      } else { isRunning = false; }
    } catch { isRunning = false; loadedModels = []; }
  }

  async function toggleServer() {
    if (isLoading) return;
    if (isRunning) await stopServer();
    else await startServer();
  }

  async function startServer() {
    isLoading = true; loadProgress = 0; loadStage = 'Initializing...';
    log(`Starting ${ENGINES[selectedEngine].name} server...`, 'info');

    progressInterval = setInterval(() => {
      if (loadProgress < 90) { loadProgress += Math.random() * 15; if (loadProgress > 90) loadProgress = 90; updateLoadStage(); }
    }, 200);

    try {
      if (selectedEngine === 'mlx') {
        const draftModelPath = useSpeculative ? MODELS[draftModel]?.hfPath : null;
        await invoke('start_inference_server_with_options', { modelId: targetModel, backend: selectedMlxBackend, speculativeEnabled: useSpeculative, draftModel: draftModelPath });
        loadStage = `Started ${MLX_BACKENDS[selectedMlxBackend].name} backend${useSpeculative ? ' with speculative decoding' : ''}`;
      } else if (selectedEngine === 'ollama') {
        loadStage = 'Pulling model...';
        await pullOllamaModel(ollamaModel);
      } else if (selectedEngine === 'vllm') {
        loadStage = 'Starting vLLM server...';
        log('vLLM server must be started manually', 'warning');
      }
      loadProgress = 100; loadStage = 'Ready!';
      log(`${ENGINES[selectedEngine].name} server started`, 'success');
      isRunning = true;
      setTimeout(() => { isLoading = false; loadProgress = 0; }, 500);
    } catch (err) { log(`Failed: ${err}`, 'error'); isLoading = false; loadProgress = 0; }
    finally { clearInterval(progressInterval); }
  }

  async function stopServer() {
    isLoading = true; loadStage = 'Stopping server...'; loadProgress = 50;
    try {
      if (selectedEngine === 'mlx') await invoke('stop_inference_server');
      log('Server stopped', 'info'); isRunning = false; loadedModels = [];
    } catch (err) { log(`Failed to stop: ${err}`, 'error'); }
    finally { isLoading = false; loadProgress = 0; }
  }

  async function pullOllamaModel(modelName) {
    const resp = await fetch(`http://${serverConfig.host}:${serverConfig.port}/api/pull`, {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ name: modelName, stream: false })
    });
    if (!resp.ok) throw new Error(`Pull failed: ${resp.status}`);
    log(`Model ${modelName} ready`, 'success');
  }

  async function handleSwitchModel(event) {
    const { modelId } = event.detail;
    if (!isRunning || isLoading || modelId === targetModel) return;
    isLoading = true; loadProgress = 0; loadStage = `Switching to ${MODELS[modelId].name}...`;
    log(`Switching to ${MODELS[modelId].name}...`, 'info');

    progressInterval = setInterval(() => { if (loadProgress < 90) { loadProgress += Math.random() * 10; if (loadProgress > 90) loadProgress = 90; } }, 200);

    try {
      await invoke('load_model', { modelId });
      targetModel = modelId; loadProgress = 100; loadStage = 'Ready!';
      log(`Switched to ${MODELS[modelId].name}`, 'success');
      setTimeout(() => { isLoading = false; loadProgress = 0; }, 500);
    } catch (err) { log(`Failed to switch: ${err}`, 'error'); isLoading = false; loadProgress = 0; }
    finally { clearInterval(progressInterval); }
  }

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

  function log(msg, type = 'info') { logs = [...logs.slice(-49), { time: new Date().toLocaleTimeString(), msg, type }]; }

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
      cmd += ` --gpu-memory-utilization ${vllmConfig.gpuMemoryUtilization} --max-model-len ${vllmConfig.maxModelLen}`;
      return cmd;
    }
  }

  async function copyCommand() {
    try { await navigator.clipboard.writeText(generateStartCommand()); log('Command copied', 'success'); }
    catch { log('Copy failed', 'error'); }
  }

  $: estimatedMemory = selectedEngine === 'mlx' ? getModelSizeGB(targetModel) + (useSpeculative ? getModelSizeGB(draftModel) : 0) : getModelSizeGB(ollamaModel);
</script>

<div class="server-control">
  <header class="hero">
    <EngineSelector
      engines={ENGINES}
      mlxBackends={MLX_BACKENDS}
      bind:selectedEngine
      bind:selectedMlxBackend
      {isLoading}
      {isRunning}
    />
    <div class="hero-right">
      <ServerStatusBlock
        {isRunning}
        {isLoading}
        host={serverConfig.host}
        port={serverConfig.port}
        on:toggle={toggleServer}
      />
    </div>
  </header>

  {#if isLoading}
    <ProgressBar progress={loadProgress} stage={loadStage} />
  {/if}

  <div class="main-grid">
    <ModelSection
      {selectedEngine}
      models={MODELS}
      ollamaModels={OLLAMA_MODELS}
      bind:targetModel
      bind:ollamaModel
      bind:useSpeculative
      bind:draftModel
      {isRunning}
      {isLoading}
      {loadedModels}
      on:switchModel={handleSwitchModel}
    />

    <ConfigSection
      {selectedEngine}
      engines={ENGINES}
      bind:serverConfig
      bind:genParams
      bind:mlxConfig
      bind:ollamaConfig
      bind:vllmConfig
      {isRunning}
    />
  </div>

  <MemoryBar {memory} />

  <CommandDisplay command={generateStartCommand()} on:copy={copyCommand} />

  <ActivityLog {logs} />
</div>

<style>
  .server-control {
    padding: 1.5rem;
    max-width: 1100px;
    margin: 0 auto;
    color: #e0e0e0;
  }

  .hero {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 2rem;
    margin-bottom: 1.5rem;
    padding-bottom: 1.5rem;
    border-bottom: 1px solid #333;
  }

  .main-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1.5rem;
    margin-bottom: 1.5rem;
  }

  @media (max-width: 800px) {
    .hero { flex-direction: column; }
    .main-grid { grid-template-columns: 1fr; }
  }
</style>
