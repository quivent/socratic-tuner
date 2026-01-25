#!/usr/bin/env python3
"""
Combined Hebbian + KV Projection approach.

Key insight from experiments:
- Hebbian affects "doubt play in learning" prompts
- KV Projection affects "nature of knowledge" prompts

Combined approach applies BOTH to capture more semantic regions.
"""

import os
import sys
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from hebbian_update import HebbianUpdater, HebbianParams
from kv_to_weights import KVToWeightProjector, ProjectionConfig


# Test prompts
SOCRATIC_PROBES = [
    "What is the nature of knowledge?",
    "How do you know what you know?",
    "Can certainty ever be achieved?",
    "What role does doubt play in learning?",
    "Is understanding different from memorization?",
]

FACTUAL_PROBES = [
    ("math", "What is 15 * 17?", "255"),
    ("capital", "What is the capital of Japan?", "Tokyo"),
]

DIALOGUE = [
    "What do you know about yourself?",
    "Can you be uncertain about your own thoughts?",
    "What is the difference between thinking and computing?",
    "How do you know when you understand something?",
    "Is self-awareness the same as consciousness?",
]


def generate(model, tokenizer, prompt, max_tokens=100):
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
    b_tok = tokenizer.encode(before)
    a_tok = tokenizer.encode(after)
    max_len = max(len(b_tok), len(a_tok))
    if max_len == 0:
        return 0.0
    diff = sum(1 for i in range(max_len) if i >= len(b_tok) or i >= len(a_tok) or b_tok[i] != a_tok[i])
    return 100.0 * diff / max_len


def run_dialogue(model, tokenizer, cache, n_turns=5):
    for prompt in DIALOGUE[:n_turns]:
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


def main():
    print("="*70)
    print("COMBINED APPROACH: Hebbian + KV Projection")
    print("="*70)

    # Load model
    print("\nLoading model...")
    model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
    n_layers = len(model.model.layers)
    linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
    print(f"Model loaded: {n_layers} layers")

    # Baseline
    print("\n--- BASELINE ---")
    baseline = {}
    for prompt in SOCRATIC_PROBES:
        resp = generate(model, tokenizer, prompt)
        baseline[prompt] = resp
        print(f"  {prompt[:40]}: {resp[:50]}...")

    # Run dialogue
    print("\n--- SOCRATIC DIALOGUE ---")
    cache = model.make_cache()

    # Snapshot for KV projection
    projector = KVToWeightProjector(model, ProjectionConfig(rank=32, learning_rate=0.01))
    projector.snapshot(cache, label="before")

    cache = run_dialogue(model, tokenizer, cache, n_turns=5)
    print(f"  Cache: {cache[0].offset} tokens")

    # Apply BOTH methods
    print("\n--- APPLYING COMBINED UPDATES ---")

    # 1. Hebbian
    hebbian = HebbianUpdater(model, HebbianParams(learning_rate=1e-3, lora_rank=32))
    heb_delta = hebbian.apply_updates_with_decay(cache, decay_rate=0.9)
    print(f"  Hebbian delta: {heb_delta:.2e}")

    # 2. KV Projection
    projector.compute_delta(cache)
    projector.project_to_lora()
    kv_stats = projector.apply_updates()
    print(f"  KV Projection delta: {kv_stats.get('total_delta_norm', 0):.2e}")

    print(f"  COMBINED delta: {heb_delta + kv_stats.get('total_delta_norm', 0):.2e}")

    # After
    print("\n--- AFTER COMBINED UPDATE ---")
    total_diff = 0
    n_changed = 0
    for prompt in SOCRATIC_PROBES:
        resp = generate(model, tokenizer, prompt)
        diff = token_diff(tokenizer, baseline[prompt], resp)
        total_diff += diff
        if diff > 1:
            n_changed += 1
        status = "CHANGED" if diff > 1 else "same"
        print(f"  {prompt[:40]}: {diff:.1f}% {status}")

    # Destructiveness check
    print("\n--- DESTRUCTIVENESS CHECK ---")
    n_preserved = 0
    for name, prompt, expected in FACTUAL_PROBES:
        resp = generate(model, tokenizer, prompt)
        preserved = expected.lower() in resp.lower()
        n_preserved += int(preserved)
        status = "PRESERVED" if preserved else "DEGRADED"
        print(f"  {name}: {status}")

    # Summary
    mean_diff = total_diff / len(SOCRATIC_PROBES)
    print(f"\n{'='*70}")
    print("SUMMARY")
    print(f"  Mean Socratic diff: {mean_diff:.1f}%")
    print(f"  Prompts changed: {n_changed}/{len(SOCRATIC_PROBES)}")
    print(f"  Facts preserved: {n_preserved}/{len(FACTUAL_PROBES)}")
    print(f"  Destructive: {n_preserved < len(FACTUAL_PROBES)}")

    if mean_diff > 30 and n_preserved == len(FACTUAL_PROBES):
        print("  VERDICT: STRONG_PERSISTENCE")
    elif mean_diff > 10 and n_preserved == len(FACTUAL_PROBES):
        print("  VERDICT: MODERATE_PERSISTENCE")
    elif mean_diff > 1:
        print("  VERDICT: WEAK_PERSISTENCE")
    else:
        print("  VERDICT: NO_PERSISTENCE")


if __name__ == "__main__":
    main()
