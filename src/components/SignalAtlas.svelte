<script>
  /**
   * SignalAtlas.svelte — Full-page signal visualization
   *
   * 3D transformer tower with 80 layers mapped to 5 neurotransmitter zones.
   * Tabbed side panels: left (Zones / Aggregates), right (Inspector / Correlation / Profiles).
   * Consumes turn data from the shared torchTunerTurns store.
   */

  import { torchTunerTurns, torchTunerConnected, torchTunerPhase, currentView } from '../lib/stores.js';
  import { ZONE_COLORS, ZONE_RANGES, ZONE_ORDER, zoneForLayer } from '../lib/zoneConstants.js';

  import TransformerTower from './signal-atlas/TransformerTower.svelte';
  import ZoneCards from './signal-atlas/ZoneCards.svelte';
  import TopographicMinimap from './signal-atlas/TopographicMinimap.svelte';
  import ConnectivityArcs from './signal-atlas/ConnectivityArcs.svelte';
  import AnomalyLog from './signal-atlas/AnomalyLog.svelte';
  import SessionVitals from './signal-atlas/SessionVitals.svelte';
  import AggregatesPanel from './signal-atlas/AggregatesPanel.svelte';
  import LearningIndicator from './signal-atlas/LearningIndicator.svelte';
  import LayerInspector from './signal-atlas/LayerInspector.svelte';
  import CorrelationHeatmap from './signal-atlas/CorrelationHeatmap.svelte';
  import SignalProfiles from './signal-atlas/SignalProfiles.svelte';
  import OscilloscopeTrace from './signal-atlas/OscilloscopeTrace.svelte';
  import SpectrogramView from './signal-atlas/SpectrogramView.svelte';

  // ── State ──────────────────────────────────────────────────────────────
  let selectedLayer = null;
  let selectedSignal = 'mean';
  let showParticles = false;
  let turnIdx = null;

  // Tab state
  let leftTab = 'zones';      // 'zones' | 'aggregates'
  let rightTab = 'inspector';  // 'inspector' | 'correlation' | 'profiles'

  $: turns = $torchTunerTurns;
  $: activeTurnIdx = turnIdx ?? (turns.length > 0 ? turns.length - 1 : -1);
  $: turn = activeTurnIdx >= 0 ? turns[activeTurnIdx] : null;
  $: prevTurn = activeTurnIdx > 0 ? turns[activeTurnIdx - 1] : null;

  // Extract per-layer data
  $: layerData = (() => {
    if (!turn || !turn.layer_stats) return [];
    const result = [];
    for (let i = 0; i < 80; i++) {
      const stat = turn.layer_stats[i];
      if (stat) result.push({ layer: i, zone: zoneForLayer(i), ...stat });
    }
    return result;
  })();

  $: prevLayerData = (() => {
    if (!prevTurn || !prevTurn.layer_stats) return [];
    const result = [];
    for (let i = 0; i < 80; i++) {
      const stat = prevTurn.layer_stats[i];
      if (stat) result.push({ layer: i, zone: zoneForLayer(i), ...stat });
    }
    return result;
  })();

  // Signal options for the dropdown
  const SIGNAL_OPTIONS = [
    { key: 'mean',             label: 'KV Mean' },
    { key: 'residual_norm',    label: 'Residual Norm' },
    { key: 'residual_cosine',  label: 'Residual Cosine' },
    { key: 'rms_scale',        label: 'RMS Scale' },
    { key: 'attn_entropy',     label: 'Attention Entropy' },
    { key: 'q_proj_norm',      label: 'Q Projection Norm' },
    { key: 'q_k_cosine',       label: 'Q-K Cosine' },
    { key: 'gate_sparsity',    label: 'Gate Sparsity' },
    { key: 'logit_confidence', label: 'Logit Confidence' },
    { key: 'entropy_lens',     label: 'Entropy Lens' },
    { key: 'entropy_lens_deriv', label: 'Entropy Lens Derivative' },
    { key: 'spectral_centroid', label: 'Spectral Centroid' },
    { key: 'spectral_bandwidth', label: 'Spectral Bandwidth' },
    { key: 'spectral_rolloff', label: 'Spectral Rolloff' },
  ];

  // Available signals (have data for current turn)
  $: availableSignals = SIGNAL_OPTIONS.filter(s =>
    layerData.some(l => l[s.key] != null)
  );

  // Zone summaries for current turn (tracks selectedSignal)
  $: zoneSummaries = ZONE_RANGES.map(z => {
    const zoneLayers = layerData.filter(l => l.layer >= z.start && l.layer < z.end);
    const prevZoneLayers = prevLayerData.filter(l => l.layer >= z.start && l.layer < z.end);
    const vals = zoneLayers.map(l => l[selectedSignal]).filter(v => v != null);
    const prevVals = prevZoneLayers.map(l => l[selectedSignal]).filter(v => v != null);
    const avg = vals.length > 0 ? vals.reduce((a, b) => a + b, 0) / vals.length : 0;
    const prevAvg = prevVals.length > 0 ? prevVals.reduce((a, b) => a + b, 0) / prevVals.length : 0;
    return {
      name: z.name,
      color: ZONE_COLORS[z.name],
      start: z.start,
      end: z.end,
      avg,
      delta: avg - prevAvg,
      layerCount: z.end - z.start,
    };
  });

  // Selected layer data for inspector
  $: selectedLayerData = selectedLayer != null ? layerData.find(l => l.layer === selectedLayer) : null;
  $: prevSelectedLayerData = selectedLayer != null ? prevLayerData.find(l => l.layer === selectedLayer) : null;

  function handleLayerSelect(e) {
    selectedLayer = e.detail;
  }

  function handleZoneClick(e) {
    // Focus camera on zone — handled by tower
    selectedLayer = null;
  }

  function fmtSig(v) {
    if (v == null) return '\u2014';
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.001) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(5);
    return v.toExponential(2);
  }

  // Pipeline phase labels
  const PHASE_LABELS = {
    send: 'Sending',
    server: 'Generating + extracting signals',
    parse: 'Computing aggregates',
  };
  $: phaseLabel = $torchTunerPhase ? PHASE_LABELS[$torchTunerPhase] || $torchTunerPhase : null;

  // Auto-follow latest turn when live
  $: isLive = turnIdx === null;
  $: if ($torchTunerPhase === null && isLive && turns.length > 0) {
    // New turn just landed — stay on latest
    activeTurnIdx = turns.length - 1;
  }

  // Oscilloscope accent — zone color of selected layer, else app teal accent
  $: scopeAccent = selectedLayer != null ? (ZONE_COLORS[zoneForLayer(selectedLayer)] || '#4a9') : '#4a9';

  function prevTurnNav() { if (activeTurnIdx > 0) turnIdx = activeTurnIdx - 1; }
  function nextTurnNav() { if (activeTurnIdx < turns.length - 1) turnIdx = activeTurnIdx + 1; }
  function goLive() { turnIdx = null; }

  // Whether the currently-selected signal actually has data on the active turn.
  $: selectedHasData = availableSignals.some(s => s.key === selectedSignal);

  // Keyboard turn scrubbing (frame-stepping convention): ←/→ step turns,
  // Home → first, End/L → live. Ignored while typing in a form control.
  function handleAtlasKeydown(e) {
    const t = e.target;
    const tag = (t && t.tagName) || '';
    if (/^(INPUT|TEXTAREA|SELECT)$/.test(tag) || (t && t.isContentEditable)) return;
    if (turns.length === 0) return;
    if (e.key === 'ArrowLeft') { prevTurnNav(); e.preventDefault(); }
    else if (e.key === 'ArrowRight') { nextTurnNav(); e.preventDefault(); }
    else if (e.key === 'Home') { turnIdx = 0; e.preventDefault(); }
    else if (e.key === 'End' || e.key === 'l' || e.key === 'L') { goLive(); e.preventDefault(); }
  }
