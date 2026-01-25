<script>
  /**
   * Learning Discourses - Educational conversations about transformer mechanics
   * Builds understanding incrementally through structured lessons
   */

  import { writable } from 'svelte/store';
  import { lessons } from '$lib/lessons/index.js';

  // Lesson state management
  let currentLesson = writable(0);
  let expandedLessons = writable(new Set([0])); // First lesson expanded by default
  let searchQuery = '';

  // Filter lessons based on search
  $: filteredLessons = lessons.filter(lesson => {
    if (!searchQuery) return true;
    const query = searchQuery.toLowerCase();
    return (
      lesson.title.toLowerCase().includes(query) ||
      lesson.summary.toLowerCase().includes(query) ||
      lesson.sections.some(s =>
        s.heading?.toLowerCase().includes(query) ||
        s.content?.toLowerCase().includes(query)
      )
    );
  });

  function toggleLesson(id) {
    expandedLessons.update(set => {
      const newSet = new Set(set);
      if (newSet.has(id)) {
        newSet.delete(id);
      } else {
        newSet.add(id);
      }
      return newSet;
    });
  }

  function expandAll() {
    expandedLessons.set(new Set(lessons.map(l => l.id)));
  }

  function collapseAll() {
    expandedLessons.set(new Set());
  }
</script>

