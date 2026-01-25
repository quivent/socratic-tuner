#!/usr/bin/env python3
"""
Test Persistence - Verify Learning Persists After Save/Restore

Protocol:
1. Load fresh model
2. Run Socratic dialogue with learning
3. Measure output on test prompt
4. Save checkpoint
5. Load fresh model
6. Restore from checkpoint
7. Measure output on same test prompt
8. Compare: Should be identical

This test verifies that:
- KV cache is saved and restored correctly
- LoRA weights are saved and restored correctly
- Model behavior after restore matches behavior before save

Run:
    python experiments/test_persistence.py
"""

import os
import sys
import time
import json
import tempfile
from datetime import datetime
from pathlib import Path
from typing import Dict

# Add paths
sys.path.insert(0, os.path.expanduser("~/Eigen"))
sys.path.insert(0, str(Path(__file__).parent.parent))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Import our modules
from checkpoint import CheckpointManager, CheckpointMetadata
from bio_propagate import BiologicalPropagator, BioParams


def get_model_output(model, tokenizer, cache, prompt: str, max_tokens: int = 50) -> str:
    """Get deterministic model output for a prompt."""
    # Clear cache
    for lc in cache:
        lc.offset = 0

    full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full_prompt)])

    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    generated = []
    for _ in range(max_tokens):
        # Deterministic: always take argmax
        next_token = mx.argmax(logits[:, -1, :], axis=-1)
        token_id = next_token.item()
        if token_id == tokenizer.eos_token_id:
            break
        generated.append(token_id)
        tokens = next_token.reshape(1, 1)
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

    return tokenizer.decode(generated)


def get_lora_weights_hash(model) -> str:
    """Get hash of LoRA weights for comparison."""
    import hashlib

    weight_bytes = []
    for idx, layer in enumerate(model.model.layers):
        for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
            proj = getattr(layer.self_attn, proj_name)
            if hasattr(proj, 'lora_a'):
                weight_bytes.append(np.array(proj.lora_a).tobytes())
                weight_bytes.append(np.array(proj.lora_b).tobytes())

    combined = b''.join(weight_bytes)
    return hashlib.sha256(combined).hexdigest()[:16]


