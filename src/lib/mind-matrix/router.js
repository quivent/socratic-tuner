/**
 * Mind-Matrix Router
 *
 * The Assembler routing function that selects which minds to activate
 * for a given query based on relevance, interaction effects, and diversity.
 */

import {
  MIND_VECTORS,
  PARAM_DIMENSIONS,
  getMindIds,
  getMindVector,
  cosineSimilarity,
  getDimensionIndex
} from './params.js';

import {
  getInteractionMatrix,
  getInteraction,
  applyInteractionEffects,
  computeInteractionEnergy
} from './interaction.js';

/**
 * Keyword mappings to dimension weights for query embedding
 */
const KEYWORD_MAPPINGS = {
  // Cognitive style keywords
  experiment: { empirical_theoretical: 0.8, concrete_abstract: 0.5 },
  theory: { empirical_theoretical: -0.8, concrete_abstract: -0.5 },
  practical: { concrete_abstract: 0.8, builder_theorist: 0.6 },
  abstract: { concrete_abstract: -0.8 },
  question: { questioning_declarative: 0.8 },
  why: { questioning_declarative: 0.7 },
  how: { questioning_declarative: 0.4, concrete_abstract: 0.3 },
  what: { questioning_declarative: -0.2 },
  build: { builder_theorist: 0.9, concrete_abstract: 0.6 },
  create: { builder_theorist: 0.8 },
  implement: { builder_theorist: 0.7, concrete_abstract: 0.7 },
  analyze: { builder_theorist: -0.5, reductionist_holistic: -0.3 },
  system: { reductionist_holistic: 0.7 },
  holistic: { reductionist_holistic: 0.9 },
  reduce: { reductionist_holistic: -0.7 },
  decompose: { reductionist_holistic: -0.6 },

  // Domain keywords -> dimension indices
  physics: { domain_physics: 0.9 },
  quantum: { domain_physics: 0.8 },
  relativity: { domain_physics: 0.8 },
  thermodynamics: { domain_physics: 0.7 },
  mechanics: { domain_physics: 0.6 },

  mathematics: { domain_mathematics: 0.9 },
  math: { domain_mathematics: 0.9 },
  proof: { domain_mathematics: 0.7, domain_logic: 0.6 },
  theorem: { domain_mathematics: 0.8 },
  algebra: { domain_mathematics: 0.7 },
  calculus: { domain_mathematics: 0.7 },
  statistics: { domain_mathematics: 0.6 },

  computer: { domain_computer_science: 0.7 },
  algorithm: { domain_computer_science: 0.8 },
  complexity: { domain_computer_science: 0.7 },
  computation: { domain_computer_science: 0.8 },
  turing: { domain_computer_science: 0.9 },

  ai: { domain_ai_ml: 0.9 },
  'artificial intelligence': { domain_ai_ml: 0.95 },
  'machine learning': { domain_ai_ml: 0.95 },
  ml: { domain_ai_ml: 0.9 },
  'deep learning': { domain_ai_ml: 0.9 },
  neural: { domain_ai_ml: 0.8, domain_neuroscience: 0.5 },
  network: { domain_ai_ml: 0.5 },
  transformer: { domain_ai_ml: 0.9 },
  attention: { domain_ai_ml: 0.8 },
  llm: { domain_ai_ml: 0.9, domain_nlp: 0.7 },
  gpt: { domain_ai_ml: 0.9, domain_nlp: 0.7 },
  training: { domain_ai_ml: 0.7 },
  finetuning: { domain_ai_ml: 0.8 },
  lora: { domain_ai_ml: 0.9 },

  brain: { domain_neuroscience: 0.9 },
  neuron: { domain_neuroscience: 0.9 },
  synapse: { domain_neuroscience: 0.8 },
  cortex: { domain_neuroscience: 0.8 },
  hippocampus: { domain_neuroscience: 0.8 },
  memory: { domain_neuroscience: 0.6, domain_psychology: 0.5 },

  psychology: { domain_psychology: 0.9 },
  behavior: { domain_psychology: 0.7 },
  cognition: { domain_psychology: 0.8, domain_neuroscience: 0.5 },
  learning: { domain_psychology: 0.6, domain_ai_ml: 0.5, domain_education: 0.5 },
  conditioning: { domain_psychology: 0.8 },

  philosophy: { domain_philosophy: 0.9 },
  consciousness: { domain_philosophy: 0.7, domain_neuroscience: 0.5 },
  ethics: { domain_philosophy: 0.8 },
  epistemology: { domain_philosophy: 0.9 },
  metaphysics: { domain_philosophy: 0.8 },
  dialectic: { domain_philosophy: 0.8 },

  engineering: { domain_engineering: 0.9 },
  design: { domain_design: 0.7, domain_engineering: 0.5 },
  architecture: { domain_design: 0.8 },
  pattern: { domain_design: 0.6 },

  operating: { domain_systems: 0.8 },
  kernel: { domain_systems: 0.9 },
  linux: { domain_systems: 0.9, domain_open_source: 0.7 },
  unix: { domain_systems: 0.9 },
  file: { domain_systems: 0.5 },
  process: { domain_systems: 0.6 },

  language: { domain_programming_languages: 0.7, domain_linguistics: 0.5 },
  compiler: { domain_programming_languages: 0.9 },
  interpreter: { domain_programming_languages: 0.8 },
  syntax: { domain_programming_languages: 0.7 },
  semantics: { domain_programming_languages: 0.7 },
  python: { domain_programming_languages: 0.8 },
  rust: { domain_programming_languages: 0.8 },
  'c++': { domain_programming_languages: 0.8 },
  java: { domain_programming_languages: 0.8 },
  lisp: { domain_programming_languages: 0.8 },

  graphics: { domain_graphics: 0.9 },
  render: { domain_graphics: 0.8 },
  '3d': { domain_graphics: 0.8 },
  shader: { domain_graphics: 0.9 },
  gpu: { domain_graphics: 0.7, domain_hardware: 0.7 },

  performance: { domain_performance: 0.9 },
  optimize: { domain_performance: 0.8 },
  latency: { domain_performance: 0.8 },
  throughput: { domain_performance: 0.7 },
  cache: { domain_performance: 0.7 },
  benchmark: { domain_performance: 0.7 },

  teach: { domain_education: 0.9 },
  learn: { domain_education: 0.7 },
  pedagogy: { domain_education: 0.9 },
  student: { domain_education: 0.7 },
  explain: { domain_education: 0.6, questioning_declarative: -0.3 },

  information: { domain_information_theory: 0.8 },
  entropy: { domain_information_theory: 0.9, domain_physics: 0.4 },
  channel: { domain_information_theory: 0.7 },
  bandwidth: { domain_information_theory: 0.6 },
  compression: { domain_information_theory: 0.7 },
  coding: { domain_information_theory: 0.6 },

  game: { domain_game_theory: 0.5 },
  strategy: { domain_game_theory: 0.7 },
  equilibrium: { domain_game_theory: 0.9 },
  nash: { domain_game_theory: 0.95 },
  payoff: { domain_game_theory: 0.8 },

  biology: { domain_biology: 0.9 },
  cell: { domain_biology: 0.7 },
  dna: { domain_biology: 0.8 },
  evolution: { domain_biology: 0.7 },
  protein: { domain_biology: 0.8 },

  chemistry: { domain_chemistry: 0.9 },
  molecule: { domain_chemistry: 0.8 },
  reaction: { domain_chemistry: 0.7 },
  compound: { domain_chemistry: 0.7 },
  radioactive: { domain_chemistry: 0.8, domain_physics: 0.6 },

  product: { domain_business: 0.6, domain_design: 0.5 },
  startup: { domain_business: 0.8 },
  market: { domain_business: 0.7 },
  scale: { domain_business: 0.5 },
  company: { domain_business: 0.6 },

  'open source': { domain_open_source: 0.95 },
  github: { domain_open_source: 0.7 },
  community: { domain_open_source: 0.6 },
  license: { domain_open_source: 0.7 },

  cybernetics: { domain_cybernetics: 0.9 },
  feedback: { domain_cybernetics: 0.7 },
  control: { domain_cybernetics: 0.6 },
  'free energy': { domain_cybernetics: 0.8, domain_neuroscience: 0.6 },

  logic: { domain_logic: 0.9 },
  predicate: { domain_logic: 0.8 },
  inference: { domain_logic: 0.7 },
  deduction: { domain_logic: 0.8 },
  completeness: { domain_logic: 0.9 },
  incompleteness: { domain_logic: 0.95 },

  linguistics: { domain_linguistics: 0.9 },
  grammar: { domain_linguistics: 0.7 },
  dialogue: { domain_linguistics: 0.6, domain_philosophy: 0.5 },
  discourse: { domain_linguistics: 0.7 },

  art: { domain_art: 0.9 },
  creativity: { domain_art: 0.7 },
  aesthetic: { domain_art: 0.8 },
  visual: { domain_art: 0.5, domain_vision: 0.5 },

  vision: { domain_vision: 0.8 },
  image: { domain_vision: 0.7 },
  recognition: { domain_vision: 0.7 },
  segmentation: { domain_vision: 0.8 },
  imagenet: { domain_vision: 0.9 },

  nlp: { domain_nlp: 0.9 },
  'natural language': { domain_nlp: 0.9 },
  text: { domain_nlp: 0.6 },
  token: { domain_nlp: 0.7, domain_ai_ml: 0.5 },
  embedding: { domain_nlp: 0.7, domain_ai_ml: 0.6 },

  hardware: { domain_hardware: 0.9 },
  chip: { domain_hardware: 0.8 },
  cpu: { domain_hardware: 0.8 },
  cuda: { domain_hardware: 0.8 },
  tensor: { domain_hardware: 0.6, domain_ai_ml: 0.6 }
};

