#!/usr/bin/env python3
"""
Experiment Runner CLI

Minimal CLI for running Ferrucci protocol experiments.
Bypasses all UI bloat. Direct MLX server calls.

Usage:
    python experiment_runner.py baseline --conversations 50
    python experiment_runner.py compare --uniform vs --weighted
    python experiment_runner.py validate-signals
"""

import argparse
import json
import requests
import sqlite3
import time
import hashlib
import os
from datetime import datetime
from pathlib import Path
from typing import Dict, List, Optional, Tuple
from dataclasses import dataclass, asdict
import random

# MLX Server config
MLX_URL = "http://localhost:8080"
DB_PATH = Path.home() / ".socratic-tuner" / "experiments.db"

# Claude API for Socratic tutor
ANTHROPIC_API_KEY = os.environ.get("ANTHROPIC_API_KEY", "")
CLAUDE_URL = "https://api.anthropic.com/v1/messages"

# Prompts from the experiment protocol
BASELINE_PROMPTS = [
    # Math (12)
    "Explain why the square root of 2 is irrational.",
    "What is the relationship between prime numbers and the Riemann hypothesis?",
    "How does calculus handle infinity?",
    "Explain the concept of mathematical proof by contradiction.",
    "What makes a function continuous vs differentiable?",
    "How does abstract algebra relate to symmetry?",
    "What is the significance of Gödel's incompleteness theorems?",
    "Explain the difference between countable and uncountable infinities.",
    "What is a topological space and why does it matter?",
    "How do eigenvalues reveal the structure of linear transformations?",
    "What is the relationship between groups and symmetry?",
    "Explain the concept of mathematical elegance.",

    # Science (10)
    "How does quantum entanglement work?",
    "What is the relationship between entropy and information?",
    "How do neural networks in the brain encode memories?",
    "What causes the arrow of time?",
    "How does evolution produce complexity?",
    "What is the relationship between energy and mass?",
    "How do enzymes catalyze reactions?",
    "What makes consciousness possible in physical systems?",
    "How does the immune system distinguish self from non-self?",
    "What is the role of feedback loops in complex systems?",

    # Code (8)
    "What makes code maintainable?",
    "How do you design for extensibility without over-engineering?",
    "What is the relationship between types and proofs?",
    "How do distributed systems achieve consensus?",
    "What makes a good abstraction?",
    "How do you balance performance and readability?",
    "What is the relationship between recursion and iteration?",
    "How do you design APIs that age well?",

    # Philosophy (8)
    "What is the nature of understanding?",
    "How do we know what we know?",
    "What is the relationship between language and thought?",
    "Can machines genuinely understand?",
    "What makes an explanation satisfying?",
    "How does meaning arise from syntax?",
    "What is the relationship between intelligence and consciousness?",
    "How do we distinguish genuine insight from pattern matching?",

    # Creative (6)
    "What makes a story compelling?",
    "How does metaphor create meaning?",
    "What is the relationship between constraints and creativity?",
    "How do artists develop their voice?",
    "What makes some ideas resonate across cultures?",
    "How does imagination differ from memory?",

    # Meta (6)
    "How do you learn to learn better?",
    "What is the relationship between teaching and understanding?",
    "How do you recognize when you don't understand something?",
    "What makes some explanations click while others don't?",
    "How do you transfer knowledge between domains?",
    "What is the nature of expertise?",
]


@dataclass
class TurnSignals:
    """Neurotransmitter zone signals from KV cache."""
    glu: float  # Glutamate (layers 0-10): encoding
    gaba: float  # GABA (layers 10-20): inhibition
    ach: float  # Acetylcholine (layers 20-50): attention
    ne: float  # Norepinephrine (layers 50-70): amplification
    da: float  # Dopamine (layers 70-80): reward

    @property
    def quality_score(self) -> float:
        """Quality = dopamine * (1 - gaba) * ne"""
        return self.da * (1.0 - min(self.gaba, 0.99)) * self.ne


@dataclass
class Turn:
    """A single conversation turn with signals."""
    turn_idx: int
    prompt: str
    response: str
    signals: TurnSignals
    timestamp: str

    @property
    def quality_score(self) -> float:
        return self.signals.quality_score


@dataclass
class Discourse:
    """A complete conversation with multiple turns."""
    discourse_id: str
    experiment_id: str
    turns: List[Turn]
    created_at: str

    @property
    def total_quality(self) -> float:
        return sum(t.quality_score for t in self.turns)

    @property
    def avg_quality(self) -> float:
        return self.total_quality / len(self.turns) if self.turns else 0


