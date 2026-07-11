<script>
  export let manifest = null;

  // Memory layout estimates based on model configs
  // Gemma 70B Q4_K_M: ~40GB weights + KV based on context
  // Qwen 27B Q4_K_M: ~17GB weights + KV based on context
  const WEIGHT_ESTIMATES = {
    'gemma-3.3-70b': 40,
    'qwen-3.5-27b': 17,
  };

  // KV cache = ~2 * num_layers * hidden * 2(k+v) * context * fp16
  // Rough: Gemma 70B 64K ctx ≈ 20GB, Qwen 27B 32K ctx ≈ 8GB
  const KV_ESTIMATES = {
    'gemma-3.3-70b': 20,
    'qwen-3.5-27b': 8,
  };

  $: totalGb = manifest?.memory_budget?.hbm3_total_gb || 96;
  $: models = manifest ? Object.entries(manifest.models) : [];

  $: segments = buildSegments(models, totalGb);

  function buildSegments(models, total) {
    const segs = [];
    let used = 0;

    for (const [key, cfg] of models) {
      const weightGb = WEIGHT_ESTIMATES[cfg.id] || 10;
      const kvGb = KV_ESTIMATES[cfg.id] || 4;

      segs.push({
        label: `${key} weights`,
        gb: weightGb,
        color: key === 'gemma' || key === 'primary' ? '#60a5fa' : '#c084fc',
      });
      used += weightGb;

      segs.push({
        label: `${key} KV`,
        gb: kvGb,
        color: key === 'gemma' || key === 'primary' ? '#93c5fd' : '#d8b4fe',
      });
      used += kvGb;
    }

    // LoRA overhead
    const loraGb = 0.2;
    segs.push({ label: 'LoRA', gb: loraGb, color: '#facc15' });
    used += loraGb;

    // Free
    const free = Math.max(0, total - used);
    segs.push({ label: 'Free', gb: free, color: '#333' });

    return segs;
  }
</script>

<div class="memory-bar-container">
  <div class="bar-header">
    <span class="bar-title">HBM3 Memory Layout</span>
    <span class="bar-total">{totalGb} GB</span>
  </div>

  <div class="bar">
    {#each segments as seg}
      <div
        class="segment"
        style="width: {(seg.gb / totalGb) * 100}%; background: {seg.color}"
        title="{seg.label}: {seg.gb.toFixed(1)} GB"
      ></div>
    {/each}
  </div>

  <div class="legend">
    {#each segments as seg}
      {#if seg.gb > 0}
        <div class="legend-item">
          <span class="legend-swatch" style="background: {seg.color}"></span>
          <span class="legend-label">{seg.label}</span>
          <span class="legend-value">{seg.gb < 1 ? seg.gb.toFixed(1) : Math.round(seg.gb)}GB</span>
        </div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .memory-bar-container {
    background: var(--bg-secondary);
    border: 1px solid var(--border-primary);
    border-radius: 8px;
    padding: 16px;
  }

  .bar-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 10px;
  }

  .bar-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .bar-total {
    font-size: 12px;
    color: var(--text-muted);
    font-family: monospace;
  }

  .bar {
    display: flex;
    height: 24px;
    border-radius: 4px;
    overflow: hidden;
    gap: 1px;
  }

  .segment {
    min-width: 2px;
    transition: width 0.3s ease;
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin-top: 10px;
  }

  .legend-item {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .legend-swatch {
    width: 10px;
    height: 10px;
    border-radius: 2px;
    flex-shrink: 0;
  }

  .legend-label {
    font-size: 10px;
    color: var(--text-muted);
  }

  .legend-value {
    font-size: 10px;
    color: var(--text-disabled);
    font-family: monospace;
  }
</style>
