#!/usr/bin/env python3
"""
Quick signal pattern validation.

Run a few turns, show zone signals, confirm DA concentration pattern.
No saving, no config sweeps - just validate the architecture works.

Usage:
    python3 validate_signals.py
    python3 validate_signals.py "Custom prompt here"
"""

import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers


def main():
    prompt = sys.argv[1] if len(sys.argv) > 1 else "What is the relationship between entropy and information?"

    print("Loading model...")
    t0 = time.time()
    model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
    n_layers = len(model.model.layers)

    linear_to_lora_layers(model, n_layers, {"rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0})
    cache = model.make_cache()
    print(f"Ready: {n_layers} layers ({time.time()-t0:.1f}s)\n")

    # Run prompt
    formatted = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(formatted)])

    print(f"User: {prompt}\n")
    print("Generating...", end="", flush=True)

    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    generated = []
    for _ in range(256):
        next_token = mx.argmax(logits[:, -1, :], axis=-1)
        token_id = next_token.item()
        if token_id == tokenizer.eos_token_id:
            break
        generated.append(token_id)
        tokens = next_token.reshape(1, 1)
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

    response = tokenizer.decode(generated)
    print(f"\rAssistant: {response[:500]}...\n" if len(response) > 500 else f"\rAssistant: {response}\n")

    # Extract zone signals
    zones = {
        'GLU':  (range(0, 10),  "Encoding"),
        'GABA': (range(10, 20), "Inhibition"),
        'ACh':  (range(20, 50), "Attention"),
        'NE':   (range(50, 70), "Amplification"),
        'DA':   (range(70, 80), "Reward/Identity")
    }

    print("=" * 60)
    print("ZONE SIGNALS (V8 Mapping)")
    print("=" * 60)

    glu_mean = 0
    for name, (layer_range, desc) in zones.items():
        vals = []
        for i in layer_range:
            if i < len(cache):
                v = cache[i].values
                val = float(mx.abs(v).mean())
                if not (np.isnan(val) or np.isinf(val)):
                    vals.append(val)

        if not vals:
            mean_val = 0.0
            max_val = 0.0
            min_val = 0.0
        else:
            mean_val = sum(vals) / len(vals)
            max_val = max(vals)
            min_val = min(vals)

        if name == 'GLU':
            glu_mean = mean_val if mean_val > 0 else 1e-10

        ratio = mean_val / glu_mean if glu_mean > 0 else 0
        if np.isnan(ratio) or np.isinf(ratio):
            ratio = 0
        bar_len = min(int(ratio * 10), 50)
        bar = "█" * bar_len

        print(f"{name:5} (L{min(layer_range)+1:02d}-{max(layer_range)+1:02d}) {desc:15} mean={mean_val:.4f} {bar} {ratio:.1f}x")

    print("=" * 60)

    # Compute wave propagation (dry run)
    print("\nWAVE PROPAGATION (lr=1e-6)")
    print("-" * 60)

    # Firing
    fire = mx.zeros(n_layers)
    for i, lc in enumerate(cache):
        if lc.offset > 0:
            v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
            fire[i] = mx.mean(mx.abs(v))
    mx.eval(fire)

    # Similarity
    kvs = []
    for lc in cache:
        if lc.offset == 0:
            kvs.append(mx.zeros(128))
        else:
            v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
            norm = mx.linalg.norm(v)
            kvs.append(v / norm if norm > 0 else v)

    kv_stack = mx.stack(kvs)
    sim = kv_stack @ kv_stack.T
    deltas = sim @ fire * 1e-6
    mx.eval(deltas)

    deltas_np = np.array(deltas)

    # Zone delta analysis
    total = float(np.abs(deltas_np).sum())
    print(f"Total delta: {total:.2e}\n")

    for name, (layer_range, desc) in zones.items():
        zone_delta = float(np.abs(deltas_np[list(layer_range)]).sum())
        pct = zone_delta / total * 100 if total > 0 else 0
        bar = "█" * int(pct / 5)
        print(f"{name:5} delta: {zone_delta:.2e} ({pct:5.1f}%) {bar}")

    # Top layers
    sorted_idx = np.argsort(np.abs(deltas_np))[::-1]
    print(f"\nTop 10 layers by delta:")
    for i in sorted_idx[:10]:
        print(f"  L{i+1:02d}: {deltas_np[i]:.2e}")

    print("\n" + "=" * 60)
    da_pct = float(np.abs(deltas_np[70:80]).sum()) / total * 100 if total > 0 else 0
    print(f"DA zone (L71-80): {da_pct:.1f}% of total delta")
    print(f"Expected: ~36% based on empirical validation")
    print("=" * 60)


if __name__ == "__main__":
    main()
