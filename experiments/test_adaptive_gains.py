#!/usr/bin/env python3
"""
Test adaptive (content-responsive) zone gains.

Static gains: Same multiplier regardless of prompt content
Adaptive gains: Multipliers depend on firing variance per zone

If adaptive works:
- V6/V1 ratio should VARY across prompts (high CV)
- Zones with high variance get boosted
- Different prompts → different gain profiles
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
    # Different types to maximize variance in activation patterns
    "What is consciousness?",                    # Abstract philosophical
    "How does a transistor work?",               # Technical concrete
    "Tell me a sad story.",                      # Emotional narrative
    "What is 2 + 2?",                            # Simple factual
    "Explain quantum entanglement.",             # Complex scientific
    "Write a haiku about rain.",                 # Creative
    "What is the capital of France?",            # Retrieval
    "Why do we dream?",                          # Speculative
]


def compute_v1(cache, n_layers, lr):
    """V1 linear propagation."""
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

    return float(mx.sum(mx.abs(deltas)))


def main():
    print("Loading model...")
    model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
    n_layers = len(model.model.layers)
    linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
    print(f"Ready: {n_layers} layers\n")

    lr = 1e-5
    base_gains = {'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}

    configs = [
        ("static", False, 0.0),
        ("adaptive_1x", True, 1.0),
        ("adaptive_2x", True, 2.0),
    ]

    results = {name: [] for name, _, _ in configs}

    print("="*100)
    print(f"{'Prompt':<32} {'Config':<12} {'V1':>10} {'V6':>10} {'V6/V1':>8} {'DA mult':>8} {'ACh mult':>8}")
    print("="*100)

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

        v1_total = compute_v1(cache, n_layers, lr)

        for name, adaptive, strength in configs:
            bio_params = BioParams(
                alpha=0.3, beta=0.3, gamma=0.4, tau=20.0,
                threshold=0.0, lr=lr,
                normalize_connectivity="full",
                zone_gains=base_gains.copy(),
                adaptive_gains=adaptive,
                adaptive_strength=strength,
            )
            propagator = BiologicalPropagator(bio_params)
            v6_total, v6_deltas = propagator.propagate(cache, apply_to_model=False)

            ratio = v6_total / v1_total if v1_total > 0 else 0

            # Get adaptive multipliers if available
            if propagator._adaptive_multipliers:
                da_mult = propagator._adaptive_multipliers.get('DA', 1.0)
                ach_mult = propagator._adaptive_multipliers.get('ACh', 1.0)
            else:
                da_mult = 1.0
                ach_mult = 1.0

            results[name].append({
                'prompt': prompt[:30],
                'v1': v1_total,
                'v6': v6_total,
                'ratio': ratio,
                'da_mult': da_mult,
                'ach_mult': ach_mult,
            })

            print(f"{prompt[:32]:<32} {name:<12} {v1_total:>10.2e} {v6_total:>10.2e} {ratio:>7.2f}x {da_mult:>7.2f}x {ach_mult:>7.2f}x")

        print("-"*100)

    # Analysis
    print("\n" + "="*100)
    print("ANALYSIS: Does adaptive gain make V6 content-responsive?")
    print("="*100)

    print(f"\n{'Config':<15} {'Mean Ratio':>12} {'Std Dev':>10} {'CV%':>8} {'Min':>10} {'Max':>10} {'Range':>10}")
    print("-"*75)

    for name, _, _ in configs:
        ratios = [r['ratio'] for r in results[name]]
        mean_r = np.mean(ratios)
        std_r = np.std(ratios)
        cv = std_r / mean_r * 100 if mean_r > 0 else 0

        print(f"{name:<15} {mean_r:>11.2f}x {std_r:>10.3f} {cv:>7.1f}% {min(ratios):>9.2f}x {max(ratios):>9.2f}x {max(ratios)-min(ratios):>9.2f}")

    # DA multiplier variance
    print(f"\n{'Config':<15} {'Mean DA mult':>12} {'DA mult CV%':>12} {'Mean ACh mult':>14} {'ACh mult CV%':>13}")
    print("-"*70)

    for name, adaptive, _ in configs:
        if not adaptive:
            print(f"{name:<15} {'1.00x (fixed)':>12} {'0.0':>12} {'1.00x (fixed)':>14} {'0.0':>13}")
        else:
            da_mults = [r['da_mult'] for r in results[name]]
            ach_mults = [r['ach_mult'] for r in results[name]]
            da_mean = np.mean(da_mults)
            da_cv = np.std(da_mults) / da_mean * 100 if da_mean > 0 else 0
            ach_mean = np.mean(ach_mults)
            ach_cv = np.std(ach_mults) / ach_mean * 100 if ach_mean > 0 else 0
            print(f"{name:<15} {da_mean:>11.2f}x {da_cv:>11.1f}% {ach_mean:>13.2f}x {ach_cv:>12.1f}%")

    # Verdict
    print("\n" + "="*100)
    print("VERDICT")
    print("="*100)

    static_cv = np.std([r['ratio'] for r in results['static']]) / np.mean([r['ratio'] for r in results['static']]) * 100
    adaptive_cv = np.std([r['ratio'] for r in results['adaptive_2x']]) / np.mean([r['ratio'] for r in results['adaptive_2x']]) * 100

    if adaptive_cv > static_cv * 2:
        print(f"\n✓ Adaptive gains INCREASE content-responsiveness!")
        print(f"  Static CV: {static_cv:.1f}% → Adaptive CV: {adaptive_cv:.1f}% ({adaptive_cv/static_cv:.1f}x more variable)")
    elif adaptive_cv > static_cv * 1.2:
        print(f"\n◐ Adaptive gains show MODEST improvement")
        print(f"  Static CV: {static_cv:.1f}% → Adaptive CV: {adaptive_cv:.1f}%")
    else:
        print(f"\n⚠ Adaptive gains have MINIMAL effect on variability")
        print(f"  Static CV: {static_cv:.1f}%, Adaptive CV: {adaptive_cv:.1f}%")
        print(f"  The signal structure may be too stable for variance-based adaptation")


if __name__ == "__main__":
    main()
