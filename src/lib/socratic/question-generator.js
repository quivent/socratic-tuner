/**
 * Question Generator - Closed-Loop Socratic Adaptation
 *
 * Generates natural-sounding questions based on type and context.
 * Templates are designed to be flexible and adaptable to different
 * domains and conversation contexts.
 *
 * Uses templates and context extraction to generate pedagogically appropriate
 * questions that guide the student toward insight.
 *
 * @module socratic/question-generator
 */

/**
 * All valid question types (defined here to avoid circular imports)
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
 * @typedef {Object} QuestionContext
 * @property {string} [key_concept] - Main concept being discussed
 * @property {string} [claim] - Assertion made by student
 * @property {string} [summary] - Distillation of insight
 * @property {string} [contradiction] - Something that challenges the claim
 * @property {string} [simpler_case] - Reduced version of the problem
 * @property {string} [alternative] - Alternative approach or view
 * @property {string} [new_angle] - New perspective to explore
 * @property {string} [alternative_path] - Different path forward
 * @property {string} [tangent] - Related but different topic
 * @property {string} [avoided_topic] - Topic student is avoiding
 * @property {string} [uncomfortable_conclusion] - Conclusion student may resist
 * @property {string} [complex] - Complex aspect to address later
 */

/**
 * Question templates for each type
 * Templates use {placeholder} syntax for context insertion
 *
 * These templates embody the Socratic method:
 * - Shared ignorance: The questioner does not claim to know
 * - Craft analogies: Abstract ideas grounded in practical arts
 * - Gentle irony: Questions that invite, not interrogate
 * - Productive confusion: Aporia as the birthplace of wisdom
 */
