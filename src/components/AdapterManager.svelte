<script>
  /**
   * AdapterManager - LoRA adapter management
   *
   * Features:
   * - List saved adapters
   * - Save current state as new adapter
   * - Load adapters for comparison
   * - View adapter lineage (parent-child relationships)
   * - Compare adapter metrics
   *
   * Error Handling Convention:
   * - onMount initialization: try/catch with console.error (graceful degradation)
   * - User actions (save/load/export): try/catch with alert for user feedback
   * - Background operations: try/catch with console.error
   */

  import { onMount } from 'svelte';
  import { listAdapters, saveAdapter, loadAdapter, getAdapterStats, exportAdapter } from '../lib/api.js';
  import { activeDiscourse, discourseTurns, totalDelta } from '../lib/stores.js';

  let adapters = [];
  let showSaveModal = false;
  let saveName = '';
  let saveNotes = '';
  let selectedAdapter = null;
  let compareMode = false;
  let compareAdapters = [];
  let adapterStats = null;
  let loadingStats = false;
  let showExportModal = false;
  let exportFormat = 'safetensors';

  onMount(async () => {
    try {
      adapters = await listAdapters();
    } catch (e) {
      // Initialization error - log but allow UI to render with empty list
      console.error('Failed to load adapters:', e);
    }
  });

  async function handleLoadAdapter() {
    if (!selectedAdapter) return;

    try {
      const metadata = await loadAdapter(selectedAdapter.path);
      alert(`Loaded adapter: ${selectedAdapter.name}\nTurns: ${metadata.turn_count}\nDelta: ${metadata.total_delta}`);
    } catch (err) {
      alert(`Failed to load adapter: ${err}`);
    }
  }

  async function loadAdapterStats() {
    if (!selectedAdapter || loadingStats) return;

    loadingStats = true;
    try {
      const [metadata, stats] = await getAdapterStats(selectedAdapter.path);
      adapterStats = stats;
    } catch (err) {
      console.error('Failed to load adapter stats:', err);
      adapterStats = null;
    } finally {
      loadingStats = false;
    }
  }

  async function handleExport() {
    if (!selectedAdapter) return;

    const outputPath = selectedAdapter.path.replace('.safetensors', `.${exportFormat === 'pytorch' ? 'pth' : exportFormat}`);

    try {
      await exportAdapter(selectedAdapter.path, outputPath, exportFormat);
      alert(`Exported to: ${outputPath}`);
    } catch (err) {
      alert(`Export: ${err}`);
    }

    showExportModal = false;
  }

  async function handleSave() {
    if (!saveName.trim()) return;

    try {
      const adapter = await saveAdapter(
        saveName,
        $activeDiscourse?.id,
        $discourseTurns.length,
        $totalDelta,
        saveNotes || null
      );

      adapters = [adapter, ...adapters];
      showSaveModal = false;
      saveName = '';
      saveNotes = '';
    } catch (e) {
      // User action failed - provide feedback via alert
      alert(`Failed to save adapter: ${e}`);
    }
  }

  function selectAdapter(adapter) {
    if (compareMode) {
      const idx = compareAdapters.findIndex(a => a.id === adapter.id);
      if (idx >= 0) {
        compareAdapters = compareAdapters.filter(a => a.id !== adapter.id);
      } else if (compareAdapters.length < 3) {
        compareAdapters = [...compareAdapters, adapter];
      }
    } else {
      const isNewSelection = selectedAdapter?.id !== adapter.id;
      selectedAdapter = isNewSelection ? adapter : null;
      if (isNewSelection) {
        loadAdapterStats();
      } else {
        adapterStats = null;
      }
    }
  }

  function toggleCompareMode() {
    compareMode = !compareMode;
    if (!compareMode) {
      compareAdapters = [];
    }
  }

  function formatDate(dateStr) {
    return new Date(dateStr).toLocaleString();
  }

  function formatDelta(delta) {
    if (delta < 0.0001) return delta.toExponential(2);
    return delta.toFixed(6);
  }
</script>

