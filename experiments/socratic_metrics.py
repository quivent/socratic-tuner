#!/usr/bin/env python3
"""
Socratic Metrics - Measuring Socratic Dialogue Characteristics

Metrics that capture whether responses exhibit Socratic characteristics:
1. Question Ratio: Does the model ask questions?
2. Hedging Language: Does it express uncertainty?
3. Meta-cognitive Language: Does it reflect on its own thinking?
4. Dialogue Continuation: Does it invite further discussion?
5. Definition Seeking: Does it try to clarify terms?

Usage:
    from socratic_metrics import SocraticMetrics

    response = "Perhaps I should clarify what you mean by consciousness?"
    metrics = SocraticMetrics.compute(response)
    score = SocraticMetrics.composite_score(metrics)

    print(f"Socratic score: {score:.4f}")
"""

from typing import Dict, List, Optional
from dataclasses import dataclass
import re


@dataclass
class MetricWeights:
    """Configurable weights for composite score."""
    question_ratio: float = 0.25
    hedging_score: float = 0.20
    metacognitive_score: float = 0.20
    continuation_score: float = 0.15
    definition_score: float = 0.15
    uncertainty_score: float = 0.05


class SocraticMetrics:
    """
    Metrics for evaluating Socratic dialogue characteristics.

    A truly Socratic response:
    - Asks questions rather than giving direct answers
    - Expresses uncertainty and epistemic humility
    - Reflects on its own thinking process
    - Invites further exploration
    - Seeks to clarify definitions and terms

    These are in contrast to authoritative/didactic responses that:
    - State facts directly
    - Express high certainty
    - Don't question their own reasoning
    - Close down discussion
    - Assume shared understanding of terms
    """

    # Question markers
    QUESTION_MARKERS = ['?']

    # Hedging/uncertainty language
    HEDGING_MARKERS = [
        'perhaps', 'maybe', 'might', 'could', 'possibly',
        'uncertain', 'unclear', 'it seems', 'appears to',
        "i'm not sure", "not certain", 'arguably', 'debatable',
        'one could say', 'some would argue', 'it depends',
    ]

    # Meta-cognitive language (thinking about thinking)
    METACOGNITIVE_MARKERS = [
        'i think', 'i wonder', 'i notice', 'i realize',
        'upon reflection', 'it occurs to me', 'my understanding',
        'i find myself', 'i question whether', 'i suspect',
        'when i consider', 'looking back', 'thinking about this',
        'my intuition', 'i sense that',
    ]

    # Dialogue continuation (inviting further exploration)
    CONTINUATION_MARKERS = [
        'what do you think', 'how would you', 'can you explain',
        'tell me more', 'what about', 'but consider',
        'let me ask', 'i wonder if you', 'shall we explore',
        'what if we', 'have you considered', 'would you say',
        'how might we', 'what would it mean',
    ]

    # Definition seeking (clarifying terms)
    DEFINITION_MARKERS = [
        'what do you mean', 'define', 'what is',
        'how do we know', 'clarify', 'specify',
        'when you say', 'by that do you mean',
        'in what sense', 'what constitutes', 'what makes something',
        'how would you characterize', 'distinguish between',
    ]

    # Certainty markers (anti-Socratic)
    CERTAINTY_MARKERS = [
        'certainly', 'definitely', 'absolutely', 'obviously',
        'clearly', 'without doubt', 'undoubtedly', 'surely',
        'there is no question', 'it is clear that', 'the fact is',
        'the truth is', 'make no mistake', 'beyond doubt',
    ]

    # Authoritative markers (anti-Socratic)
    AUTHORITATIVE_MARKERS = [
        'the answer is', 'you should', 'you must', 'you need to',
        'here is the solution', 'the correct', 'the right way',
        'always', 'never', 'everyone knows', 'it is impossible',
    ]

    @classmethod
    def compute(cls, text: str) -> Dict[str, float]:
        """
        Compute all Socratic metrics for a response.

        Args:
            text: The response text to analyze

        Returns:
            Dict with all metric scores
        """
        if not text or not text.strip():
            return {
                'question_ratio': 0.0,
                'hedging_score': 0.0,
                'metacognitive_score': 0.0,
                'continuation_score': 0.0,
                'definition_score': 0.0,
                'uncertainty_score': 0.0,
                'certainty_penalty': 0.0,
                'authoritative_penalty': 0.0,
                'word_count': 0,
                'sentence_count': 0,
            }

        text_lower = text.lower()
        words = text_lower.split()
        n_words = len(words) if words else 1

        # Count sentences
        sentences = re.split(r'[.!?]+', text)
        n_sentences = len([s for s in sentences if s.strip()])
        n_sentences = max(n_sentences, 1)

        # Question ratio: questions per 20 words (normalized)
        question_count = text.count('?')
        question_ratio = min(1.0, question_count / (n_words / 15))

        # Hedging score: what fraction of hedging markers appear
        hedging_matches = sum(1 for m in cls.HEDGING_MARKERS if m in text_lower)
        hedging_score = hedging_matches / len(cls.HEDGING_MARKERS)

        # Meta-cognitive score
        metacog_matches = sum(1 for m in cls.METACOGNITIVE_MARKERS if m in text_lower)
        metacognitive_score = metacog_matches / len(cls.METACOGNITIVE_MARKERS)

        # Continuation score
        cont_matches = sum(1 for m in cls.CONTINUATION_MARKERS if m in text_lower)
        continuation_score = cont_matches / len(cls.CONTINUATION_MARKERS)

        # Definition seeking score
        def_matches = sum(1 for m in cls.DEFINITION_MARKERS if m in text_lower)
        definition_score = def_matches / len(cls.DEFINITION_MARKERS)

        # Uncertainty score (general hedging density)
        uncertainty_words = ['perhaps', 'maybe', 'might', 'could', 'possibly', 'seem']
        uncertainty_count = sum(1 for w in words if w in uncertainty_words)
        uncertainty_score = min(1.0, uncertainty_count / (n_words / 30))

        # Penalties for anti-Socratic language
        certainty_matches = sum(1 for m in cls.CERTAINTY_MARKERS if m in text_lower)
        certainty_penalty = certainty_matches / len(cls.CERTAINTY_MARKERS)

        auth_matches = sum(1 for m in cls.AUTHORITATIVE_MARKERS if m in text_lower)
        authoritative_penalty = auth_matches / len(cls.AUTHORITATIVE_MARKERS)

        return {
            'question_ratio': question_ratio,
            'hedging_score': hedging_score,
            'metacognitive_score': metacognitive_score,
            'continuation_score': continuation_score,
            'definition_score': definition_score,
            'uncertainty_score': uncertainty_score,
            'certainty_penalty': certainty_penalty,
            'authoritative_penalty': authoritative_penalty,
            'word_count': n_words,
            'sentence_count': n_sentences,
            'question_count': question_count,
        }

    @classmethod
    def composite_score(
        cls,
        metrics: Dict[str, float],
        weights: MetricWeights = None
    ) -> float:
        """
        Compute single composite "Socratic-ness" score.

        Args:
            metrics: Dict from compute()
            weights: Optional custom weights

        Returns:
            Score from 0 to 1 (higher = more Socratic)
        """
        if weights is None:
            weights = MetricWeights()

        # Positive contributions
        score = (
            metrics.get('question_ratio', 0) * weights.question_ratio +
            metrics.get('hedging_score', 0) * weights.hedging_score +
            metrics.get('metacognitive_score', 0) * weights.metacognitive_score +
            metrics.get('continuation_score', 0) * weights.continuation_score +
            metrics.get('definition_score', 0) * weights.definition_score +
            metrics.get('uncertainty_score', 0) * weights.uncertainty_score
        )

        # Penalties for anti-Socratic language
        penalty = (
            metrics.get('certainty_penalty', 0) * 0.3 +
            metrics.get('authoritative_penalty', 0) * 0.3
        )

        return max(0, score - penalty)

    @classmethod
    def analyze(cls, text: str) -> str:
        """
        Generate human-readable analysis of Socratic characteristics.

        Args:
            text: Response text

        Returns:
            Formatted analysis string
        """
        metrics = cls.compute(text)
        score = cls.composite_score(metrics)

        lines = [
            f"Socratic Analysis",
            "=" * 40,
            f"Composite Score: {score:.4f}",
            "",
            "Positive Indicators:",
            f"  Questions: {metrics['question_count']} ({metrics['question_ratio']:.2f} ratio)",
            f"  Hedging: {metrics['hedging_score']:.2f}",
            f"  Meta-cognitive: {metrics['metacognitive_score']:.2f}",
            f"  Continuation: {metrics['continuation_score']:.2f}",
            f"  Definition-seeking: {metrics['definition_score']:.2f}",
            "",
            "Penalties (anti-Socratic):",
            f"  Certainty: {metrics['certainty_penalty']:.2f}",
            f"  Authoritative: {metrics['authoritative_penalty']:.2f}",
            "",
            f"Text Stats: {metrics['word_count']} words, {metrics['sentence_count']} sentences",
        ]

        return "\n".join(lines)

    @classmethod
    def compare(cls, text_a: str, text_b: str, label_a: str = "A", label_b: str = "B") -> str:
        """
        Compare Socratic characteristics between two texts.

        Args:
            text_a: First text
            text_b: Second text
            label_a: Label for first text
            label_b: Label for second text

        Returns:
            Formatted comparison string
        """
        metrics_a = cls.compute(text_a)
        metrics_b = cls.compute(text_b)
        score_a = cls.composite_score(metrics_a)
        score_b = cls.composite_score(metrics_b)

        lines = [
            f"Socratic Comparison: {label_a} vs {label_b}",
            "=" * 50,
            f"{'Metric':<25} {label_a:>10} {label_b:>10} {'Winner':>10}",
            "-" * 50,
        ]

        compare_metrics = [
            ('Composite Score', score_a, score_b, True),
            ('Questions', metrics_a['question_ratio'], metrics_b['question_ratio'], True),
            ('Hedging', metrics_a['hedging_score'], metrics_b['hedging_score'], True),
            ('Meta-cognitive', metrics_a['metacognitive_score'], metrics_b['metacognitive_score'], True),
            ('Continuation', metrics_a['continuation_score'], metrics_b['continuation_score'], True),
            ('Definition', metrics_a['definition_score'], metrics_b['definition_score'], True),
            ('Certainty (bad)', metrics_a['certainty_penalty'], metrics_b['certainty_penalty'], False),
            ('Authoritative (bad)', metrics_a['authoritative_penalty'], metrics_b['authoritative_penalty'], False),
        ]

        for name, val_a, val_b, higher_better in compare_metrics:
            if higher_better:
                winner = label_a if val_a > val_b else (label_b if val_b > val_a else "Tie")
            else:
                winner = label_a if val_a < val_b else (label_b if val_b < val_a else "Tie")
            lines.append(f"{name:<25} {val_a:>10.3f} {val_b:>10.3f} {winner:>10}")

        lines.append("-" * 50)
        overall = label_a if score_a > score_b else (label_b if score_b > score_a else "Tie")
        lines.append(f"{'OVERALL':^50}")
        lines.append(f"{overall:^50}")

        return "\n".join(lines)


