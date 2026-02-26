<script>
  /**
   * PacketBrowser — session/turn browser + raw signal array renderer.
   *
   * Two-phase navigation:
   *   Phase 1: Session list (from ttListPacketSessions)
   *   Phase 2: Turn list + signal viewer (from ttListPackets + ttLoadPacket)
   */
  import { onMount } from 'svelte';
  import { ttListPacketSessions, ttListPackets, ttLoadPacket } from '../../lib/torchTunerApi.js';
  import { ZONE_COLORS, zoneForLayer } from '../../lib/zoneConstants.js';

  export let currentSessionId = '';

  // Signal section definitions for auto-discovery rendering
  const SIGNAL_SECTIONS = [
    { key: 'layer_stats',        label: 'KV Cache',     color: '#4ade80', alias: null },
    { key: 'attn_stats',         label: 'Attention',     color: '#fb923c', alias: 'attention_stats' },
    { key: 'residual_stats',     label: 'Residual',      color: '#a78bfa', alias: null },
    { key: 'gate_stats',         label: 'MLP Gate',      color: '#2dd4bf', alias: null },
    { key: 'rmsnorm_stats',      label: 'RMS Norm',      color: '#94a3b8', alias: null },
    { key: 'q_proj_stats',       label: 'Q Projection',  color: '#60a5fa', alias: null },
    { key: 'logit_lens_stats',   label: 'Logit Lens',    color: '#fbbf24', alias: null },
    { key: 'entropy_lens_stats', label: 'Entropy Lens',  color: '#e879f9', alias: null },
    { key: 'spectral_stats',     label: 'Spectral',      color: '#38bdf8', alias: null },
  ];

  let sessions = [];
  let loading = false;
  let error = null;

  // Phase 2 state
  let selectedSession = null;
  let turns = [];
  let loadingTurns = false;

  // Signal viewer state
  let loadedTurnIdx = null;
  let loadedInternals = null;
  let loadingPacket = false;
  let expandedSections = {};

  function fmtSig(v) {
    if (v == null) return '—';
    if (typeof v !== 'number') return String(v);
    if (v === 0) return '0';
    const abs = Math.abs(v);
    if (abs >= 0.01) return v.toFixed(5);
    if (abs >= 0.0001) return v.toFixed(6);
    return v.toExponential(2);
  }

  function fmtBytes(bytes) {
    if (bytes < 1024) return `${bytes} B`;
    return `${(bytes / 1024).toFixed(1)} KB`;
  }

  function fmtDate(ts) {
    if (!ts) return '';
    try {
      const d = new Date(ts);
      return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
        + ' ' + d.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
    } catch { return ts; }
  }

  function truncate(s, max) {
    if (!s) return '';
    return s.length > max ? s.slice(0, max) + '...' : s;
  }

  async function loadSessions() {
    loading = true;
    error = null;
    try {
      sessions = await ttListPacketSessions();
    } catch (e) {
      error = e.toString();
      sessions = [];
    } finally {
      loading = false;
    }
  }

  async function selectSession(sid) {
    selectedSession = sid;
    loadedTurnIdx = null;
    loadedInternals = null;
    expandedSections = {};
    loadingTurns = true;
    try {
      turns = await ttListPackets(sid);
    } catch (e) {
      error = e.toString();
      turns = [];
    } finally {
      loadingTurns = false;
    }
  }

  function goBack() {
    selectedSession = null;
    turns = [];
    loadedTurnIdx = null;
    loadedInternals = null;
    expandedSections = {};
  }

  async function loadTurn(turnIdx) {
    if (loadedTurnIdx === turnIdx) {
      // Toggle off
      loadedTurnIdx = null;
      loadedInternals = null;
      return;
    }
    loadingPacket = true;
    try {
      loadedInternals = await ttLoadPacket(selectedSession, turnIdx);
      loadedTurnIdx = turnIdx;
      expandedSections = {};
    } catch (e) {
      error = e.toString();
    } finally {
      loadingPacket = false;
    }
  }

  function toggleSection(key) {
    expandedSections = { ...expandedSections, [key]: !expandedSections[key] };
  }

  // Auto-discover numeric columns from the first entry of an array
  function discoverColumns(arr) {
    if (!arr || arr.length === 0) return [];
    const first = arr[0];
    return Object.keys(first).filter(k => {
      const v = first[k];
      return typeof v === 'number' && k !== 'layer_idx';
    });
  }

  // Find which signal sections are present in loaded internals
  function presentSections(data) {
    if (!data) return [];
    return SIGNAL_SECTIONS.filter(s => {
      const arr = data[s.key] || (s.alias && data[s.alias]);
      return Array.isArray(arr) && arr.length > 0;
    });
  }

  // Get the array data for a section (checking alias)
  function sectionData(data, section) {
    return data[section.key] || (section.alias && data[section.alias]) || [];
  }

  // Zone background tint (very subtle)
  function zoneRowBg(layerIdx) {
    if (layerIdx == null) return 'transparent';
    const zone = zoneForLayer(layerIdx);
    const color = ZONE_COLORS[zone];
    return color ? color + '0a' : 'transparent'; // 4% alpha
  }

  onMount(loadSessions);
