#!/usr/bin/env python3
"""
Test whether V6/V1 ratio is constant across different prompts.

If ratio is always ~7.84x → biological machinery is a fixed amplifier
If ratio varies significantly → biological structure responds to content
"""

import os
import sys
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

from bio_propagate import BiologicalPropagator, BioParams

# Diverse prompts to test
PROMPTS = [
    # Abstract/philosophical
    "What is consciousness?",
    "Define truth.",

    # Technical/concrete
    "How does a transistor work?",
    "Explain TCP/IP.",

    # Emotional/narrative
    "Tell me a sad story.",
    "What does love feel like?",

    # Mathematical
    "Prove that sqrt(2) is irrational.",
    "What is the derivative of sin(x)?",

    # Factual
    "What is the capital of France?",
    "How many planets are in the solar system?",
]


def main():
    print("Loading model...")
    model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
    n_layers = len(model.model.layers)
    linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
    print(f"Ready: {n_layers} layers\n")

    lr = 1e-5
    results = []

    for prompt in PROMPTS:
        # Fresh cache for each prompt
        cache = model.make_cache()

        # Process prompt
        formatted = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(formatted)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        # Generate a few tokens to populate cache
        for _ in range(50):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

        # V1: Linear propagation
        kvs = []
        for lc in cache:
            if lc.offset == 0:
                kvs.append(mx.zeros(128))
            else:
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                norm = mx.linalg.norm(v)
                kvs.append(v / norm if norm > 0 else v)

        fire_v1 = mx.zeros(n_layers)
        for i, lc in enumerate(cache):
            if lc.offset > 0:
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                fire_v1[i] = mx.mean(mx.abs(v))
        mx.eval(fire_v1)

        kv_stack = mx.stack(kvs)
        sim = kv_stack @ kv_stack.T
        v1_deltas = sim @ fire_v1 * lr
        mx.eval(v1_deltas)
        v1_total = float(mx.sum(mx.abs(v1_deltas)))

        # V6: Biological propagation
        bio_params = BioParams(
            alpha=0.3, beta=0.3, gamma=0.4, tau=20.0,
            threshold=0.0, lr=lr,
            zone_gains={'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}
        )
        propagator = BiologicalPropagator(bio_params)
        v6_total, v6_deltas = propagator.propagate(cache, apply_to_model=False)

        ratio = v6_total / v1_total if v1_total > 0 else 0

        # Zone analysis
        v1_da = float(mx.sum(mx.abs(v1_deltas[70:80])))
        v1_glu = float(mx.sum(mx.abs(v1_deltas[0:10])))
        v6_np = np.array(v6_deltas)
        v6_da = float(np.abs(v6_np[70:80]).sum())
        v6_glu = float(np.abs(v6_np[0:10]).sum())

        v1_da_glu = v1_da / v1_glu if v1_glu > 0 else 0
        v6_da_glu = v6_da / v6_glu if v6_glu > 0 else 0

        results.append({
            'prompt': prompt[:40],
            'v1_total': v1_total,
            'v6_total': v6_total,
            'ratio': ratio,
            'v1_da_glu': v1_da_glu,
            'v6_da_glu': v6_da_glu,
        })

        print(f"{prompt[:40]:<42} V6/V1={ratio:.2f}x  DA/GLU: {v1_da_glu:.2f}→{v6_da_glu:.2f}")

    # Analysis
    ratios = [r['ratio'] for r in results]
    print(f"\n{'='*70}")
    print("RATIO ANALYSIS")
    print(f"{'='*70}")
    print(f"Mean ratio:   {np.mean(ratios):.3f}x")
    print(f"Std dev:      {np.std(ratios):.3f}")
    print(f"Min:          {np.min(ratios):.3f}x")
    print(f"Max:          {np.max(ratios):.3f}x")
    print(f"Range:        {np.max(ratios) - np.min(ratios):.3f}")
    print(f"CV (std/mean): {np.std(ratios)/np.mean(ratios)*100:.1f}%")

    if np.std(ratios) / np.mean(ratios) < 0.05:
        print("\n⚠️  CONCLUSION: Ratio is nearly constant (<5% CV)")
        print("   The biological machinery acts as a FIXED AMPLIFIER.")
        print("   V6 ≈ 7.84 × V1 regardless of content.")
    else:
        print("\n✓  CONCLUSION: Ratio varies significantly (>5% CV)")
        print("   The biological structure RESPONDS TO CONTENT.")


if __name__ == "__main__":
    main()
