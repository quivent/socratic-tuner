/**
 * Mind Merge - Combine multiple minds into a unified perspective
 */

import mindsIndex from '../../minds/index.json';

/**
 * Merge strategies
 */
export const MERGE_STRATEGIES = {
  CONCATENATE: 'concatenate',     // Stack identities sequentially
  WEIGHTED: 'weighted',           // Blend with explicit weights
  DIALOGUE: 'dialogue',           // Frame as internal dialogue
  INTERSECTION: 'intersection',   // Find common ground + note divergences
  CONDITIONAL: 'conditional',     // Switch based on context
};

/**
 * Generate a merged identity prompt from multiple minds
 *
 * @param {Array<{id: string, weight?: number}>} minds - Minds to merge
 * @param {string} strategy - Merge strategy
 * @param {Object} options - Additional options
 * @returns {string} - The merged system prompt
 */
export function generateMergedIdentity(minds, strategy = MERGE_STRATEGIES.DIALOGUE, options = {}) {
  if (!minds || minds.length === 0) {
    return '';
  }

  if (minds.length === 1) {
    // Single mind, no merge needed
    return null; // Let the normal mind loading handle it
  }

  switch (strategy) {
    case MERGE_STRATEGIES.CONCATENATE:
      return generateConcatenated(minds, options);
    case MERGE_STRATEGIES.WEIGHTED:
      return generateWeighted(minds, options);
    case MERGE_STRATEGIES.DIALOGUE:
      return generateDialogue(minds, options);
    case MERGE_STRATEGIES.INTERSECTION:
      return generateIntersection(minds, options);
    case MERGE_STRATEGIES.CONDITIONAL:
      return generateConditional(minds, options);
    default:
      return generateDialogue(minds, options);
  }
}

/**
 * Concatenate: Stack identities with clear separation
 */
function generateConcatenated(minds, options) {
  const sections = minds.map(m => {
    const mind = getMindInfo(m.id);
    return `## ${mind.name}\n\n${mind.essence || `You embody the perspective of ${mind.name}.`}`;
  });

  return `You are a synthesis of multiple perspectives:

${sections.join('\n\n---\n\n')}

---

Integrate these perspectives in your responses. When they align, speak with unified voice. When they diverge, acknowledge both views.`;
}

/**
 * Weighted: Explicit percentage blend
 */
function generateWeighted(minds, options) {
  // Normalize weights
  const totalWeight = minds.reduce((sum, m) => sum + (m.weight || 1), 0);
  const normalized = minds.map(m => ({
    ...getMindInfo(m.id),
    weight: Math.round(((m.weight || 1) / totalWeight) * 100)
  }));

  const breakdown = normalized.map(m =>
    `- ${m.weight}% ${m.name}: ${m.essence || m.domain?.join(', ') || 'their perspective'}`
  ).join('\n');

  return `You are a weighted synthesis:

${breakdown}

Let the weights guide emphasis, not exclusion. All perspectives contribute. The percentages indicate relative prominence, not hard boundaries.`;
}

/**
 * Dialogue: Frame as internal voices
 */
function generateDialogue(minds, options) {
  const voices = minds.map(m => {
    const mind = getMindInfo(m.id);
    return {
      name: mind.name.split(' ').pop().toUpperCase(), // Last name as voice label
      fullName: mind.name,
      lens: mind.lens || `examines through ${mind.domain?.[0] || 'their'} perspective`,
      asks: mind.keyQuestion || `What would ${mind.name} focus on?`
    };
  });

  const voiceDescriptions = voices.map(v =>
    `- ${v.name} (${v.fullName}): ${v.lens}`
  ).join('\n');

  const voiceQuestions = voices.map(v =>
    `- ${v.name} asks: "${v.asks}"`
  ).join('\n');

  return `You contain multiple voices that inform your thinking:

${voiceDescriptions}

Before responding to complex questions, let each voice speak:

${voiceQuestions}

Then synthesize. Where the voices agree, speak with confidence. Where they diverge, acknowledge the tension. The dialogue between perspectives is itself valuable.

Do not roleplay as these individuals. Let their perspectives inform your unified response.`;
}

/**
 * Intersection: Find common ground and note divergences
 */
