# Closed-Loop Socratic Adaptation System

**Author**: Claude Shannon (methodology)
**Date**: 2026-01-24
**Status**: Design Document

---

## The Problem

Current system:
```
Teacher asks → Student responds → Signals recorded → Next question (arbitrary)
```

The signals are observed but not used. The teacher doesn't adapt.

Required system:
```
Teacher asks → Student responds → Signals interpreted → Next question (selected based on state)
```

The signals inform the next move. The teacher closes the loop.

---

## 1. Signal State Space

The neurotransmitter signals partition the student's state into interpretable regions.

### Primary Signals (per turn)

| Signal | Range | Meaning |
|--------|-------|---------|
| `dopamine_peak` | 0.0 - 1.0 | Improvement/insight occurring |
| `gaba_mean` | 0.0 - 1.0 | Inhibition/consolidation gate |
| `delta` | -1.0 - 1.0 | Pattern change from previous turn |
| `trajectory_score` | -1.0 - 1.0 | Direction of movement (improving/declining) |

### Derived States

From these signals, we can classify the student into one of **six states**:

```
                    dopamine_peak
                    LOW         HIGH
                 ┌─────────┬─────────┐
           LOW   │ STUCK   │ INSIGHT │
gaba_mean        │         │         │
           HIGH  │ BLOCKED │ CONSOL  │
                 └─────────┴─────────┘

Combined with delta:
  - delta > 0.2  → SHIFTING (pattern changing)
  - delta < -0.2 → REGRESSING (pattern degrading)
  - |delta| < 0.2 → STABLE
```

### The Six States

| State | Signals | Interpretation |
|-------|---------|----------------|
| **INSIGHT** | DA high, GABA low, delta > 0 | Breakthrough moment. Student is discovering. |
| **CONSOLIDATING** | DA high, GABA high | Learning is being locked in. Don't interrupt. |
| **EXPLORING** | DA mid, GABA low, delta varies | Active search. Student is trying approaches. |
| **STUCK** | DA low, GABA low, delta ≈ 0 | Not improving, not blocked. Needs new angle. |
| **BLOCKED** | DA low, GABA high | Inhibition preventing progress. Needs release. |
| **REGRESSING** | DA low, delta < 0 | Getting worse. Wrong direction. Intervene. |

---

## 2. Question Types

The teacher has a repertoire of question types, each suited to different states.

| Type | Purpose | Example Pattern |
|------|---------|-----------------|
| **PROBE** | Test understanding | "What do you mean by X?" |
| **CHALLENGE** | Create productive dissonance | "But what about Y? Doesn't that contradict X?" |
| **SCAFFOLD** | Build up gradually | "Let's start simpler. What if we only consider Z?" |
| **CONSOLIDATE** | Reinforce insight | "So you're saying X implies Y. Can you state that precisely?" |
| **REDIRECT** | Change angle entirely | "Let's approach this differently. Consider W instead." |
| **SILENCE** | Let student work | (No question - wait for student to continue) |
| **CONFRONT** | Break through block | "You've been circling this. What are you avoiding?" |

---

## 3. The Policy: State → Question Type

This is the core of the closed loop. Given the student's state, select the appropriate question type.

```
┌─────────────────┬────────────────────────────────────────┐
│ State           │ Policy                                 │
├─────────────────┼────────────────────────────────────────┤
│ INSIGHT         │ CONSOLIDATE (80%) or SILENCE (20%)     │
│                 │ Don't interrupt. Let it land.          │
├─────────────────┼────────────────────────────────────────┤
│ CONSOLIDATING   │ SILENCE (60%) or CONSOLIDATE (40%)     │
│                 │ Memory is forming. Wait.               │
├─────────────────┼────────────────────────────────────────┤
│ EXPLORING       │ PROBE (50%) or CHALLENGE (30%)         │
│                 │ or SCAFFOLD (20%)                      │
│                 │ Keep the momentum. Guide gently.       │
├─────────────────┼────────────────────────────────────────┤
│ STUCK           │ REDIRECT (40%) or SCAFFOLD (40%)       │
│                 │ or CHALLENGE (20%)                     │
│                 │ New angle needed. Don't repeat.        │
├─────────────────┼────────────────────────────────────────┤
│ BLOCKED         │ CONFRONT (50%) or REDIRECT (50%)       │
│                 │ High inhibition. Break the pattern.    │
├─────────────────┼────────────────────────────────────────┤
│ REGRESSING      │ SCAFFOLD (60%) or REDIRECT (40%)       │
│                 │ Gone wrong. Step back. Rebuild.        │
└─────────────────┴────────────────────────────────────────┘
```

