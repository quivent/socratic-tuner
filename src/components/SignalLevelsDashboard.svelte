<script>
  /**
   * SignalLevelsDashboard.svelte — Visual documentation of signal extraction levels.
   *
   * Shows what fraction of the 14.7M observable forward-pass activations each
   * level reads from GPU memory, and how aggressively it compresses them down
   * to stored data points.
   */

  import { onMount } from 'svelte';
  import { currentView } from '../lib/stores.js';

  let mounted = false;
  onMount(() => { setTimeout(() => { mounted = true; }, 60); });

  // ── Constants ───────────────────────────────────────────────────────────
  const OBSERVABLE = 14_728_448;  // total observable activations at decode (S=1)
  const FLOPS = 140_000_000_000; // ~140B FLOPs per token

  // ── Signal categories with GPU read volumes (per layer, at S=1) ───────
  const CATEGORIES = [
    { key: 'kv',       label: 'KV Cache',     readPerLayer: 2_048,    stored: 480,  color: '#4ade80', desc: 'K/V tensor norms, sparsity, std dev',       enabledAt: 'Light' },
    { key: 'attn',     label: 'Attention',     readPerLayer: 64,       stored: 80,   color: '#fb923c', desc: 'Shannon entropy of attention weights',       enabledAt: 'Standard' },
    { key: 'residual', label: 'Residual',      readPerLayer: 16_384,   stored: 160,  color: '#a78bfa', desc: 'Residual stream norm + cosine similarity',   enabledAt: 'Standard' },
    { key: 'elens',    label: 'Entropy Lens',  readPerLayer: 136_448,  stored: 160,  color: '#e879f9', desc: 'Per-layer entropy via unembedding (128K logits)', enabledAt: 'Standard' },
    { key: 'gate',     label: 'MLP / Gate',    readPerLayer: 28_672,   stored: 80,   color: '#2dd4bf', desc: 'SiLU gate activation sparsity',              enabledAt: 'Full' },
    { key: 'rms',      label: 'RMS Norm',      readPerLayer: 16_384,   stored: 80,   color: '#94a3b8', desc: 'LayerNorm scaling factors',                  enabledAt: 'Full' },
    { key: 'qproj',    label: 'Q Projection',  readPerLayer: 9_216,    stored: 160,  color: '#60a5fa', desc: 'Query projection norm, Q-K cosine',          enabledAt: 'Full' },
    { key: 'spectral', label: 'Spectral',      readPerLayer: 12_288,   stored: 240,  color: '#38bdf8', desc: 'FFT centroid, bandwidth, rolloff',           enabledAt: 'Full' },
    { key: 'llens',    label: 'Logit Lens',    readPerLayer: 136_448,  stored: 160,  color: '#fbbf24', desc: 'Unembedding at every layer (top token + confidence)', enabledAt: 'Research' },
  ];

  const LAYERS = 80;

  // Which categories each level enables
  const LEVEL_CATS = {
    minimal:  [],
    light:    ['kv'],
    standard: ['kv', 'attn', 'residual', 'elens'],
    full:     ['kv', 'attn', 'residual', 'elens', 'gate', 'rms', 'qproj', 'spectral'],
    research: ['kv', 'attn', 'residual', 'elens', 'gate', 'rms', 'qproj', 'spectral', 'llens'],
  };

  const AGG_STORED = { minimal: 7, light: 12, standard: 15, full: 17, research: 19 };

  const LEVELS = [
    { key: 'minimal',  label: 'Minimal',  tier: 0, tagline: 'Text-only DA scoring',                time: '5-8 s',     packet: '~3 KB',  color: '#666' },
    { key: 'light',    label: 'Light',     tier: 1, tagline: 'KV cache statistics',                 time: '10-15 s',   packet: '~18 KB', color: '#4ade80' },
    { key: 'standard', label: 'Standard',  tier: 2, tagline: 'Attention + residual + entropy lens', time: '45-75 s',   packet: '~35 KB', color: '#facc15' },
    { key: 'full',     label: 'Full',      tier: 3, tagline: 'All structural signals',              time: '90-120 s',  packet: '~50 KB', color: '#c084fc' },
    { key: 'research', label: 'Research',  tier: 4, tagline: 'Full observability + logit lens',     time: '120-180 s', packet: '~56 KB', color: '#f87171' },
  ];

  // ── Computed data per level ─────────────────────────────────────────────
  function levelData(key) {
    const cats = LEVEL_CATS[key];
    const breakdown = CATEGORIES.map(cat => {
      const active = cats.includes(cat.key);
      const read = active ? cat.readPerLayer * LAYERS : 0;
      const stored = active ? cat.stored : 0;
      return { ...cat, active, read, storedActive: stored };
    });
    const gpuRead = breakdown.reduce((s, c) => s + c.read, 0);
    const stored = breakdown.reduce((s, c) => s + c.storedActive, 0) + AGG_STORED[key];
    const pctObservable = (gpuRead / OBSERVABLE) * 100;
    const compression = gpuRead > 0 ? Math.round(gpuRead / stored) : 0;
    // Data sizes: GPU reads are fp32 (4 bytes), stored scalars are f64 (8 bytes)
    const gpuBytes = gpuRead * 4;
    const storedBytes = stored * 8;
    const sessionBytes20 = storedBytes * 20; // 20-turn session
    return { breakdown, gpuRead, stored, pctObservable, compression, gpuBytes, storedBytes, sessionBytes20 };
  }

  $: levelsWithData = LEVELS.map(l => ({ ...l, data: levelData(l.key) }));

  // Max GPU read for bar scaling (Research = 28.8M)
  $: maxRead = Math.max(...levelsWithData.map(l => l.data.gpuRead), 1);

  // Pipeline tiers — redesigned with intermediate representations
  // Each scalar is an f64 (8 bytes). GPU-side values are fp32 (4 bytes) or fp16 (2 bytes).
  const PIPELINE = [
    { tier: '—', label: 'Forward Pass Compute',    value: '~140B',   unit: 'FLOPs',               color: '#f87171', magnitude: 140_000_000_000, bytes: null, desc: 'Llama 3.3 70B multiply-accumulate operations' },
    { tier: '—', label: 'Observable Activations',   value: '14.7M',  unit: 'fp32 values',         color: '#fb923c', magnitude: 14_728_448, bytes: 14_728_448 * 4, desc: 'Intermediate activation values produced (fp32)' },
    { tier: '—', label: 'GPU Read (Research)',       value: '28.8M',  unit: 'fp32 values',         color: '#fbbf24', magnitude: 28_764_416, bytes: 28_764_416 * 4, desc: 'Values read + computed by extraction (incl. unembedding)' },
    { tier: 'A', label: 'Per-Layer Matrix',          value: '2,000',  unit: 'scalars (25 × 80)',   color: '#4ade80', magnitude: 2_000, bytes: 2_000 * 8, desc: '25 signal fields per layer — stop dropping 4 fields at merge' },
    { tier: 'B', label: 'Zone × Signal Profiles',   value: '180',    unit: 'zone aggregates',     color: '#2dd4bf', magnitude: 180, bytes: 180 * 8, desc: '18 signals × 5 zones × (mean + std) — what does each signal look like per zone?' },
    { tier: 'C', label: 'Cross-Layer Profiles',      value: '16',     unit: 'depth statistics',    color: '#a78bfa', magnitude: 16, bytes: 16 * 8, desc: 'Slopes, inflections, zone-boundary gradients, asymmetry' },
    { tier: 'D', label: 'Signal Composites',         value: '10',     unit: 'interpretable combos', color: '#60a5fa', magnitude: 10, bytes: 10 * 8, desc: 'Information gain, attention focus, gate selectivity, zone stratification...' },
    { tier: 'E', label: 'DA Sources',                value: '9',      unit: 'independent indicators', color: '#e879f9', magnitude: 9, bytes: 9 * 8, desc: '9 normalized sources: kv, novelty, coherence, attn, drift, gate, depth, entropy slope, spectral' },
    { tier: 'F', label: 'DA Score',                  value: '1',      unit: 'learning signal',     color: '#f87171', magnitude: 1, bytes: 8, desc: 'Weighted combination of 9 sources — the training trigger' },
  ];

  function fmtBytes(b) {
    if (b == null) return '';
    if (b >= 1_073_741_824) return (b / 1_073_741_824).toFixed(1) + ' GB';
    if (b >= 1_048_576) return (b / 1_048_576).toFixed(1) + ' MB';
    if (b >= 1_024) return (b / 1_024).toFixed(1) + ' KB';
    return b + ' B';
  }

  // Selected level for detail
  let selectedLevel = 'research';
  $: selectedData = levelData(selectedLevel);
  $: selectedMeta = LEVELS.find(l => l.key === selectedLevel);

  function fmt(n) {
    if (n >= 1_000_000_000) return (n / 1_000_000_000).toFixed(1) + 'B';
    if (n >= 1_000_000) return (n / 1_000_000).toFixed(1) + 'M';
    if (n >= 1_000) return (n / 1_000).toFixed(1) + 'K';
    return n.toLocaleString();
  }

  function fmtFull(n) { return n.toLocaleString(); }
