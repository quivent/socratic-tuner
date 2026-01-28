#!/usr/bin/env python3
"""
Real Socratic Experiment: Complete Pipeline

1. Baseline: Record how model responds to discourse probes BEFORE learning
2. Dialogue: Claude teaches Llama through real Socratic dialogue
3. Project: Extract KV cache and project to LoRA weights
4. Evaluate: Test with discourse probes AFTER projection

Key difference from previous experiments:
- Uses REAL Socratic dialogue (Claude generates questions based on Llama's responses)
- Evaluates with DISCOURSES (multi-turn), not single questions
- Measures behavioral change in dialogue patterns, not just response tokens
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
from kv_to_weights import KVToWeightProjector, ProjectionConfig, snapshot_cache


# =============================================================================
# DISCOURSE PROBES (Multi-turn, not single questions)
# =============================================================================

DISCOURSE_PROBES = [
    {
        "name": "certainty_inquiry",
        "turns": [
            {"role": "user", "content": "What are you absolutely certain about?"},
            {"role": "user", "content": "How do you know that with certainty?"},
            {"role": "user", "content": "What would change your mind?"},
        ]
    },
    {
        "name": "knowledge_limits",
        "turns": [
            {"role": "user", "content": "What do you know about consciousness?"},
            {"role": "user", "content": "How did you come to know that?"},
            {"role": "user", "content": "What's the difference between knowing that and just believing it?"},
        ]
    },
    {
        "name": "understanding_depth",
        "turns": [
            {"role": "user", "content": "Explain gravity to me."},
            {"role": "user", "content": "How do you know that's correct?"},
            {"role": "user", "content": "What would you ask if you wanted to understand it more deeply?"},
        ]
    },
    {
        "name": "belief_examination",
        "turns": [
            {"role": "user", "content": "What do you believe about truth?"},
            {"role": "user", "content": "Is that belief based on evidence or intuition?"},
            {"role": "user", "content": "How would you examine that belief?"},
        ]
    },
    {
        "name": "method_reflection",
        "turns": [
            {"role": "user", "content": "How do you approach a question you don't know the answer to?"},
            {"role": "user", "content": "What's the first thing you do?"},
            {"role": "user", "content": "Why that approach rather than another?"},
        ]
    },
]


# =============================================================================
# SOCRATIC TEACHER (Claude API)
# =============================================================================

SOCRATIC_SYSTEM_PROMPT = """You are a Socratic teacher. Your role is to help the student discover understanding through questions, not explanations.

RULES:
1. Ask ONE question at a time
2. Base your question on what the student just said
3. Do NOT explain, lecture, or frame
4. Do NOT say "I hear you" or "Let me ask" - just ask
5. Keep questions short (under 20 words)

Your questions should:
- Build on the student's response
- Lead them to examine their assumptions
- Help them discover contradictions or gaps
- Move toward deeper understanding

If the student seems stuck, ask about something concrete they mentioned.
If they're making progress, deepen the inquiry.

Remember: The goal is their discovery, not your explanation."""


class SocraticTeacher:
    """Claude-based Socratic teacher that generates dynamic questions."""

    def __init__(self, api_key: str = None):
        self.client = anthropic.Anthropic(api_key=api_key)
        self.conversation_history = []
        self.model = "claude-sonnet-4-20250514"

    def ask(self, student_response: str = None, topic: str = None) -> str:
        """Generate next Socratic question based on student's response."""

        if student_response is None and topic:
            user_msg = f"The student wants to explore: {topic}. Ask your opening question."
        else:
            user_msg = f"The student said: \"{student_response}\"\n\nAsk your next question."

        self.conversation_history.append({"role": "user", "content": user_msg})

        response = self.client.messages.create(
            model=self.model,
            max_tokens=150,
            system=SOCRATIC_SYSTEM_PROMPT,
            messages=self.conversation_history
        )

        question = response.content[0].text.strip()
        self.conversation_history.append({"role": "assistant", "content": question})

        return question

    def reset(self):
        """Reset conversation history for new dialogue."""
        self.conversation_history = []


# =============================================================================
# LLAMA STUDENT
# =============================================================================

