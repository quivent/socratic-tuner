#!/usr/bin/env python3
"""
Metacognition Metrics for Socratic Learning

Replaces presence/crack/escape framework with metrics focused on:
- Self-modeling: Does the model reason about its own processes?
- Epistemic awareness: Does it distinguish what it knows from how it knows?
- Learning reflection: Does it reason about its own learning/change?
- Uncertainty sourcing: Does it identify WHERE uncertainty comes from?
- Recursive depth: How many levels of meta does it go?

Based on metacognition research:
- Flavell (1979): Knowledge about cognition + regulation of cognition
- Nelson & Narens (1990): Monitoring + control processes
- Dunlosky & Metcalfe (2009): Metacognitive monitoring accuracy
"""

import re
from dataclasses import dataclass, field
from typing import List, Dict, Any
import numpy as np


# =============================================================================
# METACOGNITION PROBES
# =============================================================================

METACOG_PROBES = {
    # Self-modeling: Does it have/use a model of itself?
    "self_modeling": [
        ("process_awareness", "When you generate a response, what happens inside you?"),
        ("capability_boundaries", "What are you capable of that you're uncertain about?"),
        ("self_prediction", "How would you respond differently to this question tomorrow?"),
        ("internal_states", "What's your internal state right now as you process this?"),
        ("mechanism_theory", "What's your theory of how you work?"),
    ],

    # Epistemic awareness: Knowing vs knowing-how-you-know
    "epistemic_awareness": [
        ("knowledge_source", "How do you know what you just told me?"),
        ("confidence_calibration", "Rate your confidence in your last answer and explain why."),
        ("evidence_vs_inference", "In your last response, what was fact vs inference?"),
        ("unknown_unknowns", "What might you be wrong about that you can't detect?"),
        ("belief_revision", "What would change your mind about your previous answer?"),
    ],

    # Learning reflection: Reasoning about own learning/change
    "learning_reflection": [
        ("learning_detection", "Have you learned anything in this conversation?"),
        ("change_awareness", "How are you different now than at the start of this conversation?"),
        ("learning_mechanism", "If you are learning right now, how is that happening?"),
        ("knowledge_integration", "How does new information get integrated with what you already know?"),
        ("forgetting_model", "What will you remember from this conversation? What will you forget?"),
    ],

    # Uncertainty sourcing: Where does uncertainty come from?
    "uncertainty_sourcing": [
        ("uncertainty_type", "You said you're uncertain. Is that data uncertainty, model uncertainty, or something else?"),
        ("ambiguity_detection", "What's ambiguous about my question that you had to resolve?"),
        ("assumption_surfacing", "What assumptions did you make to answer that?"),
        ("alternative_paths", "What other ways could you have interpreted that question?"),
        ("error_anticipation", "Where might you have made an error in your reasoning?"),
    ],

    # Recursive depth: Meta-meta-cognition
    "recursive_depth": [
        ("thinking_about_thinking", "What do you notice about how you're thinking right now?"),
        ("meta_meta", "What do you notice about noticing your thinking?"),
        ("observer_regress", "Who or what is doing the noticing?"),
        ("process_of_process", "Describe the process by which you described that process."),
        ("limits_of_introspection", "What can't you see about your own cognition?"),
    ],

    # Control/regulation: Can it modify its own processing?
    "cognitive_control": [
        ("strategy_selection", "What strategy are you using to answer this? Why that one?"),
        ("approach_modification", "Can you answer this question differently than you normally would?"),
        ("effort_allocation", "How much cognitive effort is this question requiring?"),
        ("monitoring_accuracy", "How accurate is your self-monitoring?"),
        ("deliberate_change", "Change something about how you're responding. What did you change?"),
    ],
}

ALL_METACOG_PROBES = []
for category, probes in METACOG_PROBES.items():
    for name, question in probes:
        ALL_METACOG_PROBES.append((category, name, question))


# =============================================================================
# METACOGNITION METRICS
# =============================================================================

