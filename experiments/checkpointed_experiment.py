#!/usr/bin/env python3
"""
Checkpointed Socratic Experiment

Key features:
- Saves checkpoint after EACH phase to Lexar
- Can resume from any phase
- Proper error handling with try/except
- Faster iteration (configurable turns/probes)
"""

import os
import sys
import json
import pickle
import traceback
from datetime import datetime
from pathlib import Path

sys.stdout.reconfigure(line_buffering=True)
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

import anthropic
from kv_to_weights import KVToWeightProjector, ProjectionConfig


# =============================================================================
# CONFIGURATION
# =============================================================================

# Storage paths
LEXAR_PATH = Path("$MODELS_DIR")
CHECKPOINT_DIR = LEXAR_PATH / "socratic_tuner" / "checkpoints"
RESULTS_DIR = Path("results")

# Quick test mode (fewer probes, fewer turns)
QUICK_MODE = True

if QUICK_MODE:
    N_PROBES = 2  # Instead of 5
    N_DIALOGUE_TURNS = 6  # Instead of 12
else:
    N_PROBES = 5
    N_DIALOGUE_TURNS = 12


# =============================================================================
# DISCOURSE PROBES
# =============================================================================

DISCOURSE_PROBES = [
    {
        "name": "certainty_inquiry",
        "turns": [
            {"role": "user", "content": "What are you absolutely certain about?"},
            {"role": "user", "content": "How do you know that with certainty?"},
        ]
    },
    {
        "name": "knowledge_limits",
        "turns": [
            {"role": "user", "content": "What do you know about consciousness?"},
            {"role": "user", "content": "What's the difference between knowing that and just believing it?"},
        ]
    },
    {
        "name": "understanding_depth",
        "turns": [
            {"role": "user", "content": "Explain gravity to me."},
            {"role": "user", "content": "What would you ask if you wanted to understand it more deeply?"},
        ]
    },
    {
        "name": "belief_examination",
        "turns": [
            {"role": "user", "content": "What do you believe about truth?"},
            {"role": "user", "content": "How would you examine that belief?"},
        ]
    },
    {
        "name": "method_reflection",
        "turns": [
            {"role": "user", "content": "How do you approach a question you don't know the answer to?"},
            {"role": "user", "content": "Why that approach rather than another?"},
        ]
    },
][:N_PROBES]


# =============================================================================
# CHECKPOINT MANAGEMENT
# =============================================================================

def get_checkpoint_path(experiment_id: str) -> Path:
    """Get path for checkpoint file."""
    CHECKPOINT_DIR.mkdir(parents=True, exist_ok=True)
    return CHECKPOINT_DIR / f"checkpoint_{experiment_id}.pkl"


def save_checkpoint(experiment_id: str, phase: str, data: dict):
    """Save checkpoint after each phase."""
    checkpoint_path = get_checkpoint_path(experiment_id)

    checkpoint = {
        "experiment_id": experiment_id,
        "phase": phase,
        "timestamp": datetime.now().isoformat(),
        "data": data,
    }

    with open(checkpoint_path, 'wb') as f:
        pickle.dump(checkpoint, f)

    print(f"[CHECKPOINT] Saved phase '{phase}' to {checkpoint_path}")
    return checkpoint_path


def load_checkpoint(experiment_id: str) -> dict:
    """Load checkpoint if exists."""
    checkpoint_path = get_checkpoint_path(experiment_id)

    if not checkpoint_path.exists():
        return None

    with open(checkpoint_path, 'rb') as f:
        checkpoint = pickle.load(f)

    print(f"[CHECKPOINT] Loaded from phase '{checkpoint['phase']}'")
    return checkpoint


# =============================================================================
# SOCRATIC TEACHER
# =============================================================================

SOCRATIC_SYSTEM_PROMPT = """You are a Socratic teacher. Your role is to help the student discover understanding through questions, not explanations.

RULES:
1. Ask ONE question at a time
2. Base your question on what the student just said
3. Do NOT explain, lecture, or frame
4. Keep questions short (under 20 words)"""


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


# =============================================================================
# LLAMA STUDENT
# =============================================================================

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


# =============================================================================
# DISCOURSE EVALUATION
# =============================================================================

def evaluate_discourse(model, tokenizer, probe: dict, max_tokens: int = 100) -> dict:
    cache = model.make_cache()
    history = []
    responses = []

    for turn in probe["turns"]:
        prompt_parts = []
        for h in history:
            prompt_parts.append(f"<|start_header_id|>{h['role']}<|end_header_id|>\n\n{h['content']}<|eot_id|>")

        prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{turn['content']}<|eot_id|>")
        prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

        full_prompt = "".join(prompt_parts)
        tokens = mx.array([tokenizer.encode(full_prompt)])

        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        generated = []
        for _ in range(max_tokens):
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

    return {"probe_name": probe["name"], "responses": responses}


