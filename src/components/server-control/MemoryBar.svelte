<script>
  export let memory = { total: 128, used: 0, free: 128, process: 0 };
  export let estimatedMemory = 0;
  export let isRunning = false;
  export let loadedModel = null;

  $: memoryPercent = memory.total > 0 ? (memory.used / memory.total) * 100 : 0;
  $: processMemoryGB = memory.process ? (memory.process / 1024).toFixed(1) : 0;
  $: processPercent = memory.total > 0 ? (memory.process / 1024 / memory.total) * 100 : 0;
</script>

<section class="memory-section">
  <div class="memory-header">
    <h2>Memory</h2>
    <span class="memory-summary">{memory.used} / {memory.total} GB</span>
  </div>
  <div class="memory-bar-track">
    <div class="memory-bar-fill" style="width: {memoryPercent}%" class:warning={memoryPercent > 70} class:critical={memoryPercent > 85}></div>
    {#if isRunning && memory.process > 0}
      <!-- Show actual MLX process memory when running -->
      <div class="memory-process-marker" style="left: {processPercent}%; width: 4px;" title="MLX process: {processMemoryGB}GB"></div>
    {:else if estimatedMemory > 0 && !isRunning}
      <div class="memory-estimate-marker" style="left: {((memory.used + estimatedMemory) / memory.total) * 100}%"></div>
    {/if}
  </div>
  <div class="memory-legend">
    <span class="legend-item"><span class="legend-dot used"></span>Used: {memory.used}GB</span>
    <span class="legend-item"><span class="legend-dot free"></span>Free: {memory.free}GB</span>
    {#if isRunning && memory.process > 0}
      <span class="legend-item process"><span class="legend-dot process-dot"></span>MLX: {processMemoryGB}GB</span>
      {#if loadedModel}
        <span class="legend-item model">({loadedModel})</span>
      {/if}
    {:else if !isRunning}
      <span class="legend-item estimate">+{estimatedMemory.toFixed(1)}GB estimated</span>
    {/if}
  </div>
</section>

<style>
  .memory-section { margin-bottom: 1rem; padding: 1rem; background: #1e1e1e; border-radius: 10px; }
  .memory-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
  .memory-header h2 { margin: 0; font-size: 0.8rem; font-weight: 600; color: #666; text-transform: uppercase; letter-spacing: 0.05em; }
  .memory-summary { font-size: 0.85rem; color: #888; }
  .memory-bar-track { height: 10px; background: #333; border-radius: 5px; position: relative; overflow: visible; }
  .memory-bar-fill { height: 100%; background: #4CAF50; border-radius: 5px; transition: width 0.5s; }
  .memory-bar-fill.warning { background: #FFC107; }
  .memory-bar-fill.critical { background: #f44336; }
  .memory-estimate-marker { position: absolute; top: -3px; width: 3px; height: 16px; background: #9C27B0; border-radius: 2px; }
  .memory-process-marker { position: absolute; top: -3px; height: 16px; background: #2196F3; border-radius: 2px; cursor: help; }
  .memory-legend { display: flex; gap: 1rem; margin-top: 0.5rem; font-size: 0.75rem; color: #888; flex-wrap: wrap; }
  .legend-item { display: flex; align-items: center; gap: 0.3rem; }
  .legend-dot { width: 6px; height: 6px; border-radius: 50%; }
  .legend-dot.used { background: #4CAF50; }
  .legend-dot.free { background: #333; }
  .legend-dot.process-dot { background: #2196F3; }
  .legend-item.estimate { color: #9C27B0; }
  .legend-item.process { color: #2196F3; font-weight: 500; }
  .legend-item.model { color: #888; font-style: italic; }
</style>
