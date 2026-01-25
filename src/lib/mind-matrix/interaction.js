/**
 * Mind-Matrix Interaction Layer
 *
 * Defines the 69x69 interaction matrix between minds.
 * Captures how minds influence each other when activated together.
 *
 * Matrix interpretation:
 * - Diagonal = 1.0 (self-confidence)
 * - Same domain = 0.3 (mild reinforcement)
 * - Cross-domain = 0.1 (weak connection)
 * - Known synergies = 0.5 to 0.8 (strong collaboration)
 * - Known tensions = -0.2 to -0.5 (productive disagreement)
 */

import { getMindIds, getMindVector, PARAM_DIMENSIONS } from './params.js';

/**
 * Domain groupings for automatic affinity calculation
 */
const DOMAIN_GROUPS = {
  ai_ml: [
    'andrej-karpathy', 'andrew-ng', 'geoffrey-hinton', 'yann-lecun',
    'yoshua-bengio', 'ilya-sutskever', 'demis-hassabis', 'dave-ferrucci',
    'fei-fei-li', 'edward-hu', 'hugo-touvron', 'llama-collective',
    'george-hotz', 'jeff-dean'
  ],
  systems: [
    'ken-thompson', 'dennis-ritchie', 'linus-torvalds', 'brendan-gregg',
    'fabrice-bellard', 'martin-thompson', 'seymour-cray'
  ],
  pl_compilers: [
    'chris-lattner', 'bjarne-stroustrup', 'guido-van-rossum', 'james-gosling',
    'grace-hopper', 'alan-kay', 'john-mccarthy'
  ],
  physics: [
    'albert-einstein', 'richard-feynman', 'marie-curie', 'nikola-tesla',
    'j-robert-oppenheimer'
  ],
  neuroscience: [
    'karl-friston', 'donald-hebb', 'eric-kandel', 'david-marr',
    'terrence-sejnowski', 'michael-hasselmo', 'santiago-ramon-y-cajal',
    'warren-mcculloch'
  ],
  psychology: [
    'bf-skinner', 'ivan-pavlov', 'daniel-dennett', 'herbert-simon'
  ],
  philosophy: [
    'socrates', 'thomas-kuhn', 'douglas-hofstadter', 'daniel-dennett',
    'mikhail-bakhtin', 'paulo-freire'
  ],
  math_logic: [
    'alan-turing', 'kurt-godel', 'john-von-neumann', 'donald-knuth',
    'claude-shannon', 'john-nash'
  ],
  performance: [
    'john-carmack', 'casey-muratori', 'mike-acton', 'brendan-gregg',
    'martin-thompson', 'fabrice-bellard', 'seymour-cray'
  ],
  visionaries: [
    'ada-lovelace', 'buckminster-fuller', 'leonardo-da-vinci', 'alan-kay',
    'christopher-alexander'
  ],
  industry: [
    'elon-musk', 'steve-jobs', 'jensen-huang'
  ],
  ai_founders: [
    'alan-turing', 'john-mccarthy', 'marvin-minsky', 'herbert-simon',
    'warren-mcculloch'
  ],
  cybernetics: [
    'norbert-wiener', 'warren-mcculloch', 'karl-friston'
  ]
};

/**
 * Notable interactions between specific minds
 * Positive = synergy, Negative = productive tension
 */