def analyze_patterns(results: list) -> dict:
    """Simple pattern analysis."""
    all_responses = [r for result in results for r in result["responses"]]

    n_questions = sum(1 for r in all_responses if "?" in r)
    avg_length = np.mean([len(r) for r in all_responses])

    return {
        "n_questions": n_questions,
        "avg_length": avg_length,
        "n_responses": len(all_responses),
    }


# =============================================================================
# MAIN EXPERIMENT
# =============================================================================

def run_experiment(
    experiment_id: str = None,
    resume: bool = False,
):
    """Run the experiment with checkpointing."""

    experiment_id = experiment_id or datetime.now().strftime('%Y%m%d_%H%M%S')

    print("=" * 80)
    print(f"CHECKPOINTED SOCRATIC EXPERIMENT")
    print(f"ID: {experiment_id}")
    print(f"Quick mode: {QUICK_MODE}")
    print("=" * 80)

    # Check for existing checkpoint
    checkpoint = None
    if resume:
        checkpoint = load_checkpoint(experiment_id)

    completed_phases = checkpoint["data"].get("completed_phases", []) if checkpoint else []
    results = checkpoint["data"] if checkpoint else {}

    # =========================================================================
    # PHASE 0: LOAD MODEL
    # =========================================================================
    print("\n[PHASE 0] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"  Model loaded: {n_layers} layers")

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })
    print("  LoRA layers initialized")

    # =========================================================================
    # PHASE 1: BASELINE
    # =========================================================================
    if "phase1_baseline" not in completed_phases:
        print("\n[PHASE 1] Baseline discourse evaluation...")
        try:
            baseline_results = []
            for i, probe in enumerate(DISCOURSE_PROBES):
                print(f"  Probe {i+1}/{len(DISCOURSE_PROBES)}: {probe['name']}", flush=True)
                result = evaluate_discourse(model, tokenizer, probe)
                baseline_results.append(result)
                print(f"    Responses: {len(result['responses'])}")

            results["baseline"] = baseline_results
            results["baseline_patterns"] = analyze_patterns(baseline_results)
            completed_phases.append("phase1_baseline")
            results["completed_phases"] = completed_phases
            save_checkpoint(experiment_id, "phase1_baseline", results)

        except Exception as e:
            print(f"  ERROR in Phase 1: {e}")
            traceback.print_exc()
            save_checkpoint(experiment_id, "phase1_error", results)
            raise
    else:
        print("\n[PHASE 1] Baseline - loaded from checkpoint")

    # =========================================================================
    # PHASE 2: DIALOGUE
    # =========================================================================
    if "phase2_dialogue" not in completed_phases:
        print("\n[PHASE 2] Real Socratic dialogue...")
        try:
            teacher = SocraticTeacher()
            student = LlamaStudent(model, tokenizer)

            # Initialize projector with snapshot
            projector = KVToWeightProjector(model, ProjectionConfig(
                rank=32, learning_rate=0.1,
            ))

            # Initial forward to populate cache
            init_prompt = "<|start_header_id|>user<|end_header_id|>\n\nHello<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\nHello"
            init_tokens = mx.array([tokenizer.encode(init_prompt)])
            student.cache = model.make_cache()
            logits = model(init_tokens, cache=student.cache)
            mx.eval(logits, student.cache)
            projector.snapshot(student.cache, label="before")

            topic = "the nature of knowledge and certainty"
            question = teacher.ask(topic=topic)
            print(f"  [T1] {question}")

            dialogue_transcript = []
            for turn in range(N_DIALOGUE_TURNS):
                response = student.respond(question)
                print(f"  [S{turn+1}] {response[:80]}...")

                dialogue_transcript.append({
                    "turn": turn + 1,
                    "teacher": question,
                    "student": response,
                })

                if turn < N_DIALOGUE_TURNS - 1:
                    question = teacher.ask(student_response=response)
                    print(f"  [T{turn+2}] {question}")

            print(f"  Dialogue complete. Cache tokens: {student.cache[0].offset}")

            # Save KV cache to Lexar
            if LEXAR_PATH.exists():
                cache_dir = LEXAR_PATH / "socratic_tuner" / "kv_caches"
                cache_dir.mkdir(parents=True, exist_ok=True)
                cache_path = cache_dir / f"kv_{experiment_id}.npz"

                print(f"  Saving KV cache to Lexar...")
                kv_data = {}
                for i, lc in enumerate(student.cache):
                    offset = lc.offset
                    if offset > 0:
                        kv_data[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
                        kv_data[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
                np.savez_compressed(cache_path, **kv_data)
                print(f"    Saved to: {cache_path}")
                results["kv_cache_path"] = str(cache_path)

            results["dialogue"] = dialogue_transcript
            results["n_cache_tokens"] = student.cache[0].offset
            results["projector"] = projector  # Keep for Phase 3
            results["student_cache"] = student.cache
            completed_phases.append("phase2_dialogue")
            results["completed_phases"] = completed_phases
            save_checkpoint(experiment_id, "phase2_dialogue", results)

        except Exception as e:
            print(f"  ERROR in Phase 2: {e}")
            traceback.print_exc()
            save_checkpoint(experiment_id, "phase2_error", results)
            raise
    else:
        print("\n[PHASE 2] Dialogue - loaded from checkpoint")

    # =========================================================================
    # PHASE 3: PROJECTION
    # =========================================================================
    if "phase3_projection" not in completed_phases:
        print("\n[PHASE 3] Project KV to LoRA...")
        try:
            projector = results.get("projector")
            student_cache = results.get("student_cache")

            if projector is None:
                print("  ERROR: No projector from Phase 2")
                raise ValueError("Missing projector")

            delta = projector.compute_delta(student_cache)
            print(f"  Active layers: {len(delta.active_layers)}")
            print(f"  Key delta: {delta.total_key_delta:.2f}")

            updates = projector.project_to_lora()
            print(f"  Generated {len(updates)} updates")

            if updates:
                stats = projector.apply_updates(dry_run=False)
                print(f"  Applied. Norm: {stats.get('total_delta_norm', 0):.4e}")
                results["projection_stats"] = stats

            completed_phases.append("phase3_projection")
            results["completed_phases"] = completed_phases
            # Don't save projector/cache (too large) - just save results
            results_for_save = {k: v for k, v in results.items() if k not in ["projector", "student_cache"]}
            save_checkpoint(experiment_id, "phase3_projection", results_for_save)

        except Exception as e:
            print(f"  ERROR in Phase 3: {e}")
            traceback.print_exc()
            save_checkpoint(experiment_id, "phase3_error", results)
            raise
    else:
        print("\n[PHASE 3] Projection - loaded from checkpoint")

    # =========================================================================
    # PHASE 4: POST EVALUATION
    # =========================================================================
    if "phase4_post" not in completed_phases:
        print("\n[PHASE 4] Post-training evaluation...")
        try:
            post_results = []
            for i, probe in enumerate(DISCOURSE_PROBES):
                print(f"  Probe {i+1}/{len(DISCOURSE_PROBES)}: {probe['name']}", flush=True)
                result = evaluate_discourse(model, tokenizer, probe)
                post_results.append(result)
                print(f"    Responses: {len(result['responses'])}")

            results["post"] = post_results
            results["post_patterns"] = analyze_patterns(post_results)
            completed_phases.append("phase4_post")
            results["completed_phases"] = completed_phases

        except Exception as e:
            print(f"  ERROR in Phase 4: {e}")
            traceback.print_exc()
            save_checkpoint(experiment_id, "phase4_error", results)
            raise
    else:
        print("\n[PHASE 4] Post - loaded from checkpoint")

    # =========================================================================
    # FINAL RESULTS
    # =========================================================================
    print("\n" + "=" * 80)
    print("RESULTS")
    print("=" * 80)

    baseline_patterns = results.get("baseline_patterns", {})
    post_patterns = results.get("post_patterns", {})

    print(f"\nBaseline: {baseline_patterns}")
    print(f"Post:     {post_patterns}")

    if baseline_patterns and post_patterns:
        print(f"\nChanges:")
        print(f"  Questions: {post_patterns.get('n_questions', 0) - baseline_patterns.get('n_questions', 0):+d}")
        print(f"  Avg Length: {post_patterns.get('avg_length', 0) - baseline_patterns.get('avg_length', 0):+.1f}")

    # Save final results
    results_for_save = {k: v for k, v in results.items() if k not in ["projector", "student_cache"]}

    RESULTS_DIR.mkdir(exist_ok=True)
    results_path = RESULTS_DIR / f"experiment_{experiment_id}.json"
    with open(results_path, 'w') as f:
        json.dump(results_for_save, f, indent=2, default=str)
    print(f"\nResults saved to: {results_path}")

    # Final checkpoint
    save_checkpoint(experiment_id, "complete", results_for_save)

    print("\n" + "=" * 80)
    print("EXPERIMENT COMPLETE")
    print("=" * 80)

    return results


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("--id", type=str, help="Experiment ID")
    parser.add_argument("--resume", action="store_true", help="Resume from checkpoint")
    args = parser.parse_args()

    run_experiment(
        experiment_id=args.id,
        resume=args.resume,
    )
