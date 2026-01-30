#!/usr/bin/env python3
"""
MINIMAL SIGNAL VALIDATION EXPERIMENT RUNNER

Direct Python to MLX server. No bullshit.

Usage:
    python run_experiment.py --model 3B --turns 20 --conversations 5
    python run_experiment.py --model 3B --conversations 10 --use-speculative
    python run_experiment.py --server-only
    python run_experiment.py --train-only --discourse-id <uuid>
"""

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass
from datetime import datetime
import json
import os
import random
import sqlite3
import subprocess
import sys
import time
from typing import Dict, List, Optional, Any
import uuid

import requests

# Configuration
MLX_SERVER_PORT = 8080
MLX_SERVER_HOST = "127.0.0.1"
DB_PATH = os.path.expanduser("~/.socratic-tuner/socratic_tuner.db")

# Model paths
MODELS = {
    "1B": "mlx-community/Llama-3.2-1B-Instruct-4bit",
    "3B": "mlx-community/Llama-3.2-3B-Instruct-4bit",
    "70B": "mlx-community/Llama-3.3-70B-Instruct-4bit",
}

# Socratic prompts for experiments (diverse domains as per protocol)
EXPERIMENT_PROMPTS = {
    "math": [
        "Let's work through this step by step: What is 17 * 23?",
        "Explain why the square root of 2 is irrational.",
        "If a^2 + b^2 = c^2, what does this tell us about the relationship between a, b, and c?",
        "Walk me through solving: 2x + 5 = 13",
        "What's the pattern in: 1, 1, 2, 3, 5, 8, ...?",
    ],
    "reasoning": [
        "If all cats have tails, and Fluffy is a cat, what can we conclude?",
        "A bat and ball cost $1.10 total. The bat costs $1 more than the ball. What does the ball cost?",
        "Three boxes: one has only apples, one only oranges, one has both. All labels are wrong. You can pick one fruit from one box. How do you label them all correctly?",
        "Why might correlation not imply causation? Give an example.",
        "If it takes 5 machines 5 minutes to make 5 widgets, how long would it take 100 machines to make 100 widgets?",
    ],
    "meta": [
        "What are you uncertain about in your previous response?",
        "If you had to rate your confidence in that answer from 1-10, what would it be and why?",
        "What would make you change your mind about this?",
        "Can you identify any assumptions you made?",
        "What's the weakest part of your reasoning?",
    ],
}


@dataclass
class TurnSignals:
    """Signals extracted from a single turn"""
    turn_idx: int
    gaba_mean: float
    dopamine_peak: float
    ne_mean: float
    ach_peak: float
    glutamate_mean: float
    serotonin_score: float
    consolidation_weight: float


@dataclass
class Turn:
    """A single conversation turn"""
    turn_idx: int
    user_prompt: str
    model_response: str
    signals: TurnSignals
    delta: float