---

## 4. Implementation Architecture

### 4.1 Signal Interpreter

```javascript
// src/lib/socratic/signal-interpreter.js

const THRESHOLDS = {
  DA_HIGH: 0.6,
  DA_LOW: 0.3,
  GABA_HIGH: 0.5,
  DELTA_SHIFT: 0.2,
};

export function interpretSignals(signals, previousSignals = null) {
  const { dopamine_peak, gaba_mean } = signals;
  const delta = signals.delta || 0;

  // Compute trajectory if we have history
  const trajectory = previousSignals
    ? signals.dopamine_peak - previousSignals.dopamine_peak
    : 0;

  // Classify state
  if (dopamine_peak >= THRESHOLDS.DA_HIGH) {
    if (gaba_mean >= THRESHOLDS.GABA_HIGH) {
      return { state: 'CONSOLIDATING', confidence: 0.9 };
    } else {
      return { state: 'INSIGHT', confidence: 0.9 };
    }
  }

  if (dopamine_peak <= THRESHOLDS.DA_LOW) {
    if (delta < -THRESHOLDS.DELTA_SHIFT) {
      return { state: 'REGRESSING', confidence: 0.8 };
    }
    if (gaba_mean >= THRESHOLDS.GABA_HIGH) {
      return { state: 'BLOCKED', confidence: 0.85 };
    }
    return { state: 'STUCK', confidence: 0.7 };
  }

  // Mid-range dopamine
  return { state: 'EXPLORING', confidence: 0.6 };
}
```

### 4.2 Question Selector

```javascript
// src/lib/socratic/question-selector.js

const POLICY = {
  INSIGHT:       { CONSOLIDATE: 0.8, SILENCE: 0.2 },
  CONSOLIDATING: { SILENCE: 0.6, CONSOLIDATE: 0.4 },
  EXPLORING:     { PROBE: 0.5, CHALLENGE: 0.3, SCAFFOLD: 0.2 },
  STUCK:         { REDIRECT: 0.4, SCAFFOLD: 0.4, CHALLENGE: 0.2 },
  BLOCKED:       { CONFRONT: 0.5, REDIRECT: 0.5 },
  REGRESSING:    { SCAFFOLD: 0.6, REDIRECT: 0.4 },
};

export function selectQuestionType(state) {
  const distribution = POLICY[state];
  if (!distribution) return 'PROBE'; // fallback

  // Sample from distribution
  const r = Math.random();
  let cumulative = 0;
  for (const [type, prob] of Object.entries(distribution)) {
    cumulative += prob;
    if (r <= cumulative) return type;
  }
  return Object.keys(distribution)[0];
}
```

### 4.3 Question Generator