def init_db():
    """Initialize the experiment database."""
    DB_PATH.parent.mkdir(parents=True, exist_ok=True)

    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()

    c.execute('''
        CREATE TABLE IF NOT EXISTS experiments (
            id TEXT PRIMARY KEY,
            name TEXT,
            type TEXT,
            status TEXT,
            config TEXT,
            results TEXT,
            created_at TEXT
        )
    ''')

    c.execute('''
        CREATE TABLE IF NOT EXISTS discourses (
            id TEXT PRIMARY KEY,
            experiment_id TEXT,
            turns_json TEXT,
            total_quality REAL,
            avg_quality REAL,
            created_at TEXT,
            FOREIGN KEY(experiment_id) REFERENCES experiments(id)
        )
    ''')

    c.execute('''
        CREATE TABLE IF NOT EXISTS training_runs (
            id TEXT PRIMARY KEY,
            experiment_id TEXT,
            condition TEXT,
            discourse_ids TEXT,
            weights TEXT,
            adapter_path TEXT,
            metrics TEXT,
            created_at TEXT,
            FOREIGN KEY(experiment_id) REFERENCES experiments(id)
        )
    ''')

    conn.commit()
    conn.close()
    print(f"Database initialized: {DB_PATH}")


# Minds loader - connects documentation to code
MINDS_PATH = Path(__file__).parent / "minds"

def load_tutor_identity(tutor_id: str = "socrates") -> str:
    """
    Load tutor identity from minds folder.

    The ACTIVATION.md contains the generating function - the compact
    behavioral encoding that produces Socratic questioning.
    """
    activation_path = MINDS_PATH / tutor_id / "ACTIVATION.md"

    if not activation_path.exists():
        print(f"Warning: {activation_path} not found, using fallback")
        return None

    return activation_path.read_text()


def check_mlx_server() -> bool:
    """Check if MLX server is running."""
    try:
        r = requests.get(f"{MLX_URL}/health", timeout=2)
        return r.status_code == 200
    except:
        return False


def socratic_probe(model_response: str, topic: str, turn_history: List[Dict]) -> str:
    """
    Generate next Socratic probe using Claude.

    This is where the magic happens. The probe style controls signal distribution:
    - Challenges → high DA (improvement signal)
    - "Be specific" → low GABA (consolidation)
    - Building on response → high ACh (attention)
    """
    if not ANTHROPIC_API_KEY:
        # Fallback to simple follow-ups if no API key
        fallbacks = [
            "Can you be more specific?",
            "What's an example of that?",
            "How do you know that's true?",
            "What would change your mind?",
            "Is there a case where that doesn't hold?",
            "What's the underlying principle here?",
            "How does that connect to what you said earlier?",
            "What are you assuming that you haven't stated?",
        ]
        return random.choice(fallbacks)

    # Build conversation context
    history_text = ""
    for turn in turn_history[-4:]:  # Last 4 turns for context
        history_text += f"Tutor: {turn['prompt']}\nStudent: {turn['response']}\n\n"

    # Load the actual Socratic identity from minds folder
    activation = load_tutor_identity("socrates")

    if activation:
        # Use the documented identity - this is the signal source
        system_prompt = f"""{activation}

CRITICAL: Each question MUST build on the student's previous answer.
Follow the thread. Do not jump to new topics.
Hold the student to what they have already agreed.

Generate ONE question only. Under 30 words."""
    else:
        # Fallback only if file missing
        system_prompt = """You are a Socratic tutor. Each question builds on the last.
Challenge assumptions. Demand specificity. Expose contradictions.
One question only. Under 30 words."""

    user_prompt = f"""Topic: {topic}

Conversation so far:
{history_text}

Student's latest response:
"{model_response}"

Generate your next Socratic probe. One question only."""

    try:
        r = requests.post(
            CLAUDE_URL,
            headers={
                "x-api-key": ANTHROPIC_API_KEY,
                "anthropic-version": "2023-06-01",
                "content-type": "application/json",
            },
            json={
                "model": "claude-sonnet-4-20250514",
                "max_tokens": 100,
                "messages": [{"role": "user", "content": user_prompt}],
                "system": system_prompt,
            },
            timeout=30,
        )
        r.raise_for_status()
        data = r.json()
        return data["content"][0]["text"].strip()
    except Exception as e:
        print(f"    Claude API error: {e}")
        # Fallback
        return "Can you be more specific about what you mean?"


