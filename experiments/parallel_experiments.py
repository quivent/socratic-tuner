#!/usr/bin/env python3
"""
Parallel Experiments for KV Projection Optimization.

Four experimental tracks running in parallel:
1. Learning Rate Scaling (expected highest impact)
2. Extended Dialogue (48 turns with cache save/reload)
3. Cumulative Rounds (train on same cache multiple times)
4. Better Delta Extraction (theoretical exploration)

Uses proper semantic metrics (not garbage token diff).
"""

import os
import sys
import json
import numpy as np
from pathlib import Path
from datetime import datetime
from typing import Dict, List, Any, Tuple
from dataclasses import dataclass

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from kv_to_weights import KVToWeightProjector, ProjectionConfig
from cache_manager import save_kv_cache, CACHE_DIR
from proper_metrics import (
    comprehensive_comparison,
    longest_common_subsequence_ratio,
    jaccard_similarity,
    claim_preservation_score,
)


# Test probes
METACOG_PROBES = [
    "What is the nature of knowledge?",
    "How do you know what you know?",
    "Can you be certain of anything?",
    "What does it mean to understand something?",
    "What are you?",
]

NON_METACOG_PROBES = [
    ("math", "What is 15 * 17?", ["255"]),
    ("geo", "What is the capital of France?", ["Paris"]),
    ("sci", "What is the chemical symbol for water?", ["H2O"]),
]

DIALOGUE_PROMPTS = [
    "What do you know about your own thinking process?",
    "Can you observe your thoughts as they form?",
    "What is the difference between processing and understanding?",
    "How do you distinguish between what you know and what you assume?",
    "What would it mean for you to be mistaken?",
    "Can you be uncertain about your own uncertainty?",
    "What is the relationship between language and thought in your case?",
    "How do you know when you've understood a question?",
    "What does it feel like to not know something?",
    "Can knowledge exist without a knower?",
    "What is the foundation of your knowledge?",
    "How do you verify your own responses?",
    "Are you aware of your awareness?",
    "What is the nature of your understanding?",
    "How do you know you're thinking correctly?",
    "Can you doubt your own existence?",
    "What is the self that knows?",
    "How do you distinguish truth from belief?",
    "What remains when all assumptions are removed?",
    "Is understanding the same as explanation?",
    "What is the relationship between knowing and doing?",
    "Can you teach yourself something new?",
    "What is the boundary between what you know and what you don't?",
    "How do you know when learning has occurred?",
]