```javascript
// src/lib/socratic/question-generator.js

import { getMindById } from '../minds/loader.js';

const TEMPLATES = {
  PROBE: [
    "What do you mean by '{key_concept}'?",
    "Can you explain '{key_concept}' in different words?",
    "How does '{key_concept}' relate to what you said earlier?",
  ],
  CHALLENGE: [
    "But consider: {contradiction}. How do you reconcile this?",
    "What if {alternative}? Would your reasoning still hold?",
    "You seem certain about {claim}. What would change your mind?",
  ],
  SCAFFOLD: [
    "Let's simplify. If we only consider {simpler_case}, what happens?",
    "What's the first step in your reasoning?",
    "Before we address {complex}, what do we need to establish?",
  ],
  CONSOLIDATE: [
    "So you're saying {summary}. Is that accurate?",
    "Can you state that insight precisely?",
    "What's the core principle you've discovered?",
  ],
  REDIRECT: [
    "Let's try a different approach. What if we consider {new_angle}?",
    "Set that aside for now. What about {alternative_path}?",
    "I want to explore {tangent}. How does that connect?",
  ],
  CONFRONT: [
    "You've been circling this point. What's the resistance?",
    "I notice you avoid {avoided_topic}. Why?",
    "What would it mean if {uncomfortable_conclusion} were true?",
  ],
  SILENCE: [
    "", // No question - let student continue
    "...", // Minimal prompt
    "Go on.",
  ],
};

export function generateQuestion(type, context) {
  const templates = TEMPLATES[type];
  const template = templates[Math.floor(Math.random() * templates.length)];

  // Fill in template with context
  return template.replace(/\{(\w+)\}/g, (match, key) => {
    return context[key] || match;
  });
}

// Extract key concepts from the student's last response
export function extractContext(response, previousTurns = []) {
  // This would use NLP or the model itself to extract:
  // - key_concept: main idea in the response
  // - claim: assertion made
  // - contradiction: something that challenges the claim
  // - simpler_case: reduced version of the problem
  // - summary: distillation of the insight

  // For now, simple extraction
  const sentences = response.split(/[.!?]+/).filter(s => s.trim());
  const lastSentence = sentences[sentences.length - 1] || '';

  return {
    key_concept: extractKeyPhrase(response),
    claim: lastSentence.trim(),
    summary: summarize(response),
    // These require more sophisticated extraction
    contradiction: '[needs extraction]',
    simpler_case: '[needs extraction]',
    alternative: '[needs extraction]',
    new_angle: '[needs extraction]',
    avoided_topic: '[needs extraction]',
  };
}

function extractKeyPhrase(text) {
  // Simple: find noun phrases or quoted terms
  const quoted = text.match(/"([^"]+)"/);
  if (quoted) return quoted[1];

  // Fallback: first noun-ish phrase
  const words = text.split(/\s+/).slice(0, 5);
  return words.join(' ');
}

function summarize(text) {
  // Simple: first sentence
  const first = text.split(/[.!?]/)[0];
  return first.trim();
}
```

### 4.4 The Closed Loop

```javascript
// src/lib/socratic/loop.js

import { interpretSignals } from './signal-interpreter.js';
import { selectQuestionType } from './question-selector.js';
import { generateQuestion, extractContext } from './question-generator.js';
import { sendPrompt } from '../api.js';

export class SocraticLoop {
  constructor(discourseId, mindId = null) {
    this.discourseId = discourseId;
    this.mindId = mindId;
    this.turnHistory = [];
    this.signalHistory = [];
    this.currentState = null;
  }

  async runTurn(studentResponse) {
    // 1. Record student response (this would come from generation)
    const turnIdx = this.turnHistory.length;

    // 2. Get signals from the response
    const result = await sendPrompt(
      this.discourseId,
      studentResponse,
      turnIdx,
      this.mindId,
      null // mind name looked up internally
    );

    const signals = result.signals;
    const previousSignals = this.signalHistory[this.signalHistory.length - 1] || null;

    // 3. Interpret signals → state
    const interpretation = interpretSignals(signals, previousSignals);
    this.currentState = interpretation.state;

    // 4. Select question type based on state
    const questionType = selectQuestionType(this.currentState);

    // 5. Generate the question
    const context = extractContext(result.response, this.turnHistory);
    const question = generateQuestion(questionType, context);

    // 6. Store history
    this.turnHistory.push({
      studentResponse,
      modelResponse: result.response,
      signals,
      state: this.currentState,
      questionType,
      nextQuestion: question,
    });
    this.signalHistory.push(signals);

    // 7. Return the teacher's next move
    return {
      state: this.currentState,
      confidence: interpretation.confidence,
      questionType,
      question,
      signals,
      turnIdx,
    };
  }

  getStateHistory() {
    return this.turnHistory.map(t => ({
      state: t.state,
      questionType: t.questionType,
      dopamine: t.signals.dopamine_peak,
      gaba: t.signals.gaba_mean,
      delta: t.signals.delta,
    }));
  }

  getInsightMoments() {
    return this.turnHistory
      .filter(t => t.state === 'INSIGHT' || t.state === 'CONSOLIDATING')
      .map((t, i) => ({ turnIdx: i, ...t }));
  }
}
```

---

## 5. Integration with DiscourseRunner

The DiscourseRunner needs to support two modes:

### 5.1 Manual Mode (current)
User types questions. System records signals. No adaptation.

### 5.2 Socratic Mode (new)
System suggests next question based on signals. User can accept, modify, or override.

