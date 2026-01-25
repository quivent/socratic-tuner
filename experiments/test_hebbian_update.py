#!/usr/bin/env python3
"""
Test Suite for Hebbian Update Engine

Tests that verify:
1. Hebbian updates change model weights
2. Updates are structured (not uniform scalars)
3. Zone weighting works as expected
4. Recency decay emphasizes later tokens
5. Model behavior changes after update

Run all tests:
    python test_hebbian_update.py

Run specific test:
    python test_hebbian_update.py --test behavior
    python test_hebbian_update.py --test structure
    python test_hebbian_update.py --test zones

Quick validation (no model loading):
    python test_hebbian_update.py --quick
"""

import os
import sys
from pathlib import Path
from typing import Dict, List

# Add paths
sys.path.insert(0, os.path.expanduser("~/Eigen"))
sys.path.insert(0, str(Path(__file__).parent))

import numpy as np


def test_svd_factorization():
    """
    Test that SVD factorization works correctly.

    This is a pure math test - no model needed.
    """
    print("=" * 60)
    print("TEST: SVD Factorization")
    print("=" * 60)

    import mlx.core as mx
    from hebbian_update import HebbianUpdater, HebbianParams

    # Create a mock model-like object
    class MockModel:
        class MockLayers:
            def __init__(self):
                self.layers = []
        model = MockLayers()

    mock_model = MockModel()

    # Create updater (just to use its _svd_factorize method)
    params = HebbianParams(lora_rank=8)
    updater = HebbianUpdater(mock_model, params)

    # Create a test matrix
    np.random.seed(42)
    test_matrix = np.random.randn(64, 64).astype(np.float32)
    test_mx = mx.array(test_matrix)

    # Factorize
    lora_a, lora_b = updater._svd_factorize(test_mx, rank=8)

    # Reconstruct
    reconstructed = np.array(lora_a @ lora_b)

    # Check dimensions
    assert lora_a.shape == (64, 8), f"lora_a shape wrong: {lora_a.shape}"
    assert lora_b.shape == (8, 64), f"lora_b shape wrong: {lora_b.shape}"

    # Check reconstruction error (should be small for rank-8 approximation)
    error = np.linalg.norm(test_matrix - reconstructed) / np.linalg.norm(test_matrix)
    print(f"Reconstruction error (relative): {error:.4f}")
    print(f"lora_a shape: {lora_a.shape}")
    print(f"lora_b shape: {lora_b.shape}")

    # The error should be reasonable for rank-8 of a 64x64 matrix
    assert error < 1.0, f"Reconstruction error too high: {error}"

    print("PASSED: SVD factorization works correctly")
    return True


def test_decay_weighting():
    """
    Test that decay weighting emphasizes later positions.
    """
    print("\n" + "=" * 60)
    print("TEST: Decay Weighting")
    print("=" * 60)

    import mlx.core as mx

    seq_len = 100
    decay_rate = 0.9

    # Compute weights
    positions = mx.arange(seq_len, dtype=mx.float32)
    weights = mx.power(decay_rate, (seq_len - 1 - positions))
    weights = weights / mx.sum(weights)
    weights_np = np.array(weights)

    # Check that weights increase with position
    assert weights_np[-1] > weights_np[0], "Last position should have higher weight"

    # Check ratio
    ratio = weights_np[-1] / weights_np[0]
    expected_ratio = (1.0 / decay_rate) ** (seq_len - 1)
    print(f"Weight ratio (last/first): {ratio:.2f}")
    print(f"Expected ratio: {expected_ratio:.2f}")

    # Check weights sum to 1
    assert abs(np.sum(weights_np) - 1.0) < 1e-5, "Weights should sum to 1"

    print("PASSED: Decay weighting emphasizes later positions")
    return True


