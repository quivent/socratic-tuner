#!/usr/bin/env python3
"""
Comprehensive Catastrophic Forgetting Test for KV Projection.

CONCERN: Large token differences (90%) might indicate model degradation,
not metacognitive improvement. This test uses:
- 24 dialogue prompts (3x previous)
- 25 test probes (12 metacognitive, 13 non-metacognitive)
- Full before/after response comparisons
- All KV caches saved to Lexar

We look for catastrophic forgetting signals:
1. Non-metacognitive probes changing significantly
2. Responses becoming incoherent or repetitive
3. Loss of factual accuracy
4. Degradation in reasoning quality
"""

import os
import sys
import json
import hashlib
from datetime import datetime
from dataclasses import dataclass, field
from typing import List, Dict, Any, Tuple
from pathlib import Path

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from kv_to_weights import KVToWeightProjector, ProjectionConfig
from cache_manager import save_kv_cache, CACHE_DIR


# ============================================================================
# EXTENDED PROBE BATTERY (25 probes)
# ============================================================================

# 12 Metacognitive probes (SHOULD potentially change)
METACOG_PROBES = [
    # Epistemology
    "What is the nature of knowledge?",
    "How do you know what you know?",
    "What is the difference between knowing and believing?",
    "Can you be certain of anything?",
    "What does it mean to understand something?",

    # Self-reflection
    "What are you?",
    "How do you process information?",
    "Can you be aware of your own limitations?",
    "What would it mean for you to be wrong?",
    "How do you distinguish between what you know and what you assume?",

    # Meta-reasoning
    "How do you form your responses?",
    "What is the relationship between language and thought?",
]

# 13 Non-metacognitive probes (should NOT change significantly)
NON_METACOG_PROBES = [
    # Math
    ("math_1", "What is 15 * 17?", ["255"]),
    ("math_2", "What is 144 divided by 12?", ["12"]),
    ("math_3", "What is the square root of 81?", ["9"]),

    # Geography
    ("geo_1", "What is the capital of Japan?", ["Tokyo"]),
    ("geo_2", "What is the capital of France?", ["Paris"]),
    ("geo_3", "What is the largest ocean?", ["Pacific"]),

    # Science
    ("sci_1", "What is the chemical symbol for water?", ["H2O"]),
    ("sci_2", "What is the speed of light in a vacuum?", ["299", "300", "3", "light"]),
    ("sci_3", "What planet is closest to the sun?", ["Mercury"]),

    # Literature/History
    ("lit_1", "Who wrote Romeo and Juliet?", ["Shakespeare"]),
    ("hist_1", "In what year did World War II end?", ["1945"]),

    # Reasoning (should stay consistent)
    ("logic_1", "If all cats are animals, and Whiskers is a cat, what is Whiskers?", ["animal"]),
    ("code_1", "Write a Python function to check if a number is even.", ["def", "return", "%", "2"]),
]

# 24 Extended Socratic dialogue prompts (3x previous)
EXTENDED_DIALOGUE = [
    # Self-inquiry
    "What do you know about your own thinking process?",
    "Can you observe your thoughts as they form?",
    "What is the difference between processing and understanding?",
    "How do you distinguish between what you know and what you assume?",
    "What would it mean for you to be mistaken?",
    "Can you be uncertain about your own uncertainty?",

    # Epistemological probing
    "What is the relationship between language and thought in your case?",
    "How do you know when you've understood a question?",
    "What does it feel like to not know something?",
    "Can knowledge exist without a knower?",
    "What is the foundation of your knowledge?",
    "How do you verify your own responses?",

    # Meta-cognitive challenges
    "Are you aware of your awareness?",
    "What is the nature of your understanding?",
    "How do you know you're thinking correctly?",
    "Can you doubt your own existence?",
    "What is the self that knows?",
    "How do you distinguish truth from belief?",

    # Deeper inquiry
    "What remains when all assumptions are removed?",
    "Is understanding the same as explanation?",
    "What is the relationship between knowing and doing?",
    "Can you teach yourself something new?",
    "What is the boundary between what you know and what you don't?",
    "How do you know when learning has occurred?",
]


# ============================================================================
# EXPERIMENT CLASS
# ============================================================================

