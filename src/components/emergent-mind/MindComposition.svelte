<script>
  /**
   * MindComposition - Auto-suggests complementary mind teams for Socratic discourse
   * Scores candidates by coverage gain minus redundancy penalty
   */
  import { createEventDispatcher } from 'svelte';

  export let currentTeam = [];
  export let allMinds = [];
  export let specialtyScores = {};
  export let categories = [];
  export let assignments = {};
  export let specialties = [];

  const dispatch = createEventDispatcher();

  let collapsed = false;
  const TARGET_COVERAGE = 0.75;
  const MAX_SUGGESTIONS = 3;

  // Get all specialty IDs
  $: allSpecialtyIds = specialties.map(s => s.id);

  // Calculate current team's coverage
  $: teamCoverage = calculateTeamCoverage(currentTeam);
  $: coveragePercent = allSpecialtyIds.length > 0
    ? (teamCoverage.covered / allSpecialtyIds.length) * 100
    : 0;

  // Generate suggestions
  $: suggestions = generateSuggestions(currentTeam, allMinds, 3);

  function calculateTeamCoverage(team) {
    const covered = new Set();
    for (const mind of team) {
      const scores = specialtyScores[mind.id] || {};
      for (const [specId, score] of Object.entries(scores)) {
        if (score >= 0.3) covered.add(specId);
      }
    }
    return { covered: covered.size, specialties: covered };
  }

  function getMindStrengths(mindId) {
    const scores = specialtyScores[mindId] || {};
    return Object.entries(scores)
      .filter(([_, score]) => score >= 0.5)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 3)
      .map(([specId, score]) => {
        const spec = specialties.find(s => s.id === specId);
        return { name: spec?.name || specId, score };
      });
  }

  function scoreCandidateMind(mind, teamSpecialties) {
    const mindScores = specialtyScores[mind.id] || {};
    let coverageGain = 0;
    let redundancy = 0;

    for (const [specId, score] of Object.entries(mindScores)) {
      if (score >= 0.3) {
        if (!teamSpecialties.has(specId)) {
          coverageGain += score;
        } else {
          redundancy += score * 0.5;
        }
      }
    }

    return coverageGain - redundancy;
  }

  function generateSuggestions(team, minds, limit) {
    const teamIds = new Set(team.map(m => m.id));
    const { specialties: teamSpecs } = calculateTeamCoverage(team);

    const candidates = minds
      .filter(m => !teamIds.has(m.id))
      .map(mind => ({
        mind,
        score: scoreCandidateMind(mind, teamSpecs),
        coverageGain: calculateCoverageGain(mind, teamSpecs),
        category: getCategoryForMind(mind.id),
        strengths: getMindStrengths(mind.id)
      }))
      .filter(c => c.score > 0)
      .sort((a, b) => b.score - a.score)
      .slice(0, limit);

    return candidates;
  }

  function calculateCoverageGain(mind, teamSpecs) {
    const scores = specialtyScores[mind.id] || {};
    let newCoverage = 0;
    for (const [specId, score] of Object.entries(scores)) {
      if (score >= 0.3 && !teamSpecs.has(specId)) {
        newCoverage++;
      }
    }
    return allSpecialtyIds.length > 0
      ? (newCoverage / allSpecialtyIds.length) * 100
      : 0;
  }

  function getCategoryForMind(mindId) {
    const catId = assignments[mindId];
    return categories.find(c => c.id === catId) || null;
  }

  function handleAdd(mind) {
    dispatch('addMind', { mind });
  }

  function handleRemove(mind) {
    dispatch('removeMind', { mind });
  }
</script>

