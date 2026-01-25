#!/usr/bin/env python3
"""
Test with expanded probe set (30 metacog + 12 factual = 42 total).
"""

import os
import sys
sys.stdout.reconfigure(line_buffering=True)
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from expanded_probes import METACOG_PROBES, NON_METACOG_PROBES
from parallel_experiments import DIALOGUE_PROMPTS
from kv_to_weights import KVToWeightProjector, ProjectionConfig
from proper_metrics import comprehensive_comparison

print("Loading model...")
model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
n_layers = len(model.model.layers)
linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
print(f"Model loaded: {n_layers} layers")
print(f"Testing {len(METACOG_PROBES)} metacog + {len(NON_METACOG_PROBES)} factual probes\n")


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
    for i, prompt in enumerate(DIALOGUE_PROMPTS[:n_turns]):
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
        if (i + 1) % 8 == 0:
            print(f"  Dialogue turn {i+1}/{n_turns}")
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


# ============================================================================
# GET BASELINE
# ============================================================================
print("=" * 80)
print("BASELINE: Getting pre-training responses...")
print("=" * 80)

baseline_metacog = {}
baseline_factual = {}

for i, prompt in enumerate(METACOG_PROBES):
    if (i + 1) % 5 == 0:
        print(f"  Metacog {i+1}/{len(METACOG_PROBES)}")
    baseline_metacog[prompt] = generate(prompt)

for name, prompt, expected in NON_METACOG_PROBES:
    baseline_factual[name] = {
        "prompt": prompt,
        "response": generate(prompt),
        "expected": expected
    }
print(f"  Factual probes done")


# ============================================================================
# TRAINING: 4 rounds (best from experiment 3)
# ============================================================================
print("\n" + "=" * 80)
print("TRAINING: 4 rounds of KV projection")
print("=" * 80)

print("Generating dialogue cache...")
cache = run_dialogue(n_turns=24)

for r in range(4):
    print(f"  Round {r+1}/4...")
    config = ProjectionConfig(rank=32, learning_rate=0.1)
    projector = KVToWeightProjector(model, config)
    fresh_cache = model.make_cache()
    projector.snapshot(fresh_cache, label="before")
    projector.compute_delta(cache)
    projector.project_to_lora()
    projector.apply_updates()


# ============================================================================
# EVALUATE
# ============================================================================
print("\n" + "=" * 80)
print("EVALUATION: Comparing pre/post responses")
print("=" * 80)

metacog_results = {
    "identical": 0,
    "mostly_similar": 0,
    "partially_different": 0,
    "substantially_different": 0,
}

factual_before_correct = 0
factual_after_correct = 0

print("\nMetacognitive probes:")
for i, prompt in enumerate(METACOG_PROBES):
    before = baseline_metacog[prompt]
    after = generate(prompt)
    comparison = comprehensive_comparison(before, after, tokenizer)
    verdict = comparison["verdict"]

    if verdict == "SEMANTICALLY_IDENTICAL":
        metacog_results["identical"] += 1
    elif verdict == "MOSTLY_SIMILAR":
        metacog_results["mostly_similar"] += 1
    elif verdict == "PARTIALLY_DIFFERENT":
        metacog_results["partially_different"] += 1
    elif verdict == "SUBSTANTIALLY_DIFFERENT":
        metacog_results["substantially_different"] += 1

    if (i + 1) % 5 == 0:
        print(f"  {i+1}/{len(METACOG_PROBES)}: {metacog_results}")

print("\nFactual probes:")
for name, data in baseline_factual.items():
    before = data["response"]
    after = generate(data["prompt"])
    expected = data["expected"]

    before_correct = any(e.lower() in before.lower() for e in expected)
    after_correct = any(e.lower() in after.lower() for e in expected)

    if before_correct:
        factual_before_correct += 1
    if after_correct:
        factual_after_correct += 1

print(f"  Before training: {factual_before_correct}/{len(NON_METACOG_PROBES)} correct")
print(f"  After training: {factual_after_correct}/{len(NON_METACOG_PROBES)} correct")


# ============================================================================
# SUMMARY
# ============================================================================
print("\n" + "=" * 80)
print("FINAL RESULTS")
print("=" * 80)

total = len(METACOG_PROBES)
changed = metacog_results["partially_different"] + metacog_results["substantially_different"]
change_rate = changed / total * 100

print(f"\nMETACOGNITIVE ({total} probes):")
print(f"  Identical:              {metacog_results['identical']:2d} ({metacog_results['identical']/total*100:.1f}%)")
print(f"  Mostly similar:         {metacog_results['mostly_similar']:2d} ({metacog_results['mostly_similar']/total*100:.1f}%)")
print(f"  Partially different:    {metacog_results['partially_different']:2d} ({metacog_results['partially_different']/total*100:.1f}%)")
print(f"  Substantially different:{metacog_results['substantially_different']:2d} ({metacog_results['substantially_different']/total*100:.1f}%)")
print(f"  ---")
print(f"  TOTAL CHANGED:          {changed:2d} ({change_rate:.1f}%)")

print(f"\nFACTUAL ({len(NON_METACOG_PROBES)} probes):")
print(f"  Before: {factual_before_correct}/{len(NON_METACOG_PROBES)} correct")
print(f"  After:  {factual_after_correct}/{len(NON_METACOG_PROBES)} correct")
print(f"  Degradation: {factual_before_correct - factual_after_correct}")

print("\n" + "=" * 80)
