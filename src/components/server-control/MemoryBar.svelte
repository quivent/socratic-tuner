<script>
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, onDestroy } from 'svelte';

  export let memory = {
    total: 128, used: 0, free: 128, process: 0,
    wired: 0, active: 0, inactive: 0, compressed: 0,
    ml_processes: []
  };

  // === MEMORY SAFETY CIRCUIT BREAKER ===
  // Thresholds (percentage of total RAM)
  const WARN_THRESHOLD = 85;      // Yellow alert
  const DANGER_THRESHOLD = 92;    // Red alert
  const CRITICAL_THRESHOLD = 96;  // Auto-kill threshold

  // Settings
  let autoKillEnabled = false;    // User must opt-in
  let alertsEnabled = true;
  let lastAlertTime = 0;
  const ALERT_COOLDOWN = 30000;   // 30 seconds between alerts

  // Memory history for trend detection
  let memoryHistory = [];
  const HISTORY_SIZE = 60;        // 2 minutes of data at 2s intervals
  let historyInterval;

  // Alert state
  let alertLevel = 'normal';      // normal, warn, danger, critical
  let showAlert = false;
  let alertMessage = '';
  let memoryTrend = 'stable';     // stable, rising, falling

  // Track memory history
  function updateMemoryHistory() {
    const usedPct = memory.total > 0 ? ((memory.total - memory.free - memory.inactive) / memory.total) * 100 : 0;
    memoryHistory.push({ time: Date.now(), used: usedPct });
    if (memoryHistory.length > HISTORY_SIZE) {
      memoryHistory.shift();
    }

    // Calculate trend (comparing last 10 samples)
    if (memoryHistory.length >= 10) {
      const recent = memoryHistory.slice(-10);
      const first5Avg = recent.slice(0, 5).reduce((a, b) => a + b.used, 0) / 5;
      const last5Avg = recent.slice(-5).reduce((a, b) => a + b.used, 0) / 5;
      const delta = last5Avg - first5Avg;

      if (delta > 2) memoryTrend = 'rising';
      else if (delta < -2) memoryTrend = 'falling';
      else memoryTrend = 'stable';
    }
  }

  // Check thresholds and trigger alerts
  function checkMemoryThresholds() {
    const usedPct = memory.total > 0 ? ((memory.total - memory.free - memory.inactive) / memory.total) * 100 : 0;

    let newLevel = 'normal';
    if (usedPct >= CRITICAL_THRESHOLD) newLevel = 'critical';
    else if (usedPct >= DANGER_THRESHOLD) newLevel = 'danger';
    else if (usedPct >= WARN_THRESHOLD) newLevel = 'warn';

    // Level changed - trigger alert
    if (newLevel !== alertLevel && newLevel !== 'normal') {
      const now = Date.now();
      if (now - lastAlertTime > ALERT_COOLDOWN) {
        lastAlertTime = now;
        triggerAlert(newLevel, usedPct);
      }
    }

    alertLevel = newLevel;

    // Auto-kill at critical level
    if (alertLevel === 'critical' && autoKillEnabled && mlProcesses.length > 0) {
      autoKillLargestProcess();
    }
  }

  function triggerAlert(level, usedPct) {
    if (!alertsEnabled) return;

    const messages = {
      warn: `Memory at ${usedPct.toFixed(0)}% - consider closing unused apps`,
      danger: `Memory at ${usedPct.toFixed(0)}% - system may become unresponsive`,
      critical: `CRITICAL: Memory at ${usedPct.toFixed(0)}% - ${autoKillEnabled ? 'auto-killing largest ML process' : 'enable auto-kill to protect system'}`
    };

    alertMessage = messages[level];
    showAlert = true;

    // Auto-hide after 10 seconds (except critical)
    if (level !== 'critical') {
      setTimeout(() => { showAlert = false; }, 10000);
    }
  }

  async function autoKillLargestProcess() {
    if (mlProcesses.length === 0) return;

    // Find largest ML process
    const largest = mlProcesses.reduce((a, b) => a.memory_mb > b.memory_mb ? a : b);

    console.warn(`[Circuit Breaker] Auto-killing ${largest.name} (PID ${largest.pid}) using ${(largest.memory_mb / 1024).toFixed(1)}GB`);

    try {
      await invoke('terminate_process', { pid: largest.pid });
      alertMessage = `Killed ${largest.name} to prevent system freeze`;
    } catch (e) {
      console.error('Auto-kill failed:', e);
      alertMessage = `Failed to kill ${largest.name}: ${e}`;
    }
  }

  function dismissAlert() {
    showAlert = false;
  }

  function toggleAutoKill() {
    autoKillEnabled = !autoKillEnabled;
  }

  // React to memory changes
  $: if (memory.total > 0) {
    updateMemoryHistory();
    checkMemoryThresholds();
  }

  onMount(() => {
    // Load settings from localStorage
    autoKillEnabled = localStorage.getItem('memoryAutoKill') === 'true';
    alertsEnabled = localStorage.getItem('memoryAlerts') !== 'false';
  });

  onDestroy(() => {
    if (historyInterval) clearInterval(historyInterval);
  });

  // Save settings
  $: if (typeof localStorage !== 'undefined') {
    localStorage.setItem('memoryAutoKill', autoKillEnabled.toString());
    localStorage.setItem('memoryAlerts', alertsEnabled.toString());
  }

  // Convert MB to GB for display
  $: totalGB = (memory.total / 1024).toFixed(0);
  $: freeGB = (memory.free / 1024).toFixed(1);

  // Detailed breakdown in GB
  $: wiredGB = (memory.wired / 1024).toFixed(1);
  $: activeGB = (memory.active / 1024).toFixed(1);
  $: inactiveGB = (memory.inactive / 1024).toFixed(1);
  $: compressedGB = (memory.compressed / 1024).toFixed(1);

  // ML processes total
  $: mlProcesses = memory.ml_processes || [];
  $: mlTotalMB = mlProcesses.reduce((sum, p) => sum + p.memory_mb, 0);
  $: mlTotalGB = (mlTotalMB / 1024).toFixed(1);

  // Percentages for the bar
  $: wiredPct = memory.total > 0 ? (memory.wired / memory.total) * 100 : 0;
  $: mlPct = memory.total > 0 ? (mlTotalMB / memory.total) * 100 : 0;
  $: activePct = memory.total > 0 ? ((memory.active - mlTotalMB) / memory.total) * 100 : 0;
  $: compressedPct = memory.total > 0 ? (memory.compressed / memory.total) * 100 : 0;
  $: inactivePct = memory.total > 0 ? (memory.inactive / memory.total) * 100 : 0;
  $: freePct = memory.total > 0 ? (memory.free / memory.total) * 100 : 0;

  // Effective available = free + inactive (truly reclaimable)
  $: effectiveAvailableGB = ((memory.free + memory.inactive) / 1024).toFixed(0);

  // Expanded explanation state
  let expandedCategory = null;
  let wiredAnalysis = null;
  let activeAnalysis = null;
  let loadingAnalysis = false;
  let terminatingPid = null;
  let terminateProgress = { current: 0, total: 0, name: '' };

  async function toggleCategory(category) {
    if (expandedCategory === category) {
      expandedCategory = null;
      return;
    }

    expandedCategory = category;
    loadingAnalysis = true;

    try {
      if (category === 'wired') {
        wiredAnalysis = await invoke('analyze_wired_memory');
      } else if (category === 'active') {
        activeAnalysis = await invoke('analyze_active_memory');
      }
    } catch (e) {
      console.error(`Failed to analyze ${category} memory:`, e);
    }

    loadingAnalysis = false;
  }

  async function terminateProcess(nameWithPid) {
    // Extract display name for progress
    const displayName = nameWithPid.split(' (')[0].split(' [')[0];

    // Check for grouped PIDs format: [PIDs: 123,456,789...]
    const groupMatch = nameWithPid.match(/\[PIDs: ([0-9,]+)/);
    if (groupMatch) {
      const pids = groupMatch[1].split(',').map(p => parseInt(p.trim())).filter(p => !isNaN(p));
      if (pids.length === 0) return;

      terminatingPid = pids[0];
      terminateProgress = { current: 0, total: pids.length, name: displayName };
      let errors = [];

      for (const pid of pids) {
        try {
          await invoke('terminate_process', { pid });
          terminateProgress.current++;
          terminateProgress = terminateProgress; // trigger reactivity
        } catch (e) {
          errors.push(`PID ${pid}: ${e}`);
          terminateProgress.current++;
        }
        // Small delay between kills for UI update
        await new Promise(r => setTimeout(r, 50));
      }

      if (errors.length > 0) {
        console.warn('Some processes failed:', errors);
      }
    } else {
      // Single PID format: (PID 12345)
      const match = nameWithPid.match(/\(PID (\d+)\)/);
      if (!match) return;

      const pid = parseInt(match[1]);
      terminatingPid = pid;
      terminateProgress = { current: 0, total: 1, name: displayName };

      try {
        await invoke('terminate_process', { pid });
        terminateProgress.current = 1;
      } catch (e) {
        console.error('Failed to terminate:', e);
      }
    }

    // Refresh the analysis
    try {
      if (expandedCategory === 'active') {
        activeAnalysis = await invoke('analyze_active_memory');
      } else if (expandedCategory === 'wired') {
        wiredAnalysis = await invoke('analyze_wired_memory');
      }
    } catch (e) {
      console.error('Failed to refresh:', e);
    }

    terminatingPid = null;
  }

  // Category explanations
  const explanations = {
    wired: {
      title: "Wired Memory",
      short: "Locked by macOS",
      detail: "Memory that macOS and its kernel absolutely need to keep in RAM at all times. This includes:",
      bullets: [
        "Kernel and system drivers",
        "File system caches that can't be paged",
        "Graphics and display buffers",
        "Security and encryption keys"
      ],
      verdict: "You cannot reclaim this. It's the OS's minimum footprint."
    },
    ml: {
      title: "ML Active",
      short: "Your experiments",
      detail: "Memory actively used by machine learning processes we detected:",
      bullets: [
        "Model weights loaded in RAM/VRAM",
        "KV cache for context",
        "Intermediate activations",
        "Training gradients and optimizer state"
      ],
      verdict: "This is YOUR work. It's not 'inactive' - it's running experiments."
    },
    active: {
      title: "Other Active",
      short: "Apps you're using",
      detail: "Memory being used by regular applications:",
      bullets: [
        "Browser tabs and web content",
        "Code editors and IDEs",
        "Communication apps (Slack, Discord)",
        "This Socratic Tuner app"
      ],
      verdict: "Recently accessed. Apps expect this to stay available."
    },
    compressed: {
      title: "Compressed Memory",
      short: "Squeezed to save space",
      detail: "macOS's clever trick to avoid using slow disk swap:",
      bullets: [
        "Takes inactive memory and compresses it ~2-3x",
        "Keeps it in RAM but uses less space",
        "Much faster to decompress than read from disk",
        "Automatically managed by the system"
      ],
      verdict: "Good sign - macOS is efficiently managing memory pressure."
    },
    reclaimable: {
      title: "Reclaimable (Inactive)",
      short: "Available on demand",
      detail: "Memory from apps you used before but aren't actively using now:",
      bullets: [
        "Cached app data for fast relaunch",
        "Recently closed browser tabs",
        "File previews and thumbnails",
        "Previous ML model loads"
      ],
      verdict: "EFFECTIVELY FREE. macOS will instantly give this to new apps that need it."
    },
    free: {
      title: "Free Memory",
      short: "Completely unused",
      detail: "Memory not being used for anything:",
      bullets: [
        "Ready for immediate allocation",
        "No cleanup or eviction needed",
        "macOS prefers to use this for caching"
      ],
      verdict: "Instantly available. (macOS keeps this low by caching aggressively)"
    }
  };

  // Format runtime
  function formatRuntime(secs) {
    if (secs < 60) return `${secs}s`;
    if (secs < 3600) return `${Math.floor(secs / 60)}m`;
    return `${Math.floor(secs / 3600)}h ${Math.floor((secs % 3600) / 60)}m`;
  }

  // Get process type icon
  function getProcessIcon(type) {
    switch (type) {
      case 'experiment': return '🔬';
      case 'training': return '🎯';
      case 'server': return '🖥️';
      case 'socratic': return '🧠';
      case 'inference': return '⚡';
      case 'app': return '📱';
      default: return '🤖';
    }
  }

  function getProcessColor(type) {
    switch (type) {
      case 'experiment': return '#9b59b6';
      case 'training': return '#e74c3c';
      case 'server': return '#2ecc71';
      case 'socratic': return '#3498db';
      case 'inference': return '#f39c12';
      default: return '#95a5a6';
    }
  }
</script>

<section class="memory-section">
  <div class="memory-header">
    <h2>System Memory</h2>
    <span class="memory-summary">{totalGB} GB Total</span>
  </div>

  <!-- Main stacked bar -->
  <div class="memory-bar-container">
    <div class="memory-bar-track">
      <button class="memory-segment wired" style="width: {wiredPct}%" on:click={() => toggleCategory('wired')}></button>
      {#if mlPct > 0}
        <button class="memory-segment ml-active" style="width: {mlPct}%" on:click={() => toggleCategory('ml')}></button>
      {/if}
      <button class="memory-segment active" style="width: {Math.max(0, activePct)}%" on:click={() => toggleCategory('active')}></button>
      <button class="memory-segment compressed" style="width: {compressedPct}%" on:click={() => toggleCategory('compressed')}></button>
      <button class="memory-segment inactive" style="width: {inactivePct}%" on:click={() => toggleCategory('reclaimable')}></button>
      <button class="memory-segment free" style="width: {freePct}%" on:click={() => toggleCategory('free')}></button>
    </div>
    <div class="bar-hint">Click any segment for details</div>
  </div>

  <!-- Legend grid - clickable -->
  <div class="memory-legend">
    <button class="legend-item" class:expanded={expandedCategory === 'wired'} on:click={() => toggleCategory('wired')}>
      <span class="legend-dot wired"></span>
      <span class="legend-label">Wired</span>
      <span class="legend-value">{wiredGB}GB</span>
    </button>

    {#if mlPct > 0}
      <button class="legend-item highlight" class:expanded={expandedCategory === 'ml'} on:click={() => toggleCategory('ml')}>
        <span class="legend-dot ml-active"></span>
        <span class="legend-label">ML Active</span>
        <span class="legend-value">{mlTotalGB}GB</span>
      </button>
    {/if}

    <button class="legend-item" class:expanded={expandedCategory === 'active'} on:click={() => toggleCategory('active')}>
      <span class="legend-dot active"></span>
      <span class="legend-label">Other Active</span>
      <span class="legend-value">{((memory.active - mlTotalMB) / 1024).toFixed(1)}GB</span>
    </button>

    <button class="legend-item" class:expanded={expandedCategory === 'compressed'} on:click={() => toggleCategory('compressed')}>
      <span class="legend-dot compressed"></span>
      <span class="legend-label">Compressed</span>
      <span class="legend-value">{compressedGB}GB</span>
    </button>

    <button class="legend-item" class:expanded={expandedCategory === 'reclaimable'} on:click={() => toggleCategory('reclaimable')}>
      <span class="legend-dot inactive"></span>
      <span class="legend-label">Reclaimable</span>
      <span class="legend-value">{inactiveGB}GB</span>
    </button>

    <button class="legend-item" class:expanded={expandedCategory === 'free'} on:click={() => toggleCategory('free')}>
      <span class="legend-dot free-dot"></span>
      <span class="legend-label">Free</span>
      <span class="legend-value">{freeGB}GB</span>
    </button>
  </div>

  <!-- Expanded explanation panel -->
  {#if expandedCategory === 'wired'}
    <div class="explanation-panel wired">
      <div class="exp-header">
        <h4>Wired Memory Analysis</h4>
        <button class="close-btn" on:click={() => expandedCategory = null}>×</button>
      </div>

      {#if loadingAnalysis}
        <div class="loading-state">
          <div class="spinner"></div>
          <span>Analyzing memory contributors...</span>
        </div>
      {:else if terminatingPid}
        <div class="terminate-progress">
          <div class="progress-bar-container">
            <div class="progress-bar-fill" style="width: {terminateProgress.total > 0 ? (terminateProgress.current / terminateProgress.total) * 100 : 0}%"></div>
          </div>
          <span class="progress-text">Stopping {terminateProgress.name}... {terminateProgress.current}/{terminateProgress.total}</span>
        </div>
      {:else if wiredAnalysis}
        <p class="exp-detail">
          Total wired: <strong>{wiredAnalysis.total_wired_gb.toFixed(1)}GB</strong> — here's what's actually using it:
        </p>

        <div class="contributors-list">
          {#each wiredAnalysis.contributors as contrib}
            <div class="contributor" class:reclaimable={contrib.reclaim_verdict === 'yes'} class:partial={contrib.reclaim_verdict === 'partial'}>
              <div class="contrib-header">
                <span class="contrib-name">{contrib.name}</span>
                <span class="contrib-size">{contrib.memory_gb.toFixed(1)}GB</span>
                <span class="contrib-verdict verdict-{contrib.reclaim_verdict}">
                  {contrib.reclaim_verdict === 'yes' ? '✓ Reclaimable' : contrib.reclaim_verdict === 'partial' ? '~ Partial' : '✗ Locked'}
                </span>
                {#if contrib.reclaim_verdict === 'yes' && contrib.name.includes('PID')}
                  <button
                    class="terminate-btn"
                    on:click|stopPropagation={() => terminateProcess(contrib.name)}
                    disabled={terminatingPid !== null}
                  >
                    {#if terminatingPid}
                      ...
                    {:else if contrib.name.includes('[PIDs:')}
                      ✕ Kill All
                    {:else}
                      ✕ Kill
                    {/if}
                  </button>
                {/if}
              </div>
              <div class="contrib-explain">{contrib.explanation}</div>
            </div>
          {/each}
        </div>

        <div class="exp-verdict">
          <strong>Bottom line:</strong> {wiredAnalysis.verdict}
        </div>
      {:else}
        <p class="exp-detail">Click to analyze what's consuming wired memory...</p>
      {/if}
    </div>
  {:else if expandedCategory === 'active'}
    <div class="explanation-panel active">
      <div class="exp-header">
        <h4>Active Memory - Running Applications</h4>
        <button class="close-btn" on:click={() => expandedCategory = null}>×</button>
      </div>

      {#if loadingAnalysis}
        <div class="loading-state">
          <div class="spinner"></div>
          <span>Scanning running applications...</span>
        </div>
      {:else if terminatingPid}
        <div class="terminate-progress">
          <div class="progress-bar-container">
            <div class="progress-bar-fill" style="width: {terminateProgress.total > 0 ? (terminateProgress.current / terminateProgress.total) * 100 : 0}%"></div>
          </div>
          <span class="progress-text">Stopping {terminateProgress.name}... {terminateProgress.current}/{terminateProgress.total}</span>
        </div>
      {:else if activeAnalysis && activeAnalysis.length > 0}
        <p class="exp-detail">
          Top memory-consuming apps (excluding ML processes):
        </p>

        <div class="contributors-list">
          {#each activeAnalysis as contrib}
            <div class="contributor" class:reclaimable={contrib.reclaim_verdict === 'yes'} class:partial={contrib.reclaim_verdict === 'partial'}>
              <div class="contrib-header">
                <span class="contrib-name">{contrib.name}</span>
                <span class="contrib-size">{contrib.memory_gb.toFixed(2)}GB</span>
                <span class="contrib-verdict verdict-{contrib.reclaim_verdict}">
                  {contrib.reclaim_verdict === 'yes' ? '✓ Reclaimable' : '~ Partial'}
                </span>
                {#if contrib.name.includes('PID') && contrib.reclaim_verdict !== 'no'}
                  <button
                    class="terminate-btn"
                    on:click|stopPropagation={() => terminateProcess(contrib.name)}
                    disabled={terminatingPid !== null}
                  >
                    {#if terminatingPid}
                      ...
                    {:else if contrib.name.includes('[PIDs:')}
                      ✕ Kill All
                    {:else}
                      ✕ Kill
                    {/if}
                  </button>
                {/if}
              </div>
              <div class="contrib-explain">{contrib.explanation}</div>
            </div>
          {/each}
        </div>

        <div class="exp-verdict">
          <strong>Tip:</strong> Close unused apps to free memory for ML models.
        </div>
      {:else}
        <p class="exp-detail">No large applications found (only showing apps > 500MB).</p>
      {/if}
    </div>
  {:else if expandedCategory && explanations[expandedCategory]}
    {@const exp = explanations[expandedCategory]}
    <div class="explanation-panel {expandedCategory}">
      <div class="exp-header">
        <h4>{exp.title}</h4>
        <button class="close-btn" on:click={() => expandedCategory = null}>×</button>
      </div>
      <p class="exp-detail">{exp.detail}</p>
      <ul class="exp-bullets">
        {#each exp.bullets as bullet}
          <li>{bullet}</li>
        {/each}
      </ul>
      <div class="exp-verdict">
        <strong>Bottom line:</strong> {exp.verdict}
      </div>
    </div>
  {/if}

  <!-- ML Processes section -->
  {#if mlProcesses.length > 0}
    <div class="ml-processes">
      <h3>Active ML Processes</h3>
      <div class="process-list">
        {#each mlProcesses as proc}
          <div class="process-card" style="border-left-color: {getProcessColor(proc.process_type)}">
            <div class="process-header">
              <span class="process-icon">{getProcessIcon(proc.process_type)}</span>
              <span class="process-name">{proc.name}</span>
              <span class="process-type">{proc.process_type}</span>
            </div>
            <div class="process-stats">
              <div class="stat">
                <span class="stat-value">{(proc.memory_mb / 1024).toFixed(1)}GB</span>
                <span class="stat-label">Memory</span>
              </div>
              <div class="stat">
                <span class="stat-value">{proc.cpu_percent.toFixed(1)}%</span>
                <span class="stat-label">CPU</span>
              </div>
              <div class="stat">
                <span class="stat-value">{formatRuntime(proc.runtime_secs)}</span>
                <span class="stat-label">Runtime</span>
              </div>
              <div class="stat">
                <span class="stat-value">#{proc.pid}</span>
                <span class="stat-label">PID</span>
              </div>
            </div>
            {#if proc.details}
              <div class="process-details">{proc.details}</div>
            {/if}
          </div>
        {/each}
      </div>
    </div>
  {/if}

  <!-- Memory Alert Banner -->
  {#if showAlert}
    <div class="alert-banner alert-{alertLevel}" role="alert">
      <div class="alert-content">
        <span class="alert-icon">
          {#if alertLevel === 'critical'}⚠️
          {:else if alertLevel === 'danger'}🔴
          {:else}🟡{/if}
        </span>
        <span class="alert-message">{alertMessage}</span>
        <button class="alert-dismiss" on:click={dismissAlert}>×</button>
      </div>
      {#if alertLevel === 'critical' && !autoKillEnabled}
        <button class="enable-autokill-btn" on:click={toggleAutoKill}>
          Enable Auto-Kill Protection
        </button>
      {/if}
    </div>
  {/if}

  <!-- Status bar -->
  <div class="status-bar">
    {#if mlProcesses.length > 0}
      <div class="status-item ml">
        <span class="status-icon">🔬</span>
        <span class="status-text">{mlProcesses.length} ML process{mlProcesses.length > 1 ? 'es' : ''}: {mlTotalGB}GB active</span>
      </div>
    {/if}
    <div class="status-item available">
      <span class="status-icon">💾</span>
      <span class="status-text">Available for models: ~{effectiveAvailableGB}GB</span>
    </div>

    <!-- Memory trend indicator -->
    <div class="status-item trend trend-{memoryTrend}">
      <span class="status-icon">
        {#if memoryTrend === 'rising'}📈
        {:else if memoryTrend === 'falling'}📉
        {:else}➖{/if}
      </span>
      <span class="status-text">
        {memoryTrend === 'rising' ? 'Rising' : memoryTrend === 'falling' ? 'Falling' : 'Stable'}
      </span>
    </div>

    <!-- Circuit breaker toggle -->
    <button
      class="circuit-breaker-toggle"
      class:active={autoKillEnabled}
      on:click={toggleAutoKill}
      title={autoKillEnabled ? 'Auto-kill enabled: will terminate largest ML process at 96% memory' : 'Auto-kill disabled: click to enable memory protection'}
    >
      <span class="cb-icon">{autoKillEnabled ? '🛡️' : '⚡'}</span>
      <span class="cb-label">{autoKillEnabled ? 'Protected' : 'Unprotected'}</span>
    </button>
  </div>
</section>

<style>
  .memory-section {
    padding: 1rem;
    background: #1a1a24;
    border-radius: 12px;
    border: 1px solid #2a2a34;
  }

  .memory-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .memory-header h2 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    color: #ccc;
  }

  .memory-summary {
    font-size: 14px;
    color: #4a9;
    font-weight: bold;
    font-family: monospace;
  }

  .memory-bar-container {
    position: relative;
    margin-bottom: 8px;
  }

  .memory-bar-track {
    display: flex;
    height: 28px;
    background: #0d0d12;
    border-radius: 6px;
    overflow: hidden;
  }

  .bar-hint {
    text-align: center;
    font-size: 10px;
    color: #555;
    margin-top: 4px;
  }

  .memory-segment {
    height: 100%;
    border: none;
    cursor: pointer;
    transition: all 0.2s;
    padding: 0;
  }

  .memory-segment:hover {
    filter: brightness(1.2);
    transform: scaleY(1.1);
  }

  .memory-segment.wired { background: #c0392b; }
  .memory-segment.ml-active { background: linear-gradient(90deg, #9b59b6, #8e44ad); }
  .memory-segment.active { background: #d35400; }
  .memory-segment.compressed { background: #7f8c8d; }
  .memory-segment.inactive { background: #2980b9; }
  .memory-segment.free { background: #27ae60; }

  .memory-legend {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 12px;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    background: #0d0d12;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .legend-item:hover {
    border-color: #4a9;
    background: #1a1a24;
  }

  .legend-item.expanded {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .legend-item.highlight {
    background: rgba(155, 89, 182, 0.15);
    border-color: #9b59b6;
  }

  .legend-dot {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    flex-shrink: 0;
  }

  .legend-dot.wired { background: #c0392b; }
  .legend-dot.ml-active { background: #9b59b6; }
  .legend-dot.active { background: #d35400; }
  .legend-dot.compressed { background: #7f8c8d; }
  .legend-dot.inactive { background: #2980b9; }
  .legend-dot.free-dot { background: #27ae60; }

  .legend-label {
    font-size: 13px;
    color: #ccc;
  }

  .legend-value {
    font-size: 14px;
    color: #fff;
    font-family: monospace;
    font-weight: bold;
  }

  /* Explanation panel */
  .explanation-panel {
    background: #0d0d12;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    padding: 16px;
    margin-bottom: 16px;
    border-left: 4px solid;
  }

  .explanation-panel.wired { border-left-color: #c0392b; }
  .explanation-panel.ml { border-left-color: #9b59b6; }
  .explanation-panel.active { border-left-color: #d35400; }
  .explanation-panel.compressed { border-left-color: #7f8c8d; }
  .explanation-panel.reclaimable { border-left-color: #2980b9; }
  .explanation-panel.free { border-left-color: #27ae60; }

  .exp-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 12px;
  }

  .exp-header h4 {
    margin: 0;
    font-size: 14px;
    color: #fff;
  }

  .close-btn {
    background: none;
    border: none;
    color: #666;
    font-size: 20px;
    cursor: pointer;
    padding: 0;
    line-height: 1;
  }

  .close-btn:hover {
    color: #fff;
  }

  .exp-detail {
    margin: 0 0 12px;
    font-size: 12px;
    color: #aaa;
    line-height: 1.5;
  }

  .exp-bullets {
    margin: 0 0 12px;
    padding-left: 20px;
  }

  .exp-bullets li {
    font-size: 11px;
    color: #888;
    margin-bottom: 4px;
  }

  .exp-verdict {
    font-size: 12px;
    color: #4a9;
    padding: 8px 12px;
    background: rgba(74, 153, 153, 0.1);
    border-radius: 4px;
  }

  /* Wired memory contributors */
  .contributors-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 12px;
  }

  .contributor {
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    padding: 10px;
    border-left: 3px solid #c0392b;
  }

  .contributor.reclaimable {
    border-left-color: #27ae60;
    background: rgba(39, 174, 96, 0.05);
  }

  .contributor.partial {
    border-left-color: #f39c12;
    background: rgba(243, 156, 18, 0.05);
  }

  .contrib-header {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 4px;
  }

  .contrib-name {
    font-size: 14px;
    font-weight: 700;
    color: #fff;
    flex: 1;
  }

  .contrib-size {
    font-size: 15px;
    font-weight: bold;
    font-family: monospace;
    color: #4a9;
  }

  .contrib-verdict {
    font-size: 10px;
    padding: 2px 6px;
    border-radius: 8px;
    text-transform: uppercase;
    font-weight: 600;
  }

  .verdict-yes {
    background: rgba(39, 174, 96, 0.2);
    color: #27ae60;
  }

  .verdict-partial {
    background: rgba(243, 156, 18, 0.2);
    color: #f39c12;
  }

  .verdict-no {
    background: rgba(192, 57, 43, 0.2);
    color: #c0392b;
  }

  .contrib-explain {
    font-size: 11px;
    color: #888;
    line-height: 1.4;
  }

  .terminate-btn {
    background: #c0392b;
    color: white;
    border: none;
    border-radius: 4px;
    padding: 3px 8px;
    font-size: 10px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
    margin-left: auto;
  }

  .terminate-btn:hover:not(:disabled) {
    background: #e74c3c;
    transform: scale(1.05);
  }

  .terminate-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .exp-verdict strong {
    color: #5cb;
  }

  /* ML Processes section */
  .ml-processes {
    margin: 16px 0;
    padding-top: 16px;
    border-top: 1px solid #2a2a34;
  }

  .ml-processes h3 {
    margin: 0 0 12px;
    font-size: 13px;
    color: #9b59b6;
    font-weight: 600;
  }

  .process-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .process-card {
    background: #0d0d12;
    border: 1px solid #2a2a34;
    border-left: 3px solid;
    border-radius: 8px;
    padding: 12px;
  }

  .process-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 10px;
  }

  .process-icon {
    font-size: 16px;
  }

  .process-name {
    font-size: 13px;
    font-weight: 600;
    color: #fff;
    flex: 1;
  }

  .process-type {
    font-size: 10px;
    padding: 2px 8px;
    background: rgba(155, 89, 182, 0.2);
    color: #9b59b6;
    border-radius: 10px;
    text-transform: uppercase;
  }

  .process-stats {
    display: flex;
    gap: 16px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .stat-value {
    font-size: 14px;
    font-weight: bold;
    color: #fff;
    font-family: monospace;
  }

  .stat-label {
    font-size: 9px;
    color: #666;
    text-transform: uppercase;
  }

  .process-details {
    margin-top: 8px;
    font-size: 10px;
    color: #666;
    font-family: monospace;
    word-break: break-all;
  }

  .status-bar {
    padding-top: 12px;
    border-top: 1px solid #2a2a34;
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
  }

  .status-item {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .status-icon {
    font-size: 12px;
  }

  .status-text {
    font-size: 13px;
    color: #ccc;
  }

  .status-item.ml .status-text {
    color: #9b59b6;
    font-weight: 500;
  }

  /* Loading and progress animations */
  .loading-state {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 20px;
    justify-content: center;
  }

  .spinner {
    width: 24px;
    height: 24px;
    border: 3px solid #333;
    border-top-color: #4a9;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .loading-state span {
    color: #888;
    font-size: 13px;
  }

  .terminate-progress {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .progress-bar-container {
    height: 8px;
    background: #1a1a24;
    border-radius: 4px;
    overflow: hidden;
    border: 1px solid #333;
  }

  .progress-bar-fill {
    height: 100%;
    background: linear-gradient(90deg, #e74c3c, #c0392b);
    border-radius: 4px;
    transition: width 0.15s ease-out;
    position: relative;
  }

  .progress-bar-fill::after {
    content: '';
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: linear-gradient(
      90deg,
      transparent 0%,
      rgba(255,255,255,0.2) 50%,
      transparent 100%
    );
    animation: shimmer 1s infinite;
  }

  @keyframes shimmer {
    0% { transform: translateX(-100%); }
    100% { transform: translateX(100%); }
  }

  .progress-text {
    font-size: 12px;
    color: #e74c3c;
    text-align: center;
    font-weight: 500;
  }

  @media (max-width: 600px) {
    .memory-legend {
      gap: 6px;
    }
    .legend-item {
      padding: 4px 8px;
    }
    .process-stats {
      flex-wrap: wrap;
      gap: 12px;
    }
  }

  /* Memory Alert Banner */
  .alert-banner {
    padding: 12px 16px;
    border-radius: 8px;
    margin-bottom: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    animation: slideIn 0.3s ease-out;
  }

  @keyframes slideIn {
    from {
      opacity: 0;
      transform: translateY(-10px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .alert-banner.alert-warn {
    background: rgba(243, 156, 18, 0.15);
    border: 1px solid #f39c12;
  }

  .alert-banner.alert-danger {
    background: rgba(231, 76, 60, 0.15);
    border: 1px solid #e74c3c;
  }

  .alert-banner.alert-critical {
    background: rgba(192, 57, 43, 0.25);
    border: 2px solid #c0392b;
    animation: pulse 1s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.8; }
  }

  .alert-content {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .alert-icon {
    font-size: 18px;
  }

  .alert-message {
    flex: 1;
    font-size: 13px;
    font-weight: 500;
    color: #fff;
  }

  .alert-dismiss {
    background: none;
    border: none;
    color: #888;
    font-size: 20px;
    cursor: pointer;
    padding: 0;
    line-height: 1;
  }

  .alert-dismiss:hover {
    color: #fff;
  }

  .enable-autokill-btn {
    background: #c0392b;
    color: white;
    border: none;
    border-radius: 6px;
    padding: 8px 16px;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
    align-self: flex-start;
  }

  .enable-autokill-btn:hover {
    background: #e74c3c;
    transform: scale(1.02);
  }

  /* Memory trend indicator */
  .status-item.trend {
    padding: 4px 10px;
    border-radius: 12px;
    font-size: 11px;
  }

  .trend-rising {
    background: rgba(231, 76, 60, 0.15);
    color: #e74c3c;
  }

  .trend-falling {
    background: rgba(39, 174, 96, 0.15);
    color: #27ae60;
  }

  .trend-stable {
    background: rgba(127, 140, 141, 0.15);
    color: #95a5a6;
  }

  /* Circuit breaker toggle */
  .circuit-breaker-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border-radius: 16px;
    border: 1px solid #333;
    background: #1a1a24;
    cursor: pointer;
    transition: all 0.2s;
    margin-left: auto;
  }

  .circuit-breaker-toggle:hover {
    border-color: #555;
    background: #252530;
  }

  .circuit-breaker-toggle.active {
    background: rgba(39, 174, 96, 0.15);
    border-color: #27ae60;
  }

  .cb-icon {
    font-size: 14px;
  }

  .cb-label {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    color: #888;
  }

  .circuit-breaker-toggle.active .cb-label {
    color: #27ae60;
  }
</style>