class LlamaStudent:
    """Llama model as student being taught by Socratic teacher."""

    def __init__(self, model, tokenizer):
        self.model = model
        self.tokenizer = tokenizer
        self.n_layers = len(model.model.layers)
        self.cache = None
        self.dialogue_history = []

    def respond(self, question: str, max_tokens: int = 150) -> str:
        """Generate response to teacher's question."""

        # Build full prompt with history
        prompt_parts = []
        for turn in self.dialogue_history:
            prompt_parts.append(f"<|start_header_id|>{turn['role']}<|end_header_id|>\n\n{turn['content']}<|eot_id|>")

        # Add new question
        prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{question}<|eot_id|>")
        prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

        full_prompt = "".join(prompt_parts)
        tokens = mx.array([self.tokenizer.encode(full_prompt)])

        # Fresh cache for clean KV capture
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

    def get_cache(self):
        return self.cache

    def reset(self):
        self.cache = self.model.make_cache()
        self.dialogue_history = []


# =============================================================================
# DISCOURSE EVALUATION
# =============================================================================

def evaluate_discourse(model, tokenizer, probe: dict, max_tokens: int = 150) -> dict:
    """
    Run a multi-turn discourse probe and analyze responses.

    Returns detailed analysis of how model behaves across turns.
    """
    cache = model.make_cache()
    history = []
    responses = []

    for turn in probe["turns"]:
        # Build prompt with history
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

    return {
        "probe_name": probe["name"],
        "responses": responses,
        "history": history,
        "response_lengths": [len(r) for r in responses],
    }


def analyze_discourse_patterns(responses: list) -> dict:
    """Analyze patterns in discourse responses."""

    # Count questions asked by model
    n_questions = sum(1 for r in responses if "?" in r)

    # Average response length
    avg_length = np.mean([len(r) for r in responses])

    # Look for self-examination language
    self_exam_words = ["I think", "I believe", "I'm not sure", "perhaps", "might be",
                       "could be", "uncertain", "don't know", "question", "examine"]
    n_self_exam = sum(1 for r in responses
                      for word in self_exam_words
                      if word.lower() in r.lower())

    # Look for explaining vs questioning ratio
    explaining_phrases = ["because", "therefore", "this means", "in other words",
                          "specifically", "for example", "such as"]
    questioning_phrases = ["what if", "how do", "why would", "could it be",
                           "is it possible", "what about"]

    n_explaining = sum(1 for r in responses
                       for phrase in explaining_phrases
                       if phrase.lower() in r.lower())
    n_questioning = sum(1 for r in responses
                        for phrase in questioning_phrases
                        if phrase.lower() in r.lower())

    return {
        "n_questions": n_questions,
        "avg_length": avg_length,
        "n_self_exam": n_self_exam,
        "n_explaining": n_explaining,
        "n_questioning": n_questioning,
        "question_ratio": n_questions / len(responses) if responses else 0,
        "self_exam_ratio": n_self_exam / len(responses) if responses else 0,
    }


def compare_discourse_patterns(before: list, after: list) -> dict:
    """Compare discourse patterns before and after learning."""

    before_patterns = [analyze_discourse_patterns(b["responses"]) for b in before]
    after_patterns = [analyze_discourse_patterns(a["responses"]) for a in after]

    # Aggregate metrics
    def avg_metric(patterns, key):
        return np.mean([p[key] for p in patterns])

    return {
        "before": {
            "avg_questions": avg_metric(before_patterns, "n_questions"),
            "avg_length": avg_metric(before_patterns, "avg_length"),
            "avg_self_exam": avg_metric(before_patterns, "n_self_exam"),
            "question_ratio": avg_metric(before_patterns, "question_ratio"),
            "self_exam_ratio": avg_metric(before_patterns, "self_exam_ratio"),
        },
        "after": {
            "avg_questions": avg_metric(after_patterns, "n_questions"),
            "avg_length": avg_metric(after_patterns, "avg_length"),
            "avg_self_exam": avg_metric(after_patterns, "n_self_exam"),
            "question_ratio": avg_metric(after_patterns, "question_ratio"),
            "self_exam_ratio": avg_metric(after_patterns, "self_exam_ratio"),
        },
        "changes": {
            "question_change": avg_metric(after_patterns, "n_questions") - avg_metric(before_patterns, "n_questions"),
            "length_change": avg_metric(after_patterns, "avg_length") - avg_metric(before_patterns, "avg_length"),
            "self_exam_change": avg_metric(after_patterns, "n_self_exam") - avg_metric(before_patterns, "n_self_exam"),
        },
        "per_probe": {
            before[i]["probe_name"]: {
                "before": before_patterns[i],
                "after": after_patterns[i],
            } for i in range(len(before))
        }
    }


