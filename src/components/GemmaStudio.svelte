<script>
  /**
   * GemmaStudio - Layer Multiplier Matrix
   * 
   * Interactive grid for amplifying/dampening Gemma 4 projection layers.
   * 60 layers × 3 components (gate_proj, up_proj, down_proj)
   */
  import { onMount } from 'svelte';

  // State
  let matrix = {};
  let selectedLayer = 1;
  let selectedComp = 'gate';
  let activeTarget = 'all'; // all, gate, up, down
  let layerNotes = {};
  let undoStack = [];
  let modified = 0;

  // Gemma 4 architecture constants
  const TOTAL_LAYERS = 60;
  const FULL_ATTN_LAYERS = new Set([6, 12, 18, 24, 30, 36, 42, 48, 54, 60]);
  const COMPONENTS = ['gate', 'up', 'down'];

  // Initialize blank matrix
  function blankMatrix() {
    const m = {};
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      m[`layer_${i}`] = { gate: 1.0, up: 1.0, down: 1.0 };
    }
    return m;
  }

  onMount(() => {
    loadState();
  });

  // Persistence (localStorage for now, can wire to Rust backend later)
  function loadState() {
    try {
      const saved = localStorage.getItem('gemma-studio-state');
      if (saved) {
        const data = JSON.parse(saved);
        matrix = data.matrix || blankMatrix();
        layerNotes = data.notes || {};
        undoStack = data.undoStack || [];
      } else {
        matrix = blankMatrix();
      }
    } catch {
      matrix = blankMatrix();
    }
    countModified();
  }

  function saveState() {
    localStorage.setItem('gemma-studio-state', JSON.stringify({
      matrix,
      notes: layerNotes,
      undoStack: undoStack.slice(-30),
    }));
    countModified();
  }

  function countModified() {
    let count = 0;
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      const l = matrix[`layer_${i}`];
      if (l.gate !== 1.0) count++;
      if (l.up !== 1.0) count++;
      if (l.down !== 1.0) count++;
    }
    modified = count;
  }

  // Undo
  function pushUndo() {
    undoStack = [...undoStack.slice(-29), JSON.parse(JSON.stringify(matrix))];
  }

  function undo() {
    if (undoStack.length === 0) return;
    matrix = undoStack.pop();
    undoStack = undoStack;
    saveState();
  }

  // Value modification
  function setValue(layer, comp, value) {
    pushUndo();
    const key = `layer_${layer}`;
    matrix[key][comp] = Math.round(Math.max(-5, Math.min(5, value)) * 10000) / 10000;
    matrix = matrix; // trigger reactivity
    saveState();
  }

  function nudge(layer, comp, delta) {
    const key = `layer_${layer}`;
    const current = matrix[key][comp];
    setValue(layer, comp, current + delta);
  }

  function resetCell(layer, comp) {
    setValue(layer, comp, 1.0);
  }

  function resetLayer(layer) {
    pushUndo();
    const key = `layer_${layer}`;
    matrix[key] = { gate: 1.0, up: 1.0, down: 1.0 };
    matrix = matrix;
    saveState();
  }

  function resetAll() {
    pushUndo();
    matrix = blankMatrix();
    saveState();
  }

  // Macros
  function applyGaussian(peak, intensity, sigma = 12) {
    pushUndo();
    const comps = activeTarget === 'all' ? COMPONENTS : [activeTarget];
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      const exp = -Math.pow((i - peak) / sigma, 2);
      const val = Math.round((1.0 + (intensity - 1.0) * Math.exp(exp)) * 10000) / 10000;
      for (const c of comps) {
        matrix[`layer_${i}`][c] = val;
      }
    }
    matrix = matrix;
    saveState();
  }

  function applyFlat(value) {
    pushUndo();
    const comps = activeTarget === 'all' ? COMPONENTS : [activeTarget];
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      for (const c of comps) {
        matrix[`layer_${i}`][c] = value;
      }
    }
    matrix = matrix;
    saveState();
  }

  function applyGradient(startVal, endVal) {
    pushUndo();
    const comps = activeTarget === 'all' ? COMPONENTS : [activeTarget];
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      const t = (i - 1) / 59;
      const val = Math.round((startVal + (endVal - startVal) * t) * 10000) / 10000;
      for (const c of comps) {
        matrix[`layer_${i}`][c] = val;
      }
    }
    matrix = matrix;
    saveState();
  }

  // Export
  function exportMatrix() {
    const exportData = {};
    for (let i = 1; i <= TOTAL_LAYERS; i++) {
      const key = `layer_${i}`;
      exportData[key] = {
        gate_proj: matrix[key].gate,
        up_proj: matrix[key].up,
        down_proj: matrix[key].down,
      };
    }
    const blob = new Blob([JSON.stringify(exportData, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `gemma4_multipliers_${new Date().toISOString().slice(0,19).replace(/[:-]/g,'')}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }

  // Color helpers
  function cellColor(val) {
    if (val === 1.0) return 'transparent';
    if (val > 1.0) return `rgba(76, 175, 80, ${Math.min((val - 1.0) * 2, 1.0)})`;
    return `rgba(244, 68, 68, ${Math.min((1.0 - val) * 2, 1.0)})`;
  }

  function cellTextColor(val) {
    if (val === 1.0) return '#666';
    if (val > 1.0) return '#4CAF50';
    return '#f44';
  }

  // Macro form state
  let gaussPeak = 30;
  let gaussIntensity = 1.15;
  let flatValue = 1.0;
  let gradStart = 1.0;
  let gradEnd = 1.15;
  let noteInput = '';

  function saveNote() {
    if (noteInput.trim()) {
      layerNotes[`layer_${selectedLayer}`] = noteInput.trim();
    } else {
      delete layerNotes[`layer_${selectedLayer}`];
    }
    layerNotes = layerNotes;
    saveState();
  }

  $: currentNote = layerNotes[`layer_${selectedLayer}`] || '';
  $: {
    noteInput = currentNote;
  }
  $: selectedData = matrix[`layer_${selectedLayer}`] || { gate: 1.0, up: 1.0, down: 1.0 };
</script>

<div class="gemma-studio">
  <!-- Header -->
  <div class="gs-header">
    <h2>✦ Gemma 4 — Layer Multiplier Studio</h2>
    <div class="gs-stats">
      <span class="stat">{modified}/180 modified</span>
      <span class="stat">Undo: {undoStack.length}</span>
      <button class="gs-btn gs-btn-sm" on:click={undo} disabled={undoStack.length === 0}>↩ Undo</button>
      <button class="gs-btn gs-btn-sm gs-btn-green" on:click={exportMatrix}>↓ Export</button>
      <button class="gs-btn gs-btn-sm gs-btn-red" on:click={resetAll}>Reset All</button>
    </div>
  </div>

  <div class="gs-body">
    <!-- Matrix Grid -->
    <div class="gs-grid">
      <div class="gs-table-header">
        <div class="gs-th gs-th-layer">Layer</div>
        <div class="gs-th">Gate Proj</div>
        <div class="gs-th">Up Proj</div>
        <div class="gs-th">Down Proj</div>
      </div>
      <div class="gs-table-body">
        {#each Array(TOTAL_LAYERS) as _, idx}
          {@const layer = idx + 1}
          {@const key = `layer_${layer}`}
          {@const data = matrix[key] || { gate: 1.0, up: 1.0, down: 1.0 }}
          {@const isFullAttn = FULL_ATTN_LAYERS.has(layer)}
          {@const isSelected = selectedLayer === layer}
          {@const hasNote = !!layerNotes[key]}
          <div
            class="gs-row"
            class:gs-row-selected={isSelected}
            class:gs-row-full-attn={isFullAttn}
            on:click={() => { selectedLayer = layer; }}
          >
            <div class="gs-cell gs-cell-layer">
              <span class="layer-num">L{String(layer).padStart(2, '0')}</span>
              {#if isFullAttn}<span class="attn-badge">◆</span>{/if}
              {#if hasNote}<span class="note-badge">📝</span>{/if}
            </div>
            {#each COMPONENTS as comp}
              {@const val = data[comp]}
              <div
                class="gs-cell gs-cell-value"
                class:gs-cell-active={isSelected && selectedComp === comp}
                style="background: {cellColor(val)}; color: {cellTextColor(val)}"
                on:click|stopPropagation={() => { selectedLayer = layer; selectedComp = comp; }}
              >
                <span class="cell-val">{val.toFixed(3)}</span>
                {#if val !== 1.0}
                  <span class="cell-bar">
                    {val > 1.0 ? '▸'.repeat(Math.min(Math.floor((val - 1) * 10), 5)) : '◂'.repeat(Math.min(Math.floor((1 - val) * 10), 5))}
                  </span>
                {/if}
              </div>
            {/each}
          </div>
        {/each}
      </div>
    </div>

    <!-- Sidebar -->
    <div class="gs-sidebar">
      <!-- Inspector -->
      <div class="gs-panel gs-inspector">
        <h3>◆ Layer {selectedLayer} Inspector</h3>
        <div class="inspector-type">
          {FULL_ATTN_LAYERS.has(selectedLayer) ? '🔵 Full Global Attention' : '⚪ Local/Sliding Window'}
        </div>
        <div class="inspector-values">
          {#each COMPONENTS as comp}
            {@const val = selectedData[comp]}
            <div class="inspector-row">
              <span class="inspector-label">{comp}:</span>
              <span class="inspector-val" style="color: {cellTextColor(val)}">{val.toFixed(4)}</span>
              <div class="inspector-nudge">
                <button on:click={() => nudge(selectedLayer, comp, -0.1)}>−.1</button>
                <button on:click={() => nudge(selectedLayer, comp, -0.01)}>−.01</button>
                <button on:click={() => nudge(selectedLayer, comp, 0.01)}>+.01</button>
                <button on:click={() => nudge(selectedLayer, comp, 0.1)}>+.1</button>
                <button on:click={() => resetCell(selectedLayer, comp)}>⟲</button>
              </div>
            </div>
          {/each}
        </div>
        <button class="gs-btn gs-btn-sm gs-btn-full" on:click={() => resetLayer(selectedLayer)}>Reset Layer {selectedLayer}</button>
      </div>

      <!-- Notes -->
      <div class="gs-panel">
        <h3>📝 Layer Note</h3>
        <input type="text" bind:value={noteInput} placeholder="Note for L{selectedLayer}..." on:keydown={(e) => e.key === 'Enter' && saveNote()} />
        <button class="gs-btn gs-btn-sm gs-btn-full" on:click={saveNote}>Save Note</button>
      </div>

      <!-- Target -->
      <div class="gs-panel">
        <h3>⊕ Target Component</h3>
        <div class="target-buttons">
          {#each ['all', 'gate', 'up', 'down'] as t}
            <button
              class="gs-btn gs-btn-sm"
              class:gs-btn-active={activeTarget === t}
              on:click={() => activeTarget = t}
            >{t.toUpperCase()}</button>
          {/each}
        </div>
      </div>

      <!-- Gaussian -->
      <div class="gs-panel">
        <h3>⟐ Gaussian</h3>
        <div class="macro-inputs">
          <label>Peak <input type="number" bind:value={gaussPeak} min="1" max="60" /></label>
          <label>Intensity <input type="number" bind:value={gaussIntensity} step="0.01" /></label>
        </div>
        <button class="gs-btn gs-btn-sm gs-btn-full gs-btn-orange" on:click={() => applyGaussian(gaussPeak, gaussIntensity)}>Apply Bell Curve</button>
      </div>

      <!-- Flat -->
      <div class="gs-panel">
        <h3>═ Flat Set</h3>
        <label>Value <input type="number" bind:value={flatValue} step="0.01" /></label>
        <button class="gs-btn gs-btn-sm gs-btn-full gs-btn-red" on:click={() => applyFlat(flatValue)}>Set All to {flatValue}</button>
      </div>

      <!-- Gradient -->
      <div class="gs-panel">
        <h3>⟋ Gradient</h3>
        <div class="macro-inputs">
          <label>Start <input type="number" bind:value={gradStart} step="0.01" /></label>
          <label>End <input type="number" bind:value={gradEnd} step="0.01" /></label>
        </div>
        <button class="gs-btn gs-btn-sm gs-btn-full gs-btn-green" on:click={() => applyGradient(gradStart, gradEnd)}>Apply Ramp</button>
      </div>
    </div>
  </div>
</div>

<style>
  .gemma-studio {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
  }

  .gs-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 20px;
    background: var(--bg-secondary, #0d0d12);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .gs-header h2 {
    margin: 0;
    font-size: 16px;
    color: var(--accent-primary, #4a9);
  }

  .gs-stats {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .stat {
    font-size: 11px;
    color: var(--text-disabled, #666);
  }

  .gs-body {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .gs-grid {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-right: 1px solid var(--border-primary, #1a1a24);
  }

  .gs-table-header {
    display: flex;
    background: var(--bg-tertiary, #1a1a24);
    border-bottom: 2px solid var(--border-primary, #1a1a24);
    position: sticky;
    top: 0;
  }

  .gs-th {
    flex: 1;
    padding: 8px 12px;
    font-size: 11px;
    font-weight: 700;
    color: var(--accent-primary, #4a9);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .gs-th-layer {
    width: 90px;
    flex: none;
  }

  .gs-table-body {
    overflow-y: auto;
    flex: 1;
  }

  .gs-row {
    display: flex;
    border-bottom: 1px solid var(--bg-tertiary, #1a1a24);
    cursor: pointer;
    transition: background 0.1s;
  }

  .gs-row:nth-child(even) {
    background: var(--bg-tertiary, #1a1a24);
  }

  .gs-row:hover {
    background: var(--bg-hover, rgba(255,255,255,0.05));
  }

  .gs-row-selected {
    background: var(--bg-hover, rgba(255,255,255,0.08)) !important;
    border-left: 3px solid var(--accent-primary, #4a9);
  }

  .gs-row-full-attn {
    border-left: 3px solid #60a5fa;
  }

  .gs-row-selected.gs-row-full-attn {
    border-left: 3px solid #facc15;
  }

  .gs-cell {
    flex: 1;
    padding: 6px 12px;
    font-size: 13px;
    display: flex;
    align-items: center;
  }

  .gs-cell-layer {
    width: 90px;
    flex: none;
    gap: 6px;
  }

  .layer-num {
    font-weight: 600;
    color: var(--text-primary, #fff);
  }

  .attn-badge {
    color: #60a5fa;
    font-size: 10px;
  }

  .note-badge {
    font-size: 10px;
  }

  .gs-cell-value {
    font-family: 'JetBrains Mono', monospace;
    justify-content: space-between;
    border-radius: 3px;
    margin: 1px 2px;
    transition: all 0.1s;
  }

  .gs-cell-active {
    outline: 2px solid var(--accent-primary, #4a9);
    outline-offset: -1px;
  }

  .cell-val {
    font-weight: 500;
  }

  .cell-bar {
    font-size: 10px;
    opacity: 0.7;
  }

  /* Sidebar */
  .gs-sidebar {
    width: 320px;
    overflow-y: auto;
    padding: 12px;
    background: var(--bg-tertiary, #1a1a24);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .gs-panel {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 12px;
  }

  .gs-panel h3 {
    margin: 0 0 8px 0;
    font-size: 12px;
    color: var(--text-muted, #888);
    font-weight: 600;
  }

  .gs-inspector {
    border-color: var(--accent-primary, #4a9);
  }

  .inspector-type {
    font-size: 11px;
    color: var(--text-disabled, #666);
    margin-bottom: 8px;
  }

  .inspector-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .inspector-label {
    width: 40px;
    font-size: 11px;
    color: var(--text-disabled, #666);
    text-transform: uppercase;
  }

  .inspector-val {
    width: 60px;
    font-size: 13px;
    font-weight: 600;
    font-family: 'JetBrains Mono', monospace;
  }

  .inspector-nudge {
    display: flex;
    gap: 2px;
  }

  .inspector-nudge button {
    padding: 2px 6px;
    font-size: 10px;
    background: var(--bg-tertiary, #1a1a24);
    color: var(--text-secondary, #ccc);
    border: none;
    border-radius: 3px;
    cursor: pointer;
  }

  .inspector-nudge button:hover {
    background: var(--bg-hover, rgba(255,255,255,0.08));
  }

  /* Buttons */
  .gs-btn {
    padding: 6px 12px;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-size: 11px;
    font-weight: 600;
    background: var(--bg-tertiary, #1a1a24);
    color: var(--text-secondary, #ccc);
    transition: background 0.1s;
  }

  .gs-btn:hover { background: var(--bg-hover, rgba(255,255,255,0.08)); }
  .gs-btn:disabled { opacity: 0.4; cursor: default; }
  .gs-btn-sm { padding: 4px 10px; font-size: 10px; }
  .gs-btn-full { width: 100%; margin-top: 6px; }
  .gs-btn-green { background: rgba(76, 175, 80, 0.15); color: var(--accent-success, #4CAF50); }
  .gs-btn-green:hover { background: rgba(76, 175, 80, 0.25); }
  .gs-btn-red { background: rgba(244, 68, 68, 0.12); color: var(--accent-error, #f44); }
  .gs-btn-red:hover { background: rgba(244, 68, 68, 0.22); }
  .gs-btn-orange { background: rgba(255, 170, 0, 0.12); color: var(--accent-warning, #fa0); }
  .gs-btn-orange:hover { background: rgba(255, 170, 0, 0.22); }
  .gs-btn-active { background: var(--accent-primary, #4a9); color: var(--bg-primary, #08080c); }

  .target-buttons {
    display: flex;
    gap: 4px;
  }

  .macro-inputs {
    display: flex;
    gap: 8px;
    margin-bottom: 6px;
  }

  .macro-inputs label, .gs-panel > label {
    font-size: 10px;
    color: var(--text-disabled, #666);
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
  }

  input[type="number"], input[type="text"] {
    background: var(--bg-primary, #08080c);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 4px;
    padding: 6px 8px;
    color: var(--text-primary, #fff);
    font-size: 12px;
    font-family: 'JetBrains Mono', monospace;
    width: 100%;
    box-sizing: border-box;
  }

  input:focus {
    outline: none;
    border-color: var(--accent-primary, #4a9);
  }
</style>