class MLXServerManager:
    """Manages the MLX Socratic server process"""

    def __init__(self, model_id: str = "3B"):
        self.model_id = model_id
        self.model_path = MODELS.get(model_id, MODELS["3B"])
        self.process = None
        self.server_script = os.path.expanduser("~/mlx-fork/mlx-lm/socratic_server.py")
        self._session = requests.Session()  # Reuse connections for health checks

    def start(self) -> bool:
        """Start the MLX server. Returns True if successful."""
        if self.is_running():
            print(f"Server already running at http://{MLX_SERVER_HOST}:{MLX_SERVER_PORT}")
            return True

        print(f"Starting MLX server with {self.model_id} model...")
        print(f"Model: {self.model_path}")

        # Check server script exists
        if not os.path.exists(self.server_script):
            print(f"ERROR: Server script not found: {self.server_script}")
            return False

        # Start server
        cmd = [
            "python3", self.server_script,
            "--model", self.model_path,
            "--port", str(MLX_SERVER_PORT),
        ]

        log_path = "/tmp/mlx_server.log"
        with open(log_path, "w") as log_file:
            self.process = subprocess.Popen(
                cmd,
                stdout=log_file,
                stderr=subprocess.STDOUT,
            )

        # Save PID
        with open("/tmp/mlx_server.pid", "w") as f:
            f.write(str(self.process.pid))

        # Wait for server to be ready
        print("Waiting for server to load model (this may take a minute)...")
        for i in range(120):  # 2 minute timeout
            if self.is_running():
                print(f"Server ready after {i+1} seconds")
                return True
            time.sleep(1)
            if i % 10 == 9:
                print(f"  Still loading... ({i+1}s)")

        print("ERROR: Server failed to start. Check /tmp/mlx_server.log")
        return False

    def stop(self):
        """Stop the MLX server"""
        if self.process:
            self.process.terminate()
            self.process.wait()
            self.process = None

        # Also kill by PID file if exists
        pid_path = "/tmp/mlx_server.pid"
        if os.path.exists(pid_path):
            with open(pid_path) as f:
                pid = int(f.read().strip())
            try:
                os.kill(pid, 15)  # SIGTERM
            except ProcessLookupError:
                pass
            os.remove(pid_path)

        print("Server stopped")

    def is_running(self) -> bool:
        """Check if server is responding"""
        try:
            r = self._session.get(f"http://{MLX_SERVER_HOST}:{MLX_SERVER_PORT}/health", timeout=2)
            return r.status_code == 200
        except Exception:
            return False


