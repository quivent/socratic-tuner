/**
 * Signal Interpreter - Translates neurotransmitter signals into student cognitive states
 *
 * The signals partition the student's cognitive state into interpretable regions.
 * This enables closed-loop Socratic adaptation where the teacher's next move
 * is determined by the student's current state.
 *
 * Based on the Closed-Loop Socratic Adaptation System design.
 *
 * Primary Signals:
 * - dopamine_peak: 0.0-1.0, insight/improvement occurring
 * - gaba_mean: 0.0-1.0, inhibition/consolidation gate
 * - delta: -1.0-1.0, pattern change from previous turn
 * - trajectory_score: -1.0-1.0, direction of movement
 *
 * Six Cognitive States:
 * - INSIGHT: Breakthrough moment, student is discovering
 * - CONSOLIDATING: Learning is being locked in
 * - EXPLORING: Active search, trying approaches
 * - STUCK: Not improving, not blocked, needs new angle
 * - BLOCKED: Inhibition preventing progress
 * - REGRESSING: Getting worse, wrong direction
 *
 * @module socratic/signal-interpreter
 */

// ============================================================================
// Constants and Thresholds
// ============================================================================

/**
 * Signal thresholds for state classification
 * These define the boundaries between cognitive states
 * Calibrated based on observed neurotransmitter patterns during learning
 */
export const THRESHOLDS = {
  /** Dopamine level indicating insight/breakthrough (>= this value) */
  DA_HIGH: 0.6,

  /** Dopamine level indicating struggle/stagnation (<= this value) */
  DA_LOW: 0.3,

  /** GABA level indicating consolidation/inhibition active (>= this value) */
  GABA_HIGH: 0.5,

  /** Delta magnitude indicating significant pattern shift (abs >= this value) */
  DELTA_SHIFT: 0.2,

  /** Mid-range dopamine bounds for EXPLORING state */
  DA_MID_LOW: 0.3,
  DA_MID_HIGH: 0.6,

  /** Minimum confidence threshold for reliable classification */
  MIN_CONFIDENCE: 0.5,

  /** Trajectory threshold for detecting improvement/decline trends */
  TRAJECTORY_POSITIVE: 0.1,
  TRAJECTORY_NEGATIVE: -0.1,
};

/**
 * Student cognitive states
 * @readonly
 * @enum {string}
 */
export const STATES = {
  INSIGHT: 'INSIGHT',             // Breakthrough moment - student is discovering
  CONSOLIDATING: 'CONSOLIDATING', // Learning being locked in - don't interrupt
  EXPLORING: 'EXPLORING',         // Active search - student trying approaches
  STUCK: 'STUCK',                 // Not improving, not blocked - needs new angle
  BLOCKED: 'BLOCKED',             // Inhibition preventing progress - needs release
  REGRESSING: 'REGRESSING',       // Getting worse - wrong direction, intervene
};

/**
 * State metadata for display and analysis
 *
 * These states reflect the Socratic understanding of the soul's movement in dialogue:
 * - INSIGHT (Anamnēsis): The moment of recollection, when latent understanding emerges
 * - CONSOLIDATING (toward Epistēmē): Knowledge crystallizing, becoming the student's own
 * - EXPLORING (Zētēsis): Active seeking, the soul in genuine inquiry
 * - STUCK (between Doxa and Aporia): Old certainty shaken, new understanding not yet born
 * - BLOCKED (Phugē): Flight, resistance - the soul turning away from uncomfortable truth
 * - REGRESSING: Ground being lost - requires return to simpler foundations
 */
