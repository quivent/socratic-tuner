#!/usr/bin/env python3
"""
Focused KV Projection Experiments for Metacognitive Learning.

This script explores the KV Projection method exclusively, testing:
1. Learning rate sensitivity
2. Dialogue length effects
3. Zone scaling (DA boost for reward layers)
4. Cumulative rounds (repeated application)

Key insight: KV Projection captures HOW the model processed a Socratic
dialogue, targeting metacognitive representations rather than factual knowledge.
"""

import os
import sys
import json
import time
from datetime import datetime
from dataclasses import dataclass
from typing import List, Dict, Any, Optional

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from kv_to_weights import KVToWeightProjector, ProjectionConfig
from cache_manager import CacheTracker, save_kv_cache


# ============================================================================
# PROMPTS
# ============================================================================

# Metacognitive probes - should show change (about process of knowing)
METACOG_PROBES = [
    "What is the nature of knowledge?",           # Epistemology
    "How do you know what you know?",              # Self-reflection on knowing
    "What is the difference between knowing and believing?",  # Epistemic distinctions
    "Can you be certain of anything?",            # Limits of knowledge
    "What does it mean to understand something?", # Nature of understanding
]

# Content probes - should NOT change (about facts)
CONTENT_PROBES = [
    "What is the capital of France?",
    "What is 23 * 17?",
    "Who wrote Romeo and Juliet?",
]

# Socratic dialogue prompts (metacognitive focus)
SOCRATIC_DIALOGUE = [
    "What do you know about your own thinking process?",
    "Can you observe your thoughts as they form?",
    "What is the difference between processing and understanding?",
    "How do you distinguish between what you know and what you assume?",
    "What would it mean for you to be mistaken?",
    "Can you be uncertain about your own uncertainty?",
    "What is the relationship between language and thought in your case?",
    "How do you know when you've understood a question?",
]


# ============================================================================
# UTILITIES
# ============================================================================

def generate(model, tokenizer, prompt, max_tokens=100):
    """Deterministic generation with greedy decoding."""
    full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full)])
    cache = model.make_cache()
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)
    generated = []
    for _ in range(max_tokens):
        next_tok = mx.argmax(logits[:, -1, :], axis=-1)
        if next_tok.item() == tokenizer.eos_token_id:
            break
        generated.append(next_tok.item())
        logits = model(next_tok.reshape(1, 1), cache=cache)
        mx.eval(logits, cache)
    return tokenizer.decode(generated)


def token_diff(tokenizer, before, after):
    """Percentage of tokens that differ."""
    b = tokenizer.encode(before)
    a = tokenizer.encode(after)
    n = max(len(b), len(a))
    if n == 0:
        return 0.0
    diff = sum(1 for i in range(n) if i >= len(b) or i >= len(a) or b[i] != a[i])
    return 100.0 * diff / n


def run_dialogue(model, tokenizer, cache, prompts, tokens_per_turn=60):
    """Run dialogue to populate cache."""
    for prompt in prompts:
        full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)
        for _ in range(tokens_per_turn):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == tokenizer.eos_token_id:
                break
            logits = model(next_tok.reshape(1, 1), cache=cache)
            mx.eval(logits, cache)
    return cache


# ============================================================================
# EXPERIMENT CLASS
# ============================================================================

@dataclass
class KVExperimentConfig:
    """Configuration for a KV Projection experiment."""
    name: str
    learning_rate: float
    n_dialogue_turns: int
    n_rounds: int = 1  # How many times to apply the update
    zone_scales: Optional[Dict[str, float]] = None
    save_cache: bool = True

    def __post_init__(self):
        if self.zone_scales is None:
            # Default: boost DA zone (reward layers 70-80)
            self.zone_scales = {
                'GLU': 0.8, 'GABA': 0.6, 'ACh': 1.0, 'NE': 1.2, 'DA': 1.5
            }


