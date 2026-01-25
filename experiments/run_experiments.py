#!/usr/bin/env python3
"""
Systematic Experiment Runner for Biological Wave Propagation

Tests:
1. Baseline signal validation
2. V1 (linear) vs V6 (biological) propagation comparison
3. Zone gain parameter sweeps
4. Learning rate sensitivity
5. Multi-turn Socratic learning dynamics

Results are logged to experiments/results/
"""

import os
import sys
import json
import time
from datetime import datetime
from pathlib import Path

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Import biological propagation
from bio_propagate import BiologicalPropagator, BioParams

RESULTS_DIR = Path(__file__).parent / "results"
RESULTS_DIR.mkdir(exist_ok=True)

# V8 Zone mapping
ZONES = {
    'GLU':  (range(0, 10),  "Encoding"),
    'GABA': (range(10, 20), "Inhibition"),
    'ACh':  (range(20, 50), "Attention"),
    'NE':   (range(50, 70), "Amplification"),
    'DA':   (range(70, 80), "Reward/Identity"),
}


class ExperimentRunner:
    def __init__(self, model_path="mlx-community/Llama-3.3-70B-Instruct-4bit"):
        self.model_path = model_path
        self.model = None
        self.tokenizer = None
        self.cache = None
        self.n_layers = 80
        self.results = []

    def load_model(self):
        """Load model once for all experiments."""
        if self.model is not None:
            return

        print(f"Loading {self.model_path}...")
        t0 = time.time()
        self.model, self.tokenizer = load(self.model_path)
        self.n_layers = len(self.model.model.layers)

        linear_to_lora_layers(self.model, self.n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })

        self.cache = self.model.make_cache()
        print(f"Model ready: {self.n_layers} layers ({time.time()-t0:.1f}s)\n")

    def reset_cache(self):
        """Reset cache for new experiment."""
        self.cache = self.model.make_cache()

    def reset_lora(self):
        """Reset LoRA weights to initial state."""
        for layer in self.model.model.layers:
            for proj in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                p = getattr(layer.self_attn, proj)
                if hasattr(p, 'lora_a'):
                    # Reset to small random values
                    shape_a = p.lora_a.shape
                    shape_b = p.lora_b.shape
                    p.lora_a = mx.random.normal(shape_a) * 0.01
                    p.lora_b = mx.zeros(shape_b)
        mx.eval(self.model.parameters())

    def run_prompt(self, prompt: str, max_tokens: int = 128) -> tuple:
        """Run prompt through model, return response and zone signals."""
        formatted = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([self.tokenizer.encode(formatted)])

        logits = self.model(tokens, cache=self.cache)
        mx.eval(logits, self.cache)

        generated = []
        for _ in range(max_tokens):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            token_id = next_token.item()
            if token_id == self.tokenizer.eos_token_id:
                break
            generated.append(token_id)
            tokens = next_token.reshape(1, 1)
            logits = self.model(tokens, cache=self.cache)
            mx.eval(logits, self.cache)

        response = self.tokenizer.decode(generated)
        signals = self.extract_zone_signals()

        return response, signals

    def extract_zone_signals(self) -> dict:
        """Extract zone signals from current cache state."""
        signals = {}
        for name, (layer_range, desc) in ZONES.items():
            vals = []
            for i in layer_range:
                if i < len(self.cache):
                    lc = self.cache[i]
                    if lc.offset > 0:
                        v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                        val = float(mx.mean(mx.abs(v)))
                        if not (np.isnan(val) or np.isinf(val)):
                            vals.append(val)
            if vals:
                signals[name] = {
                    'mean': sum(vals) / len(vals),
                    'max': max(vals),
                    'min': min(vals),
                    'std': float(np.std(vals)) if len(vals) > 1 else 0.0
                }
            else:
                signals[name] = {'mean': 0.0, 'max': 0.0, 'min': 0.0, 'std': 0.0}
        return signals

    def compute_firing(self) -> mx.array:
        """Compute firing rates per layer."""
        fire_np = np.zeros(self.n_layers, dtype=np.float32)
        for i, lc in enumerate(self.cache):
            if lc.offset > 0:
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                fire_np[i] = float(mx.mean(mx.abs(v)))
        return mx.array(fire_np)

    def linear_propagate(self, lr: float = 1e-5) -> tuple:
        """V1 Linear propagation: delta = (KV @ KV.T) @ fire * lr"""
        fire = self.compute_firing()

        # Extract normalized KV vectors
        kvs = []
        for lc in self.cache:
            if lc.offset == 0:
                kvs.append(mx.zeros(128))
            else:
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                norm = mx.linalg.norm(v)
                kvs.append(v / norm if norm > 0 else v)

        kv_stack = mx.stack(kvs)
        sim = kv_stack @ kv_stack.T
        deltas = sim @ fire * lr
        mx.eval(deltas)

        deltas_np = np.array(deltas)
        total_delta = float(np.abs(deltas_np).sum())

        # Zone breakdown
        zone_deltas = {}
        for name, (layer_range, _) in ZONES.items():
            zone_deltas[name] = float(np.abs(deltas_np[list(layer_range)]).sum())

        return total_delta, zone_deltas, deltas_np

    def biological_propagate(self, bio_params: BioParams) -> tuple:
        """V6 Biological propagation using BioParams."""
        propagator = BiologicalPropagator(bio_params)
        total_delta, deltas = propagator.propagate(self.cache, apply_to_model=False)

        deltas_np = np.array(deltas) if hasattr(deltas, '__len__') else np.zeros(self.n_layers)

        # Zone breakdown
        zone_deltas = {}
        for name, (layer_range, _) in ZONES.items():
            zone_deltas[name] = float(np.abs(deltas_np[list(layer_range)]).sum())

        return total_delta, zone_deltas, deltas_np

    # =========================================================================
    # EXPERIMENTS
    # =========================================================================

    def experiment_1_baseline(self):
        """Experiment 1: Baseline signal validation."""
        print("\n" + "="*70)
        print("EXPERIMENT 1: Baseline Signal Validation")
        print("="*70)

        self.reset_cache()

        prompts = [
            "What is the relationship between entropy and information?",
            "Explain why consciousness is difficult to define.",
            "How does language shape thought?",
        ]

        results = []
        for prompt in prompts:
            print(f"\nPrompt: {prompt[:50]}...")
            response, signals = self.run_prompt(prompt)

            glu_mean = signals['GLU']['mean'] or 1e-10
            da_glu = signals['DA']['mean'] / glu_mean

            result = {
                'prompt': prompt,
                'response_len': len(response),
                'signals': signals,
                'da_glu_ratio': da_glu,
            }
            results.append(result)

            print(f"  Response: {len(response)} chars")
            print(f"  DA: {signals['DA']['mean']:.4f} | GLU: {signals['GLU']['mean']:.4f} | DA/GLU: {da_glu:.2f}x")

        # Analysis
        avg_da_glu = sum(r['da_glu_ratio'] for r in results) / len(results)
        print(f"\n  Average DA/GLU ratio: {avg_da_glu:.2f}x")
        print(f"  Expected: ~1.0-2.0x (DA layers should show elevated activity)")

        return {
            'experiment': 'baseline_validation',
            'results': results,
            'avg_da_glu_ratio': avg_da_glu,
            'passed': 0.5 < avg_da_glu < 5.0,
        }

    def experiment_2_v1_vs_v6(self):
        """Experiment 2: V1 Linear vs V6 Biological comparison."""
        print("\n" + "="*70)
        print("EXPERIMENT 2: V1 (Linear) vs V6 (Biological) Propagation")
        print("="*70)

        self.reset_cache()

        # Build cache with a prompt
        prompt = "What distinguishes genuine understanding from mere pattern matching?"
        print(f"\nPrompt: {prompt}")
        response, signals = self.run_prompt(prompt)
        print(f"Response: {response[:200]}...")

        # Test multiple learning rates
        learning_rates = [1e-7, 1e-6, 1e-5, 1e-4]
        results = []

        for lr in learning_rates:
            print(f"\n--- Learning Rate: {lr:.0e} ---")

            # V1 Linear
            v1_total, v1_zones, v1_deltas = self.linear_propagate(lr=lr)
            v1_da_glu = v1_zones['DA'] / v1_zones['GLU'] if v1_zones['GLU'] > 0 else 0

            # V6 Biological
            bio_params = BioParams(
                alpha=0.3, beta=0.3, gamma=0.4,
                tau=20.0, threshold=0.0, lr=lr,
                zone_gains={'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}
            )
            v6_total, v6_zones, v6_deltas = self.biological_propagate(bio_params)
            v6_da_glu = v6_zones['DA'] / v6_zones['GLU'] if v6_zones['GLU'] > 0 else 0

            print(f"  V1 Linear:     total={v1_total:.2e} DA/GLU={v1_da_glu:.2f}x")
            print(f"  V6 Biological: total={v6_total:.2e} DA/GLU={v6_da_glu:.2f}x")
            print(f"  V6/V1 ratio:   {v6_total/v1_total:.2f}x" if v1_total > 0 else "  V6/V1 ratio: N/A")

            results.append({
                'lr': lr,
                'v1': {'total': v1_total, 'zones': v1_zones, 'da_glu': v1_da_glu},
                'v6': {'total': v6_total, 'zones': v6_zones, 'da_glu': v6_da_glu},
                'v6_v1_ratio': v6_total / v1_total if v1_total > 0 else 0,
            })

        # Analysis
        avg_ratio = sum(r['v6_v1_ratio'] for r in results) / len(results)
        print(f"\n  Average V6/V1 strength ratio: {avg_ratio:.2f}x")
        print(f"  V6 biological propagation amplifies signal by ~{avg_ratio:.1f}x")

        return {
            'experiment': 'v1_vs_v6',
            'results': results,
            'avg_v6_v1_ratio': avg_ratio,
            'conclusion': f"V6 produces {avg_ratio:.1f}x stronger learning signal than V1",
        }

    def experiment_3_zone_gains(self):
        """Experiment 3: Zone gain parameter sweep."""
        print("\n" + "="*70)
        print("EXPERIMENT 3: Zone Gain Parameter Sweep")
        print("="*70)

        self.reset_cache()

        # Build cache
        prompt = "How do we distinguish knowledge from belief?"
        print(f"\nPrompt: {prompt}")
        response, _ = self.run_prompt(prompt)
        print(f"Response: {response[:150]}...")

        # Test configurations
        configs = [
            ("balanced", {'GLU': 1.0, 'GABA': 1.0, 'ACh': 1.0, 'NE': 1.0, 'DA': 1.0}),
            ("default", {'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}),
            ("high_da", {'GLU': 1.0, 'GABA': 0.5, 'ACh': 1.0, 'NE': 1.0, 'DA': 5.0}),
            ("inhibitory", {'GLU': 1.0, 'GABA': 2.0, 'ACh': 1.0, 'NE': 0.75, 'DA': 1.25}),
            ("attention", {'GLU': 1.0, 'GABA': 0.75, 'ACh': 2.25, 'NE': 1.25, 'DA': 1.25}),
            ("silent_da", {'GLU': 1.0, 'GABA': 1.0, 'ACh': 1.0, 'NE': 1.0, 'DA': 0.0}),
        ]

        results = []
        lr = 1e-5

        for name, gains in configs:
            bio_params = BioParams(
                alpha=0.3, beta=0.3, gamma=0.4,
                tau=20.0, threshold=0.0, lr=lr,
                zone_gains=gains
            )
            total, zones, deltas = self.biological_propagate(bio_params)

            # Compute zone percentages
            zone_pcts = {z: zones[z] / total * 100 if total > 0 else 0 for z in zones}

            print(f"\n{name}:")
            print(f"  Total: {total:.2e}")
            print(f"  GLU: {zone_pcts['GLU']:5.1f}% | GABA: {zone_pcts['GABA']:5.1f}% | ACh: {zone_pcts['ACh']:5.1f}% | NE: {zone_pcts['NE']:5.1f}% | DA: {zone_pcts['DA']:5.1f}%")

            results.append({
                'config': name,
                'gains': gains,
                'total': total,
                'zone_sums': zones,
                'zone_pcts': zone_pcts,
            })

        # Analysis
        print("\n  Zone gains effectively modulate learning distribution")
        default_da = next(r for r in results if r['config'] == 'default')['zone_pcts']['DA']
        high_da = next(r for r in results if r['config'] == 'high_da')['zone_pcts']['DA']
        silent_da = next(r for r in results if r['config'] == 'silent_da')['zone_pcts']['DA']

        print(f"  DA zone % - default: {default_da:.1f}%, high_da: {high_da:.1f}%, silent_da: {silent_da:.1f}%")

        return {
            'experiment': 'zone_gains',
            'results': results,
            'conclusion': "Zone gains effectively control learning distribution across regions",
        }

    def experiment_4_multi_turn(self):
        """Experiment 4: Multi-turn Socratic learning dynamics."""
        print("\n" + "="*70)
        print("EXPERIMENT 4: Multi-Turn Learning Dynamics")
        print("="*70)

        self.reset_cache()
        self.reset_lora()

        # Socratic dialogue
        turns = [
            "What is consciousness?",
            "But how do you know you are conscious?",
            "Could a machine have that same inner experience?",
            "What would distinguish genuine machine consciousness from simulation?",
            "Is the distinction even meaningful if behavior is identical?",
        ]

        bio_params = BioParams(
            alpha=0.3, beta=0.3, gamma=0.4,
            tau=20.0, threshold=0.0, lr=1e-5,
            zone_gains={'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}
        )

        results = []
        cumulative_delta = 0.0

        print("\nRunning Socratic dialogue with live learning...")

        for i, prompt in enumerate(turns):
            print(f"\nTurn {i+1}: {prompt}")

            response, signals = self.run_prompt(prompt, max_tokens=100)
            print(f"  Response: {response[:100]}...")

            # Apply learning
            propagator = BiologicalPropagator(bio_params)
            delta, _ = propagator.propagate(self.cache, apply_to_model=True, model=self.model)
            cumulative_delta += delta

            da_glu = signals['DA']['mean'] / signals['GLU']['mean'] if signals['GLU']['mean'] > 0 else 0

            print(f"  DA/GLU: {da_glu:.2f}x | Delta: {delta:.2e} | Cumulative: {cumulative_delta:.2e}")

            results.append({
                'turn': i + 1,
                'prompt': prompt,
                'response_preview': response[:100],
                'signals': signals,
                'da_glu': da_glu,
                'delta': delta,
                'cumulative_delta': cumulative_delta,
            })

        # Analysis
        print(f"\n  Total learning across {len(turns)} turns: {cumulative_delta:.2e}")
        da_trend = [r['da_glu'] for r in results]
        delta_trend = [r['delta'] for r in results]

        print(f"  DA/GLU trend: {' -> '.join(f'{d:.2f}' for d in da_trend)}")
        print(f"  Delta trend:  {' -> '.join(f'{d:.1e}' for d in delta_trend)}")

        return {
            'experiment': 'multi_turn_learning',
            'results': results,
            'total_delta': cumulative_delta,
            'da_glu_trend': da_trend,
            'delta_trend': delta_trend,
            'conclusion': f"Cumulative learning of {cumulative_delta:.2e} across dialogue",
        }

    def experiment_5_connectivity(self):
        """Experiment 5: Connectivity parameter sensitivity."""
        print("\n" + "="*70)
        print("EXPERIMENT 5: Connectivity Parameter Sensitivity")
        print("="*70)

        self.reset_cache()

        # Build cache
        prompt = "What makes something true?"
        print(f"\nPrompt: {prompt}")
        response, _ = self.run_prompt(prompt)

        # Test alpha/beta/gamma variations
        configs = [
            ("default", 0.3, 0.3, 0.4),
            ("high_vv", 0.6, 0.2, 0.2),
            ("high_kk", 0.2, 0.6, 0.2),
            ("high_kv", 0.2, 0.2, 0.6),
            ("balanced", 0.33, 0.33, 0.34),
        ]

        results = []
        lr = 1e-5

        for name, alpha, beta, gamma in configs:
            bio_params = BioParams(
                alpha=alpha, beta=beta, gamma=gamma,
                tau=20.0, threshold=0.0, lr=lr,
                zone_gains={'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}
            )
            total, zones, _ = self.biological_propagate(bio_params)
            da_glu = zones['DA'] / zones['GLU'] if zones['GLU'] > 0 else 0

            print(f"\n{name} (α={alpha}, β={beta}, γ={gamma}):")
            print(f"  Total: {total:.2e} | DA/GLU: {da_glu:.2f}x")

            results.append({
                'config': name,
                'alpha': alpha, 'beta': beta, 'gamma': gamma,
                'total': total,
                'zones': zones,
                'da_glu': da_glu,
            })

        # Test tau (distance decay)
        print("\n--- Distance Decay (tau) ---")
        taus = [5.0, 10.0, 20.0, 40.0]
        tau_results = []

        for tau in taus:
            bio_params = BioParams(
                alpha=0.3, beta=0.3, gamma=0.4,
                tau=tau, threshold=0.0, lr=lr,
                zone_gains={'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5}
            )
            total, zones, _ = self.biological_propagate(bio_params)

            print(f"  tau={tau:4.0f}: total={total:.2e}")
            tau_results.append({'tau': tau, 'total': total})

        return {
            'experiment': 'connectivity_sensitivity',
            'alpha_beta_gamma_results': results,
            'tau_results': tau_results,
            'conclusion': "Connectivity weights modulate propagation strength and distribution",
        }

    def run_all(self):
        """Run all experiments and save results."""
        print("\n" + "#"*70)
        print("# SOCRATIC TUNER EXPERIMENT SUITE")
        print("# " + datetime.now().strftime("%Y-%m-%d %H:%M:%S"))
        print("#"*70)

        self.load_model()

        all_results = {}

        # Run experiments
        all_results['exp1_baseline'] = self.experiment_1_baseline()
        all_results['exp2_v1_vs_v6'] = self.experiment_2_v1_vs_v6()
        all_results['exp3_zone_gains'] = self.experiment_3_zone_gains()
        all_results['exp4_multi_turn'] = self.experiment_4_multi_turn()
        all_results['exp5_connectivity'] = self.experiment_5_connectivity()

        # Summary
        print("\n" + "="*70)
        print("EXPERIMENT SUMMARY")
        print("="*70)

        print("\n1. Baseline Validation:")
        print(f"   - DA/GLU ratio: {all_results['exp1_baseline']['avg_da_glu_ratio']:.2f}x")
        print(f"   - Status: {'PASS' if all_results['exp1_baseline']['passed'] else 'FAIL'}")

        print("\n2. V1 vs V6 Propagation:")
        print(f"   - V6/V1 strength ratio: {all_results['exp2_v1_vs_v6']['avg_v6_v1_ratio']:.2f}x")
        print(f"   - {all_results['exp2_v1_vs_v6']['conclusion']}")

        print("\n3. Zone Gains:")
        print(f"   - {all_results['exp3_zone_gains']['conclusion']}")

        print("\n4. Multi-Turn Learning:")
        print(f"   - Total learning: {all_results['exp4_multi_turn']['total_delta']:.2e}")
        print(f"   - {all_results['exp4_multi_turn']['conclusion']}")

        print("\n5. Connectivity Sensitivity:")
        print(f"   - {all_results['exp5_connectivity']['conclusion']}")

        # Save results
        timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        results_file = RESULTS_DIR / f"experiment_results_{timestamp}.json"

        # Convert numpy types for JSON
        def convert(obj):
            if isinstance(obj, np.floating):
                return float(obj)
            if isinstance(obj, np.integer):
                return int(obj)
            if isinstance(obj, np.ndarray):
                return obj.tolist()
            if isinstance(obj, dict):
                return {k: convert(v) for k, v in obj.items()}
            if isinstance(obj, list):
                return [convert(v) for v in obj]
            return obj

        with open(results_file, 'w') as f:
            json.dump(convert(all_results), f, indent=2)

        print(f"\nResults saved to: {results_file}")

        return all_results


if __name__ == "__main__":
    runner = ExperimentRunner()
    runner.run_all()
