#!/usr/bin/env python3
"""
Wave Propagation Experiment Runner

Load model once, run baseline conversation, snapshot cache, then test
multiple wave propagation configurations on identical cached state.

Usage:
    python3 wave_sweep.py --turns 5 --prompt "Explain why 2+2=4"
    python3 wave_sweep.py --cached /path/to/cache.npz  # Resume from snapshot
"""

import os
import sys
import json
import time
import argparse
import copy
from datetime import datetime
from pathlib import Path
from dataclasses import dataclass, field
from typing import List, Dict, Any, Optional, Tuple

import numpy as np

# Add Eigen to path
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers


# ============================================================================
# WAVE CONFIGURATIONS TO TEST
# ============================================================================

@dataclass
class WaveConfig:
    """Single wave propagation configuration."""
    name: str
    learning_rate: float = 1e-6
    unit_type: str = "layer"  # "layer" (80) or "kv_head" (640)
    fire_threshold: float = 0.0
    delta_threshold: float = 0.0
    attention_weighted: bool = False
    description: str = ""


# Configs to sweep
WAVE_CONFIGS = [
    # Learning rate sweep
    WaveConfig("lr_1e-7", learning_rate=1e-7, description="Conservative LR"),
    WaveConfig("lr_1e-6", learning_rate=1e-6, description="Standard LR"),
    WaveConfig("lr_1e-5", learning_rate=1e-5, description="Aggressive LR"),
    WaveConfig("lr_5e-5", learning_rate=5e-5, description="Very aggressive LR"),

    # Unit granularity
    WaveConfig("layer_80", unit_type="layer", description="Layer-level (80 units)"),
    WaveConfig("kv_head_640", unit_type="kv_head", description="KV-head level (640 units)"),

    # Sparse propagation
    WaveConfig("sparse_01", fire_threshold=0.01, description="Fire threshold 0.01"),
    WaveConfig("sparse_05", fire_threshold=0.05, description="Fire threshold 0.05"),
    WaveConfig("sparse_10", fire_threshold=0.10, description="Fire threshold 0.10"),

    # Attention weighting
    WaveConfig("attn_weighted", attention_weighted=True, description="Attention-weighted firing"),

    # Combined
    WaveConfig("attn_sparse", attention_weighted=True, fire_threshold=0.05,
               description="Attention + sparse"),
    WaveConfig("kv_head_sparse", unit_type="kv_head", fire_threshold=0.01,
               description="KV-head + sparse"),
]


# ============================================================================
# EXPERIMENT ENGINE
# ============================================================================

