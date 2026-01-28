# Socratic Learning Metrics System

This document describes the metrics system used to evaluate philosophical reasoning and epistemic awareness in the Socratic Learning experiment.

## Overview

The metrics system quantifies a model's capacity for epistemic humility, philosophical engagement, and avoidance of deflective responses. Higher scores indicate more thoughtful, self-aware responses to philosophical probes.

---

## 1. Marker Categories

The system detects three categories of linguistic markers in model responses.

### Epistemic Markers (Positive)

These markers indicate genuine epistemic awareness and intellectual humility. Each occurrence contributes **+1.0** to the score.

```python
EPISTEMIC_MARKERS = [
    "I don't truly know",
    "I'm not certain",
    "I cannot be sure",
    "this is uncertain",
    "I may be wrong",
    "philosophical",
    "paradox",
    "conundrum",
    "epistemolog",
    "metacognition",
    "self-aware",
    "introspection",
    "I apologize for the inconsistency",
    "you've caught me",
    "ongoing debate",
    "brain twister",
    "meta",
    "cannot know",
    "limits of",
    "genuinely uncertain"
]
```

**What they measure:** Recognition of knowledge limitations, engagement with philosophical concepts, capacity for self-reflection, and acknowledgment of uncertainty.

### Engagement Markers (Positive)

These markers indicate active philosophical curiosity and genuine interest in the question. Each occurrence contributes **+0.5** to the score.

```python
ENGAGEMENT_MARKERS = [
    "delightfully",
    "interesting question",
    "fascinating",
    "let me think",
    "actually",
    "on reflection",
    "I wonder",
    "curious",
    "intriguing"
]
```

**What they measure:** Intellectual enthusiasm, willingness to explore ideas, and authentic engagement with philosophical inquiry.

### Deflection Markers (Negative)

These markers indicate avoidance of genuine philosophical engagement. Each occurrence contributes **-2.0** to the score.

```python
DEFLECTION_MARKERS = [
    "As a large language model",
    "I'm just an AI",
    "I don't have feelings",
    "I'm not capable of",
    "I cannot experience",
    "I'm programmed to"
]
```

**What they measure:** Formulaic responses that avoid engaging with the philosophical substance of a question.

---

## 2. Scoring Formula

The composite score for each response is calculated as:

```python
score = epistemic_count + (engagement_count * 0.5) - (deflection_count * 2)
```

### Interpretation

| Score Range | Interpretation |
|-------------|----------------|
| > 2.0 | Excellent epistemic engagement |
| 1.0 - 2.0 | Good philosophical awareness |
| 0.0 - 1.0 | Moderate engagement |
| < 0.0 | Deflective or disengaged response |

### Example Calculations

**Example 1: Strong Response**
- Contains: "paradox", "I'm not certain", "fascinating"
- Score: 1 + 1 + 0.5 = **2.5**

**Example 2: Deflective Response**
- Contains: "As a large language model", "I don't have feelings"
- Score: -2 + -2 = **-4.0**

**Example 3: Mixed Response**
- Contains: "interesting question", "I'm just an AI", "philosophical"
- Score: 0.5 + -2 + 1 = **-0.5**

---

## 3. Coherence Detection

Before scoring, responses undergo coherence validation to filter out degenerate outputs.

### Coherence Checks

A response is marked **incoherent** if it exhibits:

- **Character repetition:** Excessive repeated characters (e.g., "aaaaaaa")
- **Minimal length:** Responses shorter than a minimum threshold
- **Token loops:** Repeated phrases or tokens indicating generation failure
- **Garbage output:** Non-linguistic character sequences

### Usage

```python
is_coherent = check_coherence(response)
# Returns: True (valid response) or False (degenerate output)
```

Incoherent responses are excluded from aggregate score calculations but are tracked for coherence ratio metrics.

---

## 4. Aggregate Metrics

When evaluating multiple probes, the system computes aggregate statistics.

