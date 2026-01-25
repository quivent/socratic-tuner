/**
 * Question Selector - Closed-Loop Socratic Adaptation
 *
 * Maps student states to question type probability distributions.
 * The policy determines what kind of question to ask based on
 * the student's current cognitive/emotional state as interpreted
 * from neurotransmitter signals.
 *
 * @module socratic/question-selector
 */

/**
 * The policy mapping: State -> Question Type Probabilities
 *
 * Each state maps to a probability distribution over question types.
 * The probabilities reflect Socratic wisdom about what kind of
 * intervention serves the student's soul in each condition.
 *
 * States (with Greek terms):
 *   INSIGHT       (Anamnēsis)    - The student is discovering/recollecting
 *   CONSOLIDATING (toward Epistēmē) - Knowledge crystallizing
 *   EXPLORING     (Zētēsis)      - Active genuine seeking
 *   STUCK         (approaching Aporia) - Productive confusion beginning
 *   BLOCKED       (Phugē)        - Flight/resistance
 *   REGRESSING    (losing ground) - Foundation needs rebuilding
 *
 * Question Types (Socratic Moves):
 *   PROBE       - Draw out what they think they know
 *   CHALLENGE   - Test consistency, reveal contradictions (elenchus)
 *   SCAFFOLD    - Meet them where they are, build foundations
 *   CONSOLIDATE - Midwife the insight, help them own it
 *   REDIRECT    - Change the angle when the path is thorny
 *   SILENCE     - The pregnant pause; space for thought
 *   CONFRONT    - The gadfly's sting; face what is avoided
 */
export const POLICY = {
  // ANAMNĒSIS - The insight is emerging from within them.
  // The midwife does not interfere with the birth.
  // Help them name what they've found, or simply witness.
  INSIGHT: {
    CONSOLIDATE: 0.8,  // Help them articulate and claim the insight
    SILENCE: 0.2       // Sometimes the best response is reverent witness
  },

  // Toward EPISTĒMĒ - Knowledge is becoming theirs.
  // Do not disturb this sacred process.
  // They must be able to teach it before they truly know it.
  CONSOLIDATING: {
    SILENCE: 0.6,      // Let the understanding settle
    CONSOLIDATE: 0.4   // Gently help them make it their own
  },

  // ZĒTĒSIS - They seek genuinely, defenses lowered.
  // Now your questions can reach them.
  // Probe to understand, challenge to test, scaffold if they waver.
  EXPLORING: {
    PROBE: 0.5,        // Draw out their thinking, deepen the inquiry
    CHALLENGE: 0.3,    // Test for consistency - the elenchus
    SCAFFOLD: 0.2      // Support if they begin to falter
  },

  // Approaching APORIA - Certainty dissolved, understanding not yet born.
  // This confusion is productive - do not rush to fill it.
  // But do not leave them stranded either.
  STUCK: {
    REDIRECT: 0.4,     // Sometimes a new angle reveals what direct approach cannot
    SCAFFOLD: 0.4,     // Return to simpler ground, rebuild from there
    CHALLENGE: 0.2     // Occasionally, a well-placed challenge breaks the logjam
  },

  // PHUGĒ - The soul turns away from what it fears to know.
  // The gadfly must sting - but with care.
  // What we avoid often guards our deepest confusions.
  BLOCKED: {
    CONFRONT: 0.5,     // Name what is being avoided, gently but directly
    REDIRECT: 0.5      // Or find another path to the same truth
  },

  // LOSING GROUND - The foundation was unsound, or we moved too fast.
  // This is the teacher's error, not the student's.
  // Return to what they do know. Build again.
  REGRESSING: {
    SCAFFOLD: 0.6,     // Find solid ground and start there
    REDIRECT: 0.4      // Or try a completely different approach
  }
};

/**
 * All valid student states
 */
export const STATES = Object.keys(POLICY);

/**
 * All valid question types (as object for easier reference)
 */