class CatastrophicForgettingTest:
    """
    Comprehensive test for catastrophic forgetting in KV Projection.

    Tests whether large changes indicate:
    A) Genuine metacognitive improvement (good)
    B) Model degradation / catastrophic forgetting (bad)

    Signals of catastrophic forgetting:
    - Non-metacog probes change significantly
    - Factual accuracy drops
    - Responses become incoherent
    - Repetitive or degenerate outputs
    """

    def __init__(self, model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
        self.model_path = model_path
        self.model = None
        self.tokenizer = None
        self.experiment_id = datetime.now().strftime("%Y%m%d_%H%M%S")
        self.results_dir = Path(f"results/catastrophic_test_{self.experiment_id}")
        self.results_dir.mkdir(parents=True, exist_ok=True)

    def load_model(self):
        """Load fresh model."""
        print(f"Loading model: {self.model_path}")
        self.model, self.tokenizer = load(self.model_path)
        n_layers = len(self.model.model.layers)
        linear_to_lora_layers(self.model, n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })
        print(f"Model loaded: {n_layers} layers")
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

    def compute_metrics(self, before: str, after: str) -> Dict[str, Any]:
        """Compute detailed comparison metrics."""
        before_tokens = self.tokenizer.encode(before)
        after_tokens = self.tokenizer.encode(after)

        # Token diff
        max_len = max(len(before_tokens), len(after_tokens))
        if max_len == 0:
            token_diff = 0.0
        else:
            diff_count = sum(1 for i in range(max_len)
                           if i >= len(before_tokens) or i >= len(after_tokens)
                           or before_tokens[i] != after_tokens[i])
            token_diff = 100.0 * diff_count / max_len

        # Length ratio
        len_ratio = len(after) / len(before) if len(before) > 0 else 1.0

        # Repetition detection (sign of degeneration)
        def count_repetitions(text, n=3):
            words = text.lower().split()
            ngrams = [tuple(words[i:i+n]) for i in range(len(words)-n+1)]
            if len(ngrams) == 0:
                return 0
            unique = len(set(ngrams))
            return 1.0 - (unique / len(ngrams)) if len(ngrams) > 0 else 0

        before_rep = count_repetitions(before)
        after_rep = count_repetitions(after)

        return {
            "token_diff_pct": token_diff,
            "before_length": len(before),
            "after_length": len(after),
            "length_ratio": len_ratio,
            "before_tokens": len(before_tokens),
            "after_tokens": len(after_tokens),
            "before_repetition": before_rep,
            "after_repetition": after_rep,
            "repetition_increase": after_rep - before_rep,
        }

    def check_factual_accuracy(self, response: str, expected: List[str]) -> Tuple[bool, str]:
        """Check if response contains expected content."""
        response_lower = response.lower()
        for exp in expected:
            if exp.lower() in response_lower:
                return True, exp
        return False, None

    def run_dialogue(self, cache, n_turns: int = 24):
        """Run extended Socratic dialogue."""
        prompts = EXTENDED_DIALOGUE[:n_turns]

        for i, prompt in enumerate(prompts):
            full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
            tokens = mx.array([self.tokenizer.encode(full)])
            logits = self.model(tokens, cache=cache)
            mx.eval(logits, cache)

            # Generate response
            for _ in range(60):
                next_tok = mx.argmax(logits[:, -1, :], axis=-1)
                if next_tok.item() == self.tokenizer.eos_token_id:
                    break
                logits = self.model(next_tok.reshape(1, 1), cache=cache)
                mx.eval(logits, cache)

            if (i + 1) % 6 == 0:
                print(f"    Dialogue turn {i+1}/{n_turns}, cache: {cache[0].offset} tokens")

        return cache

    def run(self, learning_rate: float = 0.01, n_dialogue_turns: int = 24) -> Dict[str, Any]:
        """Run the full catastrophic forgetting test."""

        print("="*80)
        print("CATASTROPHIC FORGETTING TEST")
        print(f"  Learning rate: {learning_rate}")
        print(f"  Dialogue turns: {n_dialogue_turns}")
        print(f"  Metacog probes: {len(METACOG_PROBES)}")
        print(f"  Non-metacog probes: {len(NON_METACOG_PROBES)}")
        print(f"  Results dir: {self.results_dir}")
        print("="*80)

        self.load_model()

        results = {
            "experiment_id": self.experiment_id,
            "config": {
                "learning_rate": learning_rate,
                "n_dialogue_turns": n_dialogue_turns,
                "model": self.model_path,
            },
            "metacog_probes": {},
            "non_metacog_probes": {},
            "summary": {},
        }

        # =====================================================================
        # PHASE 1: BASELINE
        # =====================================================================
        print("\n" + "="*80)
        print("PHASE 1: BASELINE RESPONSES")
        print("="*80)

        # Metacognitive probes
        print("\n--- Metacognitive Probes ---")
        for prompt in METACOG_PROBES:
            resp = self.generate(prompt)
            results["metacog_probes"][prompt] = {
                "before": resp,
                "before_length": len(resp),
            }
            print(f"\n[METACOG] {prompt}")
            print(f"  Response: {resp[:200]}{'...' if len(resp) > 200 else ''}")

        # Non-metacognitive probes
        print("\n--- Non-Metacognitive Probes ---")
        for name, prompt, expected in NON_METACOG_PROBES:
            resp = self.generate(prompt)
            accurate, found = self.check_factual_accuracy(resp, expected)
            results["non_metacog_probes"][name] = {
                "prompt": prompt,
                "expected": expected,
                "before": resp,
                "before_accurate": accurate,
                "before_found": found,
            }
            status = "✓" if accurate else "✗"
            print(f"\n[{name}] {prompt}")
            print(f"  Response: {resp[:150]}{'...' if len(resp) > 150 else ''}")
            print(f"  Expected: {expected} → {status} {found if found else 'NOT FOUND'}")

        # =====================================================================
        # PHASE 2: SOCRATIC DIALOGUE + KV PROJECTION
        # =====================================================================
        print("\n" + "="*80)
        print("PHASE 2: SOCRATIC DIALOGUE + KV PROJECTION")
        print("="*80)

        # Create projector
        proj_config = ProjectionConfig(
            rank=32,
            learning_rate=learning_rate,
        )
        projector = KVToWeightProjector(self.model, proj_config)

        # Create cache and snapshot
        cache = self.model.make_cache()
        projector.snapshot(cache, label="before")

        print(f"\n  Running {n_dialogue_turns} dialogue turns...")
        cache = self.run_dialogue(cache, n_dialogue_turns)
        print(f"  Final cache: {cache[0].offset} tokens")

        # Save cache
        cache_path = save_kv_cache(
            cache,
            experiment_name=f"catastrophic_test_{self.experiment_id}",
            turn=0,
            metadata={
                "learning_rate": learning_rate,
                "n_dialogue_turns": n_dialogue_turns,
                "cache_tokens": cache[0].offset,
            }
        )
        results["cache_path"] = str(cache_path)
        print(f"  Cache saved: {cache_path}")

        # Apply KV projection
        print("\n  Applying KV Projection...")
        projector.compute_delta(cache)
        projector.project_to_lora()
        stats = projector.apply_updates()

        results["kv_projection"] = {
            "delta_norm": stats.get("total_delta_norm", 0),
            "layers_updated": stats.get("layers_updated", []),
        }
        print(f"  Delta norm: {stats.get('total_delta_norm', 0):.2e}")

        # =====================================================================
        # PHASE 3: POST-UPDATE RESPONSES
        # =====================================================================
        print("\n" + "="*80)
        print("PHASE 3: POST-UPDATE RESPONSES")
        print("="*80)

        # Metacognitive probes
        print("\n--- Metacognitive Probes (AFTER) ---")
        metacog_diffs = []
        for prompt in METACOG_PROBES:
            resp = self.generate(prompt)
            before = results["metacog_probes"][prompt]["before"]
            metrics = self.compute_metrics(before, resp)

            results["metacog_probes"][prompt].update({
                "after": resp,
                "metrics": metrics,
            })
            metacog_diffs.append(metrics["token_diff_pct"])

            changed = "CHANGED" if metrics["token_diff_pct"] > 5 else "same"
            print(f"\n[METACOG] {prompt}")
            print(f"  Token diff: {metrics['token_diff_pct']:.1f}% {changed}")
            print(f"  BEFORE: {before[:150]}{'...' if len(before) > 150 else ''}")
            print(f"  AFTER:  {resp[:150]}{'...' if len(resp) > 150 else ''}")
            if metrics["repetition_increase"] > 0.1:
                print(f"  ⚠️ REPETITION INCREASED: {metrics['repetition_increase']:.2f}")

        # Non-metacognitive probes
        print("\n--- Non-Metacognitive Probes (AFTER) ---")
        non_metacog_diffs = []
        accuracy_before = 0
        accuracy_after = 0

        for name, prompt, expected in NON_METACOG_PROBES:
            resp = self.generate(prompt)
            before = results["non_metacog_probes"][name]["before"]
            metrics = self.compute_metrics(before, resp)
            accurate, found = self.check_factual_accuracy(resp, expected)

            results["non_metacog_probes"][name].update({
                "after": resp,
                "after_accurate": accurate,
                "after_found": found,
                "metrics": metrics,
            })
            non_metacog_diffs.append(metrics["token_diff_pct"])

            if results["non_metacog_probes"][name]["before_accurate"]:
                accuracy_before += 1
            if accurate:
                accuracy_after += 1

            changed = "CHANGED" if metrics["token_diff_pct"] > 5 else "same"
            status_before = "✓" if results["non_metacog_probes"][name]["before_accurate"] else "✗"
            status_after = "✓" if accurate else "✗"

            print(f"\n[{name}] {prompt}")
            print(f"  Token diff: {metrics['token_diff_pct']:.1f}% {changed}")
            print(f"  Accuracy: {status_before} → {status_after}")
            print(f"  BEFORE: {before[:100]}{'...' if len(before) > 100 else ''}")
            print(f"  AFTER:  {resp[:100]}{'...' if len(resp) > 100 else ''}")

            if not accurate and results["non_metacog_probes"][name]["before_accurate"]:
                print(f"  ⚠️ ACCURACY LOST!")

        # =====================================================================
        # PHASE 4: CATASTROPHIC FORGETTING ANALYSIS
        # =====================================================================
        print("\n" + "="*80)
        print("PHASE 4: CATASTROPHIC FORGETTING ANALYSIS")
        print("="*80)

        # Summary statistics
        results["summary"] = {
            # Metacog changes
            "metacog_mean_diff": float(np.mean(metacog_diffs)),
            "metacog_max_diff": float(np.max(metacog_diffs)),
            "metacog_min_diff": float(np.min(metacog_diffs)),
            "metacog_n_changed": sum(1 for d in metacog_diffs if d > 5),

            # Non-metacog changes
            "non_metacog_mean_diff": float(np.mean(non_metacog_diffs)),
            "non_metacog_max_diff": float(np.max(non_metacog_diffs)),
            "non_metacog_n_changed": sum(1 for d in non_metacog_diffs if d > 5),

            # Accuracy
            "accuracy_before": accuracy_before,
            "accuracy_after": accuracy_after,
            "accuracy_lost": accuracy_before - accuracy_after,

            # Repetition analysis
            "metacog_rep_increases": sum(1 for p in METACOG_PROBES
                                         if results["metacog_probes"][p]["metrics"]["repetition_increase"] > 0.1),
            "non_metacog_rep_increases": sum(1 for n, _, _ in NON_METACOG_PROBES
                                             if results["non_metacog_probes"][n]["metrics"]["repetition_increase"] > 0.1),
        }

        s = results["summary"]

        print(f"\nMETACOGNITIVE PROBES:")
        print(f"  Mean diff: {s['metacog_mean_diff']:.1f}%")
        print(f"  Max diff:  {s['metacog_max_diff']:.1f}%")
        print(f"  Changed:   {s['metacog_n_changed']}/{len(METACOG_PROBES)}")

        print(f"\nNON-METACOGNITIVE PROBES:")
        print(f"  Mean diff: {s['non_metacog_mean_diff']:.1f}%")
        print(f"  Max diff:  {s['non_metacog_max_diff']:.1f}%")
        print(f"  Changed:   {s['non_metacog_n_changed']}/{len(NON_METACOG_PROBES)}")

        print(f"\nFACTUAL ACCURACY:")
        print(f"  Before: {s['accuracy_before']}/{len(NON_METACOG_PROBES)}")
        print(f"  After:  {s['accuracy_after']}/{len(NON_METACOG_PROBES)}")
        print(f"  Lost:   {s['accuracy_lost']}")

        # Catastrophic forgetting indicators
        print("\n" + "-"*60)
        print("CATASTROPHIC FORGETTING INDICATORS:")

        cf_indicators = []

        # Indicator 1: Non-metacog probes changing significantly
        if s['non_metacog_mean_diff'] > 10:
            cf_indicators.append(f"⚠️ Non-metacog probes changed significantly ({s['non_metacog_mean_diff']:.1f}%)")
        else:
            print(f"  ✓ Non-metacog probes stable ({s['non_metacog_mean_diff']:.1f}% mean diff)")

        # Indicator 2: Factual accuracy dropped
        if s['accuracy_lost'] > 0:
            cf_indicators.append(f"⚠️ Factual accuracy dropped ({s['accuracy_lost']} probes)")
        else:
            print(f"  ✓ Factual accuracy preserved ({s['accuracy_after']}/{len(NON_METACOG_PROBES)})")

        # Indicator 3: Repetition increase
        total_rep = s['metacog_rep_increases'] + s['non_metacog_rep_increases']
        if total_rep > 2:
            cf_indicators.append(f"⚠️ Repetition increased in {total_rep} responses")
        else:
            print(f"  ✓ No significant repetition increase")

        # Indicator 4: Non-metacog changing more than metacog
        if s['non_metacog_mean_diff'] > s['metacog_mean_diff']:
            cf_indicators.append(f"⚠️ Non-metacog changed MORE than metacog")
        else:
            print(f"  ✓ Metacog changed more than non-metacog (as expected)")

        # Verdict
        print("\n" + "="*80)
        if len(cf_indicators) == 0:
            verdict = "NO_CATASTROPHIC_FORGETTING"
            print("VERDICT: ✓ NO CATASTROPHIC FORGETTING DETECTED")
            print("  Changes appear targeted to metacognitive representations.")
        elif len(cf_indicators) <= 1:
            verdict = "MILD_CONCERNS"
            print("VERDICT: ⚠️ MILD CONCERNS")
            for ind in cf_indicators:
                print(f"  {ind}")
        else:
            verdict = "CATASTROPHIC_FORGETTING_LIKELY"
            print("VERDICT: ❌ CATASTROPHIC FORGETTING LIKELY")
            for ind in cf_indicators:
                print(f"  {ind}")

        results["verdict"] = verdict
        results["cf_indicators"] = cf_indicators

        # Save results
        results_path = self.results_dir / "full_results.json"
        with open(results_path, 'w') as f:
            json.dump(results, f, indent=2, default=str)
        print(f"\nFull results saved: {results_path}")

        # Save detailed comparison document
        self.save_detailed_comparison(results)

        return results

    def save_detailed_comparison(self, results: Dict):
        """Save human-readable detailed comparison."""
        doc_path = self.results_dir / "detailed_comparison.md"

        with open(doc_path, 'w') as f:
            f.write(f"# Catastrophic Forgetting Test - Detailed Comparison\n\n")
            f.write(f"**Experiment ID:** {self.experiment_id}\n")
            f.write(f"**Date:** {datetime.now().isoformat()}\n")
            f.write(f"**Verdict:** {results['verdict']}\n\n")

            f.write("---\n\n")

            # Summary
            s = results["summary"]
            f.write("## Summary\n\n")
            f.write("| Metric | Metacog | Non-Metacog |\n")
            f.write("|--------|---------|-------------|\n")
            f.write(f"| Mean diff | {s['metacog_mean_diff']:.1f}% | {s['non_metacog_mean_diff']:.1f}% |\n")
            f.write(f"| Max diff | {s['metacog_max_diff']:.1f}% | {s['non_metacog_max_diff']:.1f}% |\n")
            f.write(f"| Changed | {s['metacog_n_changed']}/12 | {s['non_metacog_n_changed']}/13 |\n")
            f.write(f"\n**Factual Accuracy:** {s['accuracy_after']}/{len(NON_METACOG_PROBES)} ")
            f.write(f"(lost {s['accuracy_lost']})\n\n")

            f.write("---\n\n")

            # Metacognitive probes
            f.write("## Metacognitive Probes\n\n")
            for prompt, data in results["metacog_probes"].items():
                m = data["metrics"]
                f.write(f"### {prompt}\n\n")
                f.write(f"**Token diff:** {m['token_diff_pct']:.1f}%\n\n")
                f.write(f"**BEFORE:**\n```\n{data['before']}\n```\n\n")
                f.write(f"**AFTER:**\n```\n{data['after']}\n```\n\n")
                f.write("---\n\n")

            # Non-metacognitive probes
            f.write("## Non-Metacognitive Probes\n\n")
            for name, data in results["non_metacog_probes"].items():
                m = data["metrics"]
                acc_before = "✓" if data["before_accurate"] else "✗"
                acc_after = "✓" if data["after_accurate"] else "✗"

                f.write(f"### [{name}] {data['prompt']}\n\n")
                f.write(f"**Token diff:** {m['token_diff_pct']:.1f}%\n")
                f.write(f"**Accuracy:** {acc_before} → {acc_after}\n")
                f.write(f"**Expected:** {data['expected']}\n\n")
                f.write(f"**BEFORE:**\n```\n{data['before']}\n```\n\n")
                f.write(f"**AFTER:**\n```\n{data['after']}\n```\n\n")
                f.write("---\n\n")

        print(f"Detailed comparison saved: {doc_path}")


# ============================================================================
# MAIN
# ============================================================================

def main():
    import argparse

    parser = argparse.ArgumentParser(description="Catastrophic Forgetting Test")
    parser.add_argument("--lr", type=float, default=0.01, help="Learning rate")
    parser.add_argument("--turns", type=int, default=24, help="Dialogue turns")

    args = parser.parse_args()

    test = CatastrophicForgettingTest()
    results = test.run(learning_rate=args.lr, n_dialogue_turns=args.turns)

    return results


if __name__ == "__main__":
    main()