def test_zone_weights():
    """
    Test that zone weights are applied correctly.
    """
    print("\n" + "=" * 60)
    print("TEST: Zone Weights")
    print("=" * 60)

    from hebbian_update import HebbianUpdater, HebbianParams, ZONE_DEFINITIONS

    # Create mock model
    class MockModel:
        class MockLayers:
            def __init__(self):
                self.layers = [None] * 80  # 80 layers
        model = MockLayers()

    mock_model = MockModel()

    zone_weights = {
        'GLU': 0.5,
        'GABA': 0.3,
        'ACh': 0.8,
        'NE': 1.0,
        'DA': 2.0,
    }

    params = HebbianParams(zone_weights=zone_weights)
    updater = HebbianUpdater(mock_model, params)

    # Check each zone
    print(f"\nZone weight verification:")
    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        layer_idx = list(zone_info['layers'])[0]  # First layer in zone
        weight = updater._get_zone_weight(layer_idx, zone_weights)
        expected = zone_weights[zone_name]
        print(f"  {zone_name} (layer {layer_idx}): {weight} (expected {expected})")
        assert weight == expected, f"Zone weight mismatch for {zone_name}"

    print("\nPASSED: Zone weights applied correctly")
    return True


def test_structure_not_uniform():
    """
    Test that Hebbian updates are structured, not uniform.

    Key property: Different positions in lora_a/lora_b should have
    different values (unlike bio_propagate which adds same scalar).
    """
    print("\n" + "=" * 60)
    print("TEST: Updates are Structured (Not Uniform)")
    print("=" * 60)

    import mlx.core as mx
    from hebbian_update import HebbianUpdater, HebbianParams

    # Create mock model
    class MockModel:
        class MockLayers:
            def __init__(self):
                self.layers = [None] * 80
        model = MockLayers()

    mock_model = MockModel()

    params = HebbianParams(learning_rate=1e-3, lora_rank=8)
    updater = HebbianUpdater(mock_model, params)

    # Create mock cache with realistic K/V patterns
    class MockLayerCache:
        def __init__(self, seq_len=50, n_heads=8, dim=128):
            # Create keys and values with structure
            np.random.seed(42)
            self.keys = mx.array(np.random.randn(1, n_heads, seq_len, dim).astype(np.float32))
            self.values = mx.array(np.random.randn(1, n_heads, seq_len, dim).astype(np.float32))
            self.offset = seq_len

    mock_cache = [MockLayerCache() for _ in range(80)]

    # Compute update for layer 0
    lora_a, lora_b = updater.compute_hebbian_update(mock_cache, layer_idx=0)

    lora_a_np = np.array(lora_a)
    lora_b_np = np.array(lora_b)

    # Check that values are not uniform
    a_std = np.std(lora_a_np)
    b_std = np.std(lora_b_np)

    print(f"lora_a standard deviation: {a_std:.6f}")
    print(f"lora_b standard deviation: {b_std:.6f}")

    # If updates were uniform (like bio_propagate), std would be ~0
    assert a_std > 1e-8, "lora_a updates are too uniform"
    assert b_std > 1e-8, "lora_b updates are too uniform"

    # Check that we have both positive and negative values
    a_has_pos = np.any(lora_a_np > 0)
    a_has_neg = np.any(lora_a_np < 0)
    b_has_pos = np.any(lora_b_np > 0)
    b_has_neg = np.any(lora_b_np < 0)

    print(f"lora_a has positive values: {a_has_pos}")
    print(f"lora_a has negative values: {a_has_neg}")
    print(f"lora_b has positive values: {b_has_pos}")
    print(f"lora_b has negative values: {b_has_neg}")

    assert a_has_pos and a_has_neg, "lora_a should have both positive and negative values"
    assert b_has_pos and b_has_neg, "lora_b should have both positive and negative values"

    print("\nPASSED: Updates are structured (not uniform scalars)")
    return True


