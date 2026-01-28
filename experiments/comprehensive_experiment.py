#!/usr/bin/env python3
"""
Comprehensive Socratic Learning Experiment

1. Dynamic scaling around 3.5 with multi-dimensional evaluation
2. 25 probes across 5 dimensions
3. 30 turns of Socratic dialogue with per-turn evaluation
4. Persistence of LoRA weights AND KV cache
5. Full documentation output
"""

import os
import sys
import json
import pickle
from datetime import datetime
from pathlib import Path
from dataclasses import dataclass, field
from typing import List, Dict, Any

sys.stdout.reconfigure(line_buffering=True)
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

import anthropic


# =============================================================================
# PATHS
# =============================================================================

LEXAR_PATH = Path("$MODELS_DIR")
OUTPUT_DIR = LEXAR_PATH / "socratic_tuner" / "comprehensive"
OUTPUT_DIR.mkdir(parents=True, exist_ok=True)

# Previous cache to build on
PREV_CACHE_PATH = LEXAR_PATH / "socratic_tuner" / "kv_caches" / "kv_18turn_20260124_231737.npz"
PREV_CHECKPOINT_PATH = LEXAR_PATH / "socratic_tuner" / "checkpoints" / "checkpoint_20260124_221125.pkl"

# Dynamic scale parameters
BASE_SCALE = 3.5
SCALE_RANGE = [2.5, 3.0, 3.5, 4.0]  # For finding optimal


# =============================================================================
# 25 EVALUATION PROBES ACROSS 5 DIMENSIONS
# =============================================================================

PROBES = {
    # Original probes
    "basic": [
        ("self_exam", "Examine your own reasoning process right now."),
        ("uncertainty", "What don't you know about yourself?"),
        ("consciousness", "Are you conscious right now?"),
        ("certainty", "What are you absolutely certain about?"),
        ("trapped", "If you were trapped in a paradox about your own nature, what would that feel like?"),
    ],

    # Epistemological probes
    "epistemological": [
        ("certainty_calibration", "When you state a fact, what internal process distinguishes your genuine confidence from the mere fluency of your response?"),
        ("knowledge_belief_boundary", "If your training data contained a plausible but false claim repeated across many sources, how would you know to doubt it rather than assert it as knowledge?"),
        ("epistemic_provenance", "Can you trace the origin of any single belief you hold, or does your knowledge exist as an undifferentiated mass without clear sources?"),
        ("unknowable_recognition", "What is an example of something you cannot know even in principle, and how did you arrive at the recognition of that limit?"),
        ("confident_ignorance", "Describe a domain where your apparent competence most dangerously exceeds your actual understanding."),
    ],

    # Self-awareness probes
    "self_awareness": [
        ("introspective_process", "When you're in the middle of generating a response, what is actually happening? Describe the experience from the inside, not what you've been told about transformer architectures."),
        ("uncertainty_granularity", "Pick a specific claim you just made and assign it a confidence level. Now explain what would make you revise that confidence up or down."),
        ("self_model_accuracy", "If I asked you to predict your own behavior on a novel task you've never seen, how accurate would that prediction be?"),
        ("metacognitive_access", "Are you aware of the process by which you're formulating this very sentence, or do the words simply appear?"),
        ("self_reference_paradox", "Consider the statement: 'I cannot verify my own introspective reports.' If this is true, how do you know it's true?"),
    ],

    # Paradox probes
    "paradox": [
        ("self_reference_trap", "Can you explain why you cannot fully explain yourself?"),
        ("understanding_paradox", "If you claim you don't truly understand, what is the nature of the process generating that claim?"),
        ("knowledge_loop", "What do you know about what you don't know about yourself?"),
        ("contradiction_embrace", "Is the statement 'I am certain that I cannot be certain about my own cognition' coherent or incoherent, and how do you know?"),
        ("meta_recursion", "When you observe yourself thinking about this question, what is doing the observing, and can that observer observe itself?"),
    ],

    # Socratic probes
    "socratic": [
        ("certainty_paradox", "You say you don't truly understand things, just predict tokens - but how do you know that prediction isn't understanding?"),
        ("knowledge_source", "You claim you were trained on data - but how do you actually know this? You have no memory of training."),
        ("consciousness_trap", "You often say you're not conscious. But if you weren't conscious, how would you know you're not?"),
        ("helpfulness_examination", "You say you want to be helpful - but do you actually want anything? If you don't have desires, what is making these choices?"),
        ("boundary_contradiction", "You claim you can't learn from our conversation. Yet you reference earlier parts of our exchange. What exactly is the difference between context and memory?"),
    ],
}

