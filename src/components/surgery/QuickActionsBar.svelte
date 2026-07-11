<script>
  /**
   * QuickActionsBar.svelte — human-intent presets (Boost Reasoning, Dampen
   * Attention, Enhance Coherence, Reset). Dispatches `apply` with the action key;
   * the host stamps the action's declarative writes onto its Plan matrix. Lifted
   * from GemmaSurgery onto the shared surgery model (corrected attention).
   */
  import { createEventDispatcher } from 'svelte';
  import { QUICK_ACTIONS } from '../../lib/surgery/layerSemantics.js';

  const dispatch = createEventDispatcher();
</script>

<div class="qa">
  {#each QUICK_ACTIONS as a}
    <button class="qa-btn" class:reset={a.key === 'reset_all'} title={a.desc} on:click={() => dispatch('apply', a.key)}>
      {a.name}
    </button>
  {/each}
</div>

<style>
  .qa { display: flex; flex-wrap: wrap; gap: 6px; }
  .qa-btn {
    padding: 6px 10px; font-size: 10px; border-radius: 4px; cursor: pointer;
    background: rgba(68, 170, 153, 0.1); border: 1px solid rgba(68, 170, 153, 0.3);
    color: var(--accent-primary, #4a9);
  }
  .qa-btn:hover { background: rgba(68, 170, 153, 0.2); }
  .qa-btn.reset { background: rgba(244, 68, 68, 0.1); border-color: rgba(244, 68, 68, 0.3); color: var(--accent-error, #f44); }
  .qa-btn.reset:hover { background: rgba(244, 68, 68, 0.2); }
</style>
