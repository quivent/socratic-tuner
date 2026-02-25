<script>
  /**
   * DocumentViewer — Research documentation browser with rich rendering.
   *
   * Each category carries a signature color that flows through headers,
   * cards, badges, and the rendered markdown accent.
   */

  import { onMount } from 'svelte';
  import { listResearchDocs, readDocument } from '../lib/api.js';
  import { marked } from 'marked';

  let documents = [];
  let selectedDoc = null;
  let docContent = '';
  let searchQuery = '';
  let selectedCategory = 'all';
  let loading = true;
  let reading = false;

  // ── Category identity ────────────────────────────────────────────────
  const CATEGORY_META = {
    'Architecture':       { icon: '🏗️', color: '#4ade80', order: 0 },
    'Signals':            { icon: '📡', color: '#fb923c', order: 1 },
    'Identity':           { icon: '🪞', color: '#c084fc', order: 2 },
    'Systems':            { icon: '🔄', color: '#60a5fa', order: 3 },
    'Design':             { icon: '✏️', color: '#facc15', order: 4 },
    'Corpus':             { icon: '📖', color: '#38bdf8', order: 5 },
    'Reference':          { icon: '📄', color: '#94a3b8', order: 6 },
    'V7 Experiments':     { icon: '🧪', color: '#2dd4bf', order: 7 },
    'Neuroscience':       { icon: '🧠', color: '#f472b6', order: 8 },
    'Identity Research':  { icon: '🪞', color: '#c084fc', order: 9 },
    'Research':           { icon: '📄', color: '#94a3b8', order: 10 },
  };

  function catColor(cat) { return CATEGORY_META[cat]?.color || '#94a3b8'; }
  function catIcon(cat) { return CATEGORY_META[cat]?.icon || '📄'; }

  // ── Dynamic category tabs ────────────────────────────────────────────
  $: discoveredCategories = (() => {
    const cats = new Set(documents.map(d => d.category));
    return [
      { id: 'all', name: 'All', icon: '📚', color: '#fff' },
      ...[...cats]
        .sort((a, b) => (CATEGORY_META[a]?.order ?? 99) - (CATEGORY_META[b]?.order ?? 99))
        .map(c => ({ id: c, name: c, icon: catIcon(c), color: catColor(c) }))
    ];
  })();

  // ── Humanize filename ────────────────────────────────────────────────
  function humanName(filename) {
    return filename
      .replace(/\.md$/i, '')
      .replace(/[-_]+/g, ' ')
      .replace(/\b(readme|faq)\b/gi, m => m.toUpperCase())
      .replace(/\b\w/g, c => c.toUpperCase())
      .trim();
  }

  function readingTime(bytes) {
    const words = Math.round(bytes / 5.5);  // ~5.5 bytes per word in markdown
    const mins = Math.max(1, Math.round(words / 220));
    return `${mins} min read`;
  }

  function formatFileSize(bytes) {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  // ── Data loading ─────────────────────────────────────────────────────
  onMount(async () => {
    try {
      documents = await listResearchDocs();
    } catch (e) {
      console.error('Failed to list docs:', e);
    } finally {
      loading = false;
    }
  });

  async function selectDoc(doc) {
    reading = true;
    selectedDoc = doc;
    try {
      docContent = await readDocument(doc.path);
    } catch (e) {
      docContent = `> Failed to load document: ${e}`;
    } finally {
      reading = false;
    }
  }

  function closeDoc() {
    selectedDoc = null;
    docContent = '';
  }

  $: filteredDocs = documents.filter(doc => {
    const matchesCategory = selectedCategory === 'all' || doc.category === selectedCategory;
    const matchesSearch = searchQuery === '' ||
      doc.name.toLowerCase().includes(searchQuery.toLowerCase());
    return matchesCategory && matchesSearch;
  });

  $: groupedDocs = (() => {
    const groups = {};
    for (const doc of filteredDocs) {
      if (!groups[doc.category]) groups[doc.category] = [];
      groups[doc.category].push(doc);
    }
    // Sort groups by CATEGORY_META order
    const sorted = {};
    Object.keys(groups)
      .sort((a, b) => (CATEGORY_META[a]?.order ?? 99) - (CATEGORY_META[b]?.order ?? 99))
      .forEach(k => { sorted[k] = groups[k]; });
    return sorted;
  })();

  $: renderedContent = docContent ? marked(docContent) : '';
  $: accentColor = selectedDoc ? catColor(selectedDoc.category) : '#94a3b8';
  $: docCount = filteredDocs.length;
  $: catCount = Object.keys(groupedDocs).length;
</script>

<div class="dv" style="--accent: {accentColor}; --accent-bg: {accentColor}18; --accent-border: {accentColor}30">
  {#if !selectedDoc}
    <!-- ════════════════ BROWSER ════════════════ -->
    <div class="browser">
      <!-- Hero header -->
      <div class="bw-header">
        <div class="bw-hero">
          <div class="bw-glow" style="background: radial-gradient(ellipse at center, {selectedCategory !== 'all' ? catColor(selectedCategory) + '0a' : 'rgba(148,163,184,0.03)'}, transparent 70%)"></div>
          <h1 class="bw-title">Documentation</h1>
          <p class="bw-subtitle">{docCount} documents across {catCount} {catCount === 1 ? 'category' : 'categories'}</p>
        </div>
        <div class="bw-search-wrap">
          <svg class="bw-search-icon" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M8 4a4 4 0 100 8 4 4 0 000-8zM2 8a6 6 0 1110.89 3.476l4.817 4.817a1 1 0 01-1.414 1.414l-4.816-4.816A6 6 0 012 8z" clip-rule="evenodd"/>
          </svg>
          <input
            type="text"
            class="bw-search"
            bind:value={searchQuery}
            placeholder="Search documents..."
          />
        </div>
      </div>

      <!-- Category pills -->
      <div class="bw-cats">
        {#each discoveredCategories as cat}
          {@const isActive = selectedCategory === cat.id}
          <button
            class="cat-pill"
            class:active={isActive}
            style="--pill-color: {cat.color}; {isActive ? `border-color: ${cat.color}; background: ${cat.color}15; color: ${cat.color}` : ''}"
            on:click={() => selectedCategory = cat.id}
          >
            <span class="cat-icon">{cat.icon}</span>
            <span class="cat-name">{cat.name}</span>
            {#if cat.id !== 'all'}
              <span class="cat-count">{documents.filter(d => d.category === cat.id).length}</span>
            {/if}
          </button>
        {/each}
      </div>

      <!-- Document grid -->
      <div class="bw-body">
        {#if loading}
          <div class="bw-loading">
            <div class="spinner"></div>
            <span>Loading documents...</span>
          </div>
        {:else if filteredDocs.length === 0}
          <div class="bw-empty">
            <span class="bw-empty-icon">🔍</span>
            <p>No documents match your search</p>
          </div>
        {:else}
          {#each Object.entries(groupedDocs) as [category, docs]}
            {@const cc = catColor(category)}
            <div class="cat-group">
              <div class="cat-header">
                <div class="cat-header-line" style="background: {cc}"></div>
                <span class="cat-header-icon" style="color: {cc}">{catIcon(category)}</span>
                <span class="cat-header-name">{category}</span>
                <span class="cat-header-count" style="color: {cc}">{docs.length}</span>
              </div>
              <div class="doc-grid">
                {#each docs as doc}
                  <button class="doc-card" on:click={() => selectDoc(doc)} style="--card-color: {cc}">
                    <div class="dc-accent" style="background: linear-gradient(180deg, {cc}, {cc}40)"></div>
                    <div class="dc-body">
                      <span class="dc-icon" style="background: {cc}18; color: {cc}">{catIcon(doc.category)}</span>
                      <div class="dc-info">
                        <span class="dc-name">{humanName(doc.name)}</span>
                        <div class="dc-meta">
                          <span class="dc-size">{formatFileSize(doc.size)}</span>
                          <span class="dc-sep">&middot;</span>
                          <span class="dc-time">{readingTime(doc.size)}</span>
                        </div>
                      </div>
                    </div>
                  </button>
                {/each}
              </div>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  {:else}
    <!-- ════════════════ READER ════════════════ -->
    <div class="reader">
      <div class="rd-header">
        <button class="rd-back" on:click={closeDoc}>
          <svg viewBox="0 0 20 20" fill="currentColor" class="rd-back-icon">
            <path fill-rule="evenodd" d="M9.707 16.707a1 1 0 01-1.414 0l-6-6a1 1 0 010-1.414l6-6a1 1 0 011.414 1.414L5.414 9H17a1 1 0 110 2H5.414l4.293 4.293a1 1 0 010 1.414z" clip-rule="evenodd"/>
          </svg>
          <span>Documents</span>
        </button>
        <div class="rd-title">
          <span class="rd-title-icon" style="color: {accentColor}">{catIcon(selectedDoc.category)}</span>
          <span class="rd-title-text">{humanName(selectedDoc.name)}</span>
        </div>
        <span class="rd-badge" style="background: {accentColor}18; color: {accentColor}; border-color: {accentColor}30">
          {selectedDoc.category}
        </span>
        <span class="rd-meta">{formatFileSize(selectedDoc.size)} &middot; {readingTime(selectedDoc.size)}</span>
      </div>

      {#if reading}
        <div class="rd-loading">
          <div class="spinner" style="border-top-color: {accentColor}"></div>
        </div>
      {:else}
        <div class="rd-content" style="--accent: {accentColor}; --accent-bg: {accentColor}18; --accent-border: {accentColor}30; --accent-glow: {accentColor}08">
          {@html renderedContent}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  /* ═══════════════════════════════════════════════════════════════════════
     ROOT
     ═══════════════════════════════════════════════════════════════════════ */

  .dv {
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--bg-primary, #08080c);
    color: var(--text-secondary, #ccc);
  }

  .browser, .reader {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     BROWSER: HEADER
     ═══════════════════════════════════════════════════════════════════════ */

  .bw-header {
    padding: 28px 32px 16px;
    border-bottom: 1px solid rgba(255,255,255,0.04);
    flex-shrink: 0;
    position: relative;
  }

  .bw-hero {
    position: relative;
    margin-bottom: 16px;
  }

  .bw-glow {
    position: absolute;
    top: -40px;
    left: 50%;
    transform: translateX(-50%);
    width: 500px;
    height: 180px;
    pointer-events: none;
  }

  .bw-title {
    margin: 0;
    font-size: 28px;
    font-weight: 800;
    letter-spacing: -0.5px;
    background: linear-gradient(135deg, #fff 0%, #94a3b8 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    position: relative;
  }

  .bw-subtitle {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--text-disabled, #666);
    position: relative;
  }

  .bw-search-wrap {
    position: relative;
  }

  .bw-search-icon {
    position: absolute;
    left: 12px;
    top: 50%;
    transform: translateY(-50%);
    width: 16px;
    height: 16px;
    color: var(--text-disabled, #666);
    pointer-events: none;
  }

  .bw-search {
    width: 100%;
    max-width: 400px;
    background: rgba(255,255,255,0.03);
    border: 1px solid rgba(255,255,255,0.06);
    border-radius: 8px;
    padding: 10px 14px 10px 36px;
    color: #fff;
    font-size: 14px;
    font-family: inherit;
    transition: all 0.2s;
  }

  .bw-search:focus {
    outline: none;
    border-color: var(--accent);
    background: rgba(255,255,255,0.04);
    box-shadow: 0 0 0 3px var(--accent-bg);
  }

  .bw-search::placeholder {
    color: var(--text-disabled, #666);
  }

  /* ═══════════════════════════════════════════════════════════════════════
     BROWSER: CATEGORY PILLS
     ═══════════════════════════════════════════════════════════════════════ */

  .bw-cats {
    display: flex;
    gap: 6px;
    padding: 12px 32px;
    border-bottom: 1px solid rgba(255,255,255,0.04);
    overflow-x: auto;
    flex-shrink: 0;
    scrollbar-width: none;
  }

  .bw-cats::-webkit-scrollbar { display: none; }

  .cat-pill {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 14px;
    background: rgba(255,255,255,0.03);
    border: 1px solid rgba(255,255,255,0.06);
    border-radius: 20px;
    color: var(--text-muted, #888);
    font-size: 12px;
    font-family: inherit;
    cursor: pointer;
    white-space: nowrap;
    transition: all 0.2s;
  }

  .cat-pill:hover {
    background: rgba(255,255,255,0.06);
    border-color: rgba(255,255,255,0.1);
    color: var(--text-secondary, #ccc);
  }

  .cat-pill.active {
    font-weight: 600;
  }

  .cat-icon { font-size: 13px; }

  .cat-count {
    font-size: 10px;
    font-weight: 700;
    background: rgba(255,255,255,0.06);
    padding: 1px 6px;
    border-radius: 8px;
    font-family: 'SF Mono', 'Fira Code', monospace;
  }

  .cat-pill.active .cat-count {
    background: var(--pill-color, #94a3b8);
    color: #000;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     BROWSER: DOCUMENT GRID
     ═══════════════════════════════════════════════════════════════════════ */

  .bw-body {
    flex: 1;
    overflow-y: auto;
    padding: 24px 32px 48px;
    scroll-behavior: smooth;
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.06) transparent;
  }

  .bw-body::-webkit-scrollbar { width: 6px; }
  .bw-body::-webkit-scrollbar-track { background: transparent; }
  .bw-body::-webkit-scrollbar-thumb { background: rgba(255,255,255,0.06); border-radius: 3px; }

  .bw-loading, .bw-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    min-height: 200px;
    color: var(--text-disabled, #666);
    font-size: 14px;
  }

  .bw-empty-icon { font-size: 36px; opacity: 0.5; }

  .cat-group {
    margin-bottom: 32px;
  }

  .cat-header {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 14px;
  }

  .cat-header-line {
    width: 3px;
    height: 18px;
    border-radius: 2px;
    flex-shrink: 0;
  }

  .cat-header-icon {
    font-size: 15px;
    flex-shrink: 0;
  }

  .cat-header-name {
    font-size: 14px;
    font-weight: 700;
    color: #fff;
    letter-spacing: -0.2px;
  }

  .cat-header-count {
    font-size: 11px;
    font-weight: 700;
    font-family: 'SF Mono', 'Fira Code', monospace;
    opacity: 0.7;
  }

  .doc-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 10px;
  }

  .doc-card {
    display: flex;
    align-items: stretch;
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid rgba(255,255,255,0.04);
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
    overflow: hidden;
    text-align: left;
    color: inherit;
    font-family: inherit;
    padding: 0;
  }

  .doc-card:hover {
    border-color: var(--card-color, #94a3b8);
    transform: translateY(-1px);
    box-shadow: 0 4px 16px rgba(0,0,0,0.3), 0 0 0 1px var(--card-color, #94a3b8);
  }

  .dc-accent {
    width: 4px;
    flex-shrink: 0;
    border-radius: 8px 0 0 8px;
  }

  .dc-body {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 16px;
    flex: 1;
    min-width: 0;
  }

  .dc-icon {
    width: 36px;
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 8px;
    font-size: 16px;
    flex-shrink: 0;
  }

  .dc-info {
    flex: 1;
    min-width: 0;
  }

  .dc-name {
    display: block;
    font-size: 13px;
    font-weight: 600;
    color: #fff;
    line-height: 1.3;
    margin-bottom: 3px;
  }

  .dc-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-disabled, #666);
  }

  .dc-sep { opacity: 0.4; }

  /* ═══════════════════════════════════════════════════════════════════════
     READER: HEADER
     ═══════════════════════════════════════════════════════════════════════ */

  .rd-header {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 12px 24px;
    border-bottom: 1px solid rgba(255,255,255,0.04);
    background: var(--bg-secondary, #0d0d12);
    flex-shrink: 0;
  }

  .rd-back {
    display: flex;
    align-items: center;
    gap: 6px;
    background: none;
    border: 1px solid rgba(255,255,255,0.08);
    border-radius: 6px;
    padding: 6px 12px;
    color: var(--text-muted, #888);
    cursor: pointer;
    font-size: 12px;
    font-family: inherit;
    transition: all 0.2s;
    flex-shrink: 0;
  }

  .rd-back:hover {
    color: #fff;
    border-color: var(--accent);
    background: var(--accent-bg);
  }

  .rd-back-icon {
    width: 14px;
    height: 14px;
  }

  .rd-title {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 0;
  }

  .rd-title-icon { font-size: 18px; flex-shrink: 0; }

  .rd-title-text {
    font-size: 15px;
    font-weight: 700;
    color: #fff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .rd-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 4px 10px;
    border-radius: 12px;
    border: 1px solid;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .rd-meta {
    font-size: 11px;
    color: var(--text-disabled, #666);
    white-space: nowrap;
    flex-shrink: 0;
    font-family: 'SF Mono', 'Fira Code', monospace;
  }

  .rd-loading {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     READER: RENDERED MARKDOWN
     ═══════════════════════════════════════════════════════════════════════ */

  .rd-content {
    flex: 1;
    overflow-y: auto;
    padding: 40px 48px 80px;
    max-width: 860px;
    margin: 0 auto;
    width: 100%;
    font-size: 15px;
    line-height: 1.75;
    color: #d1d5db;
    scroll-behavior: smooth;
    scrollbar-width: thin;
    scrollbar-color: rgba(255,255,255,0.06) transparent;
  }

  .rd-content::-webkit-scrollbar { width: 6px; }
  .rd-content::-webkit-scrollbar-track { background: transparent; }
  .rd-content::-webkit-scrollbar-thumb { background: rgba(255,255,255,0.06); border-radius: 3px; }

  /* ── Headings ── */
  .rd-content :global(h1) {
    font-size: 30px;
    font-weight: 800;
    letter-spacing: -0.5px;
    margin: 0 0 24px;
    padding-bottom: 16px;
    border-bottom: 2px solid var(--accent-border);
    color: #fff;
    line-height: 1.2;
  }

  .rd-content :global(h2) {
    font-size: 22px;
    font-weight: 700;
    color: #fff;
    margin: 40px 0 16px;
    padding-left: 14px;
    border-left: 3px solid var(--accent);
    line-height: 1.3;
  }

  .rd-content :global(h3) {
    font-size: 17px;
    font-weight: 600;
    color: #e5e7eb;
    margin: 32px 0 12px;
    line-height: 1.3;
  }

  .rd-content :global(h4) {
    font-size: 14px;
    font-weight: 700;
    color: var(--accent);
    margin: 24px 0 8px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  /* ── Paragraphs & text ── */
  .rd-content :global(p) {
    margin: 0 0 16px;
  }

  .rd-content :global(strong) {
    color: #fff;
    font-weight: 600;
  }

  .rd-content :global(em) {
    color: #e5e7eb;
    font-style: italic;
  }

  .rd-content :global(a) {
    color: var(--accent);
    text-decoration: none;
    border-bottom: 1px solid var(--accent-border);
    transition: all 0.15s;
  }

  .rd-content :global(a:hover) {
    border-bottom-color: var(--accent);
  }

  .rd-content :global(hr) {
    border: none;
    height: 1px;
    background: linear-gradient(90deg, transparent, var(--accent-border), transparent);
    margin: 32px 0;
  }

  /* ── Code ── */
  .rd-content :global(code) {
    background: rgba(255,255,255,0.06);
    padding: 2px 7px;
    border-radius: 4px;
    font-family: 'SF Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 0.88em;
    color: #e5e7eb;
    border: 1px solid rgba(255,255,255,0.04);
  }

  .rd-content :global(pre) {
    background: #0a0a10;
    border: 1px solid rgba(255,255,255,0.06);
    border-left: 3px solid var(--accent);
    border-radius: 8px;
    padding: 20px 24px;
    overflow-x: auto;
    margin: 20px 0;
    font-size: 13px;
    line-height: 1.6;
  }

  .rd-content :global(pre code) {
    background: none;
    padding: 0;
    border: none;
    border-radius: 0;
    font-size: inherit;
    color: #d1d5db;
  }

  /* ── Tables ── */
  .rd-content :global(table) {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    margin: 20px 0;
    border-radius: 8px;
    overflow: hidden;
    border: 1px solid rgba(255,255,255,0.06);
  }

  .rd-content :global(thead) {
    background: var(--accent-glow);
  }

  .rd-content :global(th) {
    padding: 10px 14px;
    text-align: left;
    font-size: 12px;
    font-weight: 700;
    color: var(--accent);
    text-transform: uppercase;
    letter-spacing: 0.3px;
    border-bottom: 1px solid var(--accent-border);
  }

  .rd-content :global(td) {
    padding: 10px 14px;
    border-bottom: 1px solid rgba(255,255,255,0.03);
    font-size: 14px;
  }

  .rd-content :global(tr:last-child td) {
    border-bottom: none;
  }

  .rd-content :global(tbody tr:hover) {
    background: rgba(255,255,255,0.02);
  }

  /* ── Lists ── */
  .rd-content :global(ul),
  .rd-content :global(ol) {
    margin: 12px 0 16px;
    padding-left: 24px;
  }

  .rd-content :global(li) {
    margin: 6px 0;
    line-height: 1.65;
  }

  .rd-content :global(li::marker) {
    color: var(--accent);
  }

  .rd-content :global(ul ul),
  .rd-content :global(ol ol),
  .rd-content :global(ul ol),
  .rd-content :global(ol ul) {
    margin: 4px 0;
  }

  /* ── Blockquotes ── */
  .rd-content :global(blockquote) {
    margin: 20px 0;
    padding: 16px 20px;
    border-left: 3px solid var(--accent);
    background: var(--accent-glow);
    border-radius: 0 8px 8px 0;
    font-style: italic;
    color: #e5e7eb;
  }

  .rd-content :global(blockquote p) {
    margin: 0;
  }

  .rd-content :global(blockquote p + p) {
    margin-top: 8px;
  }

  /* ── Images ── */
  .rd-content :global(img) {
    max-width: 100%;
    border-radius: 8px;
    border: 1px solid rgba(255,255,255,0.06);
    margin: 16px 0;
  }

  /* ═══════════════════════════════════════════════════════════════════════
     SPINNER
     ═══════════════════════════════════════════════════════════════════════ */

  .spinner {
    width: 24px;
    height: 24px;
    border: 2px solid rgba(255,255,255,0.1);
    border-top-color: var(--accent, #94a3b8);
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }
</style>
