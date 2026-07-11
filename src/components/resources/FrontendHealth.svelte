<script>
  /**
   * FrontendHealth — Store sizes + active view + clear actions.
   * Computed client-side, no IPC needed.
   */

  import { get } from 'svelte/store';
  import {
    torchTunerTurns, discourseTurns, signalHistory,
    currentGenerationSignals, empiricalSessionData, metacogHistory,
    currentView
  } from '../../lib/stores.js';

  export let storeSizes = {};

  function clearStore(store, name) {
    store.set([]);
    storeSizes = computeStoreSizes();
  }

  function computeStoreSizes() {
    return {
      torchTunerTurns: get(torchTunerTurns).length,
      discourseTurns: get(discourseTurns).length,
      signalHistory: get(signalHistory).length,
      currentGenerationSignals: get(currentGenerationSignals).length,
      empiricalSessionData: get(empiricalSessionData).length,
      metacogHistory: get(metacogHistory).length,
    };
  }

  // Refresh store sizes (called from parent)
  export function refresh() {
    storeSizes = computeStoreSizes();
  }

  const storeInfo = [
    { key: 'torchTunerTurns', label: 'Torch Tuner turns', store: torchTunerTurns, clearable: false },
    { key: 'discourseTurns', label: 'Discourse turns', store: discourseTurns, clearable: false },
    { key: 'signalHistory', label: 'Signal history', store: signalHistory, clearable: true },
    { key: 'currentGenerationSignals', label: 'Generation signals', store: currentGenerationSignals, clearable: true },
    { key: 'empiricalSessionData', label: 'Empirical session data', store: empiricalSessionData, clearable: true },
    { key: 'metacogHistory', label: 'Metacognition history', store: metacogHistory, clearable: true },
  ];
</script>

<section class="frontend-health">
  <div class="section-header">
    <h2>Frontend Health</h2>
    <span class="active-view">Active: {$currentView}</span>
  </div>

  <table>
    <thead>
      <tr>
        <th>Store</th>
        <th class="right">Entries</th>
        <th></th>
      </tr>
    </thead>
    <tbody>
      {#each storeInfo as info}
        <tr>
          <td class="name">{info.label}</td>
          <td class="right mono">{storeSizes[info.key] ?? 0}</td>
          <td>
            {#if info.clearable && (storeSizes[info.key] ?? 0) > 0}
              <button class="clear-btn" on:click={() => clearStore(info.store, info.key)}>
                Clear
              </button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<style>
  .frontend-health {
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 8px;
    padding: 16px;
  }

  .section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }

  h2 {
    margin: 0;
    font-size: 15px;
    color: var(--text-primary, #fff);
  }

  .active-view {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 4px;
    background: var(--bg-tertiary, #1a1a24);
    color: var(--accent-primary, #4a9);
    font-family: monospace;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }

  th {
    text-align: left;
    padding: 6px 8px;
    color: var(--text-muted, #888);
    font-weight: 600;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  td {
    padding: 6px 8px;
    color: var(--text-secondary, #ccc);
    border-bottom: 1px solid var(--border-primary, #1a1a24);
  }

  .name {
    color: var(--text-primary, #fff);
  }

  .right {
    text-align: right;
  }

  .mono {
    font-family: monospace;
  }

  .clear-btn {
    font-size: 10px;
    padding: 2px 8px;
    border: 1px solid var(--accent-warning, #fa0);
    border-radius: 3px;
    background: transparent;
    color: var(--accent-warning, #fa0);
    cursor: pointer;
    transition: background 0.15s;
  }

  .clear-btn:hover {
    background: rgba(255, 170, 0, 0.12);
  }
</style>
