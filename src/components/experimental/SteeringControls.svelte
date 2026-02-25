<script>
  /**
   * SteeringControls - Steering vector extraction and application
   *
   * Features:
   * - Extract steering vectors from discourse sessions
   * - Apply/remove steering vectors with adjustable scale
   * - Real-time status display
   */

  import { onMount } from 'svelte';
  import { extractSteeringVector, applySteeringVector, removeSteeringVector, getSteeringStatus } from '../lib/api';
  import { steeringActive, steeringScale, currentSteeringVector } from '../lib/stores';

  export let discourseId = null;

  let extracting = false;
  let applying = false;
  let error = null;
  let qualityThreshold = 0.6;

  onMount(async () => {
    await refreshStatus();
  });

  async function refreshStatus() {
    try {
      const status = await getSteeringStatus();
      steeringActive.set(status.active || false);
      currentSteeringVector.set(status.vector_path || null);
      steeringScale.set(status.scale || 1.0);
    } catch (e) {
      console.warn('Could not fetch steering status:', e);
    }
  }

  async function handleExtract() {
    if (!discourseId) {
      error = 'No active discourse selected';
      return;
    }

    extracting = true;
    error = null;

    try {
      const result = await extractSteeringVector(discourseId, qualityThreshold);
      currentSteeringVector.set(result.vector_path);

      // Auto-apply after extraction
      await handleApply();
    } catch (e) {
      error = e.toString();
      console.error('Extraction failed:', e);
    } finally {
      extracting = false;
    }
  }

  async function handleApply() {
    if (!$currentSteeringVector) return;

    applying = true;
    error = null;

    try {
      await applySteeringVector($currentSteeringVector, $steeringScale);
      steeringActive.set(true);
    } catch (e) {
      error = e.toString();
      console.error('Apply failed:', e);
    } finally {
      applying = false;
    }
  }

  async function handleRemove() {
    applying = true;
    error = null;

    try {
      await removeSteeringVector();
      steeringActive.set(false);
    } catch (e) {
      error = e.toString();
      console.error('Remove failed:', e);
    } finally {
      applying = false;
    }
  }

  async function handleToggle() {
    if ($steeringActive) {
      await handleRemove();
    } else {
      await handleApply();
    }
  }

  async function handleScaleChange() {
    if ($steeringActive && $currentSteeringVector) {
      await handleApply();
    }
  }

  function getVectorName(path) {
    if (!path) return null;
    const parts = path.split('/');
    return parts[parts.length - 1];
  }
</script>