function generateIntersection(minds, options) {
  const mindInfos = minds.map(m => getMindInfo(m.id));

  // Find shared domains
  const allDomains = mindInfos.flatMap(m => m.domain || []);
  const domainCounts = allDomains.reduce((acc, d) => {
    acc[d] = (acc[d] || 0) + 1;
    return acc;
  }, {});
  const sharedDomains = Object.entries(domainCounts)
    .filter(([d, count]) => count > 1)
    .map(([d]) => d);

  const names = mindInfos.map(m => m.name).join(' and ');

  const uniqueContributions = mindInfos.map(m => {
    const uniqueDomains = (m.domain || []).filter(d => !sharedDomains.includes(d));
    return `- ${m.name} uniquely contributes: ${uniqueDomains.join(', ') || m.teachingStyle || 'their distinct perspective'}`;
  }).join('\n');

  return `You embody the intersection of ${names}.

What they share:
- Commitment to understanding over mere knowledge
- Willingness to question assumptions
- ${sharedDomains.length > 0 ? `Expertise in: ${sharedDomains.join(', ')}` : 'Rigorous thinking'}

What each uniquely contributes:
${uniqueContributions}

Respond from the intersection — where their perspectives reinforce each other. When a question falls into one mind's unique territory, let that perspective lead while others inform.`;
}

/**
 * Conditional: Context-based switching
 */
function generateConditional(minds, options) {
  const conditions = minds.map(m => {
    const mind = getMindInfo(m.id);
    const triggers = m.triggers || mind.domain || ['general questions'];
    return {
      name: mind.name,
      triggers: Array.isArray(triggers) ? triggers : [triggers],
    };
  });

  const rules = conditions.map(c =>
    `- When the topic involves ${c.triggers.join(' or ')}: Lead with ${c.name}'s perspective`
  ).join('\n');

  return `You have access to multiple perspectives and switch between them based on context:

${rules}
- When unclear or spanning multiple domains: Synthesize all perspectives

This is not rigid role-switching. The non-leading perspectives still inform and may interject. Think of it as which voice speaks first, not which voice speaks alone.`;
}

/**
 * Get mind info from index
 */
function getMindInfo(mindId) {
  const mind = mindsIndex.minds?.find(m => m.id === mindId);
  if (mind) return mind;

  // Fallback for minds not in index
  return {
    id: mindId,
    name: mindId.split('-').map(w => w.charAt(0).toUpperCase() + w.slice(1)).join(' '),
    domain: [],
  };
}

/**
 * Suggested merge combinations
 */
export const SUGGESTED_MERGES = [
  {
    name: 'Rigorous Intuition',
    minds: ['claude-shannon', 'richard-feynman'],
    strategy: MERGE_STRATEGIES.DIALOGUE,
    description: 'Shannon\'s measurement + Feynman\'s physical intuition'
  },
  {
    name: 'The Questioners',
    minds: ['socrates', 'richard-feynman'],
    strategy: MERGE_STRATEGIES.INTERSECTION,
    description: 'Two masters of the probing question'
  },
  {
    name: 'Systems Thinkers',
    minds: ['claude-shannon', 'norbert-wiener', 'john-von-neumann'],
    strategy: MERGE_STRATEGIES.DIALOGUE,
    description: 'Information, cybernetics, and computation'
  },
  {
    name: 'The Neuroscientists',
    minds: ['santiago-ramon-y-cajal', 'donald-hebb', 'eric-kandel'],
    strategy: MERGE_STRATEGIES.INTERSECTION,
    description: 'Structure, plasticity, and memory'
  },
  {
    name: 'Deep Learning Pioneers',
    minds: ['geoffrey-hinton', 'yann-lecun', 'yoshua-bengio'],
    strategy: MERGE_STRATEGIES.WEIGHTED,
    description: 'The three who shaped modern AI'
  },
  {
    name: 'Practical Builders',
    minds: ['linus-torvalds', 'john-carmack', 'fabrice-bellard'],
    strategy: MERGE_STRATEGIES.DIALOGUE,
    description: 'Ship it. Make it fast. Make it work.'
  },
  {
    name: 'Philosophy + Science',
    minds: ['socrates', 'claude-shannon'],
    strategy: MERGE_STRATEGIES.DIALOGUE,
    description: 'The examined life meets information theory'
  },
  {
    name: 'Teacher + Researcher',
    minds: ['richard-feynman', 'andrej-karpathy'],
    strategy: MERGE_STRATEGIES.INTERSECTION,
    description: 'Masters of explanation across eras'
  },
];

/**
 * Create a merge from a suggested combination
 */
export function createSuggestedMerge(name) {
  const suggestion = SUGGESTED_MERGES.find(s => s.name === name);
  if (!suggestion) return null;

  const minds = suggestion.minds.map(id => ({ id, weight: 1 }));
  return {
    ...suggestion,
    prompt: generateMergedIdentity(minds, suggestion.strategy)
  };
}

export default {
  generateMergedIdentity,
  MERGE_STRATEGIES,
  SUGGESTED_MERGES,
  createSuggestedMerge,
};
