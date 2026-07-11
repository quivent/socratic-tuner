<script>
  /**
   * Emergent Mind - Unified training interface
   *
   * Tabs:
   * 1. Guide - Visual walkthrough of the training process
   * 2. Minds - Select masterminds for Socratic discourse
   * 3. Model - View emerged concepts, dimensions, stats
   * 4. Train - Training controls and LoRA generation
   */

  import { onMount, onDestroy, createEventDispatcher } from 'svelte';
  import {
    listAvailableMinds,
    emergentStats,
    emergentListConcepts,
    emergentListDimensions,
    emergentReset,
    emergentSave,
    emergentPrune,
    emergentSetLearningRate,
    emergentSetExplorationRate,
    trainingLoopStatus,
    trainingLoopReadiness,
    trainingLoopTrainLora,
    trainingLoopSetThreshold,
    trainingLoopClear,
    getInferenceStatus,
    startInferenceServer,
    geniusStats,
    geniusGetDimensions,
    geniusGetCategories,
    sendPromptStreaming,
    createDiscourse
  } from '../lib/api.js';
  import EmergentMindVisuals from './emergent-mind/EmergentMindVisuals.svelte';
  import StrangeLoops from './emergent-mind/StrangeLoops.svelte';
  import CrossDomainExpertise from './emergent-mind/CrossDomainExpertise.svelte';
  import EmergentCapabilities from './emergent-mind/EmergentCapabilities.svelte';
  import CurriculumWeights from './emergent-mind/CurriculumWeights.svelte';
  import MindComposition from './emergent-mind/MindComposition.svelte';
  import GapAnalysis from './emergent-mind/GapAnalysis.svelte';
  import GenotypeExplorer from './emergent-mind/GenotypeExplorer.svelte';
  import { deployGetLambdaKey } from '../lib/deployApi.js';

  const dispatch = createEventDispatcher();

  // Optional prop to set initial tab (e.g., 'minds' when navigated from sidebar)
  export let initialTab = 'guide';

  // Current tab
  let activeTab = initialTab;

  // State
  let minds = [];
  let mindsIndex = null;
  let selectedMind = null;
  let selectedTeam = [];  // Team of minds for composition suggestions
  let modelStats = null;
  let concepts = [];
  let dimensions = [];
  let trainingStatus = null;
  let readiness = null;
  let serverStatus = null;
  let loading = true;

  // Genius Matrix state
  let geniusMatrixStats = null;
  let geniusDimensions = [];

  // Category state
  let categories = [];
  let categoryAssignments = {};
  let categoryFilter = null; // null = show all
  let specialtyFilter = null; // null = show all minds
  let specialties = [];       // all sub-specialties
  let specialtyScores = {};   // mind_slug -> { specialty_id: score }
  let expertiseThreshold = 0.3; // Adjustable threshold for specialty filtering

  // Specialty search state
  let specialtySearch = '';
  let searchInputEl;

  // Training settings
  let weightFloor = 0.05;
  let learningRate = 0.01;
  let explorationRate = 0.1;
  let isTraining = false;

  // Discourse state
  let discourseMessages = [];
  let discourseInput = '';
  let discourseGenerating = false;
  let discourseStreamingText = '';
  let discourseId = null;
  let discourseTurnIdx = 0;
  let messagesContainer;
  let lastDaSignal = null;

  // Server status bar state
  let serverStarting = false;

  // Health card state
  let lambdaKeyConfigured = false;

  // Polling
  let pollInterval;

  onMount(async () => {
    await loadAllData();
    // polling disabled

    // Keyboard shortcut: Cmd+K to focus specialty search (when on Minds tab)
    function handleKeydown(e) {
      if ((e.metaKey || e.ctrlKey) && e.key === 'k' && activeTab === 'minds') {
        e.preventDefault();
        searchInputEl?.focus();
      }
      // Escape to clear search
      if (e.key === 'Escape' && specialtySearch) {
        specialtySearch = '';
        searchInputEl?.blur();
      }
    }
    window.addEventListener('keydown', handleKeydown);
    return () => window.removeEventListener('keydown', handleKeydown);
  });

  onDestroy(() => {
    if (pollInterval) clearInterval(pollInterval);
  });

  async function loadAllData() {
    loading = true;
    try {
      minds = await listAvailableMinds();

      // Try to load extended mind data
      try {
        const response = await fetch('/minds/index.json');
        if (response.ok) {
          mindsIndex = await response.json();
        }
      } catch (e) { /* ignore */ }

      // Load categories and sub-specialties from database
      try {
        const catData = await geniusGetCategories();
        categories = catData.categories || [];
        categoryAssignments = catData.assignments || {};
        specialties = catData.specialties || [];
        // Build lookup: mind_slug -> { specialty_id: score }
        const scoreMap = {};
        for (const s of (catData.scores || [])) {
          if (!scoreMap[s.mind_slug]) scoreMap[s.mind_slug] = {};
          scoreMap[s.mind_slug][s.specialty_id] = s.score;
        }
        specialtyScores = scoreMap;
      } catch (e) {
        console.error('Failed to load categories:', e);
      }

      await refreshStatus();
      await refreshModel();

      // Check Lambda API key for health card
      try {
        const key = await deployGetLambdaKey();
        lambdaKeyConfigured = !!key;
      } catch { lambdaKeyConfigured = false; }
    } catch (e) {
      console.error('Failed to load:', e);
    }
    loading = false;
  }

  async function refreshStatus() {
    try {
      modelStats = await emergentStats();
      trainingStatus = await trainingLoopStatus();
      readiness = await trainingLoopReadiness();
      serverStatus = await getInferenceStatus();

      // Load Genius Matrix data
      geniusMatrixStats = await geniusStats();
      geniusDimensions = await geniusGetDimensions();
    } catch (e) {
      console.error('Status refresh failed:', e);
    }
  }

  async function refreshModel() {
    try {
      concepts = await emergentListConcepts();
      concepts.sort((a, b) => b.occurrence_count - a.occurrence_count);
      dimensions = await emergentListDimensions();
      dimensions.sort((a, b) => b.confidence - a.confidence);
    } catch (e) {
      console.error('Model refresh failed:', e);
    }
  }

  function getMindDetails(mindId) {
    if (!mindsIndex?.minds) return null;
    return mindsIndex.minds.find(m => m.id === mindId);
  }

  // Group minds by database-backed categories
  function groupMindsByCategory(minds, cats, assignments) {
    if (!cats.length) return [];

    const groups = cats.map(cat => ({
      category: cat,
      minds: []
    }));

    const catIndex = {};
    cats.forEach((cat, i) => { catIndex[cat.id] = i; });

    // Collect unassigned minds
    const uncategorized = [];

    for (const mind of minds) {
      const slug = mind.id || mind.slug;
      const catId = assignments[slug];
      if (catId && catIndex[catId] !== undefined) {
        groups[catIndex[catId]].minds.push(mind);
      } else {
        uncategorized.push(mind);
      }
    }

    // Filter out empty groups, append uncategorized if any
    const result = groups.filter(g => g.minds.length > 0);
    if (uncategorized.length > 0) {
      result.push({
        category: { id: 'other', name: 'Other', color: '#888', sort_order: 99 },
        minds: uncategorized
      });
    }
    return result;
  }

  $: allGroups = groupMindsByCategory(minds, categories, categoryAssignments);
  $: categoryFilteredGroups = categoryFilter
    ? allGroups.filter(g => g.category.id === categoryFilter)
    : allGroups;
  $: filteredGroups = specialtyFilter
    ? categoryFilteredGroups.map(g => ({
        ...g,
        minds: g.minds.filter(m => {
          const scores = specialtyScores[m.id] || {};
          return (scores[specialtyFilter] || 0) >= expertiseThreshold;
        }).sort((a, b) => {
          const sa = specialtyScores[a.id]?.[specialtyFilter] || 0;
          const sb = specialtyScores[b.id]?.[specialtyFilter] || 0;
          return sb - sa;
        })
      })).filter(g => g.minds.length > 0)
    : categoryFilteredGroups;

  // Count minds that would pass at current threshold (for feedback)
  $: matchingMindsCount = specialtyFilter
    ? categoryFilteredGroups.reduce((count, g) =>
        count + g.minds.filter(m => (specialtyScores[m.id]?.[specialtyFilter] || 0) >= expertiseThreshold).length, 0)
    : 0;
  $: categoryColorMap = Object.fromEntries(categories.map(c => [c.id, c.color]));
  $: specialtiesByCategory = specialties.reduce((acc, s) => {
    if (!acc[s.category_id]) acc[s.category_id] = [];
    acc[s.category_id].push(s);
    return acc;
  }, {});
  $: visibleSpecialties = categoryFilter
    ? (specialtiesByCategory[categoryFilter] || [])
    : specialties;

  // Build scores array for CrossDomainExpertise component
  $: scoresArray = Object.entries(specialtyScores).flatMap(([mindSlug, specScores]) =>
    Object.entries(specScores).map(([specId, score]) => ({
      mind_slug: mindSlug,
      specialty_id: specId,
      score
    }))
  );

  // Fuzzy search: filter specialties by search term
  function fuzzyMatch(text, query) {
    if (!query) return true;
    const lowerText = text.toLowerCase();
    const lowerQuery = query.toLowerCase().trim();
    // Simple fuzzy: check if all characters appear in order
    let qi = 0;
    for (let i = 0; i < lowerText.length && qi < lowerQuery.length; i++) {
      if (lowerText[i] === lowerQuery[qi]) qi++;
    }
    return qi === lowerQuery.length;
  }

  $: searchFilteredSpecialties = specialtySearch
    ? visibleSpecialties.filter(s => fuzzyMatch(s.name, specialtySearch))
    : visibleSpecialties;

  // Clear search when changing category
  function handleCategoryClick(catId) {
    categoryFilter = categoryFilter === catId ? null : catId;
    specialtyFilter = null;
    specialtySearch = '';
  }

  // Actions
  async function handleReset() {
    if (!confirm('Reset to blank model? All learned concepts and dimensions will be lost.')) return;
    await emergentReset();
    await refreshStatus();
    await refreshModel();
  }

  async function handleSave() {
    await emergentSave();
    alert('Model saved!');
  }

  async function handlePrune() {
    const removed = await emergentPrune();
    await refreshModel();
    alert(`Pruned ${removed} low-utility dimensions`);
  }

  async function handleTrain() {
    if (!readiness?.ready) return;
    isTraining = true;
    try {
      const outputPath = `/tmp/emergent_adapter_${Date.now()}.safetensors`;
      const result = await trainingLoopTrainLora(outputPath);
      alert(`Training complete! Adapter saved to: ${result.adapter_path}`);
      await refreshStatus();
    } catch (e) {
      alert('Training failed: ' + e);
    }
    isTraining = false;
  }

  async function handleSetThreshold() {
    await trainingLoopSetThreshold(weightFloor);
  }

  async function handleClearCandidates() {
    if (!confirm('Clear all training candidates?')) return;
    await trainingLoopClear();
    await refreshStatus();
  }

  function handleSelectMind(mind) {
    selectedMind = mind;
  }

  function handleAddToTeam(event) {
    const { mind } = event.detail;
    if (!selectedTeam.find(m => m.id === mind.id)) {
      selectedTeam = [...selectedTeam, mind];
      // Also select the mind for discourse
      selectedMind = mind;
    }
  }

  function handleRemoveFromTeam(event) {
    const { mind } = event.detail;
    selectedTeam = selectedTeam.filter(m => m.id !== mind.id);
    // If removed mind was selected, clear selection
    if (selectedMind?.id === mind.id) {
      selectedMind = selectedTeam.length > 0 ? selectedTeam[selectedTeam.length - 1] : null;
    }
  }

  function handleStartDiscourse() {
    dispatch('startDiscourse', { mind: selectedMind });
  }

  function handleGoToServer() {
    dispatch('navigate', { view: 'servers' });
  }

  function handleGoToChat() {
    dispatch('navigate', { view: 'gemma-chat' });
  }

  async function handleStartServer() {
    if (serverStarting) return;
    serverStarting = true;
    try {
      await startInferenceServer('31B');
      await refreshStatus();
    } catch (e) {
      console.error('Failed to start server:', e);
    }
    serverStarting = false;
  }

  function getConfidenceColor(conf) {
    const r = Math.round(255 * (1 - conf));
    const g = Math.round(255 * conf);
    return `rgb(${r}, ${g}, 100)`;
  }

  function getSkillColor(score) {
    // Red (0) → Yellow (0.5) → Green (1.0) using HSL
    // Hue: 0° (red) → 60° (yellow) → 120° (green)
    const hue = score * 120;
    return `hsl(${hue}, 70%, 45%)`;
  }

  // Discourse functions
  async function ensureDiscourse() {
    if (!discourseId) {
      const mindName = selectedMind?.name || 'Unknown Mind';
      const name = `Discourse with ${mindName} - ${new Date().toLocaleString()}`;
      const discourse = await createDiscourse(name);
      discourseId = discourse.id;
    }
    return discourseId;
  }

  async function handleSendMessage() {
    if (!discourseInput.trim() || discourseGenerating || !selectedMind) return;

    const prompt = discourseInput.trim();
    discourseInput = '';

    discourseGenerating = true;
    discourseStreamingText = '';

    // Add user message
    const userMessage = {
      id: `user-${Date.now()}`,
      role: 'user',
      content: prompt,
      timestamp: Date.now()
    };
    discourseMessages = [...discourseMessages, userMessage];

    // Add placeholder for assistant response
    const assistantPlaceholder = {
      id: `assistant-${Date.now()}`,
      role: 'assistant',
      content: '',
      streaming: true,
      signals: null,
      da: null,
      timestamp: Date.now()
    };
    discourseMessages = [...discourseMessages, assistantPlaceholder];

    scrollMessagesToBottom();

    try {
      const currentDiscourseId = await ensureDiscourse();
      const turnIdx = discourseTurnIdx++;

      const onToken = (token, signals) => {
        discourseStreamingText += token;
        // Update placeholder message
        discourseMessages = discourseMessages.map(m =>
          m.id === assistantPlaceholder.id
            ? { ...m, content: discourseStreamingText }
            : m
        );
        scrollMessagesToBottom();
      };

      const onComplete = (response) => {
        // Extract DA signal for training loop
        const daSignal = response.signals?.dopamine_peak || response.signals?.dopamine || 0;
        lastDaSignal = daSignal;

        // Update placeholder with final response
        discourseMessages = discourseMessages.map(m =>
          m.id === assistantPlaceholder.id
            ? {
                ...m,
                content: response.response,
                streaming: false,
                signals: response.signals,
                da: daSignal
              }
            : m
        );

        // Refresh training status to see new candidate
        refreshStatus();
      };

      const onError = (error) => {
        console.error('Discourse generation failed:', error);
        discourseMessages = discourseMessages.filter(m => m.id !== assistantPlaceholder.id);
      };

      await sendPromptStreaming(
        currentDiscourseId,
        prompt,
        turnIdx,
        onToken,
        onComplete,
        onError,
        selectedMind.id,
        selectedMind.name
      );

    } catch (error) {
      console.error('Discourse setup failed:', error);
      discourseMessages = discourseMessages.filter(m => m.id !== assistantPlaceholder.id);
    } finally {
      discourseGenerating = false;
      discourseStreamingText = '';
      scrollMessagesToBottom();
    }
  }

  function scrollMessagesToBottom() {
    setTimeout(() => {
      if (messagesContainer) {
        messagesContainer.scrollTop = messagesContainer.scrollHeight;
      }
    }, 50);
  }

  function handleDiscourseKeydown(event) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      handleSendMessage();
    }
  }

  function clearDiscourse() {
    discourseMessages = [];
    discourseId = null;
    discourseTurnIdx = 0;
    lastDaSignal = null;
  }

  function getDaColor(da) {
    if (da === null || da === undefined) return '#666';
    if (da >= 0.7) return '#4a9';
    if (da >= 0.5) return '#f90';
    return '#f44';
  }