class ExperimentRunner:
    """Runs signal validation experiments"""

    def __init__(self, db_path: str = DB_PATH, use_speculative: bool = False):
        self.db_path = db_path
        self.base_url = f"http://{MLX_SERVER_HOST}:{MLX_SERVER_PORT}"
        self.use_speculative = use_speculative

        # Connection pooling - reuse TCP connections
        self.session = requests.Session()

        # Configure connection pool
        adapter = requests.adapters.HTTPAdapter(
            pool_connections=4,
            pool_maxsize=8,
            max_retries=3,
        )
        self.session.mount('http://', adapter)

    def generate_with_signals(self, messages: List[Dict[str, str]]) -> Dict[str, Any]:
        """Send generation request and get response with KV cache signals"""
        # Use speculative endpoint if enabled and available
        if self.use_speculative:
            endpoint = f"{self.base_url}/v1/speculative/completions"
        else:
            endpoint = f"{self.base_url}/v1/chat/completions"

        response = self.session.post(
            endpoint,
            json={
                "messages": messages,
                "max_tokens": 512,
                "temperature": 0.7,
                "return_kv_cache": True,
            },
            timeout=120,
        )
        response.raise_for_status()
        return response.json()

    def extract_signals(self, result: Dict[str, Any], turn_idx: int) -> TurnSignals:
        """Extract neurotransmitter signals from generation result"""
        zone = result.get("internals", {}).get("zone_summary", {})

        # Get raw values
        glu = zone.get("glu", 0.5)
        gaba = zone.get("gaba", 0.0)  # Delta value
        ach = zone.get("ach", 0.5)
        ne = zone.get("ne", 0.5)
        da = zone.get("da", 0.0)  # Delta value

        # Compute serotonin as stability (inverse of GABA variance)
        serotonin = 1.0 / (1.0 + abs(gaba))

        # Compute consolidation weight
        consolidation_weight = max(0.0, da) * (1.0 - abs(gaba) * 0.5)

        return TurnSignals(
            turn_idx=turn_idx,
            gaba_mean=abs(gaba),  # Use absolute for mean
            dopamine_peak=max(0.0, da),  # Positive delta only
            ne_mean=ne,
            ach_peak=ach,
            glutamate_mean=glu,
            serotonin_score=serotonin,
            consolidation_weight=consolidation_weight,
        )

    def run_conversation(self, experiment_id: str, name: str, num_turns: int = 20) -> str:
        """Run a single conversation and save to database"""

        # Create discourse in database
        discourse_id = str(uuid.uuid4())
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()

        now = datetime.utcnow().isoformat()
        cursor.execute(
            "INSERT INTO discourses (id, experiment_id, name, created_at) VALUES (?, ?, ?, ?)",
            (discourse_id, experiment_id, name, now)
        )
        conn.commit()

        # Build conversation
        messages = [{"role": "system", "content": "You are a helpful assistant engaged in Socratic dialogue. Think step by step."}]
        turns = []
        total_delta = 0.0
        prev_signals = None  # Track per-conversation, not globally

        print(f"\n--- Conversation: {name} ---")

        for turn_idx in range(num_turns):
            # Pick a prompt
            domain = random.choice(list(EXPERIMENT_PROMPTS.keys()))
            if turn_idx > 0 and random.random() < 0.3:
                domain = "meta"
            prompt = random.choice(EXPERIMENT_PROMPTS[domain])

            messages.append({"role": "user", "content": prompt})

            try:
                result = self.generate_with_signals(messages)
                response_text = result["choices"][0]["message"]["content"]
                signals = self.extract_signals(result, turn_idx)

                # Compute delta from previous turn
                if prev_signals:
                    delta = signals.dopamine_peak - prev_signals.dopamine_peak
                else:
                    delta = signals.dopamine_peak
                prev_signals = signals
                total_delta += delta

                turn = Turn(
                    turn_idx=turn_idx,
                    user_prompt=prompt,
                    model_response=response_text,
                    signals=signals,
                    delta=delta,
                )
                turns.append(turn)

                print(f"  Turn {turn_idx}: DA={signals.dopamine_peak:.3f} GABA={signals.gaba_mean:.3f} delta={delta:.3f}")

                # Save turn to database
                turn_id = str(uuid.uuid4())
                cursor.execute("""
                    INSERT INTO turns (
                        id, discourse_id, turn_idx, user_prompt, model_response,
                        gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean,
                        serotonin_score, consolidation_weight, layer_distribution,
                        delta, created_at
                    ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                """, (
                    turn_id, discourse_id, turn_idx, prompt, response_text,
                    signals.gaba_mean, signals.dopamine_peak, signals.ne_mean,
                    signals.ach_peak, signals.glutamate_mean, signals.serotonin_score,
                    signals.consolidation_weight, "[]", delta, now
                ))
                conn.commit()

                messages.append({"role": "assistant", "content": response_text})

            except Exception as e:
                print(f"  Turn {turn_idx} FAILED: {e}")
                continue

        # Update discourse totals
        cursor.execute(
            "UPDATE discourses SET total_turns = ?, total_delta = ? WHERE id = ?",
            (len(turns), total_delta, discourse_id)
        )
        conn.commit()
        conn.close()

        print(f"Conversation complete: {len(turns)} turns, total_delta={total_delta:.3f}")
        return discourse_id

    def train_from_discourse(
        self,
        discourse_id: str,
        mode: str = "da_weighted",
        threshold: float = 0.3,
    ) -> Dict[str, Any]:
        """
        Trigger training from a discourse.

        Modes:
        - uniform: All turns weighted equally
        - da_weighted: Weight by dopamine signal
        - gaba_gated: Exclude high-GABA turns
        """

        # Get turns from database
        conn = sqlite3.connect(self.db_path)
        cursor = conn.cursor()
        cursor.execute("""
            SELECT user_prompt, model_response, dopamine_peak, gaba_mean, ne_mean,
                   consolidation_weight
            FROM turns WHERE discourse_id = ? ORDER BY turn_idx
        """, (discourse_id,))
        rows = cursor.fetchall()
        conn.close()

        if not rows:
            return {"error": "No turns found"}

        # Build training turns with continuous signal-modulated weights
        # No binary gate — every turn teaches something, signals modulate intensity
        training_turns = []
        for row in rows:
            prompt, response, da, gaba, ne, cw = row

            # Compute weight based on mode
            if mode == "uniform":
                weight = 1.0
            elif mode == "signal_modulated":
                # Continuous landscape: DA drives reward, GABA inhibits,
                # NE amplifies novelty. Floor at 0.05 — nothing is fully erased.
                da_component = da * 0.5
                gaba_component = (1.0 - gaba) * 0.25  # Low GABA = clarity
                ne_component = ne * 0.25               # High NE = salience
                weight = max(0.05, da_component + gaba_component + ne_component)
            elif mode == "da_weighted":
                # Legacy mode preserved but softened: sigmoid-like curve
                # instead of hard threshold. Low DA still contributes.
                weight = max(0.05, da ** 2)  # Quadratic: emphasizes high DA, never zero
            elif mode == "gaba_gated":
                # GABA as soft inhibition rather than binary gate
                inhibition = max(0.0, gaba - threshold) * 2.0  # Ramp above threshold
                weight = max(0.05, da * (1.0 - min(1.0, inhibition)))
            else:
                weight = cw  # Default to consolidation weight

            training_turns.append({
                "prompt": prompt,
                "response": response,
                "signals": {
                    "dopamine_peak": da,
                    "gaba_mean": gaba,
                    "ne_mean": ne,
                    "total_delta": cw,
                },
                "weight": weight,
            })

        print(f"\nTraining with {len(training_turns)}/{len(rows)} turns (mode={mode})")

        # Send training request (uses session for connection reuse)
        output_path = os.path.expanduser(f"~/.socratic-tuner/adapters/{mode}_{discourse_id[:8]}")

        response = self.session.post(
            f"{self.base_url}/v1/train/socratic",
            json={
                "turns": training_turns,
                "output_path": output_path,
                "config": {
                    "learning_rate": 1e-4,
                    "iterations": 100,
                    "lora_rank": 8,
                },
            },
            timeout=600,
        )

        if response.status_code != 200:
            return {"error": response.text}

        return response.json()


