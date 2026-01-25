#!/usr/bin/env python3
"""
Analyze the LANDSCAPE OF CHANGE in KV Projection.

What this script does:
1. Load a saved KV cache
2. Analyze its structure (which layers, what patterns)
3. Apply KV projection
4. Analyze what weights actually changed
5. Visualize the distribution of changes across layers
"""

import os
import sys
import json
import numpy as np
from pathlib import Path
from datetime import datetime

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers


def analyze_cache_file(cache_path: Path) -> dict:
    """Analyze the structure of a saved KV cache."""
    print(f"\nAnalyzing cache: {cache_path.name}")
    print(f"  Size: {cache_path.stat().st_size / 1024 / 1024:.1f} MB")

    data = np.load(cache_path, allow_pickle=True)

    analysis = {
        "file": str(cache_path),
        "size_mb": cache_path.stat().st_size / 1024 / 1024,
        "n_layers": 0,
        "layers": {},
    }

    # Analyze each layer (format: layer_00_keys, layer_01_keys, etc)
    layer_idx = 0
    while f"layer_{layer_idx:02d}_keys" in data:
        k = data[f"layer_{layer_idx:02d}_keys"]
        v = data[f"layer_{layer_idx:02d}_values"]

        layer_analysis = {
            "k_shape": list(k.shape),
            "v_shape": list(v.shape),
            "k_mean": float(np.abs(k.astype(np.float32)).mean()),
            "k_std": float(k.astype(np.float32).std()),
            "k_max": float(np.abs(k.astype(np.float32)).max()),
            "v_mean": float(np.abs(v.astype(np.float32)).mean()),
            "v_std": float(v.astype(np.float32).std()),
            "v_max": float(np.abs(v.astype(np.float32)).max()),
        }

        # Compute energy distribution across heads
        k_f = k.astype(np.float32)
        v_f = v.astype(np.float32)

        # Per-head norms
        k_head_norms = [float(np.linalg.norm(k_f[0, h])) for h in range(k_f.shape[1])]
        v_head_norms = [float(np.linalg.norm(v_f[0, h])) for h in range(v_f.shape[1])]

        layer_analysis["k_head_norms"] = k_head_norms
        layer_analysis["v_head_norms"] = v_head_norms

        # Effective rank on a sample
        if k.size > 0:
            k_flat = k_f.reshape(-1, k_f.shape[-1])
            sample_size = min(500, k_flat.shape[0])
            try:
                _, s, _ = np.linalg.svd(k_flat[:sample_size], full_matrices=False)
                effective_rank = (s > s[0] * 0.01).sum() if len(s) > 0 else 0
                layer_analysis["k_effective_rank"] = int(effective_rank)
            except Exception as e:
                layer_analysis["k_effective_rank"] = 0

        analysis["layers"][layer_idx] = layer_analysis
        layer_idx += 1

    analysis["n_layers"] = layer_idx
    return analysis


def analyze_lora_state(model) -> dict:
    """Analyze current LoRA adapter state in the model."""
    analysis = {
        "n_layers": len(model.model.layers),
        "layers": {},
        "total_lora_norm": 0.0,
        "nonzero_layers": [],
    }

    for i, layer in enumerate(model.model.layers):
        layer_analysis = {
            "attention": {},
            "mlp": {},
            "total_norm": 0.0,
        }

        # Check attention projections
        for name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
            proj = getattr(layer.self_attn, name, None)
            if proj and hasattr(proj, 'lora_a'):
                a = np.array(proj.lora_a)
                b = np.array(proj.lora_b)
                norm = float(np.linalg.norm(a @ b))
                layer_analysis["attention"][name] = {
                    "a_shape": list(a.shape),
                    "b_shape": list(b.shape),
                    "a_norm": float(np.linalg.norm(a)),
                    "b_norm": float(np.linalg.norm(b)),
                    "combined_norm": norm,
                }
                layer_analysis["total_norm"] += norm

        # Check MLP projections
        for name in ['gate_proj', 'up_proj', 'down_proj']:
            proj = getattr(layer.mlp, name, None)
            if proj and hasattr(proj, 'lora_a'):
                a = np.array(proj.lora_a)
                b = np.array(proj.lora_b)
                norm = float(np.linalg.norm(a @ b))
                layer_analysis["mlp"][name] = {
                    "a_shape": list(a.shape),
                    "b_shape": list(b.shape),
                    "a_norm": float(np.linalg.norm(a)),
                    "b_norm": float(np.linalg.norm(b)),
                    "combined_norm": norm,
                }
                layer_analysis["total_norm"] += norm

        analysis["layers"][i] = layer_analysis
        analysis["total_lora_norm"] += layer_analysis["total_norm"]

        if layer_analysis["total_norm"] > 1e-6:
            analysis["nonzero_layers"].append(i)

    return analysis