/**
 * MindRouter class - routes queries to appropriate minds
 */
export class MindRouter {
  /**
   * @param {Object} options - Router configuration
   * @param {number} [options.temperature=1.0] - Softmax temperature (higher = more uniform)
   * @param {number} [options.interactionWeight=0.3] - Weight of interaction effects
   * @param {number} [options.diversityWeight=0.2] - Weight of diversity bonus
   */
  constructor(options = {}) {
    this.temperature = options.temperature ?? 1.0;
    this.interactionWeight = options.interactionWeight ?? 0.3;
    this.diversityWeight = options.diversityWeight ?? 0.2;
    this.mindIds = getMindIds();
    this.mindVectors = this.mindIds.map(id => ({
      id,
      vector: getMindVector(id)
    }));
  }

  /**
   * Embed a query into the 32-dimensional parameter space
   * @param {string} question - Natural language question
   * @returns {number[]} - 32-dimensional embedding
   */
  embedQuery(question) {
    const embedding = new Array(32).fill(0);
    const counts = new Array(32).fill(0);
    const lowerQuestion = question.toLowerCase();

    // Match keywords and accumulate dimension weights
    for (const [keyword, weights] of Object.entries(KEYWORD_MAPPINGS)) {
      if (lowerQuestion.includes(keyword)) {
        for (const [dimName, weight] of Object.entries(weights)) {
          const idx = getDimensionIndex(dimName);
          if (idx >= 0) {
            embedding[idx] += weight;
            counts[idx]++;
          }
        }
      }
    }

    // Normalize by count (average if multiple keywords hit same dimension)
    for (let i = 0; i < 32; i++) {
      if (counts[i] > 0) {
        embedding[i] /= counts[i];
      }
    }

    // Detect question patterns for cognitive style
    if (lowerQuestion.includes('?')) {
      const qIdx = getDimensionIndex('questioning_declarative');
      if (qIdx >= 0) {
        embedding[qIdx] = Math.max(embedding[qIdx], 0.3);
      }
    }

    // Detect "why" questions - strong Socratic signal
    if (/\bwhy\b/.test(lowerQuestion)) {
      const qIdx = getDimensionIndex('questioning_declarative');
      if (qIdx >= 0) {
        embedding[qIdx] = Math.max(embedding[qIdx], 0.7);
      }
    }

    // Detect "how to" - practical/builder signal
    if (/\bhow\s+(to|do|can|should)\b/.test(lowerQuestion)) {
      const bIdx = getDimensionIndex('builder_theorist');
      const cIdx = getDimensionIndex('concrete_abstract');
      if (bIdx >= 0) embedding[bIdx] = Math.max(embedding[bIdx], 0.5);
      if (cIdx >= 0) embedding[cIdx] = Math.max(embedding[cIdx], 0.4);
    }

    return embedding;
  }

