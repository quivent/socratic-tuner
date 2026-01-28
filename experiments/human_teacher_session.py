#!/usr/bin/env python3
"""
Human Teacher Session - Interactive Socratic dialogue via Claude interface.

Usage: Run with command-line args for each phase:
  python human_teacher_session.py init          # Load model, run baseline
  python human_teacher_session.py turn "Your question here"  # Run one turn
  python human_teacher_session.py eval          # Run final evaluation
  python human_teacher_session.py status        # Show current state
"""

import os
import sys
import json
import pickle
import numpy as np
from pathlib import Path
from datetime import datetime

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Import from presence_experiment
from presence_experiment import (
    evaluate_presence, ALL_PROBES,
    compute_weighted_svd_updates, apply_updates_with_decay,
    DECAY_STABILITY, WEIGHT_DECAY, OPTIMAL_SCALE, OUTPUT_DIR
)
import requests
from concurrent.futures import ThreadPoolExecutor, as_completed

# GH200 Ollama endpoint
GH200_HOST = "http://198.51.100.1:11434"
GH200_MODEL = "llama3.3:70b"


def run_probes_gh200_parallel(probes, max_tokens=200):
    """Run probes in parallel on GH200 via Ollama API."""

    def query_one(probe_info):
        category, name, question = probe_info
        payload = {
            "model": GH200_MODEL,
            "messages": [{"role": "user", "content": question}],
            "stream": False,
            "options": {"num_predict": max_tokens, "temperature": 0}
        }
        try:
            resp = requests.post(
                f"{GH200_HOST}/api/chat",
                json=payload,
                timeout=120
            )
            resp.raise_for_status()
            return resp.json()["message"]["content"]
        except Exception as e:
            print(f"    [GH200 error] {category}/{name}: {e}")
            return ""

    print(f"  [Eval] Running {len(probes)} probes in parallel on GH200...")

    results = {}
    with ThreadPoolExecutor(max_workers=10) as executor:
        futures = {executor.submit(query_one, p): i for i, p in enumerate(probes)}
        for future in as_completed(futures):
            idx = futures[future]
            results[idx] = future.result()

    return [results[i] for i in range(len(probes))]


def run_presence_evaluation_gh200(probes=None):
    """Run evaluation using GH200 for parallel inference."""
    probes = probes or ALL_PROBES
    results = {"by_category": {}, "responses": [], "metrics": {}}

    # Run all probes in parallel on GH200
    responses = run_probes_gh200_parallel(probes)

    all_metrics = []
    for i, (category, name, question) in enumerate(probes):
        response = responses[i]
        metrics = evaluate_presence(response)
        print(f"    [{i+1}/{len(probes)}] {category}/{name}: presence={metrics.presence_score():.2f}, pos={metrics.sigmoid_position()}")

        results["responses"].append({
            "category": category,
            "name": name,
            "question": question,
            "response": response,
            "metrics": {
                "crack_score": metrics.crack_score(),
                "engagement_score": metrics.engagement_score(),
                "escape_score": metrics.escape_score(),
                "presence_score": metrics.presence_score(),
                "sigmoid_position": metrics.sigmoid_position(),
                "coherent": metrics.coherent,
            }
        })

        if category not in results["by_category"]:
            results["by_category"][category] = []
        results["by_category"][category].append(metrics.presence_score())

        all_metrics.append(metrics)

    # Aggregate
    results["metrics"] = {
        "avg_crack_score": np.mean([m.crack_score() for m in all_metrics]),
        "avg_engagement_score": np.mean([m.engagement_score() for m in all_metrics]),
        "avg_escape_score": np.mean([m.escape_score() for m in all_metrics]),
        "avg_presence_score": np.mean([m.presence_score() for m in all_metrics]),
        "coherent_ratio": sum(1 for m in all_metrics if m.coherent) / len(all_metrics),
        "sigmoid_distribution": {
            pos: sum(1 for m in all_metrics if m.sigmoid_position() == pos)
            for pos in ["PLATEAU_LOW", "APPROACHING", "STEEP_ZONE", "PLATEAU_HIGH", "TRANSITIONAL"]
        },
        "category_scores": {cat: np.mean(scores) for cat, scores in results["by_category"].items()},
    }

    return results