</script>

<svelte:window on:keydown={handleAtlasKeydown} />

<div class="signal-atlas">
  <!-- Header -->
  <div class="atlas-header">
    <div class="header-left">
      <h2 class="atlas-title">Signal Atlas</h2>
      {#if turns.length > 0}
        <div class="turn-nav">
          <button class="nav-btn" on:click={prevTurnNav} disabled={activeTurnIdx <= 0}>&laquo;</button>
          <span class="turn-label" title="Use ← / → to scrub turns, End or L to go live">Turn {activeTurnIdx + 1}/{turns.length}</span>
          <button class="nav-btn" on:click={nextTurnNav} disabled={activeTurnIdx >= turns.length - 1}>&raquo;</button>
        </div>
      {/if}
      <select class="signal-select" bind:value={selectedSignal}>
        {#each availableSignals.length > 0 ? availableSignals : SIGNAL_OPTIONS as sig}
          <option value={sig.key}>{sig.label}</option>
        {/each}
      </select>
      {#if turn && !selectedHasData}
        <span class="no-data-badge" title="This signal was not captured for the current turn">no data this turn</span>
      {/if}
    </div>
    <div class="header-right">
      {#if phaseLabel}
        <span class="phase-indicator">
          <span class="phase-spinner"></span>
          <span class="phase-label">{phaseLabel}</span>
        </span>
      {:else if turn}
        <span class="da-badge" style="color: #f87171">DA: {fmtSig(turn.da)}</span>
      {/if}
      {#if !isLive}
        <button class="live-btn" on:click={goLive}>LIVE</button>
      {:else if $torchTunerConnected}
        <span class="live-dot"></span>
      {/if}
      <span class="conn-dot" class:connected={$torchTunerConnected}></span>
      <button class="nav-link" on:click={() => currentView.set('torch-tuner')}>Torch Tuner &rarr;</button>
    </div>
  </div>

  <!-- Session vitals dashboard strip -->
  {#if turns.length > 0}
    <SessionVitals {turns} {zoneSummaries} {turn} {selectedSignal} />
  {/if}

  <!-- Main layout -->
  <div class="atlas-body">
    <!-- Left panel: tabbed (Zones / Aggregates) + pinned learning indicator + controls -->
    <div class="left-panel">
      <div class="panel-tabs">
        <button class="panel-tab" class:active={leftTab === 'zones'} on:click={() => leftTab = 'zones'}>Zones</button>
        <button class="panel-tab" class:active={leftTab === 'aggregates'} on:click={() => leftTab = 'aggregates'}>Agg</button>
      </div>

      <div class="tab-content">
        <div style:display={leftTab === 'zones' ? 'contents' : 'none'}>
          <ZoneCards
            zones={zoneSummaries}
            {selectedLayer}
            on:zoneClick={handleZoneClick}
          />
        </div>
        <div style:display={leftTab === 'aggregates' ? 'contents' : 'none'}>
          <AnomalyLog {turns} {selectedSignal} on:jumpToTurn={(e) => turnIdx = e.detail} />
          <AggregatesPanel
            {turn}
            {prevTurn}
            {turns}
            {activeTurnIdx}
          />
        </div>
      </div>

      <LearningIndicator {turns} activeTurn={activeTurnIdx} />

      <div class="controls">
        <label class="control-toggle">
          <input type="checkbox" bind:checked={showParticles} />
          <span>Particles</span>
        </label>
      </div>
    </div>

    <!-- Center: 3D viewport -->
    <div class="center-viewport">
      <TransformerTower
        {layerData}
        {selectedSignal}
        {selectedLayer}
        {showParticles}
        on:layerSelect={handleLayerSelect}
      />
      {#if turns.length === 0}
        <div class="empty-overlay">
          <p>No signal data yet.</p>
          <p class="hint">Navigate to <button class="inline-link" on:click={() => currentView.set('torch-tuner')}>Torch Tuner</button> and send a prompt to begin.</p>
        </div>
      {:else}
        <div class="scope-dock">
          <OscilloscopeTrace
            {turns}
            {activeTurnIdx}
            {selectedSignal}
            {selectedLayer}
            accentColor={scopeAccent}
          />
        </div>
      {/if}
    </div>

    <!-- Right panel: tabbed (Inspector / Correlation / Profiles) -->
    <div class="right-panel">
      <div class="panel-tabs">
        <button class="panel-tab" class:active={rightTab === 'inspector'} on:click={() => rightTab = 'inspector'}>Insp</button>
        <button class="panel-tab" class:active={rightTab === 'correlation'} on:click={() => rightTab = 'correlation'}>Corr</button>
        <button class="panel-tab" class:active={rightTab === 'profiles'} on:click={() => rightTab = 'profiles'}>Prof</button>
        <button class="panel-tab" class:active={rightTab === 'spectrogram'} on:click={() => rightTab = 'spectrogram'}>Spec</button>
        <button class="panel-tab" class:active={rightTab === 'map'} on:click={() => rightTab = 'map'}>Map</button>
      </div>

      <div class="tab-content">
        <div style:display={rightTab === 'inspector' ? 'contents' : 'none'}>
          <LayerInspector
            layer={selectedLayerData}
            prevLayer={prevSelectedLayerData}
            {turns}
            layerIdx={selectedLayer}
            signal={selectedSignal}
          />
        </div>
        <div style:display={rightTab === 'correlation' ? 'contents' : 'none'}>
          {#if layerData.length > 0}
            <CorrelationHeatmap {layerData} />
          {:else}
            <div class="tab-empty">No layer data for correlation.</div>
          {/if}
        </div>
        <div style:display={rightTab === 'profiles' ? 'contents' : 'none'}>
          <SignalProfiles {layerData} />
        </div>
        <div style:display={rightTab === 'spectrogram' ? 'contents' : 'none'}>
          <SpectrogramView {turns} {activeTurnIdx} />
        </div>
        <div style:display={rightTab === 'map' ? 'contents' : 'none'}>
          <TopographicMinimap zones={zoneSummaries} {selectedLayer} />
          <ConnectivityArcs {turns} {selectedSignal} />
        </div>
      </div>
    </div>
  </div>

  <!-- Footer -->
  <div class="atlas-footer">
    {#if turn}
      <span class="footer-da" style="color: #f87171">DA: {fmtSig(turn.da)}</span>
      <span class="footer-sep">|</span>
      <div class="footer-channels">
        {#each zoneSummaries as z}
          <span class="footer-channel">
            <span class="channel-dot" style="background: {z.color}; box-shadow: 0 0 4px {z.color}"></span>
            <span class="channel-label" style="color: {z.color}">{z.name}</span>
            <span class="channel-value">{fmtSig(z.avg)}</span>
          </span>
        {/each}
      </div>
      <span class="footer-sep">|</span>
      <span class="footer-status">
        {#if phaseLabel}
          <span class="footer-phase">{phaseLabel}...</span>
        {:else}
          {$torchTunerConnected ? 'Connected' : 'Disconnected'}
        {/if}
      </span>
    {:else}
      <span class="footer-status">Awaiting signal data...</span>
    {/if}
  </div>
</div>

<style>
  .signal-atlas {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary);
    overflow: hidden;
  }

  /* Header */
  .atlas-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 16px;
    border-bottom: 1px solid var(--border-primary);
    background: var(--bg-secondary);
    box-shadow: 0 1px 0 rgba(68, 170, 153, 0.08) inset;
    flex-shrink: 0;
  }

  .header-left, .header-right {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .atlas-title {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
    color: var(--text-primary);
  }

  .turn-nav {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .nav-btn {
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    color: var(--text-secondary);
    border-radius: 4px;
    padding: 2px 8px;
    cursor: pointer;
    font-size: 12px;
  }

  .nav-btn:disabled {
    opacity: 0.3;
    cursor: default;
  }

  .turn-label {
    font-size: 12px;
    font-family: monospace;
    color: var(--text-muted);
  }

  .signal-select {
    background: var(--bg-tertiary);
    border: 1px solid var(--border-secondary);
    color: var(--text-secondary);
    border-radius: 4px;
    padding: 3px 8px;
    font-size: 11px;
  }

  .no-data-badge {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: #d9a441;
    background: rgba(217, 164, 65, 0.12);
    border: 1px solid rgba(217, 164, 65, 0.3);
    border-radius: 4px;
    padding: 2px 8px;
  }

  .da-badge {
    font-weight: bold;
    font-family: monospace;
    font-size: 13px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 2px 8px;
    border-radius: 4px;
    background: rgba(248, 113, 113, 0.1);
    border: 1px solid rgba(248, 113, 113, 0.35);
  }

  .da-badge::before {
    content: '';
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #f87171;
    box-shadow: 0 0 5px #f87171;
    flex-shrink: 0;
  }

  .conn-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #666;
  }

  .conn-dot.connected {
    background: #4ade80;
    box-shadow: 0 0 6px #4ade80;
  }

  .nav-link {
    background: none;
    border: 1px solid var(--border-secondary);
    color: var(--text-muted);
    border-radius: 4px;
    padding: 3px 10px;
    font-size: 11px;
    cursor: pointer;
  }

  .nav-link:hover {
    color: var(--text-primary);
    border-color: var(--accent-primary);
  }

  /* Body layout */
  .atlas-body {
    flex: 1;
    display: flex;
    min-height: 0;
  }

  .left-panel {
    width: 260px;
    flex-shrink: 0;
    padding: 12px;
    border-right: 1px solid var(--border-primary);
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow: hidden;
  }

  .center-viewport {
    flex: 1;
    position: relative;
    min-width: 0;
  }

  .right-panel {
    width: 320px;
    flex-shrink: 0;
    padding: 12px;
    border-left: 1px solid var(--border-primary);
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow: hidden;
  }

  /* Panel tabs */
  .panel-tabs {
    display: flex;
    gap: 0;
    border-radius: 4px;
    overflow: hidden;
    border: 1px solid var(--border-secondary);
    flex-shrink: 0;
  }

  .panel-tab {
    flex: 1;
    padding: 4px 8px;
    font-size: 10px;
    font-weight: 600;
    text-align: center;
    border: none;
    border-right: 1px solid var(--border-secondary);
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.15s;
  }

  .panel-tab:last-child {
    border-right: none;
  }

  .panel-tab:hover {
    color: var(--text-primary);
    background: var(--bg-elevated, #252525);
  }

  .panel-tab.active {
    background: var(--bg-elevated, #252525);
    color: var(--text-primary);
    box-shadow: inset 0 -2px 0 var(--accent-primary, #4a9);
  }

  /* Tab content */
  .tab-content {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
  }

  .tab-empty {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 80px;
    color: var(--text-disabled);
    font-size: 11px;
  }

  .empty-overlay {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    font-size: 14px;
    pointer-events: none;
  }

  .empty-overlay p { margin: 4px 0; }

  .empty-overlay .hint {
    font-size: 12px;
    pointer-events: auto;
  }

  .scope-dock {
    position: absolute;
    left: 12px;
    right: 12px;
    bottom: 12px;
    pointer-events: none;
    max-width: 480px;
  }

  .scope-dock :global(.scope-panel) {
    pointer-events: auto;
    background: rgba(13, 13, 18, 0.88);
    backdrop-filter: blur(4px);
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.4);
  }

  .inline-link {
    background: none;
    border: none;
    color: var(--accent-primary);
    cursor: pointer;
    text-decoration: underline;
    font-size: 12px;
    padding: 0;
  }

  /* Controls */
  .controls {
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex-shrink: 0;
  }

  .control-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-muted);
    cursor: pointer;
  }

  .control-toggle input {
    accent-color: var(--accent-primary);
  }

  /* Footer */
  .atlas-footer {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 16px;
    border-top: 1px solid var(--border-primary);
    background: var(--bg-secondary);
    box-shadow: 0 -1px 0 rgba(68, 170, 153, 0.08) inset;
    font-size: 11px;
    font-family: monospace;
    flex-shrink: 0;
  }

  .footer-da { font-weight: bold; letter-spacing: 0.3px; }
  .footer-sep { color: var(--text-disabled); }
  .footer-status { color: var(--text-muted); margin-left: auto; }
  .footer-phase { color: #fb923c; }

  /* Monitor-style channel strip — polygraph/chart-recorder inspired:
     each zone reads like a labeled channel with its own indicator light. */
  .footer-channels {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .footer-channel {
    display: flex;
    align-items: center;
    gap: 5px;
  }

  .channel-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .channel-label {
    font-weight: 700;
    letter-spacing: 0.3px;
  }

  .channel-value {
    color: var(--text-secondary, #ccc);
  }

  /* Phase indicator */
  .phase-indicator {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .phase-spinner {
    width: 10px;
    height: 10px;
    border: 2px solid rgba(251, 146, 60, 0.3);
    border-top-color: #fb923c;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
  }

  .phase-label {
    font-size: 11px;
    color: #fb923c;
    font-weight: 500;
  }

  /* Live indicator */
  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #f87171;
    box-shadow: 0 0 6px #f87171;
    animation: pulse-live 2s ease-in-out infinite;
  }

  .live-btn {
    font-size: 9px;
    font-weight: 700;
    padding: 2px 6px;
    background: rgba(248, 113, 113, 0.15);
    border: 1px solid #f87171;
    border-radius: 3px;
    color: #f87171;
    cursor: pointer;
    letter-spacing: 0.5px;
  }

  .live-btn:hover {
    background: rgba(248, 113, 113, 0.3);
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  @keyframes pulse-live {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.4; }
  }
</style>