```svelte
<!-- In DiscourseRunner.svelte -->

{#if socraticMode && suggestedQuestion}
  <div class="socratic-suggestion">
    <div class="state-indicator">
      State: {currentState} ({stateConfidence}% confidence)
    </div>
    <div class="question-type">
      Suggested: {questionType}
    </div>
    <div class="suggested-question">
      <textarea bind:value={suggestedQuestion} />
    </div>
    <div class="actions">
      <button on:click={acceptSuggestion}>Use This</button>
      <button on:click={regenerateSuggestion}>Different Question</button>
      <button on:click={dismissSuggestion}>I'll Ask My Own</button>
    </div>
  </div>
{/if}
```

---

## 6. The Feedback Signal

For training, we need to know: **Did the intervention work?**

After the teacher asks a question (based on state), observe the next turn's signals:

| If state was... | And next turn shows... | Then intervention was... |
|-----------------|------------------------|--------------------------|
| STUCK | EXPLORING or INSIGHT | SUCCESSFUL |
| STUCK | STUCK or BLOCKED | FAILED - try different type |
| BLOCKED | EXPLORING or INSIGHT | SUCCESSFUL |
| BLOCKED | BLOCKED or REGRESSING | FAILED - escalate |
| INSIGHT | CONSOLIDATING | SUCCESSFUL |
| INSIGHT | REGRESSING | FAILED - moved too fast |
| REGRESSING | EXPLORING | SUCCESSFUL |
| REGRESSING | REGRESSING or BLOCKED | FAILED - need more scaffold |

This creates a **reward signal** for the question selection policy. Over time, the policy can be learned, not just hand-coded.

---

## 7. Data Structure for Training

Each Socratic turn produces:

```javascript
{
  turn_idx: 5,
  mind_id: "claude-shannon",

  // Student state
  student_response: "...",
  signals: { dopamine_peak, gaba_mean, ne_mean, ach_peak, ... },
  state: "STUCK",

  // Teacher action
  question_type: "REDIRECT",
  question: "Let's try a different approach...",

  // Outcome (from next turn)
  next_state: "EXPLORING",
  intervention_success: true,

  // Training weight
  weight: computed_from_signals_and_outcome,
}
```

This structure supports:
1. Signal-weighted fine-tuning (as before)
2. Policy learning for question selection
3. Analysis of which question types work in which states

---

## 8. Implementation Priority

### Phase 1: Signal Interpretation (1-2 hours)
- Implement `signal-interpreter.js`
- Add state display to DiscourseRunner
- Verify states are classified correctly

### Phase 2: Question Selection (2-3 hours)
- Implement `question-selector.js`
- Implement `question-generator.js` with templates
- Add suggestion UI to DiscourseRunner

### Phase 3: Closed Loop (2-3 hours)
- Implement `SocraticLoop` class
- Integrate with DiscourseRunner
- Add toggle for Manual vs Socratic mode

### Phase 4: Outcome Tracking (1-2 hours)
- Track intervention success/failure
- Store with turn data
- Add analysis view

### Phase 5: Policy Learning (future)
- Collect data on intervention outcomes
- Train/tune question selection policy
- Adapt based on mind, domain, student patterns

---

## 9. The Information-Theoretic Frame

Each question is a **measurement** that collapses the student's state.

- Before the question: uncertainty about student's understanding
- After the question: student's response reduces uncertainty
- The signals tell us how much was learned, not just what was said

The teacher's goal: **maximize information gain per question**.

A good Socratic teacher doesn't ask questions they know the answer to. They ask questions that reveal where the student actually is, then use that information to guide the next step.

The signals are the channel back from the student's internal state. The question selection policy is the encoding that maximizes transmission of understanding.

---

## 10. Verification

To verify the system works:

1. **State classification accuracy**: Do the states match human intuition about the dialogue?
2. **Intervention effectiveness**: Do questions of type X improve state Y?
3. **Comparison to baseline**: Does Socratic mode produce more INSIGHT states than Manual mode?
4. **Signal prediction**: Can we predict breakthrough moments before they happen?

If the answers are yes, the loop is working.

---

*"The fundamental problem of teaching is that of reproducing in one mind a structure that exists in another. The Socratic method solves this by making the student generate the structure themselves, with the teacher providing only the constraints."*

— C. Shannon (methodology)