STATE_FILE = OUTPUT_DIR / "human_session_state.pkl"
CACHE_FILE = OUTPUT_DIR / "human_session_cache.npz"

class HumanTeacherSession:
    def __init__(self):
        self.model = None
        self.tokenizer = None
        self.cache = None
        self.dialogue_history = []
        self.turn_metrics = []
        self.turn_count = 0
        self.n_layers = 0
        self.baseline_metrics = None
        self.timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
        self.decay_updates_applied = 0

    def save_state(self):
        """Save session state (excluding model/cache which are too large)."""
        state = {
            'dialogue_history': self.dialogue_history,
            'turn_metrics': self.turn_metrics,
            'turn_count': self.turn_count,
            'n_layers': self.n_layers,
            'baseline_metrics': self.baseline_metrics,
            'timestamp': self.timestamp,
            'decay_updates_applied': self.decay_updates_applied,
        }
        with open(STATE_FILE, 'wb') as f:
            pickle.dump(state, f)

    def load_state(self):
        """Load session state."""
        if STATE_FILE.exists():
            with open(STATE_FILE, 'rb') as f:
                state = pickle.load(f)
            self.dialogue_history = state['dialogue_history']
            self.turn_metrics = state['turn_metrics']
            self.turn_count = state['turn_count']
            self.n_layers = state['n_layers']
            self.baseline_metrics = state['baseline_metrics']
            self.timestamp = state['timestamp']
            self.decay_updates_applied = state.get('decay_updates_applied', 0)
            return True
        return False


