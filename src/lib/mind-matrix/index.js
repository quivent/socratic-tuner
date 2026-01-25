/**
 * Mind-Matrix Routing Layer
 *
 * A 32-dimensional parameter space for routing queries to appropriate minds.
 * Uses cognitive style parameters and domain embeddings to compute relevance,
 * with an interaction matrix to model synergies and tensions between minds.
 *
 * @module mind-matrix
 *
 * @example
 * // Simple routing
 * import { routeQuestion } from './mind-matrix';
 * const minds = routeQuestion("How does backpropagation work?", 3);
 * // => [{ mindId: 'geoffrey-hinton', weight: 0.42 }, ...]
 *
 * @example
 * // Advanced routing with router instance
 * import { MindRouter } from './mind-matrix';
 * const router = new MindRouter({ temperature: 0.7 });
 * const minds = router.routeWithExplanation("Why do neural networks learn?", 3);
 * // => [{ mindId: '...', weight: 0.3, reasons: ['Strong match on ai_ml', ...] }]
 *
 * @example
 * // Working with parameters
 * import { getMindVector, getCognitiveStyle, getDomainEmbedding } from './mind-matrix';
 * const style = getCognitiveStyle('richard-feynman');
 * // => { empirical_theoretical: 0.6, questioning_declarative: 0.8, ... }
 *
 * @example
 * // Working with interactions
 * import { getInteraction, getStrongestAllies, findTensionMinds } from './mind-matrix';
 * const allies = getStrongestAllies('geoffrey-hinton', 5);
 * // => [{ mindId: 'yann-lecun', weight: 0.7 }, ...]
 */

// === Parameter Space ===
export {
  PARAM_DIMENSIONS,
  MIND_VECTORS,
  getDimension,
  getDimensionIndex,
  getMindIds,
  getMindVector,
  setMindVector,
  getMindParam,
  getCognitiveStyle,
  getDomainEmbedding,
  findSimilarMinds,
  cosineSimilarity
} from './params.js';

// === Interaction Matrix ===
export {
  NOTABLE_INTERACTIONS,
  initInteractionMatrix,
  getInteractionMatrix,
  getInteraction,
  setInteraction,
  getMindInteractions,
  getStrongestAllies,
  getProductiveTensions,
  applyInteractionEffects,
  computeInteractionEnergy,
  findComplementMinds,
  findTensionMinds,
  exportMatrix,
  importMatrix,
  resetMatrix
} from './interaction.js';

// === Router ===
export {
  MindRouter,
  createRouter,
  routeQuestion
} from './router.js';

// Default export is the MindRouter class
export { default } from './router.js';
