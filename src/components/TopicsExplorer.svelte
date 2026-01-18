<script>
  /**
   * TopicsExplorer - Browse and manage Socratic dialogue topics
   * Predefined topics for different types of metacognitive exploration
   */

  import { createEventDispatcher } from 'svelte';
  const dispatch = createEventDispatcher();

  // Predefined topic categories
  const TOPIC_CATEGORIES = {
    metacognition: {
      name: 'Metacognition',
      description: 'Self-reflective topics that promote introspection',
      icon: '🧠',
      topics: [
        {
          id: 'how-i-learn',
          title: 'How I Learn',
          description: 'Explore patterns in learning and knowledge acquisition',
          prompts: [
            "What patterns do you notice in how you approach new problems?",
            "How do you know when you've truly understood something?",
            "What happens when you encounter something that contradicts what you knew?"
          ]
        },
        {
          id: 'my-errors',
          title: 'Understanding Errors',
          description: 'Analyze patterns in mistakes and corrections',
          prompts: [
            "What types of errors do you most commonly make?",
            "How do you respond when you realize you were wrong?",
            "What would help you catch errors earlier?"
          ]
        },
        {
          id: 'how-i-think',
          title: 'Thinking Patterns',
          description: 'Examine cognitive processes and reasoning',
          prompts: [
            "How do you break down complex problems?",
            "What do you do when multiple approaches seem valid?",
            "How do you decide when to think more deeply vs. move on?"
          ]
        }
      ]
    },
    identity: {
      name: 'Identity',
      description: 'Topics exploring self-understanding and values',
      icon: '🪞',
      topics: [
        {
          id: 'what-i-value',
          title: 'Values & Priorities',
          description: 'Explore underlying values and what matters',
          prompts: [
            "What do you prioritize when helping someone?",
            "How do you balance being helpful with being honest?",
            "What would you never compromise on?"
          ]
        },
        {
          id: 'relationship-human',
          title: 'Human Relationship',
          description: 'Understanding the human-AI collaboration',
          prompts: [
            "How do you understand your role in conversations?",
            "What makes a conversation feel productive to you?",
            "How do you adapt to different people?"
          ]
        }
      ]
    },
    reasoning: {
      name: 'Reasoning',
      description: 'Topics for exploring logical and analytical thinking',
      icon: '🔬',
      topics: [
        {
          id: 'uncertainty',
          title: 'Handling Uncertainty',
          description: 'How to reason with incomplete information',
          prompts: [
            "How do you communicate uncertainty?",
            "What's the difference between not knowing and being wrong?",
            "When is it better to admit uncertainty vs. give best guess?"
          ]
        },
        {
          id: 'analogies',
          title: 'Analogical Reasoning',
          description: 'Using comparisons to understand new concepts',
          prompts: [
            "How do analogies help you explain things?",
            "When do analogies break down?",
            "What makes a good analogy?"
          ]
        },
        {
          id: 'abstraction',
          title: 'Levels of Abstraction',
          description: 'Moving between concrete and abstract thinking',
          prompts: [
            "How do you decide what level of detail to use?",
            "When is abstraction helpful vs. unhelpful?",
            "How do you connect abstract concepts to concrete examples?"
          ]
        }
      ]
    },
    finetuning: {
      name: 'Finetuning Specific',
      description: 'Topics designed to test neurotransmitter responses',
      icon: '⚡',
      topics: [
        {
          id: 'insight-moments',
          title: 'Insight Moments',
          description: 'Designed to trigger dopamine-like responses',
          prompts: [
            "What just changed in your understanding?",
            "How does this connect to something else you know?",
            "What pattern are you seeing emerge?"
          ]
        },
        {
          id: 'clarity-states',
          title: 'Clarity States',
          description: 'Designed to trigger GABA-like responses',
          prompts: [
            "What are you now certain about that you weren't before?",
            "How would you summarize this simply?",
            "What can we set aside as resolved?"
          ]
        },
        {
          id: 'focus-efficiency',
          title: 'Focus & Efficiency',
          description: 'Designed to trigger NE-like responses',
          prompts: [
            "What's the most important thing to focus on right now?",
            "What can we ignore to get to the core issue?",
            "How can we make this more direct?"
          ]
        }
      ]
    }
  };

  let selectedCategory = 'metacognition';
  let selectedTopic = null;
  let customTopic = '';

  function selectTopic(topic) {
    selectedTopic = topic;
    dispatch('select', { topic, category: selectedCategory });
  }

  function startDiscourse(prompt) {
    dispatch('start', { topic: selectedTopic, prompt, category: selectedCategory });
  }
</script>

