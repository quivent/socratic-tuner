<script>
  /**
   * PromptLibrary - Curated prompts for Socratic dialogue
   * Organized by neurotransmitter response type
   */

  import { createEventDispatcher } from 'svelte';
  import { NEUROTRANSMITTERS } from '../lib/neurotransmitters.js';

  const dispatch = createEventDispatcher();

  // Prompts organized by intended signal response
  const PROMPT_LIBRARY = {
    dopamine: {
      name: 'Insight Triggers',
      description: 'Prompts designed to elicit breakthrough moments',
      color: NEUROTRANSMITTERS.dopamine.color,
      prompts: [
        { text: "What pattern connects these seemingly unrelated observations?", intensity: 'high' },
        { text: "If you had to explain this to someone who disagreed, what would you say?", intensity: 'medium' },
        { text: "What assumption have you been making that might not be true?", intensity: 'high' },
        { text: "How does this change what you thought you knew?", intensity: 'high' },
        { text: "What's the simplest explanation that accounts for all the facts?", intensity: 'medium' },
        { text: "What would have to be true for the opposite conclusion to hold?", intensity: 'high' },
        { text: "What's surprising about this that you hadn't noticed before?", intensity: 'medium' }
      ]
    },
    gaba: {
      name: 'Clarity Prompts',
      description: 'Prompts that promote consolidation and resolution',
      color: NEUROTRANSMITTERS.gaba.color,
      prompts: [
        { text: "In one sentence, what's the core insight here?", intensity: 'high' },
        { text: "What can we now consider resolved?", intensity: 'high' },
        { text: "How would you summarize this for a colleague?", intensity: 'medium' },
        { text: "What's the clearest way to state what we've learned?", intensity: 'high' },
        { text: "If you had to pick one takeaway, what would it be?", intensity: 'medium' },
        { text: "What questions have been answered?", intensity: 'medium' }
      ]
    },
    ne: {
      name: 'Focus Sharpeners',
      description: 'Prompts that drive efficiency and directness',
      color: NEUROTRANSMITTERS.ne.color,
      prompts: [
        { text: "What's the single most important thing to address?", intensity: 'high' },
        { text: "What can we ignore to get to the heart of this?", intensity: 'high' },
        { text: "What's the most direct path forward?", intensity: 'medium' },
        { text: "If you only had one minute, what would you say?", intensity: 'high' },
        { text: "What's noise and what's signal here?", intensity: 'high' },
        { text: "How can we simplify without losing what matters?", intensity: 'medium' }
      ]
    },
    ach: {
      name: 'Learning Activators',
      description: 'Prompts that engage retrieval and connection',
      color: NEUROTRANSMITTERS.ach.color,
      prompts: [
        { text: "What does this remind you of?", intensity: 'medium' },
        { text: "How does this connect to what we discussed earlier?", intensity: 'medium' },
        { text: "What relevant experience can you draw on?", intensity: 'medium' },
        { text: "What's a similar situation you've encountered?", intensity: 'medium' },
        { text: "How would you teach this to someone else?", intensity: 'high' },
        { text: "What context is important for understanding this?", intensity: 'low' }
      ]
    },
    serotonin: {
      name: 'Stability Prompts',
      description: 'Prompts that promote sustained coherence',
      color: NEUROTRANSMITTERS.serotonin.color,
      prompts: [
        { text: "Let's pause and reflect on where we are.", intensity: 'low' },
        { text: "What aspects of this are you confident about?", intensity: 'medium' },
        { text: "What's been consistent throughout our discussion?", intensity: 'medium' },
        { text: "How stable is your current understanding?", intensity: 'medium' },
        { text: "What would shake your confidence in this conclusion?", intensity: 'medium' }
      ]
    },
    glutamate: {
      name: 'Activation Prompts',
      description: 'Prompts that stimulate broad engagement',
      color: NEUROTRANSMITTERS.glutamate.color,
      prompts: [
        { text: "What comes to mind when you consider this?", intensity: 'low' },
        { text: "What are all the angles we should consider?", intensity: 'medium' },
        { text: "What's your initial reaction?", intensity: 'low' },
        { text: "What possibilities does this open up?", intensity: 'medium' },
        { text: "What questions does this raise?", intensity: 'medium' }
      ]
    }
  };

  let selectedCategory = 'dopamine';
  let searchQuery = '';
  let favorites = [];

  $: category = PROMPT_LIBRARY[selectedCategory];
  $: filteredPrompts = searchQuery
    ? Object.values(PROMPT_LIBRARY).flatMap(c =>
        c.prompts.filter(p =>
          p.text.toLowerCase().includes(searchQuery.toLowerCase())
        ).map(p => ({ ...p, category: c.name }))
      )
    : category.prompts;

  function usePrompt(prompt) {
    dispatch('use', { prompt: prompt.text, category: selectedCategory });
  }

  function toggleFavorite(prompt) {
    const idx = favorites.findIndex(f => f.text === prompt.text);
    if (idx >= 0) {
      favorites = favorites.filter((_, i) => i !== idx);
    } else {
      favorites = [...favorites, prompt];
    }
  }

  function isFavorite(prompt) {
    return favorites.some(f => f.text === prompt.text);
  }