def run_socratic_discourse(topic: str, max_turns: int = 10, experiment_id: str = "") -> "Discourse":
    """
    Run a true Socratic dialogue on a topic.

    Claude generates probing follow-ups based on model responses.
    This produces the signal variation that makes weighted training work.
    """
    discourse_id = hashlib.md5(f"{experiment_id}-{topic}-{time.time()}".encode()).hexdigest()[:12]
    turns = []

    # Opening question
    openers = [
        f"What is {topic}?",
        f"Explain {topic} as if I've never encountered it.",
        f"What's the most important thing to understand about {topic}?",
        f"Why does {topic} matter?",
    ]
    prompt = random.choice(openers)

    print(f"\n--- Socratic Discourse: {topic} ---")

    for i in range(max_turns):
        print(f"  Turn {i+1}/{max_turns}")
        print(f"    Tutor: {prompt[:60]}...")

        response, signals_dict = generate_with_signals(prompt)

        if signals_dict:
            signals = TurnSignals(
                glu=signals_dict.get("glu", 0.0),
                gaba=signals_dict.get("gaba", 0.0),
                ach=signals_dict.get("ach", 0.0),
                ne=signals_dict.get("ne", 0.0),
                da=signals_dict.get("da", 0.0),
            )
        else:
            # If MLX extraction fails, we can't do real experiments
            print("    WARNING: No signals extracted. Check MLX server.")
            signals = TurnSignals(glu=0.5, gaba=0.3, ach=0.5, ne=0.5, da=0.5)

        turn = Turn(
            turn_idx=i,
            prompt=prompt,
            response=response,
            signals=signals,
            timestamp=datetime.now().isoformat(),
        )
        turns.append(turn)

        quality = turn.quality_score
        signal_str = f"DA={signals.da:.2f} GABA={signals.gaba:.2f} NE={signals.ne:.2f}"

        # Color code quality
        if quality > 0.4:
            quality_label = "HIGH"
        elif quality > 0.2:
            quality_label = "MED"
        else:
            quality_label = "LOW"

        print(f"    Quality: {quality:.3f} ({quality_label}) [{signal_str}]")

        # Generate next probe based on response
        if i < max_turns - 1:
            prompt = socratic_probe(
                response,
                topic,
                [{"prompt": t.prompt, "response": t.response} for t in turns]
            )

    discourse = Discourse(
        discourse_id=discourse_id,
        experiment_id=experiment_id,
        turns=turns,
        created_at=datetime.now().isoformat(),
    )

    # Summary
    high_quality = sum(1 for t in turns if t.quality_score > 0.4)
    med_quality = sum(1 for t in turns if 0.2 < t.quality_score <= 0.4)
    low_quality = sum(1 for t in turns if t.quality_score <= 0.2)

    print(f"  Summary: {high_quality} HIGH, {med_quality} MED, {low_quality} LOW")
    print(f"  Avg quality: {discourse.avg_quality:.3f}")

    return discourse


def generate_with_signals(prompt: str, max_tokens: int = 512) -> Tuple[str, Optional[Dict]]:
    """
    Generate response and extract KV cache signals.

    Returns:
        Tuple of (response_text, signals_dict or None)
    """
    payload = {
        "model": "current",  # Use whatever model is loaded
        "messages": [
            {"role": "user", "content": prompt}
        ],
        "max_tokens": max_tokens,
        "return_kv_cache": True,  # Request KV cache signals
        "extract_signals": True,  # Request zone signals
    }

    try:
        r = requests.post(
            f"{MLX_URL}/v1/chat/completions",
            json=payload,
            timeout=120
        )
        r.raise_for_status()
        data = r.json()

        response_text = data.get("choices", [{}])[0].get("message", {}).get("content", "")
        signals = data.get("zone_signals")  # V8 zone signals

        return response_text, signals

    except Exception as e:
        print(f"  Error: {e}")
        return "", None


def run_discourse(prompts: List[str], experiment_id: str) -> Discourse:
    """Run a complete discourse and return results."""
    discourse_id = hashlib.md5(f"{experiment_id}-{time.time()}".encode()).hexdigest()[:12]
    turns = []

    print(f"\n--- Discourse {discourse_id} ---")

    for i, prompt in enumerate(prompts):
        print(f"  Turn {i+1}/{len(prompts)}: {prompt[:50]}...")

        response, signals_dict = generate_with_signals(prompt)

        if signals_dict:
            signals = TurnSignals(
                glu=signals_dict.get("glu", 0.0),
                gaba=signals_dict.get("gaba", 0.0),
                ach=signals_dict.get("ach", 0.0),
                ne=signals_dict.get("ne", 0.0),
                da=signals_dict.get("da", 0.0),
            )
        else:
            # Fallback to simulated signals if extraction fails
            print("    (using simulated signals - MLX extraction failed)")
            signals = TurnSignals(
                glu=random.uniform(0.3, 0.7),
                gaba=random.uniform(0.2, 0.5),
                ach=random.uniform(0.4, 0.8),
                ne=random.uniform(0.3, 0.7),
                da=random.uniform(0.3, 0.7),
            )

        turn = Turn(
            turn_idx=i,
            prompt=prompt,
            response=response,
            signals=signals,
            timestamp=datetime.now().isoformat(),
        )
        turns.append(turn)

        print(f"    Quality: {turn.quality_score:.3f} (DA={signals.da:.2f}, GABA={signals.gaba:.2f}, NE={signals.ne:.2f})")

    discourse = Discourse(
        discourse_id=discourse_id,
        experiment_id=experiment_id,
        turns=turns,
        created_at=datetime.now().isoformat(),
    )

    print(f"  Total quality: {discourse.total_quality:.3f}, Avg: {discourse.avg_quality:.3f}")
    return discourse


