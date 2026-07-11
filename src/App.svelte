<script>
  /**
   * Gemma Studio - Main Application
   *
   * A desktop application for Socratic finetuning of LLMs
   * with real-time neurotransmitter signal visualization.
   */

  import { onMount, onDestroy } from 'svelte';
  import {
    currentView, activeDiscourse, activeExperiment,
    pythonStatus, notifications, totalTurns, totalDelta,
    activeAdapter, addNotification, layerDistribution
  } from './lib/stores.js';
  import { getPythonStatus, startPythonBackend, stopPythonBackend, getInferenceStatus } from './lib/api.js';
  import { MODELS, DEFAULT_MODEL } from './lib/models.js';
  import { getStatusColor } from './lib/statusColors.js';
  import { MINDS } from './lib/minds/index.js';
  import DiscourseRunner from './components/DiscourseRunner.svelte';
  import ExperimentPanel from './components/ExperimentPanel.svelte';
  import DocumentViewer from './components/DocumentViewer.svelte';
  import AdapterManager from './components/AdapterManager.svelte';
  import LayerStrip from './components/discourse-runner/LayerStrip.svelte';
  import ModelSelector from './components/ModelSelector.svelte';
  import Encyclopedia from './components/Encyclopedia.svelte';
  import TopicsExplorer from './components/TopicsExplorer.svelte';
  import PromptLibrary from './components/PromptLibrary.svelte';
  import ControlPanel from './components/ControlPanel.svelte';
  import TrainingReports from './components/TrainingReports.svelte';
  import InferenceMonitor from './components/InferenceMonitor.svelte';
  import TransformerVisuals from './components/TransformerVisuals.svelte';
  import LearningDiscourses from './components/LearningDiscourses.svelte';
  import Servers from './components/Servers.svelte';
  import Memory from './components/Memory.svelte';
  import EmergentMind from './components/EmergentMind.svelte';
  import MetacognitionPanel from './components/MetacognitionPanel.svelte';
  import BenchmarkPanel from './components/BenchmarkPanel.svelte';
  import KVCacheManager from './components/KVCacheManager.svelte';
  import Workbench from './components/Workbench.svelte';
  import TorchTuner from './components/TorchTuner.svelte';
  import SignalAtlas from './components/SignalAtlas.svelte';
  import SignalLevelsDashboard from './components/SignalLevelsDashboard.svelte';
  import SignalCascade from './components/SignalCascade.svelte';
  import PacketExplorer from './components/PacketExplorer.svelte';
  import Resources from './components/Resources.svelte';
  import SystemHealth from './components/SystemHealth.svelte';
  import Topology from './components/Topology.svelte';
  import GpuControl from './components/GpuControl.svelte';
  import SimpleChat from './components/SimpleChat.svelte';
  import GemmaStudio from './components/GemmaStudio.svelte';
  import GemmaChat from './components/GemmaChat.svelte';
  import SocraticInstrument from './components/SocraticInstrument.svelte';
  import GemmaSurgery from './components/GemmaSurgery.svelte';
  import VmMapExplorer from './components/VmMapExplorer.svelte';
  import ModelSurgery from './components/ModelSurgery.svelte';

  let sidebarCollapsed = false;
  let selectedMindForDiscourse = null;
  let selectedModel = DEFAULT_MODEL;

  // Inference server status polling
  let inferenceStatus = null;
  let inferencePoll = null;

  // Navigation organized for local-first workflow
  // Fleet/infrastructure moved to bottom - local development priority
  const views = [
    { id: 'emergent-mind', name: 'Emergent Mind', icon: '🌱', section: 'Start' },
    { id: 'discourse', name: 'Discourse', icon: '🧠', section: 'Start' },
    { id: 'system-health', name: 'Health', icon: '🩺', section: 'Start' },
    { id: 'workbench', name: 'Workbench', icon: '🔧', section: 'Run' },
    { id: 'torch-tuner', name: 'Torch Tuner', icon: '🔥', section: 'Run' },
    { id: 'gemma-studio', name: 'Gemma Studio', icon: '✦', section: 'Run' },
    { id: 'gemma-chat', name: 'Gemma', icon: '💠', section: 'Run' },
    { id: 'socratic-instrument', name: 'Instrument', icon: '⚗', section: 'Run' },
    { id: 'vmmap', name: 'Memory Scan', icon: '🧬', section: 'Run' },
    { id: 'model-surgery', name: 'Model Surgery', icon: '🩻', section: 'Run' },
    { id: 'signal-atlas', name: 'Signal Atlas', icon: '🌐', section: 'Run' },
    { id: 'packets', name: 'Packets', icon: '📦', section: 'Run' },
    { id: 'models', name: 'Gemma', icon: '💎', section: 'Resources' },
    { id: 'kv-cache', name: 'KV Cache', icon: '🗄️', section: 'Resources' },
    { id: 'control', name: 'Control', icon: '🎛️', section: 'Resources' },
    { id: 'gpu', name: 'GPU', icon: '⚡', section: 'Resources' },
    { id: 'memory', name: 'Memory', icon: '🧠', section: 'Resources' },
    { id: 'topics', name: 'Topics', icon: '💡', section: 'Resources' },
    { id: 'prompts', name: 'Prompts', icon: '📝', section: 'Resources' },
    { id: 'simpleton', name: 'Folks', icon: '👨\u200d🌾', section: 'Resources' },
    { id: 'learning', name: 'Learning', icon: '🎓', section: 'Reference' },
    { id: 'signal-levels', name: 'Signal Levels', icon: '📡', section: 'Reference' },
    { id: 'experiments', name: 'Experiments', icon: '🧪', section: 'Run' },
    { id: 'signal-cascade', name: 'Signal Cascade', icon: '🌊', section: 'Reference' },
    { id: 'documents', name: 'Documents', icon: '📄', section: 'Reference' },
    { id: 'encyclopedia', name: 'Encyclopedia', icon: '📚', section: 'Reference' },
    { id: 'topology', name: 'Topology', icon: '🏗️', section: 'Reference' },
    { id: 'visuals', name: 'Visuals', icon: '🔮', section: 'Reference' },
    { id: 'metacognition', name: 'Metacognition', icon: '🪞', section: 'Analysis' },
    { id: 'benchmarks', name: 'Benchmarks', icon: '📈', section: 'Analysis' },
    { id: 'adapters', name: 'Adapters', icon: '💾', section: 'Output' },
    { id: 'reports', name: 'Reports', icon: '📊', section: 'Output' },
    { id: 'servers', name: 'Servers', icon: '🖥️', section: 'Infrastructure' },
    { id: 'resources', name: 'Resources', icon: '📊', section: 'Infrastructure' }
  ];

  // Group views by section
  $: groupedViews = views.reduce((acc, view) => {
    if (!acc[view.section]) acc[view.section] = [];
    acc[view.section].push(view);
    return acc;
  }, {});

  // Minds summary data — surfaced in the Discourse sidebar
  const mindsTotalCount = MINDS.length;
  const mindsDomainCount = new Set(MINDS.map(m => m.domain)).size;
  const mindsPreview = MINDS.slice(0, 6);

  async function refreshInferenceStatus() {
    try {
      inferenceStatus = await getInferenceStatus();
    } catch {
      inferenceStatus = null;
    }
  }

  onMount(async () => {
    try {
      const status = await getPythonStatus();
      pythonStatus.set(status);
    } catch (e) {
      console.warn('Could not get Python status:', e);
    }
    refreshInferenceStatus();
    // polling disabled
  });

  onDestroy(() => {
    if (inferencePoll) clearInterval(inferencePoll);
  });

  $: serverRunning = inferenceStatus?.server_status === 'running';
  $: serverModel = inferenceStatus?.loaded_model || null;
  $: serverModelShort = serverModel ? 'Local - Gemma 4 31B' : null;

  async function togglePython() {
    if ($pythonStatus === 'ready' || $pythonStatus === 'starting') {
      await stopPythonBackend();
      pythonStatus.set('stopped');
    } else {
      await startPythonBackend();
      pythonStatus.set('starting');
      const interval = setInterval(async () => {
        const status = await getPythonStatus();
        pythonStatus.set(status);
        if (status === 'ready' || status === 'error') {
          clearInterval(interval);
        }
      }, 1000);
    }
  }

  // getStatusColor imported from lib/statusColors.js — uses 'css' palette for themed vars
  const appStatusColor = (s) => getStatusColor(s, 'css');

  function handleModelSelect(modelId) {
    selectedModel = modelId;
  }

  function handleTopicSelect(event) {
    // Switch to discourse when topic selected
    currentView.set('discourse');
  }

  function handlePromptUse(event) {
    // Switch to discourse when prompt used
    currentView.set('discourse');
  }

  // Global keyboard shortcuts
  function handleKeydown(event) {
    if ((event.metaKey || event.ctrlKey) && event.shiftKey && event.key === 'r') {
      event.preventDefault();
      refreshCurrentView();
    } else if ((event.metaKey || event.ctrlKey) && !event.shiftKey && event.key === 'r') {
      event.preventDefault();
      window.location.reload();
    }
  }

  // Refresh data for the current view
  async function refreshCurrentView() {
    try {
      refreshInferenceStatus();
      const status = await getPythonStatus();
      pythonStatus.set(status);
    } catch {}
    // Dispatch a custom event so child components can refresh
    window.dispatchEvent(new CustomEvent('socratic-refresh'));
    addNotification('Refreshed', 'info', 2000);
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<main class="app">
  <!-- Sidebar -->
  <aside class="sidebar" class:collapsed={sidebarCollapsed}>
    <div class="logo">
      <span class="icon">🧠</span>
      {#if !sidebarCollapsed}
        <span class="title">Gemma Studio</span>
      {/if}
    </div>

    <!-- Model indicator -->
    {#if !sidebarCollapsed}
      <div class="model-indicator" style="border-color: {serverRunning ? '#4CAF50' : MODELS[selectedModel]?.color}">
        {#if serverRunning && serverModel}
          <div class="model-row">
            <span class="model-status-dot" style="background: #4CAF50"></span>
            <span class="model-name">{serverModelShort}</span>
          </div>
        {:else if inferenceStatus?.server_status === 'starting'}
          <div class="model-row">
            <span class="model-status-dot" style="background: #fa0"></span>
            <span class="model-name">Starting...</span>
          </div>
        {:else}
          <span class="model-name">{MODELS[selectedModel]?.name}</span>
          <span class="model-layers">{MODELS[selectedModel]?.architecture.layers} layers</span>
        {/if}
      </div>
    {/if}

    <!-- Active state indicators -->
    {#if !sidebarCollapsed}
      {#if $activeDiscourse || $activeAdapter}
        <div class="active-indicators">
          {#if $activeDiscourse}
            <div class="indicator discourse-indicator" role="button" tabindex="0" on:click={() => currentView.set('discourse')} on:keydown={e => e.key === 'Enter' && currentView.set('discourse')}>
              <span class="indicator-dot discourse-dot"></span>
              <span class="indicator-text">Discourse active</span>
            </div>
          {/if}
          {#if $activeAdapter}
            <div class="indicator adapter-indicator" role="button" tabindex="0" on:click={() => currentView.set('adapters')} on:keydown={e => e.key === 'Enter' && currentView.set('adapters')}>
              <span class="indicator-dot adapter-dot"></span>
              <span class="indicator-text">{$activeAdapter.name || 'Adapter loaded'}</span>
            </div>
          {/if}
        </div>
      {/if}
    {/if}

    <nav class="nav">
      {#each Object.entries(groupedViews) as [section, sectionViews]}
        <div class="nav-section">
          {#if !sidebarCollapsed}
            <span class="section-label">{section}</span>
          {/if}
          {#each sectionViews as view}
            <button
              class="nav-item"
              class:active={$currentView === view.id}
              on:click={() => currentView.set(view.id)}
              title={view.name}
            >
              <span class="nav-icon">{view.icon}</span>
              {#if !sidebarCollapsed}
                <span class="nav-label">{view.name}</span>
              {/if}
            </button>
          {/each}
        </div>
      {/each}
    </nav>

    <div class="sidebar-footer">
      <!-- Health indicator — always visible -->
      <button
        class="health-indicator"
        class:active={$currentView === 'system-health'}
        on:click={() => currentView.set('system-health')}
        title="System Health"
      >
        <span class="health-dot" style="background: {serverRunning ? '#4CAF50' : inferenceStatus?.server_status === 'starting' ? '#fa0' : inferenceStatus?.server_status === 'error' ? '#f44' : '#666'}"></span>
        {#if !sidebarCollapsed}
          <span class="health-label">
            {serverRunning ? 'Healthy' : inferenceStatus?.server_status === 'starting' ? 'Starting' : inferenceStatus?.server_status === 'error' ? 'Error' : 'Offline'}
          </span>
        {/if}
      </button>

      <!-- Python status -->
      <div class="status-item">
        <span class="status-dot" style="background: {appStatusColor($pythonStatus)}"></span>
        {#if !sidebarCollapsed}
          <span class="status-label">Backend: {$pythonStatus}</span>
          <button class="status-btn" on:click={togglePython}>
            {$pythonStatus === 'ready' ? 'Stop' : 'Start'}
          </button>
        {/if}
      </div>

      <!-- Session stats -->
      {#if !sidebarCollapsed}
        <div class="session-stats">
          <div class="stat">
            <span class="value">{$totalTurns}</span>
            <span class="label">Turns</span>
          </div>
          <div class="stat">
            <span class="value">{$totalDelta.toFixed(4)}</span>
            <span class="label">Delta</span>
          </div>
        </div>
      {/if}

      <button class="collapse-btn" on:click={() => sidebarCollapsed = !sidebarCollapsed}>
        {sidebarCollapsed ? '>' : '<'}
      </button>
    </div>
  </aside>

  <!-- Main content area -->
  <div class="main">
    <!-- Signal monitor available in dedicated views (Signal Atlas, Workbench) -->

    <!-- Content area -->
    <div class="content full-height">
      <!-- TorchTuner: always mounted (preserves session, connection, turns) -->
      <div class="keep-alive" style="display: {$currentView === 'torch-tuner' ? 'contents' : 'none'}">
        <TorchTuner />
      </div>
      <!-- GemmaStudio: always mounted (preserves matrix state) -->
      <div class="keep-alive" style="display: {$currentView === 'gemma-studio' ? 'contents' : 'none'}">
        <GemmaStudio />
      </div>
      <!-- GemmaChat: always mounted (preserves conversation) -->
      <div class="keep-alive" style="display: {$currentView === 'gemma-chat' || $currentView === 'chat' ? 'contents' : 'none'}">
        <GemmaChat />
      </div>
      <!-- VMMap: always mounted (preserves scan state + tags) -->
      <div class="keep-alive" style="display: {$currentView === 'vmmap' ? 'contents' : 'none'}">
        <VmMapExplorer />
      </div>
      <!-- GemmaSurgery: always mounted (preserves surgery state + history) -->
      <div class="keep-alive" style="display: {$currentView === 'gemma-surgery' ? 'contents' : 'none'}">
        <GemmaSurgery />
      </div>
      <!-- ModelSurgery: consolidated Plan/Attachment/Log suite, always mounted -->
      <div class="keep-alive" style="display: {$currentView === 'model-surgery' ? 'contents' : 'none'}">
        <ModelSurgery />
      </div>
      <!-- Workbench: always mounted (preserves experiment state) -->
      <div class="keep-alive" style="display: {$currentView === 'workbench' ? 'contents' : 'none'}">
        <Workbench />
      </div>

      <!-- SignalAtlas + other views: conditional rendering (reads from stores / rarely revisited) -->
      {#if $currentView === 'signal-atlas'}
        <SignalAtlas />
      {:else if $currentView === 'socratic-instrument'}
        <SocraticInstrument />
      {:else if $currentView === 'emergent-mind'}
        <EmergentMind
          on:navigate={(e) => currentView.set(e.detail.view)}
          on:startDiscourse={(e) => {
            selectedMindForDiscourse = e.detail.mind;
            currentView.set('discourse');
          }}
        />

      {:else if $currentView === 'minds'}
        <EmergentMind
          initialTab="minds"
          on:navigate={(e) => currentView.set(e.detail.view)}
          on:startDiscourse={(e) => {
            selectedMindForDiscourse = e.detail.mind;
            currentView.set('discourse');
          }}
        />

      {:else if $currentView === 'servers'}
        <Servers />

      {:else if $currentView === 'gpu'}
        <GpuControl />

      {:else if $currentView === 'memory'}
        <Memory />

      {:else if $currentView === 'kv-cache'}
        <KVCacheManager />

      {:else if $currentView === 'control'}
        <ControlPanel
          on:openAdapters={() => currentView.set('adapters')}
          on:openExperiments={() => currentView.set('experiments')}
          on:goToServer={() => currentView.set('servers')}
          on:testAdapter={() => currentView.set('discourse')}
        />

      {:else if $currentView === 'models'}
        <ModelSelector onSelect={handleModelSelect} />

      {:else if $currentView === 'topics'}
        <TopicsExplorer on:select={handleTopicSelect} on:start={handleTopicSelect} />

      {:else if $currentView === 'prompts'}
        <PromptLibrary on:use={handlePromptUse} />

      {:else if $currentView === 'discourse'}
        <div class="layout-split">
          <div class="panel-main">
            <DiscourseRunner preselectedMind={selectedMindForDiscourse} />
          </div>
          <div class="panel-side layer-sidebar">
            <div class="minds-summary">
              <div class="minds-summary-header">
                <span class="minds-summary-icon">🧠</span>
                <span class="minds-summary-title">Minds</span>
                <span class="minds-summary-count">{mindsTotalCount}</span>
              </div>
              <div class="minds-summary-sub">{mindsDomainCount} domains available</div>
              <div class="minds-summary-list">
                {#each mindsPreview as mind}
                  <div class="minds-summary-item" title={mind.description}>
                    <span class="minds-summary-dot" style="background: {mind.color}"></span>
                    <span class="minds-summary-name">{mind.shortName}</span>
                  </div>
                {/each}
              </div>
            </div>
            {#if $layerDistribution?.percentages}
              <LayerStrip percentages={$layerDistribution.percentages} fill={true} />
            {:else}
              <div class="empty-layers">80 layers will appear after first turn</div>
            {/if}
          </div>
        </div>

      {:else if $currentView === 'simpleton'}
        <SimpleChat />

      {:else if $currentView === 'chat'}
        <SimpleChat />

      {:else if $currentView === 'experiments'}
        <ExperimentPanel />

      {:else if $currentView === 'learning'}
        <LearningDiscourses />

      {:else if $currentView === 'signal-levels'}
        <SignalLevelsDashboard />

      {:else if $currentView === 'packets'}
        <PacketExplorer />

      {:else if $currentView === 'signal-cascade'}
        <SignalCascade />

      {:else if $currentView === 'documents'}
        <DocumentViewer />

      {:else if $currentView === 'encyclopedia'}
        <Encyclopedia />

      {:else if $currentView === 'topology'}
        <Topology />

      {:else if $currentView === 'visuals'}
        <TransformerVisuals />

      {:else if $currentView === 'metacognition'}
        <MetacognitionPanel />

      {:else if $currentView === 'benchmarks'}
        <BenchmarkPanel />

      {:else if $currentView === 'adapters'}
        <AdapterManager />

      {:else if $currentView === 'resources'}
        <Resources />

      {:else if $currentView === 'system-health'}
        <SystemHealth />

      {:else if $currentView === 'reports'}
        <TrainingReports />
      {/if}
    </div>
  </div>

  <!-- Notifications -->
  <div class="notifications">
    {#each $notifications as notif (notif.id)}
      <div class="notification {notif.type}">
        {notif.message}
      </div>
    {/each}
  </div>
</main>

<style>
  :global(:root) {
    /* Background colors */
    --bg-primary: #08080c;
    --bg-secondary: #0d0d12;
    --bg-tertiary: #1a1a24;
    --bg-input: #1e1e1e;
    --bg-elevated: #252525;
    --bg-hover: rgba(255, 255, 255, 0.05);

    /* Border colors */
    --border-primary: #1a1a24;
    --border-secondary: #333;
    --border-muted: #252532;

    /* Accent colors */
    --accent-primary: #4a9;
    --accent-primary-rgb: 68, 170, 153;
    --accent-success: #4CAF50;
    --accent-success-rgb: 76, 175, 80;
    --accent-warning: #fa0;
    --accent-warning-rgb: 255, 170, 0;
    --accent-error: #f44;
    --accent-error-rgb: 244, 68, 68;
    --accent-danger: #f44336;

    /* Status colors */
    --status-ready: #4a9;
    --status-starting: #fa0;
    --status-error: #f44;
    --status-stopped: #666;
    --status-running: #4CAF50;

    /* Text colors */
    --text-primary: #fff;
    --text-secondary: #ccc;
    --text-muted: #888;
    --text-disabled: #666;

    /* Special colors */
    --engine-eigen: #FF6B00;
    --engine-socratic: #4CAF50;
  }

  :global(*) {
    box-sizing: border-box;
  }

  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    background: var(--bg-primary);
    color: var(--text-secondary);
    overflow: hidden;
  }

  .app {
    display: flex;
    height: 100vh;
    width: 100vw;
  }

  /* Sidebar */
  .sidebar {
    width: 220px;
    background: var(--bg-secondary);
    border-right: 1px solid var(--border-primary);
    display: flex;
    flex-direction: column;
    transition: width 0.2s;
  }

  .sidebar.collapsed {
    width: 60px;
  }

  .logo {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px;
    border-bottom: 1px solid var(--border-primary);
  }

  .logo .icon {
    font-size: 24px;
  }

  .logo .title {
    font-size: 14px;
    font-weight: bold;
    color: var(--text-primary);
    white-space: nowrap;
  }

  /* Model indicator */
  .model-indicator {
    margin: 12px;
    padding: 10px 12px;
    background: rgba(var(--accent-primary-rgb), 0.1);
    border-radius: 6px;
    border-left: 3px solid;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .model-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .model-status-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .model-indicator .model-name {
    font-size: 12px;
    font-weight: bold;
    color: var(--text-primary);
  }

  .model-indicator .model-layers {
    font-size: 10px;
    color: var(--text-muted);
  }

  /* Active state indicators */
  .active-indicators {
    margin: 8px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .indicator {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    border-radius: 4px;
    font-size: 10px;
    cursor: pointer;
    transition: background 0.2s;
  }

  .indicator:hover {
    background: var(--bg-hover);
  }

  .indicator-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .discourse-dot {
    background: var(--accent-primary);
    box-shadow: 0 0 6px var(--accent-primary);
  }

  .adapter-dot {
    background: #9C27B0;
    box-shadow: 0 0 6px #9C27B0;
  }

  .indicator-text {
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nav {
    flex: 1;
    padding: 8px;
    overflow-y: auto;
  }

  .nav-section {
    margin-bottom: 16px;
  }

  .section-label {
    display: block;
    font-size: 10px;
    color: var(--text-disabled);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    padding: 4px 12px;
    margin-bottom: 4px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 10px 12px;
    background: none;
    border: none;
    border-radius: 6px;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.2s;
    margin-bottom: 2px;
  }

  .nav-item:hover {
    background: var(--bg-hover);
    color: var(--text-secondary);
  }

  .nav-item.active {
    background: rgba(var(--accent-primary-rgb), 0.15);
    color: var(--accent-primary);
  }

  .nav-icon {
    font-size: 16px;
  }

  .nav-label {
    font-size: 13px;
    white-space: nowrap;
  }

  .sidebar-footer {
    padding: 12px;
    border-top: 1px solid var(--border-primary);
  }

  .health-indicator {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 8px 10px;
    margin-bottom: 10px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .health-indicator:hover {
    background: var(--bg-hover);
    border-color: var(--text-muted);
  }

  .health-indicator.active {
    border-color: var(--accent-primary);
  }

  .health-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
    box-shadow: 0 0 6px currentColor;
  }

  .health-label {
    font-size: 11px;
    color: var(--text-muted);
  }

  .status-item {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 10px;
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .status-label {
    font-size: 11px;
    color: var(--text-muted);
    flex: 1;
  }

  .status-btn {
    font-size: 10px;
    padding: 2px 8px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    color: var(--text-muted);
    cursor: pointer;
  }

  .session-stats {
    display: flex;
    gap: 16px;
    margin-bottom: 10px;
  }

  .session-stats .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .session-stats .value {
    font-size: 14px;
    font-weight: bold;
    color: var(--accent-primary);
    font-family: monospace;
  }

  .session-stats .label {
    font-size: 9px;
    color: var(--text-disabled);
    text-transform: uppercase;
  }

  .collapse-btn {
    width: 100%;
    padding: 6px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    border-radius: 4px;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 12px;
  }

  /* Main area */
  .main {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .content {
    flex: 1;
    padding: 16px;
    overflow: auto;
  }

  .content.full-height {
    padding: 0;
  }

  .layout-split {
    display: flex;
    gap: 16px;
    height: 100%;
  }

  .panel-main {
    flex: 1;
    min-width: 0;
    height: 100%;
  }

  .panel-side {
    width: 380px;
    flex-shrink: 0;
  }

  .panel-side.layer-sidebar {
    width: 140px;
    padding: 8px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
  }

  .empty-layers {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    color: #444;
    font-size: 11px;
    text-align: center;
    padding: 12px;
  }

  .minds-summary {
    margin-bottom: 10px;
    padding-bottom: 8px;
    border-bottom: 1px solid #1a1a24;
  }

  .minds-summary-header {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .minds-summary-icon {
    font-size: 12px;
  }

  .minds-summary-title {
    font-size: 11px;
    font-weight: 600;
    color: #ccc;
    flex: 1;
  }

  .minds-summary-count {
    font-size: 11px;
    font-weight: 700;
    color: #9370DB;
  }

  .minds-summary-sub {
    font-size: 10px;
    color: #666;
    margin-top: 2px;
  }

  .minds-summary-list {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin-top: 6px;
  }

  .minds-summary-item {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 10px;
    color: #aaa;
    overflow: hidden;
  }

  .minds-summary-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .minds-summary-name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Notifications */
  .notifications {
    position: fixed;
    bottom: 20px;
    right: 20px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 1000;
  }

  .notification {
    padding: 12px 20px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    font-size: 13px;
    animation: slideIn 0.2s ease;
  }

  .notification.success {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .notification.error {
    border-color: #f44;
    background: rgba(244, 68, 68, 0.1);
  }

  .notification.warning {
    border-color: #fa0;
    background: rgba(255, 160, 0, 0.1);
  }

  @keyframes slideIn {
    from {
      transform: translateX(100px);
      opacity: 0;
    }
    to {
      transform: translateX(0);
      opacity: 1;
    }
  }
</style>
