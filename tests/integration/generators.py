"""
Test data generators for integration tests.

Provides utilities to generate realistic test data:
- Socratic dialogue turns with signals
- High-quality vs low-quality turns
- Realistic neurotransmitter-analog signals
- Session simulation
"""

import random
from typing import Dict, List, Optional


class TurnGenerator:
    """Generate realistic Socratic dialogue turns."""

    # Diverse prompts covering different cognitive domains
    PROMPTS = [
        # Neuroscience and learning
        "What is neural plasticity and how does it enable learning?",
        "How do memories form and consolidate in the brain?",
        "Explain the role of dopamine in reward-based learning.",
        "What is the relationship between attention and memory?",
        "How does sleep contribute to learning and memory?",

        # Machine Learning
        "Explain the concept of gradient descent in neural networks.",
        "What is overfitting and how do we prevent it?",
        "How do attention mechanisms work in transformers?",
        "What are the differences between supervised and unsupervised learning?",
        "Explain backpropagation through time in recurrent networks.",

        # Cognitive Science
        "How does the brain process language?",
        "What is working memory and what are its limits?",
        "Explain the difference between explicit and implicit learning.",
        "How do we transfer knowledge between domains?",
        "What makes some learning experiences more memorable?",

        # Philosophy of Learning
        "What is the fundamental nature of understanding?",
        "How does knowledge differ from belief?",
        "What role does curiosity play in learning?",
        "Can understanding be separated from experience?",
        "What is the relationship between practice and mastery?",

        # Education and Pedagogy
        "What makes an effective learning environment?",
        "How does feedback influence skill acquisition?",
        "What is the spacing effect in learning?",
        "How do we measure deep understanding?",
        "What is the role of struggle in learning?",

        # Computational Learning Theory
        "What is the bias-variance tradeoff?",
        "Explain the concept of sample complexity.",
        "What is inductive bias and why is it necessary?",
        "How do we evaluate generalization performance?",
        "What is the role of regularization in learning?",
    ]

    # Corresponding high-quality responses
    RESPONSES = [
        "Neural plasticity is the brain's capacity to reorganize by forming new neural connections...",
        "Memory formation involves encoding sensory information through synaptic strengthening...",
        "Dopamine serves as a teaching signal, encoding the difference between expected and actual rewards...",
        "Attention acts as a selection mechanism that determines which information enters working memory...",
        "During sleep, the brain replays neural patterns, consolidating memories and integrating new knowledge...",

        "Gradient descent is an optimization algorithm that iteratively adjusts parameters in the direction...",
        "Overfitting occurs when a model learns noise in the training data rather than general patterns...",
        "Attention mechanisms allow models to dynamically weight different parts of the input...",
        "Supervised learning uses labeled examples to learn input-output mappings, while unsupervised...",
        "Backpropagation through time unrolls recurrent networks across timesteps to compute gradients...",

        "Language processing involves multiple stages from phonological analysis to semantic integration...",
        "Working memory is a limited-capacity system for temporary storage and manipulation of information...",
        "Explicit learning is conscious and declarative, while implicit learning is unconscious and procedural...",
        "Knowledge transfer involves recognizing abstract patterns that apply across different contexts...",
        "Memorable learning experiences often involve emotional engagement, personal relevance, and novelty...",

        "Understanding involves constructing coherent mental models that explain and predict phenomena...",
        "Knowledge is justified true belief, though the precise relationship remains philosophically contested...",
        "Curiosity drives exploration, which exposes learners to novel information and alternative perspectives...",
        "Understanding is fundamentally embodied and grounded in sensorimotor experience...",
        "Practice enables gradual refinement through error correction and procedural consolidation...",

        "Effective learning environments provide appropriate challenge levels and timely feedback...",
        "Feedback provides information about performance gaps, guiding subsequent practice...",
        "The spacing effect shows that distributed practice leads to better long-term retention...",
        "Deep understanding is demonstrated through transfer, explanation, and problem-solving...",
        "Productive struggle engages cognitive processes that strengthen learning and retention...",

        "The bias-variance tradeoff balances model complexity against generalization...",
        "Sample complexity quantifies how many examples are needed to learn a concept reliably...",
        "Inductive bias encodes assumptions that constrain the hypothesis space...",
        "Generalization is measured by performance on held-out test data from the same distribution...",
        "Regularization constrains model complexity to improve generalization performance...",
    ]

    @staticmethod
    def compute_quality(signals: Dict[str, float]) -> float:
        """
        Compute quality score from neurotransmitter-analog signals.

        Formula: dopamine_peak * (1 - gaba_mean) * ne_mean

        This represents:
        - dopamine_peak: Reward/learning signal strength
        - (1 - gaba_mean): Reduced inhibition (more plasticity)
        - ne_mean: Arousal/attention level

        Args:
            signals: Dictionary of signal values

        Returns:
            Quality score between 0 and 1
        """
        return (
            signals["dopamine_peak"] *
            (1.0 - signals["gaba_mean"]) *
            signals["ne_mean"]
        )

    @classmethod
    def generate_signals(cls, quality_level: str = "medium") -> Dict[str, float]:
        """
        Generate realistic neurotransmitter-analog signals.

        Args:
            quality_level: "high", "medium", or "low"

        Returns:
            Dictionary with dopamine_peak, gaba_mean, ne_mean, total_delta
        """
        if quality_level == "high":
            # High learning: strong dopamine, low GABA, high norepinephrine
            dopamine_peak = 0.65 + random.random() * 0.25  # 0.65-0.90
            gaba_mean = 0.10 + random.random() * 0.15      # 0.10-0.25
            ne_mean = 0.60 + random.random() * 0.30        # 0.60-0.90
            total_delta = (0.7 + random.random() * 0.3) * 1e-4
        elif quality_level == "medium":
            # Moderate learning: medium signals across the board
            dopamine_peak = 0.35 + random.random() * 0.35  # 0.35-0.70
            gaba_mean = 0.25 + random.random() * 0.30      # 0.25-0.55
            ne_mean = 0.35 + random.random() * 0.45        # 0.35-0.80
            total_delta = (0.4 + random.random() * 0.4) * 1e-4
        else:  # low
            # Low learning: weak dopamine, high GABA, low norepinephrine
            dopamine_peak = 0.10 + random.random() * 0.30  # 0.10-0.40
            gaba_mean = 0.50 + random.random() * 0.35      # 0.50-0.85
            ne_mean = 0.10 + random.random() * 0.30        # 0.10-0.40
            total_delta = random.random() * 0.3 * 1e-4

        return {
            "dopamine_peak": round(dopamine_peak, 3),
            "gaba_mean": round(gaba_mean, 3),
            "ne_mean": round(ne_mean, 3),
            "total_delta": round(total_delta, 6),
        }

    @classmethod
    def generate_turn(cls, turn_idx: int, quality_level: Optional[str] = None) -> Dict:
        """
        Generate a single realistic turn.

        Args:
            turn_idx: Turn index in session
            quality_level: Optional quality level ("high", "medium", "low")

        Returns:
            Turn dictionary with all fields
        """
        # Select quality level randomly if not specified
        if quality_level is None:
            rand = random.random()
            if rand < 0.2:
                quality_level = "high"
            elif rand < 0.7:
                quality_level = "medium"
            else:
                quality_level = "low"

        # Select prompt/response pair
        idx = turn_idx % len(cls.PROMPTS)

        signals = cls.generate_signals(quality_level)

        turn = {
            "turn_idx": turn_idx,
            "prompt": cls.PROMPTS[idx],
            "response": cls.RESPONSES[idx],
            "signals": signals,
            "quality_score": cls.compute_quality(signals),
            "quality_level": quality_level,
        }

        return turn

    @classmethod
    def generate_turns(cls, n: int, quality_distribution: Optional[Dict[str, float]] = None) -> List[Dict]:
        """
        Generate N realistic turns with controlled quality distribution.

        Args:
            n: Number of turns to generate
            quality_distribution: {"high": 0.2, "medium": 0.5, "low": 0.3} or None

        Returns:
            List of turn dictionaries
        """
        if quality_distribution is None:
            quality_distribution = {"high": 0.2, "medium": 0.5, "low": 0.3}

        # Validate distribution
        total = sum(quality_distribution.values())
        if abs(total - 1.0) > 0.01:
            raise ValueError(f"Quality distribution must sum to 1.0, got {total}")

        turns = []
        for i in range(n):
            # Select quality level based on distribution
            rand = random.random()
            cumulative = 0.0
            quality_level = "medium"

            for level, prob in quality_distribution.items():
                cumulative += prob
                if rand <= cumulative:
                    quality_level = level
                    break

            turn = cls.generate_turn(i, quality_level)
            turns.append(turn)

        return turns

    @classmethod
    def generate_high_quality_turns(cls, n: int, min_quality: float = 0.5) -> List[Dict]:
        """
        Generate turns that meet a minimum quality threshold.

        Args:
            n: Number of high-quality turns needed
            min_quality: Minimum quality score (0-1)

        Returns:
            List of high-quality turns

        Raises:
            ValueError: If unable to generate enough high-quality turns
        """
        turns = []
        attempts = 0
        max_attempts = n * 20  # Generous limit

        while len(turns) < n and attempts < max_attempts:
            # Generate with high quality bias
            turn = cls.generate_turn(len(turns), quality_level="high")

            if turn["quality_score"] >= min_quality:
                turns.append(turn)

            attempts += 1

        if len(turns) < n:
            raise ValueError(
                f"Could not generate {n} turns with quality >= {min_quality} "
                f"after {max_attempts} attempts. Only generated {len(turns)}."
            )

        return turns

    @classmethod
    def generate_session(cls, num_turns: int, session_quality: str = "mixed") -> List[Dict]:
        """
        Generate a complete Socratic session with realistic quality progression.

        Args:
            num_turns: Total number of turns in session
            session_quality: "high" (mostly good), "mixed", or "low" (mostly poor)

        Returns:
            List of turns representing a session
        """
        if session_quality == "high":
            distribution = {"high": 0.6, "medium": 0.3, "low": 0.1}
        elif session_quality == "mixed":
            distribution = {"high": 0.2, "medium": 0.5, "low": 0.3}
        elif session_quality == "low":
            distribution = {"high": 0.1, "medium": 0.3, "low": 0.6}
        else:
            raise ValueError(f"Unknown session_quality: {session_quality}")

        return cls.generate_turns(num_turns, distribution)


