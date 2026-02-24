<script>
  /**
   * Encyclopedia - Educational content with visual diagrams
   * Explains transformer architecture, attention, KV cache, etc.
   */

  import { DIAGRAMS, CONCEPTS, LEARNING_PATH, getDiagram, getConcept } from '../lib/education.js';

  let selectedConcept = 'layers';
  let showDiagram = true;

  $: concept = getConcept(selectedConcept);
  $: diagram = concept?.diagram ? getDiagram(concept.diagram) : '';
</script>

<div class="encyclopedia">
  <header class="header">
    <h2>Transformer Encyclopedia</h2>
    <p class="subtitle">Understanding the architecture behind Socratic finetuning</p>
  </header>

  <div class="content-layout">
    <!-- Sidebar with concept list -->
    <aside class="concept-list">
      <h3>Learning Path</h3>
      <nav>
        {#each LEARNING_PATH as item, i}
          <button
            class="concept-btn"
            class:active={selectedConcept === item.concept}
            on:click={() => selectedConcept = item.concept}
          >
            <span class="num">{i + 1}</span>
            <div class="concept-info">
              <span class="concept-name">{CONCEPTS[item.concept]?.name}</span>
              <span class="concept-reason">{item.reason}</span>
            </div>
          </button>
        {/each}
      </nav>

      <div class="quick-links">
        <h4>All Diagrams</h4>
        {#each Object.keys(DIAGRAMS) as diagramName}
          <button
            class="diagram-link"
            on:click={() => {
              // Find concept with this diagram
              for (const [key, c] of Object.entries(CONCEPTS)) {
                if (c.diagram === diagramName) {
                  selectedConcept = key;
                  break;
                }
              }
            }}
          >
            {diagramName.replace(/_/g, ' ')}
          </button>
        {/each}
      </div>
    </aside>

    <!-- Main content area -->
    <main class="concept-content">
      {#if concept}
        <div class="concept-header">
          <h3>{concept.name}</h3>
          <p class="short-desc">{concept.shortDescription}</p>
        </div>

        <!-- Diagram toggle -->
        {#if diagram}
          <div class="diagram-section">
            <div class="diagram-header">
              <h4>Visual Diagram</h4>
              <button class="toggle-btn" on:click={() => showDiagram = !showDiagram}>
                {showDiagram ? 'Hide' : 'Show'}
              </button>
            </div>

            {#if showDiagram}
              <div class="diagram-container">
                {#if diagram.trim().startsWith('<svg')}
                  <div class="diagram-svg">{@html diagram}</div>
                {:else}
                  <pre class="diagram">{diagram}</pre>
                {/if}
              </div>
            {/if}
          </div>
        {/if}

        <!-- Full explanation -->
        <div class="explanation">
          <h4>Detailed Explanation</h4>
          <div class="explanation-text">
            {#each concept.fullDescription.trim().split('\n\n') as paragraph}
              <p>{paragraph}</p>
            {/each}
          </div>
        </div>

        <!-- Navigation -->
        <div class="navigation">
          {#each LEARNING_PATH as item, i}
            {#if item.concept === selectedConcept}
              <div class="nav-buttons">
                {#if i > 0}
                  <button
                    class="nav-btn prev"
                    on:click={() => selectedConcept = LEARNING_PATH[i - 1].concept}
                  >
                    Previous: {CONCEPTS[LEARNING_PATH[i - 1].concept]?.name}
                  </button>
                {/if}
                {#if i < LEARNING_PATH.length - 1}
                  <button
                    class="nav-btn next"
                    on:click={() => selectedConcept = LEARNING_PATH[i + 1].concept}
                  >
                    Next: {CONCEPTS[LEARNING_PATH[i + 1].concept]?.name}
                  </button>
                {/if}
              </div>
            {/if}
          {/each}
        </div>
      {/if}
    </main>
  </div>
</div>

<style>
  .encyclopedia {
    height: 100%;
    display: flex;
    flex-direction: column;
  }

  .header {
    padding: 20px;
    border-bottom: 1px solid #1a1a24;
  }

  .header h2 {
    margin: 0 0 8px 0;
    color: #fff;
  }

  .subtitle {
    margin: 0;
    color: #888;
    font-size: 14px;
  }

  .content-layout {
    display: flex;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  /* Sidebar */
  .concept-list {
    width: 280px;
    border-right: 1px solid #1a1a24;
    padding: 16px;
    overflow-y: auto;
    background: #0a0a0f;
  }

  .concept-list h3 {
    margin: 0 0 12px 0;
    color: #4a9;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .concept-list nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .concept-btn {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 10px;
    background: none;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
    transition: all 0.2s;
  }

  .concept-btn:hover {
    background: rgba(74, 153, 153, 0.1);
  }

  .concept-btn.active {
    background: rgba(74, 153, 153, 0.2);
  }

  .concept-btn .num {
    width: 24px;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #1a1a24;
    border-radius: 50%;
    font-size: 12px;
    color: #888;
    flex-shrink: 0;
  }

  .concept-btn.active .num {
    background: #4a9;
    color: #000;
  }

  .concept-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .concept-name {
    font-size: 13px;
    color: #ccc;
  }

  .concept-btn.active .concept-name {
    color: #fff;
  }

  .concept-reason {
    font-size: 11px;
    color: #666;
  }

  .quick-links {
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .quick-links h4 {
    margin: 0 0 8px 0;
    font-size: 11px;
    color: #666;
    text-transform: uppercase;
  }

  .diagram-link {
    display: block;
    width: 100%;
    padding: 6px 8px;
    background: none;
    border: none;
    border-radius: 4px;
    cursor: pointer;
    text-align: left;
    font-size: 12px;
    color: #888;
    text-transform: capitalize;
  }

  .diagram-link:hover {
    background: rgba(255, 255, 255, 0.05);
    color: #ccc;
  }

  /* Main content */
  .concept-content {
    flex: 1;
    padding: 24px;
    overflow-y: auto;
  }

  .concept-header {
    margin-bottom: 24px;
  }

  .concept-header h3 {
    margin: 0 0 8px 0;
    color: #fff;
    font-size: 24px;
  }

  .short-desc {
    margin: 0;
    color: #888;
    font-size: 16px;
  }

  /* Diagram section */
  .diagram-section {
    margin-bottom: 24px;
    background: #0a0a0f;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    overflow: hidden;
  }

  .diagram-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    background: #0d0d12;
    border-bottom: 1px solid #1a1a24;
  }

  .diagram-header h4 {
    margin: 0;
    color: #4a9;
    font-size: 12px;
    text-transform: uppercase;
  }

  .toggle-btn {
    padding: 4px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    cursor: pointer;
    font-size: 11px;
  }

  .diagram-container {
    padding: 16px;
    overflow-x: auto;
  }

  .diagram-svg {
    display: flex;
    justify-content: center;
    padding: 8px 0;
  }
  .diagram-svg :global(svg) {
    max-width: 100%;
    height: auto;
  }

  .diagram {
    margin: 0;
    font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
    font-size: 11px;
    line-height: 1.4;
    color: #4a9;
    white-space: pre;
  }

  /* Explanation */
  .explanation {
    background: #0a0a0f;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 20px;
    margin-bottom: 24px;
  }

  .explanation h4 {
    margin: 0 0 16px 0;
    color: #4a9;
    font-size: 12px;
    text-transform: uppercase;
  }

  .explanation-text {
    color: #ccc;
    font-size: 14px;
    line-height: 1.7;
  }

  .explanation-text p {
    margin: 0 0 16px 0;
  }

  .explanation-text p:last-child {
    margin-bottom: 0;
  }

  /* Navigation */
  .navigation {
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .nav-buttons {
    display: flex;
    justify-content: space-between;
    gap: 16px;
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
  }

  .nav-btn.next {
    margin-left: auto;
  }
</style>