export const TEMPLATES = {
  [QUESTION_TYPES.PROBE]: [
    // Inviting shared inquiry
    "When you speak of '{key_concept}', I confess I find myself puzzled. What exactly do you mean?",
    "Help me understand - for I am often slow in these matters. What is '{key_concept}'?",
    "You use '{key_concept}' with confidence. But when I try to grasp it, I find myself uncertain. Can you help me see what you see?",
    // Craft analogies
    "A physician, when speaking of health, can point to the body made well. When you speak of '{key_concept}', what would we point to?",
    "The navigator knows their art by bringing the ship to harbor. How would we know if someone truly understood '{key_concept}'?",
    // Testing the claim
    "You say '{claim}'. I wonder - how would we recognize if this were true or false?",
    "If I were a stranger who had never encountered '{key_concept}', how would you show it to me?",
    // Definitional inquiry
    "Before we go further - and forgive me, for I am always asking such things - what is the essence of '{key_concept}'? Not an example, but the thing itself?",
  ],
  [QUESTION_TYPES.CHALLENGE]: [
    // Gentle destabilization
    "I am troubled by something, and perhaps you can help me. You say '{claim}', yet {contradiction}. How shall we understand this?",
    "Your reasoning seems sound - and yet, what if {alternative}? Would we arrive at the same place?",
    // Inviting counter-examination
    "If I were to argue against you - not because I believe otherwise, but to help us examine - what would be my strongest objection?",
    "The craftsman tests their work against the hardest case. What would be the hardest case for '{claim}'?",
    // Examining certainty
    "Certainty is precious - I have so little of it myself. What would the world need to look like for '{claim}' to be false?",
    "You speak with conviction. I admire this. But tell me - have you met someone who held the opposite view with equal conviction? What did they see that you do not?",
    // Consistency check
    "Earlier you said one thing, and now another. I may have misunderstood - I often do. But can both be true?",
    "If '{claim}' is true, what else must also be true? And do we accept those consequences?",
  ],
  [QUESTION_TYPES.SCAFFOLD]: [
    // Meeting them where they are
    "Perhaps we have tried to grasp too much at once. If we consider only {simpler_case}, can we find our footing there?",
    "I am lost in the complexity - and I suspect you may be too, though you bear it more gracefully. Where does your reasoning begin?",
    // Building from foundations
    "The builder lays the foundation before raising the walls. What is the foundation here, before we attempt {complex}?",
    "Is there a case so simple that even I might understand it? Let us start there and see what we can learn.",
    // Breaking down
    "The journey of a thousand stades begins with a single step, as they say. What is the single step here?",
    "You have shown me the whole tapestry. Can you show me a single thread, so I might understand how it is woven?",
    // Acknowledging difficulty
    "This is difficult. I do not say this to discourage you - difficulty often guards the most valuable understanding. But let us find an easier path to the same summit.",
    "What do we already know for certain? Let us build from there.",
  ],
  [QUESTION_TYPES.CONSOLIDATE]: [
    // Midwifing the insight
    "Let me see if I have followed you - for I would not want to mistake your meaning. You are saying {summary}. Have I understood?",
    "Something important has happened here. Can you state it plainly, so I may be certain I have grasped it?",
    // Making it their own
    "If you were to teach this to another - for you now understand what I still struggle with - what would you tell them first?",
    "You began uncertain. Now you speak with understanding. What changed? What do you see now that you did not see before?",
    // Grounding the discovery
    "What have we discovered that we did not know when we began?",
    "The insight you have reached - can you give it a name? Can you hold it so it does not slip away?",
    // Testing ownership
    "If someone challenged what you have just said, how would you defend it? Not with my words, but with your own understanding.",
    "You have found something. Is it yours now? Can you carry it forward?",
  ],
  [QUESTION_TYPES.REDIRECT]: [
    // Graceful pivot
    "This path has grown thorny. I wonder - what if we approached through {new_angle} instead?",
    "We seem to have reached an impasse, you and I. Let us set this aside and consider {alternative_path}. Perhaps it will illuminate what puzzles us.",
    // Following the tangent
    "Something you said about {tangent} intrigues me. May we follow it for a moment?",
    "I notice my mind keeps returning to {tangent}. Forgive the digression, but might there be something there worth examining?",
    // Craftsman's wisdom
    "The craftsman, when their first approach fails, does not abandon the work. They try a different tool. What different tool might we try?",
    "Perhaps we are asking the wrong question. What is the question beneath the question?",
    // Starting fresh
    "Let us pretend we are beginning again, knowing what we now know. Where would we start?",
    "If we began from the conclusion and worked backward, where would we find ourselves?",
  ],
  [QUESTION_TYPES.CONFRONT]: [
    // The gadfly's sting, delivered with care
    "Friend, I notice we return again and again to this point, yet never quite touch it. What makes it difficult to approach?",
    "There is something about {avoided_topic} you have not said. I may be wrong - I often am. But I sense it matters.",
    // Facing the uncomfortable
    "Let us suppose, for the sake of inquiry, that {uncomfortable_conclusion} were true. What would follow? Can we bear to look?",
    "The oracle once said I was wise only in knowing my ignorance. I wonder - is there something here you fear to know?",
    // Direct but compassionate
    "We have circled long enough, you and I. Shall we now face what we have been avoiding?",
    "You flinch when we approach this. I do not ask to cause pain, but because the flinching tells me something important lies there.",
    // Challenging avoidance
    "Is it the conclusion you resist, or what the conclusion would demand of you?",
    "What would you lose if you admitted what I think you already know?",
  ],
  [QUESTION_TYPES.SILENCE]: [
    // Pregnant pause
    "",
    "...",
    // Minimal invitation
    "Say more.",
    "Go on.",
    "Yes?",
    // Patient presence
    "I am listening.",
    "Continue - I would hear the rest.",
    // Space for thought
    "Take your time.",
  ],
};

/**
 * Generate a question of the specified type using context
 *
 * @param {string} type - Question type from QUESTION_TYPES
 * @param {QuestionContext} context - Context extracted from student response
 * @returns {string} The generated question
 */