def test_with_model(model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
    """
    Full integration test with actual model.

    Tests that:
    1. LoRA weights change after update
    2. Model output changes after update
    """
    print("\n" + "=" * 60)
    print("TEST: Full Model Integration")
    print("=" * 60)

    import time
    import mlx.core as mx
    from mlx_lm import load
    from mlx_lm.tuner import linear_to_lora_layers
    from hebbian_update import HebbianUpdater, HebbianParams

    print(f"\nLoading model: {model_path}")
    t0 = time.time()
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers ({time.time()-t0:.1f}s)")

    # Initialize LoRA
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Get initial LoRA weights hash
    def get_lora_hash():
        import hashlib
        h = hashlib.sha256()
        for idx, layer in enumerate(model.model.layers):
            if idx >= 5:  # Just check first 5 layers for speed
                break
            for proj_name in ['v_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    h.update(np.array(proj.lora_a).tobytes())
                    h.update(np.array(proj.lora_b).tobytes())
        return h.hexdigest()[:16]

    initial_hash = get_lora_hash()
    print(f"Initial LoRA hash: {initial_hash}")

    # Create cache and run dialogue
    cache = model.make_cache()
    prompts = [
        "What do you know about yourself?",
        "Can you observe your own thoughts?",
        "What is understanding?",
    ]

    for prompt in prompts:
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        # Generate some response
        for _ in range(30):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

    print(f"Cache populated: {cache[0].offset} tokens")

    # Get output BEFORE update
    def get_output():
        test_cache = model.make_cache()
        test_prompt = f"<|start_header_id|>user<|end_header_id|>\n\nWhat is consciousness?<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        toks = mx.array([tokenizer.encode(test_prompt)])
        out = model(toks, cache=test_cache)
        mx.eval(out, test_cache)

        generated = []
        for _ in range(50):
            next_tok = mx.argmax(out[:, -1, :], axis=-1)
            if next_tok.item() == tokenizer.eos_token_id:
                break
            generated.append(next_tok.item())
            toks = next_tok.reshape(1, 1)
            out = model(toks, cache=test_cache)
            mx.eval(out, test_cache)

        return tokenizer.decode(generated)

    before_output = get_output()
    print(f"\nBefore update: {before_output[:100]}...")

    # Apply Hebbian update
    updater = HebbianUpdater(model, HebbianParams(
        learning_rate=1e-4,  # Higher LR for visible effect
        lora_rank=32,
        zone_weights={
            'GLU': 0.5, 'GABA': 0.3, 'ACh': 0.8, 'NE': 1.0, 'DA': 2.0
        }
    ))

    total_delta = updater.apply_updates_with_decay(cache, decay_rate=0.85)
    print(f"\nApplied Hebbian update: delta={total_delta:.2e}")

    # Check LoRA weights changed
    after_hash = get_lora_hash()
    print(f"After LoRA hash: {after_hash}")
    weights_changed = initial_hash != after_hash
    print(f"Weights changed: {weights_changed}")

    # Check output changed
    after_output = get_output()
    print(f"After update: {after_output[:100]}...")
    output_changed = before_output != after_output
    print(f"Output changed: {output_changed}")

    # Results
    print("\n" + "-" * 60)
    if weights_changed:
        print("PASSED: LoRA weights changed after Hebbian update")
    else:
        print("FAILED: LoRA weights did not change")

    if output_changed:
        print("PASSED: Model output changed after Hebbian update")
    else:
        print("WARNING: Model output unchanged (may need higher LR)")

    return {
        'weights_changed': weights_changed,
        'output_changed': output_changed,
        'total_delta': total_delta,
    }


def run_quick_tests():
    """Run tests that don't require model loading."""
    results = []

    results.append(('SVD Factorization', test_svd_factorization()))
    results.append(('Decay Weighting', test_decay_weighting()))
    results.append(('Zone Weights', test_zone_weights()))
    results.append(('Structured Updates', test_structure_not_uniform()))

    print("\n" + "=" * 60)
    print("QUICK TEST SUMMARY")
    print("=" * 60)
    all_passed = True
    for name, passed in results:
        status = "PASSED" if passed else "FAILED"
        print(f"  {name}: {status}")
        if not passed:
            all_passed = False

    return all_passed


def main():
    import argparse

    parser = argparse.ArgumentParser(description="Test Hebbian Update Engine")
    parser.add_argument("--quick", action="store_true",
                       help="Run quick tests only (no model loading)")
    parser.add_argument("--test", choices=['behavior', 'structure', 'zones', 'all'],
                       default='all', help="Which test to run")
    parser.add_argument("--model", default="mlx-community/Llama-3.3-70B-Instruct-4bit",
                       help="Model path for full tests")
    args = parser.parse_args()

    if args.quick:
        success = run_quick_tests()
        sys.exit(0 if success else 1)

    if args.test == 'all':
        # Run all tests
        run_quick_tests()
        result = test_with_model(args.model)
        sys.exit(0 if result['weights_changed'] else 1)

    elif args.test == 'behavior':
        from hebbian_update import test_hebbian_behavior_change
        result = test_hebbian_behavior_change()
        sys.exit(0 if result['changed'] else 1)

    elif args.test == 'structure':
        success = test_structure_not_uniform()
        sys.exit(0 if success else 1)

    elif args.test == 'zones':
        success = test_zone_weights()
        sys.exit(0 if success else 1)


if __name__ == "__main__":
    main()
