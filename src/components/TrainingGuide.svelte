<script>
  /**
   * Training Guide - Visual walkthrough for Socratic training
   *
   * Shows the step-by-step process to train an emergent identity
   * from nothing, with mind selection for Socratic discourse.
   */

  import { onMount } from 'svelte';
  import { createEventDispatcher } from 'svelte';
  import {
    listAvailableMinds,
    emergentStats,
    emergentReset,
    trainingLoopStatus,
    getInferenceStatus
  } from '../lib/api.js';

  const dispatch = createEventDispatcher();

  // State
  let minds = [];
  let selectedMind = null;
  let currentStep = 1;
  let modelStats = null;
  let trainingStatus = null;
  let serverStatus = null;
  let loading = true;
  let mindsIndex = null;

  // Steps in the training process
  const steps = [
    {
      id: 1,
      title: 'Start Server',
      icon: '🖥️',
      description: 'Start the MLX inference server with your base model',
      action: 'Go to Server tab',
      check: () => serverStatus?.server_status === 'running'
    },
    {
      id: 2,
      title: 'Reset Identity',
      icon: '🌱',
      description: 'Create a blank emergent identity (0 concepts, 0 dimensions)',
      action: 'Reset Model',
      check: () => modelStats?.concept_count === 0 && modelStats?.turn_count === 0
    },
    {
      id: 3,
      title: 'Select Mind',
      icon: '🧠',
      description: 'Choose a mastermind for Socratic discourse',
      action: 'Select below',
      check: () => selectedMind !== null
    },
    {
      id: 4,
      title: 'Begin Discourse',
      icon: '💬',
      description: 'Start Socratic dialogue - concepts emerge from interaction',
      action: 'Go to Discourse',
      check: () => modelStats?.turn_count > 0
    },
    {
      id: 5,
      title: 'Train Adapter',
      icon: '🎯',
      description: 'When enough high-DA turns collected, train a LoRA adapter',
      action: 'Train LoRA',
      check: () => trainingStatus?.training_stats?.batches_trained > 0
    }
  ];

  onMount(async () => {
    await loadData();
  });

  async function loadData() {
    loading = true;
    try {
      // Load minds from filesystem
      minds = await listAvailableMinds();

      // Try to load extended mind data from index.json
      try {
        const response = await fetch('/minds/index.json');
        if (response.ok) {
          mindsIndex = await response.json();
        }
      } catch (e) {
        console.log('No minds index available');
      }

      // Load current state
      modelStats = await emergentStats();
      trainingStatus = await trainingLoopStatus();
      serverStatus = await getInferenceStatus();

      // Determine current step
      updateCurrentStep();
    } catch (e) {
      console.error('Failed to load data:', e);
    }
    loading = false;
  }

  function updateCurrentStep() {
    for (let i = steps.length - 1; i >= 0; i--) {
      if (steps[i].check()) {
        currentStep = Math.min(i + 2, steps.length);
        return;
      }
    }
    currentStep = 1;
  }

  function getMindDetails(mindId) {
    if (!mindsIndex?.minds) return null;
    return mindsIndex.minds.find(m => m.id === mindId);
  }

  async function handleResetModel() {
    if (confirm('Reset identity to blank state? All learned concepts and dimensions will be lost.')) {
      await emergentReset();
      modelStats = await emergentStats();
      updateCurrentStep();
    }
  }

  function handleSelectMind(mind) {
    selectedMind = mind;
    updateCurrentStep();
    dispatch('mindSelected', { mind });
  }

  function handleStartDiscourse() {
    dispatch('startDiscourse', { mind: selectedMind });
  }

  function handleGoToServer() {
    dispatch('navigate', { view: 'servers' });
  }

  function handleGoToIdentity() {
    dispatch('navigate', { view: 'emergent' });
  }

  // Group minds by domain
  function groupMindsByDomain(minds) {
    const groups = {
      'AI & ML': [],
      'Computer Science': [],
      'Physics & Math': [],
      'Neuroscience': [],
      'Philosophy': [],
      'Other': []
    };

    for (const mind of minds) {
      const details = getMindDetails(mind.id);
      if (!details) {
        groups['Other'].push(mind);
        continue;
      }

      const domain = details.domain?.[0] || 'Other';
      if (domain.includes('AI') || domain.includes('ML') || domain.includes('Neural')) {
        groups['AI & ML'].push(mind);
      } else if (domain.includes('Computer') || domain.includes('Programming')) {
        groups['Computer Science'].push(mind);
      } else if (domain.includes('Physics') || domain.includes('Math')) {
        groups['Physics & Math'].push(mind);
      } else if (domain.includes('Neuro') || domain.includes('Cognit')) {
        groups['Neuroscience'].push(mind);
      } else if (domain.includes('Philos')) {
        groups['Philosophy'].push(mind);
      } else {
        groups['Other'].push(mind);
      }
    }

    // Remove empty groups
    return Object.fromEntries(
      Object.entries(groups).filter(([_, v]) => v.length > 0)
    );
  }

  $: groupedMinds = groupMindsByDomain(minds);