export function generateQuestion(type, context) {
  const templates = TEMPLATES[type];
  if (!templates || templates.length === 0) {
    return "What do you think?"; // Ultimate fallback
  }

  // Select a random template
  const template = templates[Math.floor(Math.random() * templates.length)];

  // Fill in template with context
  return template.replace(/\{(\w+)\}/g, (match, key) => {
    return context[key] || match;
  });
}

/**
 * Generate a question with a specific template index (for testing/determinism)
 *
 * @param {string} type - Question type
 * @param {QuestionContext} context - Context
 * @param {number} templateIndex - Index of template to use
 * @returns {string} The generated question
 */
export function generateQuestionDeterministic(type, context, templateIndex) {
  const templates = TEMPLATES[type];
  if (!templates || templates.length === 0) {
    return "What do you think?";
  }

  const template = templates[templateIndex % templates.length];
  return template.replace(/\{(\w+)\}/g, (match, key) => {
    return context[key] || match;
  });
}

/**
 * Extract context from the student's response for question generation
 *
 * This performs simple NLP-like extraction to identify:
 * - Key concepts mentioned
 * - Claims/assertions made
 * - Potential contradictions
 * - Simplification opportunities
 *
 * @param {string} response - The student's response text
 * @param {Array<Object>} [previousTurns=[]] - Previous turns for context
 * @returns {QuestionContext} Extracted context
 */
export function extractContext(response, previousTurns = []) {
  // Split into sentences
  const sentences = response.split(/[.!?]+/).filter(s => s.trim());
  const lastSentence = sentences[sentences.length - 1] || '';
  const firstSentence = sentences[0] || '';

  // Extract key phrase (quoted text or first few significant words)
  const keyPhrase = extractKeyPhrase(response);

  // Create context object
  const context = {
    key_concept: keyPhrase,
    claim: lastSentence.trim(),
    summary: summarize(response),
    // These require more sophisticated extraction or model assistance
    contradiction: extractContradiction(response, previousTurns),
    simpler_case: extractSimplerCase(response),
    alternative: extractAlternative(response),
    new_angle: extractNewAngle(response, previousTurns),
    alternative_path: extractAlternativePath(response),
    tangent: extractTangent(response),
    avoided_topic: extractAvoidedTopic(response, previousTurns),
    uncomfortable_conclusion: extractUncomfortableConclusion(response),
    complex: extractComplex(response),
  };

  return context;
}

/**
 * Extract a key phrase from text
 * Prioritizes quoted terms, then falls back to significant words
 */
function extractKeyPhrase(text) {
  // Check for quoted terms
  const quoted = text.match(/"([^"]+)"/);
  if (quoted) return quoted[1];

  // Check for technical-looking terms (capitalized, compound words)
  const technical = text.match(/\b[A-Z][a-z]+(?:[A-Z][a-z]+)+\b/);
  if (technical) return technical[0];

  // Fall back to first few significant words
  const words = text.split(/\s+/)
    .filter(w => w.length > 3 && !isStopWord(w))
    .slice(0, 4);
  return words.join(' ') || 'this';
}

/**
 * Create a simple summary of the response
 */
function summarize(text) {
  // Return first sentence or truncated text
  const firstSentence = text.split(/[.!?]/)[0];
  if (firstSentence.length > 100) {
    return firstSentence.slice(0, 100) + '...';
  }
  return firstSentence.trim();
}

/**
 * Extract potential contradictions
 * Looks for conflicting statements or tension with previous turns
 */
function extractContradiction(response, previousTurns) {
  // Look for "but", "however", "although" patterns
  const contrastMatch = response.match(/\b(?:but|however|although|yet)\s+([^.!?]+)/i);
  if (contrastMatch) return contrastMatch[1].trim();

  // Check for contradiction with previous turns
  if (previousTurns.length > 0) {
    const lastTurn = previousTurns[previousTurns.length - 1];
    // This would ideally use semantic similarity
    return '[opposing view from context]';
  }

  return '[a counterexample]';
}

