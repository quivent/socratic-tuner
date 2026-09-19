<script>
  export let memory = {};
  $: total = Number(memory.total || 0);
  $: used = Number(memory.used || 0);
  $: percent = total > 0 ? Math.min(100, Math.round((used / total) * 100)) : 0;
</script>

<div class="memory-bar" aria-label={`Memory usage ${percent}%`}>
  <div class="memory-track"><div class="memory-used" style={`width:${percent}%`}></div></div>
  <div class="memory-labels"><span>{percent}% used</span><span>{total ? `${Math.round(total / 1024 / 1024)} MiB total` : 'system stats unavailable'}</span></div>
</div>

<style>
  .memory-bar { color: #aaa; font: 12px/1.4 system-ui, sans-serif; }
  .memory-track { height: 12px; border-radius: 6px; overflow: hidden; background: #20202a; }
  .memory-used { height: 100%; border-radius: inherit; background: linear-gradient(90deg, #4a9, #fa0); transition: width .3s ease; }
  .memory-labels { display: flex; justify-content: space-between; margin-top: 7px; }
</style>
