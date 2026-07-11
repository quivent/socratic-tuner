<script>
  /**
   * SignalCascade.svelte — Visual documentation of the 28.6M → 1 signal cascade.
   *
   * Shows 20 thresholds of signal capture, each removing one component,
   * with information retention percentages, the two "cliffs", the
   * compression paradox, and "YOU ARE HERE" markers for current state.
   * Companion to docs/SIGNAL_CASCADE.md.
   */

  import { onMount } from 'svelte';
  import { currentView } from '../lib/stores.js';

  let mounted = false;
  onMount(() => { setTimeout(() => { mounted = true; }, 60); });

  // ── Cascade levels ─────────────────────────────────────────────────────
  // bytes: fp32 (4B) for GPU-read levels 1-13, f64 (8B) for stored levels 14-20
  // status: 'capture-default' = default runtime level, 'stored-current' = what we actually persist
  const CASCADE = [
    { n: 1,  label: 'Research: All 9 signals',   values: 28_636_160, bytes: 28_636_160 * 4, info: 100, time: '120-180s', color: '#f87171',
      status: null,
      captured: 'Every observable: KV, attention, residual, gate, norms, Q-K, logit lens, entropy lens, spectral FFT',
      lost: null,
      fields: ['layer_stats', 'attn_stats', 'residual_stats', 'gate_stats', 'rmsnorm_stats', 'q_proj_stats', 'logit_lens_stats', 'entropy_lens_stats', 'spectral_stats'],
      capabilities: [
        'Full per-head attention analysis — which tokens attend to which, per head',
        'True logit lens — what token each layer predicts as "next" (unembedding at every depth)',
        'Entropy lens — where in the 80-layer stack certainty crystallizes (commitment depth)',
        'Spectral FFT — frequency-domain fingerprint of residual stream oscillations',
        'Complete gate selectivity — which MLP dimensions the model activates and suppresses',
      ]},
    { n: 2,  label: 'Drop Logit Lens',            values: 17_720_320, bytes: 17_720_320 * 4, info: 95,  time: '90-120s',  color: '#fb923c',
      status: null,
      captured: '8 signals. Entropy lens still gives per-layer certainty distribution',
      lost: 'Per-layer token prediction — which token each layer thinks is next',
      fields: ['layer_stats', 'attn_stats', 'residual_stats', 'gate_stats', 'rmsnorm_stats', 'q_proj_stats', 'entropy_lens_stats', 'spectral_stats'],
      capabilities: [
        'Entropy commitment tracking — still know WHERE the model decides, just not WHAT it predicts per layer',
        'Full structural analysis — residual drift, gate selectivity, spectral fingerprints',
        'Q-K alignment — how well queries match keys across attention heads',
        '76% faster than Research (no 128K-dim unembedding multiplies for logit lens)',
      ]},
    { n: 3,  label: 'Drop Spectral',              values: 16_737_280, bytes: 16_737_280 * 4, info: 92,  time: '80-110s',  color: '#fbbf24',
      status: null,
      captured: '7 signals. Residual norm still captures activation magnitude',
      lost: 'Frequency-domain analysis — spectral centroid, bandwidth, rolloff',
      fields: ['layer_stats', 'attn_stats', 'residual_stats', 'gate_stats', 'rmsnorm_stats', 'q_proj_stats', 'entropy_lens_stats'],
      capabilities: [
        'Entropy depth profiling — commitment onset, slope, inflection points',
        'Q-K cosine similarity — direct query-key alignment measurement',
        'Gate sparsity — MLP routing selectivity per layer',
        'RMS norm gain — pre-attention and pre-FFN scaling factors',
      ]},
    { n: 4,  label: 'Drop Q-Projection',          values: 16_000_000, bytes: 16_000_000 * 4, info: 90,  time: '75-100s',  color: '#facc15',
      status: null,
      captured: '6 signals. Attention entropy partially captures Q-K alignment',
      lost: 'Query-key cosine similarity — direct Q-K alignment measurement',
      fields: ['layer_stats', 'attn_stats', 'residual_stats', 'gate_stats', 'rmsnorm_stats', 'entropy_lens_stats'],
      capabilities: [
        'Entropy depth profiling',
        'Gate sparsity analysis',
        'Residual drift — cosine similarity between adjacent layer representations',
        'RMS normalization gain tracking',
        'Attention entropy (but not direct Q-K alignment)',
      ]},
    { n: 5,  label: 'Drop RMS Norm',              values: 14_689_280, bytes: 14_689_280 * 4, info: 89,  time: '65-90s',   color: '#a3e635',
      status: null,
      captured: '5 signals. Residual norm captures related scale info',
      lost: 'Normalization gain control — pre-attention and pre-FFN scaling factors',
      fields: ['layer_stats', 'attn_stats', 'residual_stats', 'gate_stats', 'entropy_lens_stats'],
      capabilities: [
        'Entropy depth profiling — commitment onset detection',
        'Gate sparsity — MLP routing selectivity',
        'Residual stream drift — meaning transformation through depth',
        'Attention entropy — focus/diffusion per head',
      ]},
    { n: 6,  label: 'Drop Gate = Standard',        values: 12_395_520, bytes: 12_395_520 * 4, info: 85,  time: '45-75s',   color: '#4ade80',
      status: 'capture-default',
      captured: 'KV cache + Attention + Residual + Entropy Lens',
      lost: 'MLP routing selectivity — how much of 28,672-dim gate vector is active',
      fields: ['layer_stats', 'attn_stats', 'residual_stats', 'entropy_lens_stats'],
      capabilities: [
        'DA scoring — quality, novelty, coherence with zone aggregation',
        'Entropy commitment depth — where the model narrows to its answer',
        'Attention focus analysis — Shannon entropy of attention weights',
        'Residual drift — cosine similarity tracks meaning transformation',
        'Zone profiling — 5 neurotransmitter zones with 4 signal types each',
      ]},
    { n: 7,  label: 'Drop Entropy Lens',           values: 1_479_680,  bytes: 1_479_680 * 4,  info: 68,  time: '15-25s',   color: '#2dd4bf',
      status: null,
      captured: 'KV cache + Attention + Residual only',
      lost: 'Entropy profile slope — WHERE the model commits. Single most informative depth signal',
      cliff: true, cliffDelta: -17,
      fields: ['layer_stats', 'attn_stats', 'residual_stats'],
      capabilities: [
        'KV activity per zone — basic neurotransmitter zone profiling',
        'Attention entropy — focus vs diffusion per layer',
        'Residual drift — representation change through depth',
        'Cannot detect commitment depth — don\'t know WHERE the model decided',
      ]},
    { n: 8,  label: 'Drop Residual',               values: 168_960,    bytes: 168_960 * 4,    info: 57,  time: '12-18s',   color: '#22d3ee',
      status: null,
      captured: 'KV cache + Attention only',
      lost: 'Representation drift — cosine similarity between layers',
      fields: ['layer_stats', 'attn_stats'],
      capabilities: [
        'KV cache activity — mean absolute K/V values, sparsity, std dev',
        'Attention entropy — how focused or diffuse attention is',
        'Zone aggregation — 5-zone means from KV statistics',
        'Cannot track meaning drift — no cosine similarity between representations',
      ]},
    { n: 9,  label: 'Drop Attention = Light',       values: 163_840,    bytes: 163_840 * 4,    info: 45,  time: '10-15s',   color: '#60a5fa',
      status: null,
      captured: 'KV cache only, all 60 layers',
      lost: 'Attention entropy — how focused or diffuse attention is',
      cliff: true, cliffDelta: -12,
      fields: ['layer_stats'],
      capabilities: [
        'KV cache statistics — K/V norms, sparsity, standard deviation across all 60 layers',
        'Zone-level activity — 5-zone means from KV data',
        'Basic DA scoring — from KV activity alone',
        'No behavioral signals — only know what\'s stored, not how it\'s used',
      ]},
    { n: 10, label: 'KV cache, every 2nd layer',    values: 81_920,     bytes: 81_920 * 4,     info: 42,  time: '8-12s',    color: '#818cf8',
      status: null,
      captured: 'KV cache, 40 layers (step=2)',
      lost: 'Half the spatial resolution — fine layer transitions invisible',
      fields: ['layer_stats (40 layers)'],
      capabilities: [
        'Coarse zone profiling — zone boundaries still resolvable at step=2',
        'Even/odd layer comparison — some depth information retained',
        'Fine layer-to-layer transitions invisible',
      ]},
    { n: 11, label: 'KV cache, every 8th layer',    values: 20_480,     bytes: 20_480 * 4,     info: 37,  time: '6-10s',    color: '#a78bfa',
      status: null,
      captured: 'KV cache, 10 layers (step=8)',
      lost: '7 of every 8 layers — cross-zone gradients become blocky',
      fields: ['layer_stats (10 layers)'],
      capabilities: [
        'Rough zone activity — 1-2 samples per zone',
        'Early vs late comparison — gross depth trends',
        'Zone boundaries are approximate — can\'t identify exact transitions',
      ]},
    { n: 12, label: 'KV cache, 2 layers',           values: 4_096,      bytes: 4_096 * 4,      info: 28,  time: '5-8s',     color: '#c084fc',
      status: null,
      captured: 'One early, one late layer sample',
      lost: 'Almost all spatial structure — only early vs late distinction',
      fields: ['layer_stats (2 layers)'],
      capabilities: [
        'Binary depth comparison — is the model\'s early processing different from late?',
        'Gross KV activity detection — is the cache being used?',
        'Cannot distinguish individual zones or layer behavior',
      ]},
    { n: 13, label: 'KV cache, single layer',       values: 2_048,      bytes: 2_048 * 4,      info: 22,  time: '5-7s',     color: '#e879f9',
      status: null,
      captured: '1,024 K + 1,024 V from one layer',
      lost: 'All depth information — one snapshot of 60 layers',
      fields: ['layer_stats (1 layer)'],
      capabilities: [
        'Single-layer KV snapshot — raw K and V tensor statistics',
        'No depth information — can\'t compare layers or identify zones',
        'Useful only for confirming the KV cache is populated',
      ]},
    { n: 14, label: 'JSON: all scalars',             values: 1_920,      bytes: 1_920 * 8,      info: 35,  time: null,       color: '#f472b6',
      status: null,
      captured: '24 summary stats x 60 layers — the sufficient statistics',
      lost: 'Raw tensor values, but summary stats compress efficiently',
      paradox: true,
      fields: ['24 scalars/layer: mean_k, mean_v, std_k, std_v, sparsity_k, sparsity_v, mean_abs_k, mean_abs_v, attn_entropy, attn_recency, residual_norm, residual_cosine, gate_sparsity, gate_mean, rmsnorm_pre_attn, rmsnorm_pre_ffn, q_proj_norm, qk_cosine, logit_lens_top_prob, logit_lens_entropy, entropy_lens_entropy, spectral_centroid, spectral_bandwidth, spectral_rolloff'],
      capabilities: [
        'Complete per-layer profiling — 24 dimensions per layer, 60 layers',
        'Zone signal profiles — aggregate any signal type across the 5 zones',
        'Cross-layer gradient analysis — slopes, inflections, asymmetry',
        'Time series — track all 24 signals across turns',
        'DA scoring from any combination of summary statistics',
      ]},
    { n: 15, label: 'After Rust merge',              values: 1_600,      bytes: 1_600 * 8,      info: 33,  time: null,       color: '#fb7185',
      status: 'stored-current',
      captured: '20 fields x 60 layers — current stored representation',
      lost: '4 fields dropped per layer: max_entropy, recency_ratio, mean_activation, gate_entropy',
      fields: ['20 scalars/layer: mean_k, mean_v, std_k, std_v, sparsity_k, sparsity_v, mean_abs_k, mean_abs_v, attn_entropy, residual_norm, residual_cosine, gate_sparsity, gate_mean, rmsnorm_pre_attn, rmsnorm_pre_ffn, q_proj_norm, qk_cosine, entropy_lens_entropy, spectral_centroid, spectral_bandwidth'],
      capabilities: [
        'Zone DA scoring — current pipeline: 5 zone means → 3 DA sources → 1 DA',
        'Per-layer time series — 20 signals tracked across turns',
        'Layer heatmaps — 80-row x N-turn matrices for any stored signal',
        'Zone profiling — aggregate 20 signals across 5 neurotransmitter zones',
        'Training candidate detection — DA threshold triggers LoRA data collection',
      ]},
    { n: 16, label: 'Zone signal profiles',          values: 180,        bytes: 180 * 8,        info: 25,  time: null,       color: '#f87171',
      status: null,
      captured: '18 signals x 5 zones x (mean, std)',
      lost: 'Individual layer identity — only zone-level character remains',
      fields: ['180 zone aggregates: 18 signal types x 5 zones x (mean, std_dev)'],
      capabilities: [
        'Zone fingerprinting — what does each neurotransmitter zone look like?',
        'Cross-zone comparison — is DA zone activity different from GLU zone?',
        'Signal-zone interaction — which signals vary most across zones?',
        'Cannot distinguish individual layers within a zone',
      ]},
    { n: 17, label: 'Per-turn aggregates',           values: 19,         bytes: 19 * 8,         info: 15,  time: null,       color: '#ef4444',
      status: null,
      captured: '7 fwd-pass + 5 zone means + 5 core + 2 DA',
      lost: 'All spatial structure — one number per signal for 60 layers',
      fields: ['attn_entropy, attn_recency, residual_drift, gate_sparsity, decision_depth, entropy_slope, spectral_complexity, zone_glu, zone_gaba, zone_ach, zone_ne, zone_da, quality, novelty, coherence, coherence_raw, da_threshold, da_raw, da_z'],
      capabilities: [
        'Session-level trends — 19 scalars per turn, trackable over time',
        'DA threshold monitoring — is learning occurring?',
        'Zone activity comparison — relative zone activation levels',
        'Cannot see layer-level or within-zone variation',
      ]},
    { n: 18, label: 'DA sources',                    values: 9,          bytes: 9 * 8,          info: 10,  time: null,       color: '#dc2626',
      status: null,
      captured: '9 composites: kv_activity, novelty, coherence, focus, drift, gate, depth, slope, spectral',
      lost: 'Individual signal identity — only composites remain',
      fields: ['kv_activity, novelty, coherence, attention_focus, structural_drift, gate_selectivity, decision_depth, entropy_slope, spectral_complexity'],
      capabilities: [
        '9-dimensional learning characterization — WHAT kind of learning occurred',
        'Source attribution — was this high-DA because of novelty? coherence? depth?',
        'Radar chart / spider plot visualization of learning quality',
        'Cannot trace back to individual signals or layers',
      ]},
    { n: 19, label: 'Current DA formula',            values: 3,          bytes: 3 * 8,          info: 5,   time: null,       color: '#b91c1c',
      status: null,
      captured: 'quality, novelty, coherence',
      lost: '6 sources dropped: focus, drift, selectivity, depth, slope, complexity',
      fields: ['quality (sigmoid of zone mean), novelty (CV of entropy), coherence (sigmoid of cosine)'],
      capabilities: [
        'DA scoring — 0.5*f(Q) + 0.25*N + 0.25*f(C)',
        'Threshold comparison — is DA above 0.10?',
        'Binary learning detection — did learning happen?',
        'Cannot characterize HOW or WHERE learning occurred',
      ]},
    { n: 20, label: 'DA score',                      values: 1,          bytes: 1 * 8,          info: 2,   time: null,       color: '#991b1b',
      status: null,
      captured: 'A single scalar: did learning happen?',
      lost: 'All dimensionality — can\'t distinguish how or where',
      fields: ['da_score: f64'],
      capabilities: [
        'Training trigger — above threshold = collect this turn for LoRA fine-tuning',
        'Binary: learning detected (yes/no)',
        'Cannot distinguish quality, novelty, coherence, or any other aspect',
      ]},
  ];

  // ── Current state markers ──────────────────────────────────────────────
  const CURRENT_CAPTURE = CASCADE.find(l => l.status === 'capture-default');  // Level 6
  const CURRENT_STORED  = CASCADE.find(l => l.status === 'stored-current');   // Level 15

  const MAX_VAL = CASCADE[0].values;
  const LOG_MAX = Math.log10(MAX_VAL);

  function logPct(v) { return v > 0 ? (Math.log10(v) / LOG_MAX) * 100 : 0; }
  function fmt(n) {
    if (n >= 1_000_000) return (n / 1_000_000).toFixed(1) + 'M';
    if (n >= 1_000) return (n / 1_000).toFixed(1) + 'K';
    return n.toLocaleString();
  }
  function fmtFull(n) { return n.toLocaleString(); }

  function fmtBytes(b) {
    if (b >= 1_073_741_824) return (b / 1_073_741_824).toFixed(1) + ' GB';
    if (b >= 1_048_576) return (b / 1_048_576).toFixed(1) + ' MB';
    if (b >= 1_024) return (b / 1_024).toFixed(1) + ' KB';
    return b + ' B';
  }

  function fmtBytesShort(b) {
    if (b >= 1_073_741_824) return (b / 1_073_741_824).toFixed(0) + 'G';
    if (b >= 1_048_576) return (b / 1_048_576).toFixed(1) + 'M';
    if (b >= 1_024) return (b / 1_024).toFixed(0) + 'K';
    return b + 'B';
  }

  // Info retention color
  function infoColor(pct) {
    if (pct >= 80) return '#4ade80';
    if (pct >= 60) return '#facc15';
    if (pct >= 40) return '#fb923c';
    if (pct >= 20) return '#f87171';
    return '#ef4444';
  }

  // Compression pipeline
  const PIPELINE = [
    { value: '141B',        label: 'FLOPs per token',              magnitude: 141_000_000_000 },
    { value: '14.7M',       label: 'Observable activations',       magnitude: 14_728_448 },
    { value: '28.6M',       label: 'Values read (extraction)',     magnitude: 28_636_160 },
    { value: '1,920',       label: 'JSON scalars',                 magnitude: 1_920 },
    { value: '1,600',       label: 'Stored after merge',           magnitude: 1_600, current: true },
    { value: '180',         label: 'Zone profiles (planned)',      magnitude: 180 },
    { value: '19',          label: 'Per-turn aggregates',          magnitude: 19 },
    { value: '9',           label: 'DA sources (expanded)',        magnitude: 9 },
    { value: '3',           label: 'Current DA inputs',            magnitude: 3 },
    { value: '1',           label: 'DA score',                     magnitude: 1 },
  ];

  let selectedLevel = null;

  function selectLevel(n) {
    selectedLevel = selectedLevel === n ? null : n;
  }

  // Overview→detail linking: hero stats / current-state cards call this to open
  // and smooth-scroll the matching cascade row into view (Cockburn et al. 2008).
  let rowEls = {};
  function focusLevel(n) {
    selectedLevel = n;
    requestAnimationFrame(() => {
      const el = rowEls[n];
      if (el && el.scrollIntoView) {
        el.scrollIntoView({ behavior: 'smooth', block: 'center' });
      }
    });
  }
