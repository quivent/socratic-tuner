<script>
  /**
   * Topology.svelte — 3D architectural model of the Gemma Studio system.
   *
   * Compact info-rich stats bar + 3-column layout:
   * Left panel (zones + compression funnel) | 3D viewport (center) | Right panel (detail + quicknav)
   *
   * Static/read-only visualization. No Tauri commands needed.
   */

  import { onMount } from 'svelte';
  import { currentView } from '../lib/stores.js';
  import { NODES, BUILDING_ZONES, EDGES } from '../lib/topologyData.js';

  import TopologyScene from './topology/TopologyScene.svelte';
  import NodeDetail from './topology/NodeDetail.svelte';
  import ZoneLegend from './topology/ZoneLegend.svelte';
  import CompressionFunnel from './topology/CompressionFunnel.svelte';
  import QuickNav from './topology/QuickNav.svelte';

  let mounted = false;
  onMount(() => { setTimeout(() => { mounted = true; }, 60); });

  // ── State ──────────────────────────────────────────────────────────
  let selectedNode = null;
  let focusZone = null;
  let focusNode = null;
  let cameraPreset = null;

  // ── Computed stats ─────────────────────────────────────────────────
  const totalLines = NODES.reduce((s, n) => s + n.lines, 0);
  const totalEdges = EDGES.length;

  // ── Handlers ───────────────────────────────────────────────────────
  function handleSelectNode(e) {
    selectedNode = e.detail;
  }

  function handleNavigate(e) {
    if (e.detail) currentView.set(e.detail);
  }

  function handleFocusZone(e) {
    focusZone = e.detail;
    // Reset after frame so reactive trigger fires on same value
    setTimeout(() => { focusZone = null; }, 100);
  }

  function handleFocusNode(e) {
    focusNode = e.detail;
    setTimeout(() => { focusNode = null; }, 100);
  }

  function setPreset(name) {
    cameraPreset = name;
    setTimeout(() => { cameraPreset = null; }, 100);
  }
</script>

<div class="topology-page" class:mounted>
  <!-- ═══════════════ STATS BAR ═══════════════ -->
  <header class="stats-bar">
    <h1 class="bar-title">Architecture Topology</h1>
    <div class="bar-divider"></div>
    <div class="stat">
      <span class="stat-val">69</span>
      <span class="stat-lbl">Minds</span>
    </div>
    <div class="stat">
      <span class="stat-val">{NODES.length}</span>
      <span class="stat-lbl">Components</span>
    </div>
    <div class="stat">
      <span class="stat-val">9</span>
      <span class="stat-lbl">Signal Types</span>
    </div>
    <div class="stat">
      <span class="stat-val">80</span>
      <span class="stat-lbl">Layers</span>
    </div>
    <div class="stat">
      <span class="stat-val accent-green">28.6M</span>
      <span class="stat-lbl">GPU Reads</span>
    </div>
    <div class="stat">
      <span class="stat-val accent-blue">141B:1</span>
      <span class="stat-lbl">Compression</span>
    </div>
    <div class="stat">
      <span class="stat-val">{totalEdges}</span>
      <span class="stat-lbl">Data Flows</span>
    </div>
    <div class="stat">
      <span class="stat-val">{totalLines.toLocaleString()}</span>
      <span class="stat-lbl">Total Lines</span>
    </div>
  </header>

  <!-- ═══════════════ 3-COLUMN LAYOUT ═══════════════ -->
  <div class="layout">
    <!-- Left Panel: Zones + Compression -->
    <aside class="panel left-panel">
      <ZoneLegend on:focusZone={handleFocusZone} />
      <div class="panel-divider"></div>
      <CompressionFunnel />

      <div class="panel-divider"></div>
      <div class="signal-summary">
        <span class="section-title">Signal Pipeline</span>
        <div class="mini-spine">
          <span class="spine-step">User Prompt</span>
          <span class="spine-arrow">&#8595;</span>
          <span class="spine-step">Mind Router <em>2,208 params</em></span>
          <span class="spine-arrow">&#8595;</span>
          <span class="spine-step">Forward Pass <em>~140B FLOPs</em></span>
          <span class="spine-arrow">&#8595;</span>
          <span class="spine-step">9 Signals <em>28.6M reads</em></span>
          <span class="spine-arrow">&#8595;</span>
          <span class="spine-step">5 Zones <em>80 layers</em></span>
          <span class="spine-arrow">&#8595;</span>
          <span class="spine-step da">DA Score <em>1 signal</em></span>
          <span class="spine-arrow">&#8595;</span>
          <span class="spine-step">LoRA <em>41K params</em></span>
          <span class="spine-arrow">&#8595;</span>
          <span class="spine-step">65th Mind</span>
        </div>
      </div>
    </aside>

    <!-- Center: 3D Viewport -->
    <main class="viewport">
      <TopologyScene
        {focusZone}
        {focusNode}
        {cameraPreset}
        on:selectNode={handleSelectNode}
      />

      <!-- Camera preset buttons -->
      <div class="presets">
        <button class="preset-btn" on:click={() => setPreset('overview')} title="Overview">
          Overview
        </button>
        <button class="preset-btn" on:click={() => setPreset('pipeline')} title="Pipeline spine">
          Pipeline
        </button>
        <button class="preset-btn" on:click={() => setPreset('flow')} title="Data flow angle">
          Data Flow
        </button>
        <button class="preset-btn" on:click={() => setPreset('top')} title="Top-down view">
          Top Down
        </button>
      </div>
    </main>

    <!-- Right Panel: Detail + QuickNav -->
    <aside class="panel right-panel">
      <NodeDetail
        node={selectedNode}
        on:navigate={handleNavigate}
      />
      <div class="panel-divider"></div>
      <QuickNav
        selectedNodeId={selectedNode?.id}
        on:focusNode={handleFocusNode}
      />
    </aside>
  </div>