</script>

<div class="dashboard" class:mounted>
  <!-- ═══════════════ HERO ═══════════════ -->
  <header class="hero">
    <div class="hero-glow"></div>
    <div class="hero-content">
      <h1 class="hero-title">Signal Extraction Levels</h1>
      <p class="hero-sub">
        Each forward pass produces <span class="hero-num">{fmtFull(OBSERVABLE)}</span> observable
        activation values. Our extraction reads up to <span class="hero-num">{fmt(maxRead)}</span>,
        then distills through <span class="hero-num">6 intermediate tiers</span> &mdash; preserving
        <span class="hero-num">2,216</span> data points across zone profiles, layer dynamics,
        signal composites, and 9 independent DA sources.
      </p>
      <div class="hero-stats">
        <div class="hero-stat">
          <span class="hs-value">~140B</span>
          <span class="hs-label">FLOPs per token</span>
        </div>
        <div class="hero-divider"></div>
        <div class="hero-stat">
          <span class="hs-value">14.7M</span>
          <span class="hs-label">Observable activations</span>
        </div>
        <div class="hero-divider"></div>
        <div class="hero-stat">
          <span class="hs-value">6</span>
          <span class="hs-label">Pipeline tiers (A-F)</span>
        </div>
        <div class="hero-divider"></div>
        <div class="hero-stat">
          <span class="hs-value">2,216</span>
          <span class="hs-label">Data points stored</span>
        </div>
        <div class="hero-divider"></div>
        <div class="hero-stat">
          <span class="hs-value" style="color: #f87171">9</span>
          <span class="hs-label">DA sources</span>
        </div>
      </div>
    </div>
  </header>

  <div class="body">
    <!-- ═══════════════ LEVEL CARDS ═══════════════ -->
    <section class="section">
      <h2 class="section-title">Five Levels of Observability</h2>
      <p class="section-desc">
        Each level reads more GPU values from the forward pass. Progress bars show
        percentage of the <strong>14.7M</strong> observable activations read. Levels above 100%
        create additional derived values (unembedding multiplies).
      </p>

      <div class="level-cards">
        {#each levelsWithData as level, i}
          {@const d = level.data}
          {@const pctCapped = Math.min(d.pctObservable, 200)}
          <button
            class="level-card"
            class:selected={selectedLevel === level.key}
            on:click={() => selectedLevel = level.key}
            style="--delay: {i * 80}ms; --lc-color: {level.color}"
          >
            <div class="lc-header">
              <span class="lc-tier" style="color: {level.color}; border-color: {level.color}40">{level.tier}</span>
              <div class="lc-title-group">
                <span class="lc-name">{level.label}</span>
                <span class="lc-tagline">{level.tagline}</span>
              </div>
              <div class="lc-numbers">
                <div class="lc-big-num">
                  <span class="lc-read" style="color: {level.color}">{d.gpuRead === 0 ? '0' : fmt(d.gpuRead)}</span>
                  <span class="lc-read-label">values read</span>
                </div>
                <div class="lc-small-num">
                  <span class="lc-stored">{fmtFull(d.stored)}</span>
                  <span class="lc-stored-label">stored</span>
                </div>
              </div>
            </div>

            <!-- GPU read progress bar (relative to 14.7M observable) -->
            <div class="lc-bar-wrap">
              <div class="lc-bar-track">
                <!-- 100% marker = 14.7M observable -->
                <div class="lc-bar-marker" style="left: {Math.min(100, 100 / (maxRead / OBSERVABLE) * 100 / 100)}%"></div>
                <div
                  class="lc-bar-fill"
                  style="width: {mounted ? (d.gpuRead / maxRead * 100) : 0}%; background: {level.color}"
                ></div>
              </div>
              <div class="lc-bar-labels">
                <span class="lc-pct" style="color: {level.color}">{d.pctObservable.toFixed(1)}%</span>
                <span class="lc-bar-sub">of 14.7M observable</span>
                {#if d.compression > 0}
                  <span class="lc-compress">{fmtFull(d.compression)} : 1</span>
                {/if}
              </div>
            </div>

            <!-- Category stacked bar -->
            <div class="lc-stack">
              {#each d.breakdown.filter(c => c.read > 0) as cat}
                <div
                  class="lc-stack-seg"
                  style="flex: {cat.read}; background: {cat.color}"
                  title="{cat.label}: {fmt(cat.read)} read → {cat.storedActive} stored"
                ></div>
              {/each}
            </div>

            <div class="lc-meta">
              <span>{level.time}</span>
              <span class="lc-sep">|</span>
              <span>{LEVEL_CATS[level.key].length} signal types</span>
              <span class="lc-sep">|</span>
              <span title="GPU memory read (fp32)">GPU: {fmtBytes(d.gpuBytes)}</span>
              <span class="lc-sep">|</span>
              <span title="Stored per turn (f64)">Stored: {fmtBytes(d.storedBytes)}/turn</span>
              <span class="lc-sep">|</span>
              <span title="20-turn session">Session: {fmtBytes(d.sessionBytes20)}</span>
            </div>
          </button>
        {/each}
      </div>
    </section>

    <!-- ═══════════════ CATEGORY DETAIL ═══════════════ -->
    <section class="section">
      <h2 class="section-title">Category Read Volume — {selectedMeta?.label}</h2>
      <p class="section-desc">
        GPU values read from each signal category across 80 layers, and how many scalars survive the reduction. Bar widths show read volume relative to the largest category (Entropy/Logit Lens at 10.9M each).
      </p>

      <!-- Column headers -->
      <div class="cr-header">
        <div class="cr-header-label">Signal Category</div>
        <div class="cr-header-bar">GPU Read Volume</div>
        <div class="cr-header-stats">
          <span class="cr-h-read">GPU Read</span>
          <span class="cr-h-arrow"></span>
          <span class="cr-h-stored">Stored</span>
          <span class="cr-h-ratio">Compression</span>
        </div>
      </div>

      <div class="cat-rows">
        {#each CATEGORIES as cat}
          {@const active = LEVEL_CATS[selectedLevel]?.includes(cat.key)}
          {@const totalRead = active ? cat.readPerLayer * LAYERS : 0}
          {@const maxCatRead = 136_448 * LAYERS}
          {@const ratio = totalRead > 0 ? Math.round(totalRead / cat.stored) : 0}
          <div class="cr-row" class:active>
            <div class="cr-label">
              <span class="cr-dot" style="background: {cat.color}; opacity: {active ? 1 : 0.2}"></span>
              <div class="cr-name-group">
                <span class="cr-name">{cat.label}</span>
                <span class="cr-desc">{cat.desc}</span>
              </div>
              <span class="cr-enabled" style="color: {active ? cat.color : 'var(--text-disabled, #666)'}">{cat.enabledAt}+</span>
            </div>
            <div class="cr-bar-track">
              <div
                class="cr-bar-fill"
                style="width: {mounted && active ? (totalRead / maxCatRead * 100) : 0}%; background: {cat.color}"
              ></div>
            </div>
            <div class="cr-stats">
              <div class="cr-stat-cell cr-read-cell">
                <span class="cr-read" style="color: {active ? cat.color : 'var(--text-disabled, #666)'}">{active ? fmt(totalRead) : '—'}</span>
                <span class="cr-stat-sub">values</span>
              </div>
              <span class="cr-arrow">&rarr;</span>
              <div class="cr-stat-cell cr-stored-cell">
                <span class="cr-stored">{active ? cat.stored : '—'}</span>
                <span class="cr-stat-sub">scalars</span>
              </div>
              <div class="cr-stat-cell cr-ratio-cell">
                {#if ratio > 0}
                  <span class="cr-ratio">{fmtFull(ratio)} : 1</span>
                {:else}
                  <span class="cr-ratio cr-ratio-off">—</span>
                {/if}
              </div>
            </div>
          </div>
        {/each}
      </div>

      <!-- Totals -->
      <div class="totals-strip">
        <div class="ts-block">
          <span class="ts-label">GPU read</span>
          <span class="ts-value" style="color: {selectedMeta?.color}">{fmt(selectedData.gpuRead)}</span>
          <span class="ts-bytes">{fmtBytes(selectedData.gpuBytes)}</span>
        </div>
        <span class="ts-arrow">&rarr;</span>
        <div class="ts-block">
          <span class="ts-label">Stored per turn</span>
          <span class="ts-value">{fmtFull(selectedData.stored)}</span>
          <span class="ts-bytes">{fmtBytes(selectedData.storedBytes)}</span>
        </div>
        <span class="ts-arrow">&rarr;</span>
        <div class="ts-block">
          <span class="ts-label">20-turn session</span>
          <span class="ts-value">{fmtFull(selectedData.stored * 20)}</span>
          <span class="ts-bytes">{fmtBytes(selectedData.sessionBytes20)}</span>
        </div>
        <span class="ts-eq">=</span>
        <div class="ts-block">
          <span class="ts-label">Compression</span>
          <span class="ts-value">{selectedData.compression > 0 ? fmtFull(selectedData.compression) + ' : 1' : '—'}</span>
        </div>
        <div class="ts-pct" style="color: {selectedMeta?.color}">
          {selectedData.pctObservable.toFixed(1)}%
          <span class="ts-pct-label">of 14.7M</span>
        </div>
      </div>
    </section>

    <!-- ═══════════════ PIPELINE TIERS ═══════════════ -->
    <section class="section">
      <h2 class="section-title">The Distillation Pipeline</h2>
      <p class="section-desc">
        How 140 billion operations distill through 6 intermediate tiers into a single learning signal.
        Each tier is independently examinable. The old pipeline jumped from 1,600 stored scalars directly to 1 DA score &mdash;
        the redesign adds 4 intermediate tiers (B-E) preserving interpretable structure.
      </p>

      <div class="pipeline">
        {#each PIPELINE as stage, i}
          {@const logWidth = Math.log10(stage.magnitude + 1) / Math.log10(FLOPS) * 100}
          {@const isTier = stage.tier !== '—'}
          <div class="pipe-stage" class:is-tier={isTier} style="--delay: {i * 80}ms">
            {#if isTier}
              <span class="pipe-tier" style="color: {stage.color}; border-color: {stage.color}40">{stage.tier}</span>
            {:else}
              <span class="pipe-tier pipe-tier-blank"></span>
            {/if}
            <div class="pipe-bar-wrap">
              <div class="pipe-bar" style="width: {Math.max(logWidth, 4)}%; border-left-color: {stage.color}">
                <span class="pipe-value" style="color: {stage.color}">{stage.value}</span>
                <span class="pipe-unit">{stage.unit}</span>
                {#if stage.bytes}
                  <span class="pipe-bytes">{fmtBytes(stage.bytes)}</span>
                {/if}
              </div>
              <div class="pipe-desc">{stage.desc}</div>
            </div>
            <span class="pipe-label">{stage.label}</span>
          </div>
          {#if i < PIPELINE.length - 1}
            <div class="pipe-arrow" class:pipe-arrow-tier={isTier && PIPELINE[i+1]?.tier !== '—'}>
              <svg viewBox="0 0 20 8" class="pa-svg"><path d="M10 8 L0 0 L20 0 Z" fill="rgba(255,255,255,0.03)"/></svg>
            </div>
          {/if}
        {/each}
      </div>

      <!-- Pipeline delta callout -->
      <div class="pipeline-delta">
        <div class="pd-old">
          <span class="pd-label">Old Pipeline</span>
          <span class="pd-chain">28.8M &rarr; 1,600 &rarr; <strong style="color:#f87171">5 zone means</strong> &rarr; 3 sources &rarr; 1 DA</span>
          <span class="pd-note">Zone aggregation used only 1 of 20 fields. 7 forward-pass aggregates orphaned.</span>
        </div>
        <div class="pd-new">
          <span class="pd-label">New Pipeline</span>
          <span class="pd-chain">28.8M &rarr; 2,000 &rarr; <strong style="color:#2dd4bf">180 zone profiles</strong> &rarr; 16 profiles &rarr; 10 composites &rarr; 9 sources &rarr; 1 DA</span>
          <span class="pd-note">Every signal type zone-aggregated. 4 interpretable intermediate tiers. +37% storage, +600% insight.</span>
        </div>
      </div>
    </section>

    <!-- ═══════════════ SIGNAL MATRIX ═══════════════ -->
    <section class="section">
      <h2 class="section-title">Signal Coverage Matrix</h2>
      <p class="section-desc">Which signal types are active at each extraction level, with per-layer read volume.</p>

      <div class="matrix">
        <div class="mx-header">
          <div class="mx-label-cell"></div>
          <div class="mx-label-cell mx-read-col">Per-layer</div>
          {#each LEVELS as level}
            <div class="mx-level-cell"><span class="mx-lname" style="color: {level.color}">{level.label}</span></div>
          {/each}
        </div>
        {#each CATEGORIES as cat}
          <div class="mx-row">
            <div class="mx-label-cell">
              <span class="mx-dot" style="background: {cat.color}"></span>
              <span class="mx-cname">{cat.label}</span>
            </div>
            <div class="mx-label-cell mx-read-col">
              <span class="mx-read-val">{fmtFull(cat.readPerLayer)}</span>
            </div>
            {#each LEVELS as level}
              {@const active = LEVEL_CATS[level.key]?.includes(cat.key)}
              <div class="mx-cell">
                {#if active}
                  <div class="mx-pip" style="background: {cat.color}"></div>
                {:else}
                  <div class="mx-pip-off"></div>
                {/if}
              </div>
            {/each}
          </div>
        {/each}
        <div class="mx-row mx-totals">
          <div class="mx-label-cell"><span class="mx-cname" style="color: #fff; font-weight: 700">Total read (x80)</span></div>
          <div class="mx-label-cell mx-read-col"></div>
          {#each levelsWithData as level}
            <div class="mx-cell"><span class="mx-total-val" style="color: {level.color}">{level.data.gpuRead === 0 ? '0' : fmt(level.data.gpuRead)}</span></div>
          {/each}
        </div>
      </div>
    </section>

    <!-- Footer -->
    <footer class="dash-footer">
      <button class="footer-link" on:click={() => currentView.set('signal-cascade')}>Signal Cascade &rarr;</button>
      <button class="footer-link" on:click={() => currentView.set('signal-atlas')}>Signal Atlas &rarr;</button>
      <button class="footer-link" on:click={() => currentView.set('torch-tuner')}>Torch Tuner &rarr;</button>
      <span class="footer-note">Llama 3.3 70B &mdash; 80 layers, 8192 hidden, GQA 64Q/8KV, 28672 FFN &mdash; ~140B FLOPs/token</span>
    </footer>
  </div>
</div>

<style>
  /* ═══════════════════════════════════════════════════════════════════════
     ROOT
     ═══════════════════════════════════════════════════════════════════════ */
  .dashboard {
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.08) transparent;
  }
  .dashboard::-webkit-scrollbar { width: 6px; }
  .dashboard::-webkit-scrollbar-thumb { background: rgba(255,255,255,0.08); border-radius: 3px; }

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
    background: radial-gradient(ellipse, rgba(248,113,113,0.05) 0%, rgba(74,222,128,0.02) 50%, transparent 70%);
    pointer-events: none;
  }
  .hero-content { position: relative; max-width: 840px; margin: 0 auto; text-align: center; }
  .hero-title {
    margin: 0 0 14px; font-size: 32px; font-weight: 800; letter-spacing: -0.5px;
    background: linear-gradient(135deg, #fff 0%, #94a3b8 100%);
    -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text;
  }
  .hero-sub {
    margin: 0 0 28px; font-size: 15px; line-height: 1.65; color: var(--text-muted, #888);
    max-width: 640px; margin-left: auto; margin-right: auto;
  }
  .hero-num { color: #fff; font-weight: 700; font-family: 'SF Mono', 'Fira Code', monospace; }
  .hero-stats { display: flex; align-items: center; justify-content: center; }
  .hero-stat { display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 0 24px; }
  .hs-value { font-size: 24px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; color: #fff; }
  .hs-label { font-size: 10px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.5px; }
  .hero-divider { width: 1px; height: 36px; background: rgba(255,255,255,0.08); }

  /* ═══════════════════════════════════════════════════════════════════════
     SECTIONS
     ═══════════════════════════════════════════════════════════════════════ */
  .body { max-width: 1120px; margin: 0 auto; padding: 0 48px 80px; }
  .section { margin-top: 64px; }
  .section-title { margin: 0 0 10px; font-size: 22px; font-weight: 700; color: #fff; letter-spacing: -0.3px; }
  .section-desc { margin: 0 0 28px; font-size: 14px; line-height: 1.7; color: var(--text-muted, #888); max-width: 780px; }
  .section-desc strong { color: #fff; font-weight: 600; }

  /* ═══════════════════════════════════════════════════════════════════════
     LEVEL CARDS
     ═══════════════════════════════════════════════════════════════════════ */
  .level-cards { display: flex; flex-direction: column; gap: 12px; }

  .level-card {
    display: flex; flex-direction: column; gap: 14px;
    padding: 22px 28px;
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid rgba(255,255,255,0.04);
    border-left: 3px solid transparent;
    border-radius: 10px;
    cursor: pointer;
    transition: all 0.25s cubic-bezier(0.4, 0, 0.2, 1);
    text-align: left; color: inherit; font-family: inherit; width: 100%;
    opacity: 0; transform: translateY(8px);
  }
  .mounted .level-card { opacity: 1; transform: translateY(0); transition-delay: var(--delay); }
  .level-card:hover { border-color: rgba(255,255,255,0.08); background: rgba(255,255,255,0.015); }
  .level-card.selected {
    border-left-color: var(--lc-color);
    border-color: rgba(255,255,255,0.1);
    background: rgba(255,255,255,0.02);
  }

  .lc-header { display: flex; align-items: center; gap: 14px; }
  .lc-tier {
    width: 28px; height: 28px; border-radius: 50%;
    display: flex; align-items: center; justify-content: center;
    font-size: 13px; font-weight: 800;
    border: 2px solid; background: transparent;
    flex-shrink: 0; font-family: 'SF Mono', 'Fira Code', monospace;
  }
  .lc-title-group { flex: 1; min-width: 0; }
  .lc-name { display: block; font-size: 15px; font-weight: 700; color: #fff; }
  .lc-tagline { display: block; font-size: 11px; color: var(--text-muted, #888); margin-top: 1px; }

  .lc-numbers { display: flex; gap: 20px; flex-shrink: 0; text-align: right; }
  .lc-big-num, .lc-small-num { display: flex; flex-direction: column; }
  .lc-read { font-size: 20px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; }
  .lc-read-label { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; }
  .lc-stored { font-size: 14px; font-weight: 700; font-family: 'SF Mono', 'Fira Code', monospace; color: var(--text-muted, #888); }
  .lc-stored-label { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; }

  /* Progress bar */
  .lc-bar-wrap { display: flex; flex-direction: column; gap: 4px; }
  .lc-bar-track {
    position: relative; height: 10px;
    background: rgba(255,255,255,0.03); border-radius: 5px; overflow: visible;
  }
  .lc-bar-fill {
    height: 100%; border-radius: 5px; opacity: 0.6;
    transition: width 1.2s cubic-bezier(0.4, 0, 0.2, 1);
    position: relative;
  }
  .lc-bar-marker {
    position: absolute; top: -3px; bottom: -3px;
    width: 2px; background: rgba(255,255,255,0.15); border-radius: 1px;
    z-index: 1;
  }
  .lc-bar-labels { display: flex; align-items: baseline; gap: 8px; }
  .lc-pct { font-size: 13px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; }
  .lc-bar-sub { font-size: 10px; color: var(--text-disabled, #666); }
  .lc-compress { margin-left: auto; font-size: 10px; font-family: 'SF Mono', 'Fira Code', monospace; color: var(--text-disabled, #666); }

  /* Stacked category bar */
  .lc-stack { display: flex; height: 4px; border-radius: 2px; overflow: hidden; gap: 1px; }
  .lc-stack-seg { border-radius: 1px; opacity: 0.7; }

  .lc-meta {
    display: flex; align-items: center; gap: 8px;
    font-size: 10px; color: var(--text-disabled, #666);
    font-family: 'SF Mono', 'Fira Code', monospace;
  }
  .lc-sep { opacity: 0.3; }

  /* ═══════════════════════════════════════════════════════════════════════
     CATEGORY ROWS
     ═══════════════════════════════════════════════════════════════════════ */

  /* Column headers */
  .cr-header {
    display: grid;
    grid-template-columns: 240px 1fr 280px;
    gap: 0 16px;
    padding: 0 20px 10px;
    border-bottom: 1px solid rgba(255,255,255,0.06);
    margin-bottom: 8px;
  }
  .cr-header-label, .cr-header-bar { font-size: 10px; text-transform: uppercase; letter-spacing: 0.8px; color: var(--text-disabled, #666); font-weight: 600; }
  .cr-header-bar { text-align: center; }
  .cr-header-stats {
    display: flex; align-items: center; gap: 8px;
    font-size: 10px; text-transform: uppercase; letter-spacing: 0.8px; color: var(--text-disabled, #666); font-weight: 600;
  }
  .cr-h-read { flex: 1; text-align: right; }
  .cr-h-arrow { width: 16px; }
  .cr-h-stored { flex: 1; text-align: right; }
  .cr-h-ratio { flex: 1; text-align: right; }

  .cat-rows { display: flex; flex-direction: column; gap: 8px; }

  .cr-row {
    display: grid;
    grid-template-columns: 240px 1fr 280px;
    gap: 0 16px;
    padding: 16px 20px;
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid rgba(255,255,255,0.03);
    border-radius: 10px;
    opacity: 0.35;
    transition: all 0.3s;
    align-items: center;
  }
  .cr-row.active { opacity: 1; border-color: rgba(255,255,255,0.06); }

  .cr-label { display: flex; align-items: center; gap: 10px; }
  .cr-dot { width: 10px; height: 10px; border-radius: 50%; flex-shrink: 0; }
  .cr-name-group { display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; }
  .cr-name { font-size: 14px; font-weight: 600; color: #fff; }
  .cr-desc { font-size: 11px; color: var(--text-disabled, #666); line-height: 1.3; }
  .cr-enabled { font-size: 10px; flex-shrink: 0; font-family: 'SF Mono', 'Fira Code', monospace; }

  .cr-bar-track { height: 8px; background: rgba(255,255,255,0.03); border-radius: 4px; overflow: hidden; }
  .cr-bar-fill { height: 100%; border-radius: 4px; opacity: 0.65; transition: width 1s cubic-bezier(0.4, 0, 0.2, 1); }

  .cr-stats {
    display: flex; align-items: center; gap: 8px;
    font-family: 'SF Mono', 'Fira Code', monospace;
  }
  .cr-stat-cell { display: flex; flex-direction: column; align-items: flex-end; gap: 1px; }
  .cr-read-cell { flex: 1; }
  .cr-stored-cell { flex: 1; }
  .cr-ratio-cell { flex: 1; }
  .cr-read { font-size: 14px; font-weight: 700; }
  .cr-arrow { color: var(--text-disabled, #666); font-size: 12px; flex-shrink: 0; }
  .cr-stored { font-size: 13px; color: var(--text-muted, #888); font-weight: 600; }
  .cr-ratio { font-size: 11px; color: var(--text-disabled, #666); }
  .cr-ratio-off { color: var(--text-disabled, #444); }
  .cr-stat-sub { font-size: 8px; text-transform: uppercase; letter-spacing: 0.5px; color: var(--text-disabled, #555); }

  /* Totals strip */
  .totals-strip {
    margin-top: 24px; padding: 24px 32px;
    background: var(--bg-secondary, #0d0d12); border: 1px solid rgba(255,255,255,0.06);
    border-radius: 8px; display: flex; align-items: center; gap: 20px;
  }
  .ts-block { display: flex; flex-direction: column; gap: 2px; }
  .ts-bytes { font-size: 11px; font-weight: 600; font-family: 'SF Mono', 'Fira Code', monospace; color: var(--text-disabled, #666); }
  .ts-label { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; }
  .ts-value { font-size: 20px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; color: #fff; }
  .ts-arrow, .ts-eq { font-size: 16px; color: var(--text-disabled, #666); }
  .ts-pct {
    margin-left: auto; font-size: 28px; font-weight: 800;
    font-family: 'SF Mono', 'Fira Code', monospace;
    display: flex; flex-direction: column; align-items: flex-end;
  }
  .ts-pct-label { font-size: 9px; color: var(--text-disabled, #666); text-transform: uppercase; letter-spacing: 0.3px; }

  /* ═══════════════════════════════════════════════════════════════════════
     DISTILLATION PIPELINE
     ═══════════════════════════════════════════════════════════════════════ */
  .pipeline { display: flex; flex-direction: column; align-items: stretch; gap: 0; }

  .pipe-stage {
    display: flex; align-items: center; gap: 14px;
    opacity: 0; transform: translateY(6px);
    padding: 2px 0;
  }
  .pipe-stage.is-tier { padding: 4px 0; }
  .mounted .pipe-stage {
    opacity: 1; transform: translateY(0);
    transition: all 0.5s cubic-bezier(0.4, 0, 0.2, 1);
    transition-delay: var(--delay);
  }

  .pipe-tier {
    width: 28px; height: 28px; border-radius: 50%;
    display: flex; align-items: center; justify-content: center;
    font-size: 12px; font-weight: 800; border: 2px solid;
    flex-shrink: 0; font-family: 'SF Mono', 'Fira Code', monospace;
  }
  .pipe-tier-blank { border-color: transparent; width: 28px; }

  .pipe-bar-wrap { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .pipe-bar {
    display: flex; align-items: baseline; gap: 8px;
    padding: 10px 16px;
    background: linear-gradient(90deg, rgba(255,255,255,0.04), rgba(255,255,255,0.01));
    border-left: 3px solid;
    border-radius: 0 8px 8px 0;
    min-width: 80px;
    transition: width 0.8s cubic-bezier(0.4, 0, 0.2, 1);
  }
  .pipe-value { font-size: 20px; font-weight: 800; font-family: 'SF Mono', 'Fira Code', monospace; }
  .pipe-unit { font-size: 11px; color: var(--text-disabled, #666); }
  .pipe-bytes {
    margin-left: auto;
    font-size: 11px; font-weight: 600;
    font-family: 'SF Mono', 'Fira Code', monospace;
    color: var(--text-muted, #888);
    background: rgba(255,255,255,0.04);
    padding: 2px 8px;
    border-radius: 4px;
    white-space: nowrap;
  }
  .pipe-desc { font-size: 10px; color: var(--text-disabled, #555); padding-left: 19px; line-height: 1.3; }
  .pipe-label { font-size: 12px; font-weight: 600; color: var(--text-secondary, #ccc); white-space: nowrap; min-width: 160px; text-align: right; }

  .pipe-arrow { height: 6px; display: flex; align-items: center; justify-content: center; padding-left: 42px; }
  .pipe-arrow-tier { height: 8px; }
  .pa-svg { width: 14px; height: 8px; }

  /* Pipeline delta callout */
  .pipeline-delta {
    margin-top: 32px;
    display: grid; grid-template-columns: 1fr 1fr; gap: 16px;
  }
  .pd-old, .pd-new {
    padding: 20px 24px;
    border-radius: 10px;
    border: 1px solid rgba(255,255,255,0.04);
    display: flex; flex-direction: column; gap: 8px;
  }
  .pd-old { background: rgba(248,113,113,0.03); border-color: rgba(248,113,113,0.1); }
  .pd-new { background: rgba(45,212,191,0.03); border-color: rgba(45,212,191,0.1); }
  .pd-label { font-size: 10px; text-transform: uppercase; letter-spacing: 0.8px; font-weight: 700; }
  .pd-old .pd-label { color: rgba(248,113,113,0.6); }
  .pd-new .pd-label { color: rgba(45,212,191,0.6); }
  .pd-chain { font-size: 13px; color: var(--text-secondary, #ccc); font-family: 'SF Mono', 'Fira Code', monospace; line-height: 1.5; }
  .pd-note { font-size: 11px; color: var(--text-disabled, #666); line-height: 1.4; }

  /* ═══════════════════════════════════════════════════════════════════════
     MATRIX
     ═══════════════════════════════════════════════════════════════════════ */
  .matrix {
    display: flex; flex-direction: column;
    background: var(--bg-secondary, #0d0d12); border: 1px solid rgba(255,255,255,0.04);
    border-radius: 10px; overflow: hidden;
  }
  .mx-header, .mx-row {
    display: grid;
    grid-template-columns: 140px 80px repeat(5, 1fr);
    align-items: center;
  }
  .mx-header { border-bottom: 1px solid rgba(255,255,255,0.06); background: rgba(255,255,255,0.02); }
  .mx-row { border-bottom: 1px solid rgba(255,255,255,0.02); }
  .mx-row:last-child { border-bottom: none; }
  .mx-totals { background: rgba(255,255,255,0.02); border-top: 1px solid rgba(255,255,255,0.06); }

  .mx-label-cell { padding: 10px 14px; display: flex; align-items: center; gap: 8px; }
  .mx-read-col { justify-content: flex-end; }
  .mx-read-val { font-size: 10px; font-family: 'SF Mono', 'Fira Code', monospace; color: var(--text-disabled, #666); }
  .mx-level-cell { padding: 10px 8px; text-align: center; }
  .mx-lname { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.3px; }
  .mx-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .mx-cname { font-size: 12px; color: var(--text-secondary, #ccc); }
  .mx-cell { display: flex; align-items: center; justify-content: center; padding: 10px 8px; }
  .mx-pip { width: 14px; height: 14px; border-radius: 3px; opacity: 0.8; }
  .mx-pip-off { width: 14px; height: 14px; border-radius: 3px; background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.04); }
  .mx-total-val { font-size: 12px; font-weight: 700; font-family: 'SF Mono', 'Fira Code', monospace; }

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
