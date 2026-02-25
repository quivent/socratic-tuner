<script>
  export let showExportModal;
  export let selectedAdapter;
  export let exportFormat;
  export let onExport;
</script>

{#if showExportModal && selectedAdapter}
  <div
    class="modal-overlay"
    role="button"
    tabindex="0"
    on:click={() => showExportModal = false}
    on:keydown={(e) => e.key === 'Enter' && (showExportModal = false)}
  >
    <!-- svelte-ignore a11y-no-noninteractive-element-interactions -->
    <div class="modal" role="dialog" on:click|stopPropagation on:keydown|stopPropagation>
      <h3>Export Adapter</h3>

      <div class="form-group">
        <span class="adapter-display-label">Adapter: {selectedAdapter.name}</span>
      </div>

      <div class="form-group">
        <label for="export-format">Format</label>
        <select id="export-format" bind:value={exportFormat}>
          <option value="safetensors">SafeTensors (.safetensors)</option>
          <option value="pytorch">PyTorch (.pth)</option>
          <option value="gguf">GGUF (.gguf)</option>
        </select>
      </div>

      <div class="modal-actions">
        <button class="cancel-btn" on:click={() => showExportModal = false}>Cancel</button>
        <button class="save-btn" on:click={onExport}>
          Export
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.7);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .modal {
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 12px;
    padding: 24px;
    width: 400px;
    max-width: 90%;
  }

  .modal h3 {
    margin: 0 0 20px;
    color: #fff;
    font-size: 14px;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .form-group {
    margin-bottom: 16px;
  }

  .form-group label {
    display: block;
    margin-bottom: 6px;
    font-size: 12px;
    color: #888;
  }

  .adapter-display-label {
    font-size: 13px;
    color: #ccc;
  }

  select {
    width: 100%;
    background: #0d0d12;
    border: 1px solid #333;
    border-radius: 6px;
    padding: 10px 12px;
    color: #fff;
    font-size: 13px;
    box-sizing: border-box;
    cursor: pointer;
  }

  select:focus {
    outline: none;
    border-color: #4a9;
  }

  select option {
    background: #1a1a24;
    color: #fff;
  }

  .modal-actions {
    display: flex;
    gap: 12px;
    justify-content: flex-end;
  }

  .cancel-btn {
    padding: 10px 20px;
    background: none;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    cursor: pointer;
  }

  .save-btn {
    padding: 10px 20px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 6px;
    color: #fff;
    font-weight: bold;
    cursor: pointer;
  }
</style>