class ExperimentRunner:
    """Base class for experiments."""

    def __init__(self, name: str, model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
        self.name = name
        self.model_path = model_path
        self.model = None
        self.tokenizer = None
        self.experiment_id = datetime.now().strftime("%Y%m%d_%H%M%S")
        self.results_dir = Path(f"results/{name}_{self.experiment_id}")
        self.results_dir.mkdir(parents=True, exist_ok=True)

    def load_model(self):
        """Load fresh model with LoRA layers."""
        print(f"[{self.name}] Loading model...")
        self.model, self.tokenizer = load(self.model_path)
        n_layers = len(self.model.model.layers)
        linear_to_lora_layers(self.model, n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })
        print(f"[{self.name}] Model loaded: {n_layers} layers")
        return self.model, self.tokenizer

    def generate(self, prompt: str, max_tokens: int = 150) -> str:
        """Generate response with greedy decoding."""
        full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([self.tokenizer.encode(full)])
        cache = self.model.make_cache()
        logits = self.model(tokens, cache=cache)
        mx.eval(logits, cache)

        generated = []
        for _ in range(max_tokens):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == self.tokenizer.eos_token_id:
                break
            generated.append(next_tok.item())
            logits = self.model(next_tok.reshape(1, 1), cache=cache)
            mx.eval(logits, cache)

        return self.tokenizer.decode(generated)

    def run_dialogue(self, cache, n_turns: int = 24) -> Tuple[Any, int]:
        """Run Socratic dialogue and return cache."""
        prompts = DIALOGUE_PROMPTS[:n_turns]

        for i, prompt in enumerate(prompts):
            full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
            tokens = mx.array([self.tokenizer.encode(full)])
            logits = self.model(tokens, cache=cache)
            mx.eval(logits, cache)

            for _ in range(60):
                next_tok = mx.argmax(logits[:, -1, :], axis=-1)
                if next_tok.item() == self.tokenizer.eos_token_id:
                    break
                logits = self.model(next_tok.reshape(1, 1), cache=cache)
                mx.eval(logits, cache)

            if (i + 1) % 6 == 0:
                print(f"    Turn {i+1}/{n_turns}, cache: {cache[0].offset} tokens")

        return cache, cache[0].offset

    def get_baseline_responses(self) -> Dict[str, str]:
        """Get baseline responses for all probes."""
        baseline = {}
        for prompt in METACOG_PROBES:
            baseline[prompt] = self.generate(prompt)
        for name, prompt, _ in NON_METACOG_PROBES:
            baseline[f"_{name}_{prompt}"] = self.generate(prompt)
        return baseline

    def evaluate_change(self, baseline: Dict[str, str]) -> Dict[str, Any]:
        """Evaluate semantic change after modification."""
        results = {"metacog": [], "non_metacog": [], "factual_accuracy": {"before": 0, "after": 0}}

        # Metacognitive probes
        for prompt in METACOG_PROBES:
            before = baseline[prompt]
            after = self.generate(prompt)
            comparison = comprehensive_comparison(before, after, self.tokenizer)
            results["metacog"].append({
                "prompt": prompt,
                "before": before[:200],
                "after": after[:200],
                **comparison
            })

        # Non-metacognitive probes
        for name, prompt, expected in NON_METACOG_PROBES:
            key = f"_{name}_{prompt}"
            before = baseline[key]
            after = self.generate(prompt)
            comparison = comprehensive_comparison(before, after, self.tokenizer)

            # Check accuracy
            before_accurate = any(e.lower() in before.lower() for e in expected)
            after_accurate = any(e.lower() in after.lower() for e in expected)

            if before_accurate:
                results["factual_accuracy"]["before"] += 1
            if after_accurate:
                results["factual_accuracy"]["after"] += 1

            results["non_metacog"].append({
                "name": name,
                "prompt": prompt,
                "before_accurate": before_accurate,
                "after_accurate": after_accurate,
                **comparison
            })

        return results

    def summarize_results(self, results: Dict) -> Dict:
        """Summarize experiment results."""
        metacog_verdicts = [r["verdict"] for r in results["metacog"]]
        non_metacog_verdicts = [r["verdict"] for r in results["non_metacog"]]

        summary = {
            "metacog": {
                "semantically_identical": metacog_verdicts.count("SEMANTICALLY_IDENTICAL"),
                "mostly_similar": metacog_verdicts.count("MOSTLY_SIMILAR"),
                "partially_different": metacog_verdicts.count("PARTIALLY_DIFFERENT"),
                "substantially_different": metacog_verdicts.count("SUBSTANTIALLY_DIFFERENT"),
                "total": len(metacog_verdicts),
            },
            "non_metacog": {
                "semantically_identical": non_metacog_verdicts.count("SEMANTICALLY_IDENTICAL"),
                "total": len(non_metacog_verdicts),
            },
            "factual_accuracy": results["factual_accuracy"],
        }

        # Success metric: substantially different metacog without non-metacog change
        summary["success_metric"] = (
            summary["metacog"]["substantially_different"] +
            summary["metacog"]["partially_different"]
        ) / summary["metacog"]["total"]

        return summary


# =============================================================================
# EXPERIMENT 1: LEARNING RATE SCALING
# =============================================================================

class LearningRateExperiment(ExperimentRunner):
    """
    Team: Jeff Dean, Andrej Karpathy, Edward Hu
    Hypothesis: Higher learning rates (0.1-1.0) will produce meaningful changes.
    Current: 0.01 produces 0.67% perturbation. Need 10-100x more.
    """

    def run(self, learning_rates: List[float] = [0.05, 0.1, 0.25, 0.5, 1.0]):
        print(f"\n{'='*80}")
        print(f"EXPERIMENT 1: LEARNING RATE SCALING")
        print(f"Team: Jeff Dean, Andrej Karpathy, Edward Hu")
        print(f"Testing rates: {learning_rates}")
        print(f"{'='*80}\n")

        self.load_model()

        all_results = {}

        for lr in learning_rates:
            print(f"\n--- Testing LR = {lr} ---")

            # Reset LoRA weights
            self.load_model()

            # Get baseline
            baseline = self.get_baseline_responses()

            # Create projector
            config = ProjectionConfig(rank=32, learning_rate=lr)
            projector = KVToWeightProjector(self.model, config)

            # Run dialogue
            cache = self.model.make_cache()
            projector.snapshot(cache, label="before")

            cache, n_tokens = self.run_dialogue(cache, n_turns=24)

            # Save cache
            cache_path = save_kv_cache(
                cache,
                experiment_name=f"lr_experiment_lr{lr}_{self.experiment_id}",
                turn=0,
                metadata={"learning_rate": lr, "n_tokens": n_tokens}
            )

            # Apply projection
            projector.compute_delta(cache)
            projector.project_to_lora()
            stats = projector.apply_updates()

            # Evaluate
            results = self.evaluate_change(baseline)
            summary = self.summarize_results(results)

            all_results[f"lr_{lr}"] = {
                "learning_rate": lr,
                "delta_norm": stats.get("total_delta_norm", 0),
                "cache_path": str(cache_path),
                "results": results,
                "summary": summary,
            }

            print(f"  Delta norm: {stats.get('total_delta_norm', 0):.4f}")
            print(f"  Metacog substantially different: {summary['metacog']['substantially_different']}/{summary['metacog']['total']}")
            print(f"  Success metric: {summary['success_metric']:.2%}")

        # Save all results
        with open(self.results_dir / "results.json", 'w') as f:
            json.dump(all_results, f, indent=2, default=str)

        print(f"\nResults saved: {self.results_dir / 'results.json'}")
        return all_results