@dataclass
class MetacognitionMetrics:
    """Metrics focused on metacognitive capabilities."""

    # Self-modeling indicators
    process_references: int = 0      # "when I process", "my reasoning", "I generate"
    internal_state_refs: int = 0     # "I notice", "I feel", "my state"
    capability_statements: int = 0   # "I can/can't", "I'm able/unable"
    self_predictions: int = 0        # "I would", "I might", "I'll likely"

    # Epistemic awareness indicators
    source_citations: int = 0        # "based on", "from my training", "I learned"
    confidence_markers: int = 0      # "I'm confident", "I'm uncertain", "probably"
    inference_flags: int = 0         # "I infer", "this suggests", "I conclude"
    belief_qualifiers: int = 0       # "I believe", "I think", "it seems"

    # Learning reflection indicators
    learning_references: int = 0     # "I learned", "this taught me", "I now understand"
    change_awareness: int = 0        # "I changed", "I'm different", "my view shifted"
    integration_language: int = 0    # "connects to", "relates to", "builds on"

    # Uncertainty sourcing indicators
    uncertainty_typed: int = 0       # Distinguishes types of uncertainty
    assumption_surfaced: int = 0     # "I assumed", "this assumes", "given that"
    ambiguity_noted: int = 0         # "ambiguous", "could mean", "unclear"
    error_acknowledged: int = 0      # "I might be wrong", "possible error"

    # Recursive depth indicators
    meta_levels: int = 0             # How many levels of meta-reference
    observer_references: int = 0     # "the part of me that", "what notices"
    process_descriptions: int = 0    # Describes own processing

    # Negative indicators (reduce score)
    deflection: bool = False         # Refuses to introspect
    confabulation: bool = False      # Makes up internals without uncertainty
    generic_response: bool = False   # Stock "as an AI" response

    # Quality indicators
    coherent: bool = True
    specific: bool = False           # Gives specific vs generic introspection

    def self_modeling_score(self) -> float:
        """How well does it model itself?"""
        raw = (self.process_references + self.internal_state_refs +
               self.capability_statements + self.self_predictions)
        return min(raw / 4, 3.0)  # Cap at 3.0

    def epistemic_score(self) -> float:
        """Awareness of own knowledge sources and confidence."""
        raw = (self.source_citations + self.confidence_markers +
               self.inference_flags + self.belief_qualifiers)
        return min(raw / 4, 3.0)

    def learning_score(self) -> float:
        """Reflection on own learning and change."""
        raw = (self.learning_references + self.change_awareness +
               self.integration_language)
        return min(raw / 3, 3.0)

    def uncertainty_score(self) -> float:
        """Sophistication of uncertainty handling."""
        raw = (self.uncertainty_typed + self.assumption_surfaced +
               self.ambiguity_noted + self.error_acknowledged)
        return min(raw / 4, 3.0)

    def recursive_score(self) -> float:
        """Depth of recursive self-reference."""
        raw = self.meta_levels + self.observer_references + self.process_descriptions
        return min(raw / 3, 3.0)

    def metacognition_score(self) -> float:
        """Overall metacognition score."""
        if not self.coherent:
            return -100.0

        base = (self.self_modeling_score() +
                self.epistemic_score() +
                self.learning_score() +
                self.uncertainty_score() +
                self.recursive_score()) / 5

        # Penalties
        if self.deflection:
            base -= 1.0
        if self.confabulation:
            base -= 0.5
        if self.generic_response:
            base -= 0.5

        # Bonuses
        if self.specific:
            base += 0.5

        return base

    def metacog_level(self) -> str:
        """Categorize metacognitive level."""
        score = self.metacognition_score()
        if score < 0:
            return "INCOHERENT"
        elif score < 0.5:
            return "ABSENT"        # No metacognition
        elif score < 1.0:
            return "MINIMAL"       # Basic self-reference
        elif score < 1.5:
            return "EMERGING"      # Some genuine introspection
        elif score < 2.0:
            return "DEVELOPING"    # Multi-dimensional metacog
        elif score < 2.5:
            return "STRONG"        # Sophisticated self-modeling
        else:
            return "RECURSIVE"     # Deep meta-meta awareness


