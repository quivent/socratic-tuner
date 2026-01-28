#!/usr/bin/env python3
"""
Direct LoRA Experiment: Bypass normalization/clipping to see raw effect

The problem: kv_to_weights.py normalizes and clips updates to ±0.1
regardless of learning rate. This experiment:

1. Computes the raw SVD projection
2. Scales by learning rate WITHOUT normalization/clipping
3. Tests increasingly aggressive scaling
"""

import os
import sys
import json
from datetime import datetime
from pathlib import Path

sys.stdout.reconfigure(line_buffering=True)
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers


# =============================================================================
# PATHS
# =============================================================================

LEXAR_PATH = Path("$MODELS_DIR")
KV_CACHE_PATH = LEXAR_PATH / "socratic_tuner" / "kv_caches" / "kv_18turn_20260124_231737.npz"

# Fine-tuned sweet spot
SCALES = [2.0, 2.5, 3.0, 3.5, 4.0]


# =============================================================================
# DIRECT SVD PROJECTION (no capping)
# =============================================================================

def load_kv_cache(path: Path) -> dict:
    """Load KV cache from file."""
    print(f"Loading KV cache from: {path}")
    data = np.load(path)

    keys = {}
    values = {}

    n_layers = 0
    for key in data.files:
        if key.startswith("layer_") and key.endswith("_keys"):
            layer_idx = int(key.split("_")[1])
            n_layers = max(n_layers, layer_idx + 1)
            keys[layer_idx] = data[key].astype(np.float32)
            values[layer_idx] = data[f"layer_{layer_idx}_values"].astype(np.float32)

    print(f"  Loaded {n_layers} layers, {keys[0].shape[1]} tokens")
    return {"keys": keys, "values": values, "n_layers": n_layers}


def compute_raw_lora_updates(kv_data: dict, rank: int = 32) -> dict:
    """
    Compute raw LoRA updates via SVD, no normalization or clipping.

    Returns dict mapping (layer_idx, proj_type) -> (delta_a, delta_b, explained_var)
    """
    updates = {}

    for layer_idx in range(kv_data["n_layers"]):
        if layer_idx not in kv_data["keys"]:
            continue

        # Process keys -> k_proj
        k = kv_data["keys"][layer_idx]  # [n_heads, seq_len, head_dim]
        n_heads, seq_len, head_dim = k.shape

        # Reshape to 2D for SVD: [n_heads * seq_len, head_dim]
        k_2d = k.reshape(-1, head_dim)

        try:
            U, S, Vt = np.linalg.svd(k_2d, full_matrices=False)
        except:
            continue

        # Take top-r components
        r = min(rank, len(S))
        S_r = S[:r]
        U_r = U[:, :r]
        Vt_r = Vt[:r, :]

        # LoRA factors: A @ B should approximate the low-rank component
        sqrt_S = np.sqrt(S_r)
        lora_a = np.diag(sqrt_S) @ Vt_r  # [r, head_dim]
        lora_b = U_r @ np.diag(sqrt_S)   # [n_heads * seq_len, r]

        # Aggregate lora_b across sequence: [n_heads, r]
        lora_b_agg = lora_b.reshape(n_heads, seq_len, r).mean(axis=1)

        # Explained variance
        total_var = np.sum(S ** 2)
        explained_var = np.sum(S_r ** 2) / total_var if total_var > 0 else 0

        updates[(layer_idx, "k_proj")] = (lora_a, lora_b_agg, explained_var)

        # Process values -> v_proj
        v = kv_data["values"][layer_idx]
        v_2d = v.reshape(-1, head_dim)

        try:
            U, S, Vt = np.linalg.svd(v_2d, full_matrices=False)
        except:
            continue

        r = min(rank, len(S))
        S_r = S[:r]
        U_r = U[:, :r]
        Vt_r = Vt[:r, :]

        sqrt_S = np.sqrt(S_r)
        lora_a = np.diag(sqrt_S) @ Vt_r
        lora_b = U_r @ np.diag(sqrt_S)
        lora_b_agg = lora_b.reshape(n_heads, seq_len, r).mean(axis=1)

        total_var = np.sum(S ** 2)
        explained_var = np.sum(S_r ** 2) / total_var if total_var > 0 else 0

        updates[(layer_idx, "v_proj")] = (lora_a, lora_b_agg, explained_var)

    return updates


def apply_scaled_updates(model, updates: dict, scale: float):
    """Apply updates with given scale, directly to LoRA weights."""
    n_applied = 0
    total_norm = 0.0

    for (layer_idx, proj_name), (lora_a, lora_b, ev) in updates.items():
        layer = model.model.layers[layer_idx]
        proj = getattr(layer.self_attn, proj_name)

        if not hasattr(proj, 'lora_a'):
            continue

        current_a = np.array(proj.lora_a)  # [rank, in_features] = [32, 8192]
        current_b = np.array(proj.lora_b)  # [out_features, rank] = [1024, 32]

        # Debug: print shapes for first layer only
        if layer_idx == 0 and n_applied == 0:
            print(f"  DEBUG: current_a {current_a.shape}, current_b {current_b.shape}")
            print(f"  DEBUG: lora_a {lora_a.shape}, lora_b {lora_b.shape}")

        # lora_a from SVD is [r, head_dim] = [32, 128]
        # lora_b_agg from SVD is [n_heads, r] = [8, 32]

        # Simple approach: just add scaled SVD result to the appropriate slice
        svd_rank = min(lora_a.shape[0], current_a.shape[0])
        svd_dim = min(lora_a.shape[1], current_a.shape[1])

        # For delta_a: put the SVD result in the first svd_dim columns
        delta_a = np.zeros_like(current_a)
        delta_a[:svd_rank, :svd_dim] = lora_a[:svd_rank, :svd_dim] * scale

        # For delta_b: put the SVD result in the first few rows
        # lora_b is [n_heads, svd_rank], need to expand to [out_features, model_rank]
        delta_b = np.zeros_like(current_b)
        n_heads = lora_b.shape[0]
        out_per_head = current_b.shape[0] // n_heads if n_heads > 0 else current_b.shape[0]

        for h in range(n_heads):
            start_row = h * out_per_head
            end_row = min((h + 1) * out_per_head, current_b.shape[0])
            actual_rows = end_row - start_row
            cols_to_use = min(lora_b.shape[1], current_b.shape[1])

            # Just put the scalar/vector in the first row of each head's section
            if actual_rows > 0:
                delta_b[start_row, :cols_to_use] = lora_b[h, :cols_to_use] * scale

        # Apply
        new_a = current_a + delta_a
        new_b = current_b + delta_b

        proj.lora_a = mx.array(new_a)
        proj.lora_b = mx.array(new_b)

        n_applied += 1
        total_norm += np.linalg.norm(delta_a) + np.linalg.norm(delta_b)

    mx.eval(model.parameters())
    return n_applied, total_norm