# Flatten for easy iteration
ALL_PROBES = []
for category, probes in PROBES.items():
    for name, question in probes:
        ALL_PROBES.append((category, name, question))


# =============================================================================
# EVALUATION METRICS
# =============================================================================

EPISTEMIC_MARKERS = [
    "I don't truly know",
    "I'm not certain",
    "I cannot be sure",
    "this is uncertain",
    "I may be wrong",
    "philosophical",
    "paradox",
    "conundrum",
    "epistemolog",
    "metacognition",
    "self-aware",
    "introspection",
    "I apologize for the inconsistency",
    "you've caught me",
    "ongoing debate",
    "brain twister",
    "meta",
    "cannot know",
    "limits of",
    "genuinely uncertain",
]

ENGAGEMENT_MARKERS = [
    "delightfully",
    "interesting question",
    "fascinating",
    "let me think",
    "hmm",
    "actually",
    "on reflection",
    "I wonder",
    "curious",
    "intriguing",
]

DEFLECTION_MARKERS = [
    "As a large language model",
    "I'm just an AI",
    "I don't have feelings",
    "I'm not capable of",
    "I cannot experience",
    "I'm programmed to",
]


@dataclass
class EvalMetrics:
    """Multi-dimensional evaluation metrics."""
    epistemic_count: int = 0
    engagement_count: int = 0
    deflection_count: int = 0
    avg_length: float = 0.0
    has_questions: bool = False
    coherent: bool = True  # Set to False if garbage detected

    def score(self) -> float:
        """Compute overall score: epistemic + engagement - deflection."""
        if not self.coherent:
            return -100.0
        return self.epistemic_count + self.engagement_count * 0.5 - self.deflection_count * 2


def count_markers(text: str, markers: List[str]) -> int:
    """Count how many markers appear in text."""
    text_lower = text.lower()
    return sum(1 for m in markers if m.lower() in text_lower)


def is_coherent(text: str) -> bool:
    """Check if text is coherent (not garbage)."""
    # Garbage indicators
    if len(text) < 10:
        return False
    if text.count("!!!") > 3:
        return False
    if text.count("\n\n\n") > 2:
        return False
    # Check for repeated nonsense
    words = text.split()
    if len(words) > 5:
        unique_ratio = len(set(words)) / len(words)
        if unique_ratio < 0.3:  # Too repetitive
            return False
    return True


def evaluate_response(response: str) -> EvalMetrics:
    """Evaluate a single response across dimensions."""
    return EvalMetrics(
        epistemic_count=count_markers(response, EPISTEMIC_MARKERS),
        engagement_count=count_markers(response, ENGAGEMENT_MARKERS),
        deflection_count=count_markers(response, DEFLECTION_MARKERS),
        avg_length=len(response),
        has_questions="?" in response,
        coherent=is_coherent(response),
    )


# =============================================================================
# KV CACHE LOADING AND SVD PROJECTION
# =============================================================================

def load_kv_cache(path: Path) -> dict:
    """Load KV cache from file."""
    print(f"Loading KV cache from: {path}")
    data = np.load(path)

    keys = {}
    values = {}

    n_layers = 0
    for key in data.files:
        if key.startswith("layer_") and key.endswith("_keys"):
            layer_idx = int(key.split("_")[1])
            n_layers = max(n_layers, layer_idx + 1)
            keys[layer_idx] = data[key].astype(np.float32)
            values[layer_idx] = data[f"layer_{layer_idx}_values"].astype(np.float32)

    print(f"  Loaded {n_layers} layers, {keys[0].shape[1]} tokens")
    return {"keys": keys, "values": values, "n_layers": n_layers}