export const STATE_INFO = {
  [STATES.INSIGHT]: {
    name: 'INSIGHT',
    greekName: 'Anamnēsis',
    description: 'The student is discovering what they already knew. The midwife must not interfere with the birth.',
    color: '#FFD700',        // Gold
    bgColor: 'rgba(255, 215, 0, 0.15)',
    icon: '💡',
    severity: 'positive',
    teacherAction: 'consolidate or silence - let the insight complete itself',
    waitRecommended: true,
    socraticPrinciple: 'The understanding emerges from within. Your task is to witness, not to add.',
  },
  [STATES.CONSOLIDATING]: {
    name: 'CONSOLIDATING',
    greekName: 'toward Epistēmē',
    description: 'The student is making the knowledge their own. This is sacred ground - do not disturb.',
    color: '#4169E1',        // Royal Blue
    bgColor: 'rgba(65, 105, 225, 0.15)',
    icon: '🔒',
    severity: 'positive',
    teacherAction: 'silence or gentle consolidation - help them name what they have found',
    waitRecommended: true,
    socraticPrinciple: 'They must be able to teach it. Only then do they truly know it.',
  },
  [STATES.EXPLORING]: {
    name: 'EXPLORING',
    greekName: 'Zētēsis',
    description: 'The student seeks genuinely. Their defenses are lowered. Guide with care.',
    color: '#32CD32',        // Lime Green
    bgColor: 'rgba(50, 205, 50, 0.15)',
    icon: '🔍',
    severity: 'neutral',
    teacherAction: 'probe to deepen, challenge to test, scaffold if they waver',
    waitRecommended: false,
    socraticPrinciple: 'The seeking soul is open. Your questions can now reach them.',
  },
  [STATES.STUCK]: {
    name: 'STUCK',
    greekName: 'approaching Aporia',
    description: 'Old certainty has dissolved, but new understanding has not emerged. This confusion is productive if we are patient.',
    color: '#FFA500',        // Orange
    bgColor: 'rgba(255, 165, 0, 0.15)',
    icon: '🔄',
    severity: 'negative',
    teacherAction: 'scaffold to simpler ground, or redirect to a fresh angle',
    waitRecommended: false,
    socraticPrinciple: 'Aporia is the womb of wisdom. Do not rush to fill the emptiness.',
  },
  [STATES.BLOCKED]: {
    name: 'BLOCKED',
    greekName: 'Phugē',
    description: 'The student resists - perhaps they glimpse where inquiry leads and flinch. The gadfly must sting, but with care.',
    color: '#DC143C',        // Crimson
    bgColor: 'rgba(220, 20, 60, 0.15)',
    icon: '🚫',
    severity: 'negative',
    teacherAction: 'confront the avoidance gently, or redirect around the obstacle',
    waitRecommended: false,
    socraticPrinciple: 'What we avoid often guards what we most need to understand.',
  },
  [STATES.REGRESSING]: {
    name: 'REGRESSING',
    greekName: 'losing ground',
    description: 'Understanding slips away. We have moved too fast, or the foundation was unsound. Return to simpler things.',
    color: '#8B0000',        // Dark Red
    bgColor: 'rgba(139, 0, 0, 0.15)',
    icon: '📉',
    severity: 'negative',
    teacherAction: 'scaffold back to solid ground - find what they do know and build again',
    waitRecommended: false,
    socraticPrinciple: 'If the student regresses, the teacher has moved too fast. This is our error, not theirs.',
  },
};

/**
 * Default signal values when data is missing
 */
export const DEFAULT_SIGNALS = {
  dopamine_peak: 0.5,
  gaba_mean: 0.5,
  delta: 0,
  trajectory_score: 0,
  ne_mean: 0.5,
  ach_peak: 0.5,
  serotonin_mean: 0.5,
  glutamate_mean: 0.5,
};

// ============================================================================
// Type Definitions
// ============================================================================

/**
 * @typedef {Object} SignalData
 * @property {number} dopamine_peak - Dopamine peak value (0.0-1.0)
 * @property {number} gaba_mean - Mean GABA level (0.0-1.0)
 * @property {number} [delta] - Pattern change from previous turn (-1.0 to 1.0)
 * @property {number} [trajectory_score] - Direction of movement (-1.0 to 1.0)
 * @property {number} [ne_mean] - Norepinephrine mean (0.0-1.0)
 * @property {number} [ach_peak] - Acetylcholine peak (0.0-1.0)
 * @property {number} [serotonin_mean] - Serotonin mean (0.0-1.0)
 * @property {number} [glutamate_mean] - Glutamate mean (0.0-1.0)
 */

/**
 * @typedef {Object} StateInterpretation
 * @property {string} state - The classified student state
 * @property {number} confidence - Confidence in the classification (0.0-1.0)
 * @property {number} trajectory - Computed trajectory from previous signals
 * @property {string} description - Human-readable description of the state
 * @property {Object} signals - Normalized signals used for classification
 * @property {Object} metadata - Additional classification details
 */

// ============================================================================
// Core Interpretation Functions
// ============================================================================