</script>

<div class="cascade-page" class:mounted>
  <!-- ═══════════════ HERO ═══════════════ -->
  <header class="hero">
    <div class="hero-glow"></div>
    <div class="hero-content">
      <h1 class="hero-title">Signal Cascade</h1>
      <p class="hero-sub">
        A Gemma 4 31B forward pass produces <span class="mono-bright">28,636,160</span> capturable values.
        Through 20 compression thresholds, this reduces to <span class="mono-bright">1</span> DA score &mdash;
        a compression ratio of <span class="mono-bright">141 billion : 1</span> from FLOPs.
      </p>
      <div class="hero-stats">
        <div class="hero-stat">
          <span class="hs-value">28.6M</span>
          <span class="hs-label">Max capture</span>
        </div>
        <div class="hero-divider"></div>
        <div class="hero-stat">
          <span class="hs-value">20</span>
          <span class="hs-label">Thresholds</span>
        </div>
        <div class="hero-divider"></div>
        <button class="hero-stat hero-stat-jump" on:click={() => focusLevel(CURRENT_CAPTURE.n)} title="Jump to the capture-default level">
          <span class="hs-value" style="color: #4ade80">L6</span>
          <span class="hs-label">Capture default</span>
        </button>
        <div class="hero-divider"></div>
        <button class="hero-stat hero-stat-jump" on:click={() => focusLevel(CURRENT_STORED.n)} title="Jump to the currently-stored level">
          <span class="hs-value" style="color: #facc15">L15</span>
          <span class="hs-label">Currently stored</span>
        </button>
        <div class="hero-divider"></div>
        <div class="hero-stat">
          <span class="hs-value" style="color: #f87171">1</span>
          <span class="hs-label">DA score</span>
        </div>
      </div>
    </div>
  </header>

  <div class="body">
    <!-- ═══════════════ WHERE WE ARE ═══════════════ -->
    <section class="section">
      <h2 class="section-title">Where We Are Now</h2>
      <p class="section-desc">
        Two markers in the cascade show our current operating state.
        The gap between them is recoverable information we already extract but throw away.
      </p>
      <div class="current-state">
        <div class="cs-card cs-capture">
          <div class="cs-badge" style="background: rgba(74,222,128,0.15); color: #4ade80">CAPTURE</div>
          <div class="cs-level">Level 6 — Standard</div>
          <div class="cs-stats-row">
            <div class="cs-stat">
              <span class="cs-val" style="color: #4ade80">{fmt(CURRENT_CAPTURE.values)}</span>
              <span class="cs-unit">values read</span>
            </div>
            <div class="cs-stat">
              <span class="cs-val">{fmtBytes(CURRENT_CAPTURE.bytes)}</span>
              <span class="cs-unit">GPU data</span>
            </div>
            <div class="cs-stat">
              <span class="cs-val">{CURRENT_CAPTURE.info}%</span>
              <span class="cs-unit">info retained</span>
            </div>
            <div class="cs-stat">
              <span class="cs-val">{CURRENT_CAPTURE.time}</span>
              <span class="cs-unit">per turn</span>
            </div>
          </div>
          <div class="cs-desc">KV cache + Attention + Residual + Entropy Lens. Includes the entropy cliff signal. Default for Torch Tuner sessions.</div>
        </div>

        <div class="cs-arrow">
          <svg viewBox="0 0 40 24" class="cs-arrow-svg">
            <path d="M8 12 L32 12 M26 6 L32 12 L26 18" stroke="rgba(255,255,255,0.15)" stroke-width="2" fill="none" stroke-linecap="round"/>
          </svg>
          <span class="cs-arrow-label">{fmtFull(CURRENT_CAPTURE.values - CURRENT_STORED.values)} values compressed away</span>
        </div>

        <div class="cs-card cs-stored">
          <div class="cs-badge" style="background: rgba(250,204,21,0.15); color: #facc15">STORED</div>
          <div class="cs-level">Level 15 — After Rust Merge</div>
          <div class="cs-stats-row">
            <div class="cs-stat">
              <span class="cs-val" style="color: #facc15">{fmtFull(CURRENT_STORED.values)}</span>
              <span class="cs-unit">scalars stored</span>
            </div>
            <div class="cs-stat">
              <span class="cs-val">{fmtBytes(CURRENT_STORED.bytes)}</span>
              <span class="cs-unit">per turn</span>
            </div>
            <div class="cs-stat">
              <span class="cs-val">{fmtBytes(CURRENT_STORED.bytes * 20)}</span>
              <span class="cs-unit">20-turn session</span>
            </div>
            <div class="cs-stat">
              <span class="cs-val">{CURRENT_STORED.info}%</span>
              <span class="cs-unit">info retained</span>
            </div>
          </div>
          <div class="cs-desc">20 fields x 60 layers. 4 fields dropped at merge (max_entropy, recency_ratio, mean_activation, gate_entropy). This is what persists to SQLite.</div>
        </div>
      </div>
    </section>

    <!-- ═══════════════ CASCADE WATERFALL ═══════════════ -->
    <section class="section">
      <h2 class="section-title">The Cascade</h2>
      <p class="section-desc">
        Each level removes one signal type or reduces spatial resolution. Click any row for details on the data available
        and what analyses become possible. Bar width is <strong>log-scale</strong>. The
        <span style="color: #4ade80">green</span> and <span style="color: #facc15">yellow</span> markers show where we are now.
      </p>

      <!-- Column headers -->
      <div class="col-headers">
        <div class="ch-num">#</div>
        <div class="ch-label">Level</div>
        <div class="ch-bar">Values (log scale)</div>
        <div class="ch-bytes">Data Size</div>
        <div class="ch-info">Info Retained</div>
        <div class="ch-time">Time</div>
      </div>

      <div class="cascade-rows">
        {#each CASCADE as level, i}
          {@const barW = logPct(level.values)}
          {@const delta = i > 0 ? level.values - CASCADE[i-1].values : 0}
          {@const infoDelta = i > 0 ? level.info - CASCADE[i-1].info : 0}
          {@const isSelected = selectedLevel === level.n}
          {@const isCaptureHere = level.status === 'capture-default'}
          {@const isStoredHere = level.status === 'stored-current'}
          <button
            class="cascade-row"
            bind:this={rowEls[level.n]}
            class:cliff={level.cliff}
            class:paradox={level.paradox}
            class:selected={isSelected}
            class:here-capture={isCaptureHere}
            class:here-stored={isStoredHere}
            on:click={() => selectLevel(level.n)}
            style="--delay: {i * 40}ms; --row-color: {level.color}"
          >
            <!-- Level number -->
            <div class="cr-num" style="color: {level.color}">{level.n}</div>

            <!-- Label + badges -->
            <div class="cr-label-col">
              <span class="cr-name">{level.label}</span>
              {#if isCaptureHere}
                <span class="cr-here-badge cr-here-capture">CAPTURE DEFAULT</span>
              {/if}
              {#if isStoredHere}
                <span class="cr-here-badge cr-here-stored">YOU ARE HERE</span>
              {/if}
              {#if level.cliff}
                <span class="cr-cliff-badge">CLIFF {level.cliffDelta}pp</span>
              {/if}
              {#if level.paradox}
                <span class="cr-paradox-badge">PARADOX</span>
              {/if}
            </div>

            <!-- Bar (log scale) -->
            <div class="cr-bar-area">
              <div class="cr-gridlines">
                {#each [1,2,3,4,5,6,7] as exp}
                  <div class="cr-gridline" style="left: {(exp/LOG_MAX)*100}%"></div>
                {/each}
              </div>
              <div
                class="cr-bar"
                style="width: {mounted ? barW : 0}%; background: linear-gradient(90deg, {level.color}88, {level.color}44)"
              >
                <span class="cr-bar-val">{fmt(level.values)}</span>
              </div>
              {#if level.cliff}
                <div class="cr-cliff-marker"></div>
              {/if}
            </div>

            <!-- Data size -->
            <div class="cr-bytes">
              <span class="cr-bytes-val">{fmtBytesShort(level.bytes)}</span>
              <span class="cr-bytes-full" title="{fmtFull(level.bytes)} bytes">{fmtBytes(level.bytes)}</span>
            </div>

            <!-- Info retention -->
            <div class="cr-info">
              <div class="cr-info-bar-track">
                <div
                  class="cr-info-bar"
                  style="width: {mounted ? level.info : 0}%; background: {infoColor(level.info)}"
                ></div>
              </div>
              <span class="cr-info-pct" style="color: {infoColor(level.info)}">{level.info}%</span>
            </div>

            <!-- Time -->
            <div class="cr-time">{level.time || '—'}</div>

            <!-- ═══ EXPANDED DETAIL PANEL ═══ -->
            {#if isSelected}
              <!-- svelte-ignore a11y-click-events-have-key-events a11y-no-static-element-interactions -->
              <div class="cr-detail" on:click|stopPropagation>
                <!-- Summary row -->
                <div class="detail-header">
                  <h4 class="detail-title" style="color: {level.color}">Level {level.n}: {level.label}</h4>
                  <div class="detail-stats">
                    <span class="ds">{fmtFull(level.values)} values</span>
                    <span class="ds-sep">&middot;</span>
                    <span class="ds">{fmtBytes(level.bytes)}</span>
                    <span class="ds-sep">&middot;</span>
                    <span class="ds">{level.info}% info</span>
                    {#if level.time}
                      <span class="ds-sep">&middot;</span>
                      <span class="ds">{level.time}/turn</span>
                    {/if}
                  </div>
                </div>

                <!-- Session data volumes -->
                <div class="detail-data-volumes">
                  <div class="dv-item">
                    <span class="dv-label">Per turn</span>
                    <span class="dv-val">{fmtBytes(level.bytes)}</span>
                  </div>
                  <div class="dv-arrow">&rarr;</div>
                  <div class="dv-item">
                    <span class="dv-label">20-turn session</span>
                    <span class="dv-val">{fmtBytes(level.bytes * 20)}</span>
                  </div>
                  <div class="dv-arrow">&rarr;</div>
                  <div class="dv-item">
                    <span class="dv-label">100-turn session</span>
                    <span class="dv-val">{fmtBytes(level.bytes * 100)}</span>
                  </div>
                  <div class="dv-arrow">&rarr;</div>
                  <div class="dv-item">
                    <span class="dv-label">1,000 turns</span>
                    <span class="dv-val">{fmtBytes(level.bytes * 1000)}</span>
                  </div>
                </div>

                <!-- Captured / Lost -->
                <div class="detail-section">
                  <div class="detail-row">
                    <span class="detail-label">Captured</span>
                    <span class="detail-text">{level.captured}</span>
                  </div>
                  {#if level.lost}
                    <div class="detail-row detail-row-lost">
                      <span class="detail-label">Lost</span>
                      <span class="detail-text">{level.lost}</span>
                    </div>
                  {/if}
                </div>

                <!-- Data fields -->
                <div class="detail-section">
                  <span class="detail-section-title">Data Fields</span>
                  <div class="detail-fields">
                    {#each level.fields as field}
                      <span class="detail-field">{field}</span>
                    {/each}
                  </div>
                </div>

                <!-- Capabilities -->
                <div class="detail-section">
                  <span class="detail-section-title">What You Can Do</span>
                  <ul class="detail-caps">
                    {#each level.capabilities as cap}
                      <li class="detail-cap">{cap}</li>
                    {/each}
                  </ul>
                </div>

                <!-- Delta from previous -->
                {#if delta !== 0}
                  <div class="detail-delta-strip">
                    <span class="dds-label">Delta from Level {level.n - 1}:</span>
                    <span class="dds-val" class:dds-positive={delta > 0}>{delta > 0 ? '+' : ''}{fmtFull(delta)} values</span>
                    <span class="dds-bytes">({delta > 0 ? '+' : ''}{fmtBytes(Math.abs(delta) * (level.n <= 13 ? 4 : 8))})</span>
                    <span class="dds-info" style="color: {infoDelta > 0 ? '#4ade80' : '#f87171'}">{infoDelta > 0 ? '+' : ''}{infoDelta}pp info</span>
                  </div>
                {/if}
              </div>
            {/if}
          </button>
        {/each}
      </div>
    </section>

    <!-- ═══════════════ CLIFFS ═══════════════ -->
    <section class="section">
      <h2 class="section-title">The Two Cliffs</h2>
      <p class="section-desc">
        Most signals degrade gracefully when removed. Two do not.
      </p>
      <p class="cliff-theory">
        These are not arbitrary drops. In rate–distortion terms, an optimal compressed representation
        undergoes <strong>topological phase transitions at critical rates</strong> — below a threshold,
        an entire mode of information becomes unrecoverable. The Information Bottleneck principle
        (Tishby &amp; Zaslavsky, 2015) predicts exactly these bifurcations; the two cliffs are where
        the cascade crosses one.
      </p>

      <div class="cliffs-grid">
        <div class="cliff-card cliff-entropy">
          <div class="cliff-header">
            <span class="cliff-level">Level 7</span>
            <span class="cliff-drop">-17pp</span>
          </div>
          <h3 class="cliff-title">Dropping Entropy Lens</h3>
          <div class="cliff-viz">
            <div class="cliff-before">
              <span class="cliff-pct" style="color: #4ade80">85%</span>
              <div class="cliff-bar-track">
                <div class="cliff-bar" style="width: {mounted ? 85 : 0}%; background: #4ade80"></div>
              </div>
            </div>
            <div class="cliff-arrow-wrap">
              <svg class="cliff-arrow-svg" viewBox="0 0 24 24"><path d="M12 4 L12 20 M6 14 L12 20 L18 14" stroke="#f87171" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </div>
            <div class="cliff-after">
              <span class="cliff-pct" style="color: #facc15">68%</span>
              <div class="cliff-bar-track">
                <div class="cliff-bar" style="width: {mounted ? 68 : 0}%; background: #facc15"></div>
              </div>
            </div>
          </div>
          <p class="cliff-desc">
            The entropy profile tells you <strong>where</strong> in the 80-layer stack the model narrows from uncertainty to commitment.
            No other signal captures this. Losing it is like removing the depth gauge from a submarine.
          </p>
          <div class="cliff-data">
            <span>Data cost: <strong>{fmtBytes(10_915_840 * 4)}</strong> GPU read</span>
            <span>Stored as: <strong>80 scalars</strong> (entropy per layer)</span>
          </div>
        </div>

        <div class="cliff-card cliff-attention">
          <div class="cliff-header">
            <span class="cliff-level">Level 9</span>
            <span class="cliff-drop">-12pp</span>
          </div>
          <h3 class="cliff-title">Dropping Attention</h3>
          <div class="cliff-viz">
            <div class="cliff-before">
              <span class="cliff-pct" style="color: #facc15">57%</span>
              <div class="cliff-bar-track">
                <div class="cliff-bar" style="width: {mounted ? 57 : 0}%; background: #facc15"></div>
              </div>
            </div>
            <div class="cliff-arrow-wrap">
              <svg class="cliff-arrow-svg" viewBox="0 0 24 24"><path d="M12 4 L12 20 M6 14 L12 20 L18 14" stroke="#f87171" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </div>
            <div class="cliff-after">
              <span class="cliff-pct" style="color: #fb923c">45%</span>
              <div class="cliff-bar-track">
                <div class="cliff-bar" style="width: {mounted ? 45 : 0}%; background: #fb923c"></div>
              </div>
            </div>
          </div>
          <p class="cliff-desc">
            Without attention entropy, you only know activation magnitudes &mdash; not how they're being used.
            The difference between knowing a muscle is flexing and knowing what it's reaching for.
          </p>
          <div class="cliff-data">
            <span>Data cost: <strong>{fmtBytes(5_120 * 4)}</strong> GPU read</span>
            <span>Stored as: <strong>80 scalars</strong> (entropy per layer)</span>
          </div>
        </div>
      </div>
    </section>

    <!-- ═══════════════ COMPRESSION PARADOX ═══════════════ -->
    <section class="section">
      <h2 class="section-title">The Compression Paradox</h2>
      <p class="section-desc">
        Level 14 retains <strong>more information</strong> than Level 13, despite having fewer values.
        Summary statistics of diverse signals beat raw values of a narrow slice.
      </p>

      <div class="paradox-card">
        <div class="paradox-compare">
          <div class="paradox-side paradox-less">
            <span class="paradox-label">Level 13 — Single layer raw</span>
            <span class="paradox-values">2,048 values</span>
            <span class="paradox-bytes">{fmtBytes(2_048 * 4)}</span>
            <div class="paradox-bar-track">
              <div class="paradox-bar" style="width: {mounted ? 22 : 0}%; background: #e879f9"></div>
            </div>
            <span class="paradox-pct" style="color: #e879f9">22% info</span>
            <span class="paradox-what">1,024 K + 1,024 V from one layer of one signal</span>
          </div>

          <div class="paradox-vs">
            <svg viewBox="0 0 24 24" class="paradox-vs-icon"><path d="M8 4 L16 12 L8 20" stroke="rgba(255,255,255,0.2)" stroke-width="2" fill="none"/></svg>
          </div>

          <div class="paradox-side paradox-more">
            <span class="paradox-label">Level 14 — All summary stats</span>
            <span class="paradox-values">1,920 values</span>
            <span class="paradox-bytes">{fmtBytes(1_920 * 8)}</span>
            <div class="paradox-bar-track">
              <div class="paradox-bar" style="width: {mounted ? 35 : 0}%; background: #f472b6"></div>
            </div>
            <span class="paradox-pct" style="color: #f472b6">35% info</span>
            <span class="paradox-what">24 summary statistics x 60 layers across all 9 signal types</span>
          </div>
        </div>

        <div class="paradox-insight">
          <span class="paradox-ratio">14,915 : 1</span> compression ratio, but only
          <span class="paradox-ratio">2.9 : 1</span> information loss.
          This is the power of choosing the right sufficient statistics.
        </div>
      </div>
    </section>

    <!-- ═══════════════ FULL PIPELINE ═══════════════ -->
    <section class="section">
      <h2 class="section-title">The Full Compression Pipeline</h2>
      <p class="section-desc">
        From compute to conclusion. Each line compresses the one above.
        Total pipeline: <strong>141 billion : 1</strong>.
      </p>

      <div class="pipeline">
        {#each PIPELINE as stage, i}
          {@const logW = Math.log10(stage.magnitude + 1) / Math.log10(141_000_000_000) * 100}
          <div class="pipe-row" class:pipe-current={stage.current} style="--delay: {i * 60}ms">
            <div class="pipe-label">
              {stage.label}
              {#if stage.current}
                <span class="pipe-here-dot"></span>
              {/if}
            </div>
            <div class="pipe-bar-area">
              <div
                class="pipe-bar"
                style="width: {mounted ? Math.max(logW, 3) : 0}%; background: linear-gradient(90deg, rgba(248,113,113,{0.6 - i*0.05}), rgba(248,113,113,{0.2 - i*0.01}))"
              ></div>
            </div>
            <div class="pipe-value">{stage.value}</div>
          </div>
          {#if i < PIPELINE.length - 1}
            <div class="pipe-connector">
              <svg viewBox="0 0 12 8" class="pipe-arrow-svg"><path d="M6 8 L0 0 L12 0 Z" fill="rgba(255,255,255,0.03)"/></svg>
            </div>
          {/if}
        {/each}
      </div>
    </section>

    <!-- ═══════════════ OPTIMAL OPERATING POINT ═══════════════ -->
    <section class="section">
      <h2 class="section-title">The Optimal Operating Point</h2>
      <p class="section-desc">
        If entropy lens is essential (Level 7 is a cliff) but logit lens is expendable (Level 2 loses only 5%),
        then <strong>Standard</strong> (Level 6) is the optimal operating point for most sessions.
      </p>

      <div class="optimal-card">
        <div class="opt-row">
          <span class="opt-level" style="color: #f87171">Research</span>
          <span class="opt-time">~6 min</span>
          <span class="opt-data">28.6M values</span>
          <span class="opt-bytes">{fmtBytes(28_636_160 * 4)}</span>
          <span class="opt-info">100%</span>
          <span class="opt-note">76% of time is unembedding multiplies</span>
        </div>
        <div class="opt-row opt-sweet">
          <span class="opt-level" style="color: #4ade80">Standard</span>
          <span class="opt-time">~60s</span>
          <span class="opt-data">12.4M values</span>
          <span class="opt-bytes">{fmtBytes(12_395_520 * 4)}</span>
          <span class="opt-info">85%</span>
          <span class="opt-note">Default — includes entropy lens</span>
        </div>
        <div class="opt-row">
          <span class="opt-level" style="color: #60a5fa">Light</span>
          <span class="opt-time">~12s</span>
          <span class="opt-data">164K values</span>
          <span class="opt-bytes">{fmtBytes(163_840 * 4)}</span>
          <span class="opt-info">45%</span>
          <span class="opt-note">KV cache only — below both cliffs</span>
        </div>
        <div class="opt-verdict">
          6x faster than Research, 85% of the information. The 15% lost is logit lens (expendable) and structural signals (nice-to-have).
        </div>
      </div>
    </section>

    <!-- Footer -->
    <footer class="dash-footer">
      <button class="footer-link" on:click={() => currentView.set('signal-levels')}>Signal Levels &rarr;</button>
      <button class="footer-link" on:click={() => currentView.set('signal-atlas')}>Signal Atlas &rarr;</button>
      <button class="footer-link" on:click={() => currentView.set('torch-tuner')}>Torch Tuner &rarr;</button>
      <span class="footer-note">Gemma 4 31B &mdash; 60 layers &mdash; GH200 480GB &mdash; --flash-attn off</span>
    </footer>
  </div>
</div>

<style>
  /* ═══════════════════════════════════════════════════════════════════════
     ROOT
     ═══════════════════════════════════════════════════════════════════════ */
  .cascade-page {
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.08) transparent;
  }
  .cascade-page::-webkit-scrollbar { width: 6px; }
  .cascade-page::-webkit-scrollbar-thumb { background: rgba(255,255,255,0.08); border-radius: 3px; }

  .mono-bright {
    color: #fff;
    font-weight: 700;
    font-family: 'SF Mono', 'Fira Code', monospace;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     HERO
     ═══════════════════════════════════════════════════════════════════════ */
  .hero {
    position: relative;
    padding: 48px 48px 40px;
    overflow: hidden;
    border-bottom: 1px solid rgba(255,255,255,0.04);
  }
  .hero-glow {
    position: absolute;
    top: -60px; left: 50%; transform: translateX(-50%);
    width: 700px; height: 300px;
    background: radial-gradient(ellipse, rgba(248,113,113,0.06) 0%, rgba(250,204,21,0.03) 40%, transparent 70%);
    pointer-events: none;
  }
  .hero-content { position: relative; max-width: 840px; margin: 0 auto; text-align: center; }
  .hero-title {
    margin: 0 0 14px; font-size: 32px; font-weight: 800; letter-spacing: -0.5px;
    background: linear-gradient(135deg, #fff 0%, #f87171 60%, #991b1b 100%);
    -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text;
  }
  .hero-sub {
    margin: 0 0 28px; font-size: 15px; line-height: 1.65; color: var(--text-muted, #888);
    max-width: 640px; margin-left: auto; margin-right: auto;
  }
  .hero-stats { display: flex; align-items: center; justify-content: center; }
  .hero-stat { display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 0 24px; }
  .hero-stat-jump {
    background: none;
    border: none;
    cursor: pointer;
    border-radius: 8px;
    transition: background 0.15s, transform 0.15s;
    font: inherit;
  }
  .hero-stat-jump:hover {
    background: rgba(255,255,255,0.06);
    transform: translateY(-2px);
  }
  .hs-value { font-size: 24px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; color: #fff; }
  .hs-label { font-size: 10px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.5px; }
  .hero-divider { width: 1px; height: 36px; background: rgba(255,255,255,0.08); }
  .cliff-theory {
    max-width: 780px;
    margin: -4px 0 20px;
    font-size: 13px;
    line-height: 1.6;
    color: #9aa;
    border-left: 2px solid rgba(248,113,113,0.5);
    padding-left: 14px;
  }
  .cliff-theory strong { color: #f0a8a8; }

  /* ═══════════════════════════════════════════════════════════════════════
     SECTIONS
     ═══════════════════════════════════════════════════════════════════════ */
  .body { max-width: 1180px; margin: 0 auto; padding: 0 48px 80px; }
  .section { margin-top: 64px; }
  .section-title { margin: 0 0 10px; font-size: 22px; font-weight: 700; color: #fff; letter-spacing: -0.3px; }
  .section-desc { margin: 0 0 28px; font-size: 14px; line-height: 1.7; color: var(--text-muted, #888); max-width: 780px; }
  .section-desc strong { color: #fff; font-weight: 600; }


  /* ═══════════════════════════════════════════════════════════════════════
     WHERE WE ARE NOW
     ═══════════════════════════════════════════════════════════════════════ */
  .current-state { display: flex; align-items: center; gap: 16px; }

  .cs-card {
    flex: 1;
    padding: 24px;
    border-radius: 12px;
    border: 1px solid rgba(255,255,255,0.06);
    background: var(--bg-secondary, #0d0d12);
  }
  .cs-capture { border-top: 3px solid #4ade80; }
  .cs-stored { border-top: 3px solid #facc15; }

  .cs-badge {
    display: inline-block;
    font-size: 9px; font-weight: 800; text-transform: uppercase; letter-spacing: 1px;
    padding: 3px 10px; border-radius: 4px;
    margin-bottom: 8px;
  }
  .cs-level { font-size: 16px; font-weight: 700; color: #fff; margin-bottom: 14px; }

  .cs-stats-row { display: flex; gap: 20px; margin-bottom: 12px; }
  .cs-stat { display: flex; flex-direction: column; gap: 2px; }
  .cs-val { font-size: 16px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; color: #fff; }
  .cs-unit { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; }

  .cs-desc { font-size: 12px; color: var(--text-muted, #888); line-height: 1.5; }

  .cs-arrow {
    flex-shrink: 0;
    display: flex; flex-direction: column; align-items: center; gap: 4px;
  }
  .cs-arrow-svg { width: 40px; height: 24px; }
  .cs-arrow-label { font-size: 9px; color: var(--text-disabled, #555); text-align: center; max-width: 80px; line-height: 1.3; }

  /* ═══════════════════════════════════════════════════════════════════════
     COLUMN HEADERS
     ═══════════════════════════════════════════════════════════════════════ */
  .col-headers {
    display: grid;
    grid-template-columns: 28px 180px 1fr 80px 160px 56px;
    gap: 0 8px;
    padding: 0 16px 8px;
    border-bottom: 1px solid rgba(255,255,255,0.06);
    margin-bottom: 6px;
  }
  .col-headers > div {
    font-size: 9px; font-weight: 700; text-transform: uppercase;
    letter-spacing: 0.8px; color: var(--text-disabled, #555);
  }
  .ch-bytes { text-align: right; }
  .ch-time { text-align: right; }

  /* ═══════════════════════════════════════════════════════════════════════
     CASCADE ROWS
     ═══════════════════════════════════════════════════════════════════════ */
  .cascade-rows { display: flex; flex-direction: column; gap: 3px; }

  .cascade-row {
    display: grid;
    grid-template-columns: 28px 180px 1fr 80px 160px 56px;
    align-items: center;
    gap: 0 8px;
    padding: 9px 16px;
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid rgba(255,255,255,0.03);
    border-left: 3px solid transparent;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.2s;
    text-align: left; color: inherit; font-family: inherit; width: 100%;
    opacity: 0; transform: translateY(4px);
    position: relative;
  }
  .mounted .cascade-row {
    opacity: 1; transform: translateY(0);
    transition: opacity 0.5s cubic-bezier(0.4,0,0.2,1), transform 0.5s cubic-bezier(0.4,0,0.2,1), border-color 0.2s, background 0.2s;
    transition-delay: var(--delay);
  }
  .cascade-row:hover { border-color: rgba(255,255,255,0.08); background: rgba(255,255,255,0.015); }
  .cascade-row.selected { border-left-color: var(--row-color); background: rgba(255,255,255,0.02); }
  .cascade-row.cliff { border-left-color: #facc15; }
  .cascade-row.paradox { border-left-color: #c084fc; }
  .cascade-row.here-capture {
    border-left-color: #4ade80;
    background: rgba(74,222,128,0.03);
    box-shadow: inset 0 0 0 1px rgba(74,222,128,0.08);
  }
  .cascade-row.here-stored {
    border-left-color: #facc15;
    background: rgba(250,204,21,0.03);
    box-shadow: inset 0 0 0 1px rgba(250,204,21,0.08);
  }

  .cr-num {
    font-size: 13px; font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
    text-align: center;
  }

  .cr-label-col { display: flex; align-items: center; gap: 5px; min-width: 0; flex-wrap: wrap; }
  .cr-name { font-size: 12px; font-weight: 600; color: var(--text-secondary, #ccc); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .cr-here-badge {
    font-size: 7px; font-weight: 800; text-transform: uppercase; letter-spacing: 0.5px;
    padding: 2px 5px; border-radius: 3px;
    white-space: nowrap;
    animation: pulse-badge 2s ease-in-out infinite;
  }
  .cr-here-capture { background: rgba(74,222,128,0.18); color: #4ade80; }
  .cr-here-stored { background: rgba(250,204,21,0.18); color: #facc15; }

  @keyframes pulse-badge {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.6; }
  }

  .cr-cliff-badge {
    font-size: 7px; font-weight: 800; text-transform: uppercase; letter-spacing: 0.5px;
    padding: 2px 5px; border-radius: 3px;
    background: rgba(250,204,21,0.12); color: #facc15;
    white-space: nowrap;
  }
  .cr-paradox-badge {
    font-size: 7px; font-weight: 800; text-transform: uppercase; letter-spacing: 0.5px;
    padding: 2px 5px; border-radius: 3px;
    background: rgba(192,132,252,0.12); color: #c084fc;
    white-space: nowrap;
  }

  /* Bar area */
  .cr-bar-area {
    position: relative;
    height: 20px;
    border-radius: 4px;
    overflow: hidden;
  }
  .cr-gridlines {
    position: absolute; inset: 0;
    pointer-events: none;
  }
  .cr-gridline {
    position: absolute; top: 0; bottom: 0; width: 1px;
    background: rgba(255,255,255,0.04);
  }
  .cr-bar {
    position: absolute; left: 0; top: 0; bottom: 0;
    border-radius: 4px;
    display: flex; align-items: center; justify-content: flex-end;
    padding-right: 6px;
    transition: width 1s cubic-bezier(0.4, 0, 0.2, 1);
    min-width: 36px;
  }
  .cr-bar-val {
    font-size: 10px; font-weight: 700;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: #fff;
    text-shadow: 0 1px 3px rgba(0,0,0,0.6);
    white-space: nowrap;
  }
  .cr-cliff-marker {
    position: absolute; right: 0; top: -2px; bottom: -2px;
    width: 2px; background: #facc15;
    border-radius: 1px;
    box-shadow: 0 0 8px rgba(250,204,21,0.3);
  }

  /* Data size column */
  .cr-bytes {
    display: flex; flex-direction: column; align-items: flex-end; gap: 0;
  }
  .cr-bytes-val {
    font-size: 12px; font-weight: 700;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: var(--text-secondary, #ccc);
  }
  .cr-bytes-full {
    font-size: 8px;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: var(--text-disabled, #555);
  }

  /* Info retention */
  .cr-info { display: flex; align-items: center; gap: 6px; }
  .cr-info-bar-track {
    flex: 1;
    height: 5px;
    background: rgba(255,255,255,0.04);
    border-radius: 3px;
    overflow: hidden;
  }
  .cr-info-bar {
    height: 100%; border-radius: 3px; opacity: 0.7;
    transition: width 1.2s cubic-bezier(0.4, 0, 0.2, 1);
  }
  .cr-info-pct {
    font-size: 11px; font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
    min-width: 32px; text-align: right;
  }
  .cr-time {
    font-size: 10px;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: var(--text-disabled, #666);
    text-align: right;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     EXPANDED DETAIL PANEL
     ═══════════════════════════════════════════════════════════════════════ */
  .cr-detail {
    grid-column: 1 / -1;
    margin-top: 8px;
    padding: 20px 24px;
    background: rgba(255,255,255,0.02);
    border-radius: 8px;
    display: flex; flex-direction: column; gap: 16px;
    border: 1px solid rgba(255,255,255,0.06);
    cursor: default;
  }

  .detail-header { display: flex; flex-direction: column; gap: 4px; }
  .detail-title { margin: 0; font-size: 15px; font-weight: 700; }
  .detail-stats { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .ds {
    font-size: 11px; font-family: 'SF Mono', 'Fira Code', monospace;
    color: var(--text-muted, #888);
  }
  .ds-sep { color: var(--text-disabled, #444); }

  /* Data volumes strip */
  .detail-data-volumes {
    display: flex; align-items: center; gap: 12px;
    padding: 12px 16px;
    background: rgba(255,255,255,0.02);
    border-radius: 6px;
    border: 1px solid rgba(255,255,255,0.04);
  }
  .dv-item { display: flex; flex-direction: column; gap: 2px; }
  .dv-label { font-size: 9px; text-transform: uppercase; letter-spacing: 0.5px; color: var(--text-disabled, #666); }
  .dv-val { font-size: 14px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; color: #fff; }
  .dv-arrow { color: var(--text-disabled, #444); font-size: 14px; }

  /* Captured / Lost */
  .detail-section { display: flex; flex-direction: column; gap: 6px; }
  .detail-section-title {
    font-size: 10px; font-weight: 700; text-transform: uppercase;
    letter-spacing: 0.8px; color: var(--text-disabled, #555);
  }
  .detail-row { display: flex; gap: 10px; align-items: baseline; }
  .detail-label {
    font-size: 10px; font-weight: 700; text-transform: uppercase;
    letter-spacing: 0.5px; color: var(--text-disabled, #666);
    min-width: 65px; flex-shrink: 0;
  }
  .detail-text { font-size: 12px; color: var(--text-secondary, #ccc); line-height: 1.5; }
  .detail-row-lost .detail-text { color: #fb923c; }

  /* Fields */
  .detail-fields { display: flex; flex-wrap: wrap; gap: 4px; }
  .detail-field {
    font-size: 10px;
    font-family: 'SF Mono', 'Fira Code', monospace;
    padding: 3px 8px;
    background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.06);
    border-radius: 4px;
    color: var(--text-muted, #888);
  }

  /* Capabilities */
  .detail-caps {
    margin: 0; padding: 0;
    list-style: none;
    display: flex; flex-direction: column; gap: 6px;
  }
  .detail-cap {
    font-size: 12px; color: var(--text-secondary, #ccc); line-height: 1.5;
    padding-left: 16px;
    position: relative;
  }
  .detail-cap::before {
    content: '';
    position: absolute; left: 0; top: 8px;
    width: 6px; height: 6px; border-radius: 50%;
    background: rgba(255,255,255,0.12);
  }

  /* Delta strip */
  .detail-delta-strip {
    display: flex; align-items: center; gap: 10px;
    padding: 10px 16px;
    border-top: 1px solid rgba(255,255,255,0.04);
    font-family: 'SF Mono', 'Fira Code', monospace;
  }
  .dds-label { font-size: 10px; color: var(--text-disabled, #666); }
  .dds-val { font-size: 12px; font-weight: 700; color: #f87171; }
  .dds-val.dds-positive { color: #4ade80; }
  .dds-bytes { font-size: 10px; color: var(--text-disabled, #555); }
  .dds-info { font-size: 12px; font-weight: 800; }

  /* ═══════════════════════════════════════════════════════════════════════
     CLIFFS
     ═══════════════════════════════════════════════════════════════════════ */
  .cliffs-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; }

  .cliff-card {
    padding: 28px;
    border-radius: 12px;
    border: 1px solid rgba(255,255,255,0.06);
    background: var(--bg-secondary, #0d0d12);
  }
  .cliff-entropy { border-top: 3px solid #facc15; }
  .cliff-attention { border-top: 3px solid #fb923c; }

  .cliff-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }
  .cliff-level {
    font-size: 11px; font-weight: 700; text-transform: uppercase;
    letter-spacing: 0.5px; color: var(--text-disabled, #666);
  }
  .cliff-drop {
    font-size: 20px; font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: #f87171;
  }

  .cliff-title { margin: 0 0 20px; font-size: 17px; font-weight: 700; color: #fff; }

  .cliff-viz { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }
  .cliff-before, .cliff-after { flex: 1; display: flex; flex-direction: column; gap: 6px; }
  .cliff-pct {
    font-size: 22px; font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
  }
  .cliff-bar-track { height: 8px; background: rgba(255,255,255,0.04); border-radius: 4px; overflow: hidden; }
  .cliff-bar { height: 100%; border-radius: 4px; opacity: 0.7; transition: width 1.2s cubic-bezier(0.4,0,0.2,1); }
  .cliff-arrow-wrap { flex-shrink: 0; width: 28px; display: flex; align-items: center; justify-content: center; }
  .cliff-arrow-svg { width: 24px; height: 24px; }

  .cliff-desc { font-size: 13px; line-height: 1.6; color: var(--text-muted, #888); margin-bottom: 12px; }
  .cliff-desc strong { color: #fff; font-weight: 600; }

  .cliff-data {
    display: flex; gap: 20px;
    font-size: 11px; color: var(--text-disabled, #666);
    padding-top: 10px; border-top: 1px solid rgba(255,255,255,0.04);
  }
  .cliff-data strong { color: var(--text-secondary, #ccc); font-weight: 700; font-family: 'SF Mono', 'Fira Code', monospace; }

  /* ═══════════════════════════════════════════════════════════════════════
     COMPRESSION PARADOX
     ═══════════════════════════════════════════════════════════════════════ */
  .paradox-card {
    padding: 32px;
    border-radius: 12px;
    border: 1px solid rgba(192,132,252,0.15);
    background: rgba(192,132,252,0.03);
  }

  .paradox-compare { display: flex; align-items: center; gap: 24px; margin-bottom: 24px; }
  .paradox-side { flex: 1; display: flex; flex-direction: column; gap: 6px; }
  .paradox-label { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.5px; color: var(--text-disabled, #666); }
  .paradox-values {
    font-size: 28px; font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: #fff;
  }
  .paradox-bytes {
    font-size: 12px; font-weight: 600;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: var(--text-muted, #888);
  }
  .paradox-bar-track { height: 10px; background: rgba(255,255,255,0.04); border-radius: 5px; overflow: hidden; }
  .paradox-bar { height: 100%; border-radius: 5px; opacity: 0.7; transition: width 1.2s cubic-bezier(0.4,0,0.2,1); }
  .paradox-pct { font-size: 16px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; }
  .paradox-what { font-size: 11px; color: var(--text-muted, #888); line-height: 1.4; }

  .paradox-vs { flex-shrink: 0; width: 32px; display: flex; align-items: center; justify-content: center; }
  .paradox-vs-icon { width: 24px; height: 24px; }

  .paradox-insight {
    font-size: 14px; color: var(--text-muted, #888); line-height: 1.6;
    padding-top: 16px;
    border-top: 1px solid rgba(255,255,255,0.06);
  }
  .paradox-ratio {
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-weight: 800; color: #c084fc;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     PIPELINE
     ═══════════════════════════════════════════════════════════════════════ */
  .pipeline { display: flex; flex-direction: column; gap: 0; }

  .pipe-row {
    display: flex; align-items: center; gap: 16px;
    opacity: 0; transform: translateY(4px);
  }
  .mounted .pipe-row {
    opacity: 1; transform: translateY(0);
    transition: all 0.5s cubic-bezier(0.4,0,0.2,1);
    transition-delay: var(--delay);
  }
  .pipe-current {
    background: rgba(250,204,21,0.04);
    border-radius: 6px;
    padding: 2px 8px;
    margin: 0 -8px;
  }

  .pipe-label {
    width: 180px; flex-shrink: 0;
    font-size: 12px; font-weight: 600; color: var(--text-secondary, #ccc);
    text-align: right;
    display: flex; align-items: center; justify-content: flex-end; gap: 6px;
  }
  .pipe-here-dot {
    width: 6px; height: 6px; border-radius: 50%;
    background: #facc15;
    box-shadow: 0 0 6px rgba(250,204,21,0.4);
    animation: pulse-badge 2s ease-in-out infinite;
  }
  .pipe-bar-area { flex: 1; height: 28px; position: relative; }
  .pipe-bar {
    position: absolute; left: 0; top: 2px; bottom: 2px;
    border-radius: 4px;
    transition: width 0.8s cubic-bezier(0.4,0,0.2,1);
    min-width: 8px;
  }
  .pipe-value {
    width: 80px; flex-shrink: 0;
    font-size: 15px; font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: #fff;
  }

  .pipe-connector { height: 4px; display: flex; justify-content: center; padding-left: 196px; }
  .pipe-arrow-svg { width: 12px; height: 8px; }

  /* ═══════════════════════════════════════════════════════════════════════
     OPTIMAL OPERATING POINT
     ═══════════════════════════════════════════════════════════════════════ */
  .optimal-card {
    padding: 28px;
    border-radius: 12px;
    border: 1px solid rgba(255,255,255,0.06);
    background: var(--bg-secondary, #0d0d12);
  }

  .opt-row {
    display: grid;
    grid-template-columns: 100px 80px 120px 80px 50px 1fr;
    gap: 12px;
    padding: 14px 16px;
    border-radius: 8px;
    align-items: center;
  }
  .opt-row + .opt-row { margin-top: 4px; }
  .opt-sweet {
    background: rgba(74,222,128,0.06);
    border: 1px solid rgba(74,222,128,0.15);
  }

  .opt-level { font-size: 14px; font-weight: 700; }
  .opt-time { font-size: 13px; font-weight: 700; font-family: 'SF Mono', 'Fira Code', monospace; color: #fff; }
  .opt-data { font-size: 12px; font-family: 'SF Mono', 'Fira Code', monospace; color: var(--text-muted, #888); }
  .opt-bytes { font-size: 11px; font-family: 'SF Mono', 'Fira Code', monospace; color: var(--text-disabled, #666); }
  .opt-info { font-size: 14px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; color: #fff; }
  .opt-note { font-size: 11px; color: var(--text-disabled, #666); }

  .opt-verdict {
    margin-top: 16px; padding-top: 16px;
    border-top: 1px solid rgba(255,255,255,0.06);
    font-size: 14px; color: var(--text-muted, #888); line-height: 1.6;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     FOOTER
     ═══════════════════════════════════════════════════════════════════════ */
  .dash-footer {
    margin-top: 56px; padding: 20px 0; border-top: 1px solid rgba(255,255,255,0.04);
    display: flex; align-items: center; gap: 16px; flex-wrap: wrap;
  }
  .footer-link {
    background: none; border: 1px solid rgba(255,255,255,0.08); border-radius: 6px;
    padding: 6px 14px; font-size: 12px; color: var(--text-muted, #888);
    cursor: pointer; transition: all 0.2s; font-family: inherit;
  }
  .footer-link:hover { color: #fff; border-color: rgba(255,255,255,0.2); }
  .footer-note {
    margin-left: auto; font-size: 10px; color: var(--text-disabled, #666);
    font-family: 'SF Mono', 'Fira Code', monospace;
  }
</style>