export const NOTABLE_INTERACTIONS = {
  // Questioners - strong synergy
  'socrates-richard-feynman': 0.7,
  'richard-feynman-socrates': 0.7,

  // Information theory to neuroscience connection
  'claude-shannon-karl-friston': 0.6,
  'karl-friston-claude-shannon': 0.6,

  // Systems pragmatism tension with abstraction
  'linus-torvalds-douglas-hofstadter': -0.3,
  'douglas-hofstadter-linus-torvalds': -0.3,

  // Experimental rigor connection
  'marie-curie-richard-feynman': 0.8,
  'richard-feynman-marie-curie': 0.8,

  // Deep learning pioneers synergy
  'geoffrey-hinton-yann-lecun': 0.7,
  'yann-lecun-geoffrey-hinton': 0.7,
  'geoffrey-hinton-yoshua-bengio': 0.7,
  'yoshua-bengio-geoffrey-hinton': 0.7,
  'yann-lecun-yoshua-bengio': 0.6,
  'yoshua-bengio-yann-lecun': 0.6,

  // Unix creators synergy
  'ken-thompson-dennis-ritchie': 0.9,
  'dennis-ritchie-ken-thompson': 0.9,

  // Bell Labs era
  'claude-shannon-alan-turing': 0.6,
  'alan-turing-claude-shannon': 0.6,

  // Neuroscience-AI bridge
  'geoffrey-hinton-david-marr': 0.6,
  'david-marr-geoffrey-hinton': 0.6,
  'terrence-sejnowski-geoffrey-hinton': 0.7,
  'geoffrey-hinton-terrence-sejnowski': 0.7,

  // Performance obsession
  'john-carmack-mike-acton': 0.8,
  'mike-acton-john-carmack': 0.8,
  'casey-muratori-mike-acton': 0.8,
  'mike-acton-casey-muratori': 0.8,
  'john-carmack-casey-muratori': 0.7,
  'casey-muratori-john-carmack': 0.7,

  // Anti-abstraction vs systems
  'casey-muratori-bjarne-stroustrup': -0.4,
  'bjarne-stroustrup-casey-muratori': -0.4,
  'mike-acton-bjarne-stroustrup': -0.3,
  'bjarne-stroustrup-mike-acton': -0.3,

  // Practical vs theoretical tension
  'george-hotz-yoshua-bengio': -0.2,
  'yoshua-bengio-george-hotz': -0.2,

  // Manhattan Project connection
  'richard-feynman-j-robert-oppenheimer': 0.6,
  'j-robert-oppenheimer-richard-feynman': 0.6,

  // Philosophy of science
  'thomas-kuhn-karl-friston': 0.5,
  'karl-friston-thomas-kuhn': 0.5,

  // Cybernetics era
  'norbert-wiener-warren-mcculloch': 0.8,
  'warren-mcculloch-norbert-wiener': 0.8,
  'norbert-wiener-claude-shannon': 0.6,
  'claude-shannon-norbert-wiener': 0.6,

  // Logic foundations
  'alan-turing-kurt-godel': 0.7,
  'kurt-godel-alan-turing': 0.7,
  'john-von-neumann-alan-turing': 0.7,
  'alan-turing-john-von-neumann': 0.7,
  'john-von-neumann-kurt-godel': 0.6,
  'kurt-godel-john-von-neumann': 0.6,

  // AI pioneers
  'john-mccarthy-marvin-minsky': 0.7,
  'marvin-minsky-john-mccarthy': 0.7,
  'herbert-simon-marvin-minsky': 0.6,
  'marvin-minsky-herbert-simon': 0.6,

  // Hebbian learning influence
  'donald-hebb-geoffrey-hinton': 0.6,
  'geoffrey-hinton-donald-hebb': 0.6,

  // Pattern language influence on software
  'christopher-alexander-alan-kay': 0.6,
  'alan-kay-christopher-alexander': 0.6,

  // LLVM ecosystem
  'chris-lattner-bjarne-stroustrup': 0.5,
  'bjarne-stroustrup-chris-lattner': 0.5,

  // Python ecosystem
  'guido-van-rossum-andrej-karpathy': 0.5,
  'andrej-karpathy-guido-van-rossum': 0.5,

  // Vision pioneers
  'david-marr-fei-fei-li': 0.5,
  'fei-fei-li-david-marr': 0.5,
  'fei-fei-li-yann-lecun': 0.6,
  'yann-lecun-fei-fei-li': 0.6,

  // Education focus
  'richard-feynman-andrej-karpathy': 0.6,
  'andrej-karpathy-richard-feynman': 0.6,
  'andrew-ng-andrej-karpathy': 0.6,
  'andrej-karpathy-andrew-ng': 0.6,

  // Consciousness studies tension
  'daniel-dennett-douglas-hofstadter': 0.5,
  'douglas-hofstadter-daniel-dennett': 0.5,

  // Systems design philosophy
  'buckminster-fuller-christopher-alexander': 0.5,
  'christopher-alexander-buckminster-fuller': 0.5,

  // GPU computing
  'jensen-huang-john-carmack': 0.5,
  'john-carmack-jensen-huang': 0.5,
  'jensen-huang-jeff-dean': 0.5,
  'jeff-dean-jensen-huang': 0.5,

  // Product vision
  'steve-jobs-alan-kay': 0.5,
  'alan-kay-steve-jobs': 0.5,

  // Open source
  'linus-torvalds-ken-thompson': 0.6,
  'ken-thompson-linus-torvalds': 0.6,
  'linus-torvalds-guido-van-rossum': 0.4,
  'guido-van-rossum-linus-torvalds': 0.4,

  // NLP/QA pioneers
  'dave-ferrucci-ilya-sutskever': 0.5,
  'ilya-sutskever-dave-ferrucci': 0.5,

  // Practical vs pure math tension
  'donald-knuth-john-carmack': 0.4,
  'john-carmack-donald-knuth': 0.4,

  // LoRA and efficiency
  'edward-hu-hugo-touvron': 0.6,
  'hugo-touvron-edward-hu': 0.6,

  // Free energy meets AI
  'karl-friston-geoffrey-hinton': 0.5,
  'geoffrey-hinton-karl-friston': 0.5,

  // Polymath connections
  'leonardo-da-vinci-buckminster-fuller': 0.6,
  'buckminster-fuller-leonardo-da-vinci': 0.6,

  // Behaviorism lineage
  'ivan-pavlov-bf-skinner': 0.7,
  'bf-skinner-ivan-pavlov': 0.7,

  // Neuroscience lineage
  'santiago-ramon-y-cajal-donald-hebb': 0.5,
  'donald-hebb-santiago-ramon-y-cajal': 0.5,

  // The Assembler orchestrates all
  'the-assembler-j-robert-oppenheimer': 0.6,
  'j-robert-oppenheimer-the-assembler': 0.6
};