class SessionSimulator:
    """Simulate realistic Socratic learning sessions."""

    @staticmethod
    def simulate_progressive_session(num_turns: int) -> List[Dict]:
        """
        Simulate a session where quality improves over time.

        Models a learner getting engaged and understanding deepening.

        Args:
            num_turns: Number of turns

        Returns:
            List of turns with improving quality
        """
        turns = []

        for i in range(num_turns):
            # Quality increases gradually
            progress = i / max(num_turns - 1, 1)

            # Early turns: more low/medium quality
            if progress < 0.3:
                quality_level = random.choice(["low", "medium", "medium"])
            # Middle turns: mostly medium quality
            elif progress < 0.6:
                quality_level = random.choice(["medium", "medium", "high"])
            # Late turns: more high quality
            else:
                quality_level = random.choice(["medium", "high", "high"])

            turn = TurnGenerator.generate_turn(i, quality_level)
            turns.append(turn)

        return turns

    @staticmethod
    def simulate_aha_moment_session(num_turns: int, aha_turn: Optional[int] = None) -> List[Dict]:
        """
        Simulate a session with a sudden insight ("aha moment").

        Models breakthrough understanding at a specific point.

        Args:
            num_turns: Number of turns
            aha_turn: Turn where insight occurs (None for middle)

        Returns:
            List of turns with quality spike at aha moment
        """
        if aha_turn is None:
            aha_turn = num_turns // 2

        turns = []

        for i in range(num_turns):
            # Near aha moment: very high quality
            if abs(i - aha_turn) <= 1:
                quality_level = "high"
            # After aha moment: elevated quality
            elif i > aha_turn:
                quality_level = random.choice(["medium", "high"])
            # Before aha moment: lower quality
            else:
                quality_level = random.choice(["low", "medium"])

            turn = TurnGenerator.generate_turn(i, quality_level)
            turns.append(turn)

        return turns

    @staticmethod
    def simulate_fatigue_session(num_turns: int) -> List[Dict]:
        """
        Simulate a session where quality decreases due to fatigue.

        Models attention/energy declining over time.

        Args:
            num_turns: Number of turns

        Returns:
            List of turns with declining quality
        """
        turns = []

        for i in range(num_turns):
            progress = i / max(num_turns - 1, 1)

            # Early: high quality
            if progress < 0.3:
                quality_level = random.choice(["high", "medium"])
            # Middle: declining
            elif progress < 0.7:
                quality_level = random.choice(["medium", "low"])
            # Late: low quality
            else:
                quality_level = random.choice(["low", "low", "medium"])

            turn = TurnGenerator.generate_turn(i, quality_level)
            turns.append(turn)

        return turns


