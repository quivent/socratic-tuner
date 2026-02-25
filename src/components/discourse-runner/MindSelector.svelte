<script>
  import { getMindsByDomain } from '../../lib/minds/index.js';

  export let activeMindId;
  export let activeMind;
  export let showMindDropdown;
  export let onSelectMind;
  export let onToggleDropdown;

  $: mindsByDomain = getMindsByDomain();
</script>

<div class="mind-selector">
  <button
    class="mind-selector-btn"
    class:active={activeMindId}
    style="--mind-color: {activeMind?.color || '#666'}"
    on:click|stopPropagation={onToggleDropdown}
  >
    <span class="mind-indicator" style="background: {activeMind?.color || '#666'}"></span>
    <span class="mind-label">{activeMind?.shortName || 'Base Model'}</span>
    <span class="mind-chevron">{showMindDropdown ? '\u25B2' : '\u25BC'}</span>
  </button>

  {#if showMindDropdown}
    <div class="mind-dropdown" role="button" tabindex="0" on:click|stopPropagation on:keydown|stopPropagation>
      <button
        class="mind-option"
        class:selected={!activeMindId}
        on:click={() => onSelectMind(null)}
      >
        <span class="mind-indicator" style="background: #666"></span>
        <span class="mind-option-name">Base Model</span>
        <span class="mind-option-desc">Control condition (no mind)</span>
      </button>

      {#each Object.entries(mindsByDomain) as [domain, minds]}
        <div class="mind-domain-header">{domain}</div>
        {#each minds as mind}
          <button
            class="mind-option"
            class:selected={activeMindId === mind.id}
            on:click={() => onSelectMind(mind.id)}
          >
            <span class="mind-indicator" style="background: {mind.color}"></span>
            <span class="mind-option-name">{mind.name}</span>
            <span class="mind-option-desc">{mind.description}</span>
          </button>
        {/each}
      {/each}
    </div>
  {/if}
</div>

<style>
  .mind-selector {
    position: relative;
  }

  .mind-selector-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.2s;
    min-width: 140px;
  }

  .mind-selector-btn:hover {
    border-color: var(--mind-color, #666);
    color: #ccc;
  }

  .mind-selector-btn.active {
    border-color: var(--mind-color, #666);
    color: #ccc;
  }

  .mind-indicator {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .mind-label {
    flex: 1;
    text-align: left;
  }

  .mind-chevron {
    font-size: 8px;
    color: #666;
  }

  .mind-dropdown {
    position: absolute;
    top: 100%;
    left: 0;
    margin-top: 4px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    min-width: 280px;
    max-height: 400px;
    overflow-y: auto;
    z-index: 100;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
  }

  .mind-domain-header {
    padding: 8px 12px 4px;
    font-size: 10px;
    font-weight: bold;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    background: rgba(255, 255, 255, 0.02);
    border-top: 1px solid rgba(255, 255, 255, 0.05);
  }

  .mind-domain-header:first-child {
    border-top: none;
  }

  .mind-option {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    width: 100%;
    padding: 8px 12px;
    background: none;
    border: none;
    color: #ccc;
    text-align: left;
    cursor: pointer;
    transition: background 0.15s;
  }

  .mind-option:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .mind-option.selected {
    background: rgba(255, 255, 255, 0.08);
  }

  .mind-option .mind-indicator {
    margin-top: 4px;
  }

  .mind-option-name {
    font-size: 12px;
    font-weight: 500;
  }

  .mind-option-desc {
    font-size: 10px;
    color: #666;
    display: block;
    margin-top: 2px;
  }
</style>