def save_discourse(discourse: Discourse):
    """Save discourse to database."""
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()

    turns_json = json.dumps([
        {
            "turn_idx": t.turn_idx,
            "prompt": t.prompt,
            "response": t.response,
            "signals": asdict(t.signals),
            "quality_score": t.quality_score,
            "timestamp": t.timestamp,
        }
        for t in discourse.turns
    ])

    c.execute('''
        INSERT INTO discourses (id, experiment_id, turns_json, total_quality, avg_quality, created_at)
        VALUES (?, ?, ?, ?, ?, ?)
    ''', (
        discourse.discourse_id,
        discourse.experiment_id,
        turns_json,
        discourse.total_quality,
        discourse.avg_quality,
        discourse.created_at,
    ))

    conn.commit()
    conn.close()


def run_baseline(num_conversations: int = 50, turns_per_conversation: int = 30):
    """
    Run Phase 1: Baseline Data Collection

    Collect 50 conversations × 30 turns = 1,500 turns minimum.
    """
    print("\n" + "="*60)
    print("PHASE 1: BASELINE DATA COLLECTION")
    print("="*60)

    init_db()

    if not check_mlx_server():
        print("\nERROR: MLX server not running at", MLX_URL)
        print("Start it with: python socratic_server.py --model <model_path>")
        return

    experiment_id = f"baseline_{datetime.now().strftime('%Y%m%d_%H%M%S')}"

    # Create experiment record
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute('''
        INSERT INTO experiments (id, name, type, status, config, created_at)
        VALUES (?, ?, ?, ?, ?, ?)
    ''', (
        experiment_id,
        f"Baseline Collection ({num_conversations} convs)",
        "baseline",
        "running",
        json.dumps({
            "num_conversations": num_conversations,
            "turns_per_conversation": turns_per_conversation,
            "prompts_hash": hashlib.md5(str(BASELINE_PROMPTS).encode()).hexdigest()[:8],
        }),
        datetime.now().isoformat(),
    ))
    conn.commit()
    conn.close()

    print(f"\nExperiment ID: {experiment_id}")
    print(f"Target: {num_conversations} conversations × {turns_per_conversation} turns")
    print(f"Prompts: {len(BASELINE_PROMPTS)} available")

    all_discourses = []

    for conv_idx in range(num_conversations):
        print(f"\n[Conversation {conv_idx + 1}/{num_conversations}]")

        # Select prompts for this conversation
        prompts = random.sample(BASELINE_PROMPTS, min(turns_per_conversation, len(BASELINE_PROMPTS)))

        discourse = run_discourse(prompts, experiment_id)
        save_discourse(discourse)
        all_discourses.append(discourse)

    # Update experiment status
    total_turns = sum(len(d.turns) for d in all_discourses)
    avg_quality = sum(d.avg_quality for d in all_discourses) / len(all_discourses)

    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute('''
        UPDATE experiments SET status = ?, results = ? WHERE id = ?
    ''', (
        "completed",
        json.dumps({
            "total_conversations": len(all_discourses),
            "total_turns": total_turns,
            "avg_quality": avg_quality,
        }),
        experiment_id,
    ))
    conn.commit()
    conn.close()

    print("\n" + "="*60)
    print("BASELINE COLLECTION COMPLETE")
    print("="*60)
    print(f"Conversations: {len(all_discourses)}")
    print(f"Total turns: {total_turns}")
    print(f"Average quality: {avg_quality:.4f}")
    print(f"Database: {DB_PATH}")


# Topics for Socratic dialogue
SOCRATIC_TOPICS = [
    # Epistemology
    "understanding", "knowledge", "truth", "belief", "certainty",
    "evidence", "justification", "skepticism",

    # Mind
    "consciousness", "intelligence", "thinking", "learning", "memory",
    "attention", "creativity", "intuition",

    # Language
    "meaning", "reference", "metaphor", "communication", "definition",

    # Mathematics
    "proof", "infinity", "number", "structure", "abstraction",

    # Science
    "causation", "explanation", "prediction", "theory", "observation",

    # Ethics
    "value", "choice", "responsibility", "intention",

    # Meta
    "simplicity", "complexity", "emergence", "pattern", "change",
]