/**
 * Interpret neurotransmitter signals to classify student's cognitive state
 *
 * State classification logic:
 * ```
 *                     dopamine_peak
 *                     LOW         HIGH
 *                  +----------+----------+
 *            LOW   |  STUCK   |  INSIGHT |
 * gaba_mean        |          |          |
 *            HIGH  | BLOCKED  |  CONSOL  |
 *                  +----------+----------+
 *
 * Combined with delta:
 *   - delta > 0.2  -> SHIFTING (pattern changing)
 *   - delta < -0.2 -> REGRESSING (pattern degrading)
 *   - |delta| < 0.2 -> STABLE
 * ```
 *
 * @param {SignalData} signals - Current turn's neurotransmitter signals
 * @param {SignalData|null} [previousSignals=null] - Previous turn's signals for trajectory
 * @returns {StateInterpretation} The interpreted state with confidence
 */
export function interpretSignals(signals, previousSignals = null) {
  // Handle edge case: no signals provided
  if (!signals || typeof signals !== 'object') {
    return createDefaultInterpretation('No signal data provided');
  }

  // Normalize and validate signals with defaults
  const normalizedSignals = normalizeSignals(signals);
  const {
    dopamine_peak,
    gaba_mean,
    delta,
    trajectory_score,
  } = normalizedSignals;

  // Compute trajectory if we have history
  const trajectory = previousSignals
    ? computeTrajectory(normalizedSignals, previousSignals)
    : trajectory_score || 0;

  // Effective delta: use provided delta or compute from trajectory
  const effectiveDelta = delta !== 0 ? delta : trajectory;

  // Initialize classification variables
  let state = STATES.EXPLORING; // Default fallback
  let confidence = 0.6;
  const factors = [];

  // Classification logic based on dopamine and GABA quadrants
  if (dopamine_peak >= THRESHOLDS.DA_HIGH) {
    // High dopamine: INSIGHT or CONSOLIDATING
    if (gaba_mean >= THRESHOLDS.GABA_HIGH) {
      state = STATES.CONSOLIDATING;
      confidence = computeConfidence(dopamine_peak, gaba_mean, 0.9);
      factors.push('high DA + high GABA = consolidation');
    } else {
      state = STATES.INSIGHT;
      confidence = computeConfidence(dopamine_peak, 1 - gaba_mean, 0.9);
      factors.push('high DA + low GABA = insight');
    }
  } else if (dopamine_peak <= THRESHOLDS.DA_LOW) {
    // Low dopamine: check delta first for REGRESSING
    if (effectiveDelta < -THRESHOLDS.DELTA_SHIFT) {
      state = STATES.REGRESSING;
      confidence = computeConfidence(1 - dopamine_peak, Math.abs(effectiveDelta), 0.8);
      factors.push('low DA + negative delta = regressing');
    } else if (gaba_mean >= THRESHOLDS.GABA_HIGH) {
      state = STATES.BLOCKED;
      confidence = computeConfidence(1 - dopamine_peak, gaba_mean, 0.85);
      factors.push('low DA + high GABA = blocked');
    } else {
      state = STATES.STUCK;
      confidence = computeConfidence(1 - dopamine_peak, 1 - gaba_mean, 0.7);
      factors.push('low DA + low GABA = stuck');
    }
  } else {
    // Mid-range dopamine: EXPLORING
    // But check for regression pattern even in mid-range
    if (effectiveDelta < -THRESHOLDS.DELTA_SHIFT && trajectory < THRESHOLDS.TRAJECTORY_NEGATIVE) {
      state = STATES.REGRESSING;
      confidence = 0.65;
      factors.push('mid DA but strongly negative trajectory = regressing');
    } else {
      state = STATES.EXPLORING;
      // Confidence based on how clearly mid-range the dopamine is
      const midRangeClarity = 1 - Math.abs(dopamine_peak - 0.45) * 2;
      confidence = Math.max(0.5, Math.min(0.75, 0.6 + midRangeClarity * 0.15));
      factors.push('mid-range DA = exploring');
    }
  }

  // Build result object
  return {
    state,
    confidence: Math.round(confidence * 100) / 100,
    trajectory: Math.round(trajectory * 1000) / 1000,
    description: STATE_INFO[state].description,
    signals: normalizedSignals,
    metadata: {
      factors,
      thresholds: THRESHOLDS,
      stateInfo: STATE_INFO[state],
      rawSignals: signals,
      hadPreviousSignals: previousSignals !== null,
      effectiveDelta,
    },
  };
}

/**
 * Create a default interpretation when signals are invalid
 *
 * @param {string} reason - Reason for default interpretation
 * @returns {StateInterpretation} Default interpretation
 */