def run_full_experiment(args):
    """Run the complete signal validation experiment"""

    # Start server
    server = MLXServerManager(args.model)
    if not server.start():
        print("FATAL: Could not start MLX server")
        sys.exit(1)

    try:
        runner = ExperimentRunner(use_speculative=args.use_speculative)

        # Create experiment in database
        experiment_id = str(uuid.uuid4())
        conn = sqlite3.connect(DB_PATH)
        cursor = conn.cursor()

        now = datetime.utcnow().isoformat()
        config = json.dumps({
            "model": args.model,
            "turns_per_conversation": args.turns,
            "num_conversations": args.conversations,
            "use_speculative": args.use_speculative,
            "parallel_conversations": args.parallel,
        })

        cursor.execute("""
            INSERT INTO experiments (id, name, description, experiment_type, status, created_at, updated_at, config)
            VALUES (?, ?, ?, ?, 'running', ?, ?, ?)
        """, (
            experiment_id,
            f"Signal Validation {args.model}",
            f"Validating neurotransmitter signals with {args.conversations} conversations",
            "SIGNAL_VALIDATION_V1",
            now, now, config
        ))
        conn.commit()
        conn.close()

        print(f"\n=== Starting Experiment {experiment_id[:8]} ===")
        print(f"Model: {args.model}")
        print(f"Conversations: {args.conversations}")
        print(f"Turns per conversation: {args.turns}")
        print(f"Speculative decoding: {args.use_speculative}")
        print(f"Parallel workers: {args.parallel}")

        # Run conversations in parallel
        discourse_ids = []
        start_time = time.time()

        if args.parallel > 1:
            # Parallel execution - each worker gets its own runner with connection pool
            def run_one(i):
                worker_runner = ExperimentRunner(use_speculative=args.use_speculative)
                return worker_runner.run_conversation(
                    experiment_id=experiment_id,
                    name=f"Conversation {i+1}",
                    num_turns=args.turns,
                )

            with ThreadPoolExecutor(max_workers=args.parallel) as executor:
                futures = {executor.submit(run_one, i): i for i in range(args.conversations)}
                for future in as_completed(futures):
                    try:
                        discourse_id = future.result()
                        discourse_ids.append(discourse_id)
                    except Exception as e:
                        print(f"Conversation failed: {e}")
        else:
            # Sequential (original behavior)
            for i in range(args.conversations):
                discourse_id = runner.run_conversation(
                    experiment_id=experiment_id,
                    name=f"Conversation {i+1}",
                    num_turns=args.turns,
                )
                discourse_ids.append(discourse_id)

        elapsed = time.time() - start_time
        print(f"\nAll conversations complete in {elapsed:.1f}s")

        # Run training comparisons
        print("\n=== Training Comparison ===")

        # Pick first discourse for training
        discourse_id = discourse_ids[0]

        # Uniform training
        print("\n--- Uniform Weighting ---")
        uniform_result = runner.train_from_discourse(discourse_id, mode="uniform")
        print(f"Result: {json.dumps(uniform_result, indent=2)}")

        # DA-weighted training
        print("\n--- DA-Weighted ---")
        da_result = runner.train_from_discourse(discourse_id, mode="da_weighted")
        print(f"Result: {json.dumps(da_result, indent=2)}")

        # GABA-gated training
        print("\n--- GABA-Gated ---")
        gaba_result = runner.train_from_discourse(discourse_id, mode="gaba_gated")
        print(f"Result: {json.dumps(gaba_result, indent=2)}")

        # Compare results
        print("\n=== RESULTS ===")
        for name, result in [("Uniform", uniform_result), ("DA-Weighted", da_result), ("GABA-Gated", gaba_result)]:
            if "error" not in result:
                improvement = result.get("improvement", 0) * 100
                before = result.get("before_perplexity", 0)
                after = result.get("after_perplexity", 0)
                print(f"{name}: Before={before:.2f} After={after:.2f} Improvement={improvement:.1f}%")
            else:
                print(f"{name}: FAILED - {result.get('error')}")

        # Update experiment status
        conn = sqlite3.connect(DB_PATH)
        cursor = conn.cursor()
        results = json.dumps({
            "uniform": uniform_result,
            "da_weighted": da_result,
            "gaba_gated": gaba_result,
        })
        cursor.execute(
            "UPDATE experiments SET status = 'completed', results = ?, updated_at = ? WHERE id = ?",
            (results, datetime.utcnow().isoformat(), experiment_id)
        )
        conn.commit()
        conn.close()

        print(f"\nExperiment {experiment_id[:8]} complete!")

    finally:
        if args.keep_server:
            print("Server kept running (--keep-server)")
        else:
            server.stop()


