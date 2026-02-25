<script>
  import { onMount } from 'svelte';
  import { slide } from 'svelte/transition';
  import { ttGetTrainingConfig, ttSetTrainingConfig } from '../../lib/torchTunerApi.js';

  // ── Config state (matches Rust TrainingConfig struct exactly) ──
  let config = {
    learning_rate: 5e-5, iterations: 3, batch_size: 4,
    lora_rank: 16, lora_alpha: 32.0, lora_dropout: 0.05,
    lora_layers: 16, max_seq_length: 2048, weight_decay: 0.9,
    use_zone_scaling: false,
    zone_scales: { glu: 1.0, gaba: 1.0, ach: 1.0, ne: 1.0, da: 1.5 },
    base_adapter: '',
  };

  let saved = false;
  let saveError = '';
  let lrText = '5.0e-5';

  // ── Derived computations ──
  $: effectiveScale = config.lora_alpha / (config.lora_rank || 1);
  $: scaleClass = effectiveScale >= 0.1 && effectiveScale <= 10
    ? (effectiveScale >= 0.5 && effectiveScale <= 4.0 ? 'typical' : 'caution')
    : 'extreme';

  // VRAM estimate: rough heuristic based on rank and batch size
  // LoRA params ~ 2 * rank * hidden_dim * num_layers * 2 bytes (fp16)
  // Assume hidden_dim=4096, num_layers=config.lora_layers
  $: loraParams = 2 * config.lora_rank * 4096 * config.lora_layers;
  $: vramLoRA = (loraParams * 2 / (1024 * 1024)).toFixed(1); // MB
  $: vramBatch = (config.batch_size * config.max_seq_length * 2 / (1024 * 1024)).toFixed(1); // MB activations
  $: vramTotal = (parseFloat(vramLoRA) + parseFloat(vramBatch)).toFixed(0);

  // Overfitting risk heuristic
  $: overfitRisk = config.iterations > 10 ? 'high' : config.iterations > 5 ? 'moderate' : 'low';

  // Effective LR per step
  $: effectiveLR = (config.learning_rate * effectiveScale).toExponential(2);

  // ── Zone metadata ──
  const ZONES = [
    { key: 'glu',  label: 'GLU',  color: '#4ade80', desc: 'Glutamate — excitatory baseline. Layers 0-10. Drives activation strength.' },
    { key: 'gaba', label: 'GABA', color: '#60a5fa', desc: 'GABA — inhibitory regulation. Layers 11-25. Controls suppression patterns.' },
    { key: 'ach',  label: 'ACh',  color: '#facc15', desc: 'Acetylcholine — attention focus. Layers 26-45. Modulates head selectivity.' },
    { key: 'ne',   label: 'NE',   color: '#c084fc', desc: 'Norepinephrine — arousal/novelty. Layers 46-64. Sharpens novel signals.' },
    { key: 'da',   label: 'DA',   color: '#f87171', desc: 'Dopamine — reward/learning. Layers 65-80. Aggregated learning signal.' },
  ];

  // ── Learning rate parse/format ──
  function parseLR(text) {
    const v = parseFloat(text);
    if (!isNaN(v) && v >= 1e-7 && v <= 1e-2) {
      config.learning_rate = v;
      return true;
    }
    return false;
  }

  function formatLR(val) {
    if (val === 0) return '0.0e+0';
    const exp = Math.floor(Math.log10(Math.abs(val)));
    const mantissa = val / Math.pow(10, exp);
    return `${mantissa.toFixed(1)}e${exp >= 0 ? '+' : ''}${exp}`;
  }

  function handleLRInput(e) {
    lrText = e.target.value;
  }

  function handleLRBlur() {
    if (parseLR(lrText)) {
      lrText = formatLR(config.learning_rate);
    } else {
      lrText = formatLR(config.learning_rate);
    }
  }

  function handleLRKeydown(e) {
    if (e.key === 'Enter') {
      e.target.blur();
    }
  }

  // ── Clamping helpers ──
  function clamp(val, min, max) {
    return Math.min(max, Math.max(min, val));
  }

  function clampInt(val, min, max) {
    return Math.round(clamp(val, min, max));
  }

  function handleRankChange(e) {
    config.lora_rank = clampInt(parseFloat(e.target.value) || 16, 1, 256);
  }

  function handleEpochsChange(e) {
    config.iterations = clampInt(parseFloat(e.target.value) || 3, 1, 100);
  }

  function handleBatchChange(e) {
    config.batch_size = clampInt(parseFloat(e.target.value) || 4, 1, 64);
  }

  function handleDropoutChange(e) {
    config.lora_dropout = Math.round(clamp(parseFloat(e.target.value) || 0, 0.0, 0.5) * 100) / 100;
  }

  function handleAlphaChange(e) {
    config.lora_alpha = Math.round(clamp(parseFloat(e.target.value) || 32, 0.1, 128.0) * 10) / 10;
  }

  function handleLayersChange(e) {
    config.lora_layers = clampInt(parseFloat(e.target.value) || 16, 1, 80);
  }

  function handleSeqChange(e) {
    config.max_seq_length = clampInt(parseFloat(e.target.value) || 2048, 256, 8192);
  }

  function handleDecayChange(e) {
    config.weight_decay = Math.round(clamp(parseFloat(e.target.value) || 0, 0, 1) * 100) / 100;
  }

  // ── Save ──
  onMount(async () => {
    try {
      const loaded = await ttGetTrainingConfig();
      config = {
        ...config,
        ...loaded,
        zone_scales: loaded.zone_scales || config.zone_scales,
        base_adapter: loaded.base_adapter || '',
      };
      lrText = formatLR(config.learning_rate);
    } catch {}
  });

  async function saveConfig() {
    saveError = '';
    try {
      const payload = {
        ...config,
        zone_scales: config.use_zone_scaling ? config.zone_scales : null,
        base_adapter: config.base_adapter || null,
      };
      await ttSetTrainingConfig(payload);
      saved = true;
      setTimeout(() => { saved = false; }, 3000);
    } catch (e) {
      saveError = String(e);
      console.error('Failed to save config:', e);
    }
  }