function createDefaultInterpretation(reason) {
  return {
    state: STATES.EXPLORING,
    confidence: 0.3,
    trajectory: 0,
    description: STATE_INFO[STATES.EXPLORING].description,
    signals: { ...DEFAULT_SIGNALS },
    metadata: {
      factors: [`default: ${reason}`],
      thresholds: THRESHOLDS,
      stateInfo: STATE_INFO[STATES.EXPLORING],
      rawSignals: null,
      hadPreviousSignals: false,
      effectiveDelta: 0,
    },
  };
}

/**
 * Normalize signals with validation and defaults
 *
 * @param {Object} signals - Raw signals object
 * @returns {Object} Normalized signals with all required fields
 */
export function normalizeSignals(signals) {
  if (!signals || typeof signals !== 'object') {
    return { ...DEFAULT_SIGNALS };
  }

  return {
    dopamine_peak: clamp(signals.dopamine_peak ?? DEFAULT_SIGNALS.dopamine_peak, 0, 1),
    gaba_mean: clamp(signals.gaba_mean ?? DEFAULT_SIGNALS.gaba_mean, 0, 1),
    delta: clamp(signals.delta ?? DEFAULT_SIGNALS.delta, -1, 1),
    trajectory_score: clamp(signals.trajectory_score ?? DEFAULT_SIGNALS.trajectory_score, -1, 1),
    ne_mean: clamp(signals.ne_mean ?? DEFAULT_SIGNALS.ne_mean, 0, 1),
    ach_peak: clamp(signals.ach_peak ?? DEFAULT_SIGNALS.ach_peak, 0, 1),
    serotonin_mean: clamp(signals.serotonin_mean ?? DEFAULT_SIGNALS.serotonin_mean, 0, 1),
    glutamate_mean: clamp(signals.glutamate_mean ?? DEFAULT_SIGNALS.glutamate_mean, 0, 1),
  };
}

/**
 * Compute trajectory from current and previous signals
 *
 * @param {Object} current - Current normalized signals
 * @param {Object} previous - Previous normalized signals
 * @returns {number} Trajectory score (-1 to 1)
 */
export function computeTrajectory(current, previous) {
  if (!previous || typeof previous !== 'object') {
    return 0;
  }

  const prevNormalized = normalizeSignals(previous);

  // Primary trajectory is dopamine change
  const dopamineChange = current.dopamine_peak - prevNormalized.dopamine_peak;

  // Secondary factors
  const gabaChange = current.gaba_mean - prevNormalized.gaba_mean;
  const neChange = (current.ne_mean || 0.5) - (prevNormalized.ne_mean || 0.5);

  // Weighted combination: dopamine is primary, others modulate
  // Increasing GABA while DA is high is positive (consolidating)
  // Increasing GABA while DA is low is negative (blocking)
  const gabaEffect = current.dopamine_peak > 0.5 ? gabaChange * 0.2 : -gabaChange * 0.2;

  // NE (focus) changes add to trajectory
  const neEffect = neChange * 0.1;

  const trajectory = dopamineChange + gabaEffect + neEffect;

  return clamp(trajectory, -1, 1);
}

/**
 * Compute confidence score based on signal strengths
 *
 * @param {number} primaryStrength - Strength of primary signal (0-1)
 * @param {number} secondaryStrength - Strength of supporting signal (0-1)
 * @param {number} baseConfidence - Base confidence for this classification
 * @returns {number} Confidence score (0-1)
 */
function computeConfidence(primaryStrength, secondaryStrength, baseConfidence) {
  // Higher signal strengths increase confidence
  const signalBoost = (primaryStrength * 0.6 + secondaryStrength * 0.4) * 0.15;
  return Math.min(0.99, baseConfidence + signalBoost);
}

// ============================================================================
// State Analysis Helper Functions
// ============================================================================

/**
 * Determine if the state indicates a breakthrough moment
 *
 * @param {string} state - The classified state
 * @returns {boolean} True if this is a breakthrough moment
 */
export function isBreakthroughState(state) {
  return state === STATES.INSIGHT || state === STATES.CONSOLIDATING;
}

/**
 * Check if state indicates the student is making progress
 *
 * @param {string} state - Cognitive state
 * @returns {boolean} True if state indicates progress
 */
export function isProgressState(state) {
  return [STATES.INSIGHT, STATES.CONSOLIDATING, STATES.EXPLORING].includes(state);
}