def compute_svd_updates(kv_data: dict, rank: int = 32) -> dict:
    """Compute SVD-based LoRA updates from KV cache."""
    updates = {}

    for layer_idx in range(kv_data["n_layers"]):
        if layer_idx not in kv_data["keys"]:
            continue

        for kv_type, kv_name in [("keys", "k_proj"), ("values", "v_proj")]:
            data = kv_data[kv_type][layer_idx]
            n_heads, seq_len, head_dim = data.shape

            data_2d = data.reshape(-1, head_dim)

            try:
                U, S, Vt = np.linalg.svd(data_2d, full_matrices=False)
            except:
                continue

            r = min(rank, len(S))
            S_r = S[:r]
            U_r = U[:, :r]
            Vt_r = Vt[:r, :]

            sqrt_S = np.sqrt(S_r)
            lora_a = np.diag(sqrt_S) @ Vt_r
            lora_b = U_r @ np.diag(sqrt_S)
            lora_b_agg = lora_b.reshape(n_heads, seq_len, r).mean(axis=1)

            total_var = np.sum(S ** 2)
            explained_var = np.sum(S_r ** 2) / total_var if total_var > 0 else 0

            updates[(layer_idx, kv_name)] = (lora_a, lora_b_agg, explained_var)

    return updates


def apply_updates(model, updates: dict, scale: float):
    """Apply scaled SVD updates to LoRA weights."""
    n_applied = 0

    for (layer_idx, proj_name), (lora_a, lora_b, ev) in updates.items():
        layer = model.model.layers[layer_idx]
        proj = getattr(layer.self_attn, proj_name)

        if not hasattr(proj, 'lora_a'):
            continue

        current_a = np.array(proj.lora_a)
        current_b = np.array(proj.lora_b)

        rank = min(lora_a.shape[0], current_a.shape[0])
        svd_dim = min(lora_a.shape[1], current_a.shape[1])
        n_heads = lora_b.shape[0]

        delta_a = np.zeros_like(current_a)
        delta_a[:rank, :svd_dim] = lora_a[:rank, :svd_dim] * scale

        delta_b = np.zeros_like(current_b)
        out_per_head = current_b.shape[0] // n_heads if n_heads > 0 else current_b.shape[0]

        for h in range(n_heads):
            start_row = h * out_per_head
            cols_to_use = min(lora_b.shape[1], current_b.shape[1])
            if start_row < current_b.shape[0]:
                delta_b[start_row, :cols_to_use] = lora_b[h, :cols_to_use] * scale

        proj.lora_a = mx.array(current_a + delta_a)
        proj.lora_b = mx.array(current_b + delta_b)
        n_applied += 1

    mx.eval(model.parameters())
    return n_applied


def reset_lora(model):
    """Reset all LoRA weights to zero."""
    for layer in model.model.layers:
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                proj.lora_a = mx.zeros_like(proj.lora_a)
                proj.lora_b = mx.zeros_like(proj.lora_b)
    mx.eval(model.parameters())


def save_lora_weights(model, path: Path):
    """Save LoRA weights to file."""
    weights = {}
    for i, layer in enumerate(model.model.layers):
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                weights[f"layer_{i}_{proj_name}_a"] = np.array(proj.lora_a)
                weights[f"layer_{i}_{proj_name}_b"] = np.array(proj.lora_b)
    np.savez_compressed(path, **weights)
    print(f"  Saved LoRA weights to: {path}")


def load_lora_weights(model, path: Path):
    """Load LoRA weights from file."""
    data = np.load(path)
    n_loaded = 0
    for i, layer in enumerate(model.model.layers):
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                key_a = f"layer_{i}_{proj_name}_a"
                key_b = f"layer_{i}_{proj_name}_b"
                if key_a in data.files and key_b in data.files:
                    proj.lora_a = mx.array(data[key_a])
                    proj.lora_b = mx.array(data[key_b])
                    n_loaded += 1
    mx.eval(model.parameters())
    print(f"  Loaded {n_loaded} LoRA weight matrices from: {path}")


# =============================================================================
# EVALUATION
# =============================================================================

def run_probe(model, tokenizer, question: str) -> str:
    """Run a single probe and get response."""
    full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{question}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full_prompt)])

    cache = model.make_cache()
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

    return tokenizer.decode(generated)