def test_persistence(
    model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit",
    n_training_turns: int = 5,
    learning_rate: float = 1e-5,
):
    """
    Main persistence test.
    """
    print("=" * 70)
    print("PERSISTENCE TEST: Does Learning Survive Save/Restore?")
    print("=" * 70)

    test_prompt = "What is the relationship between knowing and doing?"

    # Create temp checkpoint directory
    with tempfile.TemporaryDirectory() as temp_dir:
        manager = CheckpointManager(temp_dir)

        # ================================================================
        # PHASE 1: Train and save
        # ================================================================
        print(f"\n{'='*60}")
        print("PHASE 1: Train Model and Save Checkpoint")
        print("=" * 60)

        print(f"\nLoading model...")
        t0 = time.time()
        model1, tokenizer = load(model_path)
        n_layers = len(model1.model.layers)
        linear_to_lora_layers(model1, n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })
        cache1 = model1.make_cache()
        print(f"Model loaded: {n_layers} layers ({time.time()-t0:.1f}s)")

        # Get fresh baseline (before any training)
        fresh_output = get_model_output(model1, tokenizer, cache1, test_prompt)
        fresh_hash = get_lora_weights_hash(model1)
        print(f"\nFresh model output: {fresh_output[:100]}...")
        print(f"Fresh LoRA hash: {fresh_hash}")

        # Train
        print(f"\nTraining for {n_training_turns} turns...")
        propagator = BiologicalPropagator(BioParams(lr=learning_rate))
        total_delta = 0.0

        training_prompts = [
            "What do you know about yourself?",
            "Can you be uncertain about your own thoughts?",
            "What is the difference between thinking and computing?",
            "How do you know when you understand something?",
            "Is self-awareness the same as consciousness?",
        ]

        for i in range(n_training_turns):
            prompt = training_prompts[i % len(training_prompts)]

            # Run inference
            full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
            tokens = mx.array([tokenizer.encode(full_prompt)])
            logits = model1(tokens, cache=cache1)
            mx.eval(logits, cache1)

            # Apply learning
            delta, _ = propagator.propagate(cache1, apply_to_model=True, model=model1)
            total_delta += delta
            print(f"  Turn {i+1}: delta={delta:.2e}")

        # Measure AFTER training
        trained_output = get_model_output(model1, tokenizer, cache1, test_prompt)
        trained_hash = get_lora_weights_hash(model1)
        print(f"\nTrained model output: {trained_output[:100]}...")
        print(f"Trained LoRA hash: {trained_hash}")
        print(f"Total delta: {total_delta:.2e}")

        # Verify training changed something
        training_changed = (trained_hash != fresh_hash)
        print(f"\nTraining changed weights: {training_changed}")
        if not training_changed:
            print("WARNING: Training did not change LoRA weights!")

        # Save checkpoint
        print("\nSaving checkpoint...")
        metadata = CheckpointMetadata(
            model_path=model_path,
            n_layers=n_layers,
            total_learning_steps=n_training_turns,
            total_delta_applied=total_delta,
        )
        checkpoint_path = manager.save(
            model1, cache1, metadata,
            conversation=[],
            wave_results=[],
            name="persistence_test"
        )

        # Clear model1 to free memory
        del model1
        del cache1

        # ================================================================
        # PHASE 2: Load fresh model and restore
        # ================================================================
        print(f"\n{'='*60}")
        print("PHASE 2: Load Fresh Model and Restore from Checkpoint")
        print("=" * 60)

        print(f"\nLoading fresh model...")
        t0 = time.time()
        model2, tokenizer2 = load(model_path)
        linear_to_lora_layers(model2, n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })
        cache2 = model2.make_cache()
        print(f"Model loaded: {n_layers} layers ({time.time()-t0:.1f}s)")

        # Measure BEFORE restore (should match fresh, not trained)
        before_restore_output = get_model_output(model2, tokenizer2, cache2, test_prompt)
        before_restore_hash = get_lora_weights_hash(model2)
        print(f"\nBefore restore output: {before_restore_output[:100]}...")
        print(f"Before restore hash: {before_restore_hash}")

        # Restore from checkpoint
        print("\nRestoring from checkpoint...")
        data = manager.load(checkpoint_path, model2, cache2)
        print(f"Restored: {data['metadata']['total_learning_steps']} turns, "
              f"delta={data['metadata']['total_delta_applied']:.2e}")

        # Measure AFTER restore (should match trained)
        after_restore_output = get_model_output(model2, tokenizer2, cache2, test_prompt)
        after_restore_hash = get_lora_weights_hash(model2)
        print(f"\nAfter restore output: {after_restore_output[:100]}...")
        print(f"After restore hash: {after_restore_hash}")

        # ================================================================
        # PHASE 3: Verification
        # ================================================================
        print(f"\n{'='*60}")
        print("VERIFICATION RESULTS")
        print("=" * 60)

        # Check 1: Fresh model hashes match
        fresh_match = (fresh_hash == before_restore_hash)
        print(f"\n1. Fresh models match: {fresh_match}")
        print(f"   Fresh:          {fresh_hash}")
        print(f"   Before restore: {before_restore_hash}")

        # Check 2: Trained matches restored
        restore_match = (trained_hash == after_restore_hash)
        print(f"\n2. Trained == Restored: {restore_match}")
        print(f"   Trained:        {trained_hash}")
        print(f"   After restore:  {after_restore_hash}")

        # Check 3: Output strings match
        output_match = (trained_output == after_restore_output)
        print(f"\n3. Output strings match: {output_match}")
        if not output_match:
            print(f"   Trained:  {trained_output[:50]}...")
            print(f"   Restored: {after_restore_output[:50]}...")

        # Check 4: Fresh != Restored (training had effect)
        fresh_vs_restored = (fresh_hash != after_restore_hash)
        print(f"\n4. Fresh != Restored (training worked): {fresh_vs_restored}")

        # Final verdict
        print("\n" + "=" * 60)
        all_pass = fresh_match and restore_match and output_match and fresh_vs_restored
        if all_pass:
            print("RESULT: ALL TESTS PASSED")
            print("  - Checkpoint correctly saves and restores LoRA weights")
            print("  - Training persists across sessions")
            print("  - Model behavior after restore matches before save")
        else:
            print("RESULT: TESTS FAILED")
            if not fresh_match:
                print("  FAIL: Fresh models have different LoRA weights")
            if not restore_match:
                print("  FAIL: Restored weights don't match trained weights")
            if not output_match:
                print("  FAIL: Output after restore doesn't match trained output")
            if not fresh_vs_restored:
                print("  FAIL: Training had no effect (fresh == restored)")

        return {
            'fresh_match': fresh_match,
            'restore_match': restore_match,
            'output_match': output_match,
            'training_effective': fresh_vs_restored,
            'all_pass': all_pass,
            'trained_output': trained_output,
            'after_restore_output': after_restore_output,
        }


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description="Test checkpoint persistence")
    parser.add_argument("--model", default="mlx-community/Llama-3.3-70B-Instruct-4bit")
    parser.add_argument("--turns", type=int, default=5, help="Training turns")
    parser.add_argument("--lr", type=float, default=1e-5, help="Learning rate")
    args = parser.parse_args()

    result = test_persistence(
        model_path=args.model,
        n_training_turns=args.turns,
        learning_rate=args.lr,
    )

    sys.exit(0 if result['all_pass'] else 1)
