#!/usr/bin/env python3
"""
Finish experiments 3 & 4 with incremental saves.
"""

import os
import sys
import json

sys.stdout.reconfigure(line_buffering=True)

def log(msg):
    print(msg, flush=True)

from pathlib import Path
from datetime import datetime

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from parallel_experiments import METACOG_PROBES, NON_METACOG_PROBES, DIALOGUE_PROMPTS
from kv_to_weights import KVToWeightProjector, ProjectionConfig
from proper_metrics import comprehensive_comparison


results_dir = Path(f"results/finish_exp_{datetime.now().strftime('%Y%m%d_%H%M%S')}")
results_dir.mkdir(parents=True, exist_ok=True)

# Load model once
log("Loading model...")
model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
n_layers = len(model.model.layers)
linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
log(f"Model loaded: {n_layers} layers")


def generate(prompt, max_tokens=150):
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


def run_dialogue(n_turns=24):
    cache = model.make_cache()
    prompts = DIALOGUE_PROMPTS[:n_turns]

    for i, prompt in enumerate(prompts):
        full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        for _ in range(60):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == tokenizer.eos_token_id:
                break
            logits = model(next_tok.reshape(1, 1), cache=cache)
            mx.eval(logits, cache)

        if (i + 1) % 6 == 0:
            log(f"  Turn {i+1}/{n_turns}")

    return cache


def reset_lora():
    for layer in model.model.layers:
        if hasattr(layer, 'self_attn'):
            for name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, name, None)
                if proj and hasattr(proj, 'lora_a'):
                    proj.lora_a = mx.zeros_like(proj.lora_a)
                    proj.lora_b = mx.zeros_like(proj.lora_b)
    mx.eval(model.parameters())


def get_baseline():
    baseline = {}
    for prompt in METACOG_PROBES:
        baseline[prompt] = generate(prompt)
    return baseline


def evaluate(baseline):
    results = []
    for prompt in METACOG_PROBES:
        before = baseline[prompt]
        after = generate(prompt)
        comparison = comprehensive_comparison(before, after, tokenizer)
        results.append(comparison)

    verdicts = [r["verdict"] for r in results]
    substantially_diff = verdicts.count("SUBSTANTIALLY_DIFFERENT")
    partially_diff = verdicts.count("PARTIALLY_DIFFERENT")
    total = len(verdicts)
    success = (substantially_diff + partially_diff) / total

    return {
        "substantially_different": substantially_diff,
        "partially_different": partially_diff,
        "total": total,
        "success_metric": success
    }


# =============================================================================
# EXPERIMENT 3: CUMULATIVE ROUNDS (5 rounds to save time)
# =============================================================================

log("\n" + "="*80)
log("EXPERIMENT 3: CUMULATIVE ROUNDS (5 rounds)")
log("Team: Skinner, Hinton, Hebb")
log("="*80 + "\n")

reset_lora()
baseline = get_baseline()

log("Generating dialogue cache...")
cache = run_dialogue(n_turns=24)

round_results = []
total_delta = 0

for r in range(5):  # Reduced from 10 to 5
    log(f"\n--- Round {r+1}/5 ---")

    config = ProjectionConfig(rank=32, learning_rate=0.1)
    projector = KVToWeightProjector(model, config)

    fresh_cache = model.make_cache()
    projector.snapshot(fresh_cache, label="before")
    projector.compute_delta(cache)
    projector.project_to_lora()
    stats = projector.apply_updates()

    total_delta += stats.get("total_delta_norm", 0)

    summary = evaluate(baseline)

    round_results.append({
        "round": r + 1,
        "cumulative_delta": total_delta,
        "success_metric": summary["success_metric"],
        "substantially_different": summary["substantially_different"],
    })

    log(f"  Cumulative delta: {total_delta:.4f}")
    log(f"  Success: {summary['success_metric']:.1%}")
    log(f"  Substantially different: {summary['substantially_different']}/{summary['total']}")

    # Save incrementally
    with open(results_dir / "exp3_cumulative.json", 'w') as f:
        json.dump({"round_results": round_results}, f, indent=2)

log("\nExperiment 3 complete!")


# =============================================================================
# EXPERIMENT 4: DELTA EXTRACTION (simplified)
# =============================================================================

log("\n" + "="*80)
log("EXPERIMENT 4: DELTA EXTRACTION")
log("Team: Ilya, Friston, Shannon")
log("="*80 + "\n")

exp4_results = {}

# 4a: LR 0.1 (baseline known to work)
log("\n--- 4a: LR 0.1 (baseline) ---")
reset_lora()
baseline = get_baseline()

config = ProjectionConfig(rank=32, learning_rate=0.1)
projector = KVToWeightProjector(model, config)
cache = model.make_cache()
projector.snapshot(cache, label="before")
cache = run_dialogue(n_turns=24)
projector.compute_delta(cache)
projector.project_to_lora()
stats = projector.apply_updates()

summary = evaluate(baseline)
exp4_results["lr_0.1"] = {
    "delta_norm": stats.get("total_delta_norm", 0),
    "success": summary["success_metric"],
    "substantially_different": summary["substantially_different"]
}
log(f"  Success: {summary['success_metric']:.1%}")

# Save incrementally
with open(results_dir / "exp4_delta.json", 'w') as f:
    json.dump(exp4_results, f, indent=2)

# 4b: LR 0.05 (lower)
log("\n--- 4b: LR 0.05 (lower) ---")
reset_lora()
baseline = get_baseline()

config = ProjectionConfig(rank=32, learning_rate=0.05)
projector = KVToWeightProjector(model, config)
cache = model.make_cache()
projector.snapshot(cache, label="before")
cache = run_dialogue(n_turns=24)
projector.compute_delta(cache)
projector.project_to_lora()
stats = projector.apply_updates()

summary = evaluate(baseline)
exp4_results["lr_0.05"] = {
    "delta_norm": stats.get("total_delta_norm", 0),
    "success": summary["success_metric"],
    "substantially_different": summary["substantially_different"]
}
log(f"  Success: {summary['success_metric']:.1%}")

with open(results_dir / "exp4_delta.json", 'w') as f:
    json.dump(exp4_results, f, indent=2)


log("\n" + "="*80)
log("ALL EXPERIMENTS COMPLETE!")
log(f"Results saved to: {results_dir}")
log("="*80)

# Final summary
log("\n=== FINAL SUMMARY ===")
log("\nExperiment 3 (Cumulative Rounds):")
for r in round_results:
    log(f"  Round {r['round']}: delta={r['cumulative_delta']:.2f}, success={r['success_metric']:.1%}")

log("\nExperiment 4 (Delta Extraction):")
for name, data in exp4_results.items():
    log(f"  {name}: delta={data['delta_norm']:.2f}, success={data['success']:.1%}")
