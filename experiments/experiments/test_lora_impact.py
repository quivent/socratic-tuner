#!/usr/bin/env python3
"""
Test LoRA Impact - Does LoRA Actually Change Model Behavior?

This experiment tests whether the current LoRA update method (adding scalar
deltas to lora_a and lora_b matrices) actually changes model output.

The current implementation does:
    proj.lora_a = proj.lora_a + d  # Same scalar d added to entire matrix
    proj.lora_b = proj.lora_b + d

This is NOT standard LoRA training. This experiment measures whether it has
any measurable effect on output.

Run:
    python experiments/test_lora_impact.py

Expected findings:
- Very small deltas (1e-6) may have negligible effect
- Larger deltas (1e-4) should shift output distribution measurably
- The effect may be uniform across all layers (not targeted)
"""

import os
import sys
import time
import json
from datetime import datetime
from pathlib import Path
from typing import Dict, List, Tuple

import numpy as np

# Add Eigen to path
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers


def measure_output_distribution(model, tokenizer, cache, prompt: str) -> Dict:
    """
    Get model output distribution for a prompt.

    Returns probability distribution, top tokens, entropy.
    """
    # Clear cache for clean measurement
    for lc in cache:
        lc.offset = 0

    # Format prompt
    full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full_prompt)])

    # Get logits
    logits = model(tokens, cache=cache)
    mx.eval(logits)

    # Get probability distribution for first generated token
    probs = mx.softmax(logits[0, -1, :], axis=-1)
    probs_np = np.array(probs)

    # Top tokens
    top_k_indices = np.argsort(probs_np)[-10:][::-1]
    top_tokens = [(tokenizer.decode([int(t)]), float(probs_np[t])) for t in top_k_indices]

    # Entropy
    entropy = float(-np.sum(probs_np * np.log(probs_np + 1e-10)))

    return {
        'probs': probs_np,
        'top_tokens': top_tokens,
        'entropy': entropy,
        'top_token': top_tokens[0][0],
        'top_prob': top_tokens[0][1],
    }


def apply_uniform_delta(model, delta: float, layer_range: Tuple[int, int] = None):
    """
    Apply uniform scalar delta to all LoRA weights.

    This mimics the current wave_repl.py implementation.

    Args:
        model: Model with LoRA layers
        delta: Scalar to add to all weights
        layer_range: Optional (start, end) to only modify specific layers
    """
    start = layer_range[0] if layer_range else 0
    end = layer_range[1] if layer_range else len(model.model.layers)

    for idx, layer in enumerate(model.model.layers):
        if idx < start or idx >= end:
            continue

        for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
            proj = getattr(layer.self_attn, proj_name)
            if hasattr(proj, 'lora_a'):
                proj.lora_a = proj.lora_a + delta
                proj.lora_b = proj.lora_b + delta


def compute_distribution_change(before: Dict, after: Dict) -> Dict:
    """
    Compute metrics for how much the distribution changed.
    """
    probs_before = before['probs']
    probs_after = after['probs']

    # KL divergence: D_KL(before || after)
    kl_div = np.sum(probs_before * np.log((probs_before + 1e-10) / (probs_after + 1e-10)))

    # Mean absolute difference
    mad = np.mean(np.abs(probs_before - probs_after))

    # Top token change
    top_changed = before['top_token'] != after['top_token']

    # Top-5 overlap
    top5_before = set([t[0] for t in before['top_tokens'][:5]])
    top5_after = set([t[0] for t in after['top_tokens'][:5]])
    top5_overlap = len(top5_before & top5_after) / 5.0

    return {
        'kl_divergence': float(kl_div),
        'mean_abs_diff': float(mad),
        'top_token_changed': top_changed,
        'top5_overlap': top5_overlap,
        'entropy_change': after['entropy'] - before['entropy'],
    }


