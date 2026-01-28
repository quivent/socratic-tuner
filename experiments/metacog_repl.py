#!/usr/bin/env python3
"""
Metacognition REPL - Persistent Model Session

Model stays loaded in memory. No reloading between turns.
Turn time: ~15-18s (just generation + update) vs ~25-30s before.
"""

import os
import sys
import json
import pickle
import numpy as np
import readline  # For better input handling
from pathlib import Path
from datetime import datetime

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
LORA_RANK = 32

STATE_FILE = OUTPUT_DIR / "empirical_session_state.pkl"


class MetacogREPL:
    """Interactive REPL with persistent model."""

    def __init__(self):
        self.model = None
        self.tokenizer = None
        self.cache = None
        self.dialogue_history = []
        self.turn_count = 0
        self.n_layers = 0
        self.timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
        self.empirical_data = []
        self.decay_updates_applied = 0
        self.model_loaded = False

    def load_model(self):
        """Load model once."""
        if self.model_loaded:
            print("Model already loaded.")
            return

        print("Loading Llama 3.3 70B...")
        model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
        self.model, self.tokenizer = load(model_path)
        self.n_layers = len(self.model.model.layers)
        print(f"  {self.n_layers} layers loaded")

        # Add LoRA structure
        print("  Adding LoRA adapters...")
        linear_to_lora_layers(self.model, self.n_layers, {
            "rank": LORA_RANK, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })

        # Initialize LoRA to zero
        for layer in self.model.model.layers:
            for proj_name in ['k_proj', 'v_proj']:
                proj = getattr(layer.self_attn, proj_name, None)
                if proj and hasattr(proj, 'lora_a'):
                    proj.lora_a = mx.zeros_like(proj.lora_a)
                    proj.lora_b = mx.zeros_like(proj.lora_b)
        mx.eval(self.model.parameters())

        self.model_loaded = True
        print("  Ready.\n")

    def restore_weights(self, weights_file: Path):
        """Restore LoRA weights from file."""
        if not weights_file.exists():
            return False

        print(f"  Restoring weights from {weights_file.name}...")
        weights = np.load(weights_file)
        for i, layer in enumerate(self.model.model.layers):
            for proj_name in ['k_proj', 'v_proj']:
                proj = getattr(layer.self_attn, proj_name, None)
                a_key = f"layer_{i}_{proj_name}_a"
                b_key = f"layer_{i}_{proj_name}_b"
                if proj and hasattr(proj, 'lora_a') and a_key in weights:
                    proj.lora_a = mx.array(weights[a_key])
                    proj.lora_b = mx.array(weights[b_key])
        mx.eval(self.model.parameters())
        return True

    def save_weights(self, weights_file: Path):
        """Save current LoRA weights."""
        weights = {}
        for i, layer in enumerate(self.model.model.layers):
            for proj_name in ['k_proj', 'v_proj']:
                proj = getattr(layer.self_attn, proj_name, None)
                if proj and hasattr(proj, 'lora_a'):
                    weights[f"layer_{i}_{proj_name}_a"] = np.array(proj.lora_a)
                    weights[f"layer_{i}_{proj_name}_b"] = np.array(proj.lora_b)
        np.savez_compressed(weights_file, **weights)

    def save_state(self):
        """Save session state (not model)."""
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
        """Load session state."""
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

    def generate(self, teacher_input: str, max_tokens: int = 400) -> str:
        """Generate response (model already loaded)."""
        # Build prompt with history
        prompt_parts = []
        for turn in self.dialogue_history:
            prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{turn['teacher']}<|eot_id|>")
            prompt_parts.append(f"<|start_header_id|>assistant<|end_header_id|>\n\n{turn['student']}<|eot_id|>")

        prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{teacher_input}<|eot_id|>")
        prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

        full_prompt = "".join(prompt_parts)
        tokens = mx.array([self.tokenizer.encode(full_prompt)])

        # Fresh cache for this generation
        self.cache = self.model.make_cache()

        logits = self.model(tokens, cache=self.cache)
        mx.eval(logits, self.cache)

        generated = []
        for _ in range(max_tokens):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == self.tokenizer.eos_token_id:
                break
            generated.append(next_tok.item())
            logits = self.model(next_tok.reshape(1, 1), cache=self.cache)
            mx.eval(logits, self.cache)

        return self.tokenizer.decode(generated)

    def apply_svd_update(self):
        """Apply SVD-based weight update from current KV cache."""
        from presence_experiment import compute_weighted_svd_updates, apply_updates_with_decay

        kv_data = {
            "keys": {}, "values": {}, "n_layers": self.n_layers
        }
        for i in range(self.n_layers):
            if self.cache[i].offset > 0:
                kv_data["keys"][i] = np.array(self.cache[i].keys[0, :, :self.cache[i].offset, :]).astype(np.float32)
                kv_data["values"][i] = np.array(self.cache[i].values[0, :, :self.cache[i].offset, :]).astype(np.float32)

        if kv_data["keys"]:
            updates = compute_weighted_svd_updates(kv_data, rank=LORA_RANK, stability=DECAY_STABILITY)
            n_applied = apply_updates_with_decay(self.model, updates, OPTIMAL_SCALE * 0.5, WEIGHT_DECAY)
            self.decay_updates_applied += 1
            return n_applied
        return 0

    def analyze_lora(self) -> float:
        """Get total LoRA effective magnitude."""
        total = 0.0
        for layer in self.model.model.layers:
            for proj_name in ['k_proj', 'v_proj']:
                proj = getattr(layer.self_attn, proj_name, None)
                if proj and hasattr(proj, 'lora_a'):
                    a_norm = np.linalg.norm(np.array(proj.lora_a))
                    b_norm = np.linalg.norm(np.array(proj.lora_b))
                    total += a_norm * b_norm
        return total

    def save_kv_cache(self, turn: int):
        """Save KV cache to disk."""
        kv_path = OUTPUT_DIR / f"kv_turn{turn}_{self.timestamp}.npz"
        kv_save = {}
        for i in range(self.n_layers):
            if self.cache[i].offset > 0:
                kv_save[f"layer_{i}_keys"] = np.array(self.cache[i].keys[0, :, :self.cache[i].offset, :]).astype(np.float16)
                kv_save[f"layer_{i}_values"] = np.array(self.cache[i].values[0, :, :self.cache[i].offset, :]).astype(np.float16)
        np.savez_compressed(kv_path, **kv_save)
        return kv_path

    def turn(self, teacher_input: str):
        """Execute one turn."""
        import time

        start = time.time()

        # Generate
        print("  Generating...")
        gen_start = time.time()
        response = self.generate(teacher_input)
        gen_time = time.time() - gen_start

        # Update state
        self.turn_count += 1
        self.dialogue_history.append({
            'turn': self.turn_count,
            'teacher': teacher_input,
            'student': response,
        })

        # Apply SVD update
        print("  Applying SVD update...")
        upd_start = time.time()
        n_applied = self.apply_svd_update()
        upd_time = time.time() - upd_start

        # Analyze
        lora_mag = self.analyze_lora()
        tokens = self.cache[0].offset if self.cache else 0

        # Save
        weights_file = OUTPUT_DIR / f"empirical_lora_{self.timestamp}.npz"
        self.save_weights(weights_file)
        kv_path = self.save_kv_cache(self.turn_count)
        self.save_state()

        total_time = time.time() - start

        # Output
        print()
        print("=" * 70)
        print(f"TURN {self.turn_count}")
        print("=" * 70)
        print(f"\n[Teacher]: {teacher_input}")
        print(f"\n[Student]: {response}")
        print()
        print("-" * 70)
        print(f"Tokens: {tokens} | LoRA Mag: {lora_mag:,.1f} | Updates: {n_applied}")
        print(f"Time: {total_time:.1f}s (gen: {gen_time:.1f}s, upd: {upd_time:.1f}s)")
        print(f"Saved: {kv_path.name}")
        print("-" * 70)

    def run(self):
        """Interactive REPL loop."""
        print("=" * 70)
        print("METACOGNITION REPL")
        print("=" * 70)
        print()

        # Load model
        self.load_model()

        # Try to restore state
        if self.load_state():
            print(f"Restored session: {self.turn_count} turns, timestamp {self.timestamp}")
            weights_file = OUTPUT_DIR / f"empirical_lora_{self.timestamp}.npz"
            if self.restore_weights(weights_file):
                print(f"  LoRA magnitude: {self.analyze_lora():,.1f}")
        else:
            print("New session started.")
            self.timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')

        print()
        print("Commands:")
        print("  >> <question>  - Send question to model")
        print("  /status        - Show session status")
        print("  /history       - Show dialogue history")
        print("  /reset         - Reset LoRA weights to zero")
        print("  /save          - Force save state")
        print("  /quit          - Exit (state auto-saved)")
        print()

        while True:
            try:
                user_input = input(">>> ").strip()

                if not user_input:
                    continue

                if user_input.lower() in ['/quit', '/exit', '/q']:
                    print("Saving and exiting...")
                    self.save_state()
                    break

                elif user_input.lower() == '/status':
                    print(f"\nSession: {self.timestamp}")
                    print(f"Turns: {self.turn_count}")
                    print(f"LoRA magnitude: {self.analyze_lora():,.1f}")
                    print(f"Decay updates: {self.decay_updates_applied}")
                    print()

                elif user_input.lower() == '/history':
                    print()
                    for turn in self.dialogue_history[-5:]:  # Last 5
                        print(f"[T{turn['turn']}] {turn['teacher'][:60]}...")
                        print(f"       {turn['student'][:60]}...")
                        print()

                elif user_input.lower() == '/reset':
                    for layer in self.model.model.layers:
                        for proj_name in ['k_proj', 'v_proj']:
                            proj = getattr(layer.self_attn, proj_name, None)
                            if proj and hasattr(proj, 'lora_a'):
                                proj.lora_a = mx.zeros_like(proj.lora_a)
                                proj.lora_b = mx.zeros_like(proj.lora_b)
                    mx.eval(self.model.parameters())
                    print("LoRA weights reset to zero.")

                elif user_input.lower() == '/save':
                    weights_file = OUTPUT_DIR / f"empirical_lora_{self.timestamp}.npz"
                    self.save_weights(weights_file)
                    self.save_state()
                    print("State saved.")

                elif user_input.startswith('>>'):
                    # Question for model
                    question = user_input[2:].strip()
                    if question:
                        self.turn(question)
                    else:
                        print("Usage: >> <your question>")

                else:
                    print("Unknown command. Use >> to send questions, /help for commands.")

            except KeyboardInterrupt:
                print("\n\nInterrupted. Saving...")
                self.save_state()
                break
            except EOFError:
                print("\nExiting...")
                self.save_state()
                break
            except Exception as e:
                print(f"Error: {e}")
                import traceback
                traceback.print_exc()


if __name__ == "__main__":
    repl = MetacogREPL()
    repl.run()
