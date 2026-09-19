<script>
  /**
   * Memory - Dedicated memory management view
   *
   * Uses the macos-memory-monitor package for all memory monitoring,
   * analysis, and process management functionality.
   */

  import { onMount, onDestroy } from 'svelte';
  import MemoryBar from './MemoryBar.svelte';

  async function getMemoryStats() {
    return { system_total: 0, system_used: 0, system_free: 0, process_memory: 0, wired: 0, active: 0, inactive: 0, compressed: 0, ml_processes: [] };
  }

  let memory = {
    total: 0,
    used: 0,
    free: 0,
    process: 0,
    wired: 0,
    active: 0,
    inactive: 0,
    compressed: 0,
    ml_processes: []
  };

  let pollInterval;

  onMount(async () => {
    await refreshMemory();
    pollInterval = setInterval(refreshMemory, 2000);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });

  async function refreshMemory() {
    try {
      const stats = await getMemoryStats();
      memory = {
        total: stats.system_total,
        used: stats.system_used,
        free: stats.system_free,
        process: stats.process_memory,
        wired: stats.wired,
        active: stats.active,
        inactive: stats.inactive,
        compressed: stats.compressed,
        ml_processes: stats.ml_processes || []
      };
    } catch (e) {
      console.error('Failed to get memory stats:', e);
    }
  }
</script>

<div class="memory-view">
  <header class="memory-header">
    <h1>Memory Manager</h1>
    <p class="subtitle">Click any segment or contributor for detailed information</p>
  </header>

  <MemoryBar {memory} />
</div>

<style>
  .memory-view {
    padding: 1.5rem;
    max-width: 1200px;
    margin: 0 auto;
    color: #e0e0e0;
  }

  .memory-header {
    margin-bottom: 1.5rem;
    padding-bottom: 1rem;
    border-bottom: 1px solid #333;
  }

  .memory-header h1 {
    margin: 0 0 0.5rem 0;
    font-size: 1.75rem;
    font-weight: 600;
    color: #fff;
  }

  .subtitle {
    margin: 0;
    color: #888;
    font-size: 0.95rem;
  }
</style>
