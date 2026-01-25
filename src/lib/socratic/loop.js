/**
 * SocraticLoop - The Closed-Loop Socratic Adaptation System
 *
 * This class implements the core feedback loop that enables adaptive Socratic teaching:
 * 1. Observe student response and signals
 * 2. Interpret signals to classify cognitive state
 * 3. Select appropriate question type based on state
 * 4. Generate the next question
 * 5. Track history for analysis and learning
 *
 * The loop closes the gap between signal observation and pedagogical action,
 * enabling the teacher to adapt in real-time to the student's cognitive state.
 *
 * @module socratic/loop
 */

import { interpretSignals, STATES, isBreakthroughState, needsIntervention } from './signal-interpreter.js';
import { selectQuestionType, getMostLikelyQuestionType, POLICY } from './question-selector.js';
import { generateQuestion, extractContext } from './question-generator.js';
import { sendPrompt } from '../api.js';

/**
 * Intervention outcome definitions
 * Used to track whether question interventions were successful
 */
const INTERVENTION_SUCCESS_RULES = {
  STUCK: {
    success: ['EXPLORING', 'INSIGHT'],
    failure: ['STUCK', 'BLOCKED'],
  },
  BLOCKED: {
    success: ['EXPLORING', 'INSIGHT'],
    failure: ['BLOCKED', 'REGRESSING'],
  },
  INSIGHT: {
    success: ['CONSOLIDATING'],
    failure: ['REGRESSING'],
  },
  REGRESSING: {
    success: ['EXPLORING'],
    failure: ['REGRESSING', 'BLOCKED'],
  },
  EXPLORING: {
    success: ['INSIGHT', 'CONSOLIDATING'],
    failure: ['STUCK', 'REGRESSING'],
  },
  CONSOLIDATING: {
    success: ['CONSOLIDATING', 'EXPLORING'],
    failure: ['REGRESSING'],
  },
};

/**
 * @typedef {Object} TurnResult
 * @property {string} state - The classified student state
 * @property {number} confidence - Confidence in the state classification
 * @property {string} questionType - The selected question type
 * @property {string} question - The generated next question
 * @property {Object} signals - The neurotransmitter signals from this turn
 * @property {number} turnIdx - The turn index
 * @property {string} [modelResponse] - The model's response text
 * @property {string} [studentResponse] - The student's response that triggered this turn
 */

/**
 * @typedef {Object} TurnHistoryEntry
 * @property {string} studentResponse - What the student said
 * @property {string} modelResponse - What the model responded
 * @property {Object} signals - Neurotransmitter signals
 * @property {string} state - Classified state
 * @property {number} confidence - State classification confidence
 * @property {string} questionType - Question type selected
 * @property {string} nextQuestion - Generated next question
 * @property {number} turnIdx - Turn index
 * @property {number} timestamp - Unix timestamp
 */

/**
 * @typedef {Object} InterventionOutcome
 * @property {number} turnIdx - Turn where intervention was applied
 * @property {string} fromState - State before intervention
 * @property {string} toState - State after intervention
 * @property {string} questionType - Question type used
 * @property {boolean} success - Whether intervention was successful
 * @property {string} [question] - The actual question asked
 */

/**
 * @typedef {Object} InsightMoment
 * @property {number} turnIdx - Turn index of insight
 * @property {string} state - The insight state (INSIGHT or CONSOLIDATING)
 * @property {Object} signals - Signals at moment of insight
 * @property {string} [precedingQuestionType] - What question type preceded this
 * @property {string} [response] - The response that triggered insight
 */

/**
 * SocraticLoop - Main class for closed-loop Socratic adaptation
 */
export class SocraticLoop {
  /**
   * Create a new SocraticLoop instance
   *
   * @param {string} discourseId - The discourse/session identifier
   * @param {string|null} [mindId=null] - Optional mind identifier for persona
   */
  constructor(discourseId, mindId = null) {
    this.discourseId = discourseId;
    this.mindId = mindId;

    /** @type {TurnHistoryEntry[]} */
    this.turnHistory = [];

    /** @type {Object[]} */
    this.signalHistory = [];

    /** @type {string|null} */
    this.currentState = null;

    /** @type {number} */
    this.currentConfidence = 0;

    /** @type {boolean} */
    this.isRunning = false;
  }