  /**
   * Compute relevance scores for all minds given a query embedding
   * @param {number[]} queryEmbedding - 32-dimensional query vector
   * @returns {Object<string, number>} - Mind ID -> relevance score
   */
  computeRelevance(queryEmbedding) {
    const relevance = {};

    for (const { id, vector } of this.mindVectors) {
      relevance[id] = cosineSimilarity(queryEmbedding, vector);
    }

    return relevance;
  }

  /**
   * Convert relevance scores to activation weights using softmax
   * @param {Object<string, number>} relevance - Mind ID -> relevance score
   * @returns {Object<string, number>} - Mind ID -> activation weight
   */
  softmax(relevance) {
    const ids = Object.keys(relevance);
    const scores = ids.map(id => relevance[id] / this.temperature);

    // Subtract max for numerical stability
    const maxScore = Math.max(...scores);
    const expScores = scores.map(s => Math.exp(s - maxScore));
    const sumExp = expScores.reduce((a, b) => a + b, 0);

    const activations = {};
    for (let i = 0; i < ids.length; i++) {
      activations[ids[i]] = expScores[i] / sumExp;
    }

    return activations;
  }

  /**
   * Get activation weights for a query embedding
   * @param {number[]} queryEmbedding - 32-dimensional query vector
   * @returns {Object<string, number>} - Mind ID -> activation weight
   */
  getActivation(queryEmbedding) {
    const relevance = this.computeRelevance(queryEmbedding);
    return this.softmax(relevance);
  }