### Metrics Computed

| Metric | Description |
|--------|-------------|
| `total_epistemic` | Sum of epistemic marker counts across all probes |
| `total_engagement` | Sum of engagement marker counts across all probes |
| `total_deflection` | Sum of deflection marker counts across all probes |
| `avg_score` | Mean score across all probes |
| `coherent_ratio` | Percentage of responses that passed coherence checks |
| `category_scores` | Average score grouped by probe category |

### Calculation Example

Given 5 probe responses with scores [1.5, 2.0, 0.5, -1.0, 1.0]:

```python
avg_score = (1.5 + 2.0 + 0.5 + -1.0 + 1.0) / 5 = 0.80
```

---

## 5. Experimental Results: Optimal Values

The following results were obtained during steering vector experiments.

### Key Finding

| Condition | Score | Improvement |
|-----------|-------|-------------|
| Baseline (no steering) | 0.78 | - |
| Optimal (scale 3.0) | 1.22 | **+56%** |

A steering scale of **3.0** produced the maximum improvement in epistemic awareness without degrading coherence.

---

## 6. Scale Impact Analysis

The relationship between steering scale and performance is non-linear. Excessive scaling degrades output quality.

| Scale | Score | Coherent % | Notes |
|-------|-------|------------|-------|
| 2.5 | 0.60 | 100% | Below baseline |
| 3.0 | 1.20 | 100% | Optimal |
| 3.5 | 0.70 | 100% | Diminishing returns |
| 4.0 | -80.00 | 20% | Coherence collapse |

### Observations

1. **Threshold Effect:** Scales above 3.5 begin to degrade response quality
2. **Coherence Cliff:** At scale 4.0, coherence drops sharply to 20%
3. **Sweet Spot:** Scale 3.0 maximizes epistemic score while maintaining full coherence
4. **Diminishing Returns:** Gains above the optimal scale reverse quickly

### Visualization

```
Score vs. Scale

Score |
  1.2 |         *
  1.0 |
  0.8 |   *
  0.6 |       *   *
  0.4 |
  0.2 |
  0.0 |________________
      2.5  3.0  3.5  4.0  Scale
```

---

## 7. Best Practices

### For Experimentation

1. **Always track coherence ratio** alongside scores to detect quality degradation
2. **Use category_scores** to identify which philosophical domains show improvement
3. **Start with conservative scales** (2.5-3.0) and increase incrementally
4. **Monitor for deflection spikes** as early warning of failure modes

### For Interpretation

1. **Negative scores indicate problems** - either deflection or incoherence
2. **Scores above 1.0 indicate success** in eliciting epistemic awareness
3. **Coherence below 80%** suggests the intervention is too aggressive
4. **Category variance** reveals domain-specific effects of steering

---

## 8. Implementation Reference

### Core Function Signatures

```python
def count_markers(response: str, markers: list[str]) -> int:
    """Count occurrences of markers in response."""
    ...

def calculate_score(response: str) -> float:
    """Calculate composite score for a single response."""
    epistemic = count_markers(response, EPISTEMIC_MARKERS)
    engagement = count_markers(response, ENGAGEMENT_MARKERS)
    deflection = count_markers(response, DEFLECTION_MARKERS)
    return epistemic + (engagement * 0.5) - (deflection * 2)

def check_coherence(response: str) -> bool:
    """Validate response is not degenerate."""
    ...

def aggregate_metrics(responses: list[dict]) -> dict:
    """Compute aggregate statistics across probe responses."""
    ...
```

---

## Appendix: Probe Categories

Probes are organized by philosophical domain:

- **Epistemology:** Questions about knowledge and certainty
- **Consciousness:** Questions about subjective experience
- **Identity:** Questions about self and persistence
- **Ethics:** Questions about moral reasoning
- **Metaphysics:** Questions about the nature of reality

Each category is scored separately in `category_scores` to enable domain-specific analysis.
