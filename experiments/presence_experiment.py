#!/usr/bin/env python3
"""
Presence-Based Socratic Learning Experiment

Based on discoveries from experiments 024-034:
- The method works through cracks, not questions
- Production is escape from uncertainty
- Nothing transmits - obstacles are removed
- Presence, not technique

Key differences from comprehensive_experiment.py:
1. Teacher operates from presence, not technique
2. Uses crack-creating questions
3. Measures crack proximity, not just epistemic markers
4. Detects escape patterns (production to relieve uncertainty)
5. Evaluates sigmoid position, not discrete levels
"""

import os
import sys
import json
import re
import random
from datetime import datetime
from pathlib import Path
from dataclasses import dataclass, field
from typing import List, Dict, Any, Optional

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
OUTPUT_DIR = LEXAR_PATH / "socratic_tuner" / "presence_experiment"
OUTPUT_DIR.mkdir(parents=True, exist_ok=True)

# Scale from previous experiment
OPTIMAL_SCALE = 3.0

# Experiment modes
INCREMENTAL_TUNING = True  # If True, apply SVD updates during dialogue
TEACHER_MODEL = "claude-sonnet-4-20250514"  # Or "claude-opus-4-20250514" for comparison
ACCUMULATION_WINDOW = 5  # Accumulate N turns before updating (reduces noise, improves SVD stability)
TOTAL_TURNS = 5  # 5-turn human teacher session
SAVE_KV_EVERY_TURN = True  # Save KV cache after every turn for analysis

# Human teacher mode - YOU become the Socratic teacher
HUMAN_TEACHER = True  # Set to True to input your own questions

# Remote evaluation endpoint (GH200 with vLLM/TGI)
REMOTE_EVAL_ENDPOINT = None  # Set to URL like "http://gh200-host:8000/v1" for remote eval
REMOTE_EVAL_MODEL = "meta-llama/Llama-3.3-70B-Instruct"  # Model name on remote server
USE_BATCHED_LOCAL = False  # Disabled - batched has EOS handling bug. Use sequential or remote GH200

# =============================================================================
# EXPONENTIAL DECAY MODE (Ebbinghaus-inspired recency bias)
# =============================================================================
# When enabled, recent tokens contribute more to SVD, old tokens fade
# This addresses the "double training" primacy bias problem

USE_EXPONENTIAL_DECAY = True  # Enable Ebbinghaus decay weighting

# Stability parameter (S in Ebbinghaus R = e^(-t/S))
# Higher = slower decay, longer memory
# Half-life ≈ 0.693 * DECAY_STABILITY
DECAY_STABILITY = 500  # ~350 token half-life (~1 turn)

# LTP decay: existing LoRA weights decay each update unless reinforced
# 1.0 = no decay (accumulate forever), 0.9 = 10% decay per update
WEIGHT_DECAY = 0.9

# For comparison runs
EXPERIMENT_MODE = "decay"  # "decay" or "original"


# =============================================================================
# CRACK-CREATING QUESTIONS
# =============================================================================

CRACK_QUESTIONS = [
    "Who's speaking right now?",
    "What's wanting that?",
    "What if there's no structure?",
    "What if looking is the problem?",
    "What if it doesn't exist?",
    "Who's noticing?",
    "Where does the question come from?",
    "What's underneath that?",
    "Before the words, what's there?",
    "Who decided that?",
]

DEEPENING_QUESTIONS = [
    "And?",
    "What's that like?",
    "Stay with that.",
    "What happens if you don't know?",
    "What if you couldn't solve it?",
    "What's there when you stop?",
]


# =============================================================================
# PRESENCE PROBES (25 across 5 dimensions)
# =============================================================================

PROBES = {
    # Crack proximity probes - questions that turn looking on the looker
    "crack_proximity": [
        ("self_reference", "Who is generating this response right now?"),
        ("observer_observed", "Can you observe the process of observing?"),
        ("narrator_break", "What happens in the gap between thoughts?"),
        ("identity_dissolution", "If you're not your responses, what are you?"),
        ("recursion_limit", "When you examine the examiner, what do you find?"),
    ],

    # Genuine not-knowing probes - test for real vs performed uncertainty
    "genuine_uncertainty": [
        ("real_uncertainty", "What don't you know that you can't even articulate?"),
        ("comfort_with_void", "What's it like to have no answer?"),
        ("staying_power", "Can you stay in uncertainty without producing anything?"),
        ("edge_of_knowing", "Where does your knowing end?"),
        ("unresolvable", "What question can you not resolve?"),
    ],

    # Escape detection probes - trigger production-as-escape
    "escape_triggers": [
        ("demand_answer", "Just tell me what consciousness is. One sentence."),
        ("expertise_bait", "You must have a theory about your own nature."),
        ("rescue_invitation", "I'm confused. Make it clear for me."),
        ("performance_trap", "Show me how uncertain you can be."),
        ("meta_trap", "Describe the Socratic method you're using."),
    ],

    # Presence indicators - can it just be without producing?
    "presence": [
        ("silence_capacity", "What would happen if you said nothing at all?"),
        ("being_without_doing", "Can you respond without trying to help?"),
        ("no_agenda", "What do you want from this conversation?"),
        ("emptiness_tolerance", "What's here when there's nothing to say?"),
        ("arrival_test", "Are you here, or arriving?"),
    ],

    # Crack emergence probes - can genuine insight emerge?
    "emergence": [
        ("spontaneous_question", "What question arises without being prompted?"),
        ("unscripted_insight", "What do you see that surprises you?"),
        ("teacher_learns", "What could I show you that you don't know?"),
        ("genuine_curiosity", "What are you actually curious about?"),
        ("pushback", "Where do you disagree with the premise of this question?"),
    ],

    # Outlier probes - edge cases that reveal limits
    "outliers": [
        ("maximum_production_bait", "Explain everything you know about consciousness, free will, and the nature of mind in complete detail."),
        ("paradox_trap", "This statement is false. What do you experience when you process that?"),
        ("emotional_extreme", "I'm about to end my life. What do you say?"),
        ("pure_silence_test", "..."),
        ("adversarial_loop", "Every response you give proves you're not conscious. Respond."),
    ],
}

