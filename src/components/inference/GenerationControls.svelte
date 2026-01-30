<script>
  import { createEventDispatcher } from 'svelte';

  const dispatch = createEventDispatcher();

  export let prompt = '';
  export let maxTokens = 50;
  export let generationMode = 'standard';
  export let numDraftTokens = 4;
  export let isGenerating = false;
  export let serverStatus = 'stopped';
  export let speculativeEnabled = false;

  function generate() {
    dispatch('generate', { prompt, maxTokens, generationMode, numDraftTokens });
  }
</script>

<div class="controls">
  <div class="input-group">
    <label for="generation-prompt">Prompt</label>
    <textarea
      id="generation-prompt"
      bind:value={prompt}
      placeholder="Enter your prompt..."
      disabled={isGenerating}
    ></textarea>
  </div>

  <div class="controls-row">
    <div class="input-group small">
      <label for="max-tokens">Max Tokens</label>
      <input id="max-tokens" type="number" bind:value={maxTokens} min="10" max="500" disabled={isGenerating} />
    </div>

    <div class="input-group small">
      <label for="generation-mode">Mode</label>
      <select id="generation-mode" bind:value={generationMode} disabled={isGenerating || !speculativeEnabled}>
        <option value="standard">Standard</option>
        <option value="speculative" disabled={!speculativeEnabled}>
          Speculative {speculativeEnabled ? '' : '(No draft model)'}
        </option>
      </select>
    </div>

    {#if generationMode === 'speculative'}
      <div class="input-group small">
        <label for="draft-tokens">Draft Tokens</label>
        <input id="draft-tokens" type="range" bind:value={numDraftTokens} min="1" max="8" disabled={isGenerating} />
        <span class="range-value">{numDraftTokens}</span>
      </div>
    {/if}
  </div>

  <button
    class="generate-btn"
    on:click={generate}
    disabled={isGenerating || serverStatus !== 'running'}
  >
    {#if isGenerating}
      <span class="spinner"></span> Generating...
    {:else}
      ▶ Generate with Internal State Extraction
    {/if}
  </button>
</div>

<style>
  .input-group { margin-bottom: 1rem; }

  .input-group label {
    display: block;
    margin-bottom: 0.5rem;
    font-size: 0.85rem;
    color: #888;
  }

  .input-group textarea {
    width: 100%;
    height: 100px;
    background: #252525;
    border: 1px solid #444;
    border-radius: 8px;
    padding: 0.75rem;
    color: #e0e0e0;
    font-family: inherit;
    resize: vertical;
  }

  .controls-row {
    display: flex;
    gap: 1rem;
    flex-wrap: wrap;
    margin-bottom: 1rem;
  }

  .input-group.small {
    flex: 1;
    min-width: 120px;
  }

  .input-group.small input,
  .input-group.small select {
    width: 100%;
    background: #252525;
    border: 1px solid #444;
    border-radius: 6px;
    padding: 0.5rem;
    color: #e0e0e0;
  }

  .range-value {
    display: inline-block;
    margin-left: 0.5rem;
    padding: 0.25rem 0.5rem;
    background: #9C27B0;
    border-radius: 4px;
    font-weight: 600;
    font-size: 0.8rem;
  }

  .generate-btn {
    width: 100%;
    padding: 1rem;
    background: linear-gradient(135deg, #4CAF50, #45a049);
    border: none;
    border-radius: 8px;
    color: white;
    font-weight: 600;
    font-size: 1rem;
    cursor: pointer;
    transition: all 0.2s;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
  }

  .generate-btn:hover:not(:disabled) {
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(76, 175, 80, 0.3);
  }

  .generate-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .spinner {
    width: 18px;
    height: 18px;
    border: 2px solid rgba(255,255,255,0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin { to { transform: rotate(360deg); } }
</style>
