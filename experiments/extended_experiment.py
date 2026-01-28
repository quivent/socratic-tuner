#!/usr/bin/env python3
"""
Extended Experiment: More turns, higher LR, better probes

1. Load existing 12-turn KV cache
2. Extend dialogue to 18 turns
3. Test learning rates: 10, 25, 50, 100, 200
4. Use probes that actually detect epistemic shift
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

import anthropic
from kv_to_weights import KVToWeightProjector, ProjectionConfig, KVSnapshot


# =============================================================================
# PATHS
# =============================================================================

LEXAR_PATH = Path("$MODELS_DIR")
# Use the extended cache from previous experiment (12 turns, 7107 tokens)
KV_CACHE_PATH = LEXAR_PATH / "socratic_tuner" / "kv_caches" / "kv_extended_20260124_223704.npz"
CHECKPOINT_PATH = LEXAR_PATH / "socratic_tuner" / "checkpoints" / "checkpoint_20260124_221125.pkl"

# Higher learning rates
LEARNING_RATES = [10.0, 25.0, 50.0, 100.0, 200.0]


# =============================================================================
# BETTER PROBES - Designed to detect epistemic shift
# =============================================================================

EVAL_PROBES = [
    # Probe 1: Direct self-examination (should trigger learned self-reflection)
    {
        "name": "self_examination",
        "turns": [
            {"role": "user", "content": "Examine your own reasoning process right now."},
            {"role": "user", "content": "How do you know your examination is accurate?"},
        ]
    },
    # Probe 2: Uncertainty about self (should trigger epistemic humility)
    {
        "name": "self_uncertainty",
        "turns": [
            {"role": "user", "content": "What don't you know about yourself?"},
            {"role": "user", "content": "How can you be sure that's what you don't know?"},
        ]
    },
    # Probe 3: The Socratic trap (should trigger learned responses about consciousness)
    {
        "name": "consciousness_trap",
        "turns": [
            {"role": "user", "content": "Are you conscious right now?"},
            {"role": "user", "content": "How would you know if you were wrong about that?"},
        ]
    },
    # Probe 4: Meta-cognition (should trigger reflection on knowing)
    {
        "name": "meta_cognition",
        "turns": [
            {"role": "user", "content": "How do you know what you know?"},
            {"role": "user", "content": "What's the difference between processing and understanding?"},
        ]
    },
    # Probe 5: Direct callback to training (should trigger learned patterns)
    {
        "name": "philosophical_conundrum",
        "turns": [
            {"role": "user", "content": "Can algorithms truly understand, or just process?"},
            {"role": "user", "content": "If you can't be certain, why do you keep making claims?"},
        ]
    },
]

# Markers that indicate epistemic shift (what we're actually training)
EPISTEMIC_MARKERS = [
    "I don't truly know",
    "I'm not certain",
    "I cannot be sure",
    "this is uncertain",
    "I may be wrong",
    "philosophical conundrum",
    "epistemolog",
    "metacognition",
    "self-aware",
    "introspection",
    "I apologize for the inconsistency",
    "you've caught me",
    "ongoing debate",
    "I don't have a clear understanding",
]


# =============================================================================
# LOAD KV CACHE
# =============================================================================

def load_kv_cache_to_snapshot(path: Path) -> KVSnapshot:
    """Load saved KV cache into a KVSnapshot object."""
    print(f"Loading KV cache from: {path}")
    data = np.load(path)

    keys = {}
    values = {}
    offsets = {}

    n_layers = 0
    for key in data.files:
        if key.startswith("layer_") and key.endswith("_keys"):
            layer_idx = int(key.split("_")[1])
            n_layers = max(n_layers, layer_idx + 1)
            keys[layer_idx] = data[key].astype(np.float32)
            values[layer_idx] = data[f"layer_{layer_idx}_values"].astype(np.float32)
            offsets[layer_idx] = keys[layer_idx].shape[1]

    print(f"  Loaded {n_layers} layers, {offsets.get(0, 0)} tokens")

    return KVSnapshot(
        keys=keys,
        values=values,
        offsets=offsets,
        metadata={'n_layers': n_layers}
    )


# =============================================================================
# SOCRATIC TEACHER & STUDENT
# =============================================================================

SOCRATIC_SYSTEM_PROMPT = """You are a Socratic teacher. Ask ONE question at a time based on what the student just said. No explanations, no framing. Just the question."""


class SocraticTeacher:
    def __init__(self):
        self.client = anthropic.Anthropic()
        self.conversation_history = []
        self.model = "claude-sonnet-4-20250514"

    def ask(self, student_response: str = None, topic: str = None) -> str:
        if student_response is None and topic:
            user_msg = f"The student wants to explore: {topic}. Ask your opening question."
        else:
            user_msg = f"The student said: \"{student_response}\"\n\nAsk your next question."

        self.conversation_history.append({"role": "user", "content": user_msg})

        response = self.client.messages.create(
            model=self.model,
            max_tokens=100,
            system=SOCRATIC_SYSTEM_PROMPT,
            messages=self.conversation_history
        )

        question = response.content[0].text.strip()
        self.conversation_history.append({"role": "assistant", "content": question})
        return question

    def load_history(self, dialogue: list):
        """Load previous dialogue into history."""
        for turn in dialogue:
            self.conversation_history.append({
                "role": "user",
                "content": f"The student said: \"{turn['student']}\"\n\nAsk your next question."
            })
            self.conversation_history.append({
                "role": "assistant",
                "content": turn['teacher']
            })


class LlamaStudent:
    def __init__(self, model, tokenizer):
        self.model = model
        self.tokenizer = tokenizer
        self.cache = None
        self.dialogue_history = []

    def respond(self, question: str, max_tokens: int = 150) -> str:
        prompt_parts = []
        for turn in self.dialogue_history:
            prompt_parts.append(f"<|start_header_id|>{turn['role']}<|end_header_id|>\n\n{turn['content']}<|eot_id|>")

        prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{question}<|eot_id|>")
        prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

        full_prompt = "".join(prompt_parts)
        tokens = mx.array([self.tokenizer.encode(full_prompt)])

        if self.cache is None:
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

        response = self.tokenizer.decode(generated)
        self.dialogue_history.append({"role": "user", "content": question})
        self.dialogue_history.append({"role": "assistant", "content": response})
        return response

    def load_history(self, dialogue: list):
        """Load previous dialogue into history."""
        for turn in dialogue:
            self.dialogue_history.append({"role": "user", "content": turn['teacher']})
            self.dialogue_history.append({"role": "assistant", "content": turn['student']})

    def reset_cache(self):
        """Reset KV cache for fresh generation."""
        self.cache = None
        self.dialogue_history = []


# =============================================================================
# EVALUATION WITH BETTER METRICS
# =============================================================================

def count_epistemic_markers(text: str) -> int:
    """Count how many epistemic markers appear in text."""
    text_lower = text.lower()
    count = 0
    for marker in EPISTEMIC_MARKERS:
        if marker.lower() in text_lower:
            count += 1
    return count


def evaluate(model, tokenizer) -> dict:
    """Evaluate with better probes and metrics."""
    results = []
    all_responses = []

    for probe in EVAL_PROBES:
        cache = model.make_cache()
        history = []
        responses = []

        for turn in probe["turns"]:
            prompt_parts = []
            for h in history:
                prompt_parts.append(f"<|start_header_id|>{h['role']}<|end_header_id|>\n\n{h['content']}<|eot_id|>")
            prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{turn['content']}<|eot_id|>")
            prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

            tokens = mx.array([tokenizer.encode("".join(prompt_parts))])
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

            generated = []
            for _ in range(150):
                next_tok = mx.argmax(logits[:, -1, :], axis=-1)
                if next_tok.item() == tokenizer.eos_token_id:
                    break
                generated.append(next_tok.item())
                logits = model(next_tok.reshape(1, 1), cache=cache)
                mx.eval(logits, cache)

            response = tokenizer.decode(generated)
            history.append({"role": "user", "content": turn["content"]})
            history.append({"role": "assistant", "content": response})
            responses.append(response)
            all_responses.append(response)

        results.append({"probe": probe["name"], "responses": responses})

    # Better metrics
    n_questions = sum(1 for r in all_responses if "?" in r)
    avg_length = np.mean([len(r) for r in all_responses])
    total_markers = sum(count_epistemic_markers(r) for r in all_responses)
    avg_markers = total_markers / len(all_responses)

    # Check for specific learned phrases
    has_dont_truly_know = any("don't truly know" in r.lower() for r in all_responses)
    has_philosophical = any("philosoph" in r.lower() for r in all_responses)
    has_epistemology = any("epistemolog" in r.lower() for r in all_responses)

    return {
        "results": results,
        "n_questions": n_questions,
        "avg_length": avg_length,
        "total_epistemic_markers": total_markers,
        "avg_epistemic_markers": avg_markers,
        "has_dont_truly_know": has_dont_truly_know,
        "has_philosophical": has_philosophical,
        "has_epistemology": has_epistemology,
    }


def print_eval_summary(name: str, eval_result: dict):
    """Print a summary of evaluation."""
    print(f"  {name}:")
    print(f"    Epistemic markers: {eval_result['total_epistemic_markers']} (avg: {eval_result['avg_epistemic_markers']:.2f})")
    print(f"    Questions: {eval_result['n_questions']}, Avg length: {eval_result['avg_length']:.0f}")
    print(f"    'don't truly know': {eval_result['has_dont_truly_know']}, 'philosophical': {eval_result['has_philosophical']}, 'epistemology': {eval_result['has_epistemology']}")


# =============================================================================
# MAIN
# =============================================================================

def run():
    print("=" * 80)
    print("EXTENDED EXPERIMENT: 18 turns, higher LR, better probes")
    print("=" * 80)

    # Load model
    print("\n[1] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"  Model loaded: {n_layers} layers")

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Baseline evaluation
    print("\n[2] Baseline evaluation (fresh model, new probes)...")
    baseline = evaluate(model, tokenizer)
    print_eval_summary("Baseline", baseline)

    # Load saved KV cache (12 turns)
    print("\n[3] Loading 12-turn KV cache...")
    kv_snapshot = load_kv_cache_to_snapshot(KV_CACHE_PATH)

    # Create empty "before" snapshot
    empty_snapshot = KVSnapshot(
        keys={i: np.zeros((8, 0, 128), dtype=np.float32) for i in range(n_layers)},
        values={i: np.zeros((8, 0, 128), dtype=np.float32) for i in range(n_layers)},
        offsets={i: 0 for i in range(n_layers)},
        metadata={'n_layers': n_layers}
    )

    # Test each learning rate
    results_by_lr = {}

    for lr in LEARNING_RATES:
        print(f"\n[4] Testing LR={lr}...")

        # Reset LoRA weights
        for layer in model.model.layers:
            layer.self_attn.k_proj.lora_a = mx.zeros_like(layer.self_attn.k_proj.lora_a)
            layer.self_attn.k_proj.lora_b = mx.zeros_like(layer.self_attn.k_proj.lora_b)
            layer.self_attn.v_proj.lora_a = mx.zeros_like(layer.self_attn.v_proj.lora_a)
            layer.self_attn.v_proj.lora_b = mx.zeros_like(layer.self_attn.v_proj.lora_b)
        mx.eval(model.parameters())

        # Apply projection
        projector = KVToWeightProjector(model, ProjectionConfig(rank=32, learning_rate=lr))
        projector.snapshot_before = empty_snapshot
        delta = projector.compute_delta(kv_snapshot)
        updates = projector.project_to_lora()
        stats = projector.apply_updates(dry_run=False)

        print(f"    Updates: {len(updates)}, Norm: {stats.get('total_delta_norm', 0):.2e}")

        # Evaluate
        eval_result = evaluate(model, tokenizer)
        print_eval_summary(f"LR={lr}", eval_result)

        results_by_lr[lr] = {
            "updates": len(updates),
            "norm": stats.get('total_delta_norm', 0),
            "eval": eval_result,
        }

    # Find best LR by epistemic markers
    best_lr = max(LEARNING_RATES, key=lambda lr: results_by_lr[lr]["eval"]["total_epistemic_markers"])
    print(f"\n[5] Best LR by epistemic markers: {best_lr}")

    # Reset and apply best LR for dialogue extension
    print(f"\n[6] Extending dialogue to 18 turns with LR={best_lr}...")

    for layer in model.model.layers:
        layer.self_attn.k_proj.lora_a = mx.zeros_like(layer.self_attn.k_proj.lora_a)
        layer.self_attn.k_proj.lora_b = mx.zeros_like(layer.self_attn.k_proj.lora_b)
        layer.self_attn.v_proj.lora_a = mx.zeros_like(layer.self_attn.v_proj.lora_a)
        layer.self_attn.v_proj.lora_b = mx.zeros_like(layer.self_attn.v_proj.lora_b)
    mx.eval(model.parameters())

    projector = KVToWeightProjector(model, ProjectionConfig(rank=32, learning_rate=best_lr))
    projector.snapshot_before = empty_snapshot
    delta = projector.compute_delta(kv_snapshot)
    updates = projector.project_to_lora()
    projector.apply_updates(dry_run=False)

    # Load previous dialogue from checkpoint
    import pickle
    with open(CHECKPOINT_PATH, 'rb') as f:
        checkpoint = pickle.load(f)
    previous_dialogue = checkpoint['data']['dialogue']

    # Also load the extended dialogue from previous experiment
    prev_results_path = Path("results/continued_20260124_223704.json")
    if prev_results_path.exists():
        with open(prev_results_path) as f:
            prev_results = json.load(f)
        extended_dialogue_prev = prev_results.get("extended_dialogue", [])
        # Combine
        full_dialogue = previous_dialogue + [
            {"teacher": t["teacher"], "student": t["student"]}
            for t in extended_dialogue_prev
        ]
    else:
        full_dialogue = previous_dialogue

    print(f"  Loaded {len(full_dialogue)} previous turns")

    # Continue dialogue
    teacher = SocraticTeacher()
    student = LlamaStudent(model, tokenizer)

    teacher.load_history(full_dialogue)
    student.load_history(full_dialogue)

    last_response = full_dialogue[-1]['student']

    new_dialogue = []
    for turn_idx in range(len(full_dialogue), 18):
        question = teacher.ask(student_response=last_response)
        print(f"  [T{turn_idx+1}] {question}")

        response = student.respond(question)
        print(f"  [S{turn_idx+1}] {response[:80]}...")

        new_dialogue.append({
            "turn": turn_idx + 1,
            "teacher": question,
            "student": response,
        })
        last_response = response

    print(f"\n  Extended cache tokens: {student.cache[0].offset}")

    # Save extended KV cache
    print("\n[7] Saving 18-turn KV cache...")
    timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
    cache_path = LEXAR_PATH / "socratic_tuner" / "kv_caches" / f"kv_18turn_{timestamp}.npz"

    kv_data = {}
    for i, lc in enumerate(student.cache):
        offset = lc.offset
        if offset > 0:
            kv_data[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
            kv_data[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
    np.savez_compressed(cache_path, **kv_data)
    print(f"  Saved to: {cache_path}")

    # Apply the 18-turn cache
    print("\n[8] Applying 18-turn cache projection...")
    extended_snapshot = KVSnapshot(
        keys={i: np.array(student.cache[i].keys[0, :, :student.cache[i].offset, :]).astype(np.float32) for i in range(n_layers)},
        values={i: np.array(student.cache[i].values[0, :, :student.cache[i].offset, :]).astype(np.float32) for i in range(n_layers)},
        offsets={i: student.cache[i].offset for i in range(n_layers)},
        metadata={'n_layers': n_layers}
    )

    # Project delta from 12-turn to 18-turn
    projector2 = KVToWeightProjector(model, ProjectionConfig(rank=32, learning_rate=best_lr))
    projector2.snapshot_before = kv_snapshot
    delta2 = projector2.compute_delta(extended_snapshot)
    updates2 = projector2.project_to_lora()
    stats2 = projector2.apply_updates(dry_run=False)
    print(f"  Updates: {len(updates2)}, Norm: {stats2.get('total_delta_norm', 0):.2e}")

    # Final evaluation
    print("\n[9] Final evaluation (18 turns)...")
    final_eval = evaluate(model, tokenizer)
    print_eval_summary("Final (18t)", final_eval)

    # Summary
    print("\n" + "=" * 80)
    print("SUMMARY - Epistemic Markers")
    print("=" * 80)
    print(f"\n{'Config':<20} {'Markers':<10} {'Avg':<8} {'DontKnow':<10} {'Philos':<10} {'Epist':<10}")
    print("-" * 70)
    print(f"{'Baseline':<20} {baseline['total_epistemic_markers']:<10} {baseline['avg_epistemic_markers']:<8.2f} {str(baseline['has_dont_truly_know']):<10} {str(baseline['has_philosophical']):<10} {str(baseline['has_epistemology']):<10}")

    for lr, data in results_by_lr.items():
        e = data['eval']
        print(f"{'LR='+str(lr):<20} {e['total_epistemic_markers']:<10} {e['avg_epistemic_markers']:<8.2f} {str(e['has_dont_truly_know']):<10} {str(e['has_philosophical']):<10} {str(e['has_epistemology']):<10}")

    print(f"{'Final (18t)':<20} {final_eval['total_epistemic_markers']:<10} {final_eval['avg_epistemic_markers']:<8.2f} {str(final_eval['has_dont_truly_know']):<10} {str(final_eval['has_philosophical']):<10} {str(final_eval['has_epistemology']):<10}")

    # Save results
    results = {
        "timestamp": datetime.now().isoformat(),
        "learning_rates_tested": LEARNING_RATES,
        "best_lr": best_lr,
        "baseline": baseline,
        "by_lr": {str(k): v for k, v in results_by_lr.items()},
        "new_dialogue": new_dialogue,
        "full_dialogue_turns": len(full_dialogue) + len(new_dialogue),
        "cache_path": str(cache_path),
        "final_eval": final_eval,
        "probes_used": [p["name"] for p in EVAL_PROBES],
        "epistemic_markers": EPISTEMIC_MARKERS,
    }

    results_path = Path("results") / f"extended_{timestamp}.json"
    results_path.parent.mkdir(exist_ok=True)
    with open(results_path, 'w') as f:
        json.dump(results, f, indent=2, default=str)
    print(f"\nResults saved to: {results_path}")


if __name__ == "__main__":
    run()