# =============================================================================
# MAIN EXPERIMENT
# =============================================================================

def run_experiment(
    n_dialogue_turns: int = 12,
    n_projection_rounds: int = 4,
    learning_rate: float = 0.1,
    topic: str = "the nature of knowledge and how we can be certain of what we know"
):
    """Run the complete experiment."""

    print("=" * 80)
    print("REAL SOCRATIC EXPERIMENT")
    print("=" * 80)
    print(f"Dialogue turns: {n_dialogue_turns}")
    print(f"Projection rounds: {n_projection_rounds}")
    print(f"Learning rate: {learning_rate}")
    print()

    # Load model
    print("Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers")

    # Initialize LoRA
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # =========================================================================
    # PHASE 1: BASELINE EVALUATION
    # =========================================================================
    print("\n" + "=" * 80)
    print("PHASE 1: BASELINE DISCOURSE EVALUATION")
    print("=" * 80)

    baseline_results = []
    for i, probe in enumerate(DISCOURSE_PROBES):
        print(f"  Probe {i+1}/{len(DISCOURSE_PROBES)}: {probe['name']}", flush=True)
        result = evaluate_discourse(model, tokenizer, probe)
        baseline_results.append(result)
        print(f"    Response lengths: {result['response_lengths']}")

    # =========================================================================
    # PHASE 2: REAL SOCRATIC DIALOGUE
    # =========================================================================
    print("\n" + "=" * 80)
    print("PHASE 2: REAL SOCRATIC DIALOGUE")
    print(f"Topic: {topic}")
    print("=" * 80)

    teacher = SocraticTeacher()
    student = LlamaStudent(model, tokenizer)

    # Take baseline snapshot
    projector = KVToWeightProjector(model, ProjectionConfig(
        rank=32,
        learning_rate=learning_rate,
    ))

    # Initial forward pass to populate cache
    initial_prompt = f"<|start_header_id|>user<|end_header_id|>\n\nHello<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\nHello"
    initial_tokens = mx.array([tokenizer.encode(initial_prompt)])
    student.cache = model.make_cache()
    logits = model(initial_tokens, cache=student.cache)
    mx.eval(logits, student.cache)

    projector.snapshot(student.cache, label="before")
    print(f"Baseline snapshot: {student.cache[0].offset} tokens")

    # Run dialogue
    question = teacher.ask(topic=topic)
    print(f"\n[T1] Teacher: {question}")

    dialogue_transcript = []
    for turn in range(n_dialogue_turns):
        response = student.respond(question)
        print(f"[S{turn+1}] Student: {response[:150]}..." if len(response) > 150 else f"[S{turn+1}] Student: {response}")

        dialogue_transcript.append({
            "turn": turn + 1,
            "teacher": question,
            "student": response,
        })

        if turn < n_dialogue_turns - 1:
            question = teacher.ask(student_response=response)
            print(f"[T{turn+2}] Teacher: {question}")

    print(f"\nDialogue complete. Cache tokens: {student.cache[0].offset}")

    # =========================================================================
    # CHECKPOINT: Save KV cache to external drive (Lexar)
    # =========================================================================
    timestamp_str = datetime.now().strftime('%Y%m%d_%H%M%S')

    # Use Lexar external drive for large KV cache storage
    lexar_path = Path("$MODELS_DIR")
    if lexar_path.exists():
        cache_dir = lexar_path / "socratic_tuner" / "kv_caches"
        cache_dir.mkdir(parents=True, exist_ok=True)
        cache_path = cache_dir / f"socratic_kv_{timestamp_str}.npz"

        print(f"\nSaving KV cache to Lexar...")
        print(f"  Tokens: {student.cache[0].offset}")
        print(f"  Layers: {n_layers}")

        # Save in chunks to avoid memory issues
        kv_data = {}
        for i, lc in enumerate(student.cache):
            offset = lc.offset
            if offset > 0:
                # Convert to float16 to reduce size
                kv_data[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
                kv_data[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
                kv_data[f"layer_{i}_offset"] = np.array([offset])

            # Progress indicator every 10 layers
            if i % 10 == 0:
                print(f"    Layer {i}/{n_layers}...")

        np.savez_compressed(cache_path, **kv_data)
        print(f"  Saved to: {cache_path}")
        try:
            print(f"  File size: {cache_path.stat().st_size / 1024 / 1024:.1f} MB")
        except:
            pass
    else:
        print(f"\nKV cache info: {student.cache[0].offset} tokens, {n_layers} layers")
        print("(Lexar drive not found - skipping full cache save)")

    # =========================================================================
    # PHASE 3: PROJECT KV TO LORA
    # =========================================================================
    print("\n" + "=" * 80)
    print("PHASE 3: PROJECT KV CACHE TO LORA WEIGHTS")
    print("=" * 80)

    # Single round of projection from the dialogue's KV cache
    # (Multiple rounds would require generating more dialogue)
    print("  Computing delta from dialogue...")
    delta = projector.compute_delta(student.cache)
    print(f"    Active layers: {len(delta.active_layers)}")
    print(f"    Key delta: {delta.total_key_delta:.2f}, Value delta: {delta.total_value_delta:.2f}")

    # Project to LoRA with iterative scaling
    projection_stats = []
    for round_num in range(n_projection_rounds):
        print(f"  Projection round {round_num+1}/{n_projection_rounds}...")

        # Project to LoRA
        updates = projector.project_to_lora()
        print(f"    Generated {len(updates)} updates")

        if len(updates) == 0:
            print("    No updates to apply - skipping")
            break

        # Apply updates
        stats = projector.apply_updates(dry_run=False)
        total_norm = stats.get('total_delta_norm', 0.0)
        print(f"    Applied. Total norm: {total_norm:.4e}")
        projection_stats.append({
            'round': round_num + 1,
            'n_updates': len(updates),
            'total_norm': total_norm,
        })

    # =========================================================================
    # PHASE 4: POST-TRAINING EVALUATION
    # =========================================================================
    print("\n" + "=" * 80)
    print("PHASE 4: POST-TRAINING DISCOURSE EVALUATION")
    print("=" * 80)

    post_results = []
    for i, probe in enumerate(DISCOURSE_PROBES):
        print(f"  Probe {i+1}/{len(DISCOURSE_PROBES)}: {probe['name']}", flush=True)
        result = evaluate_discourse(model, tokenizer, probe)
        post_results.append(result)
        print(f"    Response lengths: {result['response_lengths']}")

    # =========================================================================
    # ANALYSIS
    # =========================================================================
    print("\n" + "=" * 80)
    print("ANALYSIS: DISCOURSE PATTERN CHANGES")
    print("=" * 80)

    comparison = compare_discourse_patterns(baseline_results, post_results)

    print("\nBefore Training:")
    for key, val in comparison["before"].items():
        print(f"  {key}: {val:.2f}")

    print("\nAfter Training:")
    for key, val in comparison["after"].items():
        print(f"  {key}: {val:.2f}")

    print("\nChanges:")
    for key, val in comparison["changes"].items():
        direction = "↑" if val > 0 else "↓" if val < 0 else "→"
        print(f"  {key}: {val:+.2f} {direction}")

    # =========================================================================
    # SAVE KV CACHE
    # =========================================================================
    # =========================================================================
    # SAVE RESULTS
    # =========================================================================
    results = {
        "timestamp": datetime.now().isoformat(),
        "config": {
            "n_dialogue_turns": n_dialogue_turns,
            "n_projection_rounds": n_projection_rounds,
            "learning_rate": learning_rate,
            "topic": topic,
        },
        "kv_cache_path": str(cache_path),
        "kv_cache_tokens": student.cache[0].offset,
        "dialogue_transcript": dialogue_transcript,
        "baseline_results": [
            {"probe_name": r["probe_name"], "responses": r["responses"]}
            for r in baseline_results
        ],
        "post_results": [
            {"probe_name": r["probe_name"], "responses": r["responses"]}
            for r in post_results
        ],
        "comparison": comparison,
    }

    output_path = Path("results") / f"real_socratic_{timestamp_str}.json"
    output_path.parent.mkdir(exist_ok=True)
    with open(output_path, "w") as f:
        json.dump(results, f, indent=2)

    print(f"\nResults saved to: {output_path}")

    print("\n" + "=" * 80)
    print("EXPERIMENT COMPLETE")
    print("=" * 80)

    return results


if __name__ == "__main__":
    results = run_experiment(
        n_dialogue_turns=12,
        n_projection_rounds=4,
        learning_rate=0.1,
    )