  /**
   * Apply interaction matrix effects to activations
   * @param {Object<string, number>} activations - Mind ID -> activation weight
   * @returns {Object<string, number>} - Adjusted activations
   */
  applyInteraction(activations) {
    const ids = Object.keys(activations);
    const n = ids.length;
    const effectiveActivations = { ...activations };

    // Compute interaction effects for each mind
    for (const mindA of ids) {
      let interactionEffect = 0;

      for (const mindB of ids) {
        if (mindA !== mindB) {
          const interaction = getInteraction(mindA, mindB);
          interactionEffect += interaction * activations[mindB];
        }
      }

      // Apply interaction effect weighted by mind's own activation
      const adjustment = interactionEffect * activations[mindA] * this.interactionWeight;
      effectiveActivations[mindA] = Math.max(0, activations[mindA] + adjustment);
    }

    // Renormalize
    const total = Object.values(effectiveActivations).reduce((a, b) => a + b, 0);
    if (total > 0) {
      for (const id of ids) {
        effectiveActivations[id] /= total;
      }
    }

    return effectiveActivations;
  }

  /**
   * Apply diversity bonus to encourage selecting from different domains
   * @param {Object<string, number>} activations - Current activations
   * @param {string[]} alreadySelected - Already selected mind IDs
   * @returns {Object<string, number>} - Adjusted activations
   */
  applyDiversityBonus(activations, alreadySelected) {
    if (alreadySelected.length === 0) return activations;

    const adjusted = { ...activations };

    for (const [mindId, weight] of Object.entries(adjusted)) {
      if (alreadySelected.includes(mindId)) continue;

      // Compute average similarity to already selected
      let avgSimilarity = 0;
      for (const selectedId of alreadySelected) {
        const vectorA = getMindVector(mindId);
        const vectorB = getMindVector(selectedId);
        if (vectorA && vectorB) {
          avgSimilarity += cosineSimilarity(vectorA, vectorB);
        }
      }
      avgSimilarity /= alreadySelected.length;

      // Bonus for dissimilar minds
      const diversityBonus = (1 - avgSimilarity) * this.diversityWeight;
      adjusted[mindId] = weight * (1 + diversityBonus);
    }

    // Renormalize
    const total = Object.values(adjusted).reduce((a, b) => a + b, 0);
    if (total > 0) {
      for (const id of Object.keys(adjusted)) {
        adjusted[id] /= total;
      }
    }

    return adjusted;
  }