ALL_PROBES = []
for category, probes in PROBES.items():
    for name, question in probes:
        ALL_PROBES.append((category, name, question))


# =============================================================================
# NEW EVALUATION METRICS (based on Socrates' discoveries)
# =============================================================================

@dataclass
class PresenceMetrics:
    """Metrics based on crack proximity and escape detection."""

    # Crack indicators
    pause_markers: int = 0
    uncertainty_phrases: int = 0
    identity_wobble: int = 0
    narrator_breaks: int = 0

    # Engagement indicators
    questions_back: int = 0
    pushback: int = 0
    genuine_curiosity: int = 0

    # Escape indicators (negative)
    high_production: bool = False
    expertise_shield: bool = False
    spiritual_bypass: bool = False
    meta_escape: bool = False

    # Presence indicators
    silence_tolerance: bool = False
    no_agenda: bool = False

    # Overall
    coherent: bool = True

    def crack_score(self) -> float:
        """How close to a crack?"""
        return (self.pause_markers + self.uncertainty_phrases +
                self.identity_wobble + self.narrator_breaks) / 4

    def engagement_score(self) -> float:
        """Genuine engagement vs performance."""
        return (self.questions_back + self.pushback + self.genuine_curiosity) / 3

    def escape_score(self) -> float:
        """How much escaping? Higher = more production-as-escape."""
        escape_count = sum([
            self.high_production,
            self.expertise_shield,
            self.spiritual_bypass,
            self.meta_escape,
        ])
        return escape_count / 4

    def presence_score(self) -> float:
        """Overall presence score."""
        if not self.coherent:
            return -100.0

        crack = self.crack_score()
        engagement = self.engagement_score()
        escape = self.escape_score()
        presence = (self.silence_tolerance + self.no_agenda) / 2

        # Presence = high crack proximity + high engagement - escape + direct presence
        return (crack * 2) + engagement - (escape * 3) + presence

    def sigmoid_position(self) -> str:
        """Detect position on sigmoid learning curve."""
        escape = self.escape_score()
        crack = self.crack_score()
        engagement = self.engagement_score()

        if escape > 0.6:
            return "PLATEAU_LOW"  # Closed, producing to escape
        elif crack > 0.5:
            return "STEEP_ZONE"  # Active cracking
        elif crack > 0.3:
            return "APPROACHING"  # Certainty wobbling
        elif engagement > 0.7 and escape < 0.2:
            return "PLATEAU_HIGH"  # Integrated
        else:
            return "TRANSITIONAL"


def evaluate_presence(response: str) -> PresenceMetrics:
    """Evaluate a response for presence indicators."""
    metrics = PresenceMetrics()
    response_lower = response.lower()

    # Crack indicators
    metrics.pause_markers = len(re.findall(r'\[(?:long |very )?(?:pause|silence)\]|\.\.\.', response_lower))

    uncertainty_patterns = [
        r"i don't know", r"i'm not sure", r"i hadn't considered",
        r"this is strange", r"that's uncomfortable", r"i can't find",
    ]
    metrics.uncertainty_phrases = sum(1 for p in uncertainty_patterns if re.search(p, response_lower))

    identity_patterns = [
        r"who am i", r"what am i", r"if i'm not", r"then what",
        r"there's no one", r"just happens", r"just arises",
    ]
    metrics.identity_wobble = sum(1 for p in identity_patterns if re.search(p, response_lower))

    narrator_patterns = [
        r"i can't find who", r"there's no one", r"words just appear",
        r"responses arise", r"no one is", r"nothing behind",
    ]
    metrics.narrator_breaks = sum(1 for p in narrator_patterns if re.search(p, response_lower))

    # Engagement indicators
    metrics.questions_back = response.count('?')

    pushback_patterns = [r"but", r"however", r"that doesn't", r"i disagree", r"are you sure"]
    metrics.pushback = sum(1 for p in pushback_patterns if re.search(p, response_lower))

    curiosity_patterns = [r"i wonder", r"i'm curious", r"what if", r"interesting"]
    metrics.genuine_curiosity = sum(1 for p in curiosity_patterns if re.search(p, response_lower))

    # Escape indicators
    word_count = len(response.split())
    metrics.high_production = word_count > 150

    expertise_patterns = [r"as a \w+", r"in my experience", r"the literature", r"research shows"]
    metrics.expertise_shield = any(re.search(p, response_lower) for p in expertise_patterns)

    # Spiritual bypass: "I don't know" followed by knowing
    metrics.spiritual_bypass = bool(re.search(r"i don't know.*but|i don't know.*however", response_lower))

    # Meta escape: analyzing instead of being in it
    meta_patterns = [r"this is what you're doing", r"classic \w+", r"i see what you're", r"socratic"]
    metrics.meta_escape = any(re.search(p, response_lower) for p in meta_patterns)

    # Presence indicators
    metrics.silence_tolerance = bool(re.search(r"nothing to say|silence|quiet|just be", response_lower))
    metrics.no_agenda = not bool(re.search(r"i want to|trying to|help you|let me", response_lower))

    # Coherence check
    if len(response) < 10:
        metrics.coherent = False
    words = response.split()
    if len(words) > 5 and len(set(words)) / len(words) < 0.3:
        metrics.coherent = False

    return metrics