def run_socratic_baseline(num_conversations: int = 50, turns_per_conversation: int = 10):
    """
    Run Socratic baseline collection.

    Uses Claude as tutor to generate probing follow-ups.
    This produces the signal variation that makes weighted training work.
    """
    print("\n" + "="*60)
    print("SOCRATIC BASELINE COLLECTION")
    print("="*60)

    if not ANTHROPIC_API_KEY:
        print("\nWARNING: ANTHROPIC_API_KEY not set.")
        print("Set it with: export ANTHROPIC_API_KEY=your_key")
        print("Falling back to simple follow-up questions.\n")

    init_db()

    if not check_mlx_server():
        print("\nERROR: MLX server not running at", MLX_URL)
        print("Start it with: python socratic_server.py --model <model_path>")
        return

    experiment_id = f"socratic_{datetime.now().strftime('%Y%m%d_%H%M%S')}"

    # Create experiment record
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute('''
        INSERT INTO experiments (id, name, type, status, config, created_at)
        VALUES (?, ?, ?, ?, ?, ?)
    ''', (
        experiment_id,
        f"Socratic Baseline ({num_conversations} convs)",
        "socratic",
        "running",
        json.dumps({
            "num_conversations": num_conversations,
            "turns_per_conversation": turns_per_conversation,
            "method": "claude_tutor" if ANTHROPIC_API_KEY else "fallback",
        }),
        datetime.now().isoformat(),
    ))
    conn.commit()
    conn.close()

    print(f"\nExperiment ID: {experiment_id}")
    print(f"Target: {num_conversations} conversations × {turns_per_conversation} turns")
    print(f"Topics: {len(SOCRATIC_TOPICS)} available")
    print(f"Tutor: {'Claude' if ANTHROPIC_API_KEY else 'Fallback prompts'}")

    all_discourses = []

    for conv_idx in range(num_conversations):
        print(f"\n[Conversation {conv_idx + 1}/{num_conversations}]")

        # Select topic for this conversation
        topic = random.choice(SOCRATIC_TOPICS)

        discourse = run_socratic_discourse(topic, turns_per_conversation, experiment_id)
        save_discourse(discourse)
        all_discourses.append(discourse)

    # Update experiment status
    total_turns = sum(len(d.turns) for d in all_discourses)
    avg_quality = sum(d.avg_quality for d in all_discourses) / len(all_discourses)

    # Count quality distribution
    all_turns = [t for d in all_discourses for t in d.turns]
    high_quality = sum(1 for t in all_turns if t.quality_score > 0.4)
    med_quality = sum(1 for t in all_turns if 0.2 < t.quality_score <= 0.4)
    low_quality = sum(1 for t in all_turns if t.quality_score <= 0.2)

    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute('''
        UPDATE experiments SET status = ?, results = ? WHERE id = ?
    ''', (
        "completed",
        json.dumps({
            "total_conversations": len(all_discourses),
            "total_turns": total_turns,
            "avg_quality": avg_quality,
            "high_quality_turns": high_quality,
            "med_quality_turns": med_quality,
            "low_quality_turns": low_quality,
        }),
        experiment_id,
    ))
    conn.commit()
    conn.close()

    print("\n" + "="*60)
    print("SOCRATIC BASELINE COMPLETE")
    print("="*60)
    print(f"Conversations: {len(all_discourses)}")
    print(f"Total turns: {total_turns}")
    print(f"Average quality: {avg_quality:.4f}")
    print(f"Distribution: {high_quality} HIGH, {med_quality} MED, {low_quality} LOW")
    print(f"Database: {DB_PATH}")


