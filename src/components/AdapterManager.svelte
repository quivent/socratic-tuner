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
   */

  import { onMount } from 'svelte';
  import { listAdapters, saveAdapter, loadAdapter, getAdapterStats, exportAdapter } from '../lib/api.js';
  import { activeDiscourse, discourseTurns, totalDelta, addNotification } from '../lib/stores.js';
  import AdapterList from './adapter-manager/AdapterList.svelte';
  import DetailPanel from './adapter-manager/DetailPanel.svelte';
  import ComparePanel from './adapter-manager/ComparePanel.svelte';
  import SaveModal from './adapter-manager/SaveModal.svelte';
  import ExportModal from './adapter-manager/ExportModal.svelte';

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
  let loadingAdapters = false;
  let sortBy = 'recent';  // 'recent' | 'delta' | 'turns' | 'name'

  // Sort a copy so selection (keyed on id) is unaffected.
  $: sortedAdapters = [...adapters].sort((a, b) => {
    switch (sortBy) {
      case 'delta': return (b.total_delta ?? 0) - (a.total_delta ?? 0);
      case 'turns': return (b.turn_count ?? 0) - (a.turn_count ?? 0);
      case 'name':  return (a.name || '').localeCompare(b.name || '');
      case 'recent':
      default:      return new Date(b.created_at) - new Date(a.created_at);
    }
  });

  async function refreshAdapters() {
    loadingAdapters = true;
    try {
      adapters = await listAdapters();
    } catch (e) {
      console.error('Failed to load adapters:', e);
      addNotification(`Failed to load adapters: ${e}`, 'error');
    } finally {
      loadingAdapters = false;
    }
  }

  onMount(refreshAdapters);

  async function handleLoadAdapter() {
    if (!selectedAdapter) return;

    try {
      const metadata = await loadAdapter(selectedAdapter.path);
      addNotification(
        `Loaded "${selectedAdapter.name}" — ${metadata.turn_count} turns, delta ${formatDelta(metadata.total_delta)}`,
        'success'
      );
    } catch (err) {
      addNotification(`Failed to load adapter: ${err}`, 'error');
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
      addNotification(`Exported to ${outputPath}`, 'success');
    } catch (err) {
      addNotification(`Export failed: ${err}`, 'error');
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
      addNotification(`Saved adapter "${adapter.name}"`, 'success');
    } catch (e) {
      addNotification(`Failed to save adapter: ${e}`, 'error');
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
      <select class="sort-select" bind:value={sortBy} title="Sort adapters">
        <option value="recent">Recent</option>
        <option value="delta">Delta</option>
        <option value="turns">Turns</option>
        <option value="name">Name</option>
      </select>
      <button class="refresh-btn" on:click={refreshAdapters} disabled={loadingAdapters} title="Reload adapter list">
        {loadingAdapters ? '…' : '⟳'}
      </button>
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
    <AdapterList
      adapters={sortedAdapters}
      {selectedAdapter}
      {compareMode}
      {compareAdapters}
      onSelectAdapter={selectAdapter}
      {formatDate}
      {formatDelta}
    />

    {#if selectedAdapter && !compareMode}
      <DetailPanel
        {selectedAdapter}
        {adapterStats}
        onLoadAdapter={handleLoadAdapter}
        onShowExport={() => showExportModal = true}
        {formatDate}
        {formatDelta}
      />
    {/if}

    {#if compareMode && compareAdapters.length > 0}
      <ComparePanel
        {compareAdapters}
        {formatDelta}
      />
    {/if}
  </div>
</div>

<SaveModal
  bind:showSaveModal
  bind:saveName
  bind:saveNotes
  onSave={handleSave}
  {formatDelta}
/>

<ExportModal
  bind:showExportModal
  {selectedAdapter}
  bind:exportFormat
  onExport={handleExport}
/>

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
    align-items: center;
  }

  .sort-select {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
    border-radius: 4px;
    font-size: 12px;
    padding: 5px 8px;
    cursor: pointer;
  }
  .sort-select:focus { outline: none; border-color: #4a9; color: #ccc; }

  .refresh-btn {
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
    border-radius: 4px;
    font-size: 14px;
    padding: 4px 10px;
    cursor: pointer;
    line-height: 1;
  }
  .refresh-btn:hover:not(:disabled) { border-color: #4a9; color: #4a9; }
  .refresh-btn:disabled { opacity: 0.5; cursor: not-allowed; }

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

  .content {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }
</style>