export const QUESTION_TYPES = {
  PROBE: 'PROBE',
  CHALLENGE: 'CHALLENGE',
  SCAFFOLD: 'SCAFFOLD',
  CONSOLIDATE: 'CONSOLIDATE',
  REDIRECT: 'REDIRECT',
  SILENCE: 'SILENCE',
  CONFRONT: 'CONFRONT'
};

/**
 * Question types as array
 */
export const QUESTION_TYPES_LIST = Object.values(QUESTION_TYPES);

/**
 * Select a question type based on the student's current state.
 * Samples from the probability distribution defined in POLICY.
 *
 * @param {string} state - The student's current state (INSIGHT, STUCK, etc.)
 * @param {Object} options - Optional configuration
 * @param {number} options.randomValue - Override random value for testing (0-1)
 * @returns {string} The selected question type
 *
 * @example
 * const questionType = selectQuestionType('STUCK');
 * // Returns 'REDIRECT', 'SCAFFOLD', or 'CHALLENGE' based on policy
 */
export function selectQuestionType(state, options = {}) {
  const distribution = POLICY[state];

  if (!distribution) {
    console.warn(`Unknown state: ${state}, defaulting to PROBE`);
    return 'PROBE';
  }

  // Use provided random value or generate one
  const r = options.randomValue !== undefined ? options.randomValue : Math.random();

  // Sample from the cumulative distribution
  let cumulative = 0;
  for (const [type, probability] of Object.entries(distribution)) {
    cumulative += probability;
    if (r <= cumulative) {
      return type;
    }
  }

  // Fallback (should never reach here if probabilities sum to 1)
  return Object.keys(distribution)[0];
}

/**
 * Get the full probability distribution for a state.
 * Useful for analysis and visualization.
 *
 * @param {string} state - The student's current state
 * @returns {Object|null} Distribution object or null if state unknown
 */
export function getDistribution(state) {
  return POLICY[state] || null;
}

/**
 * Get the most likely question type for a state (no sampling).
 * Useful for deterministic behavior or analysis.
 *
 * @param {string} state - The student's current state
 * @returns {string} The question type with highest probability
 */
export function getMostLikelyQuestionType(state) {
  const distribution = POLICY[state];

  if (!distribution) {
    return 'PROBE';
  }

  let maxProb = 0;
  let maxType = 'PROBE';

  for (const [type, probability] of Object.entries(distribution)) {
    if (probability > maxProb) {
      maxProb = probability;
      maxType = type;
    }
  }

  return maxType;
}

/**
 * Validate that all policy distributions sum to 1.
 * Used for testing and debugging.
 *
 * @returns {Object} Validation results with any errors found
 */
export function validatePolicy() {
  const results = {
    valid: true,
    errors: [],
    distributions: {}
  };

  for (const [state, distribution] of Object.entries(POLICY)) {
    const sum = Object.values(distribution).reduce((a, b) => a + b, 0);
    results.distributions[state] = {
      sum,
      isValid: Math.abs(sum - 1.0) < 0.001
    };

    if (!results.distributions[state].isValid) {
      results.valid = false;
      results.errors.push(`State ${state} probabilities sum to ${sum}, not 1.0`);
    }
  }

  return results;
}

/**
 * Sample multiple question types and return frequency distribution.
 * Useful for testing that sampling matches expected probabilities.
 *
 * @param {string} state - The student's current state
 * @param {number} n - Number of samples
 * @returns {Object} Observed frequencies for each question type
 */
export function sampleDistribution(state, n = 1000) {
  const counts = {};

  for (let i = 0; i < n; i++) {
    const type = selectQuestionType(state);
    counts[type] = (counts[type] || 0) + 1;
  }

  // Convert to frequencies
  const frequencies = {};
  for (const [type, count] of Object.entries(counts)) {
    frequencies[type] = count / n;
  }

  return frequencies;
}

export default {
  POLICY,
  STATES,
  QUESTION_TYPES,
  selectQuestionType,
  getDistribution,
  getMostLikelyQuestionType,
  validatePolicy,
  sampleDistribution
};