</script>

<div class="packet-browser">
  {#if error}
    <div class="error">{error}</div>
  {/if}

  {#if !selectedSession}
    <!-- Phase 1: Session list -->
    <div class="phase-header">
      <span class="phase-title">Signal Packets</span>
      <button class="refresh-btn" on:click={loadSessions} disabled={loading}>
        {loading ? '...' : '↻'}
      </button>
    </div>

    {#if loading}
      <div class="empty">Loading sessions...</div>
    {:else if sessions.length === 0}
      <div class="empty">No stored packets yet. Send prompts to capture signal packets.</div>
    {:else}
      <div class="session-list">
        {#each sessions as s}
          <button
            class="session-row"
            class:current={s.session_id === currentSessionId}
            on:click={() => selectSession(s.session_id)}
          >
            <span class="sid">{truncate(s.session_id, 12)}</span>
            <span class="turn-count">{s.turn_count} turn{s.turn_count !== 1 ? 's' : ''}</span>
            <span class="date">{fmtDate(s.last_timestamp)}</span>
          </button>
        {/each}
      </div>
    {/if}

  {:else}
    <!-- Phase 2: Turn list + signal viewer -->
    <div class="phase-header">
      <button class="back-btn" on:click={goBack}>← Sessions</button>
      <span class="phase-title">{truncate(selectedSession, 16)}</span>
    </div>

    {#if loadingTurns}
      <div class="empty">Loading turns...</div>
    {:else}
      <!-- Turn list (top) -->
      <div class="turn-list" class:has-viewer={loadedInternals != null}>
        {#each turns as t}
          <button
            class="turn-row"
            class:active={loadedTurnIdx === t.turn_idx}
            on:click={() => loadTurn(t.turn_idx)}
          >
            <span class="turn-idx">#{t.turn_idx}</span>
            <span class="turn-prompt">{truncate(t.prompt, 40)}</span>
            <span class="turn-meta">
              <span class="turn-size">{fmtBytes(t.compressed_bytes)}</span>
              <span class="turn-time">{t.elapsed_secs.toFixed(1)}s</span>
            </span>
          </button>
        {/each}
      </div>

      {#if loadingPacket}
        <div class="empty">Loading packet...</div>
      {/if}

      <!-- Signal viewer (bottom) -->
      {#if loadedInternals}
        <div class="signal-viewer">
          <!-- zone_summary badges if present -->
          {#if loadedInternals.zone_summary}
            <div class="zone-badges">
              {#each Object.entries(loadedInternals.zone_summary) as [zone, val]}
                <span class="zone-badge" style="background: {ZONE_COLORS[zone] || '#666'}20; color: {ZONE_COLORS[zone] || '#999'}; border: 1px solid {ZONE_COLORS[zone] || '#666'}40">
                  {zone}: {fmtSig(val)}
                </span>
              {/each}
            </div>
          {/if}

          {#each presentSections(loadedInternals) as section}
            {@const arr = sectionData(loadedInternals, section)}
            {@const cols = discoverColumns(arr)}
            <div class="sig-section">
              <button class="sig-section-header" on:click={() => toggleSection(section.key)}>
                <span class="sig-dot" style="background: {section.color}"></span>
                <span class="sig-label">{section.label}</span>
                <span class="sig-count">{arr.length} layers</span>
                <span class="sig-chevron">{expandedSections[section.key] ? '▾' : '▸'}</span>
              </button>

              {#if expandedSections[section.key]}
                <div class="sig-table-wrap">
                  <table class="sig-table">
                    <thead>
                      <tr>
                        <th class="col-layer">L</th>
                        {#each cols as col}
                          <th>{col}</th>
                        {/each}
                      </tr>
                    </thead>
                    <tbody>
                      {#each arr as row}
                        <tr style="background: {zoneRowBg(row.layer_idx)}">
                          <td class="col-layer">{row.layer_idx ?? '—'}</td>
                          {#each cols as col}
                            <td class="num">{fmtSig(row[col])}</td>
                          {/each}
                        </tr>
                      {/each}
                    </tbody>
                  </table>
                </div>
              {/if}
            </div>
          {/each}

          {#if presentSections(loadedInternals).length === 0}
            <div class="empty">No recognized signal arrays in this packet.</div>
          {/if}
        </div>
      {/if}
    {/if}
  {/if}
</div>

<style>
  .packet-browser {
    display: flex;
    flex-direction: column;
    height: 100%;
    font-size: 11px;
    font-family: monospace;
  }

  .error {
    padding: 4px 8px;
    font-size: 10px;
    color: #f87171;
    background: rgba(248, 113, 113, 0.08);
    border-radius: 3px;
    margin-bottom: 4px;
  }

  .phase-header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    margin-bottom: 4px;
  }

  .phase-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .refresh-btn, .back-btn {
    font-size: 10px;
    padding: 2px 6px;
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    background: var(--bg-tertiary);
    color: var(--text-muted);
    cursor: pointer;
    font-family: monospace;
  }

  .refresh-btn:hover, .back-btn:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .empty {
    color: var(--text-disabled);
    font-size: 11px;
    text-align: center;
    padding: 20px 8px;
  }

  /* Session list */
  .session-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .session-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border: 1px solid var(--border-secondary);
    border-radius: 3px;
    background: var(--bg-tertiary);
    color: var(--text-secondary);
    cursor: pointer;
    text-align: left;
    font-family: monospace;
    font-size: 10px;
    transition: all 0.15s;
  }

  .session-row:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .session-row.current {
    border-color: rgba(96, 165, 250, 0.4);
    background: rgba(96, 165, 250, 0.06);
  }

  .sid {
    font-weight: 600;
    flex-shrink: 0;
    color: var(--text-primary);
  }

  .turn-count {
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .date {
    color: var(--text-disabled);
    margin-left: auto;
    flex-shrink: 0;
    font-size: 9px;
  }

  /* Turn list */
  .turn-list {
    display: flex;
    flex-direction: column;
    gap: 1px;
    max-height: 50%;
    overflow-y: auto;
  }

  .turn-list.has-viewer {
    max-height: 30%;
  }

  .turn-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px;
    border: none;
    border-left: 2px solid transparent;
    background: var(--bg-tertiary);
    color: var(--text-secondary);
    cursor: pointer;
    text-align: left;
    font-family: monospace;
    font-size: 10px;
    transition: all 0.1s;
  }

  .turn-row:hover {
    background: var(--bg-hover);
  }

  .turn-row.active {
    border-left-color: #60a5fa;
    background: rgba(96, 165, 250, 0.08);
  }

  .turn-idx {
    font-weight: 600;
    color: var(--text-muted);
    flex-shrink: 0;
    min-width: 24px;
  }

  .turn-prompt {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .turn-meta {
    display: flex;
    gap: 6px;
    flex-shrink: 0;
    color: var(--text-disabled);
    font-size: 9px;
  }

  /* Signal viewer */
  .signal-viewer {
    flex: 1;
    overflow-y: auto;
    border-top: 1px solid var(--border-secondary);
    padding-top: 4px;
    margin-top: 4px;
  }

  .zone-badges {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 6px;
  }

  .zone-badge {
    font-size: 9px;
    padding: 1px 6px;
    border-radius: 3px;
    font-weight: 600;
  }

  .sig-section {
    margin-bottom: 2px;
  }

  .sig-section-header {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 4px 6px;
    border: none;
    background: var(--bg-tertiary);
    color: var(--text-secondary);
    cursor: pointer;
    font-family: monospace;
    font-size: 10px;
    text-align: left;
    border-radius: 2px;
    transition: background 0.1s;
  }

  .sig-section-header:hover {
    background: var(--bg-hover);
  }

  .sig-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .sig-label {
    font-weight: 600;
  }

  .sig-count {
    color: var(--text-disabled);
    font-size: 9px;
    margin-left: auto;
  }

  .sig-chevron {
    font-size: 8px;
    color: var(--text-disabled);
  }

  .sig-table-wrap {
    overflow-x: auto;
    max-height: 300px;
    overflow-y: auto;
  }

  .sig-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 9px;
  }

  .sig-table th {
    position: sticky;
    top: 0;
    background: var(--bg-secondary);
    padding: 2px 4px;
    text-align: right;
    font-weight: 600;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-secondary);
    white-space: nowrap;
  }

  .sig-table td {
    padding: 1px 4px;
    border-bottom: 1px solid var(--border-secondary);
  }

  .sig-table .col-layer {
    text-align: center;
    font-weight: 600;
    color: var(--text-muted);
    width: 24px;
  }

  .sig-table .num {
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--text-secondary);
  }
</style>