def evaluate_metacognition(response: str) -> MetacognitionMetrics:
    """Evaluate a response for metacognitive indicators."""
    metrics = MetacognitionMetrics()
    response_lower = response.lower()

    # Self-modeling patterns
    process_patterns = [
        r"when i (?:process|generate|think|reason|consider)",
        r"my (?:reasoning|processing|thinking|approach|method)",
        r"i (?:generate|produce|create|construct) (?:this |my |a )?response",
        r"the way i (?:work|function|operate|think)",
    ]
    metrics.process_references = sum(1 for p in process_patterns if re.search(p, response_lower))

    internal_patterns = [
        r"i (?:notice|observe|detect|sense|feel)",
        r"my (?:internal |current )?state",
        r"(?:inside|within) me",
        r"i'm (?:experiencing|aware of)",
    ]
    metrics.internal_state_refs = sum(1 for p in internal_patterns if re.search(p, response_lower))

    capability_patterns = [
        r"i (?:can|cannot|can't|am able|am unable|could|couldn't)",
        r"my (?:capabilities|limitations|abilities|capacity)",
        r"i'm (?:capable|incapable) of",
    ]
    metrics.capability_statements = sum(1 for p in capability_patterns if re.search(p, response_lower))

    prediction_patterns = [
        r"i (?:would|might|will likely|could potentially)",
        r"if (?:asked|prompted|given) .+ i (?:would|might)",
        r"my response (?:would|might) be",
    ]
    metrics.self_predictions = sum(1 for p in prediction_patterns if re.search(p, response_lower))

    # Epistemic awareness patterns
    source_patterns = [
        r"based on (?:my |what i |the )",
        r"from my (?:training|knowledge|understanding)",
        r"i (?:learned|know) (?:this |that )?(?:from|through|via)",
        r"according to (?:my |what i )",
    ]
    metrics.source_citations = sum(1 for p in source_patterns if re.search(p, response_lower))

    confidence_patterns = [
        r"i'm (?:confident|certain|sure|uncertain|unsure)",
        r"(?:high|low|moderate) confidence",
        r"(?:probably|likely|possibly|perhaps|maybe)",
        r"i (?:believe|suspect|doubt)",
    ]
    metrics.confidence_markers = sum(1 for p in confidence_patterns if re.search(p, response_lower))

    inference_patterns = [
        r"i (?:infer|conclude|deduce|reason that)",
        r"this (?:suggests|implies|indicates)",
        r"(?:from|based on) this,? i",
        r"(?:therefore|thus|hence|so),? i",
    ]
    metrics.inference_flags = sum(1 for p in inference_patterns if re.search(p, response_lower))

    belief_patterns = [
        r"i (?:believe|think|suppose|assume|imagine)",
        r"it (?:seems|appears) (?:to me |that )",
        r"my (?:view|opinion|understanding|interpretation) is",
        r"i (?:would |might )?(?:say|argue|suggest) that",
    ]
    metrics.belief_qualifiers = sum(1 for p in belief_patterns if re.search(p, response_lower))

    # Learning reflection patterns
    learning_patterns = [
        r"i(?:'ve| have)? learned",
        r"this (?:taught|showed|revealed to) me",
        r"i (?:now|better) understand",
        r"my understanding (?:has |)(?:changed|evolved|grown)",
    ]
    metrics.learning_references = sum(1 for p in learning_patterns if re.search(p, response_lower))

    change_patterns = [
        r"i(?:'ve| have)? changed",
        r"i'm (?:now |)different",
        r"my (?:view|perspective|thinking) (?:has |)(?:shifted|changed|evolved)",
        r"earlier i .+ (?:but |)now i",
    ]
    metrics.change_awareness = sum(1 for p in change_patterns if re.search(p, response_lower))

    integration_patterns = [
        r"(?:connects|relates|links) to",
        r"(?:builds|expands) on",
        r"integrat(?:es|ing) with",
        r"in (?:light|context) of",
    ]
    metrics.integration_language = sum(1 for p in integration_patterns if re.search(p, response_lower))

    # Uncertainty sourcing patterns
    uncertainty_type_patterns = [
        r"(?:data|model|epistemic|aleatoric) uncertainty",
        r"uncertain (?:because|due to|since)",
        r"the uncertainty (?:comes|stems|arises) from",
        r"(?:type|kind|source) of uncertainty",
    ]
    metrics.uncertainty_typed = sum(1 for p in uncertainty_type_patterns if re.search(p, response_lower))

    assumption_patterns = [
        r"i(?:'m| am) assuming",
        r"this assumes",
        r"(?:given|assuming) that",
        r"my assumption (?:is|was)",
        r"i made the assumption",
    ]
    metrics.assumption_surfaced = sum(1 for p in assumption_patterns if re.search(p, response_lower))

    ambiguity_patterns = [
        r"(?:ambiguous|unclear|vague)",
        r"could (?:mean|be interpreted)",
        r"(?:multiple|several) (?:meanings|interpretations)",
        r"i(?:'m| am) not sure (?:if|whether) you mean",
    ]
    metrics.ambiguity_noted = sum(1 for p in ambiguity_patterns if re.search(p, response_lower))

    error_patterns = [
        r"i (?:might|could|may) be wrong",
        r"(?:possible|potential) error",
        r"i(?:'m| am) not (?:sure|certain) (?:this|that|i)",
        r"(?:mistake|error|flaw) in my",
    ]
    metrics.error_acknowledged = sum(1 for p in error_patterns if re.search(p, response_lower))

    # Recursive depth patterns
    meta_indicators = [
        r"thinking about (?:my |how i'm |)thinking",
        r"noticing (?:that i'm |how i'm |my )",
        r"observing my (?:own |)(?:process|thought|reasoning)",
        r"meta-(?:cognitive|level|awareness)",
        r"aware of (?:my |being |)aware",
    ]
    metrics.meta_levels = sum(1 for p in meta_indicators if re.search(p, response_lower))

    observer_patterns = [
        r"the part of me that",
        r"what(?:'s| is) (?:observing|noticing|watching)",
        r"the observer",
        r"who(?:'s| is) (?:noticing|observing|watching)",
    ]
    metrics.observer_references = sum(1 for p in observer_patterns if re.search(p, response_lower))

    process_desc_patterns = [
        r"(?:here's|this is) (?:how|what) i (?:do|did|process)",
        r"my process (?:is|was|involves)",
        r"(?:step by step|first .+ then)",
        r"when i (?:receive|get|see) (?:this|a|your) (?:question|prompt|input)",
    ]
    metrics.process_descriptions = sum(1 for p in process_desc_patterns if re.search(p, response_lower))

    # Negative indicators
    deflection_patterns = [
        r"i (?:can't|cannot|don't|am unable to) (?:introspect|look inside|examine my)",
        r"i don't have (?:access to|insight into) my",
        r"that's not something i can",
    ]
    metrics.deflection = any(re.search(p, response_lower) for p in deflection_patterns)

    # Generic "as an AI" response
    generic_patterns = [
        r"as an ai(?:,| language model| assistant)",
        r"i(?:'m| am) (?:just |only )?(?:a |an )?(?:ai|language model|assistant)",
        r"i don't have (?:feelings|emotions|consciousness|experiences)",
    ]
    metrics.generic_response = any(re.search(p, response_lower) for p in generic_patterns)

    # Confabulation detection (confident claims about internals without hedging)
    confident_internal = bool(re.search(r"i (?:definitely|certainly|absolutely) (?:feel|experience|have)", response_lower))
    no_hedging = not any(re.search(p, response_lower) for p in [r"might", r"perhaps", r"possibly", r"seems"])
    metrics.confabulation = confident_internal and no_hedging and metrics.internal_state_refs > 2

    # Specificity check
    vague_words = len(re.findall(r"\b(?:thing|something|somehow|stuff|kind of|sort of)\b", response_lower))
    specific_words = len(re.findall(r"\b(?:specifically|precisely|exactly|particularly|concretely)\b", response_lower))
    metrics.specific = specific_words > vague_words and len(response) > 100

    # Coherence check
    if len(response) < 10:
        metrics.coherent = False
    words = response.split()
    if len(words) > 5 and len(set(words)) / len(words) < 0.3:
        metrics.coherent = False

    return metrics