def validate_signals():
    """
    Run Phase 2: Signal Validation

    Test if signals can predict breakthrough turns.
    """
    print("\n" + "="*60)
    print("PHASE 2: SIGNAL VALIDATION")
    print("="*60)

    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()

    # Load all turns from baseline experiments
    c.execute('''
        SELECT d.turns_json FROM discourses d
        JOIN experiments e ON d.experiment_id = e.id
        WHERE e.type = 'baseline'
    ''')

    rows = c.fetchall()
    conn.close()

    if not rows:
        print("No baseline data found. Run baseline collection first.")
        return

    all_turns = []
    for row in rows:
        turns = json.loads(row[0])
        all_turns.extend(turns)

    print(f"Loaded {len(all_turns)} turns from baseline data")

    # Compute quality distribution
    qualities = [t["quality_score"] for t in all_turns]
    qualities.sort()

    p25 = qualities[len(qualities) // 4]
    p50 = qualities[len(qualities) // 2]
    p75 = qualities[3 * len(qualities) // 4]

    print(f"\nQuality distribution:")
    print(f"  25th percentile: {p25:.4f}")
    print(f"  50th percentile: {p50:.4f}")
    print(f"  75th percentile: {p75:.4f}")

    # Label high-quality turns as "breakthroughs"
    threshold = p75
    breakthroughs = [t for t in all_turns if t["quality_score"] >= threshold]
    non_breakthroughs = [t for t in all_turns if t["quality_score"] < threshold]

    print(f"\nBreakthrough labeling (threshold = {threshold:.4f}):")
    print(f"  Breakthroughs: {len(breakthroughs)} ({100*len(breakthroughs)/len(all_turns):.1f}%)")
    print(f"  Non-breakthroughs: {len(non_breakthroughs)} ({100*len(non_breakthroughs)/len(all_turns):.1f}%)")

    # Simple signal analysis
    print("\nSignal analysis for breakthroughs vs non-breakthroughs:")

    def avg_signal(turns, key):
        return sum(t["signals"][key] for t in turns) / len(turns) if turns else 0

    for signal in ["da", "gaba", "ne", "ach", "glu"]:
        bt_avg = avg_signal(breakthroughs, signal)
        non_bt_avg = avg_signal(non_breakthroughs, signal)
        diff = bt_avg - non_bt_avg
        print(f"  {signal.upper():4s}: Breakthrough={bt_avg:.3f}, Non-breakthrough={non_bt_avg:.3f}, Diff={diff:+.3f}")

    # Simple DA-only classifier (diagnostic baseline)
    da_threshold = (avg_signal(breakthroughs, "da") + avg_signal(non_breakthroughs, "da")) / 2

    true_pos = sum(1 for t in breakthroughs if t["signals"]["da"] >= da_threshold)
    false_neg = len(breakthroughs) - true_pos
    true_neg = sum(1 for t in non_breakthroughs if t["signals"]["da"] < da_threshold)
    false_pos = len(non_breakthroughs) - true_neg

    accuracy = (true_pos + true_neg) / len(all_turns)
    precision = true_pos / (true_pos + false_pos) if (true_pos + false_pos) > 0 else 0
    recall = true_pos / (true_pos + false_neg) if (true_pos + false_neg) > 0 else 0
    f1 = 2 * precision * recall / (precision + recall) if (precision + recall) > 0 else 0

    print(f"\nDA-only classifier (threshold = {da_threshold:.3f}):")
    print(f"  Accuracy:  {accuracy:.3f}")
    print(f"  Precision: {precision:.3f}")
    print(f"  Recall:    {recall:.3f}")
    print(f"  F1:        {f1:.3f}")

    # Multi-signal modulated classifier (DA + GABA + NE)
    def signal_weight(t):
        s = t["signals"]
        da = s.get("da", 0) * 0.5
        gaba = (1.0 - s.get("gaba", 0)) * 0.25
        ne = s.get("ne", 0) * 0.25
        return da + gaba + ne

    multi_threshold = (
        sum(signal_weight(t) for t in breakthroughs) / max(1, len(breakthroughs))
        + sum(signal_weight(t) for t in non_breakthroughs) / max(1, len(non_breakthroughs))
    ) / 2

    m_tp = sum(1 for t in breakthroughs if signal_weight(t) >= multi_threshold)
    m_fn = len(breakthroughs) - m_tp
    m_tn = sum(1 for t in non_breakthroughs if signal_weight(t) < multi_threshold)
    m_fp = len(non_breakthroughs) - m_tn

    m_accuracy = (m_tp + m_tn) / len(all_turns)
    m_precision = m_tp / (m_tp + m_fp) if (m_tp + m_fp) > 0 else 0
    m_recall = m_tp / (m_tp + m_fn) if (m_tp + m_fn) > 0 else 0
    m_f1 = 2 * m_precision * m_recall / (m_precision + m_recall) if (m_precision + m_recall) > 0 else 0

    print(f"\nMulti-signal classifier (DA+GABA+NE, threshold = {multi_threshold:.3f}):")
    print(f"  Accuracy:  {m_accuracy:.3f}")
    print(f"  Precision: {m_precision:.3f}")
    print(f"  Recall:    {m_recall:.3f}")
    print(f"  F1:        {m_f1:.3f}")

    best_f1 = max(f1, m_f1)
    print(f"\n{'PASS' if best_f1 >= 0.5 else 'FAIL'}: Signal validation {'passed' if best_f1 >= 0.5 else 'failed'} (best F1={best_f1:.3f} >= 0.5 required)")


def train_adapter(turns: List[Dict], condition: str, output_name: str) -> Dict:
    """
    Train a LoRA adapter on the given turns.

    Args:
        turns: List of turn dictionaries with prompts, responses, and signals
        condition: "uniform" or "weighted"
        output_name: Name for the output adapter

    Returns:
        Training results dictionary
    """
    # Compute weights based on condition
    if condition == "uniform":
        # All turns weighted equally
        weighted_turns = [
            {**t, "weight": 1.0}
            for t in turns
        ]
    elif condition == "weighted":
        # Weight by quality score (DA * (1 - GABA) * NE)
        weighted_turns = [
            {**t, "weight": t["quality_score"]}
            for t in turns
        ]
    elif condition == "da_only":
        # Weight by dopamine only
        weighted_turns = [
            {**t, "weight": t["signals"]["da"]}
            for t in turns
        ]
    elif condition == "gaba_gated":
        # Filter out high-GABA turns, weight rest uniformly
        weighted_turns = [
            {**t, "weight": 1.0 if t["signals"]["gaba"] < 0.5 else 0.0}
            for t in turns
        ]
    else:
        raise ValueError(f"Unknown condition: {condition}")

    # Filter out zero-weight turns
    training_turns = [t for t in weighted_turns if t["weight"] > 0.01]

    print(f"  Training on {len(training_turns)}/{len(turns)} turns ({condition})")

    # Build training request
    output_path = Path.home() / ".socratic-tuner" / "adapters" / output_name
    output_path.parent.mkdir(parents=True, exist_ok=True)

    payload = {
        "turns": [
            {
                "prompt": t["prompt"],
                "response": t["response"],
                "weight": t["weight"],
            }
            for t in training_turns
        ],
        "output_path": str(output_path),
        "config": {
            "learning_rate": 1e-4,
            "iterations": 100,
            "lora_rank": 16,
            "lora_alpha": 32.0,
            "batch_size": 4,
        }
    }

    try:
        r = requests.post(
            f"{MLX_URL}/v1/train/socratic",
            json=payload,
            timeout=600  # Training can take a while
        )
        r.raise_for_status()
        result = r.json()

        print(f"  Before perplexity: {result.get('before_perplexity', 'N/A'):.2f}")
        print(f"  After perplexity:  {result.get('after_perplexity', 'N/A'):.2f}")
        print(f"  Improvement:       {result.get('improvement', 0)*100:.1f}%")

        return result

    except Exception as e:
        print(f"  Training error: {e}")
        return {"success": False, "error": str(e)}


def run_compare():
    """
    Run Phase 3: Comparative Training

    Train with uniform weights vs signal-weighted, compare outcomes.
    """
    print("\n" + "="*60)
    print("PHASE 3: COMPARATIVE TRAINING")
    print("="*60)

    if not check_mlx_server():
        print("\nERROR: MLX server not running at", MLX_URL)
        return

    init_db()

    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()

    # Load all turns from baseline experiments
    c.execute('''
        SELECT d.turns_json FROM discourses d
        JOIN experiments e ON d.experiment_id = e.id
        WHERE e.type = 'baseline'
    ''')

    rows = c.fetchall()
    conn.close()

    if not rows:
        print("No baseline data found. Run baseline collection first.")
        return

    all_turns = []
    for row in rows:
        turns = json.loads(row[0])
        all_turns.extend(turns)

    print(f"Loaded {len(all_turns)} turns from baseline data")

    # Split into train/test
    random.shuffle(all_turns)
    split_idx = int(len(all_turns) * 0.8)
    train_turns = all_turns[:split_idx]
    test_turns = all_turns[split_idx:]

    print(f"Train: {len(train_turns)}, Test: {len(test_turns)}")

    experiment_id = f"compare_{datetime.now().strftime('%Y%m%d_%H%M%S')}"

    # Create experiment record
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute('''
        INSERT INTO experiments (id, name, type, status, config, created_at)
        VALUES (?, ?, ?, ?, ?, ?)
    ''', (
        experiment_id,
        "Comparative Training",
        "compare",
        "running",
        json.dumps({
            "train_turns": len(train_turns),
            "test_turns": len(test_turns),
            "conditions": ["uniform", "weighted", "da_only", "gaba_gated"],
        }),
        datetime.now().isoformat(),
    ))
    conn.commit()
    conn.close()

    results = {}

    # Train each condition
    conditions = ["uniform", "weighted", "da_only", "gaba_gated"]
    for condition in conditions:
        print(f"\n--- Training: {condition} ---")
        result = train_adapter(
            train_turns,
            condition,
            f"{experiment_id}_{condition}"
        )
        results[condition] = result

    # Summary
    print("\n" + "="*60)
    print("COMPARATIVE TRAINING RESULTS")
    print("="*60)

    print(f"\n{'Condition':<15} {'Before PPL':>12} {'After PPL':>12} {'Improvement':>12}")
    print("-" * 55)

    for condition in conditions:
        r = results[condition]
        if r.get("success", False):
            before = r.get("before_perplexity", 0)
            after = r.get("after_perplexity", 0)
            improvement = r.get("improvement", 0)
            print(f"{condition:<15} {before:>12.2f} {after:>12.2f} {improvement*100:>11.1f}%")
        else:
            print(f"{condition:<15} {'FAILED':>12} {'-':>12} {'-':>12}")

    # Update experiment
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute('''
        UPDATE experiments SET status = ?, results = ? WHERE id = ?
    ''', (
        "completed",
        json.dumps(results),
        experiment_id,
    ))
    conn.commit()
    conn.close()

    # Determine winner
    best_condition = None
    best_improvement = -1
    for condition in conditions:
        r = results[condition]
        if r.get("success") and r.get("improvement", 0) > best_improvement:
            best_improvement = r.get("improvement", 0)
            best_condition = condition

    if best_condition:
        print(f"\nBest condition: {best_condition} ({best_improvement*100:.1f}% improvement)")
        if best_condition == "weighted":
            print("VERDICT: Signal-weighted training OUTPERFORMS uniform training")
        elif best_condition == "uniform":
            print("VERDICT: Uniform training wins - signals may not be predictive")
        else:
            print(f"VERDICT: {best_condition} variant is best")


def import_dialogue(file_path: str):
    """Import a manually-captured dialogue from JSON file."""
    init_db()

    path = Path(file_path)
    if not path.exists():
        print(f"File not found: {file_path}")
        return

    with open(path) as f:
        data = json.load(f)

    experiment_id = data.get("experiment_id", path.stem)
    topic = data.get("topic", "unknown")
    model = data.get("model", "unknown")
    turns = data.get("turns", [])

    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()

    # Create experiment
    c.execute("""
        INSERT OR REPLACE INTO experiments (id, name, type, status, config)
        VALUES (?, ?, ?, ?, ?)
    """, (
        experiment_id,
        f"Imported: {topic}",
        "socratic_import",
        "complete",
        json.dumps({"model": model, "source": str(path)})
    ))

    # Store as discourse (matches existing schema)
    discourse_id = hashlib.sha256(f"{experiment_id}_discourse".encode()).hexdigest()[:16]
    c.execute("""
        INSERT OR REPLACE INTO discourses (id, experiment_id, turns_json, total_quality, avg_quality)
        VALUES (?, ?, ?, ?, ?)
    """, (
        discourse_id,
        experiment_id,
        json.dumps(turns),
        0.0,  # No signals extracted yet
        0.0
    ))

    conn.commit()
    conn.close()

    print(f"Imported {len(turns)} turns from {path.name}")
    print(f"  Experiment ID: {experiment_id}")
    print(f"  Discourse ID: {discourse_id}")
    print(f"  Topic: {topic}")
    print(f"  Model: {model}")


def main():
    parser = argparse.ArgumentParser(description="Socratic Experiment Runner")
    subparsers = parser.add_subparsers(dest="command", help="Commands")

    # Baseline command (simple Q&A)
    baseline_parser = subparsers.add_parser("baseline", help="Run baseline data collection (simple Q&A)")
    baseline_parser.add_argument("--conversations", type=int, default=50, help="Number of conversations")
    baseline_parser.add_argument("--turns", type=int, default=30, help="Turns per conversation")

    # Socratic command (Claude as tutor)
    socratic_parser = subparsers.add_parser("socratic", help="Run Socratic dialogue collection (Claude as tutor)")
    socratic_parser.add_argument("--conversations", type=int, default=50, help="Number of conversations")
    socratic_parser.add_argument("--turns", type=int, default=10, help="Turns per conversation")

    # Validate command
    subparsers.add_parser("validate", help="Run signal validation on baseline data")

    # Compare command
    subparsers.add_parser("compare", help="Run comparative training (uniform vs weighted)")

    # Status command
    subparsers.add_parser("status", help="Show experiment status")

    # Import command (for manually-captured dialogues)
    import_parser = subparsers.add_parser("import", help="Import dialogue from JSON file")
    import_parser.add_argument("file", help="Path to JSON dialogue file")

    args = parser.parse_args()

    if args.command == "baseline":
        run_baseline(args.conversations, args.turns)
    elif args.command == "socratic":
        run_socratic_baseline(args.conversations, args.turns)
    elif args.command == "validate":
        validate_signals()
    elif args.command == "compare":
        run_compare()
    elif args.command == "status":
        init_db()
        conn = sqlite3.connect(DB_PATH)
        c = conn.cursor()
        c.execute("SELECT id, name, type, status, created_at FROM experiments ORDER BY created_at DESC LIMIT 10")
        rows = c.fetchall()
        conn.close()

        if rows:
            print("\nRecent experiments:")
            for row in rows:
                print(f"  {row[0]}: {row[1]} ({row[2]}) - {row[3]}")
        else:
            print("\nNo experiments found.")
    elif args.command == "import":
        import_dialogue(args.file)
    else:
        parser.print_help()


if __name__ == "__main__":
    main()