/**
 * Cache for the interaction matrix
 * @type {Map<string, Map<string, number>>|null}
 */
let interactionMatrixCache = null;

/**
 * Initialize the interaction matrix with sensible defaults
 * @param {string[]} [mindIds] - Optional specific mind IDs to include
 * @returns {Map<string, Map<string, number>>}
 */
export function initInteractionMatrix(mindIds = null) {
  const ids = mindIds || getMindIds();
  const matrix = new Map();

  // Initialize all pairs
  for (const mindA of ids) {
    const row = new Map();
    for (const mindB of ids) {
      if (mindA === mindB) {
        // Diagonal: self-confidence
        row.set(mindB, 1.0);
      } else {
        // Start with base connection
        row.set(mindB, computeBaseInteraction(mindA, mindB));
      }
    }
    matrix.set(mindA, row);
  }

  // Apply notable interactions
  for (const [key, value] of Object.entries(NOTABLE_INTERACTIONS)) {
    const [mindA, mindB] = key.split('-').length === 2
      ? key.split('-')
      : parseCompoundMindKey(key);

    if (matrix.has(mindA) && matrix.get(mindA).has(mindB)) {
      matrix.get(mindA).set(mindB, value);
    }
  }

  interactionMatrixCache = matrix;
  return matrix;
}

/**
 * Parse compound mind key (handles minds with hyphens in names)
 * @param {string} key - Key like 'claude-shannon-karl-friston'
 * @returns {[string, string]}
 */
function parseCompoundMindKey(key) {
  const ids = getMindIds();
  // Try to find a valid split point
  for (let i = 1; i < key.length; i++) {
    const prefix = key.substring(0, i);
    const suffix = key.substring(i + 1);
    if (key[i] === '-' && ids.includes(prefix) && ids.includes(suffix)) {
      return [prefix, suffix];
    }
  }
  // Fallback: simple split (may not work for all cases)
  const parts = key.split('-');
  const mid = Math.floor(parts.length / 2);
  return [parts.slice(0, mid).join('-'), parts.slice(mid).join('-')];
}

/**
 * Compute base interaction between two minds based on domain overlap
 * @param {string} mindA - First mind ID
 * @param {string} mindB - Second mind ID
 * @returns {number}
 */