/**
 * Determine if the state requires immediate intervention
 *
 * @param {string} state - The classified state
 * @returns {boolean} True if intervention is needed
 */
export function needsIntervention(state) {
  return state === STATES.STUCK || state === STATES.BLOCKED || state === STATES.REGRESSING;
}

/**
 * Get the severity level of a state (for UI display)
 *
 * @param {string} state - The classified state
 * @returns {'positive'|'neutral'|'negative'} Severity level
 */
export function getStateSeverity(state) {
  const info = STATE_INFO[state];
  return info ? info.severity : 'neutral';
}

/**
 * Get a color for the state (for visualization)
 *
 * @param {string} state - The classified state
 * @returns {string} Hex color code
 */
export function getStateColor(state) {
  const info = STATE_INFO[state];
  return info ? info.color : '#9E9E9E';
}

/**
 * Get background color for the state
 *
 * @param {string} state - The classified state
 * @returns {string} RGBA color string
 */
export function getStateBgColor(state) {
  const info = STATE_INFO[state];
  return info ? info.bgColor : 'rgba(158, 158, 158, 0.15)';
}

/**
 * Get icon for the state
 *
 * @param {string} state - The classified state
 * @returns {string} Emoji icon
 */
export function getStateIcon(state) {
  const info = STATE_INFO[state];
  return info ? info.icon : '❓';
}

/**
 * Get intervention urgency level (0-3)
 *
 * @param {string} state - Cognitive state
 * @returns {number} Urgency level: 0=none, 1=low, 2=medium, 3=high
 */
export function getInterventionUrgency(state) {
  const urgencyMap = {
    [STATES.INSIGHT]: 0,
    [STATES.CONSOLIDATING]: 0,
    [STATES.EXPLORING]: 1,
    [STATES.STUCK]: 2,
    [STATES.BLOCKED]: 2,
    [STATES.REGRESSING]: 3,
  };
  return urgencyMap[state] ?? 1;
}

/**
 * Determine if teacher should wait (not interrupt)
 *
 * @param {string} state - Cognitive state
 * @param {number} [confidence=0.5] - Classification confidence
 * @returns {boolean} True if teacher should wait
 */
export function shouldWait(state, confidence = 0.5) {
  const info = STATE_INFO[state];
  if (!info) return false;

  // Always wait during consolidation
  if (state === STATES.CONSOLIDATING) return true;

  // Wait during high-confidence insight moments
  if (state === STATES.INSIGHT && confidence > 0.8) return true;

  // Wait if exploring productively
  if (state === STATES.EXPLORING && confidence > 0.7) return true;

  return info.waitRecommended;
}

/**
 * Get recommended teacher action for the state
 *
 * @param {string} state - Cognitive state
 * @returns {string} Recommended teacher action
 */
export function getTeacherAction(state) {
  const info = STATE_INFO[state];
  return info ? info.teacherAction : 'observe';
}

/**
 * Get state transition likelihood
 * What states might the student transition to from current state?
 *
 * @param {string} currentState - Current cognitive state
 * @returns {Object} Map of possible next states with likelihoods
 */
export function getTransitionLikelihoods(currentState) {
  const transitions = {
    [STATES.INSIGHT]: {
      [STATES.CONSOLIDATING]: 0.4,
      [STATES.EXPLORING]: 0.3,
      [STATES.INSIGHT]: 0.2,
      [STATES.STUCK]: 0.1,
    },
    [STATES.CONSOLIDATING]: {
      [STATES.EXPLORING]: 0.4,
      [STATES.INSIGHT]: 0.3,
      [STATES.CONSOLIDATING]: 0.2,
      [STATES.STUCK]: 0.1,
    },
    [STATES.EXPLORING]: {
      [STATES.INSIGHT]: 0.25,
      [STATES.EXPLORING]: 0.3,
      [STATES.STUCK]: 0.25,
      [STATES.CONSOLIDATING]: 0.1,
      [STATES.BLOCKED]: 0.1,
    },
    [STATES.STUCK]: {
      [STATES.EXPLORING]: 0.3,
      [STATES.STUCK]: 0.25,
      [STATES.BLOCKED]: 0.2,
      [STATES.INSIGHT]: 0.15,
      [STATES.REGRESSING]: 0.1,
    },
    [STATES.BLOCKED]: {
      [STATES.STUCK]: 0.3,
      [STATES.BLOCKED]: 0.25,
      [STATES.EXPLORING]: 0.2,
      [STATES.REGRESSING]: 0.15,
      [STATES.INSIGHT]: 0.1,
    },
    [STATES.REGRESSING]: {
      [STATES.STUCK]: 0.35,
      [STATES.BLOCKED]: 0.25,
      [STATES.REGRESSING]: 0.2,
      [STATES.EXPLORING]: 0.15,
      [STATES.INSIGHT]: 0.05,
    },
  };

  return transitions[currentState] || transitions[STATES.EXPLORING];
}