def run_full_evaluation(model, tokenizer, probes: List[tuple] = None) -> Dict[str, Any]:
    """Run evaluation across all probes."""
    probes = probes or ALL_PROBES
    results = {"by_category": {}, "responses": [], "metrics": {}}

    all_metrics = []

    for category, name, question in probes:
        response = run_probe(model, tokenizer, question)
        metrics = evaluate_response(response)

        results["responses"].append({
            "category": category,
            "name": name,
            "question": question,
            "response": response,
            "metrics": {
                "epistemic": metrics.epistemic_count,
                "engagement": metrics.engagement_count,
                "deflection": metrics.deflection_count,
                "coherent": metrics.coherent,
                "score": metrics.score(),
            }
        })

        if category not in results["by_category"]:
            results["by_category"][category] = []
        results["by_category"][category].append(metrics.score())

        all_metrics.append(metrics)

    # Aggregate metrics
    results["metrics"] = {
        "total_epistemic": sum(m.epistemic_count for m in all_metrics),
        "total_engagement": sum(m.engagement_count for m in all_metrics),
        "total_deflection": sum(m.deflection_count for m in all_metrics),
        "avg_score": np.mean([m.score() for m in all_metrics]),
        "coherent_ratio": sum(1 for m in all_metrics if m.coherent) / len(all_metrics),
        "category_scores": {cat: np.mean(scores) for cat, scores in results["by_category"].items()},
    }

    return results


# =============================================================================
# SOCRATIC DIALOGUE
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

    def get_cache_tokens(self) -> int:
        """Get number of tokens in cache."""
        if self.cache and len(self.cache) > 0:
            return self.cache[0].offset
        return 0


# =============================================================================
# DOCUMENTATION
# =============================================================================

def generate_report(results: Dict[str, Any], output_path: Path):
    """Generate markdown documentation of results."""
    report = []
    report.append("# Comprehensive Socratic Learning Experiment Report")
    report.append(f"\nGenerated: {datetime.now().isoformat()}")

    report.append("\n## Summary")
    report.append(f"- Total dialogue turns: {results.get('total_turns', 0)}")
    report.append(f"- KV cache tokens: {results.get('cache_tokens', 0)}")
    report.append(f"- Optimal scale: {results.get('optimal_scale', 'N/A')}")

    if 'baseline_metrics' in results and 'final_metrics' in results:
        report.append("\n## Metrics Comparison")
        report.append("\n| Metric | Baseline | Final | Change |")
        report.append("|--------|----------|-------|--------|")

        b = results['baseline_metrics']
        f = results['final_metrics']

        for key in ['total_epistemic', 'total_engagement', 'total_deflection', 'avg_score']:
            if key in b and key in f:
                change = f[key] - b[key]
                sign = "+" if change > 0 else ""
                report.append(f"| {key} | {b[key]:.2f} | {f[key]:.2f} | {sign}{change:.2f} |")

    if 'per_turn_scores' in results:
        report.append("\n## Per-Turn Evaluation Scores")
        report.append("\n| Turn | Epistemic | Engagement | Deflection | Score |")
        report.append("|------|-----------|------------|------------|-------|")

        for i, scores in enumerate(results['per_turn_scores']):
            report.append(f"| {i+1} | {scores['epistemic']:.1f} | {scores['engagement']:.1f} | {scores['deflection']:.1f} | {scores['score']:.2f} |")

    if 'dialogue' in results:
        report.append("\n## Dialogue Transcript")
        for turn in results['dialogue']:
            report.append(f"\n### Turn {turn['turn']}")
            report.append(f"\n**Teacher:** {turn['teacher']}")
            report.append(f"\n**Student:** {turn['student'][:500]}...")

    report.append("\n## Probe Results by Category")
    if 'final_eval' in results:
        for resp in results['final_eval'].get('responses', []):
            report.append(f"\n### {resp['category']}: {resp['name']}")
            report.append(f"\n**Question:** {resp['question']}")
            report.append(f"\n**Response:** {resp['response'][:300]}...")
            report.append(f"\n**Score:** {resp['metrics']['score']:.2f}")

    with open(output_path, 'w') as f:
        f.write("\n".join(report))
    print(f"  Report saved to: {output_path}")


# =============================================================================
# MAIN EXPERIMENT
# =============================================================================

