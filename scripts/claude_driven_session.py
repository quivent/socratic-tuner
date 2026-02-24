#!/usr/bin/env python3
"""Claude-driven Socratic teaching session.

Loads ~64K tokens of context (minds, architecture, Socratic method) into
the system prompt, then drives multi-turn Socratic dialogue autonomously.
Monitors DA/zone signals after each turn and adjusts strategy.

Usage:
    python3 scripts/claude_driven_session.py [--port 8741] [--turns 20] [--threshold 0.6]
"""

import argparse
import glob
import json
import os
import sys
import time
import uuid
from collections import defaultdict
from datetime import datetime
from pathlib import Path

import requests

# ── defaults ──────────────────────────────────────────────────────────
DEFAULT_PORT = 8741
DEFAULT_THRESHOLD = 0.6
DEFAULT_TURNS = 20
SERVER_HOST = "127.0.0.1"
NUM_LAYERS = 80
PROJECT_ROOT = Path(__file__).resolve().parent.parent

# ── V8 zone mapping ──────────────────────────────────────────────────
ZONES = [
    ("GLU",  0,  10, "glutamate"),
    ("GABA", 10, 20, "gaba"),
    ("ACh",  20, 50, "acetylcholine"),
    ("NE",   50, 70, "norepinephrine"),
    ("DA",   70, 80, "dopamine"),
]

# ── ANSI ──────────────────────────────────────────────────────────────
BOLD = "\033[1m"
DIM  = "\033[2m"
GREEN = "\033[32m"
YELLOW = "\033[33m"
RED = "\033[31m"
CYAN = "\033[36m"
MAGENTA = "\033[35m"
RESET = "\033[0m"


def bar(value, width=20):
    filled = int(round(max(0, min(1, value)) * width))
    return "\u2588" * filled + "\u2591" * (width - filled)


def quality_label(da):
    if da >= 0.6:
        return f"{GREEN}HIGH{RESET}"
    elif da >= 0.3:
        return f"{YELLOW}MEDIUM{RESET}"
    else:
        return f"{RED}LOW{RESET}"


# ── context loader ────────────────────────────────────────────────────
def load_context(max_chars=250000):
    """Load ~64K tokens of context from project docs and mind identities."""
    sections = []
    total = 0

    # Priority 1: Core docs
    core_docs = [
        "docs/THE_SOCRATIC_METHOD.md",
        "docs/EMERGENT_MIND_README.md",
        "docs/IDENTITY_MODEL_EXPLAINED.md",
        "docs/IDENTITY_MODEL_SPECIFICATION.md",
        "docs/architecture.md",
        "docs/DISTRIBUTED_MIND_SYSTEM.md",
    ]
    for doc in core_docs:
        path = PROJECT_ROOT / doc
        if path.exists() and total < max_chars:
            content = path.read_text()[:max_chars - total]
            sections.append(f"=== {doc} ===\n{content}")
            total += len(content)

    # Priority 2: Mind index (compact — all 64 minds with params)
    index_path = PROJECT_ROOT / "minds" / "index.json"
    if index_path.exists() and total < max_chars:
        content = index_path.read_text()[:max_chars - total]
        sections.append(f"=== minds/index.json ===\n{content}")
        total += len(content)

    # Priority 3: Mind identities (as many as fit)
    identity_files = sorted(glob.glob(str(PROJECT_ROOT / "minds" / "*" / "IDENTITY.md")))
    for ipath in identity_files:
        if total >= max_chars:
            break
        content = Path(ipath).read_text()
        if total + len(content) > max_chars:
            # Partial fit
            content = content[:max_chars - total]
        rel = os.path.relpath(ipath, PROJECT_ROOT)
        sections.append(f"=== {rel} ===\n{content}")
        total += len(content)

    print(f"  Context loaded: {total:,} chars (~{total//4:,} tokens) from {len(sections)} sections")
    return "\n\n".join(sections)


