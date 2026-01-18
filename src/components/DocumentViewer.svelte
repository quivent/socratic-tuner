<script>
  /**
   * DocumentViewer - Research documentation browser
   *
   * Features:
   * - Browse research documents by category
   * - Markdown rendering
   * - Quick access to V7 experiment designs
   * - Search functionality
   */

  import { onMount } from 'svelte';
  import { listResearchDocs, readDocument } from '../lib/api.js';
  import { marked } from 'marked';

  let documents = [];
  let selectedDoc = null;
  let docContent = '';
  let searchQuery = '';
  let selectedCategory = 'all';

  // Categories with icons
  const categories = [
    { id: 'all', name: 'All', icon: '📚' },
    { id: 'V7 Experiments', name: 'V7 Experiments', icon: '🧪' },
    { id: 'Neuroscience', name: 'Neuroscience', icon: '🧠' },
    { id: 'Identity Research', name: 'Identity', icon: '🪞' },
    { id: 'Research', name: 'Other', icon: '📄' }
  ];

  onMount(async () => {
    documents = await listResearchDocs();
  });

  async function selectDoc(doc) {
    selectedDoc = doc;
    docContent = await readDocument(doc.path);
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

  $: groupedDocs = filteredDocs.reduce((groups, doc) => {
    const cat = doc.category;
    if (!groups[cat]) groups[cat] = [];
    groups[cat].push(doc);
    return groups;
  }, {});

  $: renderedContent = docContent ? marked(docContent) : '';

  function formatFileSize(bytes) {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }
</script>

<div class="document-viewer">
  {#if !selectedDoc}
    <div class="browser">
      <div class="header">
        <h3>Research Documents</h3>
        <div class="search">
          <input
            type="text"
            bind:value={searchQuery}
            placeholder="Search documents..."
          />
        </div>
      </div>

      <div class="categories">
        {#each categories as cat}
          <button
            class:active={selectedCategory === cat.id}
            on:click={() => selectedCategory = cat.id}
          >
            <span class="icon">{cat.icon}</span>
            <span class="name">{cat.name}</span>
          </button>
        {/each}
      </div>

      <div class="documents-list">
        {#each Object.entries(groupedDocs) as [category, docs]}
          <div class="category-group">
            <h4>{category}</h4>
            <div class="docs">
              {#each docs as doc}
                <div class="doc-item" on:click={() => selectDoc(doc)}>
                  <div class="doc-icon">
                    {doc.name.startsWith('V7_') ? '🧪' :
                     doc.name.includes('THERMAL') ? '🔥' :
                     doc.name.includes('IDENTITY') ? '🪞' :
                     doc.name.includes('ENCODING') ? '💾' : '📄'}
                  </div>
                  <div class="doc-info">
                    <span class="doc-name">{doc.name.replace('.md', '')}</span>
                    <span class="doc-size">{formatFileSize(doc.size)}</span>
                  </div>
                </div>
              {/each}
            </div>
          </div>
        {/each}

        {#if filteredDocs.length === 0}
          <div class="empty-state">
            <span class="icon">🔍</span>
            <p>No documents found</p>
          </div>
        {/if}
      </div>
    </div>
  {:else}
    <div class="reader">
      <div class="reader-header">
        <button class="back-btn" on:click={closeDoc}>
          Back to Documents
        </button>
        <div class="doc-title">
          <span class="icon">📄</span>
          <span class="name">{selectedDoc.name}</span>
        </div>
        <span class="category-badge">{selectedDoc.category}</span>
      </div>

      <div class="content">
        {@html renderedContent}
      </div>
    </div>
  {/if}
</div>

<style>
  .document-viewer {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .browser, .reader {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .header {
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  h3 {
    margin: 0;
    font-size: 14px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .search input {
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    padding: 6px 12px;
    color: #fff;
    font-size: 13px;
    width: 200px;
  }

  .search input:focus {
    outline: none;
    border-color: #4a9;
  }

  .categories {
    display: flex;
    gap: 8px;
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
    overflow-x: auto;
  }

  .categories button {
    display: flex;
    align-items: center;
    gap: 6px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    padding: 6px 12px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
  }

  .categories button.active {
    background: #2a2a3a;
    color: #fff;
    border-color: #4a9;
  }

  .documents-list {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .category-group {
    margin-bottom: 24px;
  }

  .category-group h4 {
    margin: 0 0 12px;
    font-size: 12px;
    color: #666;
    text-transform: uppercase;
    letter-spacing: 1px;
  }

  .docs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 12px;
  }

  .doc-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: rgba(255, 255, 255, 0.02);
    border: 1px solid #1a1a24;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .doc-item:hover {
    background: rgba(255, 255, 255, 0.04);
    border-color: #333;
  }

  .doc-icon {
    font-size: 24px;
  }

  .doc-info {
    flex: 1;
    min-width: 0;
  }

  .doc-name {
    display: block;
    color: #ccc;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .doc-size {
    display: block;
    color: #666;
    font-size: 11px;
    margin-top: 2px;
  }

  .empty-state {
    text-align: center;
    padding: 40px;
    color: #666;
  }

  .empty-state .icon {
    font-size: 32px;
    display: block;
    margin-bottom: 12px;
  }

  /* Reader styles */
  .reader-header {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
  }

  .back-btn {
    background: none;
    border: none;
    color: #4a9;
    cursor: pointer;
    font-size: 13px;
    padding: 0;
  }

  .back-btn:hover {
    text-decoration: underline;
  }

  .doc-title {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
  }

  .doc-title .icon {
    font-size: 18px;
  }

  .doc-title .name {
    font-size: 14px;
    color: #fff;
    font-weight: bold;
  }

  .category-badge {
    font-size: 10px;
    padding: 4px 8px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 4px;
    color: #888;
  }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: 24px;
    color: #ccc;
    font-size: 14px;
    line-height: 1.7;
  }

  /* Markdown content styling */
  .content :global(h1) {
    font-size: 24px;
    color: #fff;
    margin: 0 0 16px;
    padding-bottom: 8px;
    border-bottom: 1px solid #1a1a24;
  }

  .content :global(h2) {
    font-size: 18px;
    color: #fff;
    margin: 24px 0 12px;
  }

  .content :global(h3) {
    font-size: 15px;
    color: #ccc;
    margin: 20px 0 8px;
  }

  .content :global(p) {
    margin: 0 0 12px;
  }

  .content :global(code) {
    background: rgba(255, 255, 255, 0.05);
    padding: 2px 6px;
    border-radius: 3px;
    font-family: 'SF Mono', Monaco, monospace;
    font-size: 13px;
  }

  .content :global(pre) {
    background: #0a0a0f;
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 16px;
    overflow-x: auto;
    margin: 16px 0;
  }

  .content :global(pre code) {
    background: none;
    padding: 0;
  }

  .content :global(table) {
    width: 100%;
    border-collapse: collapse;
    margin: 16px 0;
  }

  .content :global(th),
  .content :global(td) {
    padding: 8px 12px;
    border: 1px solid #1a1a24;
    text-align: left;
  }

  .content :global(th) {
    background: rgba(255, 255, 255, 0.02);
    font-weight: bold;
  }

  .content :global(ul),
  .content :global(ol) {
    margin: 12px 0;
    padding-left: 24px;
  }

  .content :global(li) {
    margin: 4px 0;
  }

  .content :global(blockquote) {
    margin: 16px 0;
    padding: 12px 16px;
    border-left: 3px solid #4a9;
    background: rgba(74, 153, 153, 0.1);
  }
</style>