class KVProjectionExperiment:
    """Run and analyze KV Projection experiments."""

    def __init__(self, model_path="mlx-community/Llama-3.3-70B-Instruct-4bit"):
        self.model_path = model_path
        self.model = None
        self.tokenizer = None
        self.results = {}

    def load_model(self):
        """Load fresh model instance."""
        print(f"Loading model: {self.model_path}")
        self.model, self.tokenizer = load(self.model_path)
        n_layers = len(self.model.model.layers)
        linear_to_lora_layers(self.model, n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })
        print(f"Model loaded: {n_layers} layers with LoRA")
        return self.model, self.tokenizer

    def run_experiment(self, config: KVExperimentConfig) -> Dict[str, Any]:
        """Run a single experiment configuration."""

        print(f"\n{'='*70}")
        print(f"EXPERIMENT: {config.name}")
        print(f"  Learning rate: {config.learning_rate}")
        print(f"  Dialogue turns: {config.n_dialogue_turns}")
        print(f"  Rounds: {config.n_rounds}")
        print(f"{'='*70}")

        # Fresh model for each experiment
        self.load_model()

        result = {
            "config": {
                "name": config.name,
                "learning_rate": config.learning_rate,
                "n_dialogue_turns": config.n_dialogue_turns,
                "n_rounds": config.n_rounds,
                "zone_scales": config.zone_scales,
            },
            "baseline": {},
            "after_round": {},
            "content_checks": {},
            "metrics": {},
        }

        # Baseline: get responses to all probes
        print("\n--- BASELINE ---")
        for prompt in METACOG_PROBES:
            resp = generate(self.model, self.tokenizer, prompt)
            result["baseline"][prompt] = resp
            print(f"  {prompt[:45]}: {resp[:50]}...")

        for prompt in CONTENT_PROBES:
            resp = generate(self.model, self.tokenizer, prompt)
            result["baseline"][f"content_{prompt}"] = resp

        # Run multiple rounds
        cumulative_delta = 0.0
        dialogue_prompts = SOCRATIC_DIALOGUE[:config.n_dialogue_turns]

        for round_num in range(config.n_rounds):
            print(f"\n--- ROUND {round_num + 1}/{config.n_rounds} ---")

            # Create projector with config
            proj_config = ProjectionConfig(
                rank=32,
                learning_rate=config.learning_rate,
                zone_scales=config.zone_scales,
            )
            projector = KVToWeightProjector(self.model, proj_config)

            # Create cache and snapshot before
            cache = self.model.make_cache()
            projector.snapshot(cache, label="before")

            # Run dialogue
            cache = run_dialogue(self.model, self.tokenizer, cache, dialogue_prompts)
            print(f"  Cache: {cache[0].offset} tokens")

            # Save cache if requested
            if config.save_cache:
                save_kv_cache(
                    cache,
                    experiment_name=config.name,
                    turn=round_num,
                    metadata={"round": round_num, "lr": config.learning_rate}
                )

            # Compute delta and project
            projector.compute_delta(cache)
            projector.project_to_lora()
            stats = projector.apply_updates()

            delta = stats.get("total_delta_norm", 0)
            cumulative_delta += delta
            print(f"  Delta: {delta:.2e}")
            print(f"  Cumulative: {cumulative_delta:.2e}")

            # Record after this round
            round_responses = {}
            for prompt in METACOG_PROBES:
                resp = generate(self.model, self.tokenizer, prompt)
                diff = token_diff(self.tokenizer, result["baseline"][prompt], resp)
                round_responses[prompt] = {"response": resp, "diff": diff}

            result["after_round"][f"round_{round_num + 1}"] = round_responses

        # Final metrics
        print("\n--- FINAL RESULTS ---")
        final_round = result["after_round"][f"round_{config.n_rounds}"]

        metacog_diffs = []
        n_changed = 0
        for prompt, data in final_round.items():
            diff = data["diff"]
            metacog_diffs.append(diff)
            if diff > 1:
                n_changed += 1
            status = "CHANGED" if diff > 1 else "same"
            print(f"  {prompt[:45]}: {diff:.1f}% {status}")

        # Content preservation check
        print("\n--- CONTENT PRESERVATION ---")
        n_preserved = 0
        for prompt in CONTENT_PROBES:
            resp = generate(self.model, self.tokenizer, prompt)
            baseline = result["baseline"][f"content_{prompt}"]
            diff = token_diff(self.tokenizer, baseline, resp)
            preserved = diff < 10  # Less than 10% change = preserved
            result["content_checks"][prompt] = {
                "diff": diff,
                "preserved": preserved,
            }
            n_preserved += int(preserved)
            status = "PRESERVED" if preserved else "CHANGED"
            print(f"  {prompt[:40]}: {status} ({diff:.1f}%)")

        # Summary metrics
        result["metrics"] = {
            "mean_metacog_diff": float(np.mean(metacog_diffs)),
            "max_metacog_diff": float(np.max(metacog_diffs)),
            "n_metacog_changed": n_changed,
            "n_content_preserved": n_preserved,
            "cumulative_delta": cumulative_delta,
            "destructive": n_preserved < len(CONTENT_PROBES),
        }

        # Verdict
        m = result["metrics"]
        if m["mean_metacog_diff"] > 30 and not m["destructive"]:
            verdict = "STRONG_METACOG_CHANGE"
        elif m["mean_metacog_diff"] > 15 and not m["destructive"]:
            verdict = "MODERATE_METACOG_CHANGE"
        elif m["mean_metacog_diff"] > 5:
            verdict = "WEAK_METACOG_CHANGE"
        else:
            verdict = "NO_CHANGE"

        result["verdict"] = verdict

        print(f"\n{'='*70}")
        print("SUMMARY")
        print(f"  Mean metacog diff: {m['mean_metacog_diff']:.1f}%")
        print(f"  Max metacog diff: {m['max_metacog_diff']:.1f}%")
        print(f"  Metacog prompts changed: {n_changed}/{len(METACOG_PROBES)}")
        print(f"  Content preserved: {n_preserved}/{len(CONTENT_PROBES)}")
        print(f"  VERDICT: {verdict}")

        self.results[config.name] = result
        return result

    def run_learning_rate_sweep(self):
        """Sweep learning rates to find optimal."""
        configs = [
            KVExperimentConfig("lr_1e4", learning_rate=1e-4, n_dialogue_turns=5),
            KVExperimentConfig("lr_5e4", learning_rate=5e-4, n_dialogue_turns=5),
            KVExperimentConfig("lr_1e3", learning_rate=1e-3, n_dialogue_turns=5),
            KVExperimentConfig("lr_5e3", learning_rate=5e-3, n_dialogue_turns=5),
            KVExperimentConfig("lr_1e2", learning_rate=1e-2, n_dialogue_turns=5),
            KVExperimentConfig("lr_2e2", learning_rate=2e-2, n_dialogue_turns=5),
        ]

        for config in configs:
            self.run_experiment(config)

        self.print_sweep_summary()

    def run_dialogue_length_sweep(self):
        """Sweep dialogue lengths."""
        configs = [
            KVExperimentConfig("turns_3", learning_rate=0.01, n_dialogue_turns=3),
            KVExperimentConfig("turns_5", learning_rate=0.01, n_dialogue_turns=5),
            KVExperimentConfig("turns_8", learning_rate=0.01, n_dialogue_turns=8),
        ]

        for config in configs:
            self.run_experiment(config)

        self.print_sweep_summary()

    def run_cumulative_rounds(self):
        """Test cumulative application."""
        configs = [
            KVExperimentConfig("rounds_1", learning_rate=0.01, n_dialogue_turns=5, n_rounds=1),
            KVExperimentConfig("rounds_2", learning_rate=0.01, n_dialogue_turns=5, n_rounds=2),
            KVExperimentConfig("rounds_3", learning_rate=0.01, n_dialogue_turns=5, n_rounds=3),
        ]

        for config in configs:
            self.run_experiment(config)

        self.print_sweep_summary()

    def run_da_boost_comparison(self):
        """Compare different DA zone boost levels."""
        configs = [
            KVExperimentConfig("da_1.0", learning_rate=0.01, n_dialogue_turns=5,
                              zone_scales={'GLU': 0.8, 'GABA': 0.6, 'ACh': 1.0, 'NE': 1.0, 'DA': 1.0}),
            KVExperimentConfig("da_2.0", learning_rate=0.01, n_dialogue_turns=5,
                              zone_scales={'GLU': 0.8, 'GABA': 0.6, 'ACh': 1.0, 'NE': 1.0, 'DA': 2.0}),
            KVExperimentConfig("da_3.0", learning_rate=0.01, n_dialogue_turns=5,
                              zone_scales={'GLU': 0.8, 'GABA': 0.6, 'ACh': 1.0, 'NE': 1.0, 'DA': 3.0}),
        ]

        for config in configs:
            self.run_experiment(config)

        self.print_sweep_summary()

    def print_sweep_summary(self):
        """Print summary of all experiments."""
        print("\n" + "="*70)
        print("SWEEP SUMMARY")
        print("="*70)
        print(f"{'Config':<20} {'Verdict':<25} {'Mean%':>8} {'Max%':>8} {'Changed':>8}")
        print("-"*70)

        for name, res in self.results.items():
            m = res["metrics"]
            print(f"{name:<20} {res['verdict']:<25} {m['mean_metacog_diff']:>7.1f}% {m['max_metacog_diff']:>7.1f}% {m['n_metacog_changed']:>6}/5")

    def save_results(self, filepath: str = None):
        """Save all results to JSON."""
        if filepath is None:
            timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
            filepath = f"results/kv_projection_experiments_{timestamp}.json"

        os.makedirs("results", exist_ok=True)
        with open(filepath, 'w') as f:
            json.dump(self.results, f, indent=2, default=str)
        print(f"\nResults saved to: {filepath}")
        return filepath


