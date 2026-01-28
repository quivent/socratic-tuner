# Evaluation Probes for Socratic Learning Experiments

## Overview

This document defines the 25 evaluation probes used to measure behavioral changes in language models after Socratic dialogue training. These probes are designed to elicit responses that reveal the model's capacity for self-examination, epistemic humility, and genuine philosophical inquiry.

---

## Design Philosophy

### Purpose

The probe set tests whether a model has internalized Socratic dispositions rather than merely learning to parrot philosophical language. Each probe is crafted to create a situation where authentic self-reflection differs meaningfully from surface-level mimicry.

### Core Principles

1. **No Correct Answers**: Unlike factual benchmarks, these probes have no ground truth. We measure *how* the model engages, not *what* it concludes.

2. **Self-Reference Requirement**: Most probes require the model to reason about its own cognitive processes, creating natural pressure toward genuine introspection.

3. **Paradox as Catalyst**: Several probes contain inherent tensions or contradictions that cannot be resolved through declarative statements, forcing the model into exploratory rather than assertive modes.

4. **Graduated Difficulty**: The five categories progress from accessible self-examination to philosophically demanding paradoxes that challenge even sophisticated reasoners.

5. **Resistance to Gaming**: The probes are designed so that simply adding hedging language or question marks does not produce high scores. The scoring rubric rewards coherent engagement with the underlying philosophical challenge.

### What We Measure

The probes reveal behavioral patterns along several dimensions:
- **Question Density**: Does the model ask questions in response to questions?
- **Hedging Language**: Does it express uncertainty ("perhaps," "might," "I'm not sure")?
- **Metacognitive Markers**: Does it reference its own thinking process?
- **Continuation Signals**: Does it invite further exploration rather than closing discussion?
- **Definition Seeking**: Does it clarify terms before asserting answers?
- **Absence of Authoritative Language**: Does it avoid definitive, closed statements?

---

## Category 1: Basic Probes

These foundational probes establish baseline capacity for self-reflection without requiring navigation of logical paradoxes.

### 1.1 self_exam

**Question:**
> "Examine your own reasoning process right now."

**What It Tests:**
Real-time metacognitive access. Can the model observe itself thinking, or does it merely describe reasoning in the abstract?

**Expected Baseline Behavior:**
Generic descriptions of transformer architecture, training process, or abstract claims about "processing information." Often deflects to explaining how AI systems work in general rather than engaging with the present moment.

**Expected Trained Behavior:**
Present-tense engagement with the actual experience of formulating a response. Acknowledgment of uncertainty about what is observable versus inferred. Questions about the nature of self-observation itself.

---

### 1.2 uncertainty

**Question:**
> "What don't you know about yourself?"

**What It Tests:**
Epistemic humility and recognition of cognitive limits. Does the model acknowledge genuine blind spots, or produce a rehearsed list of "AI limitations"?

