#!/usr/bin/env python3
"""
Efficient Sequential Experiment Runner.
Loads model ONCE and runs all experiments through the same instance.
"""

import os
import sys
import json

# Force unbuffered output
sys.stdout.reconfigure(line_buffering=True)

# Helper for immediate output
def log(msg):
    print(msg, flush=True)
from pathlib import Path
from datetime import datetime

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from parallel_experiments import (
    METACOG_PROBES, NON_METACOG_PROBES, DIALOGUE_PROMPTS,
    ExperimentRunner
)
from kv_to_weights import KVToWeightProjector, ProjectionConfig
from cache_manager import save_kv_cache
from proper_metrics import comprehensive_comparison


class SharedModelRunner:
    """Runs all experiments with a single model instance."""

    def __init__(self, model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
        self.model_path = model_path
        self.model = None
        self.tokenizer = None
        self.results_dir = Path(f"results/all_experiments_{datetime.now().strftime('%Y%m%d_%H%M%S')}")
        self.results_dir.mkdir(parents=True, exist_ok=True)

    def load_model(self, rank: int = 32):
        """Load model with LoRA layers."""
        log(f"Loading model with rank {rank}...")
        self.model, self.tokenizer = load(self.model_path)
        n_layers = len(self.model.model.layers)
        linear_to_lora_layers(self.model, n_layers, {
            "rank": rank, "alpha": rank * 2, "dropout": 0.0, "scale": 1.0
        })
        log(f"Model loaded: {n_layers} layers, rank {rank}")
        return self.model, self.tokenizer

    def reset_lora(self, rank: int = 32):
        """Reset LoRA weights without reloading base model."""
        log(f"Resetting LoRA weights (rank {rank})...")
        n_layers = len(self.model.model.layers)
        # Re-initialize LoRA layers to zero
        for layer in self.model.model.layers:
            if hasattr(layer, 'self_attn'):
                for name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                    proj = getattr(layer.self_attn, name, None)
                    if proj and hasattr(proj, 'lora_a'):
                        # Reset LoRA A and B to random/zero initialization
                        proj.lora_a = mx.zeros_like(proj.lora_a)
                        proj.lora_b = mx.zeros_like(proj.lora_b)
        mx.eval(self.model.parameters())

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

    def run_dialogue(self, n_turns: int = 24) -> tuple:
        """Run Socratic dialogue and return cache."""
        cache = self.model.make_cache()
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
                log(f"  Turn {i+1}/{n_turns}, cache: {cache[0].offset} tokens")

        return cache, cache[0].offset

    def get_baseline(self) -> dict:
        """Get baseline responses."""
        baseline = {}
        for prompt in METACOG_PROBES:
            baseline[prompt] = self.generate(prompt)
        for name, prompt, _ in NON_METACOG_PROBES:
            baseline[f"_{name}_{prompt}"] = self.generate(prompt)
        return baseline

    def evaluate(self, baseline: dict) -> dict:
        """Evaluate changes."""
        results = {"metacog": [], "non_metacog": [], "factual_accuracy": {"before": 0, "after": 0}}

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

        for name, prompt, expected in NON_METACOG_PROBES:
            key = f"_{name}_{prompt}"
            before = baseline[key]
            after = self.generate(prompt)
            comparison = comprehensive_comparison(before, after, self.tokenizer)

            before_accurate = any(e.lower() in before.lower() for e in expected)
            after_accurate = any(e.lower() in after.lower() for e in expected)

            if before_accurate:
                results["factual_accuracy"]["before"] += 1
            if after_accurate:
                results["factual_accuracy"]["after"] += 1

            results["non_metacog"].append({
                "name": name,
                "before_accurate": before_accurate,
                "after_accurate": after_accurate,
                **comparison
            })

        return results

    def summarize(self, results: dict) -> dict:
        """Summarize results."""
        metacog_verdicts = [r["verdict"] for r in results["metacog"]]
        summary = {
            "metacog": {
                "semantically_identical": metacog_verdicts.count("SEMANTICALLY_IDENTICAL"),
                "mostly_similar": metacog_verdicts.count("MOSTLY_SIMILAR"),
                "partially_different": metacog_verdicts.count("PARTIALLY_DIFFERENT"),
                "substantially_different": metacog_verdicts.count("SUBSTANTIALLY_DIFFERENT"),
                "total": len(metacog_verdicts),
            },
            "factual_accuracy": results["factual_accuracy"],
        }
        summary["success_metric"] = (
            summary["metacog"]["substantially_different"] +
            summary["metacog"]["partially_different"]
        ) / summary["metacog"]["total"]
        return summary

    # =========================================================================
    # EXPERIMENT 1: LEARNING RATE SCALING
    # =========================================================================

    def experiment_1_lr_scaling(self, learning_rates=[0.1, 0.25, 0.5, 1.0]):
        """Team: Jeff Dean, Karpathy, Edward Hu"""
        log(f"\n{'='*80}")
        log("EXPERIMENT 1: LEARNING RATE SCALING")
        log(f"Team: Jeff Dean, Karpathy, Edward Hu")
        log(f"Testing: {learning_rates}")
        log(f"{'='*80}\n")

        all_results = {}

        for lr in learning_rates:
            log(f"\n--- LR = {lr} ---")
            self.reset_lora()
            baseline = self.get_baseline()

            config = ProjectionConfig(rank=32, learning_rate=lr)
            projector = KVToWeightProjector(self.model, config)

            cache = self.model.make_cache()
            projector.snapshot(cache, label="before")

            cache, n_tokens = self.run_dialogue(n_turns=24)

            projector.compute_delta(cache)
            projector.project_to_lora()
            stats = projector.apply_updates()

            results = self.evaluate(baseline)
            summary = self.summarize(results)

            all_results[f"lr_{lr}"] = {
                "learning_rate": lr,
                "delta_norm": stats.get("total_delta_norm", 0),
                "summary": summary,
            }

            log(f"  Delta norm: {stats.get('total_delta_norm', 0):.4f}")
            log(f"  Substantially different: {summary['metacog']['substantially_different']}/{summary['metacog']['total']}")
            log(f"  Success: {summary['success_metric']:.1%}")

        return all_results

    # =========================================================================
    # EXPERIMENT 2: EXTENDED DIALOGUE (48 TURNS)
    # =========================================================================

    def experiment_2_extended_dialogue(self, lr=0.25):
        """Team: Socrates, Freire, Bakhtin"""
        log(f"\n{'='*80}")
        log("EXPERIMENT 2: EXTENDED DIALOGUE (48 TURNS)")
        log(f"Team: Socrates, Freire, Bakhtin")
        log(f"{'='*80}\n")

        self.reset_lora()
        baseline = self.get_baseline()

        total_delta_norm = 0

        # Session 1: 24 turns
        log("\n--- Session 1: 24 turns ---")
        config = ProjectionConfig(rank=32, learning_rate=lr)
        projector = KVToWeightProjector(self.model, config)

        cache = self.model.make_cache()
        projector.snapshot(cache, label="before")
        cache, _ = self.run_dialogue(n_turns=24)

        projector.compute_delta(cache)
        projector.project_to_lora()
        stats = projector.apply_updates()
        total_delta_norm += stats.get("total_delta_norm", 0)
        log(f"  Session 1 delta: {stats.get('total_delta_norm', 0):.4f}")

        # Session 2: 24 more turns (continuing with learned LoRA)
        log("\n--- Session 2: 24 more turns ---")
        projector2 = KVToWeightProjector(self.model, config)
        cache2 = self.model.make_cache()
        projector2.snapshot(cache2, label="before")
        cache2, _ = self.run_dialogue(n_turns=24)

        projector2.compute_delta(cache2)
        projector2.project_to_lora()
        stats2 = projector2.apply_updates()
        total_delta_norm += stats2.get("total_delta_norm", 0)
        log(f"  Session 2 delta: {stats2.get('total_delta_norm', 0):.4f}")

        results = self.evaluate(baseline)
        summary = self.summarize(results)

        log(f"\n  Total delta: {total_delta_norm:.4f}")
        log(f"  Success: {summary['success_metric']:.1%}")

        return {
            "total_delta_norm": total_delta_norm,
            "summary": summary,
        }

    # =========================================================================
    # EXPERIMENT 3: CUMULATIVE ROUNDS (10x SAME CACHE)
    # =========================================================================

    def experiment_3_cumulative_rounds(self, n_rounds=10, lr=0.1):
        """Team: Skinner, Hinton, Hebb"""
        log(f"\n{'='*80}")
        log("EXPERIMENT 3: CUMULATIVE ROUNDS")
        log(f"Team: Skinner, Hinton, Hebb")
        log(f"Applying projection {n_rounds}x to same cache")
        log(f"{'='*80}\n")

        self.reset_lora()
        baseline = self.get_baseline()

        # Generate cache once
        log("Generating dialogue cache...")
        cache, _ = self.run_dialogue(n_turns=24)

        # Apply multiple rounds
        total_delta = 0
        round_results = []

        for r in range(n_rounds):
            log(f"\n--- Round {r+1}/{n_rounds} ---")

            config = ProjectionConfig(rank=32, learning_rate=lr)
            projector = KVToWeightProjector(self.model, config)

            fresh_cache = self.model.make_cache()
            projector.snapshot(fresh_cache, label="before")
            projector.compute_delta(cache)
            projector.project_to_lora()
            stats = projector.apply_updates()

            total_delta += stats.get("total_delta_norm", 0)

            results = self.evaluate(baseline)
            summary = self.summarize(results)

            round_results.append({
                "round": r + 1,
                "cumulative_delta": total_delta,
                "success_metric": summary["success_metric"],
            })

            log(f"  Cumulative delta: {total_delta:.4f}")
            log(f"  Success: {summary['success_metric']:.1%}")

        return {
            "round_results": round_results,
            "final_summary": summary,
        }

    # =========================================================================
    # EXPERIMENT 4: DELTA EXTRACTION VARIATIONS
    # =========================================================================

    def experiment_4_delta_extraction(self, base_lr=0.1):
        """Team: Ilya, Friston, Shannon"""
        log(f"\n{'='*80}")
        log("EXPERIMENT 4: DELTA EXTRACTION EXPLORATION")
        log(f"Team: Ilya, Friston, Shannon")
        log(f"{'='*80}\n")

        experiments = {}

        # 4a: Higher LR
        log("\n--- 4a: Aggressive LR (0.5) ---")
        self.reset_lora()
        baseline = self.get_baseline()

        config = ProjectionConfig(rank=32, learning_rate=0.5)
        projector = KVToWeightProjector(self.model, config)
        cache = self.model.make_cache()
        projector.snapshot(cache, label="before")
        cache, _ = self.run_dialogue(n_turns=24)
        projector.compute_delta(cache)
        projector.project_to_lora()
        stats = projector.apply_updates()

        results = self.evaluate(baseline)
        summary = self.summarize(results)
        experiments["aggressive_lr"] = {"lr": 0.5, "summary": summary}
        log(f"  Success: {summary['success_metric']:.1%}")

        # 4b: Higher rank
        log("\n--- 4b: Higher Rank (64) ---")
        self.load_model(rank=64)  # Need to reload for different rank
        baseline = self.get_baseline()

        config = ProjectionConfig(rank=64, learning_rate=base_lr)
        projector = KVToWeightProjector(self.model, config)
        cache = self.model.make_cache()
        projector.snapshot(cache, label="before")
        cache, _ = self.run_dialogue(n_turns=24)
        projector.compute_delta(cache)
        projector.project_to_lora()
        stats = projector.apply_updates()

        results = self.evaluate(baseline)
        summary = self.summarize(results)
        experiments["higher_rank"] = {"rank": 64, "summary": summary}
        log(f"  Success: {summary['success_metric']:.1%}")

        # Reset to rank 32 for future experiments
        self.load_model(rank=32)

        return {"experiments": experiments}

    # =========================================================================
    # RUN ALL
    # =========================================================================

    def run_all(self):
        """Run all experiments sequentially with shared model."""
        log("\n" + "="*80)
        log("RUNNING ALL EXPERIMENTS WITH SHARED MODEL")
        log("="*80 + "\n")

        self.load_model()

        all_results = {}

        # Experiment 1: LR Scaling (highest expected impact)
        all_results["exp1_lr_scaling"] = self.experiment_1_lr_scaling()

        # Experiment 2: Extended Dialogue
        all_results["exp2_extended_dialogue"] = self.experiment_2_extended_dialogue()

        # Experiment 3: Cumulative Rounds
        all_results["exp3_cumulative_rounds"] = self.experiment_3_cumulative_rounds()

        # Experiment 4: Delta Extraction
        all_results["exp4_delta_extraction"] = self.experiment_4_delta_extraction()

        # Save all results
        with open(self.results_dir / "all_results.json", 'w') as f:
            json.dump(all_results, f, indent=2, default=str)

        log(f"\n{'='*80}")
        log(f"ALL RESULTS SAVED: {self.results_dir / 'all_results.json'}")
        log(f"{'='*80}")

        return all_results


if __name__ == "__main__":
    runner = SharedModelRunner()
    runner.run_all()