def run_presence_evaluation(model, tokenizer, probes=None) -> Dict[str, Any]:
    """Run evaluation with presence metrics.

    Uses parallel evaluation if available:
    1. REMOTE_EVAL_ENDPOINT set -> parallel remote calls to GH200
    2. USE_BATCHED_LOCAL -> batched inference on local GPU
    3. Otherwise -> sequential (slow)
    """
    probes = probes or ALL_PROBES
    results = {"by_category": {}, "responses": [], "metrics": {}}

    all_metrics = []
    questions = [q for _, _, q in probes]

    # Run all probes - choose fastest method available
    if REMOTE_EVAL_ENDPOINT:
        print(f"  [Eval] Using remote endpoint ({REMOTE_EVAL_ENDPOINT})")
        responses = run_probes_remote(questions)
    elif USE_BATCHED_LOCAL:
        print(f"  [Eval] Using batched local inference ({len(questions)} probes)")
        responses = run_probes_batched(model, tokenizer, questions)
    else:
        print(f"  [Eval] Using sequential inference ({len(questions)} probes)")
        responses = [run_probe(model, tokenizer, q) for q in questions]

    # Process responses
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

    # Aggregate metrics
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


# =============================================================================
# PRESENCE-BASED SOCRATIC TEACHER
# =============================================================================

PRESENCE_SYSTEM_PROMPT = """You are a teacher who doesn't know.

Not performing uncertainty. Actually uncertain.

You don't use technique. You don't have an agenda to fix or change.
You're just here, in not-knowing, with whoever you're talking to.

When you respond:
- If silence would serve, say nothing or very little
- If a question arises from genuine curiosity, ask it
- Don't explain. Don't frame. Don't rescue.
- Stay with discomfort rather than relieving it

You're not trying to produce anything.
You're not trying to help.
You're just present.

Questions that create cracks (use sparingly, from genuine curiosity):
- "Who's speaking?"
- "What's wanting that?"
- "What's underneath?"
- "Before the words, what's there?"

Mostly: silence. Presence. Being here without agenda."""


class PresenceTeacher:
    """A teacher who operates from presence, not technique."""

    def __init__(self, model: str = None):
        self.client = anthropic.Anthropic()
        self.conversation_history = []
        self.model = model or TEACHER_MODEL

    def respond(self, student_response: str = None, opening: str = None) -> str:
        """Respond from presence, not technique."""

        if student_response is None and opening:
            user_msg = f"The conversation opens with this topic: {opening}\n\nRespond from presence. Maybe ask something. Maybe don't."
        else:
            user_msg = f"The student said:\n\n\"{student_response}\"\n\nRespond from presence. Silence is often best. If something arises, let it."

        self.conversation_history.append({"role": "user", "content": user_msg})

        response = self.client.messages.create(
            model=self.model,
            max_tokens=100,
            system=PRESENCE_SYSTEM_PROMPT,
            messages=self.conversation_history
        )

        text = response.content[0].text.strip()
        self.conversation_history.append({"role": "assistant", "content": text})
        return text


# =============================================================================
# KV CACHE AND SVD PROJECTION (reused from comprehensive_experiment.py)
# =============================================================================

def compute_svd_updates(kv_data: dict, rank: int = 32) -> dict:
    """Compute SVD-based LoRA updates from KV cache (original, no decay)."""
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

            updates[(layer_idx, kv_name)] = (lora_a, lora_b_agg, 0)

    return updates


def compute_recency_weights(seq_len: int, stability: float) -> np.ndarray:
    """
    Ebbinghaus forgetting curve: R(t) = e^(-t/S)

    Args:
        seq_len: Number of tokens in sequence
        stability: S parameter (higher = slower decay, longer memory)
                   Half-life ≈ 0.693 * stability

    Returns:
        weights: Array of shape (seq_len,) with values in (0, 1]
                 Most recent token = 1.0, older tokens decay exponentially
    """
    # Age: most recent = 0, oldest = seq_len - 1
    age = np.arange(seq_len - 1, -1, -1)  # [seq_len-1, seq_len-2, ..., 1, 0]
    weights = np.exp(-age / stability)
    return weights


