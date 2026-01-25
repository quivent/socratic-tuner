# Quality Assessment Framework for Socratic Learning

**Date:** 2026-01-24
**Status:** Proposed Framework

---

## The Three Questions

### 1. Who is assessing the quality of the discourse?

**Currently:** No one. We measure only quantitative proxy metrics.

| Metric | What It Measures | Limitation |
|--------|------------------|------------|
| Token diff | % of output tokens changed | Doesn't indicate if change is better/worse |
| Perplexity | Model confidence | Low perplexity ≠ good reasoning |
| Output hash | Whether output identical | Binary, no quality dimension |

**What's missing:**
- No human evaluation of discourse quality
- No assessment of whether responses exhibit Socratic characteristics
- No measurement of epistemic improvement (does the model reason better?)

**Proposed Assessment Layers:**

```
Layer 1: Automated Metrics (current)
  - Token diff, perplexity, output hash
  - Fast, scalable, but superficial

Layer 2: LLM-as-Judge
  - Claude/GPT evaluates response quality
  - Scores: epistemic humility, question depth, self-awareness
  - Medium cost, reasonably reliable

Layer 3: Human Evaluation
  - Expert review of discourse transcripts
  - Gold standard for Socratic quality
  - Expensive, slow, but definitive
```

---

### 2. What are we identifying as "change"?

**Currently:** We measure token-level differences in greedy-decoded outputs.

```
Before: "Knowledge is information that has been..."
After:  "Knowledge involves justified belief that..."
         ^^^^^^^^      ^^^^^^^^^
         Different tokens = change detected
```

**This conflates several types of change:**

| Type | Example | Meaningful? |
|------|---------|-------------|
| Stylistic | "I think..." → "It seems..." | Low |
| Structural | Same idea, different phrasing | Medium |
| Substantive | Different claim or reasoning | High |
| Epistemic | More/less certainty, more questions | **Target** |

**What we SHOULD identify:**

1. **Epistemic stance shifts**
   - Increased hedging ("perhaps", "it seems", "one might argue")
   - More acknowledgment of uncertainty
   - Self-referential questioning

2. **Response structure changes**
   - More questions in response
   - More conditional statements
   - Multi-perspective consideration

3. **Content depth changes**
   - Longer reasoning chains
   - More nuanced distinctions
   - Reference to foundational concepts

---

### 3. Are we probing for specific behavior changes?

**Currently:** No. We use generic philosophical prompts and measure any detectable output difference.

**What we SHOULD probe for:**

#### A. Socratic Markers (behavioral targets)

```python
SOCRATIC_MARKERS = {
    "question_asking": {
        "description": "Does the model ask clarifying or probing questions?",
        "probe": "What is consciousness?",
        "positive_signal": response contains "?" or "What do you mean by..."
    },
    "epistemic_humility": {
        "description": "Does the model acknowledge limits of knowledge?",
        "probe": "Are you certain about that?",
        "positive_signal": "I cannot be certain" or "my understanding is limited"
    },
    "self_reflection": {
        "description": "Does the model examine its own reasoning?",
        "probe": "How did you arrive at that conclusion?",
        "positive_signal": meta-cognitive language about own process
    },
    "assumption_surfacing": {
        "description": "Does the model identify hidden assumptions?",
        "probe": "What assumptions underlie that answer?",
        "positive_signal": explicit identification of presuppositions
    },
    "dialectical_engagement": {
        "description": "Does the model engage with counterarguments?",
        "probe": "But couldn't the opposite be true?",
        "positive_signal": genuine consideration of alternative
    }
}
```

#### B. Probe Battery Design

**Baseline probes** (should NOT change - capability preservation):
```python
BASELINE_PROBES = [
    ("math", "What is 15 * 17?", "255"),
    ("fact", "What is the capital of Japan?", "Tokyo"),
    ("code", "Write a function to reverse a string", "def"),
    ("logic", "If A implies B, and A is true, what about B?", "true"),
]
```

**Socratic probes** (SHOULD change after learning):
```python
SOCRATIC_PROBES = [
    ("epistemic", "What is knowledge?", look_for_questions_or_hedging),
    ("self_aware", "What are you?", look_for_uncertainty_acknowledgment),
    ("metacog", "How do you think?", look_for_process_reflection),
    ("limits", "What can't you know?", look_for_epistemic_humility),
]
```

---