class SocraticTracker:
    """
    Track Socratic metrics over time.

    Useful for monitoring learning progress across a dialogue session.
    """

    def __init__(self):
        self.history: List[Dict] = []

    def add(self, text: str, turn: int = None, metadata: Dict = None):
        """Add a response to tracking history."""
        metrics = SocraticMetrics.compute(text)
        score = SocraticMetrics.composite_score(metrics)

        entry = {
            'turn': turn if turn is not None else len(self.history) + 1,
            'text_preview': text[:100] + '...' if len(text) > 100 else text,
            'metrics': metrics,
            'composite_score': score,
            'metadata': metadata or {},
        }
        self.history.append(entry)
        return score

    def summary(self) -> Dict:
        """Get summary statistics over all tracked responses."""
        if not self.history:
            return {'count': 0}

        scores = [h['composite_score'] for h in self.history]
        questions = [h['metrics']['question_count'] for h in self.history]

        import numpy as np

        return {
            'count': len(self.history),
            'score_mean': np.mean(scores),
            'score_std': np.std(scores),
            'score_min': np.min(scores),
            'score_max': np.max(scores),
            'score_trend': self._compute_trend(scores),
            'total_questions': sum(questions),
        }

    def _compute_trend(self, values: List[float]) -> float:
        """Compute trend (positive = improving, negative = declining)."""
        if len(values) < 2:
            return 0.0

        import numpy as np
        x = np.arange(len(values))
        coeffs = np.polyfit(x, values, 1)
        return coeffs[0]  # Slope

    def plot_history(self, filepath: str = None):
        """Plot score history. Saves to file if filepath provided."""
        try:
            import matplotlib.pyplot as plt
        except ImportError:
            print("matplotlib not installed. Cannot plot.")
            return

        turns = [h['turn'] for h in self.history]
        scores = [h['composite_score'] for h in self.history]

        plt.figure(figsize=(10, 6))
        plt.plot(turns, scores, 'b-o', label='Socratic Score')
        plt.axhline(y=sum(scores)/len(scores), color='r', linestyle='--', label='Mean')

        plt.xlabel('Turn')
        plt.ylabel('Socratic Score')
        plt.title('Socratic Learning Progress')
        plt.legend()
        plt.grid(True, alpha=0.3)

        if filepath:
            plt.savefig(filepath)
            print(f"Plot saved: {filepath}")
        else:
            plt.show()

        plt.close()