</script>

<div class="tc">
  <!-- ── Parameter Register Table ── -->
  <div class="register-table">

    <!-- Row: LoRA Rank -->
    <div class="reg-row">
      <div class="reg-label">LORA RANK</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.lora_rank}
          on:change={handleRankChange} min="1" max="256" step="1" />
        <span class="reg-unit">dim</span>
      </div>
      <div class="reg-desc">Low-rank adaptation dimension. Higher = more expressive, more VRAM. Typical: 8-64.</div>
    </div>

    <!-- Row: Learning Rate -->
    <div class="reg-row">
      <div class="reg-label">LEARNING RATE</div>
      <div class="reg-input-group">
        <input type="text" class="reg-value lr-input" value={lrText}
          on:input={handleLRInput} on:blur={handleLRBlur} on:keydown={handleLRKeydown}
          spellcheck="false" autocomplete="off" />
        <span class="reg-unit">step<sup>-1</sup></span>
      </div>
      <div class="reg-desc">Step size for weight updates. Too high -> divergence. Too low -> no learning. [1e-7, 1e-2]</div>
    </div>

    <!-- Row: Epochs -->
    <div class="reg-row">
      <div class="reg-label">EPOCHS</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.iterations}
          on:change={handleEpochsChange} min="1" max="100" step="1" />
        <span class="reg-unit">pass</span>
      </div>
      <div class="reg-desc">Full passes over training data. More epochs risk overfitting on small datasets.</div>
    </div>

    <!-- Row: Batch Size -->
    <div class="reg-row">
      <div class="reg-label">BATCH SIZE</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.batch_size}
          on:change={handleBatchChange} min="1" max="64" step="1" />
        <span class="reg-unit">samp</span>
      </div>
      <div class="reg-desc">Samples per gradient step. Larger = smoother gradients, more VRAM.</div>
    </div>

    <!-- Row: Dropout -->
    <div class="reg-row">
      <div class="reg-label">DROPOUT</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.lora_dropout.toFixed(2)}
          on:change={handleDropoutChange} min="0" max="0.5" step="0.01" />
        <span class="reg-unit">prob</span>
      </div>
      <div class="reg-desc">Regularization probability. Prevents co-adaptation of hidden units.</div>
    </div>

    <!-- Row: Alpha -->
    <div class="reg-row">
      <div class="reg-label">ALPHA</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.lora_alpha}
          on:change={handleAlphaChange} min="0.1" max="128" step="0.1" />
        <span class="reg-unit">scale</span>
      </div>
      <div class="reg-desc">LoRA scaling factor. Effective scale = alpha / rank. Higher = stronger adaptation.</div>
    </div>

    <!-- Effective Scale Badge -->
    <div class="reg-row scale-indicator">
      <div class="reg-label">EFF. SCALE</div>
      <div class="reg-input-group">
        <span class="scale-badge {scaleClass}">{effectiveScale.toFixed(2)}</span>
        <span class="reg-unit">a/r</span>
      </div>
      <div class="reg-desc">
        alpha({config.lora_alpha}) / rank({config.lora_rank}).
        {#if scaleClass === 'typical'}Typical range.{:else if scaleClass === 'caution'}Outside typical 0.5-4.0.{:else}Extreme — verify intent.{/if}
      </div>
    </div>

    <!-- Separator -->
    <div class="reg-separator"></div>

    <!-- Row: LoRA Layers -->
    <div class="reg-row">
      <div class="reg-label">LORA LAYERS</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.lora_layers}
          on:change={handleLayersChange} min="1" max="80" step="1" />
        <span class="reg-unit">layer</span>
      </div>
      <div class="reg-desc">Number of transformer layers to apply LoRA adapters. More = broader adaptation.</div>
    </div>

    <!-- Row: Max Seq Length -->
    <div class="reg-row">
      <div class="reg-label">MAX SEQ LEN</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.max_seq_length}
          on:change={handleSeqChange} min="256" max="8192" step="256" />
        <span class="reg-unit">tok</span>
      </div>
      <div class="reg-desc">Maximum token sequence length for training contexts.</div>
    </div>

    <!-- Row: Weight Decay -->
    <div class="reg-row">
      <div class="reg-label">WEIGHT DECAY</div>
      <div class="reg-input-group">
        <input type="number" class="reg-value" value={config.weight_decay}
          on:change={handleDecayChange} min="0" max="1" step="0.01" />
        <span class="reg-unit">L2</span>
      </div>
      <div class="reg-desc">L2 regularization coefficient. Penalizes large weight magnitudes.</div>
    </div>
  </div>

  <!-- ── Parameter Interaction Warnings ── -->
  <div class="indicators">
    <div class="ind-row">
      <span class="ind-label">VRAM EST</span>
      <span class="ind-value">{vramTotal} MB</span>
      <span class="ind-detail">LoRA: {vramLoRA} MB + Batch act: {vramBatch} MB</span>
    </div>
    <div class="ind-row">
      <span class="ind-label">OVERFIT</span>
      <span class="ind-value risk-{overfitRisk}">{overfitRisk}</span>
      <span class="ind-detail">{config.iterations} epochs</span>
    </div>
    <div class="ind-row">
      <span class="ind-label">EFF LR/STEP</span>
      <span class="ind-value">{effectiveLR}</span>
      <span class="ind-detail">lr * (alpha/rank)</span>
    </div>
  </div>

  <!-- ── Zone Scaling ── -->
  <div class="zone-section">
    <label class="zone-toggle">
      <input type="checkbox" bind:checked={config.use_zone_scaling} />
      <span class="zone-toggle-label">ZONE-WEIGHTED TRAINING</span>
    </label>
    {#if config.use_zone_scaling}
      <div class="zone-grid" transition:slide|local={{ duration: 150 }}>
        {#each ZONES as z}
          <div class="zone-row">
            <span class="zone-dot" style="background:{z.color}"></span>
            <span class="zone-name" style="color:{z.color}">{z.label}</span>
            <input type="range" min="0" max="3" step="0.1"
              bind:value={config.zone_scales[z.key]}
              style="accent-color:{z.color}" />
            <input type="number" class="zone-num" min="0" max="3" step="0.1"
              bind:value={config.zone_scales[z.key]} />
            <span class="zone-x">x</span>
          </div>
          <div class="zone-desc">{z.desc}</div>
        {/each}
      </div>
    {/if}
  </div>

  <!-- ── Adapter Chaining ── -->
  <div class="chain-section">
    <div class="reg-label">ADAPTER CHAIN</div>
    <input type="text" class="chain-input" bind:value={config.base_adapter}
      placeholder="adapters/socratic_20260222_143000" spellcheck="false" />
    <div class="reg-desc">Base adapter path for incremental fine-tuning (adapter stacking).</div>
  </div>

  <!-- ── Save ── -->
  <div class="save-row">
    <button class="save-btn" class:saved on:click={saveConfig}>
      {saved ? 'SAVED' : 'COMMIT CONFIG'}
    </button>
    {#if saveError}
      <span class="save-error">{saveError}</span>
    {/if}
  </div>
</div>

<style>
  .tc {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
  }

  /* ── Register Table ── */
  .register-table {
    display: flex;
    flex-direction: column;
    gap: 0;
    border: 1px solid var(--border-secondary, #2a2a2e);
    border-radius: 3px;
    background: var(--bg-input, #0d0d0f);
  }

  .reg-row {
    display: grid;
    grid-template-columns: 90px 1fr;
    grid-template-rows: auto auto;
    align-items: center;
    padding: 2px 6px 0;
    border-bottom: 1px solid var(--border-secondary, #1a1a1e);
  }
  .reg-row:last-child { border-bottom: none; }

  .reg-label {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.6px;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    white-space: nowrap;
    user-select: none;
  }

  .reg-input-group {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .reg-value {
    width: 80px;
    padding: 2px 4px;
    border: 1px solid transparent;
    border-radius: 2px;
    background: transparent;
    color: var(--text-primary, #e0e0e0);
    font-family: inherit;
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    text-align: right;
    transition: border-color 0.12s;
    -moz-appearance: textfield;
    appearance: textfield;
  }
  .reg-value::-webkit-inner-spin-button,
  .reg-value::-webkit-outer-spin-button {
    -webkit-appearance: none;
    appearance: none;
    margin: 0;
  }
  .reg-value:hover {
    border-color: var(--border-secondary, #333);
  }
  .reg-value:focus {
    border-color: var(--accent-primary, #6366f1);
    outline: none;
    background: var(--bg-input, #111);
  }

  .lr-input {
    width: 90px;
    font-variant-numeric: tabular-nums;
  }

  .reg-unit {
    font-size: 8px;
    color: var(--text-disabled, #555);
    letter-spacing: 0.3px;
    min-width: 28px;
  }
  .reg-unit :global(sup) {
    font-size: 6px;
  }

  .reg-desc {
    grid-column: 1 / -1;
    font-size: 8px;
    color: var(--text-disabled, #555);
    line-height: 1.3;
    padding-bottom: 2px;
    letter-spacing: 0.1px;
  }

  .reg-separator {
    height: 1px;
    background: var(--accent-primary, #6366f1);
    opacity: 0.15;
    margin: 2px 6px;
  }

  /* ── Effective Scale Badge ── */
  .scale-indicator {
    background: rgba(255,255,255,0.015);
  }

  .scale-badge {
    display: inline-block;
    padding: 1px 8px;
    border-radius: 2px;
    font-size: 11px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: center;
    min-width: 48px;
  }
  .scale-badge.typical {
    background: rgba(74, 222, 128, 0.12);
    color: #4ade80;
    border: 1px solid rgba(74, 222, 128, 0.25);
  }
  .scale-badge.caution {
    background: rgba(250, 204, 21, 0.12);
    color: #facc15;
    border: 1px solid rgba(250, 204, 21, 0.25);
  }
  .scale-badge.extreme {
    background: rgba(248, 113, 113, 0.12);
    color: #f87171;
    border: 1px solid rgba(248, 113, 113, 0.25);
  }

  /* ── Indicators ── */
  .indicators {
    display: flex;
    gap: 2px;
    border: 1px solid var(--border-secondary, #2a2a2e);
    border-radius: 3px;
    background: var(--bg-input, #0d0d0f);
    padding: 3px 0;
  }

  .ind-row {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 2px 6px;
    border-right: 1px solid var(--border-secondary, #1a1a1e);
  }
  .ind-row:last-child { border-right: none; }

  .ind-label {
    font-size: 8px;
    font-weight: 700;
    letter-spacing: 0.5px;
    color: var(--text-disabled, #555);
    text-transform: uppercase;
  }

  .ind-value {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-primary, #e0e0e0);
    font-variant-numeric: tabular-nums;
  }

  .ind-detail {
    font-size: 7px;
    color: var(--text-disabled, #444);
    letter-spacing: 0.2px;
  }

  .risk-low { color: #4ade80; }
  .risk-moderate { color: #facc15; }
  .risk-high { color: #f87171; }

  /* ── Zone Scaling ── */
  .zone-section {
    margin-top: 2px;
  }

  .zone-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
  }
  .zone-toggle input {
    accent-color: #fbbf24;
    margin: 0;
  }
  .zone-toggle-label {
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.6px;
    color: var(--text-muted, #888);
  }

  .zone-grid {
    display: flex;
    flex-direction: column;
    gap: 0;
    margin-top: 4px;
    border: 1px solid var(--border-secondary, #2a2a2e);
    border-radius: 3px;
    background: var(--bg-input, #0d0d0f);
    padding: 4px 6px;
  }

  .zone-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 0;
  }

  .zone-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .zone-name {
    width: 32px;
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.4px;
  }

  .zone-row input[type="range"] {
    flex: 1;
    height: 10px;
  }

  .zone-num {
    width: 44px;
    padding: 1px 3px;
    border: 1px solid transparent;
    border-radius: 2px;
    background: transparent;
    color: var(--text-primary, #e0e0e0);
    font-family: inherit;
    font-size: 10px;
    text-align: right;
    -moz-appearance: textfield;
    appearance: textfield;
  }
  .zone-num::-webkit-inner-spin-button,
  .zone-num::-webkit-outer-spin-button {
    -webkit-appearance: none;
    appearance: none;
    margin: 0;
  }
  .zone-num:hover { border-color: var(--border-secondary, #333); }
  .zone-num:focus { border-color: var(--accent-primary, #6366f1); outline: none; }

  .zone-x {
    font-size: 9px;
    color: var(--text-disabled, #555);
  }

  .zone-desc {
    font-size: 7px;
    color: var(--text-disabled, #444);
    padding: 0 0 1px 14px;
    line-height: 1.3;
    border-bottom: 1px solid var(--border-secondary, #1a1a1e);
  }
  .zone-desc:last-child { border-bottom: none; }

  /* ── Adapter Chaining ── */
  .chain-section {
    margin-top: 2px;
  }

  .chain-input {
    width: 100%;
    padding: 3px 6px;
    border: 1px solid var(--border-secondary, #2a2a2e);
    border-radius: 2px;
    background: var(--bg-input, #0d0d0f);
    color: var(--text-primary, #e0e0e0);
    font-family: inherit;
    font-size: 10px;
    margin-top: 2px;
    box-sizing: border-box;
  }
  .chain-input:focus {
    border-color: var(--accent-primary, #6366f1);
    outline: none;
  }
  .chain-input::placeholder {
    color: var(--text-disabled, #444);
  }

  /* ── Save ── */
  .save-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 2px;
  }

  .save-btn {
    padding: 3px 14px;
    border: 1px solid #4ade80;
    border-radius: 2px;
    background: transparent;
    color: #4ade80;
    font-family: inherit;
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.6px;
    cursor: pointer;
    transition: all 0.12s;
  }
  .save-btn:hover {
    background: rgba(74, 222, 128, 0.08);
  }
  .save-btn.saved {
    border-color: var(--text-disabled, #555);
    color: var(--text-disabled, #555);
    cursor: default;
  }

  .save-error {
    font-size: 8px;
    color: #f87171;
  }
</style>