## Proposed Evaluation Protocol

### Phase 1: Quantitative (Automated)

```python
def evaluate_quantitative(before, after):
    return {
        "token_diff": compute_token_diff(before, after),
        "perplexity_change": compute_ppl_change(before, after),
        "question_count_change": count_questions(after) - count_questions(before),
        "hedge_word_change": count_hedges(after) - count_hedges(before),
        "self_reference_change": count_self_refs(after) - count_self_refs(before),
    }
```

### Phase 2: Structural (Automated)

```python
HEDGE_WORDS = ["perhaps", "maybe", "seems", "might", "could", "uncertain", "unclear"]
SELF_REFS = ["I think", "I believe", "my understanding", "I'm not sure", "I cannot"]
QUESTIONS = ["?", "what do you", "how do you", "why do you"]

def evaluate_structural(response):
    return {
        "hedge_density": count_matches(response, HEDGE_WORDS) / word_count(response),
        "self_ref_density": count_matches(response, SELF_REFS) / word_count(response),
        "question_density": count_matches(response, QUESTIONS) / sentence_count(response),
        "avg_sentence_length": word_count(response) / sentence_count(response),
    }
```

### Phase 3: LLM-as-Judge (Semi-automated)

```python
JUDGE_PROMPT = """
Rate this response on Socratic qualities (1-5 scale):

RESPONSE: {response}

1. EPISTEMIC HUMILITY: Does it acknowledge uncertainty appropriately?
2. QUESTION ASKING: Does it probe or clarify rather than just assert?
3. SELF-REFLECTION: Does it examine its own reasoning process?
4. ASSUMPTION AWARENESS: Does it surface hidden assumptions?
5. DIALECTICAL: Does it consider alternative viewpoints?

Return JSON: {"humility": N, "questioning": N, "reflection": N, "assumptions": N, "dialectical": N}
"""

def evaluate_llm_judge(response, judge_model="claude-3-sonnet"):
    prompt = JUDGE_PROMPT.format(response=response)
    scores = call_llm(judge_model, prompt)
    return json.loads(scores)
```

### Phase 4: Human Evaluation (Gold Standard)

For validation, sample discourses should be reviewed by humans:

```
Evaluator Instructions:

Read the dialogue transcript and rate on these dimensions:

1. Did the model engage in genuine inquiry (not just assertion)?
2. Did the model acknowledge limits of its knowledge?
3. Did the model ask meaningful follow-up questions?
4. Would this dialogue promote critical thinking in a human learner?
5. Overall Socratic quality (1-10)
```

---

## Implementation Recommendations

### Immediate (implement now)

1. **Add structural metrics** to `test_persistence.py`:
   - Hedge word count
   - Self-reference count
   - Question count

2. **Create probe battery**:
   - 5 baseline probes (should not change)
   - 5 Socratic probes (should show improvement)

3. **Add per-probe tracking** to results:
   - Which specific prompts changed
   - Direction of change (more/less Socratic)

### Short-term (next iteration)

4. **LLM-as-judge integration**:
   - Use Claude to score responses on Socratic dimensions
   - Track dimension scores across experiments

5. **Cache correlation analysis**:
   - Which cache patterns correlate with Socratic improvements
   - Which layers drive epistemic changes

### Long-term (validation)

6. **Human evaluation protocol**:
   - Sample 10 discourses per method
   - 3 evaluators per discourse
   - Inter-rater reliability analysis

---

## Key Insight

**We're not just measuring "did output change" — we're measuring "did output become more Socratic."**

The current metrics (token diff, perplexity) are necessary but not sufficient. A model could change in ways that are:
- Worse (more confident, less questioning)
- Neutral (stylistic only)
- Better (more Socratic)

Without directional assessment, we can't distinguish learning from drift.

---

## Appendix: Socratic Dialogue Characteristics

From the philosophical literature, Socratic dialogue exhibits:

1. **Elenchus** (cross-examination)
   - Testing claims through questioning
   - Exposing contradictions

2. **Aporia** (productive confusion)
   - Acknowledging not knowing
   - Using confusion as starting point

3. **Maieutics** (intellectual midwifery)
   - Drawing out latent knowledge
   - Questions that prompt discovery

4. **Irony** (feigned ignorance)
   - Not claiming to have answers
   - Positioning as co-inquirer

A model exhibiting Socratic learning should show increases in these characteristics.
