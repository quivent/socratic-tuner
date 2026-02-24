<script>
  /**
   * Gap Analysis - Identifies capability gaps and recommends minds to fill them
   * Shows gaps between current model dimensions and target profile, suggesting teachers.
   */
  import { createEventDispatcher } from 'svelte';

  export let modelDimensions = {};      // { dimension_id: value }
  export let targetProfile = null;      // { dimension_id: target } or null for uniform 0.7
  export let allMinds = [];             // Mind objects
  export let specialtyScores = {};      // mind_slug -> { specialty_id: score }
  export let categories = [];           // Category objects
  export let assignments = {};          // mind_slug -> category_id

  const dispatch = createEventDispatcher();

  // Default target: uniform 0.7 for all dimensions
  $: effectiveTarget = targetProfile || Object.fromEntries(
    Object.keys(modelDimensions).map(k => [k, 0.7])
  );

  // Compute gaps: gap = max(0, target - current)
  $: gaps = Object.entries(effectiveTarget)
    .map(([dim, target]) => ({
      dimension: dim,
      current: modelDimensions[dim] || 0,
      target,
      gap: Math.max(0, target - (modelDimensions[dim] || 0))
    }))
    .filter(g => g.gap > 0.05)
    .sort((a, b) => b.gap - a.gap)
    .slice(0, 5);

  // Find minds who score high in a dimension/specialty area
  function getRecommendedMinds(dimension, limit = 2) {
    const scored = allMinds.map(mind => {
      const mindScores = specialtyScores[mind.id] || {};
      // Find specialty matching dimension name (fuzzy)
      const dimLower = dimension.toLowerCase().replace(/_/g, '-');
      const matchScore = Object.entries(mindScores)
        .filter(([specId]) => specId.includes(dimLower) || dimLower.includes(specId.split('-')[0]))
        .reduce((max, [, s]) => Math.max(max, s), 0);
      return { mind, score: matchScore || mindScores[dimension] || 0 };
    }).filter(m => m.score > 0.5)
      .sort((a, b) => b.score - a.score)
      .slice(0, limit);
    return scored;
  }

  function addToDiscourse(mind) {
    dispatch('addToDiscourse', { mind: mind.mind });
  }

  function getCategoryColor(mindId) {
    const catId = assignments[mindId];
    const cat = categories.find(c => c.id === catId);
    return cat?.color || '#666';
  }
</script>

<div class="gap-analysis">
  <header>
    <h3>Capability Gaps</h3>
    <p class="subtitle">Identify weaknesses and recommended teachers</p>
  </header>

  {#if gaps.length === 0}
    <p class="no-gaps">No significant gaps detected. Model meets target profile.</p>
  {:else}
    <div class="gaps-list">
      {#each gaps as { dimension, current, target, gap }}
        {@const recommendations = getRecommendedMinds(dimension)}
        <div class="gap-row">
          <div class="gap-header">
            <span class="dim-name">{dimension.replace(/_/g, ' ')}</span>
            <span class="gap-value">-{(gap * 100).toFixed(0)}%</span>
          </div>
          <div class="gap-bar">
            <div class="bar-track">
              <div class="bar-current" style="width: {current * 100}%"></div>
              <div class="bar-target" style="left: {target * 100}%"></div>
            </div>
            <div class="bar-labels">
              <span class="current-label">{(current * 100).toFixed(0)}%</span>
              <span class="target-label">{(target * 100).toFixed(0)}%</span>
            </div>
          </div>
          {#if recommendations.length > 0}
            <div class="recommendations">
              {#each recommendations as rec}
                <div class="rec-mind" style="--mind-color: {getCategoryColor(rec.mind.id)}">
                  <span class="mind-name">{rec.mind.name}</span>
                  <span class="mind-score">{(rec.score * 100).toFixed(0)}%</span>
                  <button class="add-btn" on:click={() => addToDiscourse(rec)}>+ Discourse</button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .gap-analysis {
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 12px;
    padding: 16px;
    margin-bottom: 20px;
  }
  header h3 { margin: 0; font-size: 14px; color: #f84; }
  .subtitle { margin: 2px 0 12px; font-size: 11px; color: #666; }
  .no-gaps { color: #4a9; font-size: 12px; text-align: center; padding: 16px; }
  .gaps-list { display: flex; flex-direction: column; gap: 14px; }
  .gap-row { padding: 10px; background: #1a1a24; border-radius: 8px; border-left: 3px solid #f84; }
  .gap-header { display: flex; justify-content: space-between; margin-bottom: 6px; }
  .dim-name { font-size: 12px; color: #ccc; text-transform: capitalize; }
  .gap-value { font-size: 11px; color: #f84; font-weight: 600; }
  .gap-bar { margin-bottom: 8px; }
  .bar-track { position: relative; height: 8px; background: #2a2a34; border-radius: 4px; overflow: visible; }
  .bar-current { height: 100%; background: linear-gradient(90deg, #f44, #f84); border-radius: 4px; transition: width 0.3s; }
  .bar-target { position: absolute; top: -2px; width: 2px; height: 12px; background: #4a9; border-radius: 1px; }
  .bar-labels { display: flex; justify-content: space-between; margin-top: 2px; }
  .current-label { font-size: 9px; color: #f84; }
  .target-label { font-size: 9px; color: #4a9; }
  .recommendations { display: flex; flex-direction: column; gap: 6px; margin-top: 6px; padding-top: 8px; border-top: 1px solid #2a2a34; }
  .rec-mind { display: flex; align-items: center; gap: 8px; padding: 6px 8px; background: rgba(74, 153, 153, 0.08); border-radius: 4px; border-left: 2px solid var(--mind-color); }
  .mind-name { flex: 1; font-size: 11px; color: #ccc; }
  .mind-score { font-size: 10px; color: #4a9; font-family: monospace; }
  .add-btn { padding: 3px 8px; background: transparent; border: 1px solid #4a9; border-radius: 3px; color: #4a9; font-size: 9px; cursor: pointer; transition: all 0.15s; }
  .add-btn:hover { background: rgba(74, 153, 153, 0.2); }
</style>
