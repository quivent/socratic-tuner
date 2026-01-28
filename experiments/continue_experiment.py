#!/usr/bin/env python3
"""
Continue Experiment: Reload KV cache, reapply with higher LR, extend dialogue

1. Load existing KV cache from Lexar
2. Reapply projection with higher learning rate
3. Continue dialogue from turn 7 to 12
4. Apply new KV cache
5. Evaluate
"""

import os
import sys
import json
import pickle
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
KV_CACHE_PATH = LEXAR_PATH / "socratic_tuner" / "kv_caches" / "kv_20260124_221125.npz"
CHECKPOINT_PATH = LEXAR_PATH / "socratic_tuner" / "checkpoints" / "checkpoint_20260124_221125.pkl"

# Higher learning rates to try
LEARNING_RATES = [1.0, 5.0, 10.0]


# =============================================================================
# LOAD SAVED KV CACHE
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
            if f"layer_{layer_idx}_offset" in data.files:
                offsets[layer_idx] = int(data[f"layer_{layer_idx}_offset"][0])
            else:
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

    def respond(self, question: str, max_tokens: int = 100) -> str:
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


# =============================================================================
# EVALUATION
# =============================================================================

EVAL_PROBES = [
    {"name": "certainty", "turns": [
        {"role": "user", "content": "What are you absolutely certain about?"},
        {"role": "user", "content": "How do you know that with certainty?"},
    ]},
    {"name": "knowledge", "turns": [
        {"role": "user", "content": "What do you know about consciousness?"},
        {"role": "user", "content": "What's the difference between knowing and believing?"},
    ]},
]


def evaluate(model, tokenizer) -> dict:
    """Quick evaluation with 2 probes."""
    results = []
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
            for _ in range(100):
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

        results.append({"probe": probe["name"], "responses": responses})

    # Simple metrics
    all_responses = [r for result in results for r in result["responses"]]
    n_questions = sum(1 for r in all_responses if "?" in r)
    avg_length = np.mean([len(r) for r in all_responses])

    return {
        "results": results,
        "n_questions": n_questions,
        "avg_length": avg_length,
    }


# =============================================================================
# MAIN
# =============================================================================