def visualize_layer_changes(analysis: dict, title: str = "LAYER-BY-LAYER"):
    """Print ASCII visualization of changes across layers."""
    print("\n" + "=" * 80)
    print(f"{title}")
    print("=" * 80)

    n_layers = analysis["n_layers"]
    layer_norms = [analysis["layers"][i]["total_norm"] for i in range(n_layers)]

    if max(layer_norms) < 1e-8:
        print("\n  No significant changes detected in any layer.")
        return

    max_norm = max(layer_norms)

    # Group into zones (neurotransmitter-inspired)
    zone_size = n_layers // 5
    zones = {
        "GLU (0-15%)": list(range(0, zone_size)),
        "GABA (16-32%)": list(range(zone_size, 2*zone_size)),
        "ACh (33-49%)": list(range(2*zone_size, 3*zone_size)),
        "NE (50-66%)": list(range(3*zone_size, 4*zone_size)),
        "DA (67-100%)": list(range(4*zone_size, n_layers)),
    }

    print("\nChange magnitude by layer (normalized to max):\n")

    # Print layer bars
    bar_width = 50
    for i in range(n_layers):
        norm = layer_norms[i]
        bar_len = int((norm / max_norm) * bar_width) if max_norm > 0 else 0
        bar = "█" * bar_len + "░" * (bar_width - bar_len)

        # Find zone
        zone = "?"
        for z_name, z_layers in zones.items():
            if i in z_layers:
                zone = z_name.split()[0]
                break

        if i % 10 == 0 or norm > max_norm * 0.5:
            print(f"  L{i:02d} [{zone:4}] |{bar}| {norm:.4f}")

    # Zone summaries
    print("\n" + "-" * 60)
    print("ZONE SUMMARIES:")

    for zone_name, zone_layers in zones.items():
        zone_norms = [layer_norms[i] for i in zone_layers]
        zone_total = sum(zone_norms)
        zone_mean = np.mean(zone_norms)
        zone_max = max(zone_norms)
        max_layer = zone_layers[np.argmax(zone_norms)]

        pct = 100 * zone_total / analysis["total_lora_norm"] if analysis["total_lora_norm"] > 0 else 0

        print(f"\n  {zone_name}:")
        print(f"    Total: {zone_total:.4f} ({pct:.1f}% of all changes)")
        print(f"    Mean:  {zone_mean:.4f}")
        print(f"    Max:   {zone_max:.4f} (layer {max_layer})")