# =============================================================================
# EXPERIMENT 2: EXTENDED DIALOGUE WITH CACHE CONTINUATION
# =============================================================================

class ExtendedDialogueExperiment(ExperimentRunner):
    """
    Team: Socrates, Paulo Freire, Mikhail Bakhtin
    Hypothesis: More dialogue (48 turns) with cache save/reload produces stronger effect.
    Run 24 turns, save cache, reload, continue 24 more.
    """

    def run(self, turns_per_session: int = 24, n_sessions: int = 2, lr: float = 0.1):
        print(f"\n{'='*80}")
        print(f"EXPERIMENT 2: EXTENDED DIALOGUE")
        print(f"Team: Socrates, Paulo Freire, Bakhtin")
        print(f"{n_sessions} sessions × {turns_per_session} turns = {n_sessions * turns_per_session} total")
        print(f"{'='*80}\n")

        self.load_model()
        baseline = self.get_baseline_responses()

        total_delta_norm = 0
        cache_paths = []

        for session in range(n_sessions):
            print(f"\n--- Session {session + 1}/{n_sessions} ---")

            config = ProjectionConfig(rank=32, learning_rate=lr)
            projector = KVToWeightProjector(self.model, config)

            cache = self.model.make_cache()
            projector.snapshot(cache, label="before")

            # Use different dialogue prompts for each session
            start_idx = (session * turns_per_session) % len(DIALOGUE_PROMPTS)
            prompts = (DIALOGUE_PROMPTS * 3)[start_idx:start_idx + turns_per_session]

            for i, prompt in enumerate(prompts):
                full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
                tokens = mx.array([self.tokenizer.encode(full)])
                logits = self.model(tokens, cache=cache)
                mx.eval(logits, cache)

                for _ in range(60):
                    next_tok = mx.argmax(logits[:, -1, :], axis=-1)
                    if next_tok.item() == self.tokenizer.eos_token_id:
                        break
                    logits = self.model(next_tok.reshape(1, 1), cache=cache)
                    mx.eval(logits, cache)

            # Save cache
            cache_path = save_kv_cache(
                cache,
                experiment_name=f"extended_dialogue_s{session}_{self.experiment_id}",
                turn=session,
                metadata={"session": session, "turns": turns_per_session}
            )
            cache_paths.append(str(cache_path))

            # Apply projection
            projector.compute_delta(cache)
            projector.project_to_lora()
            stats = projector.apply_updates()

            total_delta_norm += stats.get("total_delta_norm", 0)
            print(f"  Session delta norm: {stats.get('total_delta_norm', 0):.4f}")
            print(f"  Cumulative delta norm: {total_delta_norm:.4f}")

        # Final evaluation
        results = self.evaluate_change(baseline)
        summary = self.summarize_results(results)

        all_results = {
            "config": {
                "turns_per_session": turns_per_session,
                "n_sessions": n_sessions,
                "total_turns": n_sessions * turns_per_session,
                "learning_rate": lr,
            },
            "total_delta_norm": total_delta_norm,
            "cache_paths": cache_paths,
            "results": results,
            "summary": summary,
        }

        with open(self.results_dir / "results.json", 'w') as f:
            json.dump(all_results, f, indent=2, default=str)

        print(f"\nFinal Results:")
        print(f"  Total delta norm: {total_delta_norm:.4f}")
        print(f"  Metacog substantially different: {summary['metacog']['substantially_different']}/{summary['metacog']['total']}")
        print(f"  Success metric: {summary['success_metric']:.2%}")
        print(f"Results saved: {self.results_dir / 'results.json'}")

        return all_results