/**
 * Extract a simpler case from the discussion
 */
function extractSimplerCase(response) {
  // Look for complexity indicators and suggest simplification
  if (response.includes(' and ') || response.includes(' or ')) {
    return 'just one part of this';
  }
  if (response.match(/\d+/)) {
    return 'n=1';
  }
  return 'the base case';
}

/**
 * Extract an alternative perspective
 */
function extractAlternative(response) {
  // Look for definitive statements that could have alternatives
  if (response.match(/\b(always|never|must|cannot)\b/i)) {
    return 'there were exceptions';
  }
  return 'someone disagreed';
}

/**
 * Extract a new angle to explore
 */
function extractNewAngle(response, previousTurns) {
  // Look for unexplored aspects
  const topics = ['the opposite perspective', 'the practical implications',
                  'the theoretical foundation', 'a concrete example'];
  return topics[Math.floor(Math.random() * topics.length)];
}

/**
 * Extract an alternative path
 */
function extractAlternativePath(response) {
  return 'approaching from first principles';
}

/**
 * Extract a tangent to explore
 */
function extractTangent(response) {
  // Find noun phrases that could be tangents
  const nouns = response.match(/\b[a-z]+(?:tion|ment|ness|ity)\b/gi);
  if (nouns && nouns.length > 0) {
    return nouns[0];
  }
  return 'a related concept';
}

/**
 * Extract avoided topics (requires history analysis)
 */
function extractAvoidedTopic(response, previousTurns) {
  return 'the core assumption';
}

/**
 * Extract potentially uncomfortable conclusions
 */
function extractUncomfortableConclusion(response) {
  // Look for hedging language
  if (response.match(/\b(maybe|perhaps|might|possibly)\b/i)) {
    return 'your initial assumption was wrong';
  }
  return 'the opposite were true';
}

/**
 * Extract complex aspects to defer
 */
function extractComplex(response) {
  // Find the most complex-looking part
  const clauses = response.split(/,|;/).filter(c => c.length > 20);
  if (clauses.length > 0) {
    return clauses[clauses.length - 1].trim().slice(0, 50);
  }
  return 'the full picture';
}

/**
 * Check if a word is a stop word (common words to filter)
 */
function isStopWord(word) {
  const stopWords = new Set([
    'the', 'a', 'an', 'is', 'are', 'was', 'were', 'be', 'been', 'being',
    'have', 'has', 'had', 'do', 'does', 'did', 'will', 'would', 'could',
    'should', 'may', 'might', 'must', 'shall', 'can', 'need', 'dare',
    'ought', 'used', 'to', 'of', 'in', 'for', 'on', 'with', 'at', 'by',
    'from', 'as', 'into', 'through', 'during', 'before', 'after',
    'above', 'below', 'between', 'under', 'again', 'further', 'then',
    'once', 'here', 'there', 'when', 'where', 'why', 'how', 'all', 'each',
    'few', 'more', 'most', 'other', 'some', 'such', 'no', 'nor', 'not',
    'only', 'own', 'same', 'so', 'than', 'too', 'very', 'just', 'also',
    'now', 'that', 'this', 'these', 'those', 'what', 'which', 'who',
    'whom', 'whose', 'and', 'but', 'if', 'or', 'because', 'until',
    'while', 'although', 'though', 'after', 'before', 'since', 'unless'
  ]);
  return stopWords.has(word.toLowerCase());
}

/**
 * Add a custom template to a question type
 *
 * @param {string} type - Question type
 * @param {string} template - Template string with {placeholders}
 */
export function addTemplate(type, template) {
  if (TEMPLATES[type]) {
    TEMPLATES[type].push(template);
  }
}

/**
 * Get all templates for a question type
 *
 * @param {string} type - Question type
 * @returns {string[]} Array of template strings
 */
export function getTemplates(type) {
  return TEMPLATES[type] ? [...TEMPLATES[type]] : [];
}