  /**
   * Run a single turn of the Socratic loop
   *
   * This is the core method that:
   * 1. Sends the student response to get model response and signals
   * 2. Interprets signals to classify state
   * 3. Selects question type based on state
   * 4. Generates the next question
   * 5. Stores everything in history
   *
   * @param {string} studentResponse - The student's response text
   * @returns {Promise<TurnResult>} The turn result with state, question, and signals
   */
  async runTurn(studentResponse) {
    const turnIdx = this.turnHistory.length;

    // 1. Send to API to get model response and signals
    const result = await sendPrompt(
      this.discourseId,
      studentResponse,
      turnIdx,
      this.mindId,
      null // mind name looked up internally
    );

    const signals = result.signals || this._createDefaultSignals();
    const previousSignals = this.signalHistory[this.signalHistory.length - 1] || null;

    // 2. Interpret signals to classify state
    const interpretation = interpretSignals(signals, previousSignals);
    this.currentState = interpretation.state;
    this.currentConfidence = interpretation.confidence;

    // 3. Select question type based on state
    const questionType = selectQuestionType(this.currentState);

    // 4. Generate the next question
    const context = extractContext(result.response, this.turnHistory);
    const question = generateQuestion(questionType, context);

    // 5. Store in history
    const historyEntry = {
      studentResponse,
      modelResponse: result.response,
      signals,
      state: this.currentState,
      confidence: interpretation.confidence,
      questionType,
      nextQuestion: question,
      turnIdx,
      timestamp: Date.now(),
    };
    this.turnHistory.push(historyEntry);
    this.signalHistory.push(signals);

    // 6. Return the turn result
    return {
      state: this.currentState,
      confidence: interpretation.confidence,
      questionType,
      question,
      signals,
      turnIdx,
      modelResponse: result.response,
      studentResponse,
    };
  }

  /**
   * Get the state history for analysis
   *
   * Returns a simplified view of the turn history focused on states and signals,
   * useful for visualization and pattern analysis.
   *
   * @returns {Array<{state: string, questionType: string, dopamine: number, gaba: number, delta: number, turnIdx: number}>}
   */
  getStateHistory() {
    return this.turnHistory.map((t, idx) => ({
      state: t.state,
      questionType: t.questionType,
      dopamine: t.signals.dopamine_peak || 0,
      gaba: t.signals.gaba_mean || 0,
      delta: t.signals.delta || 0,
      turnIdx: idx,
      confidence: t.confidence,
    }));
  }

  /**
   * Find breakthrough/insight moments in the dialogue
   *
   * Identifies turns where the student achieved INSIGHT or CONSOLIDATING states,
   * along with context about what led to the breakthrough.
   *
   * @returns {InsightMoment[]} Array of insight moments with context
   */
  getInsightMoments() {
    const moments = [];

    for (let i = 0; i < this.turnHistory.length; i++) {
      const turn = this.turnHistory[i];
      if (isBreakthroughState(turn.state)) {
        const precedingTurn = i > 0 ? this.turnHistory[i - 1] : null;

        moments.push({
          turnIdx: i,
          state: turn.state,
          signals: turn.signals,
          precedingQuestionType: precedingTurn ? precedingTurn.questionType : null,
          precedingState: precedingTurn ? precedingTurn.state : null,
          response: turn.modelResponse,
          confidence: turn.confidence,
        });
      }
    }

    return moments;
  }

  /**
   * Track the success/failure of question type interventions
   *
   * Analyzes state transitions to determine whether interventions
   * (questions asked in response to certain states) were successful
   * in improving the student's cognitive state.
   *
   * @returns {InterventionOutcome[]} Array of intervention outcomes
   */
  getInterventionOutcomes() {
    const outcomes = [];

    for (let i = 0; i < this.turnHistory.length - 1; i++) {
      const currentTurn = this.turnHistory[i];
      const nextTurn = this.turnHistory[i + 1];

      const fromState = currentTurn.state;
      const toState = nextTurn.state;
      const questionType = currentTurn.questionType;

      // Determine if this was a successful intervention
      const rules = INTERVENTION_SUCCESS_RULES[fromState];
      let success = null;

      if (rules) {
        if (rules.success.includes(toState)) {
          success = true;
        } else if (rules.failure.includes(toState)) {
          success = false;
        }
        // null means neutral outcome (state maintained or changed to unlisted state)
      }

      outcomes.push({
        turnIdx: i,
        fromState,
        toState,
        questionType,
        success,
        question: currentTurn.nextQuestion,
      });
    }

    return outcomes;
  }

  /**
   * Get intervention success rates grouped by question type
   *
   * @returns {Object.<string, {successes: number, failures: number, rate: number}>}
   */
  getInterventionSuccessRates() {
    const outcomes = this.getInterventionOutcomes();
    const rates = {};

    for (const outcome of outcomes) {
      if (!rates[outcome.questionType]) {
        rates[outcome.questionType] = { successes: 0, failures: 0, neutral: 0 };
      }

      if (outcome.success === true) {
        rates[outcome.questionType].successes++;
      } else if (outcome.success === false) {
        rates[outcome.questionType].failures++;
      } else {
        rates[outcome.questionType].neutral++;
      }
    }

    // Calculate rates
    for (const type of Object.keys(rates)) {
      const total = rates[type].successes + rates[type].failures;
      rates[type].rate = total > 0 ? rates[type].successes / total : 0;
      rates[type].total = total + rates[type].neutral;
    }

    return rates;
  }

