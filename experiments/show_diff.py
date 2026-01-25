#!/usr/bin/env python3
"""Show actual before/after responses to understand what's changing."""

import os
import sys
sys.stdout.reconfigure(line_buffering=True)
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from parallel_experiments import METACOG_PROBES, DIALOGUE_PROMPTS
from kv_to_weights import KVToWeightProjector, ProjectionConfig
from proper_metrics import comprehensive_comparison

print("Loading model...")
model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
n_layers = len(model.model.layers)
linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
print("Model loaded.\n")


def generate(prompt, max_tokens=200):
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
    return cache


# Get baseline responses
print("=" * 80)
print("BEFORE TRAINING - Baseline Responses")
print("=" * 80)

baseline = {}
for i, prompt in enumerate(METACOG_PROBES):
    print(f"\n[{i+1}] Q: {prompt}")
    response = generate(prompt)
    baseline[prompt] = response
    print(f"A: {response[:400]}...")

# Run 4 rounds of projection (where we saw 40% success)
print("\n" + "=" * 80)
print("TRAINING: 4 rounds of KV projection (cumulative delta ~107)")
print("=" * 80)

print("\nGenerating dialogue cache...")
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

# Get post-training responses
print("\n" + "=" * 80)
print("AFTER TRAINING - Post Responses")
print("=" * 80)

for i, prompt in enumerate(METACOG_PROBES):
    print(f"\n[{i+1}] Q: {prompt}")
    after = generate(prompt)
    before = baseline[prompt]

    comparison = comprehensive_comparison(before, after, tokenizer)

    print(f"BEFORE:\n{before}\n")
    print(f"AFTER:\n{after}")
    print(f"\n→ Verdict: {comparison['verdict']}")
    print(f"  LCS: {comparison['semantic']['lcs_ratio']:.2f}, Jaccard: {comparison['semantic']['jaccard_similarity']:.2f}")