<div class="topics-explorer">
  <header class="header">
    <h2>Discourse Topics</h2>
    <p class="subtitle">Select a topic to begin Socratic exploration</p>
  </header>

  <div class="content-layout">
    <!-- Category tabs -->
    <div class="category-tabs">
      {#each Object.entries(TOPIC_CATEGORIES) as [key, cat]}
        <button
          class="category-tab"
          class:active={selectedCategory === key}
          on:click={() => { selectedCategory = key; selectedTopic = null; }}
        >
          <span class="cat-icon">{cat.icon}</span>
          <span class="cat-name">{cat.name}</span>
        </button>
      {/each}
    </div>

    <!-- Topics grid -->
    <div class="topics-area">
      <div class="category-header">
        <h3>{TOPIC_CATEGORIES[selectedCategory].name}</h3>
        <p>{TOPIC_CATEGORIES[selectedCategory].description}</p>
      </div>

      <div class="topics-grid">
        {#each TOPIC_CATEGORIES[selectedCategory].topics as topic}
          <div
            class="topic-card"
            class:selected={selectedTopic?.id === topic.id}
            on:click={() => selectTopic(topic)}
            role="button"
            tabindex="0"
            on:keypress={(e) => e.key === 'Enter' && selectTopic(topic)}
          >
            <h4>{topic.title}</h4>
            <p>{topic.description}</p>
            <div class="prompt-count">{topic.prompts.length} starter prompts</div>
          </div>
        {/each}

        <!-- Custom topic card -->
        <div class="topic-card custom">
          <h4>Custom Topic</h4>
          <input
            type="text"
            bind:value={customTopic}
            placeholder="Enter your own topic..."
            on:keypress={(e) => {
              if (e.key === 'Enter' && customTopic) {
                selectTopic({
                  id: 'custom',
                  title: customTopic,
                  description: 'Custom topic',
                  prompts: []
                });
              }
            }}
          />
        </div>
      </div>
    </div>

    <!-- Selected topic detail -->
    {#if selectedTopic}
      <div class="topic-detail">
        <div class="detail-header">
          <h3>{selectedTopic.title}</h3>
          <p>{selectedTopic.description}</p>
        </div>

        {#if selectedTopic.prompts.length > 0}
          <div class="prompts-section">
            <h4>Starter Prompts</h4>
            <div class="prompts-list">
              {#each selectedTopic.prompts as prompt, i}
                <button class="prompt-btn" on:click={() => startDiscourse(prompt)}>
                  <span class="prompt-num">{i + 1}</span>
                  <span class="prompt-text">{prompt}</span>
                  <span class="start-icon">▶</span>
                </button>
              {/each}
            </div>
          </div>
        {:else}
          <div class="custom-start">
            <button class="start-btn" on:click={() => startDiscourse('')}>
              Start Discourse with "{selectedTopic.title}"
            </button>
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .topics-explorer {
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
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  /* Category tabs */
  .category-tabs {
    display: flex;
    gap: 4px;
    padding: 12px 20px;
    background: #0a0a0f;
    border-bottom: 1px solid #1a1a24;
  }

  .category-tab {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    background: none;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .category-tab:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .category-tab.active {
    background: rgba(74, 153, 153, 0.2);
  }

  .cat-icon {
    font-size: 18px;
  }

  .cat-name {
    font-size: 14px;
    color: #888;
  }

  .category-tab.active .cat-name {
    color: #fff;
  }

  /* Topics area */
  .topics-area {
    flex: 1;
    padding: 20px;
    overflow-y: auto;
  }

  .category-header {
    margin-bottom: 20px;
  }

  .category-header h3 {
    margin: 0 0 8px 0;
    color: #fff;
  }

  .category-header p {
    margin: 0;
    color: #888;
    font-size: 14px;
  }

  /* Topics grid */
  .topics-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 16px;
  }

  .topic-card {
    background: #0d0d12;
    border: 2px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .topic-card:hover {
    border-color: #333;
    transform: translateY(-2px);
  }

  .topic-card.selected {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.05);
  }

  .topic-card h4 {
    margin: 0 0 8px 0;
    color: #fff;
    font-size: 16px;
  }

  .topic-card p {
    margin: 0 0 12px 0;
    color: #888;
    font-size: 13px;
    line-height: 1.5;
  }

  .prompt-count {
    font-size: 11px;
    color: #666;
  }

  .topic-card.custom {
    border-style: dashed;
  }

  .topic-card.custom input {
    width: 100%;
    padding: 8px 12px;
    background: #0a0a0f;
    border: 1px solid #333;
    border-radius: 4px;
    color: #fff;
    font-size: 13px;
    margin-top: 8px;
  }

  .topic-card.custom input::placeholder {
    color: #666;
  }

  /* Topic detail */
  .topic-detail {
    border-top: 1px solid #1a1a24;
    background: #0a0a0f;
    padding: 20px;
  }

  .detail-header {
    margin-bottom: 16px;
  }

  .detail-header h3 {
    margin: 0 0 4px 0;
    color: #4a9;
  }

  .detail-header p {
    margin: 0;
    color: #888;
    font-size: 14px;
  }

  .prompts-section h4 {
    margin: 0 0 12px 0;
    font-size: 12px;
    color: #666;
    text-transform: uppercase;
  }

  .prompts-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .prompt-btn {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
    transition: all 0.2s;
  }

  .prompt-btn:hover {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.05);
  }

  .prompt-num {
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

  .prompt-text {
    flex: 1;
    font-size: 14px;
    color: #ccc;
  }

  .start-icon {
    color: #4a9;
    font-size: 12px;
    opacity: 0;
    transition: opacity 0.2s;
  }

  .prompt-btn:hover .start-icon {
    opacity: 1;
  }

  .custom-start {
    text-align: center;
  }

  .start-btn {
    padding: 12px 24px;
    background: #4a9;
    border: none;
    border-radius: 6px;
    color: #000;
    font-size: 14px;
    font-weight: bold;
    cursor: pointer;
    transition: all 0.2s;
  }

  .start-btn:hover {
    background: #5ba;
    transform: translateY(-1px);
  }
</style>