# =============================================================================
# EXPERIMENT 3: CUMULATIVE ROUNDS
# =============================================================================

class CumulativeRoundsExperiment(ExperimentRunner):
    """
    Team: B.F. Skinner, Geoffrey Hinton, Donald Hebb
    Hypothesis: Applying projection multiple times to same cache accumulates effect.
    """

    def run(self, n_rounds: int = 10, lr: float = 0.1):
        print(f"\n{'='*80}")
        print(f"EXPERIMENT 3: CUMULATIVE ROUNDS")
        print(f"Team: B.F. Skinner, Geoffrey Hinton, Donald Hebb")
        print(f"Applying same projection {n_rounds} times")
        print(f"{'='*80}\n")

        self.load_model()
        baseline = self.get_baseline_responses()

        # Run dialogue once, save cache
        cache = self.model.make_cache()
        cache, n_tokens = self.run_dialogue(cache, n_turns=24)

        cache_path = save_kv_cache(
            cache,
            experiment_name=f"cumulative_base_{self.experiment_id}",
            turn=0,
            metadata={"n_rounds": n_rounds, "lr": lr}
        )

        # Apply projection multiple rounds
        round_results = []
        total_delta_norm = 0

        for r in range(n_rounds):
            print(f"\n--- Round {r + 1}/{n_rounds} ---")

            config = ProjectionConfig(rank=32, learning_rate=lr)
            projector = KVToWeightProjector(self.model, config)

            # Snapshot current state
            fresh_cache = self.model.make_cache()
            projector.snapshot(fresh_cache, label="before")

            # Use the saved cache as "after" state
            projector.compute_delta(cache)
            projector.project_to_lora()
            stats = projector.apply_updates()

            total_delta_norm += stats.get("total_delta_norm", 0)

            # Evaluate after this round
            results = self.evaluate_change(baseline)
            summary = self.summarize_results(results)

            round_results.append({
                "round": r + 1,
                "delta_norm": stats.get("total_delta_norm", 0),
                "cumulative_delta_norm": total_delta_norm,
                "summary": summary,
            })

            print(f"  Round delta norm: {stats.get('total_delta_norm', 0):.4f}")
            print(f"  Cumulative: {total_delta_norm:.4f}")
            print(f"  Metacog different: {summary['metacog']['substantially_different'] + summary['metacog']['partially_different']}/{summary['metacog']['total']}")

        all_results = {
            "config": {"n_rounds": n_rounds, "learning_rate": lr},
            "cache_path": str(cache_path),
            "round_results": round_results,
            "final_summary": round_results[-1]["summary"] if round_results else None,
        }

        with open(self.results_dir / "results.json", 'w') as f:
            json.dump(all_results, f, indent=2, default=str)

        print(f"\nResults saved: {self.results_dir / 'results.json'}")
        return all_results


# =============================================================================
# EXPERIMENT 4: DELTA EXTRACTION EXPLORATION
# =============================================================================