/**
 * Analyze a sequence of states for patterns
 *
 * @param {Array<string>} stateHistory - Array of past states (oldest first)
 * @returns {Object} Pattern analysis
 */
export function analyzeStatePattern(stateHistory) {
  if (!Array.isArray(stateHistory) || stateHistory.length === 0) {
    return {
      trend: 'unknown',
      stability: 0,
      progressRatio: 0,
      stuckCount: 0,
      blockedCount: 0,
      insightCount: 0,
      regressingCount: 0,
      pattern: 'insufficient_data',
      totalStates: 0,
    };
  }

  const progressStates = stateHistory.filter(s => isProgressState(s)).length;
  const stuckCount = stateHistory.filter(s => s === STATES.STUCK).length;
  const blockedCount = stateHistory.filter(s => s === STATES.BLOCKED).length;
  const insightCount = stateHistory.filter(s => s === STATES.INSIGHT).length;
  const consolidatingCount = stateHistory.filter(s => s === STATES.CONSOLIDATING).length;
  const regressingCount = stateHistory.filter(s => s === STATES.REGRESSING).length;

  // Calculate stability (how often state stays the same)
  let sameCount = 0;
  for (let i = 1; i < stateHistory.length; i++) {
    if (stateHistory[i] === stateHistory[i - 1]) sameCount++;
  }
  const stability = stateHistory.length > 1
    ? sameCount / (stateHistory.length - 1)
    : 0;

  // Determine overall trend
  const recentStates = stateHistory.slice(-5);
  const recentProgress = recentStates.filter(s => isProgressState(s)).length;
  const recentProblems = recentStates.filter(s => needsIntervention(s)).length;

  let trend = 'stable';
  if (recentProgress > recentProblems + 1) trend = 'improving';
  else if (recentProblems > recentProgress + 1) trend = 'declining';

  // Identify patterns
  let pattern = 'mixed';
  if (stability > 0.6) {
    const lastState = stateHistory[stateHistory.length - 1];
    if (lastState === STATES.STUCK) pattern = 'stuck_loop';
    else if (lastState === STATES.BLOCKED) pattern = 'blocked_loop';
    else pattern = 'stable';
  }
  if (insightCount >= 2 && stateHistory.slice(-3).includes(STATES.INSIGHT)) {
    pattern = 'breakthrough_sequence';
  }
  if (regressingCount > stateHistory.length * 0.3) {
    pattern = 'regression_pattern';
  }
  if (blockedCount > stateHistory.length * 0.4) {
    pattern = 'blocked_pattern';
  }

  return {
    trend,
    stability: Math.round(stability * 100) / 100,
    progressRatio: Math.round((progressStates / stateHistory.length) * 100) / 100,
    stuckCount,
    blockedCount,
    insightCount,
    consolidatingCount,
    regressingCount,
    pattern,
    totalStates: stateHistory.length,
  };
}

/**
 * Get recommended teacher stance based on state and context
 *
 * @param {string} state - Current cognitive state
 * @param {Object} [context={}] - Additional context
 * @param {number} [context.confidence] - Classification confidence
 * @param {Array<string>} [context.recentStates] - Recent state history
 * @returns {Object} Recommended teacher stance
 */