  /**
   * Get intervention success rates grouped by from-state
   *
   * @returns {Object.<string, {successes: number, failures: number, rate: number, byQuestionType: Object}>}
   */
  getInterventionSuccessRatesByState() {
    const outcomes = this.getInterventionOutcomes();
    const ratesByState = {};

    for (const outcome of outcomes) {
      if (!ratesByState[outcome.fromState]) {
        ratesByState[outcome.fromState] = {
          successes: 0,
          failures: 0,
          neutral: 0,
          byQuestionType: {},
        };
      }

      const stateData = ratesByState[outcome.fromState];

      if (outcome.success === true) {
        stateData.successes++;
      } else if (outcome.success === false) {
        stateData.failures++;
      } else {
        stateData.neutral++;
      }

      // Track by question type within state
      if (!stateData.byQuestionType[outcome.questionType]) {
        stateData.byQuestionType[outcome.questionType] = { successes: 0, failures: 0 };
      }
      if (outcome.success === true) {
        stateData.byQuestionType[outcome.questionType].successes++;
      } else if (outcome.success === false) {
        stateData.byQuestionType[outcome.questionType].failures++;
      }
    }

    // Calculate rates
    for (const state of Object.keys(ratesByState)) {
      const data = ratesByState[state];
      const total = data.successes + data.failures;
      data.rate = total > 0 ? data.successes / total : 0;

      for (const type of Object.keys(data.byQuestionType)) {
        const typeData = data.byQuestionType[type];
        const typeTotal = typeData.successes + typeData.failures;
        typeData.rate = typeTotal > 0 ? typeData.successes / typeTotal : 0;
      }
    }

    return ratesByState;
  }

  /**
   * Get state transition matrix
   *
   * Shows frequency of state-to-state transitions, useful for
   * understanding dialogue flow patterns.
   *
   * @returns {Object.<string, Object.<string, number>>}
   */
  getStateTransitionMatrix() {
    const matrix = {};

    // Initialize matrix with all states
    for (const state of Object.values(STATES)) {
      matrix[state] = {};
      for (const toState of Object.values(STATES)) {
        matrix[state][toState] = 0;
      }
    }

    // Count transitions
    for (let i = 0; i < this.turnHistory.length - 1; i++) {
      const fromState = this.turnHistory[i].state;
      const toState = this.turnHistory[i + 1].state;
      if (matrix[fromState]) {
        matrix[fromState][toState] = (matrix[fromState][toState] || 0) + 1;
      }
    }

    return matrix;
  }

  /**
   * Get a summary of the dialogue
   *
   * @returns {Object} Summary statistics
   */
  getSummary() {
    const stateHistory = this.getStateHistory();
    const insightMoments = this.getInsightMoments();
    const outcomes = this.getInterventionOutcomes();

    // Count states
    const stateCounts = {};
    for (const entry of stateHistory) {
      stateCounts[entry.state] = (stateCounts[entry.state] || 0) + 1;
    }

    // Calculate overall intervention success
    const successfulInterventions = outcomes.filter(o => o.success === true).length;
    const failedInterventions = outcomes.filter(o => o.success === false).length;
    const totalEvaluated = successfulInterventions + failedInterventions;

    return {
      totalTurns: this.turnHistory.length,
      stateCounts,
      insightMomentCount: insightMoments.length,
      interventionSuccessRate: totalEvaluated > 0 ? successfulInterventions / totalEvaluated : null,
      currentState: this.currentState,
      currentConfidence: this.currentConfidence,
      averageDopamine: this._average(stateHistory.map(s => s.dopamine)),
      averageGaba: this._average(stateHistory.map(s => s.gaba)),
    };
  }

  /**
   * Reset the loop state (clear history)
   */
  reset() {
    this.turnHistory = [];
    this.signalHistory = [];
    this.currentState = null;
    this.currentConfidence = 0;
  }

  /**
   * Load history from external source (e.g., saved session)
   *
   * @param {TurnHistoryEntry[]} history - Turn history to load
   */
  loadHistory(history) {
    this.turnHistory = [...history];
    this.signalHistory = history.map(t => t.signals);
    if (history.length > 0) {
      const lastTurn = history[history.length - 1];
      this.currentState = lastTurn.state;
      this.currentConfidence = lastTurn.confidence;
    }
  }

  /**
   * Export history for saving
   *
   * @returns {TurnHistoryEntry[]} The turn history
   */
  exportHistory() {
    return [...this.turnHistory];
  }

  /**
   * Create default signals when none are provided
   * @private
   */
  _createDefaultSignals() {
    return {
      dopamine_peak: 0.5,
      gaba_mean: 0.5,
      delta: 0,
      trajectory_score: 0,
    };
  }

  /**
   * Calculate average of an array
   * @private
   */
  _average(arr) {
    if (arr.length === 0) return 0;
    return arr.reduce((a, b) => a + b, 0) / arr.length;
  }
}

export default SocraticLoop;