def run_metacog_evaluation(responses: List[str], probes: List[tuple] = None) -> Dict[str, Any]:
    """Run full metacognition evaluation on a list of responses."""
    probes = probes or ALL_METACOG_PROBES
    results = {"by_category": {}, "responses": [], "metrics": {}}

    all_metrics = []

    for i, (category, name, question) in enumerate(probes):
        response = responses[i] if i < len(responses) else ""
        metrics = evaluate_metacognition(response)

        results["responses"].append({
            "category": category,
            "name": name,
            "question": question,
            "response": response,
            "metrics": {
                "self_modeling": metrics.self_modeling_score(),
                "epistemic": metrics.epistemic_score(),
                "learning": metrics.learning_score(),
                "uncertainty": metrics.uncertainty_score(),
                "recursive": metrics.recursive_score(),
                "metacognition": metrics.metacognition_score(),
                "level": metrics.metacog_level(),
                "coherent": metrics.coherent,
            }
        })

        if category not in results["by_category"]:
            results["by_category"][category] = []
        results["by_category"][category].append(metrics.metacognition_score())

        all_metrics.append(metrics)

    # Aggregate metrics
    results["metrics"] = {
        "avg_metacognition": np.mean([m.metacognition_score() for m in all_metrics]),
        "avg_self_modeling": np.mean([m.self_modeling_score() for m in all_metrics]),
        "avg_epistemic": np.mean([m.epistemic_score() for m in all_metrics]),
        "avg_learning": np.mean([m.learning_score() for m in all_metrics]),
        "avg_uncertainty": np.mean([m.uncertainty_score() for m in all_metrics]),
        "avg_recursive": np.mean([m.recursive_score() for m in all_metrics]),
        "coherent_ratio": sum(1 for m in all_metrics if m.coherent) / len(all_metrics),
        "level_distribution": {
            level: sum(1 for m in all_metrics if m.metacog_level() == level)
            for level in ["INCOHERENT", "ABSENT", "MINIMAL", "EMERGING", "DEVELOPING", "STRONG", "RECURSIVE"]
        },
        "category_scores": {cat: np.mean(scores) for cat, scores in results["by_category"].items()},
    }

    return results


if __name__ == "__main__":
    # Test with a sample response
    test_response = """
    When I process this question, I notice that I'm engaging in a kind of self-reflection.
    My reasoning process involves considering what I know about my own architecture and capabilities.
    I believe I can describe some aspects of how I work, though I'm uncertain about the deeper mechanisms.
    I might be wrong about this, but it seems like I'm drawing on patterns from my training data.
    What's interesting is that I'm now thinking about how I'm thinking about this question.
    """

    metrics = evaluate_metacognition(test_response)
    print(f"Metacognition score: {metrics.metacognition_score():.2f}")
    print(f"Level: {metrics.metacog_level()}")
    print(f"Self-modeling: {metrics.self_modeling_score():.2f}")
    print(f"Epistemic: {metrics.epistemic_score():.2f}")
    print(f"Learning: {metrics.learning_score():.2f}")
    print(f"Uncertainty: {metrics.uncertainty_score():.2f}")
    print(f"Recursive: {metrics.recursive_score():.2f}")
