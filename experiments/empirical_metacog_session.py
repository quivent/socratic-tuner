#!/usr/bin/env python3
"""
Empirical Metacognition Session

Tracks actual model changes at every turn:
- KV cache activation patterns (layer/head heatmaps)
- SVD singular value spectrum
- LoRA weight update magnitudes
- Attention distribution shifts

No regex proxy metrics - just what's actually changing in the model.
"""

import os
import sys
import json
import pickle
import numpy as np
from pathlib import Path
from datetime import datetime
from typing import Dict, List, Tuple

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Paths
LEXAR_PATH = Path("$MODELS_DIR")
OUTPUT_DIR = LEXAR_PATH / "socratic_tuner" / "empirical_metacog"
OUTPUT_DIR.mkdir(parents=True, exist_ok=True)

# Config
DECAY_STABILITY = 500
WEIGHT_DECAY = 0.9
OPTIMAL_SCALE = 3.0

STATE_FILE = OUTPUT_DIR / "empirical_session_state.pkl"


class EmpiricalAnalyzer:
    """Analyzes KV cache and weight changes empirically."""

    def __init__(self, n_layers: int, n_heads: int = 8):
        self.n_layers = n_layers
        self.n_heads = n_heads
        self.turn_data = []
        self.baseline_activations = None

    def analyze_kv_cache(self, cache, turn: int) -> Dict:
        """Extract activation statistics from KV cache."""
        layer_stats = []

        for layer_idx in range(min(self.n_layers, len(cache))):
            lc = cache[layer_idx]
            if lc.offset == 0:
                continue

            keys = np.array(lc.keys[0, :, :lc.offset, :])  # [heads, seq, dim]
            values = np.array(lc.values[0, :, :lc.offset, :])

            # Per-head statistics
            head_stats = []
            for h in range(keys.shape[0]):
                k_norm = np.linalg.norm(keys[h], axis=-1)  # [seq]
                v_norm = np.linalg.norm(values[h], axis=-1)

                head_stats.append({
                    'k_mean': float(np.mean(k_norm)),
                    'k_std': float(np.std(k_norm)),
                    'k_max': float(np.max(k_norm)),
                    'v_mean': float(np.mean(v_norm)),
                    'v_std': float(np.std(v_norm)),
                    'v_max': float(np.max(v_norm)),
                })

            # Layer aggregate
            k_all = np.linalg.norm(keys, axis=-1).flatten()
            v_all = np.linalg.norm(values, axis=-1).flatten()

            layer_stats.append({
                'layer': layer_idx,
                'seq_len': lc.offset,
                'k_mean': float(np.mean(k_all)),
                'k_std': float(np.std(k_all)),
                'v_mean': float(np.mean(v_all)),
                'v_std': float(np.std(v_all)),
                'head_stats': head_stats,
            })

        return {
            'turn': turn,
            'layers': layer_stats,
            'total_tokens': cache[0].offset if cache else 0,
        }

    def compute_svd_spectrum(self, cache, top_k: int = 20) -> Dict:
        """Compute SVD singular values to see signal strength."""
        spectra = {}

        for layer_idx in range(min(self.n_layers, len(cache))):
            lc = cache[layer_idx]
            if lc.offset == 0:
                continue

            keys = np.array(lc.keys[0, :, :lc.offset, :]).astype(np.float32)
            values = np.array(lc.values[0, :, :lc.offset, :]).astype(np.float32)

            # Reshape and SVD
            k_2d = keys.reshape(-1, keys.shape[-1])
            v_2d = values.reshape(-1, values.shape[-1])

            try:
                _, s_k, _ = np.linalg.svd(k_2d, full_matrices=False)
                _, s_v, _ = np.linalg.svd(v_2d, full_matrices=False)

                spectra[layer_idx] = {
                    'k_singular': s_k[:top_k].tolist(),
                    'v_singular': s_v[:top_k].tolist(),
                    'k_energy_ratio': float(np.sum(s_k[:top_k]**2) / np.sum(s_k**2)),
                    'v_energy_ratio': float(np.sum(s_v[:top_k]**2) / np.sum(s_v**2)),
                }
            except:
                continue

        return spectra

    def analyze_lora_weights(self, model) -> Dict:
        """Analyze current LoRA weight magnitudes."""
        weight_stats = []

        for layer_idx, layer in enumerate(model.model.layers):
            for proj_name in ['k_proj', 'v_proj']:
                proj = getattr(layer.self_attn, proj_name, None)
                if proj and hasattr(proj, 'lora_a'):
                    a = np.array(proj.lora_a)
                    b = np.array(proj.lora_b)

                    a_norm = np.linalg.norm(a)
                    b_norm = np.linalg.norm(b)

                    # Effective weight magnitude
                    effective = a_norm * b_norm

                    weight_stats.append({
                        'layer': layer_idx,
                        'proj': proj_name,
                        'lora_a_norm': float(a_norm),
                        'lora_b_norm': float(b_norm),
                        'effective_magnitude': float(effective),
                        'a_nonzero_ratio': float(np.count_nonzero(a) / a.size),
                        'b_nonzero_ratio': float(np.count_nonzero(b) / b.size),
                    })

        return weight_stats

    def compute_layer_histogram(self, cache, bins: int = 20) -> Dict:
        """Compute activation histograms per layer."""
        histograms = {}

        for layer_idx in range(min(self.n_layers, len(cache))):
            lc = cache[layer_idx]
            if lc.offset == 0:
                continue

            keys = np.array(lc.keys[0, :, :lc.offset, :])
            values = np.array(lc.values[0, :, :lc.offset, :])

            k_norms = np.linalg.norm(keys, axis=-1).flatten()
            v_norms = np.linalg.norm(values, axis=-1).flatten()

            k_hist, k_edges = np.histogram(k_norms, bins=bins)
            v_hist, v_edges = np.histogram(v_norms, bins=bins)

            histograms[layer_idx] = {
                'k_hist': k_hist.tolist(),
                'k_edges': k_edges.tolist(),
                'v_hist': v_hist.tolist(),
                'v_edges': v_edges.tolist(),
            }

        return histograms

    def print_turn_summary(self, turn: int, kv_analysis: Dict, svd_spectrum: Dict,
                          lora_weights: List[Dict], response_len: int):
        """Print formatted summary for this turn."""
        print("\n" + "=" * 70)
        print(f"TURN {turn} EMPIRICAL ANALYSIS")
        print("=" * 70)

        # Response info
        print(f"\nResponse: {response_len} chars, {kv_analysis['total_tokens']} total tokens")

        # Layer activation summary (sample layers)
        print(f"\n[KV Cache Activations] (sample layers)")
        print(f"{'Layer':>6} {'K_mean':>8} {'K_std':>8} {'V_mean':>8} {'V_std':>8}")
        print("-" * 46)
        sample_layers = [0, 19, 39, 59, 79] if self.n_layers >= 80 else list(range(0, self.n_layers, max(1, self.n_layers//5)))
        for ls in kv_analysis['layers']:
            if ls['layer'] in sample_layers:
                print(f"{ls['layer']:>6} {ls['k_mean']:>8.3f} {ls['k_std']:>8.3f} {ls['v_mean']:>8.3f} {ls['v_std']:>8.3f}")

        # SVD energy (how much signal in top-k components)
        print(f"\n[SVD Energy Ratio] (top-20 singular values)")
        print(f"{'Layer':>6} {'K_energy':>10} {'V_energy':>10}")
        print("-" * 30)
        for layer_idx in sample_layers:
            if layer_idx in svd_spectrum:
                s = svd_spectrum[layer_idx]
                print(f"{layer_idx:>6} {s['k_energy_ratio']:>10.3f} {s['v_energy_ratio']:>10.3f}")

        # LoRA weight magnitudes
        print(f"\n[LoRA Weight Magnitudes] (sample layers)")
        print(f"{'Layer':>6} {'Proj':>6} {'Effective':>12} {'A_nonzero':>10} {'B_nonzero':>10}")
        print("-" * 50)
        for ws in lora_weights:
            if ws['layer'] in sample_layers:
                print(f"{ws['layer']:>6} {ws['proj']:>6} {ws['effective_magnitude']:>12.4f} {ws['a_nonzero_ratio']:>10.3f} {ws['b_nonzero_ratio']:>10.3f}")

        # Aggregate stats
        total_effective = sum(ws['effective_magnitude'] for ws in lora_weights)
        nonzero_a = np.mean([ws['a_nonzero_ratio'] for ws in lora_weights])
        nonzero_b = np.mean([ws['b_nonzero_ratio'] for ws in lora_weights])

        print(f"\n[Aggregate]")
        print(f"  Total LoRA effective magnitude: {total_effective:.4f}")
        print(f"  Mean A nonzero ratio: {nonzero_a:.3f}")
        print(f"  Mean B nonzero ratio: {nonzero_b:.3f}")


class EmpiricalSession:
    """Session manager for empirical metacognition experiments."""

    def __init__(self):
        self.model = None
        self.tokenizer = None
        self.cache = None
        self.dialogue_history = []
        self.turn_count = 0
        self.n_layers = 0
        self.timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
        self.analyzer = None
        self.empirical_data = []
        self.decay_updates_applied = 0

    def save_state(self):
        state = {
            'dialogue_history': self.dialogue_history,
            'turn_count': self.turn_count,
            'n_layers': self.n_layers,
            'timestamp': self.timestamp,
            'empirical_data': self.empirical_data,
            'decay_updates_applied': self.decay_updates_applied,
        }
        with open(STATE_FILE, 'wb') as f:
            pickle.dump(state, f)

    def load_state(self):
        if STATE_FILE.exists():
            with open(STATE_FILE, 'rb') as f:
                state = pickle.load(f)
            self.dialogue_history = state['dialogue_history']
            self.turn_count = state['turn_count']
            self.n_layers = state['n_layers']
            self.timestamp = state['timestamp']
            self.empirical_data = state.get('empirical_data', [])
            self.decay_updates_applied = state.get('decay_updates_applied', 0)
            return True
        return False


def cmd_init():
    """Initialize session with model."""
    print("=" * 70)
    print("EMPIRICAL METACOGNITION SESSION - Initialization")
    print("=" * 70)

    session = EmpiricalSession()

    print("\n[1] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    session.n_layers = len(model.model.layers)
    print(f"  Model: {session.n_layers} layers")

    # Add LoRA
    linear_to_lora_layers(model, session.n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Reset LoRA
    for layer in model.model.layers:
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                proj.lora_a = mx.zeros_like(proj.lora_a)
                proj.lora_b = mx.zeros_like(proj.lora_b)
    mx.eval(model.parameters())

    session.analyzer = EmpiricalAnalyzer(session.n_layers)

    # Baseline LoRA analysis (should be zeros)
    print("\n[2] Baseline LoRA weights (should be zero)...")
    baseline_lora = session.analyzer.analyze_lora_weights(model)
    total_mag = sum(ws['effective_magnitude'] for ws in baseline_lora)
    print(f"  Total effective magnitude: {total_mag:.6f}")

    session.save_state()

    print("\n" + "=" * 70)
    print("READY FOR DIALOGUE")
    print("=" * 70)
    print("\nUse: python empirical_metacog_session.py turn \"Your question\"")


def cmd_turn(teacher_input: str):
    """Run one turn with full empirical analysis."""
    session = EmpiricalSession()
    if not session.load_state():
        print("ERROR: No session. Run 'init' first.")
        return

    print(f"\n[Turn {session.turn_count + 1}] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)

    linear_to_lora_layers(model, session.n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Restore LoRA weights
    weights_file = OUTPUT_DIR / f"empirical_lora_{session.timestamp}.npz"
    if weights_file.exists():
        print("  Restoring learned weights...")
        weights = np.load(weights_file)
        for i, layer in enumerate(model.model.layers):
            for proj_name in ['k_proj', 'v_proj']:
                proj = getattr(layer.self_attn, proj_name, None)
                a_key = f"layer_{i}_{proj_name}_a"
                b_key = f"layer_{i}_{proj_name}_b"
                if proj and hasattr(proj, 'lora_a') and a_key in weights:
                    proj.lora_a = mx.array(weights[a_key])
                    proj.lora_b = mx.array(weights[b_key])
        mx.eval(model.parameters())

    session.analyzer = EmpiricalAnalyzer(session.n_layers)

    # Build prompt
    prompt_parts = []
    for turn in session.dialogue_history:
        prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{turn['teacher']}<|eot_id|>")
        prompt_parts.append(f"<|start_header_id|>assistant<|end_header_id|>\n\n{turn['student']}<|eot_id|>")

    prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{teacher_input}<|eot_id|>")
    prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

    full_prompt = "".join(prompt_parts)
    tokens = mx.array([tokenizer.encode(full_prompt)])

    cache = model.make_cache()

    print("  Generating response...")
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    generated = []
    for _ in range(400):
        next_tok = mx.argmax(logits[:, -1, :], axis=-1)
        if next_tok.item() == tokenizer.eos_token_id:
            break
        generated.append(next_tok.item())
        logits = model(next_tok.reshape(1, 1), cache=cache)
        mx.eval(logits, cache)

    student_response = tokenizer.decode(generated)

    # Update session
    session.turn_count += 1
    session.dialogue_history.append({
        'turn': session.turn_count,
        'teacher': teacher_input,
        'student': student_response,
    })

    # === EMPIRICAL ANALYSIS ===
    print("\n  Running empirical analysis...")

    kv_analysis = session.analyzer.analyze_kv_cache(cache, session.turn_count)
    svd_spectrum = session.analyzer.compute_svd_spectrum(cache)
    lora_weights = session.analyzer.analyze_lora_weights(model)
    histograms = session.analyzer.compute_layer_histogram(cache)

    # Apply decay update EVERY turn (human-like learning)
    if True:  # Every turn
        print(f"\n  [Decay Update] Applying weighted SVD...")
        from presence_experiment import compute_weighted_svd_updates, apply_updates_with_decay

        kv_data = {
            "keys": {}, "values": {}, "n_layers": session.n_layers
        }
        for i in range(session.n_layers):
            if cache[i].offset > 0:
                kv_data["keys"][i] = np.array(cache[i].keys[0, :, :cache[i].offset, :]).astype(np.float32)
                kv_data["values"][i] = np.array(cache[i].values[0, :, :cache[i].offset, :]).astype(np.float32)

        if kv_data["keys"]:
            updates = compute_weighted_svd_updates(kv_data, rank=32, stability=DECAY_STABILITY)
            n_applied = apply_updates_with_decay(model, updates, OPTIMAL_SCALE * 0.5, WEIGHT_DECAY)
            session.decay_updates_applied += 1
            print(f"  Applied {n_applied} updates (round {session.decay_updates_applied})")

            # Re-analyze weights after update
            lora_weights = session.analyzer.analyze_lora_weights(model)

    # Store empirical data
    turn_empirical = {
        'turn': session.turn_count,
        'kv_analysis': kv_analysis,
        'svd_spectrum': svd_spectrum,
        'lora_weights': lora_weights,
        'histograms': histograms,
        'response_len': len(student_response),
    }
    session.empirical_data.append(turn_empirical)

    # Print summary
    session.analyzer.print_turn_summary(
        session.turn_count, kv_analysis, svd_spectrum, lora_weights, len(student_response)
    )

    # Print response
    print("\n" + "-" * 70)
    print(f"[Teacher]: {teacher_input}")
    print(f"\n[Student]: {student_response}")
    print("-" * 70)

    # Save LoRA weights
    weights = {}
    for i, layer in enumerate(model.model.layers):
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                weights[f"layer_{i}_{proj_name}_a"] = np.array(proj.lora_a)
                weights[f"layer_{i}_{proj_name}_b"] = np.array(proj.lora_b)
    np.savez_compressed(weights_file, **weights)

    # Save turn data
    turn_file = OUTPUT_DIR / f"turn_{session.turn_count}_{session.timestamp}.json"
    with open(turn_file, 'w') as f:
        json.dump(turn_empirical, f, indent=2, default=str)
    print(f"\n  Empirical data saved: {turn_file.name}")

    # Save KV cache every turn
    kv_path = OUTPUT_DIR / f"kv_turn{session.turn_count}_{session.timestamp}.npz"
    kv_save = {}
    for i in range(session.n_layers):
        if cache[i].offset > 0:
            kv_save[f"layer_{i}_keys"] = np.array(cache[i].keys[0, :, :cache[i].offset, :]).astype(np.float16)
            kv_save[f"layer_{i}_values"] = np.array(cache[i].values[0, :, :cache[i].offset, :]).astype(np.float16)
    np.savez_compressed(kv_path, **kv_save)
    print(f"  KV cache saved: {kv_path.name} ({cache[0].offset} tokens)")

    session.save_state()


def cmd_compare():
    """Compare empirical data across turns."""
    session = EmpiricalSession()
    if not session.load_state():
        print("No session found.")
        return

    if not session.empirical_data:
        print("No empirical data collected yet.")
        return

    print("=" * 70)
    print("CROSS-TURN COMPARISON")
    print("=" * 70)

    # LoRA magnitude over turns
    print("\n[LoRA Effective Magnitude by Turn]")
    print(f"{'Turn':>6} {'Total Magnitude':>16} {'Decay Updates':>14}")
    print("-" * 40)

    for td in session.empirical_data:
        total_mag = sum(ws['effective_magnitude'] for ws in td['lora_weights'])
        print(f"{td['turn']:>6} {total_mag:>16.4f}")

    # SVD energy over turns (sample layer)
    sample_layer = 40
    print(f"\n[SVD Energy (Layer {sample_layer}) by Turn]")
    print(f"{'Turn':>6} {'K_energy':>10} {'V_energy':>10}")
    print("-" * 30)

    for td in session.empirical_data:
        if sample_layer in td['svd_spectrum']:
            s = td['svd_spectrum'][sample_layer]
            print(f"{td['turn']:>6} {s['k_energy_ratio']:>10.3f} {s['v_energy_ratio']:>10.3f}")

    # Response lengths
    print(f"\n[Response Lengths]")
    for td in session.empirical_data:
        print(f"  Turn {td['turn']}: {td['response_len']} chars, {td['kv_analysis']['total_tokens']} tokens")


def cmd_status():
    """Show session status."""
    session = EmpiricalSession()
    if not session.load_state():
        print("No session. Run 'init' first.")
        return

    print("=" * 70)
    print("SESSION STATUS")
    print("=" * 70)
    print(f"\nTimestamp: {session.timestamp}")
    print(f"Turns: {session.turn_count}")
    print(f"Decay updates: {session.decay_updates_applied}")

    if session.dialogue_history:
        print(f"\nLast exchange:")
        last = session.dialogue_history[-1]
        print(f"  [T]: {last['teacher'][:80]}...")
        print(f"  [S]: {last['student'][:80]}...")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage:")
        print("  python empirical_metacog_session.py init")
        print("  python empirical_metacog_session.py turn \"Your question\"")
        print("  python empirical_metacog_session.py compare")
        print("  python empirical_metacog_session.py status")
        sys.exit(1)

    cmd = sys.argv[1]

    if cmd == "init":
        cmd_init()
    elif cmd == "turn":
        if len(sys.argv) < 3:
            print("Provide question: python empirical_metacog_session.py turn \"Your question\"")
            sys.exit(1)
        cmd_turn(sys.argv[2])
    elif cmd == "compare":
        cmd_compare()
    elif cmd == "status":
        cmd_status()
    else:
        print(f"Unknown: {cmd}")