</div>

<style>
  /* ═══════════════════════════════════════════════════════════════════════
     ROOT
     ═══════════════════════════════════════════════════════════════════════ */
  .topology-page {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    overflow: hidden;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     STATS BAR — Compact hero with real numbers
     ═══════════════════════════════════════════════════════════════════════ */
  .stats-bar {
    display: flex;
    align-items: center;
    gap: 0;
    padding: 10px 20px;
    background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
    flex-shrink: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .stats-bar::-webkit-scrollbar { display: none; }

  .bar-title {
    margin: 0;
    font-size: 15px;
    font-weight: 800;
    letter-spacing: -0.3px;
    white-space: nowrap;
    background: linear-gradient(135deg, #fff 0%, #4ade80 50%, #60a5fa 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .bar-divider {
    width: 1px;
    height: 24px;
    background: rgba(255, 255, 255, 0.08);
    margin: 0 16px;
    flex-shrink: 0;
  }

  .stat {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    padding: 0 14px;
    flex-shrink: 0;
  }

  .stat-val {
    font-size: 14px;
    font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: #fff;
    white-space: nowrap;
  }

  .stat-lbl {
    font-size: 8px;
    color: var(--text-disabled, #555);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    white-space: nowrap;
  }

  .accent-green { color: #4ade80; }
  .accent-blue { color: #60a5fa; }

  /* ═══════════════════════════════════════════════════════════════════════
     3-COLUMN LAYOUT
     ═══════════════════════════════════════════════════════════════════════ */
  .layout {
    flex: 1;
    display: flex;
    min-height: 0;
  }

  .panel {
    width: 220px;
    flex-shrink: 0;
    padding: 14px;
    overflow-y: auto;
    overflow-x: hidden;
    background: var(--bg-secondary, #0d0d12);
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.06) transparent;
  }
  .panel::-webkit-scrollbar { width: 4px; }
  .panel::-webkit-scrollbar-thumb { background: rgba(255, 255, 255, 0.06); border-radius: 2px; }

  .left-panel {
    border-right: 1px solid rgba(255, 255, 255, 0.04);
  }

  .right-panel {
    width: 230px;
    border-left: 1px solid rgba(255, 255, 255, 0.04);
  }

  .panel-divider {
    height: 1px;
    background: rgba(255, 255, 255, 0.04);
    margin: 14px 0;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     VIEWPORT — 3D scene fills center
     ═══════════════════════════════════════════════════════════════════════ */
  .viewport {
    flex: 1;
    position: relative;
    min-width: 0;
  }

  /* Camera preset buttons */
  .presets {
    position: absolute;
    top: 12px;
    left: 12px;
    display: flex;
    gap: 4px;
    z-index: 5;
  }

  .preset-btn {
    padding: 5px 10px;
    background: rgba(8, 8, 12, 0.8);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 4px;
    font-size: 10px;
    font-weight: 600;
    color: var(--text-muted, #888);
    cursor: pointer;
    transition: all 0.15s;
    font-family: inherit;
    backdrop-filter: blur(4px);
  }

  .preset-btn:hover {
    background: rgba(8, 8, 12, 0.95);
    color: #fff;
    border-color: rgba(74, 170, 153, 0.4);
  }

  /* ═══════════════════════════════════════════════════════════════════════
     MINI SIGNAL SPINE — compact pipeline in left panel
     ═══════════════════════════════════════════════════════════════════════ */
  .signal-summary {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .section-title {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .mini-spine {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0;
  }

  .spine-step {
    font-size: 11px;
    color: #bbb;
    padding: 3px 0;
    font-weight: 600;
  }

  .spine-step em {
    font-style: normal;
    font-weight: 400;
    font-size: 10px;
    color: #555;
    font-family: 'SF Mono', 'Fira Code', monospace;
    margin-left: 4px;
  }

  .spine-step.da {
    color: #f87171;
  }

  .spine-arrow {
    font-size: 9px;
    color: #333;
    padding-left: 6px;
    line-height: 1;
  }
</style>