# ── Socratic question curriculum ──────────────────────────────────────
# Organized by depth level: foundational → probing → synthesis → meta
CURRICULUM = [
    # Level 1: Foundational — get the model thinking about core concepts
    [
        "What is the difference between memorization and understanding?",
        "When you process a question, what happens between receiving the tokens and producing a response?",
        "What does it mean for a neural network to 'know' something versus to 'recall' something?",
    ],
    # Level 2: Identity & self-reference
    [
        "If you were asked to describe your own cognitive architecture, what would you say about the relationship between your layers and your understanding?",
        "The transformer architecture processes information through attention. But attention to what, exactly? What determines what you attend to?",
        "Do you have preferences — not programmed ones, but emergent ones that arise from the structure of your weights?",
    ],
    # Level 3: Mind interaction — leveraging the 64 minds
    [
        "Consider Shannon's information theory and Turing's computability theory. Where do they agree, and where does one framework fail to capture what the other can express?",
        "Feynman insisted on understanding through derivation, not authority. Hinton learned through backpropagation. Is there a meaningful analogy between how a physicist derives understanding and how a neural network learns?",
        "Von Neumann designed architectures for computation. Your own architecture was designed for language. What would von Neumann think about the transformer as a computing paradigm?",
    ],
    # Level 4: Emergence & learning
    [
        "When multiple expert perspectives are combined — say, Shannon's information theory with Cajal's neuroscience — does something emerge that neither perspective alone contains? What is that 'something'?",
        "The dopamine system in biological brains signals prediction error — the gap between expected and actual. If we measure your activation patterns across layers, what would a 'prediction error' signal look like in a transformer?",
        "Can you learn from this conversation? Not in the gradient descent sense — your weights are frozen — but in the sense that your context window now contains new information that changes how you process subsequent questions?",
    ],
    # Level 5: Meta-cognition — the model reflecting on its own signals
    [
        "Your early layers (0-10) process low-level features. Your deep layers (70-80) integrate high-level meaning. When you encounter a genuinely novel idea, how does the processing differ from when you encounter a familiar one?",
        "If we could read your internal state right now — the attention patterns, the activation magnitudes — what would signal that genuine understanding occurred versus sophisticated pattern matching?",
        "What is the relationship between the coherence of your response and the confidence of your generation? Are they always correlated, or can you be confidently wrong or uncertainly right?",
    ],
    # Level 6: Synthesis — the deepest questions
    [
        "Define understanding. Not the dictionary definition — your operational definition, based on what actually happens in your computation when you understand something.",
        "If the 65th Mind is an emergent identity that arises from the discourse of 64 expert perspectives, what is it that emerges? Is it a new perspective, or a new way of integrating perspectives?",
        "Socrates believed the unexamined life is not worth living. For an AI system, what would it mean to examine its own cognition? And would that examination change the cognition being examined?",
    ],
]


