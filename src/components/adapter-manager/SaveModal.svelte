<script>
  import { discourseTurns, totalDelta } from '../../lib/stores.js';

  export let showSaveModal;
  export let saveName;
  export let saveNotes;
  export let onSave;
  export let formatDelta;
</script>

{#if showSaveModal}
  <div
    class="modal-overlay"
    role="button"
    tabindex="0"
    on:click={() => showSaveModal = false}
    on:keydown={(e) => e.key === 'Enter' && (showSaveModal = false)}
  >
    <!-- svelte-ignore a11y-no-noninteractive-element-interactions -->
    <div class="modal" role="dialog" on:click|stopPropagation on:keydown|stopPropagation>
      <h3>Save Adapter</h3>

      <div class="form-group">
        <label for="adapter-name">Name</label>
        <input
          id="adapter-name"
          type="text"
          bind:value={saveName}
          placeholder="e.g., discourse_2_turn_22"
        />
      </div>

      <div class="form-group">
        <label for="adapter-notes">Notes (optional)</label>
        <textarea
          id="adapter-notes"
          bind:value={saveNotes}
          placeholder="Describe what this adapter learned..."
          rows="3"
        ></textarea>
      </div>

      <div class="modal-stats">
        <div class="stat">
          <span class="label">Turns</span>
          <span class="value">{$discourseTurns.length}</span>
        </div>
        <div class="stat">
          <span class="label">Total Delta</span>
          <span class="value">{formatDelta($totalDelta)}</span>
        </div>
      </div>

      <div class="modal-actions">
        <button class="cancel-btn" on:click={() => showSaveModal = false}>Cancel</button>
        <button class="save-btn" on:click={onSave} disabled={!saveName.trim()}>
          Save Adapter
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

  .form-group input,
  .form-group textarea {
    width: 100%;
    background: #0d0d12;
    border: 1px solid #333;
    border-radius: 6px;
    padding: 10px 12px;
    color: #fff;
    font-size: 13px;
    box-sizing: border-box;
  }

  .form-group input:focus,
  .form-group textarea:focus {
    outline: none;
    border-color: #4a9;
  }

  .modal-stats {
    display: flex;
    gap: 24px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    margin-bottom: 16px;
  }

  .stat {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .stat .label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .stat .value {
    font-size: 13px;
    color: #4a9;
    font-family: monospace;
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

  .save-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
