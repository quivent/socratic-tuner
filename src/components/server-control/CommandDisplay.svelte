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
  .command-section { margin-bottom: 1rem; padding: 1rem; background: #1e1e1e; border-radius: 10px; }
  .command-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
  .command-header h2 { margin: 0; font-size: 0.8rem; font-weight: 600; color: #666; text-transform: uppercase; letter-spacing: 0.05em; }
  .copy-btn { padding: 0.4rem 0.75rem; background: #333; border: none; border-radius: 4px; color: #888; font-size: 0.75rem; cursor: pointer; }
  .copy-btn:hover { background: #444; color: #fff; }
  .command-code { display: block; padding: 0.75rem; background: #0d0d0d; border-radius: 6px; font-family: monospace; font-size: 0.75rem; color: #4CAF50; word-break: break-all; overflow-x: auto; }
</style>
