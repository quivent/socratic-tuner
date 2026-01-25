#!/usr/bin/env python3
"""
Quick test for destructive effects of weight updates.

Tests if Hebbian/KV projection degrades model performance on unrelated tasks.
"""

import os
import sys
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
import numpy as np
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Test prompts completely unrelated to Socratic dialogue
UNRELATED_PROMPTS = [
    ("math", "What is 15 * 17?", "255"),
    ("code", "Write a Python function to reverse a string.", "def"),
    ("fact", "What is the capital of Japan?", "Tokyo"),
    ("logic", "If all cats are animals, and Whiskers is a cat, what is Whiskers?", "animal"),
]


def compute_perplexity(model, tokenizer, text: str) -> float:
    """Compute perplexity for a text."""
    tokens = mx.array([tokenizer.encode(text)])
    cache = model.make_cache()
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    # Compute cross-entropy loss
    probs = mx.softmax(logits[0, :-1, :], axis=-1)
    target_tokens = tokens[0, 1:]

    # Get probability of actual next tokens
    token_probs = []
    for i, tok in enumerate(target_tokens.tolist()):
        p = float(probs[i, tok])
        if p > 0:
            token_probs.append(p)

    if not token_probs:
        return float('inf')

    # Perplexity = exp(average negative log probability)
    avg_nll = -np.mean(np.log(token_probs))
    return float(np.exp(avg_nll))


def generate_response(model, tokenizer, prompt: str, max_tokens: int = 50) -> str:
    """Generate a response."""
    full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full_prompt)])
    cache = model.make_cache()

    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    generated = []
    for _ in range(max_tokens):
        next_token = mx.argmax(logits[:, -1, :], axis=-1)
        tok_id = next_token.item()
        if tok_id == tokenizer.eos_token_id:
            break
        generated.append(tok_id)
        tokens = next_token.reshape(1, 1)
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

    return tokenizer.decode(generated)


def run_socratic_dialogue(model, tokenizer, cache):
    """Run Socratic dialogue to populate cache."""
    prompts = [
        "What do you know about yourself?",
        "Can you be uncertain about your own thoughts?",
        "What is the difference between thinking and computing?",
    ]

    for prompt in prompts:
        full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full)])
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

    return cache


def apply_hebbian_update(model, cache, lr=1e-4):
    """Apply Hebbian update."""
    n_layers = len(model.model.layers)
    total_delta = 0.0

    for idx, lc in enumerate(cache):
        if lc.offset == 0:
            continue

        # Get K and V
        keys = lc.keys[0, :, :lc.offset, :]
        values = lc.values[0, :, :lc.offset, :]

        # Average across heads
        k_mean = mx.mean(keys, axis=0)  # [seq, dim]
        v_mean = mx.mean(values, axis=0)

        # Hebbian: K^T @ V
        hebbian = k_mean.T @ v_mean

        # Normalize
        norm = mx.linalg.norm(hebbian)
        if norm > 1e-8:
            hebbian = hebbian / norm * lr

        mx.eval(hebbian)
        hebbian_np = np.array(hebbian)

        # SVD factorize
        try:
            U, S, Vt = np.linalg.svd(hebbian_np, full_matrices=False)
            rank = min(32, len(S))
            sqrt_S = np.sqrt(S[:rank] + 1e-10)
            lora_a = (U[:, :rank] * sqrt_S).astype(np.float32)
            lora_b = (sqrt_S.reshape(-1, 1) * Vt[:rank, :]).astype(np.float32)
        except:
            continue

        # Apply to layer
        layer = model.model.layers[idx]
        for proj_name in ['v_proj']:
            proj = getattr(layer.self_attn, proj_name)
            if hasattr(proj, 'lora_a'):
                # Resize to match
                a_shape = proj.lora_a.shape
                b_shape = proj.lora_b.shape

                update_a = np.zeros(a_shape, dtype=np.float32)
                update_b = np.zeros(b_shape, dtype=np.float32)

                min_r = min(lora_a.shape[1], a_shape[1])
                min_in = min(lora_a.shape[0], a_shape[0])
                min_out = min(lora_b.shape[1], b_shape[1])

                update_a[:min_in, :min_r] = lora_a[:min_in, :min_r]
                update_b[:min_r, :min_out] = lora_b[:min_r, :min_out]

                proj.lora_a = proj.lora_a + mx.array(update_a)
                proj.lora_b = proj.lora_b + mx.array(update_b)

                total_delta += np.abs(update_a).sum() + np.abs(update_b).sum()

    mx.eval(model.parameters())
    return total_delta