def main():
    parser = argparse.ArgumentParser(description="Run Socratic signal validation experiments")
    parser.add_argument("--model", choices=["1B", "3B", "70B"], default="3B",
                       help="Model size (default: 3B)")
    parser.add_argument("--turns", type=int, default=20,
                       help="Turns per conversation (default: 20)")
    parser.add_argument("--conversations", type=int, default=5,
                       help="Number of conversations (default: 5)")
    parser.add_argument("--parallel", type=int, default=1,
                       help="Parallel conversation workers (default: 1)")
    parser.add_argument("--use-speculative", action="store_true",
                       help="Use speculative decoding (requires draft model on server)")
    parser.add_argument("--server-only", action="store_true",
                       help="Just start the server and exit")
    parser.add_argument("--stop-server", action="store_true",
                       help="Stop any running server")
    parser.add_argument("--train-only", action="store_true",
                       help="Train from existing discourse")
    parser.add_argument("--discourse-id", type=str,
                       help="Discourse ID for --train-only")
    parser.add_argument("--keep-server", action="store_true",
                       help="Don't stop server after experiment")

    args = parser.parse_args()

    if args.stop_server:
        server = MLXServerManager()
        server.stop()
        return

    if args.server_only:
        server = MLXServerManager(args.model)
        server.start()
        print(f"\nServer running at http://{MLX_SERVER_HOST}:{MLX_SERVER_PORT}")
        print("Press Ctrl+C to stop, or run: python run_experiment.py --stop-server")
        try:
            while True:
                time.sleep(1)
        except KeyboardInterrupt:
            server.stop()
        return

    if args.train_only:
        if not args.discourse_id:
            print("ERROR: --train-only requires --discourse-id")
            sys.exit(1)
        if not MLXServerManager().is_running():
            print("ERROR: Server not running. Start with: python run_experiment.py --server-only")
            sys.exit(1)
        runner = ExperimentRunner(use_speculative=False)
        result = runner.train_from_discourse(args.discourse_id)
        print(json.dumps(result, indent=2))
        return

    # Run full experiment
    run_full_experiment(args)


if __name__ == "__main__":
    main()