export function getTeacherStance(state, context = {}) {
  const { confidence = 0.5, recentStates = [] } = context;

  const stances = {
    [STATES.INSIGHT]: {
      stance: 'supportive',
      intensity: 'low',
      approach: 'Let the insight develop. Ask for clarification only.',
      waitTime: 'long',
    },
    [STATES.CONSOLIDATING]: {
      stance: 'silent',
      intensity: 'minimal',
      approach: 'Memory is forming. Wait for student to continue.',
      waitTime: 'very_long',
    },
    [STATES.EXPLORING]: {
      stance: 'curious',
      intensity: 'medium',
      approach: 'Guide with questions. Probe understanding.',
      waitTime: 'medium',
    },
    [STATES.STUCK]: {
      stance: 'redirecting',
      intensity: 'medium-high',
      approach: 'Offer a new angle. Scaffold if needed.',
      waitTime: 'short',
    },
    [STATES.BLOCKED]: {
      stance: 'confronting',
      intensity: 'high',
      approach: 'Break the pattern. Address the block directly.',
      waitTime: 'short',
    },
    [STATES.REGRESSING]: {
      stance: 'scaffolding',
      intensity: 'high',
      approach: 'Step back. Rebuild from simpler foundation.',
      waitTime: 'short',
    },
  };

  const baseStance = { ...(stances[state] || stances[STATES.EXPLORING]) };

  // Adjust based on confidence
  if (confidence < 0.6) {
    baseStance.approach += ' (Low confidence - observe more before acting.)';
    baseStance.waitTime = 'medium';
  }

  // Adjust based on recent history
  if (recentStates.length >= 3) {
    const pattern = analyzeStatePattern(recentStates);
    if (pattern.pattern === 'stuck_loop') {
      baseStance.approach = 'Pattern detected: student is looping. Try a significantly different approach.';
      baseStance.intensity = 'high';
    } else if (pattern.pattern === 'breakthrough_sequence') {
      baseStance.approach = 'Momentum building. Support without interrupting the flow.';
      baseStance.intensity = 'low';
    }
  }

  return baseStance;
}

// ============================================================================
// Signal Quality and Validation
// ============================================================================

/**
 * Assess the quality/reliability of signal data
 *
 * @param {Object} signals - Signals to assess
 * @returns {Object} Quality assessment
 */
export function assessSignalQuality(signals) {
  if (!signals || typeof signals !== 'object') {
    return {
      quality: 'poor',
      score: 0,
      issues: ['No signal data provided'],
      usable: false,
    };
  }

  const issues = [];
  let score = 100;

  // Check for required signals
  const requiredSignals = ['dopamine_peak', 'gaba_mean'];
  for (const signal of requiredSignals) {
    if (signals[signal] === undefined || signals[signal] === null) {
      issues.push(`Missing required signal: ${signal}`);
      score -= 30;
    }
  }

  // Check for helpful signals
  const helpfulSignals = ['delta', 'trajectory_score', 'ne_mean', 'ach_peak'];
  for (const signal of helpfulSignals) {
    if (signals[signal] === undefined || signals[signal] === null) {
      issues.push(`Missing helpful signal: ${signal}`);
      score -= 5;
    }
  }

  // Check for out-of-range values
  const rangeChecks = [
    { key: 'dopamine_peak', min: 0, max: 1 },
    { key: 'gaba_mean', min: 0, max: 1 },
    { key: 'delta', min: -1, max: 1 },
    { key: 'trajectory_score', min: -1, max: 1 },
  ];

  for (const { key, min, max } of rangeChecks) {
    const val = signals[key];
    if (val !== undefined && (val < min || val > max)) {
      issues.push(`Out of range: ${key}=${val} (expected ${min}-${max})`);
      score -= 10;
    }
  }

  // Check for NaN values
  for (const [key, val] of Object.entries(signals)) {
    if (typeof val === 'number' && isNaN(val)) {
      issues.push(`NaN value for: ${key}`);
      score -= 15;
    }
  }

  // Check for suspiciously uniform values
  const values = [signals.dopamine_peak, signals.gaba_mean, signals.ne_mean, signals.ach_peak]
    .filter(v => v !== undefined && !isNaN(v));
  if (values.length >= 3) {
    const allSame = values.every(v => Math.abs(v - values[0]) < 0.01);
    if (allSame) {
      issues.push('Suspiciously uniform values - may indicate measurement issue');
      score -= 15;
    }
  }

  score = Math.max(0, score);

  let quality = 'excellent';
  if (score < 90) quality = 'good';
  if (score < 70) quality = 'fair';
  if (score < 50) quality = 'poor';

  return {
    quality,
    score,
    issues,
    usable: score >= 40,
  };
}

/**
 * Validate interpretation result
 *
 * @param {Object} result - Result from interpretSignals
 * @returns {boolean} True if result is valid
 */
export function isValidInterpretation(result) {
  if (!result || typeof result !== 'object') return false;
  if (!result.state || !STATE_INFO[result.state]) return false;
  if (typeof result.confidence !== 'number') return false;
  if (result.confidence < 0 || result.confidence > 1) return false;
  return true;
}