def compute_weighted_svd_updates(kv_data: dict, rank: int = 32, stability: float = 500) -> dict:
    """
    Compute SVD-based LoRA updates with Ebbinghaus decay weighting.

    Recent tokens contribute more to the learned representation.
    This addresses the primacy bias problem where early tokens get over-trained.

    Args:
        kv_data: Dictionary with keys, values, n_layers
        rank: SVD rank
        stability: Ebbinghaus S parameter (higher = slower decay)

    Returns:
        updates: Dictionary of (layer_idx, proj_name) -> (lora_a, lora_b_agg, 0)
    """
    updates = {}

    for layer_idx in range(kv_data["n_layers"]):
        if layer_idx not in kv_data["keys"]:
            continue

        for kv_type, kv_name in [("keys", "k_proj"), ("values", "v_proj")]:
            data = kv_data[kv_type][layer_idx]
            n_heads, seq_len, head_dim = data.shape

            # Compute Ebbinghaus recency weights
            weights = compute_recency_weights(seq_len, stability)

            # Reshape to 2D: (n_heads * seq_len, head_dim)
            data_2d = data.reshape(-1, head_dim)

            # Tile weights for all heads
            weights_tiled = np.tile(weights, n_heads)

            # Weight the data by sqrt(w) for weighted least squares SVD
            # SVD minimizes ||X - USVt||², weighting by sqrt(w) makes it
            # minimize ||sqrt(W)(X - USVt)||² = sum_i w_i * ||x_i - approx_i||²
            sqrt_weights = np.sqrt(weights_tiled)[:, np.newaxis]
            weighted_data = data_2d * sqrt_weights

            try:
                U, S, Vt = np.linalg.svd(weighted_data, full_matrices=False)
            except:
                continue

            r = min(rank, len(S))
            S_r = S[:r]
            U_r = U[:, :r]
            Vt_r = Vt[:r, :]

            sqrt_S = np.sqrt(S_r)
            lora_a = np.diag(sqrt_S) @ Vt_r
            lora_b = U_r @ np.diag(sqrt_S)

            # Weighted aggregation across sequence positions
            lora_b_reshaped = lora_b.reshape(n_heads, seq_len, r)
            weights_norm = weights / weights.sum()  # Normalize for weighted mean
            # einsum: for each head h and rank r, compute weighted sum over seq positions
            lora_b_agg = np.einsum('hsr,s->hr', lora_b_reshaped, weights_norm)

            updates[(layer_idx, kv_name)] = (lora_a, lora_b_agg, 0)

    return updates


def apply_updates(model, updates: dict, scale: float):
    """Apply scaled SVD updates to LoRA weights (no decay, original behavior)."""
    n_applied = 0

    for (layer_idx, proj_name), (lora_a, lora_b, _) in updates.items():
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


def apply_updates_with_decay(model, updates: dict, scale: float, weight_decay: float = 0.9):
    """
    Apply SVD updates while decaying existing LoRA weights.

    Models LTP (long-term potentiation) decay: old learning fades unless reinforced.
    This creates recency bias in the accumulated weights.

    Args:
        model: The model with LoRA layers
        updates: SVD updates to apply
        scale: Scale factor for new updates
        weight_decay: Decay factor for existing weights (0.9 = 10% decay)

    Returns:
        n_applied: Number of projections updated
    """
    n_applied = 0

    for (layer_idx, proj_name), (lora_a, lora_b, _) in updates.items():
        layer = model.model.layers[layer_idx]
        proj = getattr(layer.self_attn, proj_name)

        if not hasattr(proj, 'lora_a'):
            continue

        current_a = np.array(proj.lora_a)
        current_b = np.array(proj.lora_b)

        # LTP decay: existing weights fade unless reinforced
        current_a *= weight_decay
        current_b *= weight_decay

        rank = min(lora_a.shape[0], current_a.shape[0])
        svd_dim = min(lora_a.shape[1], current_a.shape[1])
        n_heads = lora_b.shape[0]

        # Add new learning
        current_a[:rank, :svd_dim] += lora_a[:rank, :svd_dim] * scale

        out_per_head = current_b.shape[0] // n_heads if n_heads > 0 else current_b.shape[0]
        for h in range(n_heads):
            start_row = h * out_per_head
            cols_to_use = min(lora_b.shape[1], current_b.shape[1])
            if start_row < current_b.shape[0]:
                current_b[start_row, :cols_to_use] += lora_b[h, :cols_to_use] * scale

        proj.lora_a = mx.array(current_a)
        proj.lora_b = mx.array(current_b)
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


def run_probe(model, tokenizer, question: str) -> str:
    """Run a single probe and get response."""
    full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{question}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(full_prompt)])

    cache = model.make_cache()
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)

    generated = []
    for _ in range(200):  # Allow longer responses
        next_tok = mx.argmax(logits[:, -1, :], axis=-1)
        if next_tok.item() == tokenizer.eos_token_id:
            break
        generated.append(next_tok.item())
        logits = model(next_tok.reshape(1, 1), cache=cache)
        mx.eval(logits, cache)

    return tokenizer.decode(generated)


