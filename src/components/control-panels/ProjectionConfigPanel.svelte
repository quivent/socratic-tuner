<script>
  /**
   * ProjectionConfigPanel - Jeff Dean's safe training parameters
   *
   * These parameters prevent model corruption during KV→LoRA projection:
   * - clip_updates: Max magnitude per element (CRITICAL - default 0.1)
   * - normalize_updates: Normalize by layer
   * - learning_rate: Conservative LR (default 1e-4)
   * - lora_rank: LoRA rank (default 32)
   * - zone_scaling: Different scales per NT zone
   */

  import { invoke } from '@tauri-apps/api/core';
  import { onMount, createEventDispatcher } from 'svelte';

  const dispatch = createEventDispatcher();

  // Config state
  let config = {
    rank: 32,
    alpha: 64.0,
    learning_rate: 1e-4,
    normalize_updates: true,
    clip_updates: 0.1,
    min_delta_norm: 1e-6,
    min_singular_value_ratio: 0.01,
    momentum: 0.9,
    // Ebbinghaus decay (recency weighting)
    use_ebbinghaus_decay: true,
    decay_stability: 500,  // ~350 token half-life
    // LTP weight decay
    weight_decay: 0.9,     // 10% decay per update
    // SVD scale - CRITICAL: 3.0 optimal, 4.0 causes coherence collapse
    svd_scale: 3.0,
    use_zone_scaling: true,
    zone_scales: {
      glu: 0.8,
      gaba: 0.6,
      ach: 1.0,
      ne: 1.2,
      da: 1.5
    }
  };

  let loading = true;
  let saving = false;
  let showAdvanced = false;

  onMount(async () => {
    await loadConfig();
  });

  async function loadConfig() {
    loading = true;
    try {
      const result = await invoke('training_loop_get_projection_config');
      config = {
        rank: result.rank,
        alpha: result.alpha,
        learning_rate: result.learning_rate,
        normalize_updates: result.normalize_updates,
        clip_updates: result.clip_updates,
        min_delta_norm: result.min_delta_norm,
        min_singular_value_ratio: result.min_singular_value_ratio,
        momentum: result.momentum,
        use_ebbinghaus_decay: result.use_ebbinghaus_decay ?? true,
        decay_stability: result.decay_stability ?? 500,
        weight_decay: result.weight_decay ?? 0.9,
        svd_scale: result.svd_scale ?? 3.0,
        use_zone_scaling: result.use_zone_scaling,
        zone_scales: result.zone_scales
      };
    } catch (e) {
      console.warn('Could not load projection config:', e);
    }
    loading = false;
  }

  async function saveConfig() {
    saving = true;
    try {
      await invoke('training_loop_set_projection_config', {
        config: {
          rank: config.rank,
          alpha: config.alpha,
          learning_rate: config.learning_rate,
          normalize_updates: config.normalize_updates,
          clip_updates: config.clip_updates,
          min_delta_norm: config.min_delta_norm,
          min_singular_value_ratio: config.min_singular_value_ratio,
          momentum: config.momentum,
          use_ebbinghaus_decay: config.use_ebbinghaus_decay,
          decay_stability: config.decay_stability,
          weight_decay: config.weight_decay,
          svd_scale: config.svd_scale,
          use_zone_scaling: config.use_zone_scaling,
          zone_scale_glu: config.zone_scales.glu,
          zone_scale_gaba: config.zone_scales.gaba,
          zone_scale_ach: config.zone_scales.ach,
          zone_scale_ne: config.zone_scales.ne,
          zone_scale_da: config.zone_scales.da
        }
      });
      dispatch('saved');
    } catch (e) {
      console.error('Failed to save config:', e);
    }
    saving = false;
  }

  function resetToDefaults() {
    config = {
      rank: 32,
      alpha: 64.0,
      learning_rate: 1e-4,
      normalize_updates: true,
      clip_updates: 0.1,
      min_delta_norm: 1e-6,
      min_singular_value_ratio: 0.01,
      momentum: 0.9,
      // Ebbinghaus decay (recency weighting)
      use_ebbinghaus_decay: true,
      decay_stability: 500,  // ~350 token half-life
      // LTP weight decay
      weight_decay: 0.9,     // 10% decay per update
      // SVD scale - CRITICAL: 3.0 optimal
      svd_scale: 3.0,
      use_zone_scaling: true,
      zone_scales: {
        glu: 0.8,
        gaba: 0.6,
        ach: 1.0,
        ne: 1.2,
        da: 1.5
      }
    };
  }

  // Format learning rate for display
  $: lrDisplay = config.learning_rate.toExponential(1);