<div class="discourses">
  <header class="header">
    <div class="header-top">
      <div class="title-section">
        <h2>Learning Discourses</h2>
        <p class="subtitle">Understanding Transformer Mechanics</p>
      </div>
      <div class="controls">
        <button class="control-btn" on:click={expandAll}>Expand All</button>
        <button class="control-btn" on:click={collapseAll}>Collapse All</button>
      </div>
    </div>

    <div class="search-bar">
      <span class="search-icon">🔍</span>
      <input
        type="text"
        placeholder="Search lessons..."
        bind:value={searchQuery}
        class="search-input"
      />
    </div>
  </header>

  <div class="lessons-container">
    {#each filteredLessons as lesson (lesson.id)}
      <div class="lesson" class:expanded={$expandedLessons.has(lesson.id)}>
        <button
          class="lesson-header"
          on:click={() => toggleLesson(lesson.id)}
        >
          <div class="lesson-number">
            <span class="number">{lesson.id + 1}</span>
          </div>
          <div class="lesson-info">
            <h3 class="lesson-title">{lesson.title}</h3>
            <p class="lesson-summary">{lesson.summary}</p>
          </div>
          <span class="expand-icon">
            {$expandedLessons.has(lesson.id) ? '▼' : '▶'}
          </span>
        </button>

        {#if $expandedLessons.has(lesson.id)}
          <div class="lesson-content">
            {#if lesson.diagram}
              <div class="diagram-section">
                <h4>Visual Overview</h4>
                <pre class="diagram">{lesson.diagram}</pre>
              </div>
            {/if}

            {#each lesson.sections as section}
              <div class="content-section">
                <h4 class="section-heading">{section.heading}</h4>
                {#if section.content}
                  <div class="section-content">
                    {#each section.content.split('\n\n') as paragraph}
                      {#if paragraph.trim()}
                        <p>{@html paragraph.replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>')}</p>
                      {/if}
                    {/each}
                  </div>
                {/if}
                {#if section.code}
                  <pre class="code-block">{section.code}</pre>
                {/if}
              </div>
            {/each}

            <!-- Navigation -->
            <div class="lesson-nav">
              {#if lesson.id > 0}
                <button
                  class="nav-btn prev"
                  on:click={() => {
                    currentLesson.set(lesson.id - 1);
                    toggleLesson(lesson.id);
                    toggleLesson(lesson.id - 1);
                  }}
                >
                  ← Previous: {lessons[lesson.id - 1].title}
                </button>
              {/if}
              {#if lesson.id < lessons.length - 1}
                <button
                  class="nav-btn next"
                  on:click={() => {
                    currentLesson.set(lesson.id + 1);
                    toggleLesson(lesson.id);
                    toggleLesson(lesson.id + 1);
                  }}
                >
                  Next: {lessons[lesson.id + 1].title} →
                </button>
              {/if}
            </div>
          </div>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .discourses {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: #08080c;
  }

  .header {
    padding: 20px;
    border-bottom: 1px solid #1a1a24;
    background: #0a0a0f;
  }

  .header-top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 16px;
  }

  .title-section h2 {
    margin: 0 0 8px 0;
    color: #fff;
    font-size: 24px;
  }

  .subtitle {
    margin: 0;
    color: #888;
    font-size: 14px;
  }

  .controls {
    display: flex;
    gap: 8px;
  }

  .control-btn {
    padding: 6px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    cursor: pointer;
    font-size: 12px;
    transition: all 0.2s;
  }

  .control-btn:hover {
    background: #222;
    color: #ccc;
  }

  .search-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 8px 12px;
  }

  .search-icon {
    font-size: 16px;
    color: #666;
  }

  .search-input {
    flex: 1;
    background: none;
    border: none;
    color: #ccc;
    font-size: 14px;
    outline: none;
  }

  .search-input::placeholder {
    color: #666;
  }

  .lessons-container {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .lesson {
    margin-bottom: 12px;
    background: #0a0a0f;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    overflow: hidden;
    transition: all 0.2s;
  }

  .lesson.expanded {
    border-color: #4a9;
  }

  .lesson-header {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 16px;
    background: none;
    border: none;
    cursor: pointer;
    text-align: left;
    transition: background 0.2s;
  }

  .lesson-header:hover {
    background: rgba(74, 153, 153, 0.05);
  }

  .lesson-number {
    flex-shrink: 0;
  }

  .lesson-number .number {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    background: #1a1a24;
    border-radius: 50%;
    color: #888;
    font-weight: bold;
    font-size: 16px;
  }

  .lesson.expanded .lesson-number .number {
    background: #4a9;
    color: #000;
  }

  .lesson-info {
    flex: 1;
  }

  .lesson-title {
    margin: 0 0 4px 0;
    color: #fff;
    font-size: 16px;
    font-weight: 600;
  }

  .lesson-summary {
    margin: 0;
    color: #888;
    font-size: 13px;
  }

  .expand-icon {
    color: #666;
    font-size: 12px;
  }

  .lesson-content {
    padding: 0 16px 16px 16px;
    border-top: 1px solid #1a1a24;
  }

  .diagram-section {
    margin: 16px 0 24px 0;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 16px;
  }

  .diagram-section h4 {
    margin: 0 0 12px 0;
    color: #4a9;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .diagram {
    margin: 0;
    font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
    font-size: 11px;
    line-height: 1.4;
    color: #4a9;
    white-space: pre;
    overflow-x: auto;
  }

  .content-section {
    margin-bottom: 24px;
  }

  .section-heading {
    margin: 0 0 12px 0;
    color: #4a9;
    font-size: 14px;
    font-weight: 600;
  }

  .section-content {
    color: #ccc;
    font-size: 14px;
    line-height: 1.7;
  }

  .section-content p {
    margin: 0 0 12px 0;
  }

  .section-content p:last-child {
    margin-bottom: 0;
  }

  .section-content :global(strong) {
    color: #fff;
    font-weight: 600;
  }

  .code-block {
    margin: 12px 0 0 0;
    padding: 12px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 4px;
    font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
    font-size: 12px;
    line-height: 1.5;
    color: #8b9;
    overflow-x: auto;
  }

  .lesson-nav {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .nav-btn {
    padding: 10px 16px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    cursor: pointer;
    font-size: 13px;
    transition: all 0.2s;
  }

  .nav-btn:hover {
    background: #222;
    color: #ccc;
    border-color: #4a9;
  }

  .nav-btn.next {
    margin-left: auto;
  }

  /* Scrollbar styling */
  .lessons-container::-webkit-scrollbar {
    width: 8px;
  }

  .lessons-container::-webkit-scrollbar-track {
    background: #0a0a0f;
  }

  .lessons-container::-webkit-scrollbar-thumb {
    background: #1a1a24;
    border-radius: 4px;
  }

  .lessons-container::-webkit-scrollbar-thumb:hover {
    background: #333;
  }
</style>