<div class="mind-composition" class:collapsed>
  <button class="header" on:click={() => collapsed = !collapsed}>
    <span class="title">Mind Composition</span>
    <span class="toggle">{collapsed ? '+' : '-'}</span>
  </button>

  {#if !collapsed}
    <div class="content">
      <!-- Current Team -->
      <div class="team-section">
        <div class="team-chips">
          {#if currentTeam.length === 0}
            <span class="empty-hint">No minds selected</span>
          {:else}
            {#each currentTeam as mind}
              {@const cat = getCategoryForMind(mind.id)}
              <span class="team-chip" style="--chip-color: {cat?.color || '#4a9'}">
                {mind.name}
                <button class="remove-btn" on:click|stopPropagation={() => handleRemove(mind)}>x</button>
              </span>
            {/each}
          {/if}
        </div>
      </div>

      <!-- Coverage Progress -->
      <div class="coverage-section">
        <div class="coverage-label">
          <span>Coverage</span>
          <span class="coverage-value">{coveragePercent.toFixed(0)}% / {(TARGET_COVERAGE * 100).toFixed(0)}%</span>
        </div>
        <div class="coverage-track">
          <div class="coverage-fill" style="width: {Math.min(coveragePercent, 100)}%"></div>
          <div class="coverage-target" style="left: {TARGET_COVERAGE * 100}%"></div>
        </div>
      </div>

      <!-- Suggestions -->
      {#if suggestions.length > 0}
        <div class="suggestions-section">
          <span class="suggestions-label">Suggested additions</span>
          {#each suggestions as { mind, coverageGain, category, strengths }}
            <button class="suggestion-card" on:click={() => handleAdd(mind)}>
              <div class="suggestion-header">
                <span class="suggestion-name">{mind.name}</span>
                {#if category}
                  <span class="suggestion-cat" style="color: {category.color}">{category.name}</span>
                {/if}
                <span class="suggestion-gain">+{coverageGain.toFixed(0)}%</span>
              </div>
              {#if strengths.length > 0}
                <div class="suggestion-strengths">
                  {#each strengths as { name }}
                    <span class="strength-tag">{name}</span>
                  {/each}
                </div>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .mind-composition {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    margin-bottom: 16px;
    overflow: hidden;
  }

  .header {
    width: 100%;
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 10px 14px;
    background: transparent;
    border: none;
    color: #4a9;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .header:hover { background: rgba(74, 153, 153, 0.05); }
  .toggle { font-size: 14px; color: #666; }
  .content { padding: 0 14px 14px; }

  .team-section { margin-bottom: 12px; }
  .team-chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .empty-hint { font-size: 11px; color: #555; font-style: italic; }

  .team-chip {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    background: rgba(74, 153, 153, 0.1);
    border: 1px solid var(--chip-color, #4a9);
    border-radius: 12px;
    font-size: 11px;
    color: #ccc;
  }

  .remove-btn {
    background: none;
    border: none;
    color: #666;
    font-size: 10px;
    cursor: pointer;
    padding: 0 2px;
    line-height: 1;
  }

  .remove-btn:hover { color: #f66; }

  .coverage-section { margin-bottom: 12px; }
  .coverage-label {
    display: flex;
    justify-content: space-between;
    font-size: 10px;
    color: #666;
    margin-bottom: 4px;
  }

  .coverage-value { color: #4a9; font-family: monospace; }

  .coverage-track {
    position: relative;
    height: 6px;
    background: #1a1a24;
    border-radius: 3px;
    overflow: visible;
  }

  .coverage-fill {
    height: 100%;
    background: linear-gradient(90deg, #4a9, #3a8);
    border-radius: 3px;
    transition: width 0.3s ease;
  }

  .coverage-target {
    position: absolute;
    top: -2px;
    width: 2px;
    height: 10px;
    background: #fff;
    border-radius: 1px;
    opacity: 0.5;
  }

  .suggestions-section { display: flex; flex-direction: column; gap: 6px; }
  .suggestions-label { font-size: 10px; color: #555; margin-bottom: 2px; }

  .suggestion-card {
    width: 100%;
    text-align: left;
    padding: 8px 10px;
    background: #12121a;
    border: 1px solid #2a2a34;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .suggestion-card:hover {
    border-color: #4a9;
    background: #1a1a24;
  }

  .suggestion-header {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .suggestion-name { font-size: 12px; color: #ddd; flex: 1; }
  .suggestion-cat { font-size: 9px; }
  .suggestion-gain {
    font-size: 11px;
    color: #4a9;
    font-weight: 600;
    font-family: monospace;
  }

  .suggestion-strengths {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 6px;
  }

  .strength-tag {
    font-size: 9px;
    padding: 2px 6px;
    background: rgba(74, 153, 153, 0.15);
    color: #888;
    border-radius: 8px;
  }
</style>
