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
  .progress-section { margin-bottom: 8px; padding: 8px 10px; background: #1e1e1e; border-radius: 6px; }
  .progress-bar { height: 4px; background: #333; border-radius: 2px; position: relative; overflow: visible; }
  .progress-fill { height: 100%; background: linear-gradient(90deg, #4CAF50, #8BC34A); border-radius: 2px; transition: width 0.2s; }
  .progress-glow { position: absolute; top: -4px; width: 10px; height: 10px; background: #4CAF50; border-radius: 50%; filter: blur(3px); opacity: 0.6; transition: left 0.2s; }
  .progress-stage { display: block; margin-top: 4px; font-size: 11px; color: #4CAF50; text-align: center; }
</style>