</script>

<div class="prompt-library">
  <header class="header">
    <h2>Prompt Library</h2>
    <p class="subtitle">Curated prompts organized by intended neural response</p>
  </header>

  <!-- Search -->
  <div class="search-bar">
    <input
      type="text"
      bind:value={searchQuery}
      placeholder="Search prompts..."
    />
    {#if searchQuery}
      <button class="clear-btn" on:click={() => searchQuery = ''}>Clear</button>
    {/if}
  </div>

  <div class="content-layout">
    <!-- Category sidebar -->
    <aside class="categories">
      {#each Object.entries(PROMPT_LIBRARY) as [key, cat]}
        <button
          class="category-btn"
          class:active={selectedCategory === key && !searchQuery}
          style="--cat-color: {cat.color}"
          on:click={() => { selectedCategory = key; searchQuery = ''; }}
        >
          <span class="cat-dot"></span>
          <div class="cat-info">
            <span class="cat-name">{cat.name}</span>
            <span class="cat-count">{cat.prompts.length} prompts</span>
          </div>
        </button>
      {/each}

      {#if favorites.length > 0}
        <div class="favorites-section">
          <h4>Favorites</h4>
          {#each favorites as fav}
            <button class="favorite-item" on:click={() => usePrompt(fav)}>
              {fav.text.slice(0, 40)}...
            </button>
          {/each}
        </div>
      {/if}
    </aside>

    <!-- Prompts list -->
    <main class="prompts-main">
      {#if !searchQuery}
        <div class="category-header" style="--cat-color: {category.color}">
          <h3>{category.name}</h3>
          <p>{category.description}</p>
        </div>
      {:else}
        <div class="search-results-header">
          <h3>Search Results</h3>
          <p>{filteredPrompts.length} prompts found</p>
        </div>
      {/if}

      <div class="prompts-list">
        {#each filteredPrompts as prompt}
          <div class="prompt-item" class:favorite={isFavorite(prompt)}>
            <div class="prompt-content">
              {#if searchQuery}
                <span class="prompt-category">{prompt.category}</span>
              {/if}
              <p class="prompt-text">{prompt.text}</p>
              <span class="intensity intensity-{prompt.intensity}">{prompt.intensity}</span>
            </div>
            <div class="prompt-actions">
              <button
                class="fav-btn"
                class:active={isFavorite(prompt)}
                on:click={() => toggleFavorite(prompt)}
                title={isFavorite(prompt) ? 'Remove from favorites' : 'Add to favorites'}
              >
                {isFavorite(prompt) ? '★' : '☆'}
              </button>
              <button class="use-btn" on:click={() => usePrompt(prompt)}>
                Use
              </button>
            </div>
          </div>
        {/each}
      </div>
    </main>
  </div>
</div>

<style>
  .prompt-library {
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

  /* Search */
  .search-bar {
    display: flex;
    gap: 8px;
    padding: 12px 20px;
    background: #0a0a0f;
    border-bottom: 1px solid #1a1a24;
  }

  .search-bar input {
    flex: 1;
    padding: 10px 14px;
    background: #0d0d12;
    border: 1px solid #333;
    border-radius: 6px;
    color: #fff;
    font-size: 14px;
  }

  .search-bar input::placeholder {
    color: #666;
  }

  .clear-btn {
    padding: 8px 16px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    cursor: pointer;
  }

  .content-layout {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  /* Categories sidebar */
  .categories {
    width: 220px;
    border-right: 1px solid #1a1a24;
    padding: 16px;
    overflow-y: auto;
    background: #0a0a0f;
  }

  .category-btn {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 10px 12px;
    background: none;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
    transition: all 0.2s;
    margin-bottom: 4px;
  }

  .category-btn:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .category-btn.active {
    background: rgba(74, 153, 153, 0.15);
  }

  .cat-dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--cat-color);
    flex-shrink: 0;
  }

  .cat-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .cat-name {
    font-size: 13px;
    color: #ccc;
  }

  .category-btn.active .cat-name {
    color: #fff;
  }

  .cat-count {
    font-size: 11px;
    color: #666;
  }

  .favorites-section {
    margin-top: 20px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .favorites-section h4 {
    margin: 0 0 8px 0;
    font-size: 11px;
    color: #666;
    text-transform: uppercase;
  }

  .favorite-item {
    display: block;
    width: 100%;
    padding: 8px;
    background: none;
    border: none;
    border-radius: 4px;
    cursor: pointer;
    text-align: left;
    font-size: 12px;
    color: #888;
    margin-bottom: 4px;
  }

  .favorite-item:hover {
    background: rgba(255, 215, 0, 0.1);
    color: #ccc;
  }

  /* Prompts main */
  .prompts-main {
    flex: 1;
    padding: 20px;
    overflow-y: auto;
  }

  .category-header,
  .search-results-header {
    margin-bottom: 20px;
    padding-bottom: 16px;
    border-bottom: 2px solid var(--cat-color, #1a1a24);
  }

  .category-header h3,
  .search-results-header h3 {
    margin: 0 0 4px 0;
    color: #fff;
  }

  .category-header p,
  .search-results-header p {
    margin: 0;
    color: #888;
    font-size: 14px;
  }

  .prompts-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .prompt-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 14px 16px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    transition: all 0.2s;
  }

  .prompt-item:hover {
    border-color: #333;
  }

  .prompt-item.favorite {
    background: rgba(255, 215, 0, 0.05);
  }

  .prompt-content {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .prompt-category {
    font-size: 10px;
    color: #4a9;
    text-transform: uppercase;
  }

  .prompt-text {
    margin: 0;
    font-size: 14px;
    color: #ccc;
    line-height: 1.5;
  }

  .intensity {
    font-size: 10px;
    text-transform: uppercase;
    padding: 2px 6px;
    border-radius: 3px;
    width: fit-content;
  }

  .intensity-high {
    background: rgba(220, 20, 60, 0.2);
    color: #DC143C;
  }

  .intensity-medium {
    background: rgba(255, 215, 0, 0.2);
    color: #FFD700;
  }

  .intensity-low {
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
  }

  .prompt-actions {
    display: flex;
    gap: 8px;
    margin-left: 16px;
  }

  .fav-btn {
    padding: 6px 10px;
    background: none;
    border: 1px solid #333;
    border-radius: 4px;
    color: #666;
    cursor: pointer;
    font-size: 16px;
  }

  .fav-btn:hover,
  .fav-btn.active {
    color: #FFD700;
    border-color: #FFD700;
  }

  .use-btn {
    padding: 6px 14px;
    background: #4a9;
    border: none;
    border-radius: 4px;
    color: #000;
    cursor: pointer;
    font-weight: bold;
    font-size: 12px;
  }

  .use-btn:hover {
    background: #5ba;
  }
</style>