function computeBaseInteraction(mindA, mindB) {
  // Check domain group overlap
  let sharedGroups = 0;
  let totalGroups = 0;

  for (const group of Object.values(DOMAIN_GROUPS)) {
    const aInGroup = group.includes(mindA);
    const bInGroup = group.includes(mindB);
    if (aInGroup || bInGroup) {
      totalGroups++;
      if (aInGroup && bInGroup) {
        sharedGroups++;
      }
    }
  }

  // Compute vector similarity
  const vectorA = getMindVector(mindA);
  const vectorB = getMindVector(mindB);

  if (vectorA && vectorB) {
    const similarity = cosineSimilarity(vectorA, vectorB);

    // Combine group overlap and vector similarity
    const groupFactor = totalGroups > 0 ? sharedGroups / totalGroups : 0;
    return 0.1 + (groupFactor * 0.2) + (similarity * 0.3);
  }

  // Fallback based on groups only
  if (totalGroups > 0 && sharedGroups > 0) {
    return 0.1 + (sharedGroups / totalGroups) * 0.2;
  }

  return 0.1; // Weak base connection
}

/**
 * Compute cosine similarity between vectors
 */
function cosineSimilarity(a, b) {
  let dot = 0, normA = 0, normB = 0;
  for (let i = 0; i < a.length; i++) {
    dot += a[i] * b[i];
    normA += a[i] * a[i];
    normB += b[i] * b[i];
  }
  const denom = Math.sqrt(normA) * Math.sqrt(normB);
  return denom === 0 ? 0 : dot / denom;
}

/**
 * Get the interaction matrix, initializing if needed
 * @returns {Map<string, Map<string, number>>}
 */
export function getInteractionMatrix() {
  if (!interactionMatrixCache) {
    initInteractionMatrix();
  }
  return interactionMatrixCache;
}

/**
 * Get interaction strength between two minds
 * @param {string} mindA - First mind ID
 * @param {string} mindB - Second mind ID
 * @returns {number}
 */
export function getInteraction(mindA, mindB) {
  const matrix = getInteractionMatrix();
  const row = matrix.get(mindA);
  if (!row) return 0;
  return row.get(mindB) || 0;
}

/**
 * Set interaction strength between two minds
 * @param {string} mindA - First mind ID
 * @param {string} mindB - Second mind ID
 * @param {number} weight - Interaction weight (-1 to 1)
 * @param {boolean} [symmetric=true] - Also set B->A interaction
 */
export function setInteraction(mindA, mindB, weight, symmetric = true) {
  const matrix = getInteractionMatrix();

  if (!matrix.has(mindA)) {
    matrix.set(mindA, new Map());
  }
  matrix.get(mindA).set(mindB, weight);

  if (symmetric) {
    if (!matrix.has(mindB)) {
      matrix.set(mindB, new Map());
    }
    matrix.get(mindB).set(mindA, weight);
  }
}

/**
 * Get all interactions for a specific mind
 * @param {string} mindId - Mind ID
 * @returns {Object<string, number>}
 */
export function getMindInteractions(mindId) {
  const matrix = getInteractionMatrix();
  const row = matrix.get(mindId);
  if (!row) return {};

  const result = {};
  for (const [otherId, weight] of row) {
    if (otherId !== mindId) {
      result[otherId] = weight;
    }
  }
  return result;
}

/**
 * Get minds with strongest positive interactions
 * @param {string} mindId - Mind ID
 * @param {number} topK - Number of minds to return
 * @returns {Array<{mindId: string, weight: number}>}
 */
export function getStrongestAllies(mindId, topK = 5) {
  const interactions = getMindInteractions(mindId);
  return Object.entries(interactions)
    .filter(([_, w]) => w > 0)
    .sort((a, b) => b[1] - a[1])
    .slice(0, topK)
    .map(([id, weight]) => ({ mindId: id, weight }));
}

/**
 * Get minds with strongest negative interactions (productive tensions)
 * @param {string} mindId - Mind ID
 * @param {number} topK - Number of minds to return
 * @returns {Array<{mindId: string, weight: number}>}
 */
export function getProductiveTensions(mindId, topK = 5) {
  const interactions = getMindInteractions(mindId);
  return Object.entries(interactions)
    .filter(([_, w]) => w < 0)
    .sort((a, b) => a[1] - b[1])
    .slice(0, topK)
    .map(([id, weight]) => ({ mindId: id, weight }));
}