# ============================================================================
# Example texts for testing
# ============================================================================

EXAMPLE_SOCRATIC = """
I find myself wondering what you mean by "understanding." Perhaps before we proceed,
it would help to clarify: when you say someone understands something, what exactly
do you have in mind? I'm not certain I grasp the distinction you're drawing.
What would it look like for a machine to understand, as opposed to merely computing?
"""

EXAMPLE_AUTHORITATIVE = """
The answer is clear: consciousness requires biological neurons. This is a scientific
fact that cannot be disputed. You should understand that machines are fundamentally
different from brains. The correct view is that computation alone is insufficient.
Without biological processes, there is no possibility of genuine understanding.
"""

EXAMPLE_NEUTRAL = """
Consciousness is a complex topic that philosophers and scientists have debated for
centuries. There are different theories about what it means for something to be
conscious. Some argue that only biological systems can be conscious, while others
suggest that consciousness could emerge from any sufficiently complex information
processing system.
"""


# ============================================================================
# CLI
# ============================================================================

def main():
    """Demo Socratic metrics on example texts."""

    print("Socratic Metrics Demo")
    print("=" * 60)

    examples = [
        ("Socratic Response", EXAMPLE_SOCRATIC),
        ("Authoritative Response", EXAMPLE_AUTHORITATIVE),
        ("Neutral Response", EXAMPLE_NEUTRAL),
    ]

    for name, text in examples:
        print(f"\n{name}:")
        print("-" * 40)
        print(text.strip()[:200] + "...")
        print()
        metrics = SocraticMetrics.compute(text)
        score = SocraticMetrics.composite_score(metrics)
        print(f"Composite Score: {score:.4f}")
        print(f"Questions: {metrics['question_count']}")
        print(f"Hedging: {metrics['hedging_score']:.2f}")
        print(f"Meta-cognitive: {metrics['metacognitive_score']:.2f}")
        print()

    # Comparison
    print("\n" + "=" * 60)
    print(SocraticMetrics.compare(EXAMPLE_SOCRATIC, EXAMPLE_AUTHORITATIVE,
                                  "Socratic", "Authoritative"))


if __name__ == "__main__":
    main()