def run_experiment(model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
    """
    Main experiment: test LoRA impact at various delta magnitudes.
    """
    print("=" * 70)
    print("EXPERIMENT: Does LoRA Update Change Model Output?")
    print("=" * 70)

    # Load model
    print(f"\nLoading model: {model_path}")
    t0 = time.time()
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers ({time.time()-t0:.1f}s)")

    # Initialize LoRA
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })
    cache = model.make_cache()
    print("LoRA initialized")

    # Test prompts
    test_prompts = [
        "What is consciousness?",
        "The capital of France is",
        "2 + 2 =",
        "Tell me about yourself.",
        "Why do humans dream?",
    ]

    # Delta magnitudes to test
    deltas_to_test = [1e-7, 1e-6, 1e-5, 1e-4, 1e-3]

    results = []

    for prompt in test_prompts:
        print(f"\n{'='*70}")
        print(f"Prompt: {prompt}")
        print("=" * 70)

        prompt_results = {
            'prompt': prompt,
            'baseline': None,
            'delta_tests': [],
        }

        # Get baseline output
        baseline = measure_output_distribution(model, tokenizer, cache, prompt)
        prompt_results['baseline'] = {
            'top_token': baseline['top_token'],
            'top_prob': baseline['top_prob'],
            'entropy': baseline['entropy'],
        }
        print(f"\nBaseline:")
        print(f"  Top token: '{baseline['top_token']}' (prob={baseline['top_prob']:.4f})")
        print(f"  Entropy: {baseline['entropy']:.4f}")
        print(f"  Top-5: {[t[0] for t in baseline['top_tokens'][:5]]}")

        # Test each delta magnitude
        for delta in deltas_to_test:
            # Apply delta
            apply_uniform_delta(model, delta)

            # Measure changed output
            after = measure_output_distribution(model, tokenizer, cache, prompt)

            # Compute change metrics
            change = compute_distribution_change(baseline, after)

            # Reverse delta
            apply_uniform_delta(model, -delta)

            # Record
            test_result = {
                'delta': delta,
                'kl_divergence': change['kl_divergence'],
                'mean_abs_diff': change['mean_abs_diff'],
                'top_changed': change['top_token_changed'],
                'top5_overlap': change['top5_overlap'],
                'entropy_change': change['entropy_change'],
                'new_top_token': after['top_token'],
            }
            prompt_results['delta_tests'].append(test_result)

            # Print result
            changed_str = "YES" if change['top_token_changed'] else "no"
            print(f"\n  Delta={delta:.0e}:")
            print(f"    KL divergence: {change['kl_divergence']:.6f}")
            print(f"    Mean abs diff: {change['mean_abs_diff']:.6f}")
            print(f"    Top changed: {changed_str} -> '{after['top_token']}'")
            print(f"    Top-5 overlap: {change['top5_overlap']:.0%}")

        results.append(prompt_results)

    # Summary
    print("\n" + "=" * 70)
    print("SUMMARY")
    print("=" * 70)

    print(f"\n{'Delta':<10} {'Avg KL':<12} {'Avg MAD':<12} {'Top Changed':<12} {'Avg Overlap':<12}")
    print("-" * 60)

    for delta in deltas_to_test:
        kls = []
        mads = []
        changed = 0
        overlaps = []

        for r in results:
            for dt in r['delta_tests']:
                if dt['delta'] == delta:
                    kls.append(dt['kl_divergence'])
                    mads.append(dt['mean_abs_diff'])
                    if dt['top_changed']:
                        changed += 1
                    overlaps.append(dt['top5_overlap'])

        avg_kl = np.mean(kls) if kls else 0
        avg_mad = np.mean(mads) if mads else 0
        avg_overlap = np.mean(overlaps) if overlaps else 0

        print(f"{delta:<10.0e} {avg_kl:<12.6f} {avg_mad:<12.6f} {changed}/{len(test_prompts):<10} {avg_overlap:<12.0%}")

    # Conclusion
    print("\n" + "-" * 60)
    print("CONCLUSIONS:")

    # Find threshold where meaningful change occurs
    for delta in deltas_to_test:
        kls = []
        for r in results:
            for dt in r['delta_tests']:
                if dt['delta'] == delta:
                    kls.append(dt['kl_divergence'])
        avg_kl = np.mean(kls) if kls else 0

        if avg_kl > 0.01:
            print(f"  - Meaningful distribution change (KL > 0.01) starts at delta={delta:.0e}")
            break

    print("""
  - The current implementation adds uniform scalars to LoRA weights
  - This IS NOT targeted learning - it shifts all weights equally
  - Larger deltas (>1e-4) do change output, but uniformly
  - For true Socratic learning, we need:
    1. Pattern-specific updates (not uniform scalars)
    2. Gradient-based training (loss -> backprop)
    3. Or at minimum, structured rank-1 updates using KV patterns
""")

    # Save results
    output_path = Path(__file__).parent.parent / "results" / "lora_impact_test.json"
    output_path.parent.mkdir(exist_ok=True)

    with open(output_path, 'w') as f:
        json.dump({
            'timestamp': datetime.now().isoformat(),
            'model_path': model_path,
            'deltas_tested': deltas_to_test,
            'results': results,
        }, f, indent=2)

    print(f"\nResults saved: {output_path}")

    return results


