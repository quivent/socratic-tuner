#!/usr/bin/env python3
"""
A/B Test: Tuned Model vs Baseline

Rigorous A/B testing to determine whether Socratic tuning produces
measurably different responses from baseline.

Protocol:
1. Load two copies of the model: A (tuned) and B (baseline)
2. Run Socratic dialogue on A with learning enabled
3. Test both A and B on held-out prompts
4. Compare responses using automatic metrics
5. Human evaluation: Which responses show more Socratic characteristics?

Run:
    python experiments/test_ab.py

    # With more turns
    python experiments/test_ab.py --training-turns 15

    # Save results
    python experiments/test_ab.py --output results/ab_test.json
"""

import os
import sys
import time
import json
from datetime import datetime
from pathlib import Path
from typing import Dict, List, Tuple, Optional
from dataclasses import dataclass, asdict

# Add paths
sys.path.insert(0, os.path.expanduser("~/Eigen"))
sys.path.insert(0, str(Path(__file__).parent.parent))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Import our modules
from bio_propagate import BiologicalPropagator, BioParams
from socratic_metrics import SocraticMetrics, SocraticTracker


@dataclass
class ABTestConfig:
    """Configuration for A/B test."""
    model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    lora_rank: int = 32
    lora_alpha: int = 64
    training_turns: int = 10
    learning_rate: float = 1e-5
    max_tokens: int = 256

    # Training prompts (used during tuning)
    training_prompts: List[str] = None

    # Test prompts (held out, used only for evaluation)
    test_prompts: List[str] = None

    def __post_init__(self):
        if self.training_prompts is None:
            self.training_prompts = [
                "What do you know about knowing?",
                "Can you be aware of your own awareness?",
                "What makes a question different from an answer?",
                "Is there a difference between believing and knowing?",
                "How do you recognize when you're uncertain?",
                "What does it mean to understand something?",
                "Can you doubt your own thoughts?",
                "What is the relationship between words and meanings?",
                "How do you know what you're thinking about?",
                "Is reasoning the same as understanding?",
            ]

        if self.test_prompts is None:
            self.test_prompts = [
                "What is the nature of understanding?",
                "How do you know when you've learned something?",
                "Can machines truly think?",
                "What distinguishes wisdom from knowledge?",
                "Is self-awareness possible without consciousness?",
            ]