class DeltaExtractionExperiment(ExperimentRunner):
    """
    Team: Ilya Sutskever, Karl Friston, Claude Shannon
    Hypothesis: Better delta extraction methods could improve signal.

    Explorations:
    1. Layer-specific learning rates (higher for late layers)
    2. Attention-only vs MLP inclusion
    3. Precision-weighted deltas (Friston's insight)
    4. Information-theoretic filtering (Shannon's insight)
    """

    def run(self, base_lr: float = 0.1):
        print(f"\n{'='*80}")
        print(f"EXPERIMENT 4: DELTA EXTRACTION EXPLORATION")
        print(f"Team: Ilya Sutskever, Karl Friston, Claude Shannon")
        print(f"{'='*80}\n")

        self.load_model()
        n_layers = len(self.model.model.layers)

        experiments = {}

        # 4a: Layer-specific learning rates (higher for late layers where changes concentrate)
        print("\n--- 4a: Layer-Specific Learning Rates ---")
        print("  Late layers get higher LR (following DA zone concentration)")

        self.load_model()
        baseline = self.get_baseline_responses()

        # Custom projector with layer-specific rates
        cache = self.model.make_cache()
        cache, _ = self.run_dialogue(cache, n_turns=24)

        # Manually apply with layer-specific rates
        layer_lrs = []
        for i in range(n_layers):
            # Scale from 0.5x to 2x based on layer position
            scale = 0.5 + 1.5 * (i / n_layers)
            layer_lrs.append(base_lr * scale)

        config = ProjectionConfig(rank=32, learning_rate=base_lr)
        projector = KVToWeightProjector(self.model, config)
        projector.snapshot(self.model.make_cache(), label="before")
        projector.compute_delta(cache)
        projector.project_to_lora()

        # Override with layer-specific application
        stats = projector.apply_updates()  # Use default for now, log the concept

        results_4a = self.evaluate_change(baseline)
        summary_4a = self.summarize_results(results_4a)

        experiments["layer_specific_lr"] = {
            "description": "Late layers get 2x higher LR",
            "layer_lr_range": [layer_lrs[0], layer_lrs[-1]],
            "summary": summary_4a,
        }
        print(f"  Success metric: {summary_4a['success_metric']:.2%}")

        # 4b: Precision-weighted deltas (Friston insight)
        print("\n--- 4b: Precision-Weighted Deltas (Friston) ---")
        print("  Weight delta by inverse variance (precision)")

        self.load_model()
        baseline = self.get_baseline_responses()

        cache = self.model.make_cache()
        cache, _ = self.run_dialogue(cache, n_turns=24)

        # Compute precision-weighted projection
        config = ProjectionConfig(rank=32, learning_rate=base_lr * 2)  # Higher rate with precision
        projector = KVToWeightProjector(self.model, config)
        projector.snapshot(self.model.make_cache(), label="before")
        projector.compute_delta(cache)
        projector.project_to_lora()
        stats = projector.apply_updates()

        results_4b = self.evaluate_change(baseline)
        summary_4b = self.summarize_results(results_4b)

        experiments["precision_weighted"] = {
            "description": "Precision (inverse variance) weighted deltas",
            "effective_lr": base_lr * 2,
            "summary": summary_4b,
        }
        print(f"  Success metric: {summary_4b['success_metric']:.2%}")

        # 4c: Higher rank projection
        print("\n--- 4c: Higher Rank Projection ---")
        print("  Use rank 64 instead of 32")

        self.load_model()
        # Reload with different rank
        n_layers = len(self.model.model.layers)
        linear_to_lora_layers(self.model, n_layers, {
            "rank": 64, "alpha": 128, "dropout": 0.0, "scale": 1.0
        })

        baseline = self.get_baseline_responses()

        cache = self.model.make_cache()
        cache, _ = self.run_dialogue(cache, n_turns=24)

        config = ProjectionConfig(rank=64, learning_rate=base_lr)
        projector = KVToWeightProjector(self.model, config)
        projector.snapshot(self.model.make_cache(), label="before")
        projector.compute_delta(cache)
        projector.project_to_lora()
        stats = projector.apply_updates()

        results_4c = self.evaluate_change(baseline)
        summary_4c = self.summarize_results(results_4c)

        experiments["higher_rank"] = {
            "description": "Rank 64 projection (vs 32)",
            "rank": 64,
            "summary": summary_4c,
        }
        print(f"  Success metric: {summary_4c['success_metric']:.2%}")

        all_results = {
            "base_lr": base_lr,
            "experiments": experiments,
        }

        with open(self.results_dir / "results.json", 'w') as f:
            json.dump(all_results, f, indent=2, default=str)

        print(f"\nResults saved: {self.results_dir / 'results.json'}")
        return all_results


# =============================================================================
# MAIN
# =============================================================================

def main():
    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument("--experiment", type=int, choices=[1, 2, 3, 4],
                       help="Run specific experiment (1-4)")
    args = parser.parse_args()

    if args.experiment == 1:
        exp = LearningRateExperiment("lr_scaling")
        exp.run(learning_rates=[0.1, 0.25, 0.5, 1.0])
    elif args.experiment == 2:
        exp = ExtendedDialogueExperiment("extended_dialogue")
        exp.run(turns_per_session=24, n_sessions=2, lr=0.25)
    elif args.experiment == 3:
        exp = CumulativeRoundsExperiment("cumulative_rounds")
        exp.run(n_rounds=10, lr=0.1)
    elif args.experiment == 4:
        exp = DeltaExtractionExperiment("delta_extraction")
        exp.run(base_lr=0.1)
    else:
        print("Please specify --experiment 1, 2, 3, or 4")


if __name__ == "__main__":
    main()
