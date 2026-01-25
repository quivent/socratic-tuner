#!/usr/bin/env python3
"""
Compare normalization modes for biological propagation.

Modes:
  - "full": Row-normalize entire matrix (current default, fixed 8x amplifier)
  - "none": No normalization (connectivity magnitude affects learning)
  - "zone": Normalize within zones only (hybrid approach)

Key questions:
1. Does removing normalization make V6/V1 ratio content-responsive?
2. How does magnitude/stability change?
3. Is zone distribution preserved?
"""

import os
import sys
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from bio_propagate import BiologicalPropagator, BioParams

PROMPTS = [
    "What is consciousness?",
    "How does a transistor work?",
    "Tell me a sad story.",
    "Prove that sqrt(2) is irrational.",
    "What is the capital of France?",
]

MODES = ["full", "none", "zone"]


def compute_v1(cache, n_layers, lr):
    """V1 linear propagation for comparison."""
    kvs = []
    for lc in cache:
        if lc.offset == 0:
            kvs.append(mx.zeros(128))
        else:
            v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
            norm = mx.linalg.norm(v)
            kvs.append(v / norm if norm > 0 else v)

    fire = mx.zeros(n_layers)
    for i, lc in enumerate(cache):
        if lc.offset > 0:
            v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
            fire[i] = mx.mean(mx.abs(v))
    mx.eval(fire)

    kv_stack = mx.stack(kvs)
    sim = kv_stack @ kv_stack.T
    deltas = sim @ fire * lr
    mx.eval(deltas)

    return float(mx.sum(mx.abs(deltas))), deltas


def main():
    print("Loading model...")
    model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
    n_layers = len(model.model.layers)
    linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
    print(f"Ready: {n_layers} layers\n")

    lr = 1e-5
    results = {mode: [] for mode in MODES}

    print("="*90)
    print(f"{'Prompt':<35} {'Mode':<6} {'V1 Total':>12} {'V6 Total':>12} {'V6/V1':>8} {'DA/GLU':>8}")
    print("="*90)

    for prompt in PROMPTS:
        # Fresh cache
        cache = model.make_cache()
        formatted = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(formatted)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        # Generate tokens
        for _ in range(50):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

        # V1 baseline (computed once per prompt)
        v1_total, v1_deltas = compute_v1(cache, n_layers, lr)

        for mode in MODES:
            # V6 with different normalization
            bio_params = BioParams(
                alpha=0.3, beta=0.3, gamma=0.4, tau=20.0,
                threshold=0.0, lr=lr,
                normalize_connectivity=mode,
                zone_gains={'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}
            )
            propagator = BiologicalPropagator(bio_params)
            propagator._cached_connectivity = None  # Force recompute
            v6_total, v6_deltas = propagator.propagate(cache, apply_to_model=False)

            v6_np = np.array(v6_deltas)
            v6_da = float(np.abs(v6_np[70:80]).sum())
            v6_glu = float(np.abs(v6_np[0:10]).sum())
            da_glu = v6_da / v6_glu if v6_glu > 0 else 0

            ratio = v6_total / v1_total if v1_total > 0 else 0

            results[mode].append({
                'prompt': prompt[:30],
                'v1_total': v1_total,
                'v6_total': v6_total,
                'ratio': ratio,
                'da_glu': da_glu,
            })

            print(f"{prompt[:35]:<35} {mode:<6} {v1_total:>12.2e} {v6_total:>12.2e} {ratio:>7.2f}x {da_glu:>7.2f}x")

        print("-"*90)

    # Summary analysis
    print("\n" + "="*90)
    print("SUMMARY BY NORMALIZATION MODE")
    print("="*90)

    print(f"\n{'Mode':<8} {'Mean Ratio':>12} {'Std Dev':>10} {'CV%':>8} {'Mean Delta':>14} {'Mean DA/GLU':>12}")
    print("-"*70)

    for mode in MODES:
        ratios = [r['ratio'] for r in results[mode]]
        deltas = [r['v6_total'] for r in results[mode]]
        da_glus = [r['da_glu'] for r in results[mode]]

        mean_ratio = np.mean(ratios)
        std_ratio = np.std(ratios)
        cv = std_ratio / mean_ratio * 100 if mean_ratio > 0 else 0
        mean_delta = np.mean(deltas)
        mean_da_glu = np.mean(da_glus)

        print(f"{mode:<8} {mean_ratio:>11.2f}x {std_ratio:>10.3f} {cv:>7.1f}% {mean_delta:>14.2e} {mean_da_glu:>11.2f}x")

    print("\n" + "="*90)
    print("INTERPRETATION")
    print("="*90)

    full_cv = np.std([r['ratio'] for r in results['full']]) / np.mean([r['ratio'] for r in results['full']]) * 100
    none_cv = np.std([r['ratio'] for r in results['none']]) / np.mean([r['ratio'] for r in results['none']]) * 100
    zone_cv = np.std([r['ratio'] for r in results['zone']]) / np.mean([r['ratio'] for r in results['zone']]) * 100

    print(f"\nVariance Analysis (CV = coefficient of variation):")
    print(f"  full: {full_cv:.1f}% CV → {'FIXED amplifier' if full_cv < 5 else 'DYNAMIC response'}")
    print(f"  none: {none_cv:.1f}% CV → {'FIXED amplifier' if none_cv < 5 else 'DYNAMIC response'}")
    print(f"  zone: {zone_cv:.1f}% CV → {'FIXED amplifier' if zone_cv < 5 else 'DYNAMIC response'}")

    print(f"\nMagnitude Analysis:")
    full_mag = np.mean([r['v6_total'] for r in results['full']])
    none_mag = np.mean([r['v6_total'] for r in results['none']])
    zone_mag = np.mean([r['v6_total'] for r in results['zone']])
    print(f"  full: {full_mag:.2e} (baseline)")
    print(f"  none: {none_mag:.2e} ({none_mag/full_mag:.1f}x vs full)")
    print(f"  zone: {zone_mag:.2e} ({zone_mag/full_mag:.1f}x vs full)")

    print(f"\nZone Targeting (DA/GLU ratio):")
    full_da = np.mean([r['da_glu'] for r in results['full']])
    none_da = np.mean([r['da_glu'] for r in results['none']])
    zone_da = np.mean([r['da_glu'] for r in results['zone']])
    print(f"  full: {full_da:.2f}x DA/GLU")
    print(f"  none: {none_da:.2f}x DA/GLU")
    print(f"  zone: {zone_da:.2f}x DA/GLU")

    # Recommendation
    print(f"\n{'='*90}")
    print("RECOMMENDATION")
    print("="*90)

    if none_cv > 10 and none_da > 3:
        print("✓ 'none' mode: Content-responsive AND maintains DA targeting")
        print("  → Use for dynamic biological modulation")
    elif zone_cv > 5 and zone_da > 4:
        print("✓ 'zone' mode: Moderate responsiveness with better DA targeting")
        print("  → Use for balanced approach")
    else:
        print("⚠ Consider tuning zone gains or connectivity weights")
        print("  Current settings may not achieve desired dynamics")


if __name__ == "__main__":
    main()