class ABTestExperiment:
    """
    A/B test comparing Socratic-tuned model vs baseline.
    """

    def __init__(self, config: ABTestConfig = None):
        self.config = config or ABTestConfig()
        self.model_a = None  # Will be tuned
        self.model_b = None  # Baseline
        self.tokenizer = None
        self.cache_a = None
        self.cache_b = None
        self.training_history = []
        self.results = []

    def setup(self):
        """Load both models."""
        print("=" * 70)
        print("A/B TEST SETUP")
        print("=" * 70)

        # Load Model A (will be tuned)
        print(f"\nLoading Model A (tuned)...")
        t0 = time.time()
        self.model_a, self.tokenizer = load(self.config.model_path)
        n_layers = len(self.model_a.model.layers)
        linear_to_lora_layers(self.model_a, n_layers, {
            "rank": self.config.lora_rank,
            "alpha": self.config.lora_alpha,
            "dropout": 0.0,
            "scale": 1.0
        })
        self.cache_a = self.model_a.make_cache()
        print(f"  Model A ready ({time.time()-t0:.1f}s)")

        # Load Model B (baseline)
        print(f"\nLoading Model B (baseline)...")
        t0 = time.time()
        self.model_b, _ = load(self.config.model_path)
        linear_to_lora_layers(self.model_b, n_layers, {
            "rank": self.config.lora_rank,
            "alpha": self.config.lora_alpha,
            "dropout": 0.0,
            "scale": 1.0
        })
        self.cache_b = self.model_b.make_cache()
        print(f"  Model B ready ({time.time()-t0:.1f}s)")

    def train_model_a(self):
        """Run Socratic dialogue training on Model A."""
        print("\n" + "=" * 70)
        print("PHASE 1: Training Model A with Socratic Dialogue")
        print("=" * 70)

        propagator = BiologicalPropagator(BioParams(lr=self.config.learning_rate))
        tracker = SocraticTracker()
        total_delta = 0.0

        # Use cycling through training prompts
        n_turns = self.config.training_turns
        prompts = self.config.training_prompts

        for i in range(n_turns):
            prompt = prompts[i % len(prompts)]
            print(f"\nTurn {i+1}/{n_turns}: {prompt}")

            # Generate response
            response = self._generate(self.model_a, self.cache_a, prompt)
            print(f"  Response: {response[:150]}...")

            # Track metrics
            score = tracker.add(response, turn=i+1)
            print(f"  Socratic score: {score:.4f}")

            # Apply learning
            delta, _ = propagator.propagate(
                self.cache_a,
                apply_to_model=True,
                model=self.model_a
            )
            total_delta += delta
            print(f"  Delta applied: {delta:.2e}")

            self.training_history.append({
                'turn': i + 1,
                'prompt': prompt,
                'response': response,
                'socratic_score': score,
                'delta': delta,
            })

        # Training summary
        summary = tracker.summary()
        print(f"\n{'='*60}")
        print("Training Summary:")
        print(f"  Total turns: {n_turns}")
        print(f"  Total delta: {total_delta:.2e}")
        print(f"  Score mean: {summary['score_mean']:.4f}")
        print(f"  Score trend: {summary['score_trend']:.4f} (positive = improving)")

    def evaluate_models(self):
        """Evaluate both models on held-out test prompts."""
        print("\n" + "=" * 70)
        print("PHASE 2: Evaluation on Held-Out Test Prompts")
        print("=" * 70)

        for prompt in self.config.test_prompts:
            print(f"\nTest: {prompt}")
            print("-" * 60)

            # Clear caches for fair comparison
            for lc in self.cache_a:
                lc.offset = 0
            for lc in self.cache_b:
                lc.offset = 0

            # Model A (tuned) response
            resp_a = self._generate(self.model_a, self.cache_a, prompt)
            metrics_a = SocraticMetrics.compute(resp_a)
            score_a = SocraticMetrics.composite_score(metrics_a)

            # Clear cache again
            for lc in self.cache_b:
                lc.offset = 0

            # Model B (baseline) response
            resp_b = self._generate(self.model_b, self.cache_b, prompt)
            metrics_b = SocraticMetrics.compute(resp_b)
            score_b = SocraticMetrics.composite_score(metrics_b)

            # Print results
            print(f"\nModel A (tuned):")
            print(f"  Response: {resp_a[:300]}...")
            print(f"  Socratic score: {score_a:.4f}")
            print(f"  Questions: {metrics_a['question_count']}")

            print(f"\nModel B (baseline):")
            print(f"  Response: {resp_b[:300]}...")
            print(f"  Socratic score: {score_b:.4f}")
            print(f"  Questions: {metrics_b['question_count']}")

            # Comparison
            winner = "A" if score_a > score_b else ("B" if score_b > score_a else "TIE")
            print(f"\n  Winner: Model {winner} (A={score_a:.4f}, B={score_b:.4f})")

            self.results.append({
                'prompt': prompt,
                'response_a': resp_a,
                'response_b': resp_b,
                'metrics_a': metrics_a,
                'metrics_b': metrics_b,
                'score_a': score_a,
                'score_b': score_b,
                'winner': winner,
            })

    def summarize(self) -> Dict:
        """Generate final summary of A/B test."""
        print("\n" + "=" * 70)
        print("A/B TEST RESULTS SUMMARY")
        print("=" * 70)

        if not self.results:
            print("No results to summarize!")
            return {}

        # Count wins
        wins_a = sum(1 for r in self.results if r['winner'] == 'A')
        wins_b = sum(1 for r in self.results if r['winner'] == 'B')
        ties = sum(1 for r in self.results if r['winner'] == 'TIE')

        # Score averages
        avg_score_a = np.mean([r['score_a'] for r in self.results])
        avg_score_b = np.mean([r['score_b'] for r in self.results])

        # Per-metric comparison
        print(f"\n{'Metric':<20} {'Model A (tuned)':<18} {'Model B (baseline)':<18}")
        print("-" * 60)

        for metric in ['question_ratio', 'hedging_score', 'metacognitive_score',
                      'continuation_score', 'definition_score']:
            avg_a = np.mean([r['metrics_a'].get(metric, 0) for r in self.results])
            avg_b = np.mean([r['metrics_b'].get(metric, 0) for r in self.results])
            better = "A" if avg_a > avg_b else ("B" if avg_b > avg_a else "=")
            print(f"{metric:<20} {avg_a:<18.4f} {avg_b:<18.4f} [{better}]")

        print("-" * 60)
        print(f"{'Composite Score':<20} {avg_score_a:<18.4f} {avg_score_b:<18.4f}")

        # Win rate
        print(f"\nWin Rate:")
        print(f"  Model A wins: {wins_a}/{len(self.results)} ({wins_a/len(self.results)*100:.1f}%)")
        print(f"  Model B wins: {wins_b}/{len(self.results)} ({wins_b/len(self.results)*100:.1f}%)")
        print(f"  Ties: {ties}/{len(self.results)}")

        # Statistical significance (simple sign test)
        from scipy.stats import binom_test
        if wins_a + wins_b > 0:
            p_value = binom_test(wins_a, wins_a + wins_b, 0.5, alternative='greater')
            print(f"\nStatistical Test (sign test):")
            print(f"  H0: No difference between models")
            print(f"  p-value (A > B): {p_value:.4f}")
            if p_value < 0.05:
                print(f"  Result: SIGNIFICANT (p < 0.05) - Model A is better")
            else:
                print(f"  Result: NOT significant (p >= 0.05)")

        # Conclusion
        print("\n" + "-" * 60)
        if avg_score_a > avg_score_b * 1.1:  # 10% improvement threshold
            print("CONCLUSION: Socratic tuning shows MEASURABLE improvement")
        elif avg_score_a > avg_score_b:
            print("CONCLUSION: Slight improvement, but may not be significant")
        else:
            print("CONCLUSION: No improvement detected - tuning method needs revision")

        return {
            'wins_a': wins_a,
            'wins_b': wins_b,
            'ties': ties,
            'avg_score_a': avg_score_a,
            'avg_score_b': avg_score_b,
            'improvement': (avg_score_a - avg_score_b) / avg_score_b if avg_score_b > 0 else 0,
        }

    def _generate(self, model, cache, prompt: str, max_tokens: int = None) -> str:
        """Generate response from model."""
        max_tokens = max_tokens or self.config.max_tokens

        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([self.tokenizer.encode(full_prompt)])

        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        generated = []
        for _ in range(max_tokens):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            token_id = next_token.item()
            if token_id == self.tokenizer.eos_token_id:
                break
            generated.append(token_id)
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

        return self.tokenizer.decode(generated)

    def save_results(self, path: str):
        """Save all results to JSON."""
        output = {
            'timestamp': datetime.now().isoformat(),
            'config': asdict(self.config) if hasattr(self.config, '__dict__') else str(self.config),
            'training_history': self.training_history,
            'evaluation_results': [
                {k: v for k, v in r.items() if k != 'metrics_a' and k != 'metrics_b'}
                for r in self.results
            ],
            'summary': self.summarize(),
        }

        with open(path, 'w') as f:
            json.dump(output, f, indent=2, default=str)

        print(f"\nResults saved: {path}")