/**
 * Apply interaction effects to activation weights
 * Minds that interact positively reinforce each other
 * Minds that interact negatively create productive tension
 *
 * @param {Object<string, number>} activations - Mind ID -> activation weight
 * @returns {Object<string, number>} - Adjusted activations
 */
export function applyInteractionEffects(activations) {
  const mindIds = Object.keys(activations);
  const result = {};

  for (const mindA of mindIds) {
    let adjustedWeight = activations[mindA];

    for (const mindB of mindIds) {
      if (mindA !== mindB) {
        const interaction = getInteraction(mindA, mindB);
        const otherWeight = activations[mindB];

        // Interaction effect scales with both weights
        adjustedWeight += interaction * otherWeight * activations[mindA] * 0.1;
      }
    }

    result[mindA] = Math.max(0, adjustedWeight);
  }

  return result;
}

/**
 * Compute total interaction energy for a set of activated minds
 * Higher energy = more synergistic combination
 * Negative energy = tension (can still be productive)
 *
 * @param {string[]} activatedMinds - List of activated mind IDs
 * @returns {number}
 */
export function computeInteractionEnergy(activatedMinds) {
  let energy = 0;
  const n = activatedMinds.length;

  for (let i = 0; i < n; i++) {
    for (let j = i + 1; j < n; j++) {
      energy += getInteraction(activatedMinds[i], activatedMinds[j]);
    }
  }

  // Normalize by number of pairs
  const pairs = (n * (n - 1)) / 2;
  return pairs > 0 ? energy / pairs : 0;
}

/**
 * Find optimal complement minds for a given set
 * Returns minds that would maximize interaction energy
 *
 * @param {string[]} currentMinds - Currently activated minds
 * @param {number} numToAdd - Number of minds to suggest
 * @returns {Array<{mindId: string, energyGain: number}>}
 */
export function findComplementMinds(currentMinds, numToAdd = 3) {
  const allMinds = getMindIds();
  const candidates = allMinds.filter(m => !currentMinds.includes(m));
  const currentEnergy = computeInteractionEnergy(currentMinds);

  const gains = candidates.map(candidate => {
    const newSet = [...currentMinds, candidate];
    const newEnergy = computeInteractionEnergy(newSet);
    return {
      mindId: candidate,
      energyGain: newEnergy - currentEnergy
    };
  });

  gains.sort((a, b) => b.energyGain - a.energyGain);
  return gains.slice(0, numToAdd);
}

/**
 * Find minds that would create productive tension with current set
 *
 * @param {string[]} currentMinds - Currently activated minds
 * @param {number} numToAdd - Number of minds to suggest
 * @returns {Array<{mindId: string, tensionScore: number}>}
 */
export function findTensionMinds(currentMinds, numToAdd = 2) {
  const allMinds = getMindIds();
  const candidates = allMinds.filter(m => !currentMinds.includes(m));

  const tensions = candidates.map(candidate => {
    let totalTension = 0;
    for (const current of currentMinds) {
      const interaction = getInteraction(current, candidate);
      if (interaction < 0) {
        totalTension += Math.abs(interaction);
      }
    }
    return {
      mindId: candidate,
      tensionScore: totalTension
    };
  });

  tensions.sort((a, b) => b.tensionScore - a.tensionScore);
  return tensions.slice(0, numToAdd);
}

/**
 * Export matrix to JSON for persistence/analysis
 * @returns {Object}
 */
export function exportMatrix() {
  const matrix = getInteractionMatrix();
  const result = {};

  for (const [mindA, row] of matrix) {
    result[mindA] = {};
    for (const [mindB, weight] of row) {
      if (weight !== 0) {
        result[mindA][mindB] = weight;
      }
    }
  }

  return result;
}

/**
 * Import matrix from JSON
 * @param {Object} data - Matrix data
 */
export function importMatrix(data) {
  const matrix = new Map();

  for (const [mindA, row] of Object.entries(data)) {
    matrix.set(mindA, new Map(Object.entries(row)));
  }

  interactionMatrixCache = matrix;
}

/**
 * Reset matrix to defaults
 */
export function resetMatrix() {
  interactionMatrixCache = null;
  initInteractionMatrix();
}