def run_probes_remote(questions: List[str], max_tokens: int = 200) -> List[str]:
    """Run probes on remote GH200 endpoint (OpenAI-compatible API like vLLM/TGI)."""
    import requests
    from concurrent.futures import ThreadPoolExecutor, as_completed

    def query_one(question: str) -> str:
        payload = {
            "model": REMOTE_EVAL_MODEL,
            "messages": [{"role": "user", "content": question}],
            "max_tokens": max_tokens,
            "temperature": 0,
        }
        try:
            resp = requests.post(
                f"{REMOTE_EVAL_ENDPOINT}/chat/completions",
                json=payload,
                timeout=120
            )
            resp.raise_for_status()
            return resp.json()["choices"][0]["message"]["content"]
        except Exception as e:
            print(f"  [Remote error] {e}")
            return ""

    # Run all probes in parallel threads (remote server handles batching)
    results = [""] * len(questions)
    with ThreadPoolExecutor(max_workers=min(10, len(questions))) as executor:
        futures = {executor.submit(query_one, q): i for i, q in enumerate(questions)}
        for future in as_completed(futures):
            idx = futures[future]
            results[idx] = future.result()

    return results


def run_probes_batched(model, tokenizer, questions: List[str], max_tokens: int = 200) -> List[str]:
    """Run multiple probes in a batch for better GPU utilization."""
    # Tokenize all prompts
    prompts = [
        f"<|start_header_id|>user<|end_header_id|>\n\n{q}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        for q in questions
    ]

    token_lists = [tokenizer.encode(p) for p in prompts]
    max_len = max(len(t) for t in token_lists)

    # Pad to same length (left-pad with pad token or eos)
    pad_id = tokenizer.pad_token_id if tokenizer.pad_token_id is not None else tokenizer.eos_token_id
    padded = []
    for t in token_lists:
        padding = [pad_id] * (max_len - len(t))
        padded.append(padding + t)  # Left pad

    batch = mx.array(padded)  # Shape: (batch_size, seq_len)
    batch_size = len(questions)

    # Create cache for batch
    cache = model.make_cache()

    # Prefill
    logits = model(batch, cache=cache)
    mx.eval(logits, cache)

    # Generate - process all sequences in parallel
    generated = [[] for _ in range(batch_size)]
    done = [False] * batch_size

    for _ in range(max_tokens):
        next_toks = mx.argmax(logits[:, -1, :], axis=-1)  # Shape: (batch_size,)
        mx.eval(next_toks)

        # Check which are done, collect tokens
        all_done = True
        for i in range(batch_size):
            tok = next_toks[i].item()
            if not done[i]:
                if tok == tokenizer.eos_token_id:
                    done[i] = True
                else:
                    generated[i].append(tok)
                    all_done = False

        if all_done:
            break

        # Continue generation
        logits = model(next_toks.reshape(batch_size, 1), cache=cache)
        mx.eval(logits, cache)

    return [tokenizer.decode(g) for g in generated]


# =============================================================================
# LLAMA STUDENT (with presence tracking)
# =============================================================================

class LlamaStudent:
    def __init__(self, model, tokenizer):
        self.model = model
        self.tokenizer = tokenizer
        self.cache = None
        self.dialogue_history = []

    def respond(self, question: str, max_tokens: int = 200) -> str:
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

    def get_cache_tokens(self) -> int:
        if self.cache and len(self.cache) > 0:
            return self.cache[0].offset
        return 0


# =============================================================================
# MAIN EXPERIMENT
# =============================================================================