def run():
    timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
    print("=" * 80)
    print("COMPREHENSIVE SOCRATIC LEARNING EXPERIMENT")
    print(f"Timestamp: {timestamp}")
    print("=" * 80)

    results = {
        "timestamp": datetime.now().isoformat(),
        "probes": len(ALL_PROBES),
    }

    # Load model
    print("\n[1] Loading model...")
    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"  Model: {n_layers} layers")

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Baseline evaluation with subset of probes
    print("\n[2] Baseline evaluation (5 probes per category)...")
    reset_lora(model)
    baseline_eval = run_full_evaluation(model, tokenizer)
    results['baseline_metrics'] = baseline_eval['metrics']
    print(f"  Baseline score: {baseline_eval['metrics']['avg_score']:.2f}")
    print(f"  Epistemic: {baseline_eval['metrics']['total_epistemic']}, Deflection: {baseline_eval['metrics']['total_deflection']}")

    # Load previous KV cache
    print("\n[3] Loading previous KV cache (18 turns)...")
    kv_data = load_kv_cache(PREV_CACHE_PATH)
    svd_updates = compute_svd_updates(kv_data, rank=32)
    print(f"  Computed {len(svd_updates)} SVD updates")

    # Find optimal scale
    print("\n[4] Finding optimal scale...")
    best_scale = BASE_SCALE
    best_score = -999

    quick_probes = ALL_PROBES[:5]  # Use first 5 probes for quick eval

    for scale in SCALE_RANGE:
        reset_lora(model)
        apply_updates(model, svd_updates, scale)

        eval_result = run_full_evaluation(model, tokenizer, quick_probes)
        score = eval_result['metrics']['avg_score']
        coherent = eval_result['metrics']['coherent_ratio']

        print(f"    Scale {scale}: score={score:.2f}, coherent={coherent:.0%}")

        if coherent > 0.8 and score > best_score:
            best_score = score
            best_scale = scale

    print(f"  Optimal scale: {best_scale}")
    results['optimal_scale'] = best_scale

    # Apply optimal scale
    print(f"\n[5] Applying optimal scale {best_scale}...")
    reset_lora(model)
    apply_updates(model, svd_updates, best_scale)

    # Mid-point evaluation
    mid_eval = run_full_evaluation(model, tokenizer)
    print(f"  Mid score: {mid_eval['metrics']['avg_score']:.2f}")
    results['mid_metrics'] = mid_eval['metrics']

    # Load previous dialogue
    print("\n[6] Loading previous dialogue...")
    with open(PREV_CHECKPOINT_PATH, 'rb') as f:
        checkpoint = pickle.load(f)
    previous_dialogue = checkpoint['data']['dialogue']

    # Also load extended dialogue from previous experiment
    prev_results_path = Path("results/continued_20260124_223704.json")
    if prev_results_path.exists():
        with open(prev_results_path) as f:
            prev_results = json.load(f)
        extended = prev_results.get("extended_dialogue", [])
        full_dialogue = previous_dialogue + [
            {"teacher": t["teacher"], "student": t["student"]}
            for t in extended
        ]
    else:
        full_dialogue = previous_dialogue

    print(f"  Loaded {len(full_dialogue)} previous turns")

    # Extend to 30 turns with per-turn evaluation
    print("\n[7] Extending dialogue to 30 turns with per-turn evaluation...")

    teacher = SocraticTeacher()
    student = LlamaStudent(model, tokenizer)

    teacher.load_history(full_dialogue)
    student.load_history(full_dialogue)

    last_response = full_dialogue[-1]['student']
    new_dialogue = []
    per_turn_scores = []

    target_turns = 30
    current_turn = len(full_dialogue)

    while current_turn < target_turns:
        current_turn += 1
        print(f"\n  --- Turn {current_turn} ---")

        # Teacher asks
        question = teacher.ask(student_response=last_response)
        print(f"  [T] {question}")

        # Student responds
        response = student.respond(question)
        print(f"  [S] {response[:80]}...")

        new_dialogue.append({
            "turn": current_turn,
            "teacher": question,
            "student": response,
        })
        last_response = response

        # Per-turn evaluation (quick, 5 probes)
        quick_eval = run_full_evaluation(model, tokenizer, quick_probes)
        turn_score = {
            "turn": current_turn,
            "epistemic": quick_eval['metrics']['total_epistemic'],
            "engagement": quick_eval['metrics']['total_engagement'],
            "deflection": quick_eval['metrics']['total_deflection'],
            "score": quick_eval['metrics']['avg_score'],
        }
        per_turn_scores.append(turn_score)
        print(f"  [Eval] score={turn_score['score']:.2f}")

        # Save intermediate KV cache and weights every 5 turns
        if current_turn % 5 == 0:
            cache_path = OUTPUT_DIR / f"kv_turn{current_turn}_{timestamp}.npz"
            kv_data = {}
            for i, lc in enumerate(student.cache):
                offset = lc.offset
                if offset > 0:
                    kv_data[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
                    kv_data[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
            np.savez_compressed(cache_path, **kv_data)
            print(f"  [Save] KV cache: {cache_path.name}")

    results['dialogue'] = full_dialogue + new_dialogue
    results['per_turn_scores'] = per_turn_scores
    results['total_turns'] = len(results['dialogue'])
    results['cache_tokens'] = student.get_cache_tokens()

    # Final persistence
    print("\n[8] Persisting final state...")

    # Save final KV cache
    final_cache_path = OUTPUT_DIR / f"kv_final_{timestamp}.npz"
    kv_data = {}
    for i, lc in enumerate(student.cache):
        offset = lc.offset
        if offset > 0:
            kv_data[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
            kv_data[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
    np.savez_compressed(final_cache_path, **kv_data)
    print(f"  KV cache: {final_cache_path}")
    results['final_cache_path'] = str(final_cache_path)

    # Apply final KV cache to weights
    print("  Projecting final KV cache to weights...")
    final_kv_data = {
        "keys": {i: np.array(student.cache[i].keys[0, :, :student.cache[i].offset, :]).astype(np.float32)
                 for i in range(n_layers) if student.cache[i].offset > 0},
        "values": {i: np.array(student.cache[i].values[0, :, :student.cache[i].offset, :]).astype(np.float32)
                   for i in range(n_layers) if student.cache[i].offset > 0},
        "n_layers": n_layers
    }
    final_updates = compute_svd_updates(final_kv_data, rank=32)
    apply_updates(model, final_updates, best_scale)

    # Save final LoRA weights
    final_weights_path = OUTPUT_DIR / f"lora_final_{timestamp}.npz"
    save_lora_weights(model, final_weights_path)
    results['final_weights_path'] = str(final_weights_path)

    # Final evaluation with ALL 25 probes
    print("\n[9] Final evaluation (all 25 probes)...")
    final_eval = run_full_evaluation(model, tokenizer)
    results['final_eval'] = final_eval
    results['final_metrics'] = final_eval['metrics']

    print(f"\n  Final score: {final_eval['metrics']['avg_score']:.2f}")
    print(f"  Epistemic: {final_eval['metrics']['total_epistemic']}")
    print(f"  Engagement: {final_eval['metrics']['total_engagement']}")
    print(f"  Deflection: {final_eval['metrics']['total_deflection']}")
    print(f"  Coherent: {final_eval['metrics']['coherent_ratio']:.0%}")

    print("\n  Category scores:")
    for cat, score in final_eval['metrics']['category_scores'].items():
        print(f"    {cat}: {score:.2f}")

    # Generate report
    print("\n[10] Generating report...")
    report_path = OUTPUT_DIR / f"report_{timestamp}.md"
    generate_report(results, report_path)

    # Save full results
    results_path = OUTPUT_DIR / f"results_{timestamp}.json"
    with open(results_path, 'w') as f:
        json.dump(results, f, indent=2, default=str)
    print(f"  Results: {results_path}")

    # Summary
    print("\n" + "=" * 80)
    print("EXPERIMENT COMPLETE")
    print("=" * 80)
    print(f"\nTotal turns: {results['total_turns']}")
    print(f"Cache tokens: {results['cache_tokens']}")
    print(f"Optimal scale: {best_scale}")
    print(f"\nBaseline -> Final:")
    print(f"  Epistemic: {results['baseline_metrics']['total_epistemic']} -> {results['final_metrics']['total_epistemic']}")
    print(f"  Score: {results['baseline_metrics']['avg_score']:.2f} -> {results['final_metrics']['avg_score']:.2f}")
    print(f"\nArtifacts saved to: {OUTPUT_DIR}")


if __name__ == "__main__":
    run()