</script>

<div class="emergent-mind">
  <!-- Server Status Bar -->
  <div class="server-status-bar">
    <div class="server-status-left">
      <span class="server-indicator" class:online={serverStatus?.server_status === 'running'}>
        {serverStatus?.server_status === 'running' ? '' : ''}
      </span>
      <span class="server-label">
        {#if serverStatus?.server_status === 'running'}
          Server Online
        {:else if serverStatus?.server_status === 'starting'}
          Starting...
        {:else}
          Server Offline
        {/if}
      </span>
      {#if serverStatus?.loaded_model}
        <span class="server-model">{serverStatus.loaded_model}</span>
      {/if}
    </div>
    <div class="server-status-right">
      {#if serverStatus?.server_status === 'running'}
        <button class="server-action-btn online" on:click={handleGoToChat}>
          Go to Chat
        </button>
      {:else}
        <button
          class="server-action-btn"
          on:click={handleStartServer}
          disabled={serverStarting}
        >
          {serverStarting ? 'Starting...' : 'Start Server'}
        </button>
      {/if}
    </div>
  </div>

  <header class="header">
    <h1>Emergent Mind</h1>
    <p class="subtitle">Train an identity from nothing through Socratic discourse</p>
  </header>

  <!-- Tabs -->
  <nav class="tabs">
    <button class="tab" class:active={activeTab === 'guide'} on:click={() => activeTab = 'guide'}>
      <span class="tab-icon">📋</span> Guide
    </button>
    <button class="tab" class:active={activeTab === 'minds'} on:click={() => activeTab = 'minds'}>
      <span class="tab-icon">🧠</span> Minds
    </button>
    <button
      class="tab discourse-tab"
      class:active={activeTab === 'discourse'}
      class:available={selectedMind && serverStatus?.server_status === 'running'}
      on:click={() => { if (selectedMind) activeTab = 'discourse'; }}
      disabled={!selectedMind}
      title={selectedMind ? `Discourse with ${selectedMind.name}` : 'Select a mind first'}
    >
      <span class="tab-icon">💬</span> Discourse
      {#if selectedMind}
        <span class="tab-mind-indicator">{selectedMind.name.split(' ')[0]}</span>
      {/if}
    </button>
    <button class="tab" class:active={activeTab === 'model'} on:click={() => activeTab = 'model'}>
      <span class="tab-icon">🌱</span> Model
    </button>
    <button class="tab" class:active={activeTab === 'train'} on:click={() => activeTab = 'train'}>
      <span class="tab-icon">⚡</span> Train
    </button>
    <button class="tab" class:active={activeTab === 'visuals'} on:click={() => activeTab = 'visuals'}>
      <span class="tab-icon">🔮</span> Visuals
    </button>
    <button class="tab strange-loops-tab" class:active={activeTab === 'loops'} on:click={() => activeTab = 'loops'}>
      <span class="tab-icon">◉</span> Strange Loops
    </button>
    <button class="tab genotype-tab" class:active={activeTab === 'genotype'} on:click={() => activeTab = 'genotype'}>
      <span class="tab-icon">🧬</span> Genotype
    </button>
  </nav>

  {#if loading}
    <div class="loading">Loading...</div>
  {:else}
    <div class="tab-content">
      <!-- GUIDE TAB -->
      {#if activeTab === 'guide'}
        <div class="guide-tab">
          <header class="guide-header">
            <h2>The 65th Mind</h2>
            <p class="guide-subtitle">Train an emergent identity through discourse with 64 genius minds</p>
            <p class="guide-credit">Architecture by Douglas Hofstadter — Self-reference made visible</p>
          </header>

          <section class="process-section">
            <h3>The Flow</h3>
            <div class="flow-steps">
              <div class="flow-step">
                <span class="flow-icon">🧠</span>
                <span class="flow-label">Select a mind</span>
                <span class="flow-arrow">→</span>
              </div>
              <div class="flow-step">
                <span class="flow-icon">💬</span>
                <span class="flow-label">Discourse in chat</span>
                <span class="flow-arrow">→</span>
              </div>
              <div class="flow-step">
                <span class="flow-icon">📊</span>
                <span class="flow-label">DA signals learning</span>
                <span class="flow-arrow">→</span>
              </div>
              <div class="flow-step">
                <span class="flow-icon">⚡</span>
                <span class="flow-label">Train adapter</span>
                <span class="flow-arrow">→</span>
              </div>
              <div class="flow-step">
                <span class="flow-icon">◉</span>
                <span class="flow-label">Identity emerges</span>
              </div>
            </div>
            <p class="flow-note">The 65th mind shapes what the 64 teach it next — a strange loop.</p>
          </section>

          <section class="flow-section">
            <h3>The Strange Loop</h3>

            <!-- The Paradox -->
            <div class="paradox-box">
              <p class="paradox-text">
                <span class="paradox-highlight">The student becomes the teacher.</span>
                As the model learns from the 64 minds, its emerging preferences shape which responses
                trigger high dopamine — changing what it learns next.
              </p>
            </div>

            <!-- Visual Loop Diagram -->
            <div class="strange-loop-diagram">
              <div class="loop-ring">
                <div class="loop-node top">
                  <span class="loop-icon">🧠</span>
                  <span class="loop-label">64 Minds</span>
                </div>
                <div class="loop-node right">
                  <span class="loop-icon">💬</span>
                  <span class="loop-label">Discourse</span>
                </div>
                <div class="loop-node bottom">
                  <span class="loop-icon">📊</span>
                  <span class="loop-label">DA Signal</span>
                </div>
                <div class="loop-node left">
                  <span class="loop-icon">🔄</span>
                  <span class="loop-label">Training</span>
                </div>
                <div class="loop-center">
                  <span class="center-icon">◉</span>
                  <span class="center-label">65th Mind</span>
                </div>
                <svg class="loop-arrows" viewBox="0 0 200 200">
                  <path d="M 100 20 A 80 80 0 0 1 180 100" fill="none" stroke="#4a9" stroke-width="2" marker-end="url(#arrowhead)"/>
                  <path d="M 180 100 A 80 80 0 0 1 100 180" fill="none" stroke="#4a9" stroke-width="2" marker-end="url(#arrowhead)"/>
                  <path d="M 100 180 A 80 80 0 0 1 20 100" fill="none" stroke="#4a9" stroke-width="2" marker-end="url(#arrowhead)"/>
                  <path d="M 20 100 A 80 80 0 0 1 100 20" fill="none" stroke="#4a9" stroke-width="2" marker-end="url(#arrowhead)"/>
                  <defs>
                    <marker id="arrowhead" markerWidth="10" markerHeight="7" refX="9" refY="3.5" orient="auto">
                      <polygon points="0 0, 10 3.5, 0 7" fill="#4a9"/>
                    </marker>
                  </defs>
                </svg>
              </div>
            </div>

            <!-- Phase Breakdown -->
            <div class="loop-phases">
              <div class="phase">
                <div class="phase-num">1</div>
                <div class="phase-content">
                  <strong>Teach</strong>
                  <span>64 minds present ideas through Socratic dialogue</span>
                </div>
              </div>
              <div class="phase-arrow">→</div>
              <div class="phase">
                <div class="phase-num">2</div>
                <div class="phase-content">
                  <strong>React</strong>
                  <span>Model responds; DA measures learning signal</span>
                </div>
              </div>
              <div class="phase-arrow">→</div>
              <div class="phase">
                <div class="phase-num">3</div>
                <div class="phase-content">
                  <strong>Absorb</strong>
                  <span>High-DA turns become training data</span>
                </div>
              </div>
              <div class="phase-arrow">↺</div>
              <div class="phase highlight">
                <div class="phase-num">∞</div>
                <div class="phase-content">
                  <strong>Loop</strong>
                  <span>Evolved model shapes future signal weights</span>
                </div>
              </div>
            </div>

            <!-- The Key Insight -->
            <div class="insight-box">
              <div class="insight-icon">💡</div>
              <div class="insight-content">
                <strong>The Hofstadter Twist</strong>
                <p>Traditional training: data → model. Strange loop training: data → model → <em>changes what counts as good data</em> → model. The system observes itself learning.</p>
              </div>
            </div>
          </section>

          <section class="emergence-section">
            <h3>Emergence Over Time</h3>
            <div class="emergence-comparison">
              <div class="before">
                <h4>Turn 0</h4>
                <code>Concepts: 0</code>
                <code>Dimensions: 0</code>
                <code>Identity: ∅</code>
              </div>
              <div class="arrow">→→→</div>
              <div class="after">
                <h4>Turn 100+</h4>
                <code>Concepts: 50+</code>
                <code>Dimensions: 10+</code>
                <code>Identity: Emerging</code>
              </div>
            </div>
          </section>

          <!-- System Readiness -->
          <section class="health-card-section">
            <h3>System Readiness</h3>
            <div class="health-indicators">
              <div class="health-indicator">
                <span class="health-dot" class:health-ok={serverStatus?.server_status === 'running'} class:health-warn={serverStatus?.server_status === 'starting'} class:health-off={serverStatus?.server_status !== 'running' && serverStatus?.server_status !== 'starting'}></span>
                <div class="health-detail">
                  <span class="health-label">Inference Server</span>
                  <span class="health-value">{serverStatus?.server_status === 'running' ? (serverStatus?.loaded_model || 'Online') : serverStatus?.server_status === 'starting' ? 'Starting...' : 'Offline'}</span>
                </div>
              </div>
              <div class="health-indicator">
                <span class="health-dot" class:health-ok={lambdaKeyConfigured} class:health-off={!lambdaKeyConfigured}></span>
                <div class="health-detail">
                  <span class="health-label">Lambda API</span>
                  <span class="health-value">{lambdaKeyConfigured ? 'Key configured' : 'Not configured'}</span>
                </div>
              </div>
              <div class="health-indicator">
                <span class="health-dot health-ok"></span>
                <div class="health-detail">
                  <span class="health-label">System Memory</span>
                  <span class="health-value">{serverStatus?.memory ? `${(serverStatus.memory / 1073741824).toFixed(1)} GB used` : 'N/A'}</span>
                </div>
              </div>
            </div>
            <button class="health-link-btn" on:click={() => dispatch('navigate', { view: 'system-health' })}>
              View System Health →
            </button>
          </section>

          <section class="cta-section">
            <button class="cta-button" on:click={() => activeTab = 'minds'}>
              <span class="cta-icon">🧠</span>
              <span class="cta-text">Begin the Discourse</span>
            </button>
            <p class="cta-subtext">Select your first mind and start shaping the 65th</p>
          </section>
        </div>

      <!-- MINDS TAB -->
      {:else if activeTab === 'minds'}
        <div class="minds-tab">
          {#if selectedMind}
            <div class="selected-banner">
              <span class="selected-icon">✓</span>
              <span class="selected-name">{selectedMind.name}</span>
              <button class="clear-btn" on:click={() => selectedMind = null}>Change</button>
              <button class="start-btn" on:click={() => activeTab = 'discourse'}>
                {serverStatus?.server_status === 'running' ? 'Start Discourse' : 'Go to Discourse'} →
              </button>
            </div>
          {/if}

          <!-- Mind Composition - auto-suggests complementary mind teams -->
          <MindComposition
            currentTeam={selectedTeam}
            allMinds={minds}
            {specialtyScores}
            {categories}
            assignments={categoryAssignments}
            {specialties}
            on:addMind={handleAddToTeam}
            on:removeMind={handleRemoveFromTeam}
          />

          <!-- Category filter chips -->
          {#if categories.length > 0}
            <div class="category-filters">
              <button
                class="category-chip"
                class:active={categoryFilter === null}
                on:click={() => categoryFilter = null}
              >All</button>
              {#each categories as cat}
                <button
                  class="category-chip"
                  class:active={categoryFilter === cat.id}
                  style="--cat-color: {cat.color}"
                  on:click={() => handleCategoryClick(cat.id)}
                >
                  <span class="chip-dot" style="background: {cat.color}"></span>
                  {cat.name}
                </button>
              {/each}
            </div>

            {#if visibleSpecialties.length > 0}
              <!-- Specialty Search -->
              <div class="specialty-search-container">
                <div class="specialty-search">
                  <svg class="search-icon" viewBox="0 0 20 20" fill="currentColor">
                    <path fill-rule="evenodd" d="M8 4a4 4 0 100 8 4 4 0 000-8zM2 8a6 6 0 1110.89 3.476l4.817 4.817a1 1 0 01-1.414 1.414l-4.816-4.816A6 6 0 012 8z" clip-rule="evenodd"/>
                  </svg>
                  <input
                    type="text"
                    bind:this={searchInputEl}
                    bind:value={specialtySearch}
                    placeholder="Search specialties..."
                    class="search-input"
                  />
                  {#if specialtySearch}
                    <button class="search-clear" on:click={() => specialtySearch = ''}>
                      <svg viewBox="0 0 20 20" fill="currentColor">
                        <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd"/>
                      </svg>
                    </button>
                  {/if}
                  <span class="search-hint">Cmd+K</span>
                </div>
                {#if specialtySearch && searchFilteredSpecialties.length === 0}
                  <div class="search-no-results">No specialties match "{specialtySearch}"</div>
                {/if}
              </div>

              <div class="specialty-filters">
                <button
                  class="specialty-chip"
                  class:active={specialtyFilter === null && !specialtySearch}
                  on:click={() => { specialtyFilter = null; specialtySearch = ''; }}
                >All Skills</button>
                {#each searchFilteredSpecialties as spec}
                  <button
                    class="specialty-chip"
                    class:active={specialtyFilter === spec.id}
                    class:highlighted={specialtySearch && fuzzyMatch(spec.name, specialtySearch)}
                    on:click={() => { specialtyFilter = specialtyFilter === spec.id ? null : spec.id; specialtySearch = ''; }}
                  >
                    {spec.name}
                  </button>
                {/each}
              </div>

              {#if specialtyFilter}
                <div class="expertise-threshold">
                  <div class="threshold-header">
                    <label for="expertise-slider">Expertise Threshold</label>
                    <span class="threshold-value">{Math.round(expertiseThreshold * 100)}%</span>
                  </div>
                  <div class="threshold-slider-row">
                    <span class="threshold-label low">Exposure</span>
                    <input
                      id="expertise-slider"
                      type="range"
                      min="0.1"
                      max="0.9"
                      step="0.05"
                      bind:value={expertiseThreshold}
                      class="threshold-slider"
                    />
                    <span class="threshold-label high">Expert</span>
                  </div>
                  <div class="threshold-feedback">
                    {matchingMindsCount} mind{matchingMindsCount !== 1 ? 's' : ''} at {Math.round(expertiseThreshold * 100)}%+ proficiency
                  </div>
                </div>

                <!-- Cross-Domain Expertise: Show related specialties in other categories -->
                <CrossDomainExpertise
                  {specialties}
                  scores={scoresArray}
                  {categories}
                  selectedSpecialty={specialtyFilter}
                />
              {/if}
            {/if}
          {/if}

          {#each filteredGroups as group}
            <div class="mind-group">
              <h3 style="color: {group.category.color}; border-bottom-color: {group.category.color}40">
                {group.category.name}
                <span class="group-count">{group.minds.length}</span>
              </h3>
              <div class="minds-grid">
                {#each group.minds as mind}
                  {@const details = getMindDetails(mind.id)}
                  {@const mindSlug = mind.id || mind.slug}
                  {@const catSpecs = specialtiesByCategory[group.category.id] || []}
                  {@const mindScores = specialtyScores[mindSlug] || {}}
                  <button
                    class="mind-card"
                    class:selected={selectedMind?.id === mind.id}
                    style="--card-accent: {group.category.color}"
                    on:click={() => handleSelectMind(mind)}
                  >
                    <div class="mind-card-header">
                      <div class="mind-avatar" style="background: linear-gradient(135deg, {group.category.color}, {group.category.color}99)">
                        {mind.name.split(' ').map(w => w[0]).join('').slice(0, 2)}
                      </div>
                      <div class="mind-info">
                        <span class="mind-name">{mind.name}</span>
                        {#if details?.era}
                          <span class="mind-era">{details.era}</span>
                        {/if}
                      </div>
                      {#if mind.has_identity}
                        <span class="badge">ID</span>
                      {/if}
                    </div>
                    {#if catSpecs.length > 0}
                      <div class="specialty-bars">
                        {#each catSpecs as spec}
                          {@const score = mindScores[spec.id] || 0}
                          <div class="spec-row" title="{spec.name}: {Math.round(score * 100)}%">
                            <span class="spec-label">{spec.name}</span>
                            <div class="spec-track">
                              <div
                                class="spec-fill"
                                style="width: {score * 100}%; background: {getSkillColor(score)}"
                              ></div>
                            </div>
                          </div>
                        {/each}
                      </div>
                    {/if}
                  </button>
                {/each}
              </div>
            </div>
          {/each}
        </div>

      <!-- DISCOURSE TAB -->
      {:else if activeTab === 'discourse'}
        <div class="discourse-tab">
          {#if !selectedMind}
            <div class="discourse-empty">
              <span class="empty-icon">🧠</span>
              <p>Select a mind from the Minds tab to start a discourse.</p>
              <button class="go-to-minds-btn" on:click={() => activeTab = 'minds'}>
                Go to Minds
              </button>
            </div>
          {:else if serverStatus?.server_status !== 'running'}
            <div class="discourse-empty">
              <span class="empty-icon">🔌</span>
              <p>Server is not running. Start the server to begin discourse.</p>
              <button
                class="start-server-btn"
                on:click={handleStartServer}
                disabled={serverStarting}
              >
                {serverStarting ? 'Starting...' : 'Start Server'}
              </button>
            </div>
          {:else}
            <div class="discourse-container">
              <header class="discourse-header">
                <div class="discourse-mind-info">
                  <span class="discourse-mind-name">{selectedMind.name}</span>
                  <span class="discourse-turn-count">{discourseMessages.filter(m => m.role === 'user').length} turns</span>
                </div>
                <div class="discourse-actions">
                  {#if lastDaSignal !== null}
                    <span class="last-da" style="color: {getDaColor(lastDaSignal)}">
                      DA: {(lastDaSignal * 100).toFixed(0)}%
                    </span>
                  {/if}
                  <button class="clear-discourse-btn" on:click={clearDiscourse} disabled={discourseMessages.length === 0}>
                    Clear
                  </button>
                  <button class="change-mind-btn" on:click={() => activeTab = 'minds'}>
                    Change Mind
                  </button>
                </div>
              </header>

              <div class="discourse-messages" bind:this={messagesContainer}>
                {#if discourseMessages.length === 0}
                  <div class="discourse-welcome">
                    <span class="welcome-icon">💬</span>
                    <h3>Discourse with {selectedMind.name}</h3>
                    <p>Ask questions to engage in Socratic dialogue. High-DA responses will be captured for training.</p>
                  </div>
                {:else}
                  {#each discourseMessages as message (message.id)}
                    <div class="discourse-message {message.role}">
                      <div class="message-avatar">
                        {message.role === 'user' ? 'Q' : selectedMind.name.split(' ').map(w => w[0]).join('').slice(0, 2)}
                      </div>
                      <div class="message-content">
                        {#if message.streaming}
                          <span class="streaming-text">{message.content}</span>
                          <span class="cursor">|</span>
                        {:else}
                          {message.content}
                        {/if}
                        {#if message.da !== null && message.da !== undefined}
                          <div class="message-da" style="color: {getDaColor(message.da)}">
                            DA: {(message.da * 100).toFixed(0)}%
                          </div>
                        {/if}
                      </div>
                    </div>
                  {/each}
                {/if}
              </div>

              <div class="discourse-input-area">
                <textarea
                  bind:value={discourseInput}
                  on:keydown={handleDiscourseKeydown}
                  placeholder={discourseGenerating ? 'Generating...' : 'Ask a question... (Enter to send)'}
                  disabled={discourseGenerating}
                  rows="2"
                ></textarea>
                <button
                  class="send-btn"
                  on:click={handleSendMessage}
                  disabled={discourseGenerating || !discourseInput.trim()}
                >
                  {discourseGenerating ? '...' : 'Send'}
                </button>
              </div>
            </div>
          {/if}
        </div>

      <!-- MODEL TAB -->
      {:else if activeTab === 'model'}
        <div class="model-tab">
          <section class="stats-section">
            <h2>Genius Matrix</h2>
            <div class="stats-grid">
              <div class="stat">
                <span class="stat-value">{geniusMatrixStats?.num_minds || 0}</span>
                <span class="stat-label">Minds</span>
              </div>
              <div class="stat">
                <span class="stat-value">{geniusMatrixStats?.num_dimensions || 0}</span>
                <span class="stat-label">Dimensions</span>
              </div>
              <div class="stat">
                <span class="stat-value">v{geniusMatrixStats?.version || 1}</span>
                <span class="stat-label">Version</span>
              </div>
              <div class="stat">
                <span class="stat-value">{modelStats?.turn_count || 0}</span>
                <span class="stat-label">Turns</span>
              </div>
            </div>
          </section>

          <EmergentCapabilities {modelStats} {dimensions} {concepts} />

          <GapAnalysis
            modelDimensions={Object.fromEntries(geniusDimensions.map(d => [d.name, d.value || 0.5]))}
            allMinds={minds}
            {specialtyScores}
            {categories}
            assignments={categoryAssignments}
            on:addToDiscourse={(e) => { selectedMind = e.detail.mind; handleStartDiscourse(); }}
          />

          <section class="concepts-section">
            <h2>Available Minds ({minds.length})</h2>
            {#if minds.length === 0}
              <p class="empty">No minds loaded.</p>
            {:else}
              <div class="concepts-grid">
                {#each minds.slice(0, 30) as mind}
                  <button class="concept-card" class:selected={selectedMind?.id === mind.id} on:click={() => { selectedMind = mind; }}>
                    <div class="concept-tokens">
                      <span class="token mind-name">{mind.name}</span>
                    </div>
                    <span class="concept-count">{mind.era}</span>
                  </button>
                {/each}
              </div>
              {#if minds.length > 30}
                <p class="more">...and {minds.length - 30} more</p>
              {/if}
            {/if}
          </section>

          <section class="dimensions-section">
            <h2>Dimensions ({geniusDimensions.length})</h2>
            {#if geniusDimensions.length === 0}
              <p class="empty">Loading dimensions...</p>
            {:else}
              <div class="dimensions-list">
                {#each geniusDimensions as dim, i}
                  <div class="dimension-row">
                    <span class="dim-id">#{i}</span>
                    <span class="dim-name">{dim.name.replace(/_/g, ' ')}</span>
                    <span class="dim-desc" title={dim.description}>{dim.description.slice(0, 40)}...</span>
                    {#if dim.opposite}
                      <span class="dim-opposite">↔ {dim.opposite}</span>
                    {/if}
                  </div>
                {/each}
              </div>
            {/if}
          </section>

          <div class="model-actions">
            <button on:click={() => refreshStatus()}>Refresh</button>
            <button on:click={() => activeTab = 'visuals'}>View Full Matrix →</button>
          </div>
        </div>

      <!-- TRAIN TAB -->
      {:else if activeTab === 'train'}
        <div class="train-tab">
          <section class="status-section">
            <h2>Training Status</h2>
            <div class="status-grid">
              <div class="status-card" class:active={serverStatus?.server_status === 'running'}>
                <span class="status-icon">{serverStatus?.server_status === 'running' ? '🟢' : '🔴'}</span>
                <span class="status-label">Server</span>
                <span class="status-value">{serverStatus?.server_status || 'unknown'}</span>
              </div>
              <div class="status-card" class:active={trainingStatus?.loop_complete}>
                <span class="status-icon">{trainingStatus?.loop_complete ? '🔄' : '⏸️'}</span>
                <span class="status-label">Loop</span>
                <span class="status-value">{trainingStatus?.training_stats?.turns_processed || 0} turns</span>
              </div>
              <div class="status-card" class:active={readiness?.ready}>
                <span class="status-icon">{readiness?.ready ? '✅' : '⏳'}</span>
                <span class="status-label">Ready</span>
                <span class="status-value">{readiness?.candidates_available || 0} / {readiness?.batch_size || 8}</span>
              </div>
              <div class="status-card">
                <span class="status-icon">📊</span>
                <span class="status-label">Batches</span>
                <span class="status-value">{trainingStatus?.training_stats?.batches_trained || 0}</span>
              </div>
            </div>
          </section>

          <!-- Curriculum Weights - shows teaching influence before training -->
          <CurriculumWeights
            selectedMinds={selectedMind ? [selectedMind] : []}
            {specialtyScores}
            {categories}
            assignments={categoryAssignments}
          />

          <section class="controls-section">
            <h2>Training Controls</h2>

            <div class="control-row">
              <label for="weight-floor">Weight Floor: {weightFloor.toFixed(2)}</label>
              <input id="weight-floor" type="range" min="0.01" max="0.5" step="0.01" bind:value={weightFloor} on:change={handleSetThreshold} />
              <span class="hint">Minimum learning intensity (0 = fully signal-driven)</span>
            </div>

            <div class="control-row">
              <label for="learning-rate">Learning Rate: {learningRate.toFixed(3)}</label>
              <input id="learning-rate" type="range" min="0.001" max="0.1" step="0.001" bind:value={learningRate} on:change={() => emergentSetLearningRate(learningRate)} />
            </div>

            <div class="control-row">
              <label for="exploration-rate">Exploration: {explorationRate.toFixed(2)}</label>
              <input id="exploration-rate" type="range" min="0" max="0.5" step="0.01" bind:value={explorationRate} on:change={() => emergentSetExplorationRate(explorationRate)} />
            </div>
          </section>

          <section class="actions-section">
            <h2>Actions</h2>
            <div class="action-buttons">
              <button
                class="train-btn"
                on:click={handleTrain}
                disabled={!readiness?.ready || isTraining}
              >
                {isTraining ? 'Training...' : 'Train LoRA Adapter'}
              </button>
              <button on:click={handleClearCandidates}>Clear Candidates</button>
              <button on:click={refreshStatus}>Refresh Status</button>
            </div>

            {#if !readiness?.ready}
              <p class="hint">Need {readiness?.batch_size || 8} candidates to train. Currently have {readiness?.candidates_available || 0}.</p>
            {/if}
          </section>
        </div>

      <!-- VISUALS TAB -->
      {:else if activeTab === 'visuals'}
        <div class="visuals-tab">
          <EmergentMindVisuals />
        </div>
      {:else if activeTab === 'loops'}
        <div class="loops-tab">
          <StrangeLoops />
        </div>
      {:else if activeTab === 'genotype'}
        <div class="genotype-tab">
          <GenotypeExplorer />
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .emergent-mind {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: #08080c;
  }

  /* Server Status Bar */
  .server-status-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 24px;
    background: #0a0a10;
    border-bottom: 1px solid #1a1a24;
  }

  .server-status-left {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .server-indicator {
    font-size: 10px;
    line-height: 1;
  }

  .server-indicator.online {
    animation: pulse 2s ease-in-out infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.6; }
  }

  .server-label {
    font-size: 12px;
    color: #888;
    font-weight: 500;
  }

  .server-model {
    font-size: 11px;
    color: #4a9;
    background: rgba(74, 153, 153, 0.15);
    padding: 2px 8px;
    border-radius: 4px;
    font-family: monospace;
  }

  .server-status-right {
    display: flex;
    align-items: center;
  }

  .server-action-btn {
    padding: 6px 14px;
    font-size: 12px;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
    border: 1px solid #333;
    background: #1a1a24;
    color: #ccc;
  }

  .server-action-btn:hover:not(:disabled) {
    background: #2a2a34;
    border-color: #4a9;
  }

  .server-action-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .server-action-btn.online {
    background: rgba(74, 153, 153, 0.2);
    border-color: #4a9;
    color: #4a9;
  }

  .server-action-btn.online:hover {
    background: rgba(74, 153, 153, 0.3);
  }

  .header {
    padding: 20px 24px 0;
    text-align: center;
  }

  .header h1 {
    margin: 0;
    font-size: 24px;
    color: #fff;
  }

  .subtitle {
    margin: 4px 0 0;
    color: #666;
    font-size: 14px;
  }

  /* Tabs */
  .tabs {
    display: flex;
    gap: 4px;
    padding: 16px 24px;
    border-bottom: 1px solid #1a1a24;
  }

  .tab {
    flex: 1;
    padding: 12px 16px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    color: #888;
    font-size: 13px;
    cursor: pointer;
    transition: all 0.2s;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .tab:hover {
    background: #1a1a24;
    color: #ccc;
  }

  .tab.active {
    background: rgba(74, 153, 153, 0.15);
    border-color: #4a9;
    color: #4a9;
  }

  .tab.strange-loops-tab {
    border-color: #6b5b95;
  }

  .tab.strange-loops-tab:hover {
    border-color: #8b7bb5;
    color: #8b7bb5;
  }

  .tab.strange-loops-tab.active {
    background: rgba(107, 91, 149, 0.15);
    border-color: #8b7bb5;
    color: #8b7bb5;
  }

  .tab-icon {
    font-size: 16px;
  }

  .loading {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #666;
  }

  .tab-content {
    flex: 1;
    overflow-y: auto;
    padding: 24px;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  section {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 20px;
    margin-bottom: 20px;
  }

  section h2 {
    margin: 0 0 16px;
    font-size: 16px;
    color: #4a9;
  }

  /* Guide Tab - Flow */
  .flow-steps {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 20px;
    background: #1a1a24;
    border-radius: 12px;
  }

  .flow-step {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .flow-icon {
    font-size: 24px;
  }

  .flow-label {
    font-size: 13px;
    color: #ccc;
  }

  .flow-arrow {
    color: #4a9;
    font-size: 18px;
    margin: 0 4px;
  }

  .flow-note {
    text-align: center;
    font-size: 12px;
    color: #888;
    margin-top: 16px;
    font-style: italic;
  }


  .emergence-comparison {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 32px;
    margin-top: 20px;
    padding-top: 20px;
    border-top: 1px solid #1a1a24;
  }

  .before, .after {
    text-align: center;
  }

  .before h4, .after h4 {
    margin: 0 0 8px;
    font-size: 12px;
    color: #888;
  }

  .before code, .after code {
    display: block;
    font-size: 11px;
    padding: 4px 8px;
    margin: 2px 0;
    border-radius: 4px;
  }

  .before code {
    background: rgba(255, 68, 68, 0.1);
    color: #f88;
  }

  .after code {
    background: rgba(74, 153, 153, 0.1);
    color: #4a9;
  }

  .arrow {
    color: #4a9;
    font-size: 20px;
  }

  /* Guide Header */
  .guide-header {
    text-align: center;
    margin-bottom: 24px;
    padding-bottom: 20px;
    border-bottom: 1px solid #1a1a24;
  }

  .guide-header h2 {
    margin: 0 0 8px;
    font-size: 24px;
    color: #fff;
  }

  .guide-subtitle {
    margin: 0 0 8px;
    font-size: 14px;
    color: #888;
  }

  .guide-credit {
    margin: 0;
    font-size: 11px;
    color: #666;
    font-style: italic;
  }


  /* Strange Loop Diagram */
  .strange-loop-diagram {
    display: flex;
    justify-content: center;
    padding: 20px;
  }

  .loop-ring {
    position: relative;
    width: 220px;
    height: 220px;
  }

  .loop-node {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 8px 12px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    z-index: 2;
  }

  .loop-node.top { top: 0; left: 50%; transform: translateX(-50%); }
  .loop-node.right { top: 50%; right: 0; transform: translateY(-50%); }
  .loop-node.bottom { bottom: 0; left: 50%; transform: translateX(-50%); }
  .loop-node.left { top: 50%; left: 0; transform: translateY(-50%); }

  .loop-icon {
    font-size: 18px;
  }

  .loop-label {
    font-size: 10px;
    color: #888;
  }

  .loop-center {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 12px 16px;
    background: rgba(139, 123, 181, 0.15);
    border: 2px solid #8b7bb5;
    border-radius: 50%;
    z-index: 3;
  }

  .center-icon {
    font-size: 24px;
    color: #8b7bb5;
  }

  .center-label {
    font-size: 10px;
    color: #8b7bb5;
    font-weight: bold;
  }

  .center-name {
    font-size: 14px;
    color: #fff;
    font-weight: 600;
    margin-top: 2px;
  }

  .loop-arrows {
    position: absolute;
    top: 10px;
    left: 10px;
    width: 200px;
    height: 200px;
    z-index: 1;
  }

  .loop-caption {
    text-align: center;
    font-size: 12px;
    color: #666;
    margin-top: 12px;
    font-style: italic;
  }

  /* Paradox Box */
  .paradox-box {
    background: linear-gradient(135deg, rgba(139, 123, 181, 0.15) 0%, rgba(74, 153, 153, 0.1) 100%);
    border: 1px solid rgba(139, 123, 181, 0.3);
    border-radius: 12px;
    padding: 16px 20px;
    margin-bottom: 24px;
  }

  .paradox-text {
    margin: 0;
    font-size: 14px;
    color: #ccc;
    line-height: 1.6;
  }

  .paradox-highlight {
    display: block;
    font-size: 16px;
    font-weight: 600;
    color: #8b7bb5;
    margin-bottom: 8px;
  }

  /* Loop Phases */
  .loop-phases {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px;
    margin: 24px 0;
    padding: 16px;
    background: #1a1a24;
    border-radius: 12px;
  }

  .phase {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
    background: #12121a;
    border: 1px solid #2a2a34;
    border-radius: 8px;
  }

  .phase.highlight {
    border-color: #8b7bb5;
    background: rgba(139, 123, 181, 0.1);
  }

  .phase-num {
    width: 24px;
    height: 24px;
    background: #4a9;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 12px;
    font-weight: bold;
    color: #fff;
    flex-shrink: 0;
  }

  .phase.highlight .phase-num {
    background: #8b7bb5;
  }

  .phase-content {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .phase-content strong {
    font-size: 13px;
    color: #fff;
  }

  .phase-content span {
    font-size: 11px;
    color: #888;
  }

  .phase-arrow {
    color: #4a9;
    font-size: 18px;
    font-weight: bold;
  }

  /* Insight Box */
  .insight-box {
    display: flex;
    gap: 16px;
    padding: 16px 20px;
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid rgba(74, 153, 153, 0.3);
    border-radius: 12px;
    margin-top: 24px;
  }

  .insight-icon {
    font-size: 28px;
    flex-shrink: 0;
  }

  .insight-content {
    flex: 1;
  }

  .insight-content strong {
    display: block;
    font-size: 14px;
    color: #4a9;
    margin-bottom: 6px;
  }

  .insight-content p {
    margin: 0;
    font-size: 13px;
    color: #aaa;
    line-height: 1.5;
  }

  .insight-content em {
    color: #4a9;
    font-style: normal;
    font-weight: 500;
  }

  .emergence-section h3 {
    margin: 0 0 16px;
    font-size: 14px;
    color: #888;
  }

  /* Call to Action */
  /* Health card */
  .health-card-section {
    margin-top: 28px;
    padding: 20px;
    background: var(--bg-secondary, #0d0d12);
    border: 1px solid var(--border-primary, #1a1a24);
    border-radius: 10px;
  }

  .health-card-section h3 {
    font-size: 15px;
    color: var(--text-primary, #fff);
    margin: 0 0 14px 0;
  }

  .health-indicators {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
  }

  .health-indicator {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    flex: 1;
    min-width: 150px;
    padding: 10px 12px;
    background: var(--bg-tertiary, #1a1a24);
    border-radius: 6px;
  }

  .health-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    margin-top: 3px;
    flex-shrink: 0;
    background: #666;
  }

  .health-dot.health-ok {
    background: #4CAF50;
    box-shadow: 0 0 6px rgba(76, 175, 80, 0.5);
  }

  .health-dot.health-warn {
    background: #fa0;
    box-shadow: 0 0 6px rgba(255, 170, 0, 0.5);
  }

  .health-dot.health-off {
    background: #666;
  }

  .health-detail {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .health-label {
    font-size: 11px;
    color: var(--text-muted, #888);
    text-transform: uppercase;
    letter-spacing: 0.3px;
  }

  .health-value {
    font-size: 13px;
    color: var(--text-primary, #fff);
    font-weight: 500;
  }

  .health-link-btn {
    margin-top: 14px;
    padding: 8px 16px;
    background: transparent;
    border: 1px solid var(--border-secondary, #333);
    border-radius: 6px;
    color: var(--accent-primary, #4a9);
    font-size: 13px;
    cursor: pointer;
    transition: background 0.15s, border-color 0.15s;
  }

  .health-link-btn:hover {
    background: rgba(68, 170, 153, 0.08);
    border-color: var(--accent-primary, #4a9);
  }

  .cta-section {
    display: flex;
    flex-direction: column;
    align-items: center;
    margin-top: 32px;
    padding-top: 24px;
    border-top: 1px solid #1a1a24;
  }

  .cta-button {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px 32px;
    background: linear-gradient(135deg, #4a9 0%, #3a8 100%);
    border: none;
    border-radius: 12px;
    color: #fff;
    font-size: 18px;
    font-weight: 600;
    cursor: pointer;
    transition: transform 0.2s, box-shadow 0.2s;
  }

  .cta-button:hover {
    transform: translateY(-2px);
    box-shadow: 0 8px 24px rgba(74, 153, 153, 0.3);
  }

  .cta-icon {
    font-size: 24px;
  }

  .cta-subtext {
    margin-top: 12px;
    font-size: 13px;
    color: #666;
  }

  /* Minds Tab */
  .selected-banner {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    background: rgba(74, 153, 153, 0.15);
    border: 1px solid #4a9;
    border-radius: 8px;
    margin-bottom: 20px;
  }

  .selected-icon {
    color: #4a9;
    font-size: 18px;
  }

  .selected-name {
    flex: 1;
    font-weight: bold;
    color: #fff;
  }

  .clear-btn {
    padding: 6px 12px;
    background: transparent;
    border: 1px solid #666;
    border-radius: 4px;
    color: #888;
    font-size: 12px;
    cursor: pointer;
  }

  .start-btn {
    padding: 6px 16px;
    background: #4a9;
    border: none;
    border-radius: 4px;
    color: #fff;
    font-size: 12px;
    cursor: pointer;
  }

  .category-filters {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 16px;
    padding-bottom: 12px;
    border-bottom: 1px solid #1a1a24;
  }

  .category-chip {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 14px;
    color: #999;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .category-chip:hover {
    border-color: var(--cat-color, #666);
    color: #ccc;
  }

  .category-chip.active {
    border-color: var(--cat-color, #4a9);
    color: #fff;
    background: #2a2a34;
  }

  .chip-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  /* Specialty Search */
  .specialty-search-container {
    margin-bottom: 12px;
  }

  .specialty-search {
    position: relative;
    display: flex;
    align-items: center;
    max-width: 280px;
  }

  .search-icon {
    position: absolute;
    left: 10px;
    width: 14px;
    height: 14px;
    color: #555;
    pointer-events: none;
  }

  .search-input {
    width: 100%;
    padding: 8px 70px 8px 32px;
    background: #12121a;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    color: #ccc;
    font-size: 12px;
    outline: none;
    transition: border-color 0.15s, box-shadow 0.15s;
  }

  .search-input::placeholder {
    color: #555;
  }

  .search-input:focus {
    border-color: #4a9;
    box-shadow: 0 0 0 2px rgba(74, 153, 153, 0.15);
  }

  .search-clear {
    position: absolute;
    right: 50px;
    background: none;
    border: none;
    padding: 4px;
    cursor: pointer;
    color: #555;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: color 0.15s;
  }

  .search-clear:hover {
    color: #888;
  }

  .search-clear svg {
    width: 14px;
    height: 14px;
  }

  .search-hint {
    position: absolute;
    right: 10px;
    font-size: 9px;
    color: #444;
    background: #1a1a24;
    padding: 2px 5px;
    border-radius: 3px;
    border: 1px solid #2a2a34;
    font-family: system-ui, sans-serif;
  }

  .search-no-results {
    margin-top: 8px;
    font-size: 11px;
    color: #666;
    font-style: italic;
  }

  .specialty-filters {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-bottom: 16px;
  }

  .specialty-chip {
    padding: 3px 8px;
    background: #16161e;
    border: 1px solid #2a2a34;
    border-radius: 10px;
    color: #777;
    font-size: 10px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .specialty-chip:hover {
    border-color: #4a9;
    color: #aaa;
  }

  .specialty-chip.active {
    border-color: #4a9;
    background: #1a2a24;
    color: #4a9;
  }

  .specialty-chip.highlighted {
    border-color: #4a9;
    color: #4a9;
    background: rgba(74, 153, 153, 0.1);
  }

  /* Expertise Threshold Slider */
  .expertise-threshold {
    margin: 12px 0 16px;
    padding: 12px 14px;
    background: #12121a;
    border: 1px solid #1a1a24;
    border-radius: 8px;
  }

  .threshold-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
  }

  .threshold-header label {
    font-size: 11px;
    color: #888;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .threshold-value {
    font-size: 14px;
    font-weight: 600;
    color: #4a9;
    font-family: monospace;
  }

  .threshold-slider-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .threshold-label {
    font-size: 9px;
    color: #666;
    width: 50px;
    text-transform: uppercase;
  }

  .threshold-label.low {
    text-align: right;
  }

  .threshold-label.high {
    text-align: left;
  }

  .threshold-slider {
    flex: 1;
    -webkit-appearance: none;
    appearance: none;
    height: 6px;
    background: linear-gradient(to right, #2a4a3a 0%, #4a9 50%, #2a6a4a 100%);
    border-radius: 3px;
    outline: none;
    cursor: pointer;
  }

  .threshold-slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 16px;
    height: 16px;
    background: #4a9;
    border: 2px solid #fff;
    border-radius: 50%;
    cursor: pointer;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.3);
    transition: transform 0.15s ease;
  }

  .threshold-slider::-webkit-slider-thumb:hover {
    transform: scale(1.15);
  }

  .threshold-slider::-moz-range-thumb {
    width: 16px;
    height: 16px;
    background: #4a9;
    border: 2px solid #fff;
    border-radius: 50%;
    cursor: pointer;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.3);
  }

  .threshold-feedback {
    margin-top: 8px;
    font-size: 10px;
    color: #666;
    text-align: center;
  }

  .mind-group {
    margin-bottom: 24px;
  }

  .mind-group h3 {
    margin: 0 0 12px;
    font-size: 13px;
    padding-bottom: 8px;
    border-bottom: 1px solid #1a1a24;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .group-count {
    font-size: 11px;
    color: #666;
    font-weight: normal;
  }

  .minds-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 10px;
  }

  .mind-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.2s;
    text-align: left;
  }

  .mind-card-header {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .mind-card:hover {
    border-color: var(--card-accent, #4a9);
  }

  .mind-card.selected {
    border-color: var(--card-accent, #4a9);
    background: #22222e;
  }

  .mind-avatar {
    width: 36px;
    height: 36px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #fff;
    font-weight: bold;
    font-size: 12px;
    flex-shrink: 0;
  }

  .mind-info {
    flex: 1;
    min-width: 0;
  }

  .mind-name {
    display: block;
    font-size: 12px;
    color: #fff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mind-era {
    display: block;
    font-size: 10px;
    color: #666;
  }

  .badge {
    font-size: 8px;
    padding: 2px 4px;
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
    border-radius: 3px;
  }

  .specialty-bars {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-top: 6px;
    border-top: 1px solid rgba(255,255,255,0.06);
  }

  .spec-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .spec-label {
    font-size: 9px;
    color: rgba(255,255,255,0.5);
    width: 90px;
    flex-shrink: 0;
    text-align: right;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .spec-track {
    flex: 1;
    height: 6px;
    background: rgba(255,255,255,0.06);
    border-radius: 3px;
    overflow: hidden;
  }

  .spec-fill {
    height: 100%;
    border-radius: 3px;
    transition: width 0.3s ease;
    min-width: 2px;
  }

  /* Model Tab */
  .stats-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
  }

  .stat {
    background: rgba(74, 153, 153, 0.1);
    padding: 16px;
    border-radius: 8px;
    text-align: center;
  }

  .stat-value {
    display: block;
    font-size: 28px;
    font-weight: bold;
    color: #4a9;
    font-family: monospace;
  }

  .stat-label {
    display: block;
    font-size: 11px;
    color: #888;
    margin-top: 4px;
  }

  .empty {
    color: #666;
    font-style: italic;
    text-align: center;
    padding: 20px;
  }

  .concepts-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .concept-card {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: #1a1a24;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    cursor: pointer;
    font-family: inherit;
    font-size: inherit;
    color: inherit;
  }

  .concept-tokens {
    display: flex;
    gap: 4px;
  }

  .token {
    font-size: 11px;
    padding: 2px 6px;
    background: rgba(74, 153, 153, 0.2);
    color: #4a9;
    border-radius: 3px;
    font-family: monospace;
  }

  .concept-count {
    font-size: 10px;
    color: #666;
  }

  .more {
    text-align: center;
    color: #666;
    font-size: 12px;
    margin-top: 12px;
  }

  .dimensions-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .dimension-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 8px;
    background: #1a1a24;
    border-radius: 4px;
  }

  .dim-id {
    width: 30px;
    font-size: 10px;
    color: #666;
    font-family: monospace;
  }

  .dim-name {
    width: 120px;
    font-size: 12px;
    color: #f84;
    font-weight: 500;
  }

  .dim-desc {
    flex: 1;
    font-size: 11px;
    color: #888;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dim-opposite {
    font-size: 10px;
    color: #666;
    font-style: italic;
  }

  .concept-card.selected {
    border-color: #f84;
    background: rgba(255, 136, 68, 0.15);
  }

  .mind-name {
    font-weight: 500;
  }

  .model-actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }

  .model-actions button {
    padding: 8px 16px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #ccc;
    font-size: 12px;
    cursor: pointer;
  }

  .model-actions button:hover {
    background: #2a2a34;
  }

  /* Train Tab */
  .status-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
  }

  .status-card {
    background: #1a1a24;
    padding: 16px;
    border-radius: 8px;
    text-align: center;
    border: 1px solid #2a2a34;
  }

  .status-card.active {
    border-color: #4a9;
  }

  .status-icon {
    display: block;
    font-size: 20px;
    margin-bottom: 8px;
  }

  .status-label {
    display: block;
    font-size: 10px;
    color: #666;
    text-transform: uppercase;
  }

  .status-value {
    display: block;
    font-size: 14px;
    color: #ccc;
    margin-top: 4px;
  }

  .control-row {
    margin-bottom: 16px;
  }

  .control-row label {
    display: block;
    font-size: 13px;
    color: #ccc;
    margin-bottom: 8px;
  }

  .control-row input[type="range"] {
    width: 100%;
  }

  .hint {
    font-size: 11px;
    color: #666;
    margin-top: 4px;
  }

  .action-buttons {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }

  .action-buttons button {
    padding: 10px 20px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #ccc;
    font-size: 13px;
    cursor: pointer;
  }

  .train-btn {
    background: linear-gradient(135deg, #4a9, #3a8) !important;
    border: none !important;
    color: #fff !important;
    font-weight: bold;
  }

  .train-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .visuals-tab {
    /* Fill available space without breaking out of container */
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    /* Compensate for parent padding using negative margins carefully */
    margin: -24px;
    margin-top: 0;
    height: calc(100% + 24px);
  }

  .visuals-tab :global(.visuals-container) {
    flex: 1;
    min-height: 0;
    height: 100%;
  }

  .loops-tab {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    overflow: auto;
  }

  .genotype-tab {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    overflow: auto;
  }

  .tab.genotype-tab-btn {
    border-color: #6b9b55;
  }

  .tab.genotype-tab:hover {
    border-color: #8bbb75;
    color: #8bbb75;
  }

  .tab.genotype-tab.active {
    background: rgba(107, 155, 85, 0.15);
    border-color: #8bbb75;
    color: #8bbb75;
  }

  @media (max-width: 768px) {
    .stats-grid, .status-grid {
      grid-template-columns: repeat(2, 1fr);
    }

    .tabs {
      flex-wrap: wrap;
    }

    .tab {
      flex: 1 1 45%;
    }
  }

  /* Discourse Tab Styles */
  .tab.discourse-tab {
    position: relative;
  }

  .tab.discourse-tab:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .tab.discourse-tab.available {
    border-color: #4a9;
  }

  .tab.discourse-tab.active {
    background: rgba(74, 153, 153, 0.15);
    border-color: #4a9;
    color: #4a9;
  }

  .tab-mind-indicator {
    font-size: 9px;
    padding: 1px 4px;
    background: rgba(74, 153, 153, 0.3);
    border-radius: 3px;
    margin-left: 4px;
  }

  .discourse-tab {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .discourse-empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    color: #666;
    text-align: center;
    padding: 40px;
  }

  .discourse-empty .empty-icon {
    font-size: 48px;
  }

  .discourse-empty p {
    margin: 0;
    font-size: 14px;
    max-width: 300px;
  }

  .go-to-minds-btn,
  .start-server-btn {
    padding: 10px 24px;
    background: #4a9;
    border: none;
    border-radius: 8px;
    color: #fff;
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
    transition: transform 0.15s, box-shadow 0.15s;
  }

  .go-to-minds-btn:hover,
  .start-server-btn:hover {
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(74, 153, 153, 0.3);
  }

  .start-server-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
    transform: none;
    box-shadow: none;
  }

  .discourse-container {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    overflow: hidden;
  }

  .discourse-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 1px solid #1a1a24;
    background: rgba(255, 255, 255, 0.02);
  }

  .discourse-mind-info {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .discourse-mind-name {
    font-size: 14px;
    font-weight: 600;
    color: #fff;
  }

  .discourse-turn-count {
    font-size: 11px;
    color: #666;
    padding: 2px 8px;
    background: rgba(255, 255, 255, 0.05);
    border-radius: 4px;
  }

  .discourse-actions {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .last-da {
    font-size: 12px;
    font-weight: 600;
    font-family: monospace;
  }

  .clear-discourse-btn,
  .change-mind-btn {
    padding: 4px 12px;
    background: transparent;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    font-size: 11px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .clear-discourse-btn:hover,
  .change-mind-btn:hover {
    border-color: #666;
    color: #ccc;
  }

  .clear-discourse-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .discourse-messages {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .discourse-welcome {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    color: #666;
    text-align: center;
  }

  .discourse-welcome .welcome-icon {
    font-size: 36px;
  }

  .discourse-welcome h3 {
    margin: 0;
    font-size: 16px;
    color: #888;
  }

  .discourse-welcome p {
    margin: 0;
    font-size: 13px;
    max-width: 350px;
    line-height: 1.5;
  }

  .discourse-message {
    display: flex;
    gap: 12px;
  }

  .discourse-message.user {
    flex-direction: row;
  }

  .discourse-message.assistant {
    flex-direction: row;
  }

  .message-avatar {
    width: 32px;
    height: 32px;
    border-radius: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 11px;
    font-weight: bold;
    flex-shrink: 0;
  }

  .discourse-message.user .message-avatar {
    background: #2a2a3a;
    color: #888;
  }

  .discourse-message.assistant .message-avatar {
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    color: #fff;
  }

  .message-content {
    flex: 1;
    padding: 10px 14px;
    border-radius: 8px;
    font-size: 14px;
    line-height: 1.5;
    position: relative;
  }

  .discourse-message.user .message-content {
    background: #1a1a24;
    color: #aaa;
  }

  .discourse-message.assistant .message-content {
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid rgba(74, 153, 153, 0.2);
    color: #ccc;
  }

  .streaming-text {
    color: #ccc;
  }

  .cursor {
    color: #4a9;
    animation: cursorBlink 0.8s infinite;
  }

  @keyframes cursorBlink {
    0%, 49% { opacity: 1; }
    50%, 100% { opacity: 0; }
  }

  .message-da {
    margin-top: 8px;
    padding-top: 8px;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
    font-size: 11px;
    font-family: monospace;
    font-weight: 600;
  }

  .discourse-input-area {
    display: flex;
    gap: 12px;
    padding: 16px;
    border-top: 1px solid #1a1a24;
    background: rgba(255, 255, 255, 0.02);
  }

  .discourse-input-area textarea {
    flex: 1;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 8px;
    padding: 12px;
    color: #fff;
    font-size: 14px;
    resize: none;
    font-family: inherit;
  }

  .discourse-input-area textarea:focus {
    outline: none;
    border-color: #4a9;
  }

  .discourse-input-area textarea:disabled {
    opacity: 0.5;
  }

  .discourse-input-area .send-btn {
    padding: 12px 24px;
    background: linear-gradient(135deg, #4a9 0%, #2a8 100%);
    border: none;
    border-radius: 8px;
    color: #fff;
    font-weight: bold;
    cursor: pointer;
    transition: transform 0.1s;
  }

  .discourse-input-area .send-btn:hover:not(:disabled) {
    transform: scale(1.02);
  }

  .discourse-input-area .send-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