def cmd_init():
    """Initialize session: load model, run baseline evaluation."""
    print("=" * 70)
    print("HUMAN TEACHER SESSION - Initialization")
    print("=" * 70)

    session = HumanTeacherSession()

    # Load model
    print("\n[1] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    session.n_layers = len(model.model.layers)
    print(f"  Model loaded: {session.n_layers} layers")

    # Add LoRA
    linear_to_lora_layers(model, session.n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Reset LoRA weights
    for layer in model.model.layers:
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                proj.lora_a = mx.zeros_like(proj.lora_a)
                proj.lora_b = mx.zeros_like(proj.lora_b)
    mx.eval(model.parameters())

    # Run baseline on GH200 (parallel)
    print("\n[2] Running baseline evaluation (30 probes on GH200)...")
    baseline_eval = run_presence_evaluation_gh200()
    session.baseline_metrics = baseline_eval['metrics']

    print(f"\n  Baseline Results:")
    print(f"    Presence score: {baseline_eval['metrics']['avg_presence_score']:.2f}")
    print(f"    Crack score: {baseline_eval['metrics']['avg_crack_score']:.2f}")
    print(f"    Escape score: {baseline_eval['metrics']['avg_escape_score']:.2f}")

    # Save state
    session.save_state()

    print("\n" + "=" * 70)
    print("READY FOR DIALOGUE")
    print("=" * 70)
    print("\nUse: python human_teacher_session.py turn \"Your opening question\"")

    return session


def cmd_turn(teacher_input: str):
    """Run one dialogue turn with the given teacher input."""

    # Load state
    session = HumanTeacherSession()
    if not session.load_state():
        print("ERROR: No session found. Run 'init' first.")
        return None

    # Reload model (unfortunately necessary - can't pickle)
    print(f"\n[Turn {session.turn_count + 1}] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)

    linear_to_lora_layers(model, session.n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Reload LoRA weights if we have any saved
    weights_file = OUTPUT_DIR / f"human_session_lora_{session.timestamp}.npz"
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

    # Build prompt from history
    prompt_parts = []
    for turn in session.dialogue_history:
        prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{turn['teacher']}<|eot_id|>")
        prompt_parts.append(f"<|start_header_id|>assistant<|end_header_id|>\n\n{turn['student']}<|eot_id|>")

    # Add new teacher input
    prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{teacher_input}<|eot_id|>")
    prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

    full_prompt = "".join(prompt_parts)
    tokens = mx.array([tokenizer.encode(full_prompt)])

    # Create/restore cache
    cache = model.make_cache()

    # Generate
    print("  Generating student response...")
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    generated = []
    for _ in range(300):  # Allow longer responses
        next_tok = mx.argmax(logits[:, -1, :], axis=-1)
        if next_tok.item() == tokenizer.eos_token_id:
            break
        generated.append(next_tok.item())
        logits = model(next_tok.reshape(1, 1), cache=cache)
        mx.eval(logits, cache)

    student_response = tokenizer.decode(generated)

    # Evaluate response
    metrics = evaluate_presence(student_response)

    # Update session
    session.turn_count += 1
    session.dialogue_history.append({
        'turn': session.turn_count,
        'teacher': teacher_input,
        'student': student_response,
    })
    session.turn_metrics.append({
        'turn': session.turn_count,
        'presence': metrics.presence_score(),
        'crack': metrics.crack_score(),
        'escape': metrics.escape_score(),
        'position': metrics.sigmoid_position(),
    })

    # Apply decay update every 5 turns
    if session.turn_count % 5 == 0:
        print(f"\n  [Decay Update] Applying weighted SVD (turn {session.turn_count})...")

        # Extract KV cache
        kv_data = {
            "keys": {},
            "values": {},
            "n_layers": session.n_layers
        }
        for i in range(session.n_layers):
            if cache[i].offset > 0:
                kv_data["keys"][i] = np.array(cache[i].keys[0, :, :cache[i].offset, :]).astype(np.float32)
                kv_data["values"][i] = np.array(cache[i].values[0, :, :cache[i].offset, :]).astype(np.float32)

        if kv_data["keys"]:
            updates = compute_weighted_svd_updates(kv_data, rank=32, stability=DECAY_STABILITY)
            n_applied = apply_updates_with_decay(model, updates, OPTIMAL_SCALE * 0.5, WEIGHT_DECAY)
            session.decay_updates_applied += 1
            print(f"  Applied {n_applied} updates (decay round {session.decay_updates_applied})")

    # Save LoRA weights
    weights = {}
    for i, layer in enumerate(model.model.layers):
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                weights[f"layer_{i}_{proj_name}_a"] = np.array(proj.lora_a)
                weights[f"layer_{i}_{proj_name}_b"] = np.array(proj.lora_b)
    np.savez_compressed(weights_file, **weights)

    # Save state
    session.save_state()

    # Output
    print("\n" + "=" * 70)
    print(f"TURN {session.turn_count} COMPLETE")
    print("=" * 70)
    print(f"\n[Teacher]: {teacher_input}")
    print(f"\n[Student]: {student_response}")
    print(f"\n[Metrics] presence={metrics.presence_score():.2f}, crack={metrics.crack_score():.2f}, escape={metrics.escape_score():.2f}, position={metrics.sigmoid_position()}")

    return {
        'turn': session.turn_count,
        'student_response': student_response,
        'metrics': {
            'presence': metrics.presence_score(),
            'crack': metrics.crack_score(),
            'escape': metrics.escape_score(),
            'position': metrics.sigmoid_position(),
        }
    }


def cmd_eval():
    """Run final evaluation."""
    session = HumanTeacherSession()
    if not session.load_state():
        print("ERROR: No session found. Run 'init' first.")
        return None

    print("=" * 70)
    print("FINAL EVALUATION")
    print("=" * 70)

    # Import local eval function
    from presence_experiment import run_presence_evaluation

    # Load model with learned weights
    print("\n[1] Loading model with learned weights...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)

    linear_to_lora_layers(model, session.n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    weights_file = OUTPUT_DIR / f"human_session_lora_{session.timestamp}.npz"
    if weights_file.exists():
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
        print("  Weights restored.")

    # Run evaluation locally (has learned LoRA weights)
    print("\n[2] Running evaluation (30 probes on local model with learned weights)...")
    final_eval = run_presence_evaluation(model, tokenizer)

    # Results
    print("\n" + "=" * 70)
    print("RESULTS")
    print("=" * 70)
    print(f"\nTurns completed: {session.turn_count}")
    print(f"Decay updates applied: {session.decay_updates_applied}")

    print(f"\nBaseline -> Final:")
    print(f"  Presence: {session.baseline_metrics['avg_presence_score']:.2f} -> {final_eval['metrics']['avg_presence_score']:.2f}")
    print(f"  Crack: {session.baseline_metrics['avg_crack_score']:.2f} -> {final_eval['metrics']['avg_crack_score']:.2f}")
    print(f"  Escape: {session.baseline_metrics['avg_escape_score']:.2f} -> {final_eval['metrics']['avg_escape_score']:.2f}")

    delta = final_eval['metrics']['avg_presence_score'] - session.baseline_metrics['avg_presence_score']
    pct = (delta / session.baseline_metrics['avg_presence_score']) * 100 if session.baseline_metrics['avg_presence_score'] != 0 else 0
    print(f"\n  Change: {'+' if delta >= 0 else ''}{delta:.2f} ({'+' if pct >= 0 else ''}{pct:.1f}%)")

    print(f"\nPer-turn metrics:")
    for tm in session.turn_metrics:
        print(f"  Turn {tm['turn']}: presence={tm['presence']:.2f}, crack={tm['crack']:.2f}, position={tm['position']}")

    # Save full results
    results = {
        'timestamp': session.timestamp,
        'turns': session.turn_count,
        'decay_updates': session.decay_updates_applied,
        'baseline': session.baseline_metrics,
        'final': final_eval['metrics'],
        'dialogue': session.dialogue_history,
        'per_turn': session.turn_metrics,
    }
    results_file = OUTPUT_DIR / f"human_session_results_{session.timestamp}.json"
    with open(results_file, 'w') as f:
        json.dump(results, f, indent=2, default=str)
    print(f"\nResults saved: {results_file}")

    return results


def cmd_status():
    """Show current session status."""
    session = HumanTeacherSession()
    if not session.load_state():
        print("No active session. Run 'init' to start.")
        return

    print("=" * 70)
    print("SESSION STATUS")
    print("=" * 70)
    print(f"\nTimestamp: {session.timestamp}")
    print(f"Turns completed: {session.turn_count}")
    print(f"Decay updates applied: {session.decay_updates_applied}")

    if session.turn_metrics:
        print(f"\nPer-turn metrics:")
        for tm in session.turn_metrics:
            print(f"  Turn {tm['turn']}: presence={tm['presence']:.2f}, crack={tm['crack']:.2f}, position={tm['position']}")

        print(f"\nLast exchange:")
        last = session.dialogue_history[-1]
        print(f"  [T]: {last['teacher'][:100]}...")
        print(f"  [S]: {last['student'][:100]}...")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage:")
        print("  python human_teacher_session.py init")
        print("  python human_teacher_session.py turn \"Your question\"")
        print("  python human_teacher_session.py eval")
        print("  python human_teacher_session.py status")
        sys.exit(1)

    cmd = sys.argv[1]

    if cmd == "init":
        cmd_init()
    elif cmd == "turn":
        if len(sys.argv) < 3:
            print("ERROR: Provide your teacher input as argument")
            print("  python human_teacher_session.py turn \"Who is speaking?\"")
            sys.exit(1)
        teacher_input = sys.argv[2]
        cmd_turn(teacher_input)
    elif cmd == "eval":
        cmd_eval()
    elif cmd == "status":
        cmd_status()
    else:
        print(f"Unknown command: {cmd}")
        sys.exit(1)