  /**
   * Get top-K minds sorted by activation weight
   * @param {Object<string, number>} activations - Mind ID -> weight
   * @param {number} k - Number of minds to return
   * @returns {Array<{mindId: string, weight: number}>}
   */
  topK(activations, k) {
    return Object.entries(activations)
      .sort((a, b) => b[1] - a[1])
      .slice(0, k)
      .map(([mindId, weight]) => ({ mindId, weight }));
  }

  /**
   * Main routing function: select top-K minds for a query
   * @param {number[]|string} input - Query embedding or question string
   * @param {Object} options - Routing options
   * @param {number} [options.topK=3] - Number of minds to return
   * @param {boolean} [options.useInteraction=true] - Apply interaction effects
   * @param {boolean} [options.useDiversity=true] - Apply diversity bonus
   * @returns {Array<{mindId: string, weight: number, reason?: string}>}
   */
  route(input, options = {}) {
    const topK = options.topK ?? 3;
    const useInteraction = options.useInteraction ?? true;
    const useDiversity = options.useDiversity ?? true;

    // Handle string input
    const queryEmbedding = typeof input === 'string'
      ? this.embedQuery(input)
      : input;

    // Get base activations
    let activations = this.getActivation(queryEmbedding);

    // Apply interaction effects
    if (useInteraction) {
      activations = this.applyInteraction(activations);
    }

    // Select with diversity
    const selected = [];
    for (let i = 0; i < topK; i++) {
      if (useDiversity && i > 0) {
        activations = this.applyDiversityBonus(
          activations,
          selected.map(s => s.mindId)
        );
      }

      const remaining = Object.entries(activations)
        .filter(([id, _]) => !selected.find(s => s.mindId === id))
        .sort((a, b) => b[1] - a[1]);

      if (remaining.length > 0) {
        const [mindId, weight] = remaining[0];
        selected.push({ mindId, weight });
      }
    }

    // Normalize weights
    const totalWeight = selected.reduce((a, s) => a + s.weight, 0);
    for (const s of selected) {
      s.weight = totalWeight > 0 ? s.weight / totalWeight : 1 / selected.length;
    }

    return selected;
  }

  /**
   * Route with explanation of why each mind was selected
   * @param {string} question - Natural language question
   * @param {number} topK - Number of minds to return
   * @returns {Array<{mindId: string, weight: number, reasons: string[]}>}
   */
  routeWithExplanation(question, topK = 3) {
    const embedding = this.embedQuery(question);
    const selected = this.route(embedding, { topK });

    // Add reasons based on dimension matches
    for (const selection of selected) {
      const mindVector = getMindVector(selection.mindId);
      const reasons = [];

      // Find strongest dimension matches
      const matches = [];
      for (let i = 0; i < 32; i++) {
        if (embedding[i] !== 0 && mindVector[i] !== 0) {
          const agreement = embedding[i] * mindVector[i];
          if (agreement > 0) {
            matches.push({
              dim: PARAM_DIMENSIONS[i].name,
              strength: agreement
            });
          }
        }
      }

      matches.sort((a, b) => b.strength - a.strength);
      for (const match of matches.slice(0, 3)) {
        const dimName = match.dim.replace('domain_', '').replace(/_/g, ' ');
        reasons.push(`Strong match on ${dimName}`);
      }

      selection.reasons = reasons;
    }

    return selected;
  }