# Convenience functions for common use cases

def generate_test_turns(n: int = 10, quality: str = "mixed") -> List[Dict]:
    """
    Generate test turns with specified quality.

    Args:
        n: Number of turns
        quality: "high", "mixed", or "low"

    Returns:
        List of turn dictionaries
    """
    return TurnGenerator.generate_session(n, quality)


def generate_high_quality_turns(n: int = 5, min_quality: float = 0.6) -> List[Dict]:
    """
    Generate high-quality test turns.

    Args:
        n: Number of turns
        min_quality: Minimum quality threshold

    Returns:
        List of high-quality turn dictionaries
    """
    return TurnGenerator.generate_high_quality_turns(n, min_quality)


def generate_realistic_session(scenario: str = "progressive", num_turns: int = 10) -> List[Dict]:
    """
    Generate a realistic session with natural quality patterns.

    Args:
        scenario: "progressive", "aha", "fatigue", or "mixed"
        num_turns: Number of turns

    Returns:
        List of turn dictionaries
    """
    if scenario == "progressive":
        return SessionSimulator.simulate_progressive_session(num_turns)
    elif scenario == "aha":
        return SessionSimulator.simulate_aha_moment_session(num_turns)
    elif scenario == "fatigue":
        return SessionSimulator.simulate_fatigue_session(num_turns)
    else:  # mixed
        return TurnGenerator.generate_session(num_turns, "mixed")
