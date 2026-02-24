<script>
  /**
   * Cross-Domain Expertise - Surfaces connections between specialties across categories
   *
   * Inspired by:
   * - Douglas Hofstadter: Finding deep structural analogies between domains
   * - Buckminster Fuller: Synergetics and cross-domain pattern recognition
   *
   * Algorithm: Combines fuzzy name matching with semantic similarity based on
   * shared high-scoring minds to detect related expertise across categories.
   */

  export let specialties = [];      // All sub-specialties: { id, category_id, name }
  export let scores = [];           // All scores: { mind_slug, specialty_id, score }
  export let categories = [];       // All categories: { id, name, color }
  export let selectedSpecialty = null;  // Currently selected specialty ID

  // Build lookup structures
  $: scoresBySpecialty = scores.reduce((acc, s) => {
    if (!acc[s.specialty_id]) acc[s.specialty_id] = {};
    acc[s.specialty_id][s.mind_slug] = s.score;
    return acc;
  }, {});

  $: categoryMap = Object.fromEntries(categories.map(c => [c.id, c]));
  $: specialtyMap = Object.fromEntries(specialties.map(s => [s.id, s]));

  // Semantic similarity keywords for specialty matching
  const semanticClusters = {
    'learning': ['learning-theory', 'reinforcement-learning', 'behavioral-cognition', 'molecular-synaptic'],
    'theory': ['theoretical-foundations', 'formal-systems', 'eng-theory', 'quantum-formalism', 'consciousness-mind'],
    'systems': ['systems-programming', 'systems-integration', 'systems-theory', 'eng-systems-arch'],
    'computation': ['computational-physics', 'computational-neuro', 'computational-logic', 'algorithms-analysis'],
    'consciousness': ['consciousness-mind', 'consciousness-self', 'hierarchical-emergence'],
    'architecture': ['neural-arch', 'hardware-architecture', 'eng-systems-arch'],
  };

  // Compute cross-domain connections for a specialty
  function findCrossDomainLinks(specId) {
    if (!specId || !specialtyMap[specId]) return [];
    const spec = specialtyMap[specId];
    const specCategory = spec.category_id;
    const specScores = scoresBySpecialty[specId] || {};

    // Find specialties in OTHER categories that share high-scoring minds
    const connections = [];

    for (const otherSpec of specialties) {
      if (otherSpec.category_id === specCategory) continue; // Skip same category

      const otherScores = scoresBySpecialty[otherSpec.id] || {};
      const sharedMinds = [];
      let similarityScore = 0;

      // Find minds with high scores in both specialties
      for (const [mind, score] of Object.entries(specScores)) {
        const otherScore = otherScores[mind] || 0;
        if (score >= 0.6 && otherScore >= 0.6) {
          sharedMinds.push({ mind, score: Math.min(score, otherScore) });
          similarityScore += score * otherScore;
        }
      }

      // Add semantic similarity bonus
      const semanticBonus = computeSemanticSimilarity(specId, otherSpec.id);
      similarityScore += semanticBonus * 0.3;

      if (sharedMinds.length > 0 || semanticBonus > 0.5) {
        connections.push({
          specialty: otherSpec,
          category: categoryMap[otherSpec.category_id],
          sharedMinds: sharedMinds.sort((a, b) => b.score - a.score).slice(0, 3),
          similarity: similarityScore,
          semantic: semanticBonus > 0.5
        });
      }
    }

    return connections.sort((a, b) => b.similarity - a.similarity).slice(0, 5);
  }

  // Semantic similarity via cluster membership
  function computeSemanticSimilarity(specId1, specId2) {
    for (const [, members] of Object.entries(semanticClusters)) {
      if (members.includes(specId1) && members.includes(specId2)) {
        return 1.0;
      }
    }
    // Fuzzy name matching fallback
    const name1 = (specialtyMap[specId1]?.name || '').toLowerCase();
    const name2 = (specialtyMap[specId2]?.name || '').toLowerCase();
    const words1 = new Set(name1.split(/\s+/));
    const words2 = new Set(name2.split(/\s+/));
    const intersection = [...words1].filter(w => words2.has(w) && w.length > 3);
    return intersection.length > 0 ? 0.6 : 0;
  }

  $: crossDomainLinks = findCrossDomainLinks(selectedSpecialty);
</script>

{#if selectedSpecialty && crossDomainLinks.length > 0}
  <div class="cross-domain-panel">
    <h4>Cross-Domain Expertise</h4>
    <p class="description">Minds who excel in related areas across different domains</p>

    <div class="connections">
      {#each crossDomainLinks as link}
        <div class="connection" style="--cat-color: {link.category?.color || '#666'}">
          <div class="connection-header">
            <span class="cat-badge" style="background: {link.category?.color}20; color: {link.category?.color}">
              {link.category?.name}
            </span>
            <span class="spec-name">{link.specialty.name}</span>
            {#if link.semantic}
              <span class="semantic-tag" title="Conceptually related">~</span>
            {/if}
          </div>
          {#if link.sharedMinds.length > 0}
            <div class="shared-minds">
              {#each link.sharedMinds as { mind, score }}
                <span class="mind-chip" title="{mind}: {Math.round(score * 100)}%">
                  {mind.split('-').map(w => w[0].toUpperCase()).join('')}
                </span>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .cross-domain-panel {
    margin-top: 16px;
    padding: 12px;
    background: rgba(74, 153, 153, 0.05);
    border: 1px solid rgba(74, 153, 153, 0.2);
    border-radius: 8px;
  }

  h4 {
    margin: 0 0 4px;
    font-size: 12px;
    color: #4a9;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .description {
    margin: 0 0 12px;
    font-size: 11px;
    color: #666;
  }

  .connections {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .connection {
    padding: 8px 10px;
    background: #1a1a24;
    border-radius: 6px;
    border-left: 3px solid var(--cat-color);
  }

  .connection-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }

  .cat-badge {
    font-size: 9px;
    padding: 2px 6px;
    border-radius: 10px;
    font-weight: 500;
  }

  .spec-name {
    font-size: 12px;
    color: #ccc;
    flex: 1;
  }

  .semantic-tag {
    font-size: 14px;
    color: #4a9;
    cursor: help;
  }

  .shared-minds {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }

  .mind-chip {
    font-size: 9px;
    padding: 2px 5px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 3px;
    color: #888;
    cursor: default;
  }

  .mind-chip:hover {
    background: rgba(255, 255, 255, 0.12);
    color: #aaa;
  }
</style>
