/**
 * Socratic Module - Closed-Loop Socratic Adaptation System
 *
 * This module provides the core components for adaptive Socratic teaching:
 *
 * 1. Signal Interpreter - Translates neurotransmitter signals into student states
 * 2. Question Selector - Maps states to question type probabilities
 * 3. Question Generator - Generates natural questions from templates
 * 4. SocraticLoop - The main class that ties everything together
 *
 * The closed loop:
 *   Teacher asks -> Student responds -> Signals recorded ->
 *   Signals interpreted -> State classified -> Question type selected ->
 *   Question generated -> Teacher asks (adapted)
 *
 * @module socratic
 *
 * @example
 * import { SocraticLoop, STATES, QUESTION_TYPES } from './socratic';
 *
 * // Create a new loop for a discourse session
 * const loop = new SocraticLoop('discourse-123', 'claude-shannon');
 *
 * // Run turns and get adaptive questions
 * const result = await loop.runTurn("I think information is about meaning...");
 * console.log(result.state);        // e.g., 'EXPLORING'
 * console.log(result.questionType); // e.g., 'PROBE'
 * console.log(result.question);     // e.g., "What do you mean by 'meaning'?"
 *
 * // Analyze the dialogue
 * const insights = loop.getInsightMoments();
 * const outcomes = loop.getInterventionOutcomes();
 */

// Re-export everything from sub-modules
export * from './signal-interpreter.js';
export * from './question-selector.js';
export * from './question-generator.js';
export { SocraticLoop, default as SocraticLoopDefault } from './loop.js';

// Import for convenience object
import {
  interpretSignals,
  THRESHOLDS,
  STATES,
  isBreakthroughState,
  needsIntervention,
  getStateSeverity,
  getStateColor,
} from './signal-interpreter.js';

import {
  POLICY,
  STATES as POLICY_STATES,
  QUESTION_TYPES as SELECTOR_QUESTION_TYPES,
  QUESTION_TYPES_LIST,
  selectQuestionType,
  getDistribution,
  getMostLikelyQuestionType,
  validatePolicy,
  sampleDistribution,
} from './question-selector.js';

import {
  TEMPLATES,
  QUESTION_TYPES,
  generateQuestion,
  extractContext,
  addTemplate,
  getTemplates,
} from './question-generator.js';

import { SocraticLoop } from './loop.js';

/**
 * Unified Socratic system interface
 *
 * Provides a single entry point for the closed-loop system.
 */
export const SocraticSystem = {
  // The main loop class
  SocraticLoop,

  // Signal interpretation
  interpretSignals,
  THRESHOLDS,
  STATES,
  isBreakthroughState,
  needsIntervention,
  getStateSeverity,
  getStateColor,

  // Question selection
  POLICY,
  QUESTION_TYPES,
  QUESTION_TYPES_LIST,
  selectQuestionType,
  getDistribution,
  getMostLikelyQuestionType,
  validatePolicy,
  sampleDistribution,

  // Question generation
  TEMPLATES,
  generateQuestion,
  extractContext,
  addTemplate,
  getTemplates,

  /**
   * Run one complete Socratic adaptation cycle
   *
   * @param {Object} signals - Neurotransmitter signals from student response
   * @param {Object|null} previousSignals - Previous turn's signals
   * @param {string} studentResponse - The student's response text
   * @param {Array} previousTurns - Previous conversation turns
   * @returns {Object} The complete Socratic decision
   */
  runCycle(signals, previousSignals, studentResponse, previousTurns = []) {
    // 1. Interpret signals -> state
    const interpretation = interpretSignals(signals, previousSignals);

    // 2. Select question type based on state
    const questionType = selectQuestionType(interpretation.state);

    // 3. Extract context from student response
    const context = extractContext(studentResponse, previousTurns);

    // 4. Generate the question
    const question = generateQuestion(questionType, context);

    return {
      state: interpretation.state,
      confidence: interpretation.confidence,
      trajectory: interpretation.trajectory,
      description: interpretation.description,
      questionType,
      context,
      question,
      signals,
    };
  },

  /**
   * Get suggested interventions for a state
   *
   * @param {string} state - The student's current state
   * @returns {Object} Intervention suggestions
   */
  getInterventionSuggestions(state) {
    const distribution = getDistribution(state);
    if (!distribution) return null;

    const sorted = Object.entries(distribution)
      .sort(([, a], [, b]) => b - a);

    return {
      state,
      primary: sorted[0]?.[0],
      primaryProbability: sorted[0]?.[1],
      alternatives: sorted.slice(1).map(([type, prob]) => ({
        type,
        probability: prob,
      })),
      description: STATES[state] || 'Unknown state',
    };
  },

  /**
   * Create a new SocraticLoop instance
   *
   * @param {string} discourseId - The discourse/session identifier
   * @param {string|null} [mindId=null] - Optional mind identifier
   * @returns {SocraticLoop} A new SocraticLoop instance
   */
  createLoop(discourseId, mindId = null) {
    return new SocraticLoop(discourseId, mindId);
  },
};

export default SocraticSystem;