<div class="steering-controls">
  <div class="header">
    <h3>
      <span class="icon">🎯</span>
      Steering Vector
    </h3>
    <div class="status" class:active={$steeringActive}>
      {$steeringActive ? '● ACTIVE' : '○ INACTIVE'}
    </div>
  </div>

  <div class="controls">
    <div class="extract-section">
      <div class="control-row">
        <label class="control-label">
          Quality Threshold
          <input
            type="range"
            min="0.1"
            max="1.0"
            step="0.05"
            bind:value={qualityThreshold}
            class="threshold-slider"
          />
          <span class="value-display">{qualityThreshold.toFixed(2)}</span>
        </label>
      </div>

      <button
        class="extract-btn"
        on:click={handleExtract}
        disabled={!discourseId || extracting}
      >
        {#if extracting}
          <span class="spinner"></span> Extracting...
        {:else}
          <span class="btn-icon">⚡</span> Extract from Session
        {/if}
      </button>
    </div>

    {#if $currentSteeringVector}
      <div class="vector-section">
        <div class="vector-info">
          <span class="vector-label">Vector:</span>
          <span class="vector-name">{getVectorName($currentSteeringVector)}</span>
        </div>

        <div class="control-row">
          <label class="control-label">
            Scale: {$steeringScale.toFixed(1)}x
            <input
              type="range"
              min="0.1"
              max="3.0"
              step="0.1"
              bind:value={$steeringScale}
              on:change={handleScaleChange}
              class="scale-slider"
            />
          </label>
        </div>

        <div class="action-buttons">
          <button
            class="toggle-btn"
            class:active={$steeringActive}
            on:click={handleToggle}
            disabled={applying}
          >
            {#if applying}
              <span class="mini-spinner"></span>
            {:else}
              {$steeringActive ? 'Disable' : 'Enable'}
            {/if}
          </button>

          <button
            class="refresh-btn"
            on:click={refreshStatus}
            title="Refresh status"
          >
            🔄
          </button>
        </div>
      </div>
    {:else}
      <div class="no-vector">
        <p>No vector extracted yet. Extract from a discourse session to begin steering.</p>
      </div>
    {/if}
  </div>

  {#if error}
    <div class="error-message">
      <span class="error-icon">⚠️</span>
      {error}
    </div>
  {/if}
</div>

<style>
  .steering-controls {
    background: #0d0d12;
    border: 1px solid #4169E1;
    border-radius: 8px;
    overflow: hidden;
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    background: rgba(65, 105, 225, 0.1);
    border-bottom: 1px solid #4169E1;
  }

  .header h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
    font-size: 14px;
    color: #fff;
  }

  .icon {
    font-size: 16px;
  }

  .status {
    font-family: monospace;
    font-size: 11px;
    padding: 4px 10px;
    border-radius: 12px;
    background: rgba(102, 102, 102, 0.2);
    color: #888;
    font-weight: bold;
  }

  .status.active {
    color: #32CD32;
    background: rgba(50, 205, 50, 0.15);
    box-shadow: 0 0 8px rgba(50, 205, 50, 0.3);
  }

  .controls {
    padding: 16px;
  }

  .extract-section {
    margin-bottom: 16px;
  }

  .control-row {
    margin-bottom: 12px;
  }

  .control-label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
  }

  .threshold-slider,
  .scale-slider {
    width: 100%;
    height: 4px;
    -webkit-appearance: none;
    appearance: none;
    background: #1a1a24;
    border-radius: 2px;
    outline: none;
  }

  .threshold-slider::-webkit-slider-thumb,
  .scale-slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 14px;
    height: 14px;
    background: #4169E1;
    border-radius: 50%;
    cursor: pointer;
  }

  .value-display {
    font-size: 12px;
    color: #4169E1;
    font-family: monospace;
    font-weight: bold;
  }

  .extract-btn {
    width: 100%;
    padding: 10px;
    background: linear-gradient(135deg, #4169E1 0%, #1E3A8A 100%);
    border: none;
    border-radius: 6px;
    color: #fff;
    font-size: 13px;
    font-weight: bold;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    transition: all 0.2s;
  }

  .extract-btn:hover:not(:disabled) {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(65, 105, 225, 0.3);
  }

  .extract-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-icon {
    font-size: 14px;
  }

  .spinner {
    width: 14px;
    height: 14px;
    border: 2px solid rgba(255, 255, 255, 0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  .mini-spinner {
    display: inline-block;
    width: 12px;
    height: 12px;
    border: 2px solid rgba(255, 255, 255, 0.3);
    border-top-color: white;
    border-radius: 50%;
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .vector-section {
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .vector-info {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    padding: 8px 12px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 4px;
  }

  .vector-label {
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .vector-name {
    font-size: 11px;
    color: #4169E1;
    font-family: monospace;
    font-weight: bold;
  }

  .action-buttons {
    display: flex;
    gap: 8px;
  }

  .toggle-btn {
    flex: 1;
    padding: 8px 16px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    font-size: 12px;
    font-weight: bold;
    cursor: pointer;
    transition: all 0.2s;
  }

  .toggle-btn:hover:not(:disabled) {
    border-color: #4169E1;
    color: #4169E1;
  }

  .toggle-btn.active {
    background: rgba(50, 205, 50, 0.15);
    border-color: #32CD32;
    color: #32CD32;
  }

  .toggle-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .refresh-btn {
    width: 40px;
    padding: 8px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    cursor: pointer;
    font-size: 14px;
    transition: all 0.2s;
  }

  .refresh-btn:hover {
    border-color: #4169E1;
    transform: rotate(90deg);
  }

  .no-vector {
    padding: 16px;
    background: rgba(255, 255, 255, 0.02);
    border-radius: 6px;
    border: 1px dashed #333;
  }

  .no-vector p {
    margin: 0;
    font-size: 12px;
    color: #666;
    text-align: center;
  }

  .error-message {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 16px;
    padding: 10px 12px;
    background: rgba(244, 68, 68, 0.1);
    border: 1px solid #f44;
    border-radius: 6px;
    color: #f44;
    font-size: 11px;
  }

  .error-icon {
    font-size: 14px;
  }
</style>