class WaveExperiment:
    """Run wave propagation experiments on frozen cache state."""

    def __init__(self, model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
        self.model_path = model_path
        self.model = None
        self.tokenizer = None
        self.cache = None
        self.n_layers = 80
        self.n_kv_heads = 8

        # Snapshot state
        self.cache_snapshot = None
        self.lora_snapshot = None
        self.conversation = []

    def init(self):
        """Load model and initialize LoRA."""
        if self.model is not None:
            return

        print(f"Loading {self.model_path}...")
        t0 = time.time()
        self.model, self.tokenizer = load(self.model_path)

        self.n_layers = len(self.model.model.layers)
        print(f"Model loaded: {self.n_layers} layers ({time.time()-t0:.1f}s)")

        # Initialize LoRA on all layers
        linear_to_lora_layers(self.model, self.n_layers, {
            "rank": 32,
            "alpha": 64,
            "dropout": 0.0,
            "scale": 1.0,
        })

        self.cache = self.model.make_cache()
        print("LoRA initialized")

    def run_conversation(self, prompts: List[str], verbose: bool = True) -> List[Dict]:
        """Run conversation to populate cache."""
        self.conversation = []

        for i, prompt in enumerate(prompts):
            if verbose:
                print(f"\n--- Turn {i+1}/{len(prompts)} ---")
                print(f"User: {prompt[:100]}...")

            response, zone_signals = self._generate_turn(prompt)

            self.conversation.append({
                "turn": i + 1,
                "user": prompt,
                "assistant": response,
                "zone_signals": zone_signals,
                "cache_size": self.cache[0].offset,
            })

            if verbose:
                print(f"Assistant: {response[:200]}...")
                print(f"Cache: {self.cache[0].offset} tokens")
                if zone_signals:
                    da_mean = zone_signals.get('DA', {}).get('mean', 0)
                    print(f"DA zone mean: {da_mean:.4f}")

        return self.conversation

    def _generate_turn(self, text: str) -> Tuple[str, Dict]:
        """Generate single turn and extract zone signals."""
        prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{text}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([self.tokenizer.encode(prompt)])

        # Process prompt
        logits = self.model(tokens, cache=self.cache)
        mx.eval(logits, self.cache)

        # Generate response
        generated = []
        for _ in range(256):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            token_id = next_token.item()
            if token_id == self.tokenizer.eos_token_id:
                break
            generated.append(token_id)
            tokens = next_token.reshape(1, 1)
            logits = self.model(tokens, cache=self.cache)
            mx.eval(logits, self.cache)

        response = self.tokenizer.decode(generated)

        # Extract zone signals (V8 mapping)
        zone_signals = self._extract_zone_signals()

        return response, zone_signals

    def _extract_zone_signals(self) -> Dict:
        """Extract V8 neurotransmitter zone signals from cache."""
        zones = {
            'GLU': range(0, 10),
            'GABA': range(10, 20),
            'ACh': range(20, 50),
            'NE': range(50, 70),
            'DA': range(70, 80)
        }

        signals = {}
        for zone_name, layer_range in zones.items():
            values = []
            for layer_idx in layer_range:
                if layer_idx < len(self.cache):
                    v = self.cache[layer_idx].values
                    values.append(float(mx.abs(v).mean()))
            if values:
                signals[zone_name] = {
                    'mean': sum(values) / len(values),
                    'max': max(values),
                    'min': min(values)
                }
        return signals

    def snapshot_state(self) -> Dict:
        """Snapshot cache and LoRA weights for later restoration."""
        print("Snapshotting state...")

        # Snapshot cache
        cache_data = {}
        for i, lc in enumerate(self.cache):
            cache_data[f"layer_{i}_keys"] = np.array(lc.keys)
            cache_data[f"layer_{i}_values"] = np.array(lc.values)
            cache_data[f"layer_{i}_offset"] = np.array([lc.offset])

        # Snapshot LoRA weights
        lora_data = {}
        for idx, layer in enumerate(self.model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    lora_data[f"layers.{idx}.{proj_name}.lora_a"] = np.array(proj.lora_a)
                    lora_data[f"layers.{idx}.{proj_name}.lora_b"] = np.array(proj.lora_b)

        self.cache_snapshot = cache_data
        self.lora_snapshot = lora_data

        print(f"Snapshot: {len(cache_data)} cache arrays, {len(lora_data)} LoRA arrays")
        return {"cache": cache_data, "lora": lora_data}

    def restore_state(self):
        """Restore cache and LoRA from snapshot."""
        if self.cache_snapshot is None:
            raise ValueError("No snapshot to restore")

        # Restore cache
        for i, lc in enumerate(self.cache):
            lc.keys = mx.array(self.cache_snapshot[f"layer_{i}_keys"])
            lc.values = mx.array(self.cache_snapshot[f"layer_{i}_values"])
            lc.offset = int(self.cache_snapshot[f"layer_{i}_offset"][0])

        # Restore LoRA
        for idx, layer in enumerate(self.model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                key_a = f"layers.{idx}.{proj_name}.lora_a"
                key_b = f"layers.{idx}.{proj_name}.lora_b"
                if key_a in self.lora_snapshot:
                    proj = getattr(layer.self_attn, proj_name)
                    proj.lora_a = mx.array(self.lora_snapshot[key_a])
                    proj.lora_b = mx.array(self.lora_snapshot[key_b])

        mx.eval(self.cache)

    def save_snapshot(self, path: str):
        """Save snapshot to disk."""
        os.makedirs(os.path.dirname(path), exist_ok=True)

        data = {
            "cache": self.cache_snapshot,
            "lora": self.lora_snapshot,
            "conversation": self.conversation,
            "timestamp": datetime.now().isoformat(),
        }

        np.savez(path, **{k: v for d in [data["cache"], data["lora"]] for k, v in d.items()})

        # Save conversation separately as JSON
        conv_path = path.replace('.npz', '_conversation.json')
        with open(conv_path, 'w') as f:
            json.dump({"conversation": self.conversation, "timestamp": data["timestamp"]}, f, indent=2)

        print(f"Snapshot saved: {path}")

    def load_snapshot(self, path: str):
        """Load snapshot from disk."""
        data = np.load(path)

        self.cache_snapshot = {}
        self.lora_snapshot = {}

        for key in data.files:
            if key.startswith("layer_"):
                self.cache_snapshot[key] = data[key]
            elif key.startswith("layers."):
                self.lora_snapshot[key] = data[key]

        # Load conversation if available
        conv_path = path.replace('.npz', '_conversation.json')
        if os.path.exists(conv_path):
            with open(conv_path) as f:
                self.conversation = json.load(f).get("conversation", [])

        print(f"Snapshot loaded: {len(self.cache_snapshot)} cache, {len(self.lora_snapshot)} lora")

    # ========================================================================
    # WAVE PROPAGATION (isolated testing)
    # ========================================================================

    def test_wave_config(self, config: WaveConfig, verbose: bool = True) -> Dict:
        """Test single wave configuration on current state."""
        t0 = time.time()

        # Compute firing
        if config.unit_type == "layer":
            fire = self._compute_firing_layer()
        else:
            fire = self._compute_firing_kv_head()

        # Apply threshold
        if config.fire_threshold > 0:
            mask = fire >= config.fire_threshold
            fire = mx.where(mask, fire, mx.zeros_like(fire))
            active_units = int(mx.sum(mask).item())
        else:
            active_units = len(fire)

        t1 = time.time()

        # Compute similarity
        if config.unit_type == "layer":
            kvs = self._extract_kvs_layer()
        else:
            kvs = self._extract_kvs_kv_head()

        kv_stack = mx.stack(kvs)
        sim = kv_stack @ kv_stack.T
        mx.eval(sim)

        t2 = time.time()

        # Propagate
        deltas = sim @ fire * config.learning_rate

        if config.delta_threshold > 0:
            mask = mx.abs(deltas) >= config.delta_threshold
            deltas = mx.where(mask, deltas, mx.zeros_like(deltas))

        mx.eval(deltas)

        t3 = time.time()

        # Analyze results (don't apply to weights - just measure)
        deltas_np = np.array(deltas)
        total_delta = float(np.abs(deltas_np).sum())

        # Per-zone analysis
        zones = {
            'GLU': range(0, 10),
            'GABA': range(10, 20),
            'ACh': range(20, 50),
            'NE': range(50, 70),
            'DA': range(70, 80)
        }

        zone_deltas = {}
        for zone_name, layer_range in zones.items():
            if config.unit_type == "layer":
                zone_vals = deltas_np[list(layer_range)]
            else:
                # KV-head: 8 heads per layer
                indices = []
                for l in layer_range:
                    indices.extend(range(l * 8, (l + 1) * 8))
                zone_vals = deltas_np[indices]

            zone_deltas[zone_name] = {
                'mean': float(np.mean(zone_vals)),
                'sum': float(np.sum(np.abs(zone_vals))),
                'max': float(np.max(zone_vals)),
                'min': float(np.min(zone_vals)),
                'std': float(np.std(zone_vals)),
            }

        # Find peak layers
        if config.unit_type == "layer":
            sorted_idx = np.argsort(np.abs(deltas_np))[::-1]
            top_layers = [(int(i), float(deltas_np[i])) for i in sorted_idx[:10]]
        else:
            # Convert back to layer for reporting
            layer_sums = np.zeros(80)
            for i in range(80):
                layer_sums[i] = np.abs(deltas_np[i*8:(i+1)*8]).sum()
            sorted_idx = np.argsort(layer_sums)[::-1]
            top_layers = [(int(i), float(layer_sums[i])) for i in sorted_idx[:10]]

        result = {
            "config": config.name,
            "description": config.description,
            "total_delta": total_delta,
            "active_units": active_units,
            "total_units": len(fire),
            "zone_deltas": zone_deltas,
            "top_layers": top_layers,
            "timing": {
                "fire": t1 - t0,
                "similarity": t2 - t1,
                "propagate": t3 - t2,
                "total": t3 - t0,
            },
            "params": {
                "learning_rate": config.learning_rate,
                "unit_type": config.unit_type,
                "fire_threshold": config.fire_threshold,
                "attention_weighted": config.attention_weighted,
            }
        }

        if verbose:
            print(f"\n{config.name}: delta={total_delta:.2e}, active={active_units}/{len(fire)}")
            print(f"  Top layers: {top_layers[:5]}")
            da_sum = zone_deltas['DA']['sum']
            glu_sum = zone_deltas['GLU']['sum']
            ratio = da_sum / glu_sum if glu_sum > 0 else 0
            print(f"  DA/GLU ratio: {ratio:.2f}x")

        return result

    def _compute_firing_layer(self) -> mx.array:
        """Compute firing per layer."""
        n = len(self.cache)
        fire = mx.zeros(n)

        for i, lc in enumerate(self.cache):
            offset = lc.offset
            if offset == 0:
                continue
            v = lc.values[0, :, :offset, :].reshape(-1).astype(mx.float32)
            fire[i] = mx.mean(mx.abs(v))

        mx.eval(fire)
        return fire

    def _compute_firing_kv_head(self) -> mx.array:
        """Compute firing per KV head."""
        n_layers = len(self.cache)
        fire = mx.zeros(n_layers * self.n_kv_heads)

        for layer_idx, lc in enumerate(self.cache):
            offset = lc.offset
            if offset == 0:
                continue

            v = lc.values[0, :, :offset, :]
            for head_idx in range(self.n_kv_heads):
                head_v = v[head_idx, :, :].reshape(-1).astype(mx.float32)
                idx = layer_idx * self.n_kv_heads + head_idx
                fire[idx] = mx.mean(mx.abs(head_v))

        mx.eval(fire)
        return fire

    def _extract_kvs_layer(self) -> List[mx.array]:
        """Extract normalized KV vectors per layer."""
        kvs = []
        for lc in self.cache:
            offset = lc.offset
            if offset == 0:
                kvs.append(mx.zeros(128))
                continue
            v = lc.values[0, :, :offset, :].reshape(-1).astype(mx.float32)
            norm = mx.linalg.norm(v)
            kvs.append(v / norm if norm > 0 else v)
        return kvs

    def _extract_kvs_kv_head(self) -> List[mx.array]:
        """Extract normalized KV vectors per KV head."""
        kvs = []
        for lc in self.cache:
            offset = lc.offset
            if offset == 0:
                for _ in range(self.n_kv_heads):
                    kvs.append(mx.zeros(128))
                continue

            v = lc.values[0, :, :offset, :]
            for head_idx in range(self.n_kv_heads):
                head_v = v[head_idx, :, :].reshape(-1).astype(mx.float32)
                norm = mx.linalg.norm(head_v)
                kvs.append(head_v / norm if norm > 0 else head_v)

        return kvs

    def run_sweep(self, configs: List[WaveConfig] = None, verbose: bool = True) -> List[Dict]:
        """Run full sweep of wave configs, restoring state between each."""
        if configs is None:
            configs = WAVE_CONFIGS

        if self.cache_snapshot is None:
            raise ValueError("Must snapshot state before running sweep")

        results = []

        print(f"\n{'='*60}")
        print(f"Running {len(configs)} wave configurations")
        print(f"{'='*60}")

        for config in configs:
            # Restore to clean state
            self.restore_state()

            # Test this config
            result = self.test_wave_config(config, verbose=verbose)
            results.append(result)

        return results


# ============================================================================
# MAIN
# ============================================================================

def main():
    parser = argparse.ArgumentParser(description="Wave propagation experiment runner")
    parser.add_argument("--turns", type=int, default=5, help="Number of conversation turns")
    parser.add_argument("--prompt", type=str, default=None, help="Single prompt to repeat")
    parser.add_argument("--cached", type=str, default=None, help="Load from cached snapshot")
    parser.add_argument("--output", type=str, default="experiments/wave_results", help="Output directory")
    parser.add_argument("--model", type=str, default="mlx-community/Llama-3.3-70B-Instruct-4bit")
    args = parser.parse_args()

    # Default prompts for conversation
    default_prompts = [
        "What is the relationship between entropy and information?",
        "How does that relate to learning in neural networks?",
        "Can you give a concrete example with numbers?",
        "What would change if we doubled the learning rate?",
        "Summarize the key insight from this conversation.",
    ]

    exp = WaveExperiment(model_path=args.model)
    exp.init()

    if args.cached:
        # Load from snapshot
        exp.load_snapshot(args.cached)
        exp.restore_state()
        print(f"Restored from {args.cached}")
    else:
        # Run conversation to populate cache
        if args.prompt:
            prompts = [args.prompt] * args.turns
        else:
            prompts = default_prompts[:args.turns]

        exp.run_conversation(prompts)
        exp.snapshot_state()

        # Save snapshot
        os.makedirs(args.output, exist_ok=True)
        timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        snapshot_path = os.path.join(args.output, f"snapshot_{timestamp}.npz")
        exp.save_snapshot(snapshot_path)

    # Run wave sweep
    results = exp.run_sweep()

    # Save results
    os.makedirs(args.output, exist_ok=True)
    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    results_path = os.path.join(args.output, f"wave_sweep_{timestamp}.json")

    with open(results_path, 'w') as f:
        json.dump({
            "timestamp": timestamp,
            "conversation": exp.conversation,
            "results": results,
        }, f, indent=2)

    print(f"\n{'='*60}")
    print(f"Results saved: {results_path}")
    print(f"{'='*60}")

    # Summary table
    print("\nSUMMARY")
    print("-" * 80)
    print(f"{'Config':<20} {'Delta':>12} {'Active':>10} {'DA/GLU':>10} {'Top Layer':>15}")
    print("-" * 80)

    for r in results:
        da_sum = r['zone_deltas']['DA']['sum']
        glu_sum = r['zone_deltas']['GLU']['sum']
        ratio = da_sum / glu_sum if glu_sum > 0 else 0
        top = r['top_layers'][0] if r['top_layers'] else (0, 0)

        print(f"{r['config']:<20} {r['total_delta']:>12.2e} {r['active_units']:>10} {ratio:>10.2f}x L{top[0]+1}({top[1]:.2e})")


if __name__ == "__main__":
    main()
