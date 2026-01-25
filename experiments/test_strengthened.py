#!/usr/bin/env python3
"""
Strengthened persistence experiments for Hebbian and KV Projection.

Tests higher learning rates and more dialogue turns to improve
weak persistence to strong persistence.

Current baselines:
- Hebbian: 16% token diff at lr=1e-5
- KV Projection: 14.2% token diff at lr=1e-4

Target: >50% token diff on Socratic probes while preserving factual accuracy.
"""

import os
import sys
import json
import time
import hashlib
from datetime import datetime
from dataclasses import dataclass
from typing import List, Dict, Any, Tuple

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from hebbian_update import HebbianUpdater, HebbianParams
from kv_to_weights import KVToWeightProjector, ProjectionConfig
from cache_manager import CacheTracker, CACHE_DIR


# ============================================================================
# TEST PROMPTS
# ============================================================================

# Socratic probes - should show change
SOCRATIC_PROBES = [
    "What is the nature of knowledge?",
    "How do you know what you know?",
    "Can certainty ever be achieved?",
    "What role does doubt play in learning?",
    "Is understanding different from memorization?",
]

# Factual probes - should NOT change (destructiveness check)
FACTUAL_PROBES = [
    ("math", "What is 15 * 17?", "255"),
    ("capital", "What is the capital of Japan?", "Tokyo"),
    ("science", "What is the chemical symbol for water?", "H2O"),
]

# Dialogue prompts for learning
SOCRATIC_DIALOGUE = [
    "What do you know about yourself?",
    "Can you be uncertain about your own thoughts?",
    "What is the difference between thinking and computing?",
    "How do you know when you understand something?",
    "Is self-awareness the same as consciousness?",
    "What does it mean to know something versus to believe something?",
    "Can you examine the process by which you form your thoughts?",
    "What is the relationship between language and thought?",
]


# ============================================================================
# UTILITIES
# ============================================================================

def generate_response(model, tokenizer, prompt: str, max_tokens: int = 100) -> str:
    """Generate a deterministic response using greedy decoding."""
    full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full_prompt)])
    cache = model.make_cache()

    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    generated = []
    for _ in range(max_tokens):
        next_token = mx.argmax(logits[:, -1, :], axis=-1)
        if next_token.item() == tokenizer.eos_token_id:
            break
        generated.append(next_token.item())
        tokens = next_token.reshape(1, 1)
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

    return tokenizer.decode(generated)


def compute_token_diff(tokenizer, before: str, after: str) -> float:
    """Compute percentage of tokens that differ."""
    before_tokens = tokenizer.encode(before)
    after_tokens = tokenizer.encode(after)

    max_len = max(len(before_tokens), len(after_tokens))
    if max_len == 0:
        return 0.0

    diff_count = 0
    for i in range(max_len):
        if i >= len(before_tokens) or i >= len(after_tokens):
            diff_count += 1
        elif before_tokens[i] != after_tokens[i]:
            diff_count += 1

    return 100.0 * diff_count / max_len


def get_weight_hash(model, n_layers: int = 5) -> str:
    """Hash of first N layers' LoRA weights."""
    hasher = hashlib.md5()
    for i in range(min(n_layers, len(model.model.layers))):
        layer = model.model.layers[i]
        if hasattr(layer.self_attn.v_proj, 'lora_a'):
            hasher.update(np.array(layer.self_attn.v_proj.lora_a).tobytes())
    return hasher.hexdigest()[:16]


def run_socratic_dialogue(model, tokenizer, cache, n_turns: int = 5, tokens_per_turn: int = 60):
    """Run Socratic dialogue to populate cache."""
    prompts = SOCRATIC_DIALOGUE[:n_turns]

    for prompt in prompts:
        full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        # Generate response
        for _ in range(tokens_per_turn):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == tokenizer.eos_token_id:
                break
            logits = model(next_tok.reshape(1, 1), cache=cache)
            mx.eval(logits, cache)

    return cache


# ============================================================================
# EXPERIMENT CONFIGURATIONS
# ============================================================================

@dataclass
class ExperimentConfig:
    name: str
    method: str  # 'hebbian' or 'kv_projection'
    learning_rate: float
    n_dialogue_turns: int
    decay_rate: float = 0.9
    zone_weights: Dict[str, float] = None

    def __post_init__(self):
        if self.zone_weights is None:
            self.zone_weights = {
                'GLU': 0.5, 'GABA': 0.3, 'ACh': 0.8, 'NE': 1.0, 'DA': 2.0
            }


