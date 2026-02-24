<script>
  import { slide } from 'svelte/transition';

  import QuickActions from './QuickActions.svelte';
  import SignalHistory from '../torch-tuner/SignalHistory.svelte';
  import LayerReport from '../torch-tuner/LayerReport.svelte';
  import TrainingConfig from './TrainingConfig.svelte';
  import AdapterSteering from './AdapterSteering.svelte';
  import ExplorePanel from './ExplorePanel.svelte';
  import ResearchPanel from './ResearchPanel.svelte';

  export let connected = false;
  export let turns = [];
  export let threshold = 0.6;
  export let status = null;
  export let serverUrl = '';

  // Accordion state — layers first and expanded
  let expanded = {
    layers: true,
    actions: true,
    signals: false,
    research: false,
    training: false,
    adapter: false,
    explore: false,
  };

  function toggle(key) {
    expanded[key] = !expanded[key];
  }

  // Use server-side counts when available
  $: highCount = status?.high_count ?? turns.filter(t => t.da >= threshold).length;
  $: turnCount = status?.turn_count ?? turns.length;

  const panels = [
    { key: 'layers', title: 'Layer Report' },
    { key: 'actions', title: 'Quick Actions' },
    { key: 'signals', title: 'Signal History' },
    { key: 'research', title: 'Research' },
    { key: 'training', title: 'Training Config' },
    { key: 'adapter', title: 'Adapter & Steering' },
    { key: 'explore', title: 'Explore' },
  ];

  function badge(key) {
    if (key === 'actions' && highCount > 0) return `${highCount}`;
    if (key === 'signals' && turnCount > 0) return `${turnCount}`;
    if (key === 'layers' && turnCount > 0) return `${turnCount}`;
    return null;
  }
</script>

<div class="signal-sidebar">
  {#each panels as panel}
    <div class="accordion-section">
      <button class="accordion-header" on:click={() => toggle(panel.key)}>
        <span class="chevron" class:open={expanded[panel.key]}>&#9662;</span>
        <span class="panel-title">{panel.title}</span>
        {#if badge(panel.key)}
          <span class="badge">{badge(panel.key)}</span>
        {/if}
      </button>
      {#if expanded[panel.key]}
        <div class="accordion-body" transition:slide|local={{ duration: 150 }}>
          {#if panel.key === 'actions'}
            <QuickActions {connected} {turns} {threshold} {status}
              on:trained on:thresholdChanged />
          {:else if panel.key === 'signals'}
            <SignalHistory {turns} />
          {:else if panel.key === 'layers'}
            <LayerReport {turns} />
          {:else if panel.key === 'research'}
            <ResearchPanel {turns} on:configApplied />
          {:else if panel.key === 'training'}
            <TrainingConfig />
          {:else if panel.key === 'adapter'}
            <AdapterSteering {connected} {turns} {threshold} {status} />
          {:else if panel.key === 'explore'}
            <ExplorePanel {connected} {serverUrl} />
          {/if}
        </div>
      {/if}
    </div>
  {/each}
</div>

<style>
  .signal-sidebar {
    height: 100%;
    overflow-y: auto;
    background: var(--bg-secondary);
  }

  .accordion-section {
    border-bottom: 1px solid var(--border-primary);
  }

  .accordion-header {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 10px 14px;
    background: none;
    border: none;
    cursor: pointer;
    color: var(--text-primary);
    font-size: 12px;
    font-weight: 600;
    transition: background 0.15s;
  }

  .accordion-header:hover {
    background: var(--bg-hover);
  }

  .chevron {
    color: var(--text-disabled);
    font-size: 10px;
    transition: transform 0.15s;
    width: 12px;
    text-align: center;
  }

  .chevron.open {
    transform: rotate(0deg);
  }

  .chevron:not(.open) {
    transform: rotate(-90deg);
  }

  .panel-title {
    flex: 1;
    text-align: left;
  }

  .badge {
    font-size: 10px;
    font-weight: 700;
    padding: 1px 6px;
    border-radius: 8px;
    background: rgba(74, 222, 128, 0.15);
    color: #4ade80;
    font-family: monospace;
  }

  .accordion-body {
    padding: 0 14px 12px;
  }
</style>
