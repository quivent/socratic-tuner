<script>
  import { createEventDispatcher } from 'svelte';

  export let daConfig; // { k_factor, min_turns }

  const dispatch = createEventDispatcher();

  let kFactor = daConfig?.k_factor ?? 1.5;
  let minTurns = daConfig?.min_turns ?? 3;

  let timer;
  function debouncedEmit() {
    clearTimeout(timer);
    timer = setTimeout(emitChange, 200);
  }

  function emitChange() {
    dispatch('change', { k_factor: kFactor, min_turns: minTurns });
  }
</script>

<div class="config-editor">
  <div class="section">
    <div class="section-hdr">DA Detection</div>
    <div class="config-display">
      Train when z-score &gt; <span class="val-highlight">{kFactor.toFixed(1)}σ</span>
      &amp; turns &ge; <span class="val-highlight">{minTurns}</span>
    </div>
    <div class="config-sub">
      Raw DA zone mean (layers 70-80) compared against session running mean ± stddev
    </div>
  </div>

  <div class="section">
    <div class="section-hdr">Sensitivity (k-factor)</div>
    <div class="param-row">
      <input type="range" min="0.5" max="3.0" step="0.1"
             bind:value={kFactor} on:input={debouncedEmit} class="param-slider" />
      <input type="number" min="0.5" max="3.0" step="0.1"
             bind:value={kFactor} on:input={debouncedEmit} class="param-num" />
      <span class="param-unit">σ</span>
    </div>
    <div class="param-desc">
      {#if kFactor <= 1.0}
        Very sensitive — most turns above average will train
      {:else if kFactor <= 1.5}
        Moderate — trains on notably above-average turns
      {:else if kFactor <= 2.0}
        Selective — only distinctly high-DA turns train
      {:else}
        Strict — only exceptional outlier turns train
      {/if}
    </div>
  </div>

  <div class="section">
    <div class="section-hdr">Minimum Turns</div>
    <div class="param-row">
      <input type="range" min="2" max="10" step="1"
             bind:value={minTurns} on:input={debouncedEmit} class="param-slider" />
      <input type="number" min="2" max="10" step="1"
             bind:value={minTurns} on:input={debouncedEmit} class="param-num" />
      <span class="param-unit">turns</span>
    </div>
    <div class="param-desc">
      Turns needed to establish session baseline before training eligibility
    </div>
  </div>
</div>

<style>
  .config-editor {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .section + .section {
    padding-top: 6px;
    border-top: 1px solid var(--border-primary);
  }

  .section-hdr {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.6px;
  }

  .config-display {
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 11px;
    color: #4ade80;
    background: rgba(74, 222, 128, 0.06);
    padding: 5px 8px;
    border-radius: 3px;
    border: 1px solid rgba(74, 222, 128, 0.12);
    text-align: center;
  }

  .val-highlight {
    font-weight: 700;
    color: #facc15;
  }

  .config-sub {
    font-family: monospace;
    font-size: 9px;
    color: var(--text-disabled);
    text-align: center;
  }

  .param-row {
    display: grid;
    grid-template-columns: 1fr 48px 16px;
    align-items: center;
    gap: 4px;
  }

  .param-slider {
    width: 100%;
    height: 14px;
    accent-color: #4ade80;
    cursor: pointer;
  }

  .param-num {
    width: 48px;
    font-family: monospace;
    font-size: 10px;
    color: var(--text-primary);
    background: var(--bg-input, var(--bg-primary));
    border: 1px solid var(--border-secondary, var(--border-primary));
    border-radius: 2px;
    padding: 1px 3px;
    text-align: right;
    -moz-appearance: textfield;
    appearance: textfield;
  }

  .param-num::-webkit-inner-spin-button,
  .param-num::-webkit-outer-spin-button {
    -webkit-appearance: none;
    appearance: none;
    margin: 0;
  }

  .param-unit {
    font-size: 9px;
    color: var(--text-muted);
    font-family: monospace;
  }

  .param-desc {
    font-size: 8px;
    color: var(--text-disabled);
    line-height: 1.3;
  }
</style>