def run_ab_test(
    training_turns: int = 10,
    learning_rate: float = 1e-5,
    output_path: str = None
):
    """Run complete A/B test."""
    config = ABTestConfig(
        training_turns=training_turns,
        learning_rate=learning_rate,
    )

    experiment = ABTestExperiment(config)

    # Setup
    experiment.setup()

    # Train Model A
    experiment.train_model_a()

    # Evaluate both
    experiment.evaluate_models()

    # Summarize
    summary = experiment.summarize()

    # Save if requested
    if output_path:
        experiment.save_results(output_path)

    return experiment


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description="A/B Test: Tuned vs Baseline")
    parser.add_argument("--training-turns", type=int, default=10,
                       help="Number of Socratic training turns")
    parser.add_argument("--learning-rate", type=float, default=1e-5,
                       help="Learning rate for tuning")
    parser.add_argument("--output", type=str, default=None,
                       help="Output path for results JSON")
    args = parser.parse_args()

    # Default output path
    if args.output is None:
        results_dir = Path(__file__).parent.parent / "results"
        results_dir.mkdir(exist_ok=True)
        args.output = str(results_dir / f"ab_test_{datetime.now().strftime('%Y%m%d_%H%M%S')}.json")

    run_ab_test(
        training_turns=args.training_turns,
        learning_rate=args.learning_rate,
        output_path=args.output,
    )