</script>

<div class="training-guide">
  <header class="guide-header">
    <h1>Train an Emergent Identity</h1>
    <p class="subtitle">From nothing to a unique mind through Socratic discourse</p>
  </header>

  {#if loading}
    <div class="loading">Loading...</div>
  {:else}
    <!-- Progress Steps -->
    <section class="steps-section">
      <div class="steps-container">
        {#each steps as step, i}
          <div
            class="step"
            class:completed={step.check()}
            class:current={currentStep === step.id}
            class:upcoming={currentStep < step.id}
          >
            <div class="step-indicator">
              <span class="step-icon">{step.check() ? '✓' : step.icon}</span>
              {#if i < steps.length - 1}
                <div class="step-line" class:filled={step.check()}></div>
              {/if}
            </div>
            <div class="step-content">
              <h3>{step.title}</h3>
              <p>{step.description}</p>
              {#if currentStep === step.id}
                <div class="step-action">
                  {#if step.id === 1}
                    <button class="action-btn" on:click={handleGoToServer}>
                      {step.action} →
                    </button>
                  {:else if step.id === 2}
                    <button class="action-btn danger" on:click={handleResetModel}>
                      {step.action}
                    </button>
                  {:else if step.id === 4}
                    <button class="action-btn primary" on:click={handleStartDiscourse} disabled={!selectedMind}>
                      {step.action} →
                    </button>
                  {:else if step.id === 5}
                    <button class="action-btn" on:click={handleGoToIdentity}>
                      Go to Identity →
                    </button>
                  {/if}
                </div>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    </section>

    <!-- Current Model State -->
    <section class="state-section">
      <h2>Current Identity State</h2>
      <div class="state-grid">
        <div class="state-card">
          <span class="state-value">{modelStats?.concept_count || 0}</span>
          <span class="state-label">Concepts</span>
        </div>
        <div class="state-card">
          <span class="state-value">{modelStats?.dimension_count || 0}</span>
          <span class="state-label">Dimensions</span>
        </div>
        <div class="state-card">
          <span class="state-value">{modelStats?.turn_count || 0}</span>
          <span class="state-label">Turns</span>
        </div>
        <div class="state-card">
          <span class="state-value">{trainingStatus?.training_stats?.candidates_pending || 0}</span>
          <span class="state-label">Training Candidates</span>
        </div>
      </div>
    </section>

    <!-- Minds Selection -->
    <section class="minds-section">
      <h2>Select a Mastermind for Socratic Discourse</h2>
      <p class="minds-intro">
        Choose a mind to converse with. Their unique perspective will shape the concepts
        and dimensions that emerge in your identity model.
      </p>

      {#if selectedMind}
        <div class="selected-mind-banner">
          <span class="selected-label">Selected:</span>
          <span class="selected-name">{selectedMind.name}</span>
          {#if getMindDetails(selectedMind.id)}
            <span class="selected-domain">
              {getMindDetails(selectedMind.id).domain?.join(', ')}
            </span>
          {/if}
          <button class="clear-btn" on:click={() => selectedMind = null}>×</button>
        </div>
      {/if}

      {#each Object.entries(groupedMinds) as [group, groupMinds]}
        <div class="mind-group">
          <h3 class="group-title">{group}</h3>
          <div class="minds-grid">
            {#each groupMinds as mind}
              {@const details = getMindDetails(mind.id)}
              <button
                class="mind-card"
                class:selected={selectedMind?.id === mind.id}
                class:has-identity={mind.has_identity}
                on:click={() => handleSelectMind(mind)}
              >
                <div class="mind-avatar">
                  {mind.name.split(' ').map(w => w[0]).join('').slice(0, 2)}
                </div>
                <div class="mind-info">
                  <span class="mind-name">{mind.name}</span>
                  {#if details}
                    <span class="mind-era">{details.era}</span>
                    <span class="mind-style">{details.teaching_style?.replace(/_/g, ' ')}</span>
                  {/if}
                </div>
                <div class="mind-status">
                  {#if mind.has_identity}
                    <span class="status-badge identity" title="Has IDENTITY.md">ID</span>
                  {/if}
                  {#if mind.has_context}
                    <span class="status-badge context" title="Has CONTEXT.md">CTX</span>
                  {/if}
                  {#if mind.has_activation}
                    <span class="status-badge activation" title="Has ACTIVATION.md">ACT</span>
                  {/if}
                </div>
              </button>
            {/each}
          </div>
        </div>
      {/each}
    </section>

    <!-- Visual Diagram -->
    <section class="diagram-section">
      <h2>How It Works</h2>
      <div class="flow-diagram">
        <div class="flow-step">
          <div class="flow-icon">📝</div>
          <div class="flow-label">Prompt</div>
        </div>
        <div class="flow-arrow">→</div>
        <div class="flow-step">
          <div class="flow-icon">🧠</div>
          <div class="flow-label">Mastermind</div>
        </div>
        <div class="flow-arrow">→</div>
        <div class="flow-step">
          <div class="flow-icon">💬</div>
          <div class="flow-label">Response</div>
        </div>
        <div class="flow-arrow">→</div>
        <div class="flow-step">
          <div class="flow-icon">📊</div>
          <div class="flow-label">DA Signal</div>
        </div>
        <div class="flow-arrow">→</div>
        <div class="flow-step highlight">
          <div class="flow-icon">🌱</div>
          <div class="flow-label">Emergence</div>
        </div>
      </div>

      <div class="emergence-visual">
        <div class="emergence-before">
          <h4>Turn 0</h4>
          <div class="empty-model">
            <code>concepts: {'{ }'}</code>
            <code>dimensions: {'{ }'}</code>
          </div>
        </div>
        <div class="emergence-arrow">
          <span>Socratic</span>
          <span>Discourse</span>
          <span>→→→</span>
        </div>
        <div class="emergence-after">
          <h4>Turn 100+</h4>
          <div class="full-model">
            <code>concepts: 50+</code>
            <code>dimensions: 10+</code>
          </div>
        </div>
      </div>
    </section>
  {/if}
</div>

<style>
  .training-guide {
    padding: 24px;
    max-width: 1400px;
    margin: 0 auto;
  }

  .guide-header {
    text-align: center;
    margin-bottom: 32px;
  }

  .guide-header h1 {
    font-size: 28px;
    color: #fff;
    margin: 0 0 8px 0;
  }

  .subtitle {
    color: #888;
    font-size: 16px;
    margin: 0;
  }

  .loading {
    text-align: center;
    padding: 40px;
    color: #888;
  }

  section {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 24px;
    margin-bottom: 24px;
  }

  section h2 {
    font-size: 18px;
    color: #4a9;
    margin: 0 0 16px 0;
  }

  /* Steps */
  .steps-container {
    display: flex;
    gap: 0;
    overflow-x: auto;
    padding: 16px 0;
  }

  .step {
    flex: 1;
    min-width: 180px;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    position: relative;
  }

  .step-indicator {
    display: flex;
    align-items: center;
    width: 100%;
    margin-bottom: 12px;
  }

  .step-icon {
    width: 48px;
    height: 48px;
    border-radius: 50%;
    background: #1a1a24;
    border: 2px solid #333;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 20px;
    flex-shrink: 0;
    margin: 0 auto;
    position: relative;
    z-index: 1;
  }

  .step.completed .step-icon {
    background: #4a9;
    border-color: #4a9;
    color: #fff;
  }

  .step.current .step-icon {
    border-color: #4a9;
    box-shadow: 0 0 12px rgba(74, 153, 153, 0.4);
  }

  .step-line {
    position: absolute;
    top: 24px;
    left: calc(50% + 24px);
    right: calc(-50% + 24px);
    height: 2px;
    background: #333;
  }

  .step-line.filled {
    background: #4a9;
  }

  .step-content h3 {
    font-size: 14px;
    color: #ccc;
    margin: 0 0 4px 0;
  }

  .step.upcoming .step-content h3 {
    color: #666;
  }

  .step-content p {
    font-size: 11px;
    color: #666;
    margin: 0;
    padding: 0 8px;
  }

  .step-action {
    margin-top: 12px;
  }

  .action-btn {
    padding: 8px 16px;
    border: 1px solid #4a9;
    border-radius: 6px;
    background: transparent;
    color: #4a9;
    font-size: 12px;
    cursor: pointer;
    transition: all 0.2s;
  }

  .action-btn:hover:not(:disabled) {
    background: rgba(74, 153, 153, 0.1);
  }

  .action-btn.primary {
    background: #4a9;
    color: #fff;
  }

  .action-btn.primary:hover:not(:disabled) {
    background: #5ba;
  }

  .action-btn.danger {
    border-color: #f44;
    color: #f44;
  }

  .action-btn.danger:hover {
    background: rgba(255, 68, 68, 0.1);
  }

  .action-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  /* State Grid */
  .state-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 16px;
  }

  .state-card {
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid #1a1a24;
    border-radius: 8px;
    padding: 16px;
    text-align: center;
  }

  .state-value {
    display: block;
    font-size: 32px;
    font-weight: bold;
    color: #4a9;
    font-family: monospace;
  }

  .state-label {
    display: block;
    font-size: 12px;
    color: #888;
    margin-top: 4px;
  }

  /* Minds Section */
  .minds-intro {
    color: #888;
    font-size: 14px;
    margin-bottom: 20px;
  }

  .selected-mind-banner {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    background: rgba(74, 153, 153, 0.15);
    border: 1px solid #4a9;
    border-radius: 8px;
    margin-bottom: 20px;
  }

  .selected-label {
    color: #888;
    font-size: 12px;
  }

  .selected-name {
    font-weight: bold;
    color: #fff;
    font-size: 16px;
  }

  .selected-domain {
    color: #4a9;
    font-size: 12px;
    flex: 1;
  }

  .clear-btn {
    width: 24px;
    height: 24px;
    border: none;
    background: rgba(255, 255, 255, 0.1);
    color: #888;
    border-radius: 4px;
    cursor: pointer;
    font-size: 16px;
  }

  .clear-btn:hover {
    background: rgba(255, 255, 255, 0.2);
    color: #fff;
  }

  .mind-group {
    margin-bottom: 24px;
  }

  .group-title {
    font-size: 14px;
    color: #888;
    margin: 0 0 12px 0;
    padding-bottom: 8px;
    border-bottom: 1px solid #1a1a24;
  }

  .minds-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px;
  }

  .mind-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.2s;
    text-align: left;
  }

  .mind-card:hover {
    border-color: #4a9;
    background: #1f1f2a;
  }

  .mind-card.selected {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.15);
  }

  .mind-avatar {
    width: 40px;
    height: 40px;
    border-radius: 50%;
    background: linear-gradient(135deg, #4a9, #3a8);
    display: flex;
    align-items: center;
    justify-content: center;
    color: #fff;
    font-weight: bold;
    font-size: 14px;
    flex-shrink: 0;
  }

  .mind-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .mind-name {
    font-size: 13px;
    color: #fff;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mind-era {
    font-size: 10px;
    color: #666;
  }

  .mind-style {
    font-size: 10px;
    color: #4a9;
    text-transform: capitalize;
  }

  .mind-status {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .status-badge {
    font-size: 8px;
    padding: 2px 4px;
    border-radius: 3px;
    background: #2a2a34;
    color: #666;
  }

  .status-badge.identity {
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
  }

  .status-badge.context {
    background: rgba(255, 160, 0, 0.2);
    color: #fa0;
  }

  .status-badge.activation {
    background: rgba(153, 74, 153, 0.2);
    color: #a4a;
  }

  /* Flow Diagram */
  .flow-diagram {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 24px;
    flex-wrap: wrap;
  }

  .flow-step {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 16px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    min-width: 80px;
  }

  .flow-step.highlight {
    border-color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  .flow-icon {
    font-size: 24px;
  }

  .flow-label {
    font-size: 11px;
    color: #888;
  }

  .flow-arrow {
    color: #4a9;
    font-size: 20px;
  }

  /* Emergence Visual */
  .emergence-visual {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 32px;
    padding: 24px;
    margin-top: 24px;
    border-top: 1px solid #1a1a24;
  }

  .emergence-before, .emergence-after {
    text-align: center;
  }

  .emergence-before h4, .emergence-after h4 {
    font-size: 14px;
    color: #888;
    margin: 0 0 12px 0;
  }

  .empty-model, .full-model {
    padding: 16px 24px;
    border-radius: 8px;
    font-family: monospace;
    font-size: 12px;
  }

  .empty-model {
    background: rgba(255, 68, 68, 0.1);
    border: 1px solid rgba(255, 68, 68, 0.3);
  }

  .empty-model code {
    display: block;
    color: #f88;
  }

  .full-model {
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid rgba(74, 153, 153, 0.3);
  }

  .full-model code {
    display: block;
    color: #4a9;
  }

  .emergence-arrow {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    color: #888;
    font-size: 12px;
  }

  .emergence-arrow span:last-child {
    color: #4a9;
    font-size: 20px;
  }

  @media (max-width: 900px) {
    .steps-container {
      flex-direction: column;
    }

    .step-line {
      display: none;
    }

    .state-grid {
      grid-template-columns: repeat(2, 1fr);
    }

    .emergence-visual {
      flex-direction: column;
    }
  }
</style>