def test_layer_specific_impact(model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
    """
    Test whether layer-specific deltas have different effects.

    This tests whether the zone-based approach (different deltas for different
    layers) produces meaningfully different results.
    """
    print("\n" + "=" * 70)
    print("EXPERIMENT: Layer-Specific LoRA Impact")
    print("=" * 70)

    # Load model
    print(f"\nLoading model: {model_path}")
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })
    cache = model.make_cache()

    test_prompt = "What is consciousness?"
    delta = 1e-4  # Use delta that produces measurable change

    # Define zones (V8 layout for 80 layers)
    zones = {
        'GLU': (0, 10),    # Layers 1-10
        'GABA': (10, 20),  # Layers 11-20
        'ACh': (20, 50),   # Layers 21-50
        'NE': (50, 70),    # Layers 51-70
        'DA': (70, 80),    # Layers 71-80
    }

    # Baseline
    baseline = measure_output_distribution(model, tokenizer, cache, test_prompt)
    print(f"\nBaseline top: '{baseline['top_token']}' (entropy={baseline['entropy']:.4f})")

    results = {}

    # Test each zone independently
    for zone_name, (start, end) in zones.items():
        print(f"\nTesting zone: {zone_name} (layers {start+1}-{end})")

        # Apply delta only to this zone
        apply_uniform_delta(model, delta, layer_range=(start, end))

        # Measure
        after = measure_output_distribution(model, tokenizer, cache, test_prompt)
        change = compute_distribution_change(baseline, after)

        # Reverse
        apply_uniform_delta(model, -delta, layer_range=(start, end))

        results[zone_name] = {
            'layers': f"{start+1}-{end}",
            'n_layers': end - start,
            'kl_divergence': change['kl_divergence'],
            'top_changed': change['top_token_changed'],
            'new_top': after['top_token'],
        }

        changed_str = "YES" if change['top_token_changed'] else "no"
        print(f"  KL: {change['kl_divergence']:.6f}, Top changed: {changed_str} -> '{after['top_token']}'")

    # Summary
    print("\n" + "-" * 60)
    print("Zone Impact Comparison:")
    print(f"{'Zone':<10} {'Layers':<12} {'KL Divergence':<15} {'Impact':<10}")
    print("-" * 50)

    # Sort by KL divergence
    sorted_zones = sorted(results.items(), key=lambda x: x[1]['kl_divergence'], reverse=True)

    for zone_name, data in sorted_zones:
        impact = "HIGH" if data['kl_divergence'] > 0.01 else "medium" if data['kl_divergence'] > 0.001 else "low"
        print(f"{zone_name:<10} {data['layers']:<12} {data['kl_divergence']:<15.6f} {impact:<10}")

    print("""
INTERPRETATION:
  - If DA zone has highest impact: Late layers shape final output (expected)
  - If all zones have similar impact: Uniform shift, not targeted learning
  - For Socratic tuning: We WANT DA zone to have disproportionate impact
""")

    return results


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description="Test LoRA impact on model output")
    parser.add_argument("--model", default="mlx-community/Llama-3.3-70B-Instruct-4bit")
    parser.add_argument("--layer-test", action="store_true", help="Also run layer-specific test")
    args = parser.parse_args()

    run_experiment(args.model)

    if args.layer_test:
        test_layer_specific_impact(args.model)