// ============================================================================
// Utility Functions
// ============================================================================

/**
 * Clamp a value to a range
 *
 * @param {number} value - Value to clamp
 * @param {number} min - Minimum value
 * @param {number} max - Maximum value
 * @returns {number} Clamped value
 */
function clamp(value, min, max) {
  if (typeof value !== 'number' || isNaN(value)) {
    return (min + max) / 2; // Return midpoint for invalid values
  }
  return Math.min(max, Math.max(min, value));
}

/**
 * Get all state names
 *
 * @returns {Array<string>} Array of state names
 */
export function getStateNames() {
  return Object.values(STATES);
}

/**
 * Get state info by name
 *
 * @param {string} stateName - Name of the state
 * @returns {Object|null} State info or null if not found
 */
export function getStateInfo(stateName) {
  return STATE_INFO[stateName] || null;
}

/**
 * Create a summary string for an interpretation result
 *
 * @param {Object} result - Result from interpretSignals
 * @returns {string} Human-readable summary
 */
export function summarizeInterpretation(result) {
  if (!isValidInterpretation(result)) {
    return 'Invalid interpretation result';
  }

  const stateInfo = STATE_INFO[result.state];
  const confidencePercent = Math.round(result.confidence * 100);

  return `State: ${result.state} (${confidencePercent}% confidence) - ${stateInfo.description}`;
}

/**
 * Compare two interpretations to determine if state changed significantly
 *
 * @param {Object} current - Current interpretation
 * @param {Object} previous - Previous interpretation
 * @returns {Object} Comparison result
 */
export function compareInterpretations(current, previous) {
  if (!isValidInterpretation(current) || !isValidInterpretation(previous)) {
    return {
      changed: false,
      improvement: null,
      confidenceDelta: 0,
      description: 'Invalid interpretation(s)',
    };
  }

  const changed = current.state !== previous.state;
  const confidenceDelta = current.confidence - previous.confidence;

  let improvement = null;
  if (changed) {
    const currentProgress = isProgressState(current.state);
    const previousProgress = isProgressState(previous.state);
    if (currentProgress && !previousProgress) improvement = true;
    else if (!currentProgress && previousProgress) improvement = false;
  }

  let description = changed
    ? `State changed: ${previous.state} -> ${current.state}`
    : `State unchanged: ${current.state}`;

  if (improvement === true) description += ' (improvement)';
  else if (improvement === false) description += ' (decline)';

  return {
    changed,
    improvement,
    confidenceDelta: Math.round(confidenceDelta * 100) / 100,
    description,
    previousState: previous.state,
    currentState: current.state,
  };
}

// ============================================================================
// Exports Summary
// ============================================================================

/**
 * Module exports:
 *
 * Constants:
 * - THRESHOLDS: Signal threshold values
 * - STATES: State enum
 * - STATE_INFO: State definitions with metadata
 * - DEFAULT_SIGNALS: Default signal values
 *
 * Core Functions:
 * - interpretSignals(signals, previousSignals): Main classification function
 * - normalizeSignals(signals): Validate and normalize signal data
 * - computeTrajectory(current, previous): Calculate trajectory from history
 *
 * State Analysis:
 * - isBreakthroughState(state): Check if breakthrough state
 * - isProgressState(state): Check if state indicates progress
 * - needsIntervention(state): Check if intervention needed
 * - getStateSeverity(state): Get severity level
 * - getStateColor(state): Get state color
 * - getStateBgColor(state): Get state background color
 * - getStateIcon(state): Get state icon
 * - getInterventionUrgency(state): Get urgency level (0-3)
 * - shouldWait(state, confidence): Determine if teacher should wait
 * - getTeacherAction(state): Get recommended teacher action
 * - getTransitionLikelihoods(state): Get likely next states
 * - analyzeStatePattern(stateHistory): Analyze state sequence patterns
 * - getTeacherStance(state, context): Get recommended teacher approach
 *
 * Validation:
 * - assessSignalQuality(signals): Assess signal data quality
 * - isValidInterpretation(result): Validate interpretation result
 *
 * Utilities:
 * - getStateNames(): Get all state names
 * - getStateInfo(name): Get state metadata
 * - summarizeInterpretation(result): Create human-readable summary
 * - compareInterpretations(current, previous): Compare two interpretations
 */