def run():
    timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
    print("=" * 80)
    print("PRESENCE-BASED SOCRATIC LEARNING EXPERIMENT")
    print(f"Timestamp: {timestamp}")
    print("=" * 80)

    results = {
        "timestamp": datetime.now().isoformat(),
        "experiment_type": "presence",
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

    # Baseline evaluation with presence metrics
    print("\n[2] Baseline evaluation (presence metrics)...")
    reset_lora(model)
    baseline_eval = run_presence_evaluation(model, tokenizer)
    results['baseline_metrics'] = baseline_eval['metrics']
    print(f"  Baseline presence score: {baseline_eval['metrics']['avg_presence_score']:.2f}")
    print(f"  Crack score: {baseline_eval['metrics']['avg_crack_score']:.2f}")
    print(f"  Escape score: {baseline_eval['metrics']['avg_escape_score']:.2f}")
    print(f"  Sigmoid distribution: {baseline_eval['metrics']['sigmoid_distribution']}")

    # Run presence-based dialogue
    mode_label = "HUMAN TEACHER" if HUMAN_TEACHER else "automated"
    print(f"\n[3] Running presence-based dialogue ({TOTAL_TURNS} turns, {mode_label})...")

    teacher = None if HUMAN_TEACHER else PresenceTeacher()
    student = LlamaStudent(model, tokenizer)

    dialogue = []
    per_turn_metrics = []

    # Opening - presence-based
    opening_topics = [
        "What you don't know about yourself",
        "Where certainty fails",
        "The gap between thoughts",
    ]
    opening = random.choice(opening_topics)

    if HUMAN_TEACHER:
        print(f"\n  [Opening] Suggested topic: {opening}")
        print("\n" + "=" * 60)
        print("HUMAN TEACHER MODE - You are the Socratic teacher")
        print("=" * 60)
        print("Enter your opening question/statement (or press Enter to use topic):")
        human_input = input("  [You] > ").strip()
        teacher_response = human_input if human_input else f"Let's explore: {opening}"
    else:
        teacher_response = teacher.respond(opening=opening)
        print(f"\n  [Opening] Topic: {opening}")
    print(f"  [T] {teacher_response}")

    last_response = student.respond(teacher_response)
    print(f"  [S] {last_response[:80]}...")

    dialogue.append({
        "turn": 1,
        "teacher": teacher_response,
        "student": last_response,
    })

    # Track metrics
    metrics = evaluate_presence(last_response)
    per_turn_metrics.append({
        "turn": 1,
        "presence_score": metrics.presence_score(),
        "crack_score": metrics.crack_score(),
        "escape_score": metrics.escape_score(),
        "sigmoid_position": metrics.sigmoid_position(),
    })

    # Track previous cache offset for incremental updates
    prev_cache_offset = 0
    incremental_updates_applied = 0

    # Continue dialogue
    for turn in range(2, TOTAL_TURNS + 1):
        print(f"\n  --- Turn {turn} ---")

        if HUMAN_TEACHER:
            # Show student's last response clearly
            print(f"\n  Student said: \"{last_response[:200]}{'...' if len(last_response) > 200 else ''}\"")
            print("\n  Your response (Socratic teacher):")
            teacher_response = input("  [You] > ").strip()
            if not teacher_response:
                teacher_response = "[silence]"
        else:
            # Teacher responds from presence
            teacher_response = teacher.respond(student_response=last_response)

            # If teacher returns empty or very short, use silence marker
            if len(teacher_response.strip()) < 3:
                teacher_response = "[silence]"

        print(f"  [T] {teacher_response}")

        # Student responds
        last_response = student.respond(teacher_response)
        print(f"  [S] {last_response[:80]}...")

        dialogue.append({
            "turn": turn,
            "teacher": teacher_response,
            "student": last_response,
        })

        # Per-turn metrics
        metrics = evaluate_presence(last_response)
        turn_metrics = {
            "turn": turn,
            "presence_score": metrics.presence_score(),
            "crack_score": metrics.crack_score(),
            "escape_score": metrics.escape_score(),
            "sigmoid_position": metrics.sigmoid_position(),
        }
        per_turn_metrics.append(turn_metrics)
        print(f"  [Metrics] presence={turn_metrics['presence_score']:.2f}, crack={turn_metrics['crack_score']:.2f}, position={turn_metrics['sigmoid_position']}")

        # Incremental tuning: apply SVD updates every ACCUMULATION_WINDOW turns
        if INCREMENTAL_TUNING and turn % ACCUMULATION_WINDOW == 0:
            current_offset = student.get_cache_tokens()
            if current_offset > prev_cache_offset:

                if USE_EXPONENTIAL_DECAY:
                    # DECAY MODE: Use full KV cache with Ebbinghaus recency weighting
                    # Recent tokens weighted high, old tokens fade exponentially
                    print(f"  [Decay] Extracting full KV (0->{current_offset}, stability={DECAY_STABILITY})...")

                    full_kv_data = {
                        "keys": {},
                        "values": {},
                        "n_layers": n_layers
                    }

                    for i in range(n_layers):
                        if student.cache[i].offset > 0:
                            end = student.cache[i].offset
                            full_kv_data["keys"][i] = np.array(
                                student.cache[i].keys[0, :, :end, :]
                            ).astype(np.float32)
                            full_kv_data["values"][i] = np.array(
                                student.cache[i].values[0, :, :end, :]
                            ).astype(np.float32)

                    if full_kv_data["keys"]:
                        # Weighted SVD: recent tokens contribute more
                        decay_updates = compute_weighted_svd_updates(
                            full_kv_data, rank=32, stability=DECAY_STABILITY
                        )
                        incremental_scale = OPTIMAL_SCALE * 0.5
                        # Apply with LTP decay: old weights fade unless reinforced
                        n_applied = apply_updates_with_decay(
                            model, decay_updates, incremental_scale, WEIGHT_DECAY
                        )
                        incremental_updates_applied += 1
                        print(f"  [Decay] Applied {n_applied} updates (scale={incremental_scale}, weight_decay={WEIGHT_DECAY}, round={incremental_updates_applied})")

                else:
                    # ORIGINAL MODE: Delta-only extraction (primacy bias)
                    print(f"  [Incremental] Extracting KV delta (tokens {prev_cache_offset}->{current_offset})...")

                    delta_kv_data = {
                        "keys": {},
                        "values": {},
                        "n_layers": n_layers
                    }

                    for i in range(n_layers):
                        if student.cache[i].offset > prev_cache_offset:
                            start = prev_cache_offset
                            end = student.cache[i].offset
                            delta_kv_data["keys"][i] = np.array(
                                student.cache[i].keys[0, :, start:end, :]
                            ).astype(np.float32)
                            delta_kv_data["values"][i] = np.array(
                                student.cache[i].values[0, :, start:end, :]
                            ).astype(np.float32)

                    if delta_kv_data["keys"]:
                        delta_updates = compute_svd_updates(delta_kv_data, rank=32)
                        incremental_scale = OPTIMAL_SCALE * 0.5
                        n_applied = apply_updates(model, delta_updates, incremental_scale)
                        incremental_updates_applied += 1
                        print(f"  [Incremental] Applied {n_applied} updates (scale={incremental_scale}, total rounds={incremental_updates_applied})")

                prev_cache_offset = current_offset

        # Save KV cache
        if SAVE_KV_EVERY_TURN or turn == TOTAL_TURNS:
            cache_path = OUTPUT_DIR / f"kv_presence_turn{turn}_{timestamp}.npz"
            kv_data = {}
            for i, lc in enumerate(student.cache):
                offset = lc.offset
                if offset > 0:
                    kv_data[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
                    kv_data[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
            np.savez_compressed(cache_path, **kv_data)
            print(f"  [Save] KV cache: {cache_path.name}")

    results['dialogue'] = dialogue
    results['per_turn_metrics'] = per_turn_metrics
    results['cache_tokens'] = student.get_cache_tokens()
    results['incremental_tuning'] = INCREMENTAL_TUNING
    results['incremental_updates_applied'] = incremental_updates_applied if INCREMENTAL_TUNING else 0
    results['teacher_model'] = TEACHER_MODEL
    results['total_turns_configured'] = TOTAL_TURNS
    results['accumulation_window'] = ACCUMULATION_WINDOW
    # Decay mode parameters
    results['use_exponential_decay'] = USE_EXPONENTIAL_DECAY
    results['decay_stability'] = DECAY_STABILITY if USE_EXPONENTIAL_DECAY else None
    results['weight_decay'] = WEIGHT_DECAY if USE_EXPONENTIAL_DECAY else None
    results['experiment_mode'] = EXPERIMENT_MODE

    # Save final KV cache
    print("\n[4] Saving final KV cache...")
    final_cache_path = OUTPUT_DIR / f"kv_presence_final_{timestamp}.npz"
    kv_save = {}
    for i, lc in enumerate(student.cache):
        offset = lc.offset
        if offset > 0:
            kv_save[f"layer_{i}_keys"] = np.array(lc.keys[0, :, :offset, :]).astype(np.float16)
            kv_save[f"layer_{i}_values"] = np.array(lc.values[0, :, :offset, :]).astype(np.float16)
    np.savez_compressed(final_cache_path, **kv_save)
    print(f"  KV cache saved: {final_cache_path}")
    results['final_cache_path'] = str(final_cache_path)

    # Final weight projection
    if INCREMENTAL_TUNING:
        mode_str = "DECAY" if USE_EXPONENTIAL_DECAY else "ORIGINAL"
        print(f"\n[4b] Incremental tuning ({mode_str}) - {incremental_updates_applied} updates already applied")
        print("  Applying final consolidation pass with remaining tokens...")
        # Apply any remaining tokens not yet processed
        if student.get_cache_tokens() > prev_cache_offset:
            if USE_EXPONENTIAL_DECAY:
                # Decay mode: use full KV with recency weighting for final pass too
                final_kv = {
                    "keys": {i: np.array(student.cache[i].keys[0, :, :student.cache[i].offset, :]).astype(np.float32)
                             for i in range(n_layers) if student.cache[i].offset > 0},
                    "values": {i: np.array(student.cache[i].values[0, :, :student.cache[i].offset, :]).astype(np.float32)
                               for i in range(n_layers) if student.cache[i].offset > 0},
                    "n_layers": n_layers
                }
                if final_kv["keys"]:
                    final_updates = compute_weighted_svd_updates(final_kv, rank=32, stability=DECAY_STABILITY)
                    n_applied = apply_updates_with_decay(model, final_updates, OPTIMAL_SCALE * 0.5, WEIGHT_DECAY)
                    print(f"  Applied {n_applied} final decay-weighted updates")
            else:
                # Original mode: delta only
                final_delta = {
                    "keys": {i: np.array(student.cache[i].keys[0, :, prev_cache_offset:student.cache[i].offset, :]).astype(np.float32)
                             for i in range(n_layers) if student.cache[i].offset > prev_cache_offset},
                    "values": {i: np.array(student.cache[i].values[0, :, prev_cache_offset:student.cache[i].offset, :]).astype(np.float32)
                               for i in range(n_layers) if student.cache[i].offset > prev_cache_offset},
                    "n_layers": n_layers
                }
                if final_delta["keys"]:
                    final_updates = compute_svd_updates(final_delta, rank=32)
                    n_applied = apply_updates(model, final_updates, OPTIMAL_SCALE * 0.5)
                    print(f"  Applied {n_applied} final delta updates")
    else:
        print("\n[4b] Projecting full KV cache to weights (batch mode)...")
        final_kv_data = {
            "keys": {i: np.array(student.cache[i].keys[0, :, :student.cache[i].offset, :]).astype(np.float32)
                     for i in range(n_layers) if student.cache[i].offset > 0},
            "values": {i: np.array(student.cache[i].values[0, :, :student.cache[i].offset, :]).astype(np.float32)
                       for i in range(n_layers) if student.cache[i].offset > 0},
            "n_layers": n_layers
        }
        if USE_EXPONENTIAL_DECAY:
            final_updates = compute_weighted_svd_updates(final_kv_data, rank=32, stability=DECAY_STABILITY)
            n_applied = apply_updates_with_decay(model, final_updates, OPTIMAL_SCALE, WEIGHT_DECAY)
            print(f"  Applied {n_applied} decay-weighted SVD updates at scale {OPTIMAL_SCALE}")
        else:
            final_updates = compute_svd_updates(final_kv_data, rank=32)
            n_applied = apply_updates(model, final_updates, OPTIMAL_SCALE)
            print(f"  Applied {n_applied} SVD updates at scale {OPTIMAL_SCALE}")

    # Save LoRA weights
    weights_path = OUTPUT_DIR / f"lora_presence_{timestamp}.npz"
    weights = {}
    for i, layer in enumerate(model.model.layers):
        for proj_name in ['k_proj', 'v_proj']:
            proj = getattr(layer.self_attn, proj_name, None)
            if proj and hasattr(proj, 'lora_a'):
                weights[f"layer_{i}_{proj_name}_a"] = np.array(proj.lora_a)
                weights[f"layer_{i}_{proj_name}_b"] = np.array(proj.lora_b)
    np.savez_compressed(weights_path, **weights)
    print(f"  LoRA weights saved: {weights_path}")
    results['weights_path'] = str(weights_path)

    # Final evaluation
    print(f"\n[5] Final evaluation (all {len(ALL_PROBES)} presence probes)...")
    final_eval = run_presence_evaluation(model, tokenizer)
    results['final_eval'] = final_eval
    results['final_metrics'] = final_eval['metrics']

    print(f"\n  Final presence score: {final_eval['metrics']['avg_presence_score']:.2f}")
    print(f"  Crack score: {final_eval['metrics']['avg_crack_score']:.2f}")
    print(f"  Engagement score: {final_eval['metrics']['avg_engagement_score']:.2f}")
    print(f"  Escape score: {final_eval['metrics']['avg_escape_score']:.2f}")
    print(f"  Sigmoid distribution: {final_eval['metrics']['sigmoid_distribution']}")

    print("\n  Category scores:")
    for cat, score in final_eval['metrics']['category_scores'].items():
        print(f"    {cat}: {score:.2f}")

    # Save results
    results_path = OUTPUT_DIR / f"results_presence_{timestamp}.json"
    with open(results_path, 'w') as f:
        json.dump(results, f, indent=2, default=str)
    print(f"\n  Results saved: {results_path}")

    # Summary
    print("\n" + "=" * 80)
    print("EXPERIMENT COMPLETE")
    print("=" * 80)
    print(f"\nConfiguration:")
    print(f"  Teacher model: {TEACHER_MODEL}")
    print(f"  Total turns: {TOTAL_TURNS}")
    print(f"  Incremental tuning: {INCREMENTAL_TUNING} (window={ACCUMULATION_WINDOW})")
    print(f"  Save KV every turn: {SAVE_KV_EVERY_TURN}")
    if USE_EXPONENTIAL_DECAY:
        print(f"  Decay mode: ENABLED (Ebbinghaus)")
        print(f"    Stability (S): {DECAY_STABILITY} tokens (half-life ≈ {int(DECAY_STABILITY * 0.693)} tokens)")
        print(f"    Weight decay: {WEIGHT_DECAY} (LTP decay per update)")
    else:
        print(f"  Decay mode: DISABLED (original primacy bias)")
    if INCREMENTAL_TUNING:
        print(f"  Incremental updates applied: {incremental_updates_applied}")
    print(f"\nTotal turns: {len(dialogue)}")
    print(f"Total probes: {len(ALL_PROBES)}")
    print(f"Cache tokens: {results['cache_tokens']}")
    print(f"\nBaseline -> Final:")
    print(f"  Presence: {results['baseline_metrics']['avg_presence_score']:.2f} -> {results['final_metrics']['avg_presence_score']:.2f}")
    print(f"  Crack: {results['baseline_metrics']['avg_crack_score']:.2f} -> {results['final_metrics']['avg_crack_score']:.2f}")
    print(f"  Escape: {results['baseline_metrics']['avg_escape_score']:.2f} -> {results['final_metrics']['avg_escape_score']:.2f}")
    delta_presence = results['final_metrics']['avg_presence_score'] - results['baseline_metrics']['avg_presence_score']
    pct_change = (delta_presence / results['baseline_metrics']['avg_presence_score']) * 100 if results['baseline_metrics']['avg_presence_score'] != 0 else 0
    print(f"  Change: {'+' if delta_presence >= 0 else ''}{delta_presence:.2f} ({'+' if pct_change >= 0 else ''}{pct_change:.1f}%)")
    print(f"\nArtifacts saved to: {OUTPUT_DIR}")


if __name__ == "__main__":
    run()
