<script>
  /**
   * Socratic Tuner - Main Application
   *
   * A desktop application for Socratic finetuning of LLMs
   * with real-time neurotransmitter signal visualization.
   */

  import { onMount, onDestroy } from 'svelte';
  import {
    currentView, activeDiscourse, activeExperiment,
    pythonStatus, notifications, totalTurns, totalDelta,
    activeAdapter, addNotification
  } from './lib/stores.js';
  import { getPythonStatus, startPythonBackend, stopPythonBackend, getInferenceStatus } from './lib/api.js';
  import { NEUROTRANSMITTERS } from './lib/neurotransmitters.js';
  import { MODELS, DEFAULT_MODEL } from './lib/models.js';
  import { getStatusColor } from './lib/statusColors.js';

  import SignalMonitor from './components/SignalMonitor.svelte';
  import DiscourseRunner from './components/DiscourseRunner.svelte';
  import ExperimentPanel from './components/ExperimentPanel.svelte';
  import DocumentViewer from './components/DocumentViewer.svelte';
  import AdapterManager from './components/AdapterManager.svelte';
  import ActivationVisualizer from './components/ActivationVisualizer.svelte';
  import ModelSelector from './components/ModelSelector.svelte';
  import Encyclopedia from './components/Encyclopedia.svelte';
  import TopicsExplorer from './components/TopicsExplorer.svelte';
  import PromptLibrary from './components/PromptLibrary.svelte';
  import ControlPanel from './components/ControlPanel.svelte';
  import TrainingReports from './components/TrainingReports.svelte';
  import InferenceMonitor from './components/InferenceMonitor.svelte';
  import TransformerVisuals from './components/TransformerVisuals.svelte';
  import LearningDiscourses from './components/LearningDiscourses.svelte';
  import ServerControl from './components/ServerControl.svelte';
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

  let sidebarCollapsed = false;
  let selectedMindForDiscourse = null;
  let selectedModel = DEFAULT_MODEL;

  // Inference server status polling
  let inferenceStatus = null;
  let inferencePoll = null;

  // Expanded navigation with all tabs
  const views = [
    { id: 'emergent-mind', name: 'Emergent Mind', icon: '🌱', section: 'Start' },
    { id: 'server', name: 'Server', icon: '🖥️', section: 'Setup' },
    { id: 'memory', name: 'Memory', icon: '🧠', section: 'Setup' },
    { id: 'kv-cache', name: 'KV Cache', icon: '🗄️', section: 'Setup' },
    { id: 'control', name: 'Control', icon: '🎛️', section: 'Setup' },
    { id: 'models', name: 'Models', icon: '🤖', section: 'Setup' },
    { id: 'topics', name: 'Topics', icon: '💡', section: 'Setup' },
    { id: 'prompts', name: 'Prompts', icon: '📝', section: 'Setup' },
    { id: 'workbench', name: 'Workbench', icon: '🔧', section: 'Run' },
    { id: 'torch-tuner', name: 'Torch Tuner', icon: '🔥', section: 'Run' },
    { id: 'signal-atlas', name: 'Signal Atlas', icon: '🌐', section: 'Run' },
    { id: 'discourse', name: 'Discourse', icon: '💬', section: 'Run' },
    { id: 'experiments', name: 'Experiments', icon: '🧪', section: 'Run' },
    { id: 'learning', name: 'Learning', icon: '🎓', section: 'Reference' },
    { id: 'signal-levels', name: 'Signal Levels', icon: '📡', section: 'Reference' },
    { id: 'signal-cascade', name: 'Signal Cascade', icon: '🌊', section: 'Reference' },
    { id: 'documents', name: 'Documents', icon: '📄', section: 'Reference' },
    { id: 'encyclopedia', name: 'Encyclopedia', icon: '📚', section: 'Reference' },
    { id: 'visuals', name: 'Visuals', icon: '🔮', section: 'Reference' },
    { id: 'metacognition', name: 'Metacognition', icon: '🪞', section: 'Analysis' },
    { id: 'benchmarks', name: 'Benchmarks', icon: '📈', section: 'Analysis' },
    { id: 'adapters', name: 'Adapters', icon: '💾', section: 'Output' },
    { id: 'reports', name: 'Reports', icon: '📊', section: 'Output' }
  ];

  // Group views by section
  $: groupedViews = views.reduce((acc, view) => {
    if (!acc[view.section]) acc[view.section] = [];
    acc[view.section].push(view);
    return acc;
  }, {});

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
    inferencePoll = setInterval(refreshInferenceStatus, 5000);
  });

  onDestroy(() => {
    if (inferencePoll) clearInterval(inferencePoll);
  });

  $: serverRunning = inferenceStatus?.server_status === 'running';
  $: serverModel = inferenceStatus?.loaded_model || null;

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
        <span class="title">Socratic Tuner</span>
      {/if}
    </div>

    <!-- Model indicator -->
    {#if !sidebarCollapsed}
      <div class="model-indicator" style="border-color: {serverRunning ? '#4CAF50' : MODELS[selectedModel]?.color}">
        {#if serverRunning && serverModel}
          <div class="model-row">
            <span class="model-status-dot" style="background: #4CAF50"></span>
            <span class="model-name">{serverModel}</span>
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
    <!-- Top bar with signal monitor (only show on certain views) -->
    {#if ['discourse', 'experiments'].includes($currentView)}
      <header class="topbar">
        <SignalMonitor width={750} height={140} mode="oscilloscope" />

        <div class="quick-stats">
          {#each Object.entries(NEUROTRANSMITTERS).slice(0, 4) as [key, nt]}
            <div class="quick-stat" style="border-color: {nt.color}">
              <span class="icon">{nt.icon}</span>
              <span class="name">{nt.shortName}</span>
            </div>
          {/each}
        </div>
      </header>
    {/if}

    <!-- Content area -->
    <div class="content" class:full-height={!['discourse', 'experiments'].includes($currentView)}>
      <!-- TorchTuner: always mounted (preserves session, connection, turns) -->
      <div class="keep-alive" style="display: {$currentView === 'torch-tuner' ? 'contents' : 'none'}">
        <TorchTuner />
      </div>
      <!-- Workbench: always mounted (preserves experiment state) -->
      <div class="keep-alive" style="display: {$currentView === 'workbench' ? 'contents' : 'none'}">
        <Workbench />
      </div>

      <!-- SignalAtlas + other views: conditional rendering (reads from stores / rarely revisited) -->
      {#if $currentView === 'signal-atlas'}
        <SignalAtlas />
      {:else if $currentView === 'emergent-mind'}
        <EmergentMind
          on:navigate={(e) => currentView.set(e.detail.view)}
          on:startDiscourse={(e) => {
            selectedMindForDiscourse = e.detail.mind;
            currentView.set('discourse');
          }}
        />

      {:else if $currentView === 'server'}
        <ServerControl />

      {:else if $currentView === 'memory'}
        <Memory />

      {:else if $currentView === 'kv-cache'}
        <KVCacheManager />

      {:else if $currentView === 'control'}
        <ControlPanel
          on:openAdapters={() => currentView.set('adapters')}
          on:openExperiments={() => currentView.set('experiments')}
          on:goToServer={() => currentView.set('server')}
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
            <DiscourseRunner height={500} preselectedMind={selectedMindForDiscourse} />
          </div>
          <div class="panel-side">
            <ActivationVisualizer mode="layer" width={350} />
          </div>
        </div>

      {:else if $currentView === 'experiments'}
        <ExperimentPanel />

      {:else if $currentView === 'learning'}
        <LearningDiscourses />

      {:else if $currentView === 'signal-levels'}
        <SignalLevelsDashboard />

      {:else if $currentView === 'signal-cascade'}
        <SignalCascade />

      {:else if $currentView === 'documents'}
        <DocumentViewer />

      {:else if $currentView === 'encyclopedia'}
        <Encyclopedia />

      {:else if $currentView === 'visuals'}
        <TransformerVisuals />

      {:else if $currentView === 'metacognition'}
        <MetacognitionPanel />

      {:else if $currentView === 'benchmarks'}
        <BenchmarkPanel />

      {:else if $currentView === 'adapters'}
        <AdapterManager />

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

  .topbar {
    display: flex;
    gap: 16px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border-primary);
    background: var(--bg-primary);
  }

  .quick-stats {
    display: flex;
    flex-direction: column;
    gap: 6px;
    justify-content: center;
  }

  .quick-stat {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 4px;
    border-left: 3px solid;
    font-size: 10px;
  }

  .quick-stat .icon {
    font-size: 12px;
  }

  .quick-stat .name {
    color: var(--text-muted);
    font-weight: bold;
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
  }

  .panel-side {
    width: 380px;
    flex-shrink: 0;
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