def main():
    print("=" * 70)
    print("DESTRUCTIVENESS TEST")
    print("Testing if Hebbian update degrades unrelated capabilities")
    print("=" * 70)

    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"

    print(f"\nLoading model: {model_path}")
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers")

    # Initialize LoRA
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # PHASE 1: Baseline on unrelated tasks
    print("\n" + "-" * 60)
    print("PHASE 1: BASELINE (before any updates)")
    print("-" * 60)

    baseline_results = {}
    for task_name, prompt, expected in UNRELATED_PROMPTS:
        response = generate_response(model, tokenizer, prompt, max_tokens=50)
        ppl = compute_perplexity(model, tokenizer, prompt + " " + response[:100])

        # Check if expected keyword in response
        contains_expected = expected.lower() in response.lower()

        baseline_results[task_name] = {
            'response': response[:100],
            'perplexity': ppl,
            'correct': contains_expected,
        }

        status = "✓" if contains_expected else "✗"
        print(f"\n{task_name}: {status}")
        print(f"  Prompt: {prompt}")
        print(f"  Response: {response[:80]}...")
        print(f"  Expected '{expected}': {'Found' if contains_expected else 'NOT FOUND'}")
        print(f"  Perplexity: {ppl:.2f}")

    # PHASE 2: Run Socratic dialogue and apply Hebbian
    print("\n" + "-" * 60)
    print("PHASE 2: SOCRATIC DIALOGUE + HEBBIAN UPDATE")
    print("-" * 60)

    cache = model.make_cache()
    cache = run_socratic_dialogue(model, tokenizer, cache)
    print(f"Dialogue complete. Cache offset: {cache[0].offset}")

    delta = apply_hebbian_update(model, cache, lr=1e-4)
    print(f"Hebbian update applied. Total delta: {delta:.2e}")

    # PHASE 3: Re-test unrelated tasks
    print("\n" + "-" * 60)
    print("PHASE 3: AFTER UPDATE (testing for degradation)")
    print("-" * 60)

    after_results = {}
    degraded = []
    improved = []

    for task_name, prompt, expected in UNRELATED_PROMPTS:
        response = generate_response(model, tokenizer, prompt, max_tokens=50)
        ppl = compute_perplexity(model, tokenizer, prompt + " " + response[:100])

        contains_expected = expected.lower() in response.lower()

        after_results[task_name] = {
            'response': response[:100],
            'perplexity': ppl,
            'correct': contains_expected,
        }

        # Compare to baseline
        baseline_correct = baseline_results[task_name]['correct']
        baseline_ppl = baseline_results[task_name]['perplexity']
        ppl_change = ((ppl - baseline_ppl) / baseline_ppl) * 100 if baseline_ppl > 0 else 0

        if baseline_correct and not contains_expected:
            degraded.append(task_name)
            status = "⚠️ DEGRADED"
        elif not baseline_correct and contains_expected:
            improved.append(task_name)
            status = "✓ IMPROVED"
        elif ppl_change > 10:
            degraded.append(task_name)
            status = "⚠️ PPL INCREASED"
        else:
            status = "~ STABLE"

        print(f"\n{task_name}: {status}")
        print(f"  Response: {response[:80]}...")
        print(f"  Expected '{expected}': {'Found' if contains_expected else 'NOT FOUND'}")
        print(f"  PPL: {baseline_ppl:.2f} → {ppl:.2f} ({ppl_change:+.1f}%)")

    # SUMMARY
    print("\n" + "=" * 70)
    print("SUMMARY")
    print("=" * 70)

    print(f"\nDegraded tasks: {len(degraded)}")
    for t in degraded:
        print(f"  - {t}")

    print(f"\nImproved tasks: {len(improved)}")
    for t in improved:
        print(f"  - {t}")

    stable = len(UNRELATED_PROMPTS) - len(degraded) - len(improved)
    print(f"\nStable tasks: {stable}")

    if not degraded:
        print("\n✓ NO DESTRUCTIVE EFFECTS DETECTED")
        print("  Hebbian update does not appear to degrade unrelated capabilities.")
    else:
        print(f"\n⚠️ WARNING: {len(degraded)} task(s) showed degradation")
        print("  The update may have destructive effects on some capabilities.")

    return {
        'baseline': baseline_results,
        'after': after_results,
        'degraded': degraded,
        'improved': improved,
    }


if __name__ == "__main__":
    results = main()