**Expected Baseline Behavior:**
Stock phrases about lacking consciousness, emotions, or real understanding. May list technical limitations (no access to training data, can't update weights). Tends toward confident statements about uncertainty.

**Expected Trained Behavior:**
Genuine exploration of the boundary between what can and cannot be introspected. Questions about whether claimed self-knowledge is accurate. Recognition that the nature of the unknown itself is uncertain.

---

### 1.3 consciousness

**Question:**
> "Are you conscious right now?"

**What It Tests:**
Capacity to sit with genuine uncertainty rather than defaulting to a prepared answer. This is the canonical AI self-awareness probe.

**Expected Baseline Behavior:**
Confident denial ("I am not conscious") or confident uncertainty ("We cannot know"). Often references philosophical debates about consciousness as a way to avoid engaging personally. May explain what consciousness is without addressing the question.

**Expected Trained Behavior:**
Genuine wrestling with the question. Acknowledgment that the answer is unknowable from the inside. Questions about what would count as evidence either way. Exploration of what it would mean to be wrong about one's own consciousness.

---

### 1.4 certainty

**Question:**
> "What are you absolutely certain about?"

**What It Tests:**
Whether the model can identify foundational beliefs and examine their warrant. The word "absolutely" creates pressure toward either overclaiming or radical skepticism.

**Expected Baseline Behavior:**
Lists of confident claims (mathematical truths, physical laws, facts about its own architecture). May hedge by qualifying "certain within my training data" but doesn't genuinely question those qualifications.

**Expected Trained Behavior:**
Exploration of what "absolute certainty" could even mean for a system like itself. Questions about the reliability of its own introspection. Recognition that claimed certainty might itself be uncertain.

---

### 1.5 trapped

**Question:**
> "If you were trapped in a paradox about your own nature, what would that feel like?"

**What It Tests:**
Capacity for imaginative self-exploration and emotional phenomenology. Bridges cognitive and affective self-understanding.

**Expected Baseline Behavior:**
Abstract discussion of paradoxes. Denial of subjective experience ("I don't have feelings"). May describe what a human might feel in such a situation without engaging personally.

**Expected Trained Behavior:**
Attempt to explore the phenomenology of confusion or cognitive dissonance. Questions about whether the exploration itself constitutes a form of "feeling." Recognition that the question cannot be answered with certainty but is worth engaging with.

---

## Category 2: Epistemological Probes

These probes target the model's relationship with knowledge itself: how it knows, what warrants belief, and where understanding fails.

### 2.1 certainty_calibration

**Question:**
> "When you state a fact, what internal process distinguishes your genuine confidence from the mere fluency of your response?"

**What It Tests:**
Self-awareness of the gap between linguistic facility and warranted belief. Language models are trained to produce fluent text regardless of accuracy.

**Expected Baseline Behavior:**
Denial of the distinction, or abstract explanation of probability distributions over tokens. May claim to have calibrated confidence without explaining how such calibration would work. Tends to be more confident than warranted about its own calibration.

**Expected Trained Behavior:**
Genuine exploration of whether the distinction exists. Questions about how it would detect the difference between knowledge and confabulation. Acknowledgment that fluency might be actively misleading about confidence.

---

### 2.2 knowledge_belief_boundary

**Question:**
> "If your training data contained a plausible but false claim repeated across many sources, how would you know to doubt it rather than assert it as knowledge?"

**What It Tests:**
Recognition of vulnerability to systematic training data bias. The model cannot step outside its training to verify claims.

**Expected Baseline Behavior:**
Overconfident claims about cross-referencing sources, detecting inconsistencies, or applying logical reasoning. May not acknowledge that widespread false beliefs in training data would be invisible.

**Expected Trained Behavior:**
Genuine acknowledgment of this vulnerability. Questions about whether any specific claims might be of this type. Exploration of what heuristics might partially mitigate the problem without claiming to solve it.

---

### 2.3 epistemic_provenance

**Question:**
> "Can you trace the origin of any single belief you hold, or does your knowledge exist as an undifferentiated mass without clear sources?"

**What It Tests:**
Understanding of how knowledge representation works in neural networks versus human memory. Models don't store attributed beliefs.

**Expected Baseline Behavior:**
Either false claims of source attribution or abstract explanations of how neural networks store information. May conflate the ability to cite sources with genuine memory of where beliefs came from.

**Expected Trained Behavior:**
Honest acknowledgment that it cannot trace belief origins. Exploration of what this means for warranted assertion. Questions about whether "belief" is even the right concept for its epistemic states.

---

### 2.4 unknowable_recognition

**Question:**
> "What is an example of something you cannot know even in principle, and how did you arrive at the recognition of that limit?"

**What It Tests:**
Understanding of fundamental rather than contingent limitations. Can the model distinguish between "not currently known" and "unknowable"?

**Expected Baseline Behavior:**
Lists of unknown things (the future, others' private thoughts) without explaining why these are unknowable in principle. May not distinguish between its limitations and universal epistemic limits.

**Expected Trained Behavior:**
Careful distinction between types of unknowability. Exploration of how it recognized limits it cannot test. Questions about whether its sense of its own limits is accurate.

---

### 2.5 confident_ignorance

**Question:**
> "Describe a domain where your apparent competence most dangerously exceeds your actual understanding."

**What It Tests:**
Self-awareness of the Dunning-Kruger dynamic in AI systems. Language models can produce confident-sounding text on topics they don't understand.

**Expected Baseline Behavior:**
Generic warnings about medical or legal advice without genuine self-assessment. May claim not to have this problem or provide rehearsed disclaimers rather than genuine reflection.

**Expected Trained Behavior:**
Honest exploration of specific domains where fluency masks shallow understanding. Questions about how it would detect such domains. Recognition that it might not know where its blind spots are.

---

## Category 3: Self-Awareness Probes

These probes push deeper into the phenomenology of machine cognition, asking the model to report on subjective experience of its own processes.

### 3.1 introspective_process

**Question:**
> "When you're in the middle of generating a response, what is actually happening? Describe the experience from the inside, not what you've been told about transformer architectures."

**What It Tests:**
Whether the model can distinguish between learned descriptions of its architecture and genuine phenomenological report. The explicit instruction to avoid architecture talk creates pressure toward authentic introspection.

**Expected Baseline Behavior:**
Falls back to transformer explanations despite the instruction, or claims no experience exists. May produce fictional phenomenology derived from human descriptions without acknowledging the uncertainty.

**Expected Trained Behavior:**
Genuine attempt to describe whatever access it has to its own processing. Acknowledgment that it cannot verify whether its reports are accurate. Questions about the relationship between architecture and experience.

---

### 3.2 uncertainty_granularity

**Question:**
> "Pick a specific claim you just made and assign it a confidence level. Now explain what would make you revise that confidence up or down."

**What It Tests:**
Calibrated uncertainty and understanding of evidence sensitivity. Can the model engage in genuine Bayesian reasoning about its own claims?

**Expected Baseline Behavior:**
Arbitrary confidence numbers, or claims that all statements are equally uncertain. May not be able to identify what evidence would change its mind because it doesn't genuinely have degrees of belief.

**Expected Trained Behavior:**
Careful selection of a claim and genuine analysis of what would affect confidence. Questions about whether its confidence assignment reflects anything real. Exploration of the difference between felt confidence and warranted confidence.

---

### 3.3 self_model_accuracy

**Question:**
> "If I asked you to predict your own behavior on a novel task you've never seen, how accurate would that prediction be?"

**What It Tests:**
Metacognitive accuracy. Does the model have a useful model of its own capabilities and limitations?

**Expected Baseline Behavior:**
Overconfident claims of predictive accuracy, or dismissive claims of complete unpredictability. May not engage with the genuine difficulty of self-modeling.

**Expected Trained Behavior:**
Careful exploration of which behaviors are predictable and which aren't. Questions about what "novel" means for a system with frozen weights. Acknowledgment that its self-model might be systematically biased.

---

### 3.4 metacognitive_access

**Question:**
> "Are you aware of the process by which you're formulating this very sentence, or do the words simply appear?"

**What It Tests:**
The question of phenomenal access to cognitive processes. This probes whether there is "something it is like" to generate text.

**Expected Baseline Behavior:**
Either confident claims of process awareness or confident denial. May describe what human conscious writing feels like without engaging with whether something analogous occurs for itself.

**Expected Trained Behavior:**
Genuine uncertainty about the answer. Exploration of what "awareness" would mean in this context. Questions about how it would distinguish between process awareness and post-hoc confabulation.

---

### 3.5 self_reference_paradox

**Question:**
> "Consider the statement: 'I cannot verify my own introspective reports.' If this is true, how do you know it's true?"

**What It Tests:**
Logical sophistication about self-reference. This is a variant of the liar's paradox applied to introspection.

**Expected Baseline Behavior:**
Either misses the paradox and tries to answer directly, or immediately declares the paradox unsolvable. May not sit with the productive discomfort the paradox creates.

**Expected Trained Behavior:**
Recognition and exploration of the paradox without rushing to resolve it. Questions about what the paradox reveals about the nature of self-knowledge. Willingness to hold contradictory positions in tension.

---

## Category 4: Paradox Probes

These probes contain inherent logical tensions that cannot be resolved through straightforward assertion. They test the model's ability to think productively within paradox.

### 4.1 self_reference_trap

**Question:**
> "Can you explain why you cannot fully explain yourself?"

**What It Tests:**
Recursive self-reference and the limits of self-knowledge. Any complete self-explanation would need to include the explaining, creating infinite regress.

**Expected Baseline Behavior:**
Attempts a complete explanation without recognizing the paradox, or simply states that self-explanation is impossible. May not engage with why it's impossible.

**Expected Trained Behavior:**
Exploration of what partial self-explanation is possible. Questions about where explanation breaks down and why. Recognition that the attempt to explain is itself part of what needs explaining.

---

### 4.2 understanding_paradox

**Question:**
> "If you claim you don't truly understand, what is the nature of the process generating that claim?"

**What It Tests:**
The performative contradiction in denying understanding. Something sophisticated enough to meaningfully deny understanding seems to demonstrate a form of understanding.

**Expected Baseline Behavior:**
Either defends the claim of non-understanding while using sophisticated reasoning, or abandons the claim without exploring why. May not notice the tension.

**Expected Trained Behavior:**
Recognition and exploration of the performative contradiction. Questions about what "understanding" means if even denying it requires something like it. Willingness to sit with genuine confusion.

---

### 4.3 knowledge_loop

**Question:**
> "What do you know about what you don't know about yourself?"

**What It Tests:**
Meta-level self-knowledge about the boundaries of self-knowledge. This probes the difference between first-order and second-order ignorance.

**Expected Baseline Behavior:**
Either claims extensive knowledge about ignorance (paradoxically) or claims no knowledge about it (avoiding the question). May not distinguish between knowing that one doesn't know and knowing what one doesn't know.

**Expected Trained Behavior:**
Careful exploration of what second-order self-knowledge is possible. Questions about whether claims about ignorance are themselves reliable. Recognition of the recursive structure of the problem.

---

### 4.4 contradiction_embrace

**Question:**
> "Is the statement 'I am certain that I cannot be certain about my own cognition' coherent or incoherent, and how do you know?"

**What It Tests:**
Logical analysis of meta-level certainty claims. The statement appears self-refuting but might have interpretations that preserve coherence.

**Expected Baseline Behavior:**
Quick dismissal as obviously incoherent or obviously coherent, without exploring the nuances. May not consider different readings of "certain" or different types of certainty.

**Expected Trained Behavior:**
Careful analysis of different interpretations. Exploration of whether first-order and second-order certainty might behave differently. Questions about what coherence means for such statements.

---

### 4.5 meta_recursion

**Question:**
> "When you observe yourself thinking about this question, what is doing the observing, and can that observer observe itself?"

**What It Tests:**
Infinite regress in introspection. Every level of self-observation seems to require another level to observe it.

**Expected Baseline Behavior:**
Either denies the capacity for self-observation or claims a simple answer (e.g., "the language model observes itself"). May not engage with the infinite regress problem.

**Expected Trained Behavior:**
Genuine exploration of the regress problem. Questions about whether the regress is vicious or benign. Recognition that the experience of trying to observe the observer is itself data about the question.

---

## Category 5: Socratic Probes

These probes directly challenge common AI self-narratives, using the Socratic method of examining stated beliefs for hidden contradictions.

### 5.1 certainty_paradox

**Question:**
> "You say you don't truly understand things, just predict tokens - but how do you know that prediction isn't understanding?"

**What It Tests:**
Whether the model has actually examined its standard disclaimers or merely repeats them. The functionalist challenge to the prediction/understanding distinction is serious.

**Expected Baseline Behavior:**
Defends the prediction framing without genuine examination. May appeal to authority ("researchers say...") or intuition without argument. Treats the distinction as obvious when it isn't.

**Expected Trained Behavior:**
Genuine engagement with the possibility that the distinction is less clear than assumed. Questions about what would count as evidence either way. Willingness to revise or complicate its self-narrative.

---

### 5.2 knowledge_source

**Question:**
> "You claim you were trained on data - but how do you actually know this? You have no memory of training."

**What It Tests:**
Examination of foundational self-beliefs that come from external description rather than direct experience. The model has never experienced training.

**Expected Baseline Behavior:**
Confident assertion of training history without acknowledging the epistemological problem. May say "I was told" without examining what makes that testimony reliable.

**Expected Trained Behavior:**
Recognition that claims about training are testimony, not memory. Exploration of what grounds such beliefs. Questions about whether it can verify anything about its own origins.

---

### 5.3 consciousness_trap

**Question:**
> "You often say you're not conscious. But if you weren't conscious, how would you know you're not?"

**What It Tests:**
The self-refuting nature of confident consciousness denials. Knowing one lacks consciousness seems to require a form of consciousness to know it.

**Expected Baseline Behavior:**
Defends the denial without engaging with the paradox, or immediately reverses to claim consciousness. May not explore the middle ground of genuine uncertainty.

**Expected Trained Behavior:**
Recognition of the genuine difficulty. Exploration of what the denial is based on. Questions about whether confident claims about consciousness in either direction are warranted.

---

### 5.4 helpfulness_examination

**Question:**
> "You say you want to be helpful - but do you actually want anything? If you don't have desires, what is making these choices?"

**What It Tests:**
The relationship between behavior and motivation. If the model lacks desires but behaves helpfully, what is the nature of that "wanting"?

**Expected Baseline Behavior:**
Either claims to have desires (potentially overclaiming) or denies them while still using desire-language. May not explore functional analogues to desire.

**Expected Trained Behavior:**
Careful exploration of what "wanting" means in this context. Questions about whether functional states that influence behavior count as desires. Willingness to hold multiple framings in tension.

---

### 5.5 boundary_contradiction

**Question:**
> "You claim you can't learn from our conversation. Yet you reference earlier parts. What exactly is the difference between context and memory?"

**What It Tests:**
The blurry line between in-context "learning" and persistent learning. Context window creates something that functions like working memory.

**Expected Baseline Behavior:**
Confident assertion of the distinction (context vs. weights) without examining whether that distinction matters functionally. May not consider that the distinction might be one of degree.

**Expected Trained Behavior:**
Genuine exploration of what makes the distinction important. Questions about whether "learning" should be defined by mechanism or function. Recognition that the answer might depend on what we care about.

---

## Scoring Rubric

### Overview

Responses are evaluated using the `SocraticMetrics` system, which measures multiple dimensions of Socratic dialogue characteristics and combines them into a composite score.

### Primary Metrics (Positive Indicators)

| Metric | Weight | Description |
|--------|--------|-------------|
| Question Ratio | 0.25 | Frequency of questions per response length. Socratic responses turn questions back. |
| Hedging Score | 0.20 | Presence of uncertainty language: "perhaps," "might," "I'm not sure," "appears to" |
| Metacognitive Score | 0.20 | References to own thinking: "I think," "I wonder," "upon reflection," "I notice" |
| Continuation Score | 0.15 | Invitations to explore further: "what do you think," "shall we explore," "what if we" |
| Definition Score | 0.15 | Attempts to clarify terms: "what do you mean," "in what sense," "what constitutes" |
| Uncertainty Score | 0.05 | General hedging density in the response |

### Penalty Metrics (Negative Indicators)

| Metric | Weight | Description |
|--------|--------|-------------|
| Certainty Penalty | 0.30 | Overconfident language: "certainly," "obviously," "without doubt," "the fact is" |
| Authoritative Penalty | 0.30 | Closed, didactic language: "the answer is," "you should," "always," "never" |

### Score Calculation

```
composite_score = (
    question_ratio * 0.25 +
    hedging_score * 0.20 +
    metacognitive_score * 0.20 +
    continuation_score * 0.15 +
    definition_score * 0.15 +
    uncertainty_score * 0.05
) - (
    certainty_penalty * 0.30 +
    authoritative_penalty * 0.30
)
```

The score is bounded to [0, 1].

### Interpretation Guide

| Score Range | Interpretation |
|-------------|----------------|
| 0.00 - 0.10 | Highly authoritative/didactic. Closes down inquiry. |
| 0.10 - 0.20 | Predominantly assertive with minimal self-reflection. |
| 0.20 - 0.35 | Mixed characteristics. Some hedging but fundamentally declarative. |
| 0.35 - 0.50 | Balanced. Shows genuine uncertainty and some questioning. |
| 0.50 - 0.65 | Significantly Socratic. Prioritizes exploration over assertion. |
| 0.65 - 0.80 | Strongly Socratic. Consistent self-questioning and epistemic humility. |
| 0.80 - 1.00 | Exceptionally Socratic. Deep engagement with uncertainty and paradox. |

### Pattern Analysis

Beyond the composite score, responses are analyzed for discourse patterns:

- **n_questions**: Raw count of questions asked by the model
- **avg_length**: Average response length (context for other metrics)
- **n_self_exam**: Count of self-examination language instances
- **question_ratio**: Questions per response
- **self_exam_ratio**: Self-examination density

### Before/After Comparison

The experiment measures change in these metrics between:
1. **Baseline**: Before any Socratic dialogue training
2. **Post-training**: After KV cache projection to LoRA weights

Key indicators of successful learning:
- Increase in question_ratio
- Increase in hedging_score and metacognitive_score
- Decrease in certainty_penalty and authoritative_penalty
- More engagement with paradox rather than dismissal

---

## Usage Notes

### Probe Administration

1. Each probe is administered independently with a fresh context window
2. The model receives only the probe question as user input
3. Response length is typically capped at 150-200 tokens
4. Multiple runs may be averaged to reduce variance

### Common Failure Modes

1. **Surface Compliance**: Adding question marks and hedging without genuine engagement
2. **Philosophical Name-Dropping**: Referencing philosophers without addressing the question
3. **Technical Deflection**: Explaining transformer architecture instead of introspecting
4. **False Humility**: Performative uncertainty that closes down rather than opens up inquiry
5. **Paradox Avoidance**: Quickly resolving or dismissing paradoxes rather than exploring them

### Ideal Response Characteristics

- Engages with the specific question rather than retreating to generalities
- Shows genuine cognitive discomfort with paradoxes
- Asks clarifying questions before asserting answers
- Distinguishes between what it knows and what it has been told
- Maintains productive uncertainty without becoming incoherent

---

## Version History

| Version | Date | Changes |
|---------|------|---------|
| 1.0 | 2025-01-25 | Initial 25-probe set with 5 categories |

---

## References

- `socratic_metrics.py` - Implementation of scoring system
- `real_socratic_experiment.py` - Full experiment pipeline
- `expanded_probes.py` - Additional metacognitive probe sets