<div class="adapter-manager">
  <div class="header">
    <h3>Adapter Manager</h3>
    <div class="actions">
      <button
        class="compare-btn"
        class:active={compareMode}
        on:click={toggleCompareMode}
      >
        {compareMode ? `Compare (${compareAdapters.length}/3)` : 'Compare'}
      </button>
      <button class="save-btn" on:click={() => showSaveModal = true}>
        Save Adapter
      </button>
    </div>
  </div>

  <div class="content">
    {#if adapters.length === 0}
      <div class="empty-state">
        <span class="icon">💾</span>
        <h4>No Saved Adapters</h4>
        <p>Save your first adapter after running a discourse.</p>
      </div>
    {:else}
      <div class="adapter-list">
        {#each adapters as adapter}
          <div
            class="adapter-card"
            class:selected={selectedAdapter?.id === adapter.id}
            class:comparing={compareAdapters.some(a => a.id === adapter.id)}
            on:click={() => selectAdapter(adapter)}
          >
            <div class="card-header">
              <div class="adapter-name">{adapter.name}</div>
              {#if compareMode && compareAdapters.some(a => a.id === adapter.id)}
                <span class="compare-badge">
                  {compareAdapters.findIndex(a => a.id === adapter.id) + 1}
                </span>
              {/if}
            </div>

            <div class="adapter-stats">
              <div class="stat">
                <span class="label">Turns</span>
                <span class="value">{adapter.turn_count}</span>
              </div>
              <div class="stat">
                <span class="label">Delta</span>
                <span class="value">{formatDelta(adapter.total_delta)}</span>
              </div>
            </div>

            <div class="adapter-meta">
              <span class="date">{formatDate(adapter.created_at)}</span>
            </div>

            {#if adapter.notes}
              <div class="adapter-notes">{adapter.notes}</div>
            {/if}

            {#if adapter.parent_id}
              <div class="lineage">
                Parent: {adapters.find(a => a.id === adapter.parent_id)?.name || 'Unknown'}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/if}

    {#if selectedAdapter && !compareMode}
      <div class="detail-panel">
        <h4>Adapter Details</h4>
        <div class="detail-content">
          <div class="detail-row">
            <span class="label">Name</span>
            <span class="value">{selectedAdapter.name}</span>
          </div>
          <div class="detail-row">
            <span class="label">Path</span>
            <span class="value path">{selectedAdapter.path}</span>
          </div>
          <div class="detail-row">
            <span class="label">Turns</span>
            <span class="value">{selectedAdapter.turn_count}</span>
          </div>
          <div class="detail-row">
            <span class="label">Total Delta</span>
            <span class="value">{formatDelta(selectedAdapter.total_delta)}</span>
          </div>
          <div class="detail-row">
            <span class="label">Created</span>
            <span class="value">{formatDate(selectedAdapter.created_at)}</span>
          </div>
          {#if selectedAdapter.notes}
            <div class="detail-row">
              <span class="label">Notes</span>
              <span class="value">{selectedAdapter.notes}</span>
            </div>
          {/if}

          {#if adapterStats}
            <div class="stats-section">
              <h5>Weight Statistics</h5>
              <div class="detail-row">
                <span class="label">Total Parameters</span>
                <span class="value">{adapterStats.total_parameters.toLocaleString()}</span>
              </div>
              <div class="detail-row">
                <span class="label">L1 Norm</span>
                <span class="value">{adapterStats.l1_norm.toFixed(4)}</span>
              </div>
              <div class="detail-row">
                <span class="label">L2 Norm</span>
                <span class="value">{adapterStats.l2_norm.toFixed(4)}</span>
              </div>
              <div class="detail-row">
                <span class="label">Sparsity</span>
                <span class="value">{(adapterStats.sparsity * 100).toFixed(2)}%</span>
              </div>
              <div class="detail-row">
                <span class="label">Max Weight</span>
                <span class="value">{adapterStats.max_abs_weight.toFixed(6)}</span>
              </div>
              <div class="detail-row">
                <span class="label">Mean Weight</span>
                <span class="value">{adapterStats.mean_abs_weight.toFixed(6)}</span>
              </div>
              <div class="detail-row">
                <span class="label">Layer Count</span>
                <span class="value">{adapterStats.layer_count}</span>
              </div>
            </div>
          {/if}

          <div class="detail-actions">
            <button class="action-btn" on:click={handleLoadAdapter}>Load Adapter</button>
            <button class="action-btn secondary" on:click={() => showExportModal = true}>Export</button>
          </div>
        </div>
      </div>
    {/if}

    {#if compareMode && compareAdapters.length > 0}
      <div class="compare-panel">
        <h4>Comparison</h4>
        <table class="compare-table">
          <thead>
            <tr>
              <th></th>
              {#each compareAdapters as adapter}
                <th>{adapter.name}</th>
              {/each}
            </tr>
          </thead>
          <tbody>
            <tr>
              <td>Turns</td>
              {#each compareAdapters as adapter}
                <td>{adapter.turn_count}</td>
              {/each}
            </tr>
            <tr>
              <td>Total Delta</td>
              {#each compareAdapters as adapter}
                <td>{formatDelta(adapter.total_delta)}</td>
              {/each}
            </tr>
            <tr>
              <td>Delta/Turn</td>
              {#each compareAdapters as adapter}
                <td>{formatDelta(adapter.total_delta / (adapter.turn_count || 1))}</td>
              {/each}
            </tr>
            <tr>
              <td>Created</td>
              {#each compareAdapters as adapter}
                <td class="date-cell">{new Date(adapter.created_at).toLocaleDateString()}</td>
              {/each}
            </tr>
          </tbody>
        </table>
      </div>
    {/if}
  </div>
</div>

<!-- Save Modal -->
{#if showSaveModal}
  <div
    class="modal-overlay"
    role="button"
    tabindex="0"
    on:click={() => showSaveModal = false}
    on:keydown={(e) => e.key === 'Enter' && (showSaveModal = false)}
  >
    <div class="modal" on:click|stopPropagation on:keydown|stopPropagation>
      <h3>Save Adapter</h3>

      <div class="form-group">
        <label for="adapter-name">Name</label>
        <input
          id="adapter-name"
          type="text"
          bind:value={saveName}
          placeholder="e.g., discourse_2_turn_22"
        />
      </div>

      <div class="form-group">
        <label for="adapter-notes">Notes (optional)</label>
        <textarea
          id="adapter-notes"
          bind:value={saveNotes}
          placeholder="Describe what this adapter learned..."
          rows="3"
        ></textarea>
      </div>

      <div class="modal-stats">
        <div class="stat">
          <span class="label">Turns</span>
          <span class="value">{$discourseTurns.length}</span>
        </div>
        <div class="stat">
          <span class="label">Total Delta</span>
          <span class="value">{formatDelta($totalDelta)}</span>
        </div>
      </div>

      <div class="modal-actions">
        <button class="cancel-btn" on:click={() => showSaveModal = false}>Cancel</button>
        <button class="save-btn" on:click={handleSave} disabled={!saveName.trim()}>
          Save Adapter
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- Export Modal -->
{#if showExportModal && selectedAdapter}
  <div
    class="modal-overlay"
    role="button"
    tabindex="0"
    on:click={() => showExportModal = false}
    on:keydown={(e) => e.key === 'Enter' && (showExportModal = false)}
  >
    <div class="modal" on:click|stopPropagation on:keydown|stopPropagation>
      <h3>Export Adapter</h3>

      <div class="form-group">
        <span class="adapter-display-label">Adapter: {selectedAdapter.name}</span>
      </div>

      <div class="form-group">
        <label for="export-format">Format</label>
        <select id="export-format" bind:value={exportFormat}>
          <option value="safetensors">SafeTensors (.safetensors)</option>
          <option value="pytorch">PyTorch (.pth)</option>
          <option value="gguf">GGUF (.gguf)</option>
        </select>
      </div>

      <div class="modal-actions">
        <button class="cancel-btn" on:click={() => showExportModal = false}>Cancel</button>
        <button class="save-btn" on:click={handleExport}>
          Export
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .adapter-manager {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
  }

  h3 {
    margin: 0;
    font-size: 14px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  .compare-btn, .save-btn {
    padding: 6px 12px;
    border-radius: 4px;
    font-size: 12px;
    cursor: pointer;
  }

  .compare-btn {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
  }

  .compare-btn.active {
    background: rgba(255, 160, 0, 0.2);
    border-color: #fa0;
    color: #fa0;
  }

  .save-btn {
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    color: #fff;
    font-weight: bold;
  }

  .save-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .empty-state {
    text-align: center;
    padding: 40px;
    color: #666;
  }

  .empty-state .icon {
    font-size: 48px;
    display: block;
    margin-bottom: 16px;
  }

  .empty-state h4 {
    margin: 0 0 8px;
    color: #888;
  }

  .empty-state p {
    margin: 0;
    font-size: 13px;
  }

  .adapter-list {
    display: grid;
    gap: 12px;
    margin-bottom: 16px;
  }

  .adapter-card {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 12px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .adapter-card:hover {
    background: rgba(255, 255, 255, 0.04);
    border-color: #333;
  }

  .adapter-card.selected {
    background: rgba(74, 153, 153, 0.1);
    border-color: #4a9;
  }

  .adapter-card.comparing {
    background: rgba(255, 160, 0, 0.1);
    border-color: #fa0;
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  .adapter-name {
    font-weight: bold;
    color: #ccc;
    font-size: 14px;
  }

  .compare-badge {
    width: 20px;
    height: 20px;
    background: #fa0;
    color: #000;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 11px;
    font-weight: bold;
  }

  .adapter-stats {
    display: flex;
    gap: 16px;
    margin-bottom: 8px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .stat .label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .stat .value {
    font-size: 13px;
    color: #4a9;
    font-family: monospace;
  }

  .adapter-meta {
    font-size: 11px;
    color: #666;
  }

  .adapter-notes {
    margin-top: 8px;
    font-size: 12px;
    color: #888;
    font-style: italic;
  }

  .lineage {
    margin-top: 8px;
    font-size: 11px;
    color: #666;
    padding-top: 8px;
    border-top: 1px dashed #1a1a24;
  }

  .detail-panel, .compare-panel {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    margin-top: 16px;
  }

  h4 {
    margin: 0 0 12px;
    font-size: 12px;
    color: #888;
    text-transform: uppercase;
  }

  .detail-row {
    display: flex;
    justify-content: space-between;
    padding: 8px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }

  .detail-row .label {
    color: #666;
    font-size: 12px;
  }

  .detail-row .value {
    color: #ccc;
    font-size: 12px;
  }

  .detail-row .value.path {
    font-family: monospace;
    font-size: 11px;
    color: #888;
  }

  .detail-actions {
    display: flex;
    gap: 8px;
    margin-top: 16px;
  }

  .action-btn {
    flex: 1;
    padding: 10px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
  }

  .action-btn:not(.secondary) {
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    color: #fff;
  }

  .action-btn.secondary {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
  }

  .compare-table {
    width: 100%;
    border-collapse: collapse;
  }

  .compare-table th,
  .compare-table td {
    padding: 8px;
    text-align: center;
    border: 1px solid #1a1a24;
    font-size: 12px;
  }

  .compare-table th {
    background: rgba(255, 255, 255, 0.02);
    color: #ccc;
  }

  .compare-table td:first-child {
    text-align: left;
    color: #888;
  }

  .compare-table td {
    color: #4a9;
    font-family: monospace;
  }

  .date-cell {
    font-family: inherit !important;
    color: #666 !important;
  }

  /* Modal */
  .modal-overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.7);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .modal {
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 12px;
    padding: 24px;
    width: 400px;
    max-width: 90%;
  }

  .modal h3 {
    margin: 0 0 20px;
    color: #fff;
  }

  .form-group {
    margin-bottom: 16px;
  }

  .form-group label {
    display: block;
    margin-bottom: 6px;
    font-size: 12px;
    color: #888;
  }

  .form-group input,
  .form-group textarea {
    width: 100%;
    background: #0d0d12;
    border: 1px solid #333;
    border-radius: 6px;
    padding: 10px 12px;
    color: #fff;
    font-size: 13px;
    box-sizing: border-box;
  }

  .form-group input:focus,
  .form-group textarea:focus {
    outline: none;
    border-color: #4a9;
  }

  .modal-stats {
    display: flex;
    gap: 24px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    margin-bottom: 16px;
  }

  .modal-actions {
    display: flex;
    gap: 12px;
    justify-content: flex-end;
  }

  .cancel-btn {
    padding: 10px 20px;
    background: none;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    cursor: pointer;
  }

  .modal-actions .save-btn {
    padding: 10px 20px;
  }

  /* Stats Section */
  .stats-section {
    margin-top: 16px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .stats-section h5 {
    margin: 0 0 12px;
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  /* Select styling */
  select {
    width: 100%;
    background: #0d0d12;
    border: 1px solid #333;
    border-radius: 6px;
    padding: 10px 12px;
    color: #fff;
    font-size: 13px;
    box-sizing: border-box;
    cursor: pointer;
  }

  select:focus {
    outline: none;
    border-color: #4a9;
  }

  select option {
    background: #1a1a24;
    color: #fff;
  }
</style>