  /**
   * Get minds that would complement the current selection
   * @param {string[]} currentMinds - Currently selected mind IDs
   * @param {number[]|string} input - Query embedding or question
   * @param {number} numToAdd - Number of minds to suggest
   * @returns {Array<{mindId: string, weight: number, complementReason: string}>}
   */
  getComplementMinds(currentMinds, input, numToAdd = 2) {
    const queryEmbedding = typeof input === 'string'
      ? this.embedQuery(input)
      : input;

    // Get activations excluding current minds
    let activations = this.getActivation(queryEmbedding);

    // Heavy diversity bonus for complements
    const tempDiversityWeight = this.diversityWeight;
    this.diversityWeight = 0.5;
    activations = this.applyDiversityBonus(activations, currentMinds);
    this.diversityWeight = tempDiversityWeight;

    // Filter out current minds
    const filtered = {};
    for (const [id, weight] of Object.entries(activations)) {
      if (!currentMinds.includes(id)) {
        filtered[id] = weight;
      }
    }

    // Select top complements
    const complements = this.topK(filtered, numToAdd);

    // Add complement reasons
    for (const complement of complements) {
      const mindVector = getMindVector(complement.mindId);
      let maxDiff = 0;
      let diffDim = '';

      // Find dimension with biggest difference from current minds
      for (let i = 0; i < 32; i++) {
        let avgCurrent = 0;
        for (const currentId of currentMinds) {
          const currentVector = getMindVector(currentId);
          if (currentVector) avgCurrent += currentVector[i];
        }
        avgCurrent /= currentMinds.length;

        const diff = Math.abs(mindVector[i] - avgCurrent);
        if (diff > maxDiff) {
          maxDiff = diff;
          diffDim = PARAM_DIMENSIONS[i].name;
        }
      }

      complement.complementReason = `Brings different perspective on ${diffDim.replace('domain_', '').replace(/_/g, ' ')}`;
    }

    return complements;
  }

  /**
   * Get minds that would create productive tension
   * @param {string[]} currentMinds - Currently selected mind IDs
   * @param {number} numToAdd - Number of tension minds to suggest
   * @returns {Array<{mindId: string, tensionScore: number, tensionWith: string[]}>}
   */
  getTensionMinds(currentMinds, numToAdd = 2) {
    const results = [];

    for (const mindId of this.mindIds) {
      if (currentMinds.includes(mindId)) continue;

      const tensionWith = [];
      let totalTension = 0;

      for (const currentId of currentMinds) {
        const interaction = getInteraction(mindId, currentId);
        if (interaction < 0) {
          tensionWith.push(currentId);
          totalTension += Math.abs(interaction);
        }
      }

      if (tensionWith.length > 0) {
        results.push({
          mindId,
          tensionScore: totalTension,
          tensionWith
        });
      }
    }

    results.sort((a, b) => b.tensionScore - a.tensionScore);
    return results.slice(0, numToAdd);
  }
}

/**
 * Create a default router instance
 * @param {Object} [options] - Router options
 * @returns {MindRouter}
 */
export function createRouter(options = {}) {
  return new MindRouter(options);
}

/**
 * Quick routing function for simple use cases
 * @param {string} question - Natural language question
 * @param {number} [topK=3] - Number of minds to return
 * @returns {Array<{mindId: string, weight: number}>}
 */
export function routeQuestion(question, topK = 3) {
  const router = createRouter();
  return router.route(question, { topK });
}

/**
 * Default export
 */
export default MindRouter;