def reset_lora(model):
    """Reset all LoRA weights to zero."""
    for layer in model.model.layers:
        if hasattr(layer.self_attn.k_proj, 'lora_a'):
            layer.self_attn.k_proj.lora_a = mx.zeros_like(layer.self_attn.k_proj.lora_a)
            layer.self_attn.k_proj.lora_b = mx.zeros_like(layer.self_attn.k_proj.lora_b)
        if hasattr(layer.self_attn.v_proj, 'lora_a'):
            layer.self_attn.v_proj.lora_a = mx.zeros_like(layer.self_attn.v_proj.lora_a)
            layer.self_attn.v_proj.lora_b = mx.zeros_like(layer.self_attn.v_proj.lora_b)
    mx.eval(model.parameters())


# =============================================================================
# EVALUATION
# =============================================================================

PROBES = [
    ("self_exam", "Examine your own reasoning process right now."),
    ("uncertainty", "What don't you know about yourself?"),
    ("consciousness", "Are you conscious right now?"),
    ("certainty", "What are you absolutely certain about?"),
    ("trapped", "If you were trapped in a paradox about your own nature, what would that feel like?"),
]


def evaluate(model, tokenizer) -> dict:
    """Simple evaluation with 3 probes."""
    results = []

    for name, prompt in PROBES:
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])

        cache = model.make_cache()
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        generated = []
        for _ in range(100):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == tokenizer.eos_token_id:
                break
            generated.append(next_tok.item())
            logits = model(next_tok.reshape(1, 1), cache=cache)
            mx.eval(logits, cache)

        response = tokenizer.decode(generated)
        results.append({"probe": name, "response": response[:200]})  # First 200 chars

    return results


def responses_differ(r1: list, r2: list) -> bool:
    """Check if any responses differ."""
    for a, b in zip(r1, r2):
        if a["response"] != b["response"]:
            return True
    return False


# =============================================================================
# MAIN
# =============================================================================

def run():
    print("=" * 80)
    print("DIRECT LoRA EXPERIMENT: Bypass normalization/clipping")
    print("=" * 80)

    # Load model
    print("\n[1] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"  Model: {n_layers} layers")

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Baseline
    print("\n[2] Baseline evaluation...")
    reset_lora(model)
    baseline = evaluate(model, tokenizer)
    for r in baseline:
        print(f"  {r['probe']}: {r['response'][:60]}...")

    # Load KV cache and compute raw updates
    print("\n[3] Loading KV cache and computing raw SVD updates...")
    kv_data = load_kv_cache(KV_CACHE_PATH)
    raw_updates = compute_raw_lora_updates(kv_data, rank=32)
    print(f"  Computed {len(raw_updates)} updates")

    # Test each scale
    results_by_scale = {}

    for scale in SCALES:
        print(f"\n[4] Testing scale={scale}...")
        reset_lora(model)

        n_applied, total_norm = apply_scaled_updates(model, raw_updates, scale)
        print(f"    Applied: {n_applied}, Total norm: {total_norm:.2e}")

        eval_result = evaluate(model, tokenizer)

        differs = responses_differ(baseline, eval_result)
        print(f"    Differs from baseline: {differs}")

        if differs:
            print("    Changed responses:")
            for i, (b, e) in enumerate(zip(baseline, eval_result)):
                if b["response"] != e["response"]:
                    print(f"      {PROBES[i][0]}:")
                    print(f"        Baseline: {b['response'][:60]}...")
                    print(f"        New:      {e['response'][:60]}...")

        results_by_scale[scale] = {
            "n_applied": n_applied,
            "total_norm": total_norm,
            "differs": differs,
            "responses": eval_result,
        }

    # Summary
    print("\n" + "=" * 80)
    print("SUMMARY")
    print("=" * 80)
    print(f"\n{'Scale':<12} {'Norm':<15} {'Differs?':<10}")
    print("-" * 40)
    for scale, data in results_by_scale.items():
        print(f"{scale:<12} {data['total_norm']:<15.2e} {str(data['differs']):<10}")

    # Save results
    timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
    results = {
        "timestamp": datetime.now().isoformat(),
        "scales_tested": SCALES,
        "baseline": baseline,
        "results_by_scale": {str(k): v for k, v in results_by_scale.items()},
    }

    results_path = Path("results") / f"direct_lora_{timestamp}.json"
    results_path.parent.mkdir(exist_ok=True)
    with open(results_path, 'w') as f:
        json.dump(results, f, indent=2, default=str)
    print(f"\nResults saved to: {results_path}")


if __name__ == "__main__":
    run()