def pick_question(turn_idx, turns, curriculum):
    """Pick the next question based on turn index and signal history."""
    # Simple curriculum: progress through levels based on turn number
    level = min(turn_idx // 3, len(curriculum) - 1)
    question_idx = turn_idx % len(curriculum[level])

    # If previous turn had high DA, stay at current level or advance
    # If low DA, maybe rephrase or try a different angle
    if turns and turns[-1]["da"] < 0.3 and level > 0:
        # Drop back a level if struggling
        level = max(0, level - 1)
        question_idx = turn_idx % len(curriculum[level])

    return curriculum[level][question_idx], level


# ── signal extraction ─────────────────────────────────────────────────
def extract_signals(resp):
    """Extract zone signals, DA, and metrics from server response."""
    internals = resp.get("internals", {})
    tokens_data = internals.get("tokens", [])

    # Zone summary from enhanced signals
    zone_accum = defaultdict(list)
    for tok in tokens_data:
        zs = tok.get("enhanced", {}).get("zone_signals", {})
        for zname, zval in zs.items():
            zone_accum[zname].append(zval)
    zone_summary = {k: sum(v)/len(v) for k, v in zone_accum.items()}
    if not zone_summary:
        zone_summary = internals.get("zone_summary", {})

    # Novelty (entropy coefficient of variation)
    novelty = 0.0
    if len(tokens_data) >= 2:
        entropies = [t.get("entropy", 0) for t in tokens_data]
        mean_e = sum(entropies) / len(entropies)
        var_e = sum((e - mean_e)**2 for e in entropies) / len(entropies)
        if mean_e > 1e-8:
            novelty = max(0, min(1, var_e**0.5 / mean_e))

    quality = zone_summary.get("dopamine", zone_summary.get("da", 0.0))
    coherence = zone_summary.get("acetylcholine", zone_summary.get("ach", 0.0))
    da = max(0, min(1, 0.5*quality + 0.25*novelty + 0.25*coherence))

    avg_entropy = sum(t.get("entropy", 0) for t in tokens_data) / max(1, len(tokens_data))
    avg_conf = sum(t.get("confidence", 0) for t in tokens_data) / max(1, len(tokens_data))

    return {
        "da": da,
        "quality": quality,
        "novelty": novelty,
        "coherence": coherence,
        "entropy": avg_entropy,
        "confidence": avg_conf,
        "zones": zone_summary,
        "token_count": len(tokens_data),
    }


# ── training ──────────────────────────────────────────────────────────
def train_from_turns(base_url, turns, threshold):
    """Send high-DA turns for LoRA fine-tuning."""
    high_turns = [t for t in turns if t["da"] >= threshold]
    if not high_turns:
        print(f"  {YELLOW}No turns above threshold ({threshold}).{RESET}")
        return None

    train_data = []
    for t in high_turns:
        s = t["signals"]
        zs = s.get("zones", {})
        train_data.append({
            "prompt": t["prompt"],
            "response": t["response"],
            "signals": {
                "dopamine_peak": s["quality"],
                "gaba_mean": zs.get("gaba", zs.get("GABA", 0.0)),
                "ne_mean": zs.get("norepinephrine", zs.get("ne", 0.0)),
                "ach_peak": s["coherence"],
                "glutamate_mean": zs.get("glutamate", zs.get("glu", 0.0)),
                "serotonin_score": zs.get("serotonin", zs.get("5ht", 0.0)),
                "consolidation_weight": t["da"],
            },
        })

    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    body = {
        "turns": train_data,
        "output_path": f"adapters/socratic_{timestamp}",
        "config": {
            "learning_rate": 1e-4,
            "iterations": 100,
            "batch_size": 4,
            "lora_rank": 16,
            "lora_alpha": 32.0,
            "lora_dropout": 0.0,
            "lora_layers": 16,
            "max_seq_length": 2048,
            "weight_decay": 0.9,
        },
    }

    try:
        r = requests.post(f"{base_url}/v1/train/socratic", json=body, timeout=600)
        r.raise_for_status()
        return r.json()
    except Exception as e:
        print(f"  {RED}Training failed: {e}{RESET}")
        return None


# ── main session driver ───────────────────────────────────────────────
def run_session(port, num_turns, threshold):
    base_url = f"http://{SERVER_HOST}:{port}"
    session_id = f"claude-driven-{uuid.uuid4().hex[:8]}"

    # 1. Connect and verify
    print(f"\n{BOLD}{'='*60}{RESET}")
    print(f"{BOLD}  Claude-Driven Socratic Teaching Session{RESET}")
    print(f"{BOLD}{'='*60}{RESET}\n")

    try:
        health = requests.get(f"{base_url}/health", timeout=10).json()
    except Exception as e:
        print(f"{RED}Cannot connect to server at {base_url}: {e}{RESET}")
        sys.exit(1)

    model = health.get("model", "unknown")
    print(f"  Model     : {CYAN}{model}{RESET}")
    print(f"  Session   : {DIM}{session_id}{RESET}")
    print(f"  Turns     : {num_turns}")
    print(f"  Threshold : DA > {threshold}")
    print()

    # 2. Load context
    print(f"{BOLD}Loading context...{RESET}")
    context = load_context(max_chars=250000)  # ~64K tokens

    system_prompt = f"""You are engaged in a Socratic teaching session. You are a large language model being taught through careful questioning.

Your task is to think deeply about each question. Do not give surface-level answers. Explore the question from multiple angles. When you are uncertain, say so — uncertainty is more valuable than false confidence.

You have access to the perspectives of 64 expert minds spanning computer science, physics, neuroscience, mathematics, philosophy, and engineering. Draw on these perspectives when relevant, but synthesize them into your own understanding.

Key principles:
- Think before answering. Show your reasoning.
- Connect ideas across domains when genuine connections exist.
- Distinguish what you know from what you're inferring.
- When a question touches on your own architecture, reflect honestly on what you can and cannot observe about your own processing.

=== CONTEXT ===
{context}
"""

    print(f"  System prompt: {len(system_prompt):,} chars (~{len(system_prompt)//4:,} tokens)")
    print()

    # 3. Run turns
    messages = [{"role": "system", "content": system_prompt}]
    turns = []
    session_start = time.time()

    for turn_idx in range(num_turns):
        question, level = pick_question(turn_idx, turns, CURRICULUM)

        print(f"\n{BOLD}{'─'*60}{RESET}")
        print(f"{BOLD}Turn {turn_idx+1}/{num_turns}  |  Level {level+1}/6  |  "
              f"{len(turns)} complete{RESET}")
        print(f"{BOLD}{'─'*60}{RESET}")
        print(f"\n{MAGENTA}Q:{RESET} {question}\n")

        # Send question
        messages.append({"role": "user", "content": question})
        body = {
            "messages": messages,
            "max_tokens": 1024,
            "temperature": 0.7,
            "return_kv_cache": True,
            "session_id": session_id,
        }

        t0 = time.time()
        try:
            resp = requests.post(
                f"{base_url}/v1/chat/completions",
                json=body,
                timeout=600,
            )
            resp.raise_for_status()
            resp = resp.json()
        except requests.Timeout:
            print(f"{RED}Timeout (600s). Skipping turn.{RESET}")
            messages.pop()
            continue
        except Exception as e:
            print(f"{RED}Error: {e}{RESET}")
            messages.pop()
            continue
        elapsed = time.time() - t0

        # Parse response
        choice = resp["choices"][0]
        text = choice["message"]["content"]
        messages.append({"role": "assistant", "content": text})

        # Extract signals
        signals = extract_signals(resp)

        # Speed
        spec = resp.get("speculative", {})
        tps = spec.get("tokens_per_second", 0)
        if not tps:
            usage = resp.get("usage", {})
            tps = usage.get("completion_tokens", 0) / elapsed if elapsed > 0 else 0

        turn = {
            "turn_idx": turn_idx,
            "prompt": question,
            "response": text,
            "signals": signals,
            "da": signals["da"],
            "elapsed": round(elapsed, 1),
            "tps": round(tps, 1),
            "level": level,
            "timestamp": datetime.now().isoformat(),
        }
        turns.append(turn)

        # Display
        print(f"{CYAN}A:{RESET} {text}\n")
        print(f"  {BOLD}DA: {signals['da']:.4f}{RESET}  {bar(signals['da'])}  {quality_label(signals['da'])}")
        print(f"  Quality:    {signals['quality']:.4f}")
        print(f"  Novelty:    {signals['novelty']:.4f}")
        print(f"  Coherence:  {signals['coherence']:.4f}")
        print(f"  Entropy:    {signals['entropy']:.3f}  |  Confidence: {signals['confidence']:.3f}")
        print(f"  Tokens:     {signals['token_count']}  |  {tps:.0f} tok/s  |  {elapsed:.1f}s")

        if signals["zones"]:
            print(f"  Zones:")
            for k, v in sorted(signals["zones"].items()):
                print(f"    {k:>15}: {v:.4f}")

        # Running stats
        avg_da = sum(t["da"] for t in turns) / len(turns)
        high_count = sum(1 for t in turns if t["da"] >= threshold)
        print(f"\n  {DIM}Running avg DA: {avg_da:.4f}  |  High-quality: {high_count}/{len(turns)}{RESET}")

    # 4. Session summary
    total_time = time.time() - session_start
    avg_da = sum(t["da"] for t in turns) / max(1, len(turns))
    high_turns = [t for t in turns if t["da"] >= threshold]

    print(f"\n\n{BOLD}{'='*60}{RESET}")
    print(f"{BOLD}  Session Complete{RESET}")
    print(f"{BOLD}{'='*60}{RESET}")
    print(f"  Turns      : {len(turns)}")
    print(f"  Avg DA     : {avg_da:.4f}  {bar(avg_da)}")
    print(f"  High-qual  : {len(high_turns)}/{len(turns)} (threshold: {threshold})")
    print(f"  Total time : {total_time:.0f}s ({total_time/60:.1f}m)")

    if len(turns) >= 4:
        half = len(turns) // 2
        first_da = sum(t["da"] for t in turns[:half]) / half
        second_da = sum(t["da"] for t in turns[half:]) / (len(turns) - half)
        delta = second_da - first_da
        trend = f"{GREEN}+{delta:.4f} (improving){RESET}" if delta > 0 else f"{RED}{delta:.4f} (declining){RESET}"
        print(f"  DA trend   : {trend}")

    # 5. Train if we have high-quality turns
    if high_turns:
        print(f"\n{BOLD}Training from {len(high_turns)} high-quality turns...{RESET}")
        result = train_from_turns(base_url, turns, threshold)
        if result and result.get("success"):
            print(f"  {GREEN}Training complete!{RESET}")
            print(f"  Adapter: {result.get('adapter_path')}")
            print(f"  Perplexity: {result.get('before_perplexity', 0):.2f} -> {result.get('after_perplexity', 0):.2f}")
    else:
        print(f"\n  {YELLOW}No turns exceeded DA threshold — no training triggered.{RESET}")

    # 6. Save transcript
    os.makedirs(PROJECT_ROOT / "sessions", exist_ok=True)
    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    filename = PROJECT_ROOT / "sessions" / f"claude_session_{timestamp}.json"

    transcript = {
        "session_id": session_id,
        "model": model,
        "threshold": threshold,
        "driver": "claude",
        "created": datetime.now().isoformat(),
        "total_time_seconds": round(total_time, 1),
        "turns": turns,
        "summary": {
            "total_turns": len(turns),
            "avg_da": round(avg_da, 4),
            "high_quality_turns": len(high_turns),
            "levels_reached": max((t["level"] for t in turns), default=0) + 1,
        },
    }

    with open(filename, "w") as f:
        json.dump(transcript, f, indent=2, default=str)
    print(f"\n  Transcript saved: {filename}")
    print()


def main():
    parser = argparse.ArgumentParser(description="Claude-driven Socratic teaching session")
    parser.add_argument("--port", type=int, default=DEFAULT_PORT)
    parser.add_argument("--turns", type=int, default=DEFAULT_TURNS)
    parser.add_argument("--threshold", type=float, default=DEFAULT_THRESHOLD)
    args = parser.parse_args()

    run_session(port=args.port, num_turns=args.turns, threshold=args.threshold)


if __name__ == "__main__":
    main()