def visualize_cache_energy(cache_analysis: dict):
    """Visualize the energy distribution in the KV cache."""
    print("\n" + "=" * 80)
    print("KV CACHE ENERGY DISTRIBUTION")
    print("=" * 80)

    n_layers = cache_analysis["n_layers"]
    if n_layers == 0:
        print("  No layer data found.")
        return

    # Compute total energy per layer
    k_energies = []
    v_energies = []

    for i in range(n_layers):
        layer = cache_analysis["layers"][i]
        k_energy = sum(layer["k_head_norms"])
        v_energy = sum(layer["v_head_norms"])
        k_energies.append(k_energy)
        v_energies.append(v_energy)

    max_k = max(k_energies) if k_energies else 1
    max_v = max(v_energies) if v_energies else 1

    print("\nKeys energy by layer:\n")
    bar_width = 40
    for i in range(0, n_layers, 5):  # Every 5th layer
        norm = k_energies[i]
        bar_len = int((norm / max_k) * bar_width)
        bar = "█" * bar_len + "░" * (bar_width - bar_len)
        print(f"  L{i:02d} |{bar}| {norm:.2f}")

    print("\nValues energy by layer:\n")
    for i in range(0, n_layers, 5):
        norm = v_energies[i]
        bar_len = int((norm / max_v) * bar_width)
        bar = "█" * bar_len + "░" * (bar_width - bar_len)
        print(f"  L{i:02d} |{bar}| {norm:.2f}")

    # Where is energy concentrated?
    k_total = sum(k_energies)
    v_total = sum(v_energies)

    early = sum(k_energies[:n_layers//3]) / k_total * 100
    middle = sum(k_energies[n_layers//3:2*n_layers//3]) / k_total * 100
    late = sum(k_energies[2*n_layers//3:]) / k_total * 100

    print(f"\nKey energy distribution:")
    print(f"  Early (0-33%):  {early:.1f}%")
    print(f"  Middle (33-66%): {middle:.1f}%")
    print(f"  Late (66-100%):  {late:.1f}%")


def main():
    from kv_to_weights import KVToWeightProjector, ProjectionConfig

    print("=" * 80)
    print("KV PROJECTION WEIGHT LANDSCAPE ANALYSIS")
    print("=" * 80)

    # Find the latest cache
    cache_dir = Path.home() / "Lexar" / "socratic-experiments" / "caches"
    caches = list(cache_dir.glob("*.npz"))

    if not caches:
        print(f"No caches found in {cache_dir}")
        return

    latest_cache = max(caches, key=lambda p: p.stat().st_mtime)
    print(f"\nLatest cache: {latest_cache.name}")

    # Analyze cache structure
    cache_analysis = analyze_cache_file(latest_cache)

    print(f"\nCache structure:")
    print(f"  Layers: {cache_analysis['n_layers']}")
    if cache_analysis['n_layers'] > 0:
        sample_layer = cache_analysis['layers'][0]
        print(f"  K shape: {sample_layer['k_shape']}")
        print(f"  V shape: {sample_layer['v_shape']}")
        print(f"  Sequence length: {sample_layer['k_shape'][2]} tokens")
        print(f"  Heads: {sample_layer['k_shape'][1]}")

    # Visualize cache energy
    visualize_cache_energy(cache_analysis)

    # Now load model and apply projection to see what changes
    print("\n" + "=" * 80)
    print("LOADING MODEL FOR WEIGHT ANALYSIS")
    print("=" * 80)

    model, tokenizer = load("mlx-community/Llama-3.3-70B-Instruct-4bit")
    n_layers = len(model.model.layers)
    print(f"  Model layers: {n_layers}")

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Create a cache and do a simple baseline
    cache = model.make_cache()

    # Generate a simple baseline prompt to initialize cache
    baseline_prompt = "<|start_header_id|>user<|end_header_id|>\n\nHello<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(baseline_prompt)])
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    # Snapshot before
    proj_config = ProjectionConfig(rank=32, learning_rate=0.01)
    projector = KVToWeightProjector(model, proj_config)
    projector.snapshot(cache, label="before")

    # Now load the full cache from file and use it as "after"
    print("\n  Loading saved cache as dialogue result...")
    cache_data = np.load(latest_cache, allow_pickle=True)

    # Rebuild cache with saved data
    for i in range(min(n_layers, cache_analysis['n_layers'])):
        k_key = f"layer_{i:02d}_keys"
        v_key = f"layer_{i:02d}_values"
        if k_key in cache_data:
            # Set the cache values from file
            loaded_k = mx.array(cache_data[k_key].astype(np.float32))
            loaded_v = mx.array(cache_data[v_key].astype(np.float32))

            # The cache entries have keys/values as properties
            cache[i].keys = loaded_k
            cache[i].values = loaded_v

    mx.eval(cache)

    # Compute delta and project
    print("  Computing KV delta...")
    projector.compute_delta(cache)

    print("  Projecting to LoRA...")
    projector.project_to_lora()

    print("  Applying updates...")
    stats = projector.apply_updates()
    print(f"  Total delta norm: {stats.get('total_delta_norm', 0):.4f}")

    # Analyze the weight changes
    print("\n" + "=" * 80)
    print("ANALYZING WEIGHT CHANGES")
    print("=" * 80)

    after_analysis = analyze_lora_state(model)
    print(f"\n  Total LoRA norm: {after_analysis['total_lora_norm']:.6f}")
    print(f"  Nonzero layers: {len(after_analysis['nonzero_layers'])}")

    # Visualize the changes
    visualize_layer_changes(after_analysis, "LORA WEIGHT CHANGES BY LAYER")

    # Summary
    print("\n" + "=" * 80)
    print("KEY FINDINGS")
    print("=" * 80)

    # Which layers changed most?
    layer_norms = [(i, after_analysis["layers"][i]["total_norm"]) for i in range(n_layers)]
    top_10 = sorted(layer_norms, key=lambda x: x[1], reverse=True)[:10]

    print("\nTop 10 layers by change magnitude:")
    for layer_idx, norm in top_10:
        zone = "early" if layer_idx < n_layers * 0.33 else "middle" if layer_idx < n_layers * 0.67 else "late"
        print(f"  Layer {layer_idx:2d} ({zone:6}): {norm:.4f}")

    # Check if changes are in attention vs MLP
    attn_total = 0
    mlp_total = 0
    for i in range(n_layers):
        layer = after_analysis["layers"][i]
        attn_norm = sum(p.get("combined_norm", 0) for p in layer["attention"].values())
        mlp_norm = sum(p.get("combined_norm", 0) for p in layer["mlp"].values())
        attn_total += attn_norm
        mlp_total += mlp_norm

    total = attn_total + mlp_total
    if total > 0:
        print(f"\nChange distribution:")
        print(f"  Attention: {attn_total:.4f} ({100*attn_total/total:.1f}%)")
        print(f"  MLP:       {mlp_total:.4f} ({100*mlp_total/total:.1f}%)")

    # Save analysis
    output = {
        "cache_analysis": {
            "file": str(latest_cache),
            "n_layers": cache_analysis["n_layers"],
            "seq_length": cache_analysis["layers"][0]["k_shape"][2] if cache_analysis["n_layers"] > 0 else 0,
        },
        "weight_analysis": {
            "total_lora_norm": after_analysis["total_lora_norm"],
            "nonzero_layers": len(after_analysis["nonzero_layers"]),
            "top_10_layers": top_10,
            "attention_vs_mlp": {
                "attention": attn_total,
                "mlp": mlp_total,
            }
        },
        "timestamp": datetime.now().isoformat(),
    }

    output_path = Path("results/weight_landscape_analysis.json")
    output_path.parent.mkdir(exist_ok=True)

    with open(output_path, 'w') as f:
        json.dump(output, f, indent=2, default=str)

    print(f"\nFull analysis saved: {output_path}")


if __name__ == "__main__":
    main()
