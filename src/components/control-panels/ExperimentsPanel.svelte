<script>
  import { createEventDispatcher } from 'svelte';
  import { activeExperiment } from '../../lib/stores.js';

  export let experiments = [];

  const dispatch = createEventDispatcher();

  function launchExperiment(experiment) {
    activeExperiment.set(experiment);
    dispatch('launch', { experiment });
  }
</script>

<section class="panel">
  <h3>
    <span class="icon">🧪</span>
    Priority Experiments
  </h3>

  <div class="experiments-list">
    {#each experiments as exp}
      <div class="experiment">
        <div class="exp-header">
          <span class="exp-id">{exp.id}</span>
          <span class="exp-priority">P{exp.priority}</span>
        </div>
        <div class="exp-name">{exp.name}</div>
        <div class="exp-desc">{exp.description}</div>
        <button class="launch-btn" on:click={() => launchExperiment(exp)}>
          Launch
        </button>
      </div>
    {/each}
  </div>

  <button class="all-btn" on:click={() => dispatch('openExperiments')}>
    View All Experiments →
  </button>
</section>

<style>
  .panel {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
  }

  .panel h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 16px;
    font-size: 14px;
    color: #fff;
  }

  .icon { font-size: 16px; }

  .experiments-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 12px;
  }

  .experiment {
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 10px;
  }

  .exp-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 4px;
  }

  .exp-id {
    font-size: 10px;
    color: #888;
    background: #1a1a24;
    padding: 2px 6px;
    border-radius: 3px;
    font-family: monospace;
  }

  .exp-priority {
    font-size: 9px;
    color: #DC143C;
    font-weight: bold;
  }

  .exp-name {
    font-size: 12px;
    color: #ccc;
    font-weight: bold;
    margin-bottom: 4px;
  }

  .exp-desc {
    font-size: 11px;
    color: #666;
    margin-bottom: 8px;
  }

  .launch-btn {
    width: 100%;
    padding: 6px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 4px;
    color: #fff;
    font-size: 11px;
    font-weight: bold;
    cursor: pointer;
  }

  .launch-btn:hover { opacity: 0.9; }

  .all-btn {
    width: 100%;
    padding: 8px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #4a9;
    font-size: 12px;
    cursor: pointer;
    text-align: center;
  }

  .all-btn:hover { background: #222; }
</style>