</script>

<section class="panel projection-config">
  <h3>
    <span class="icon">&#x1F6E1;</span>
    Training Safety
    <span class="badge safe">JEFF'S PARAMS</span>
  </h3>

  {#if loading}
    <div class="loading">Loading configuration...</div>
  {:else}
    <div class="config-grid">
      <!-- Critical Safety Parameters -->
      <div class="config-group critical">
        <span class="group-label">
          <span class="warning-icon">&#x26A0;&#xFE0F;</span>
          Critical (Prevent Corruption)
        </span>

        <div class="config-row">
          <label for="clip">Clip Updates</label>
          <input
            id="clip"
            type="range"
            min="0.01"
            max="0.5"
            step="0.01"
            bind:value={config.clip_updates}
          />
          <span class="value">{config.clip_updates.toFixed(2)}</span>
        </div>

        <div class="config-row">
          <label for="normalize">Normalize</label>
          <input
            id="normalize"
            type="checkbox"
            bind:checked={config.normalize_updates}
          />
          <span class="value">{config.normalize_updates ? 'Yes' : 'No'}</span>
        </div>

        <div class="config-row">
          <label for="lr">Learning Rate</label>
          <input
            id="lr"
            type="range"
            min="-6"
            max="-2"
            step="0.5"
            value={Math.log10(config.learning_rate)}
            on:input={(e) => config.learning_rate = Math.pow(10, parseFloat(e.target.value))}
          />
          <span class="value">{lrDisplay}</span>
        </div>
      </div>

      <!-- LoRA Parameters -->
      <div class="config-group">
        <span class="group-label">LoRA Parameters</span>

        <div class="config-row">
          <label for="rank">Rank</label>
          <input
            id="rank"
            type="range"
            min="4"
            max="64"
            step="4"
            bind:value={config.rank}
          />
          <span class="value">{config.rank}</span>
        </div>

        <div class="config-row">
          <label for="alpha">Alpha</label>
          <input
            id="alpha"
            type="range"
            min="16"
            max="128"
            step="8"
            bind:value={config.alpha}
          />
          <span class="value">{config.alpha}</span>
        </div>
      </div>

      <!-- SVD Scale + Decay (New from presence_experiment.py) -->
      <div class="config-group decay">
        <span class="group-label">
          <span class="scale-icon">&#x2728;</span>
          SVD Scale + Decay
        </span>

        <div class="config-row">
          <label for="svd_scale">SVD Scale</label>
          <input
            id="svd_scale"
            type="range"
            min="1.0"
            max="5.0"
            step="0.5"
            bind:value={config.svd_scale}
          />
          <span class="value" class:danger={config.svd_scale >= 4.0}>{config.svd_scale.toFixed(1)}</span>
        </div>
        {#if config.svd_scale >= 4.0}
          <div class="warning-text">Scale 4.0+ causes coherence collapse!</div>
        {/if}

        <div class="config-row">
          <label for="ebbinghaus">Ebbinghaus</label>
          <input
            id="ebbinghaus"
            type="checkbox"
            bind:checked={config.use_ebbinghaus_decay}
          />
          <span class="value">{config.use_ebbinghaus_decay ? 'On' : 'Off'}</span>
        </div>

        {#if config.use_ebbinghaus_decay}
          <div class="config-row">
            <label for="stability">Stability (S)</label>
            <input
              id="stability"
              type="range"
              min="100"
              max="1000"
              step="50"
              bind:value={config.decay_stability}
            />
            <span class="value">{config.decay_stability}</span>
          </div>
          <div class="hint-text">Half-life: ~{Math.round(0.693 * config.decay_stability)} tokens</div>
        {/if}

        <div class="config-row">
          <label for="weight_decay">LTP Decay</label>
          <input
            id="weight_decay"
            type="range"
            min="0.5"
            max="1.0"
            step="0.05"
            bind:value={config.weight_decay}
          />
          <span class="value">{(config.weight_decay * 100).toFixed(0)}%</span>
        </div>
        <div class="hint-text">{((1 - config.weight_decay) * 100).toFixed(0)}% decay per update</div>
      </div>

      <!-- Zone Scaling -->
      <div class="config-group zones">
        <label class="group-label" for="zone-scaling-toggle">
          Zone Scaling
        </label>
        <input
          id="zone-scaling-toggle"
          type="checkbox"
          bind:checked={config.use_zone_scaling}
          style="margin-left: 8px;"
        />

        {#if config.use_zone_scaling}
          <div class="zone-grid">
            <div class="zone glu">
              <span class="zone-name">GLU</span>
              <span class="zone-layers">0-9</span>
              <input
                type="number"
                min="0.1"
                max="2.0"
                step="0.1"
                bind:value={config.zone_scales.glu}
              />
            </div>
            <div class="zone gaba">
              <span class="zone-name">GABA</span>
              <span class="zone-layers">10-19</span>
              <input
                type="number"
                min="0.1"
                max="2.0"
                step="0.1"
                bind:value={config.zone_scales.gaba}
              />
            </div>
            <div class="zone ach">
              <span class="zone-name">ACh</span>
              <span class="zone-layers">20-49</span>
              <input
                type="number"
                min="0.1"
                max="2.0"
                step="0.1"
                bind:value={config.zone_scales.ach}
              />
            </div>
            <div class="zone ne">
              <span class="zone-name">NE</span>
              <span class="zone-layers">50-69</span>
              <input
                type="number"
                min="0.1"
                max="2.0"
                step="0.1"
                bind:value={config.zone_scales.ne}
              />
            </div>
            <div class="zone da">
              <span class="zone-name">DA</span>
              <span class="zone-layers">70-79</span>
              <input
                type="number"
                min="0.1"
                max="2.0"
                step="0.1"
                bind:value={config.zone_scales.da}
              />
            </div>
          </div>
        {/if}
      </div>

      <!-- Advanced toggle -->
      <button class="toggle-advanced" on:click={() => showAdvanced = !showAdvanced}>
        {showAdvanced ? 'Hide Advanced' : 'Show Advanced'}
      </button>

      {#if showAdvanced}
        <div class="config-group advanced">
          <span class="group-label">Advanced Filtering</span>

          <div class="config-row">
            <label for="minDelta">Min Delta Norm</label>
            <input
              id="minDelta"
              type="number"
              step="0.000001"
              bind:value={config.min_delta_norm}
            />
          </div>

          <div class="config-row">
            <label for="minSV">Min SV Ratio</label>
            <input
              id="minSV"
              type="number"
              step="0.01"
              bind:value={config.min_singular_value_ratio}
            />
          </div>

          <div class="config-row">
            <label for="momentum">Momentum</label>
            <input
              id="momentum"
              type="range"
              min="0"
              max="0.99"
              step="0.01"
              bind:value={config.momentum}
            />
            <span class="value">{config.momentum.toFixed(2)}</span>
          </div>
        </div>
      {/if}
    </div>

    <div class="actions">
      <button class="btn-reset" on:click={resetToDefaults}>
        Reset to Defaults
      </button>
      <button class="btn-save" on:click={saveConfig} disabled={saving}>
        {saving ? 'Saving...' : 'Apply'}
      </button>
    </div>
  {/if}
</section>

<style>
  .panel {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
  }

  .panel h3 {
    margin: 0 0 16px;
    font-size: 14px;
    color: #fff;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .icon {
    font-size: 16px;
  }

  .badge {
    font-size: 9px;
    padding: 2px 6px;
    border-radius: 3px;
    font-weight: bold;
    margin-left: auto;
  }

  .badge.safe {
    background: #4a9;
    color: #000;
  }

  .loading {
    color: #666;
    font-style: italic;
    padding: 20px;
    text-align: center;
  }

  .config-grid {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .config-group {
    background: rgba(0, 0, 0, 0.3);
    border-radius: 6px;
    padding: 12px;
  }

  .config-group.critical {
    border: 1px solid rgba(255, 160, 0, 0.3);
    background: rgba(255, 160, 0, 0.05);
  }

  .group-label {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    font-weight: bold;
    color: #888;
    text-transform: uppercase;
    margin-bottom: 12px;
    letter-spacing: 0.5px;
  }

  .warning-icon {
    font-size: 14px;
  }

  .config-row {
    display: grid;
    grid-template-columns: 100px 1fr 60px;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }

  .config-row label {
    font-size: 12px;
    color: #aaa;
  }

  .config-row input[type="range"] {
    width: 100%;
    accent-color: #4a9;
  }

  .config-row input[type="checkbox"] {
    width: 18px;
    height: 18px;
    accent-color: #4a9;
  }

  .config-row input[type="number"] {
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    padding: 4px 8px;
    color: #fff;
    font-size: 12px;
    width: 100%;
  }

  .value {
    font-size: 12px;
    font-family: monospace;
    color: #4a9;
    text-align: right;
  }

  .zone-grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 8px;
  }

  .zone {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 8px;
    border-radius: 4px;
    background: rgba(0, 0, 0, 0.3);
  }

  .zone-name {
    font-size: 10px;
    font-weight: bold;
    color: #fff;
  }

  .zone-layers {
    font-size: 9px;
    color: #666;
    margin-bottom: 4px;
  }

  .zone input {
    width: 50px;
    text-align: center;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 3px;
    color: #fff;
    font-size: 11px;
    padding: 3px;
  }

  .zone.glu { border-top: 2px solid #32CD32; }
  .zone.gaba { border-top: 2px solid #FF6B6B; }
  .zone.ach { border-top: 2px solid #4ecdc4; }
  .zone.ne { border-top: 2px solid #ff9f43; }
  .zone.da { border-top: 2px solid #a55eea; }

  .config-group.decay {
    border: 1px solid rgba(39, 174, 96, 0.3);
    background: rgba(39, 174, 96, 0.05);
  }

  .scale-icon {
    font-size: 14px;
  }

  .value.danger {
    color: #f44 !important;
    font-weight: bold;
  }

  .warning-text {
    font-size: 10px;
    color: #f44;
    margin-top: -4px;
    margin-bottom: 8px;
    padding-left: 110px;
  }

  .hint-text {
    font-size: 10px;
    color: #666;
    margin-top: -4px;
    margin-bottom: 8px;
    padding-left: 110px;
  }

  .toggle-advanced {
    background: none;
    border: 1px dashed #333;
    color: #666;
    padding: 6px 12px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 11px;
  }

  .toggle-advanced:hover {
    border-color: #555;
    color: #888;
  }

  .config-group.advanced {
    border: 1px dashed #333;
  }

  .actions {
    display: flex;
    gap: 10px;
    margin-top: 16px;
    padding-top: 12px;
    border-top: 1px solid #1a1a24;
  }

  .btn-reset {
    flex: 1;
    padding: 8px;
    background: #1a1a24;
    border: 1px solid #333;
    color: #888;
    border-radius: 4px;
    cursor: pointer;
    font-size: 12px;
  }

  .btn-reset:hover {
    background: #222;
  }

  .btn-save {
    flex: 1;
    padding: 8px;
    background: #4a9;
    border: none;
    color: #000;
    border-radius: 4px;
    cursor: pointer;
    font-size: 12px;
    font-weight: bold;
  }

  .btn-save:hover {
    background: #5ba;
  }

  .btn-save:disabled {
    background: #333;
    color: #666;
    cursor: not-allowed;
  }
</style>