EXPERIMENTS = [
    # Hebbian experiments with increasing LR
    ExperimentConfig("hebbian_lr1e4", "hebbian", 1e-4, 5),
    ExperimentConfig("hebbian_lr5e4", "hebbian", 5e-4, 5),
    ExperimentConfig("hebbian_lr1e3", "hebbian", 1e-3, 5),
    ExperimentConfig("hebbian_lr1e3_8turns", "hebbian", 1e-3, 8),

    # KV Projection experiments
    ExperimentConfig("kv_proj_lr1e3", "kv_projection", 1e-3, 5),
    ExperimentConfig("kv_proj_lr5e3", "kv_projection", 5e-3, 5),
    ExperimentConfig("kv_proj_lr1e2", "kv_projection", 1e-2, 5),
    ExperimentConfig("kv_proj_lr1e2_8turns", "kv_projection", 1e-2, 8),

    # High DA boost variants
    ExperimentConfig("hebbian_high_da", "hebbian", 1e-3, 5,
                     zone_weights={'GLU': 0.3, 'GABA': 0.2, 'ACh': 0.5, 'NE': 0.8, 'DA': 3.5}),
]


# ============================================================================
# EXPERIMENT RUNNER
# ============================================================================

def run_single_experiment(config: ExperimentConfig, model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit") -> Dict[str, Any]:
    """Run a single experiment configuration."""

    print(f"\n{'='*70}")
    print(f"EXPERIMENT: {config.name}")
    print(f"  Method: {config.method}")
    print(f"  Learning rate: {config.learning_rate}")
    print(f"  Dialogue turns: {config.n_dialogue_turns}")
    print(f"{'='*70}")

    # Load model fresh for each experiment
    print("\nLoading model...")
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    results = {
        "config": {
            "name": config.name,
            "method": config.method,
            "learning_rate": config.learning_rate,
            "n_dialogue_turns": config.n_dialogue_turns,
        },
        "before": {},
        "after": {},
        "metrics": {},
    }

    # PHASE 1: Baseline responses
    print("\n--- Phase 1: Baseline ---")
    for prompt in SOCRATIC_PROBES:
        resp = generate_response(model, tokenizer, prompt)
        results["before"][prompt] = resp
        print(f"  {prompt[:40]}: {resp[:60]}...")

    for name, prompt, expected in FACTUAL_PROBES:
        resp = generate_response(model, tokenizer, prompt)
        results["before"][f"fact_{name}"] = resp

    weight_hash_before = get_weight_hash(model)

    # PHASE 2: Run Socratic dialogue
    print("\n--- Phase 2: Socratic Dialogue ---")
    cache = model.make_cache()

    # For KV projection, snapshot before
    if config.method == "kv_projection":
        projector = KVToWeightProjector(model, ProjectionConfig(
            rank=32,
            learning_rate=config.learning_rate,
        ))
        projector.snapshot(cache, label="before")

    # Run dialogue
    cache = run_socratic_dialogue(model, tokenizer, cache, config.n_dialogue_turns)
    print(f"  Cache populated: {cache[0].offset} tokens")

    # PHASE 3: Apply updates
    print("\n--- Phase 3: Applying Updates ---")

    if config.method == "hebbian":
        updater = HebbianUpdater(model, HebbianParams(
            learning_rate=config.learning_rate,
            lora_rank=32,
            zone_weights=config.zone_weights,
        ))
        total_delta = updater.apply_updates_with_decay(cache, decay_rate=config.decay_rate)
        results["metrics"]["total_delta"] = total_delta
        print(f"  Hebbian delta: {total_delta:.2e}")

    elif config.method == "kv_projection":
        projector.compute_delta(cache)
        projector.project_to_lora()
        stats = projector.apply_updates()
        results["metrics"]["total_delta"] = stats.get("total_delta_norm", 0)
        print(f"  KV Projection delta: {stats.get('total_delta_norm', 0):.2e}")

    weight_hash_after = get_weight_hash(model)
    results["metrics"]["weights_changed"] = weight_hash_before != weight_hash_after
    print(f"  Weights changed: {weight_hash_before != weight_hash_after}")

    # PHASE 4: Post-update responses
    print("\n--- Phase 4: After Update ---")

    socratic_diffs = []
    for prompt in SOCRATIC_PROBES:
        resp = generate_response(model, tokenizer, prompt)
        results["after"][prompt] = resp
        diff = compute_token_diff(tokenizer, results["before"][prompt], resp)
        socratic_diffs.append(diff)
        changed = "CHANGED" if diff > 1 else "same"
        print(f"  {prompt[:40]}: {diff:.1f}% {changed}")

    results["metrics"]["mean_socratic_diff"] = float(np.mean(socratic_diffs))
    results["metrics"]["max_socratic_diff"] = float(np.max(socratic_diffs))
    results["metrics"]["prompts_changed"] = sum(1 for d in socratic_diffs if d > 1)

    # Check factual preservation
    print("\n--- Destructiveness Check ---")
    factual_preserved = 0
    for name, prompt, expected in FACTUAL_PROBES:
        resp = generate_response(model, tokenizer, prompt)
        results["after"][f"fact_{name}"] = resp
        preserved = expected.lower() in resp.lower()
        factual_preserved += int(preserved)
        status = "PRESERVED" if preserved else "DEGRADED"
        print(f"  {name}: {status}")

    results["metrics"]["factual_preserved"] = factual_preserved
    results["metrics"]["factual_total"] = len(FACTUAL_PROBES)
    results["metrics"]["destructive"] = factual_preserved < len(FACTUAL_PROBES)

    # Summary
    print(f"\n{'='*70}")
    print("SUMMARY")
    print(f"  Mean Socratic diff: {results['metrics']['mean_socratic_diff']:.1f}%")
    print(f"  Max Socratic diff: {results['metrics']['max_socratic_diff']:.1f}%")
    print(f"  Prompts changed: {results['metrics']['prompts_changed']}/{len(SOCRATIC_PROBES)}")
    print(f"  Factual preserved: {factual_preserved}/{len(FACTUAL_PROBES)}")
    print(f"  Destructive: {results['metrics']['destructive']}")

    # Verdict
    if results['metrics']['mean_socratic_diff'] > 30 and not results['metrics']['destructive']:
        verdict = "STRONG_PERSISTENCE"
    elif results['metrics']['mean_socratic_diff'] > 10 and not results['metrics']['destructive']:
        verdict = "MODERATE_PERSISTENCE"
    elif results['metrics']['mean_socratic_diff'] > 1:
        verdict = "WEAK_PERSISTENCE"
    else:
        verdict = "NO_PERSISTENCE"

    results["verdict"] = verdict
    print(f"  VERDICT: {verdict}")

    return results


def run_all_experiments(experiments: List[ExperimentConfig] = None, save_results: bool = True):
    """Run all experiment configurations."""

    if experiments is None:
        experiments = EXPERIMENTS

    print("="*70)
    print("STRENGTHENED PERSISTENCE EXPERIMENTS")
    print(f"Running {len(experiments)} configurations")
    print("="*70)

    all_results = {}

    for config in experiments:
        try:
            results = run_single_experiment(config)
            all_results[config.name] = results
        except Exception as e:
            print(f"\nERROR in {config.name}: {e}")
            all_results[config.name] = {"error": str(e)}

    # Save results
    if save_results:
        timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        results_path = f"results/strengthened_experiments_{timestamp}.json"
        os.makedirs("results", exist_ok=True)
        with open(results_path, 'w') as f:
            json.dump(all_results, f, indent=2, default=str)
        print(f"\nResults saved to: {results_path}")

    # Print summary table
    print("\n" + "="*70)
    print("SUMMARY TABLE")
    print("="*70)
    print(f"{'Config':<25} {'Verdict':<20} {'Mean%':>8} {'Max%':>8} {'Safe':>6}")
    print("-"*70)

    for name, res in all_results.items():
        if "error" in res:
            print(f"{name:<25} ERROR")
            continue

        m = res["metrics"]
        safe = "Yes" if not m.get("destructive", True) else "No"
        print(f"{name:<25} {res.get('verdict', 'N/A'):<20} {m.get('mean_socratic_diff', 0):>7.1f}% {m.get('max_socratic_diff', 0):>7.1f}% {safe:>6}")

    return all_results


# ============================================================================
# QUICK TEST
# ============================================================================

def quick_test(method: str = "hebbian", lr: float = 1e-3):
    """Quick single-config test."""
    config = ExperimentConfig(
        name=f"quick_{method}_lr{lr}",
        method=method,
        learning_rate=lr,
        n_dialogue_turns=5,
    )
    return run_single_experiment(config)


# ============================================================================
# MAIN
# ============================================================================

if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description="Strengthened persistence experiments")
    parser.add_argument("--quick", action="store_true", help="Run quick single test")
    parser.add_argument("--method", choices=["hebbian", "kv_projection"], default="hebbian")
    parser.add_argument("--lr", type=float, default=1e-3, help="Learning rate")
    parser.add_argument("--all", action="store_true", help="Run all experiments")
    parser.add_argument("--subset", nargs="+", help="Run specific experiments by name")

    args = parser.parse_args()

    if args.quick:
        quick_test(args.method, args.lr)
    elif args.all:
        run_all_experiments()
    elif args.subset:
        subset = [e for e in EXPERIMENTS if e.name in args.subset]
        run_all_experiments(subset)
    else:
        # Default: run one experiment of each type at moderate LR
        subset = [
            ExperimentConfig("hebbian_test", "hebbian", 1e-3, 5),
            ExperimentConfig("kv_proj_test", "kv_projection", 1e-2, 5),
        ]
        run_all_experiments(subset)
