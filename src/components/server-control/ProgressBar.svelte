<script>
  export let progress = 0;
  export let stage = '';
</script>

{#if progress > 0}
  <div class="progress-section">
    <div class="progress-bar">
      <div class="progress-fill" style="width: {progress}%"></div>
      <div class="progress-glow" style="left: {progress}%"></div>
    </div>
    <span class="progress-stage">{stage}</span>
  </div>
{/if}

<style>
  .progress-section { margin-bottom: 1.5rem; padding: 1rem; background: #1e1e1e; border-radius: 8px; }
  .progress-bar { height: 8px; background: #333; border-radius: 4px; position: relative; overflow: visible; }
  .progress-fill { height: 100%; background: linear-gradient(90deg, #4CAF50, #8BC34A); border-radius: 4px; transition: width 0.2s; }
  .progress-glow { position: absolute; top: -4px; width: 16px; height: 16px; background: #4CAF50; border-radius: 50%; filter: blur(4px); opacity: 0.6; transition: left 0.2s; }
  .progress-stage { display: block; margin-top: 0.75rem; font-size: 0.85rem; color: #4CAF50; text-align: center; }
</style>
