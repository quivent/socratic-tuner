<script>
  import { createEventDispatcher } from 'svelte';

  export let command = '';

  const dispatch = createEventDispatcher();
</script>

<section class="command-section">
  <div class="command-header">
    <h2>Terminal Command</h2>
    <button class="copy-btn" on:click={() => dispatch('copy')}>Copy</button>
  </div>
  <code class="command-code">{command}</code>
</section>

<style>
  .command-section { margin-bottom: 8px; padding: 8px 10px; background: #1e1e1e; border-radius: 6px; }
  .command-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 4px; }
  .command-header h2 { margin: 0; font-size: 10px; font-weight: 600; color: #666; text-transform: uppercase; letter-spacing: 0.05em; }
  .copy-btn { padding: 2px 8px; background: #333; border: none; border-radius: 3px; color: #888; font-size: 10px; cursor: pointer; }
  .copy-btn:hover { background: #444; color: #fff; }
  .command-code { display: block; padding: 6px 8px; background: #0d0d0d; border-radius: 4px; font-family: monospace; font-size: 10px; color: #4CAF50; word-break: break-all; overflow-x: auto; }
</style>