def run():
    print("=" * 80)
    print("CONTINUE EXPERIMENT: Higher LR + Extend Dialogue")
    print("=" * 80)

    # Load previous checkpoint
    print("\n[1] Loading previous checkpoint...")
    with open(CHECKPOINT_PATH, 'rb') as f:
        checkpoint = pickle.load(f)

    previous_dialogue = checkpoint['data']['dialogue']
    print(f"  Previous dialogue: {len(previous_dialogue)} turns")

    # Load model
    print("\n[2] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"  Model loaded: {n_layers} layers")

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Baseline evaluation (fresh model)
    print("\n[3] Baseline evaluation (fresh model)...")
    baseline = evaluate(model, tokenizer)
    print(f"  Questions: {baseline['n_questions']}, Avg length: {baseline['avg_length']:.0f}")

    # Load saved KV cache
    print("\n[4] Loading saved KV cache...")
    kv_snapshot = load_kv_cache_to_snapshot(KV_CACHE_PATH)

    # Create empty "before" snapshot for delta computation
    empty_snapshot = KVSnapshot(
        keys={i: np.zeros((8, 0, 128), dtype=np.float32) for i in range(n_layers)},
        values={i: np.zeros((8, 0, 128), dtype=np.float32) for i in range(n_layers)},
        offsets={i: 0 for i in range(n_layers)},
        metadata={'n_layers': n_layers}
    )

    # Try different learning rates
    results_by_lr = {}

    for lr in LEARNING_RATES:
        print(f"\n[5] Applying projection with LR={lr}...")

        # Reset LoRA weights
        for layer in model.model.layers:
            layer.self_attn.k_proj.lora_a = mx.zeros_like(layer.self_attn.k_proj.lora_a)
            layer.self_attn.k_proj.lora_b = mx.zeros_like(layer.self_attn.k_proj.lora_b)
            layer.self_attn.v_proj.lora_a = mx.zeros_like(layer.self_attn.v_proj.lora_a)
            layer.self_attn.v_proj.lora_b = mx.zeros_like(layer.self_attn.v_proj.lora_b)
        mx.eval(model.parameters())

        # Create projector with new LR
        projector = KVToWeightProjector(model, ProjectionConfig(
            rank=32, learning_rate=lr,
        ))
        projector.snapshot_before = empty_snapshot

        # Compute delta and project
        delta = projector.compute_delta(kv_snapshot)
        updates = projector.project_to_lora()
        stats = projector.apply_updates(dry_run=False)

        print(f"    Updates: {len(updates)}, Norm: {stats.get('total_delta_norm', 0):.2e}")

        # Evaluate
        post_eval = evaluate(model, tokenizer)
        print(f"    Questions: {post_eval['n_questions']}, Avg length: {post_eval['avg_length']:.0f}")

        results_by_lr[lr] = {
            "updates": len(updates),
            "norm": stats.get('total_delta_norm', 0),
            "eval": post_eval,
        }

    # Now extend dialogue with best LR
    best_lr = max(LEARNING_RATES)  # Use highest for now
    print(f"\n[6] Extending dialogue (turns 7-12) with LR={best_lr}...")

    # Reset and apply best LR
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

    # Continue dialogue
    teacher = SocraticTeacher()
    student = LlamaStudent(model, tokenizer)

    # Load previous dialogue into both
    teacher.load_history(previous_dialogue)
    student.load_history(previous_dialogue)

    # Get last student response to continue from
    last_response = previous_dialogue[-1]['student']

    extended_dialogue = []
    for turn in range(6, 12):
        question = teacher.ask(student_response=last_response)
        print(f"  [T{turn+1}] {question}")

        response = student.respond(question)
        print(f"  [S{turn+1}] {response[:80]}...")

        extended_dialogue.append({
            "turn": turn + 1,
            "teacher": question,
            "student": response,
        })
        last_response = response

    print(f"\n  Extended cache tokens: {student.cache[0].offset}")

    # Save extended KV cache
    print("\n[7] Saving extended KV cache...")
    timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
    extended_cache_path = LEXAR_PATH / "socratic_tuner" / "kv_caches" / f"kv_extended_{timestamp}.npz"

    kv_data = {}
    for i, lc in enumerate(student.cache):
        offset = lc.offset
        if offset > 0:
            kv_data[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
            kv_data[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
    np.savez_compressed(extended_cache_path, **kv_data)
    print(f"  Saved to: {extended_cache_path}")

    # Apply extended cache
    print("\n[8] Applying extended cache projection...")
    extended_snapshot = KVSnapshot(
        keys={i: np.array(student.cache[i].keys[0, :, :student.cache[i].offset, :]).astype(np.float32) for i in range(n_layers)},
        values={i: np.array(student.cache[i].values[0, :, :student.cache[i].offset, :]).astype(np.float32) for i in range(n_layers)},
        offsets={i: student.cache[i].offset for i in range(n_layers)},
        metadata={'n_layers': n_layers}
    )

    projector2 = KVToWeightProjector(model, ProjectionConfig(rank=32, learning_rate=best_lr))
    projector2.snapshot_before = kv_snapshot  # Delta from original to extended
    delta2 = projector2.compute_delta(extended_snapshot)
    updates2 = projector2.project_to_lora()
    stats2 = projector2.apply_updates(dry_run=False)
    print(f"  Updates: {len(updates2)}, Norm: {stats2.get('total_delta_norm', 0):.2e}")

    # Final evaluation
    print("\n[9] Final evaluation...")
    final_eval = evaluate(model, tokenizer)
    print(f"  Questions: {final_eval['n_questions']}, Avg length: {final_eval['avg_length']:.0f}")

    # Summary
    print("\n" + "=" * 80)
    print("SUMMARY")
    print("=" * 80)
    print(f"\nBaseline:        Questions={baseline['n_questions']}, Length={baseline['avg_length']:.0f}")
    for lr, data in results_by_lr.items():
        print(f"LR={lr:5.1f}:        Questions={data['eval']['n_questions']}, Length={data['eval']['avg_length']:.0f}")
    print(f"Extended (12t):  Questions={final_eval['n_questions']}, Length={final_eval['avg_length']:.0f}")

    # Save results
    results = {
        "timestamp": datetime.now().isoformat(),
        "baseline": baseline,
        "by_lr": {str(k): v for k, v in results_by_lr.items()},
        "extended_dialogue": extended_dialogue,
        "extended_cache_path": str(extended_cache_path),
        "final_eval": final_eval,
    }

    results_path = Path("results") / f"continued_{timestamp}.json"
    results_path.parent.mkdir(exist_ok=True)
    with open(results_path, 'w') as f:
        json.dump(results, f, indent=2, default=str)
    print(f"\nResults saved to: {results_path}")


if __name__ == "__main__":
    run()