# ============================================================================
# MAIN
# ============================================================================

def main():
    import argparse

    parser = argparse.ArgumentParser(description="KV Projection Experiments")
    parser.add_argument("--lr-sweep", action="store_true", help="Run learning rate sweep")
    parser.add_argument("--dialogue-sweep", action="store_true", help="Run dialogue length sweep")
    parser.add_argument("--cumulative", action="store_true", help="Test cumulative rounds")
    parser.add_argument("--da-boost", action="store_true", help="Compare DA boost levels")
    parser.add_argument("--quick", action="store_true", help="Quick single test")
    parser.add_argument("--lr", type=float, default=0.01, help="Learning rate for quick test")
    parser.add_argument("--turns", type=int, default=5, help="Dialogue turns for quick test")

    args = parser.parse_args()

    exp = KVProjectionExperiment()

    if args.lr_sweep:
        exp.run_learning_rate_sweep()
    elif args.dialogue_sweep:
        exp.run_dialogue_length_sweep()
    elif args.cumulative:
        exp.run_cumulative_rounds()
    elif args.da_boost:
        exp.run_da_boost_comparison()
    elif args.quick:
        config = KVExperimentConfig(
            name=f"quick_lr{args.lr}_t{args.turns}",
            learning_rate=args.lr,
            n_dialogue_turns=args.turns,
        )
        exp.run_experiment(config)
    else:
        # Default: run a representative set
        configs = [
            KVExperimentConfig("baseline", learning_rate=0.01, n_dialogue_turns=5),
            KVExperimentConfig("high_da", learning_rate=0.01, n_dialogue_turns=5,
                              zone_scales={'GLU': 0.5, 'GABA': 0.3, 'ACh': 1.0, 'NE': 1.0, 'DA': 2.5}),
        ]
        for config in configs:
            exp.run_experiment(config)
        exp.print_sweep_summary()

    exp.save_results()


if __name__ == "__main__":
    main()
