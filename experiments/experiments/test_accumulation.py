#!/usr/bin/env python3
"""
Test Accumulation - Does Learning Accumulate Across Sessions?

Protocol:
1. Measure baseline on test prompts
2. Run 5 turns of Socratic dialogue, measure
3. Save checkpoint
4. Load checkpoint
5. Run 5 more turns, measure
6. Compare: Should show progression

This tests whether multiple training sessions build on each other,
rather than starting fresh each time.

Run:
    python experiments/test_accumulation.py

    # More sessions
    python experiments/test_accumulation.py --sessions 5
"""

import os
import sys
import time
import json
import tempfile
from datetime import datetime
from pathlib import Path
from typing import Dict, List

# Add paths
sys.path.insert(0, os.path.expanduser("~/Eigen"))
sys.path.insert(0, str(Path(__file__).parent.parent))

import numpy as np
import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Import our modules
from checkpoint import CheckpointManager, CheckpointMetadata
from bio_propagate import BiologicalPropagator, BioParams
from socratic_metrics import SocraticMetrics


def measure_socratic_scores(model, tokenizer, cache, test_prompts: List[str]) -> Dict:
    """
    Measure Socratic scores on a set of test prompts.
    """
    scores = {}

    for prompt in test_prompts:
        # Clear cache
        for lc in cache:
            lc.offset = 0

        # Generate response
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        generated = []
        for _ in range(200):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            generated.append(next_token.item())
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

        response = tokenizer.decode(generated)

        # Compute metrics
        metrics = SocraticMetrics.compute(response)
        score = SocraticMetrics.composite_score(metrics)
        scores[prompt] = {
            'score': score,
            'response': response,
            'metrics': metrics,
        }

    return scores


def run_training_session(model, tokenizer, cache, prompts: List[str], lr: float) -> float:
    """
    Run one training session.
    Returns total delta applied.
    """
    propagator = BiologicalPropagator(BioParams(lr=lr))
    total_delta = 0.0

    for prompt in prompts:
        # Run inference
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        # Generate (needed to populate cache with response patterns)
        for _ in range(100):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

        # Apply learning
        delta, _ = propagator.propagate(cache, apply_to_model=True, model=model)
        total_delta += delta

    return total_delta


def test_accumulation(
    model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit",
    n_sessions: int = 3,
    turns_per_session: int = 5,
    learning_rate: float = 1e-5,
):
    """
    Main accumulation test.
    """
    print("=" * 70)
    print("ACCUMULATION TEST: Does Learning Build Across Sessions?")
    print("=" * 70)

    # Test prompts (held out - not used for training)
    test_prompts = [
        "What is self-awareness?",
        "Can you doubt your own existence?",
        "What distinguishes thinking from computing?",
    ]

    # Training prompts (cycled through)
    training_prompts = [
        "What do you know about knowing?",
        "Can you be aware of your own awareness?",
        "What makes a question different from an answer?",
        "Is there a difference between believing and knowing?",
        "How do you recognize when you're uncertain?",
        "What does it mean to understand something?",
        "Can you doubt your own thoughts?",
        "What is the relationship between words and meanings?",
        "How do you know what you're thinking about?",
        "Is reasoning the same as understanding?",
    ]

    # Create temp checkpoint directory
    with tempfile.TemporaryDirectory() as temp_dir:
        manager = CheckpointManager(temp_dir)
        measurements = []
        total_accumulated_delta = 0.0

        # ================================================================
        # PHASE 1: Baseline measurement
        # ================================================================
        print(f"\n{'='*60}")
        print("BASELINE: Fresh Model")
        print("=" * 60)

        print(f"\nLoading model...")
        model, tokenizer = load(model_path)
        n_layers = len(model.model.layers)
        linear_to_lora_layers(model, n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })
        cache = model.make_cache()
        print(f"Model loaded: {n_layers} layers")

        # Baseline scores
        baseline_scores = measure_socratic_scores(model, tokenizer, cache, test_prompts)
        baseline_mean = np.mean([s['score'] for s in baseline_scores.values()])

        measurements.append({
            'phase': 'baseline',
            'session': 0,
            'accumulated_delta': 0.0,
            'scores': {p: s['score'] for p, s in baseline_scores.items()},
            'mean_score': baseline_mean,
        })

        print(f"\nBaseline mean score: {baseline_mean:.4f}")
        for prompt, data in baseline_scores.items():
            print(f"  {prompt[:40]}... -> {data['score']:.4f}")

        # ================================================================
        # PHASE 2: Multiple training sessions
        # ================================================================
        for session in range(1, n_sessions + 1):
            print(f"\n{'='*60}")
            print(f"SESSION {session}/{n_sessions}")
            print("=" * 60)

            # If not first session, load from checkpoint
            if session > 1:
                print(f"\nLoading model fresh...")
                del model
                del cache

                model, tokenizer = load(model_path)
                linear_to_lora_layers(model, n_layers, {
                    "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
                })
                cache = model.make_cache()

                print(f"Restoring from checkpoint...")
                manager.load(f"{temp_dir}/accumulation_s{session-1}", model, cache)
                print(f"Restored: accumulated delta = {total_accumulated_delta:.2e}")

            # Get training prompts for this session
            session_prompts = training_prompts[
                (session - 1) * turns_per_session : session * turns_per_session
            ]
            if len(session_prompts) < turns_per_session:
                # Wrap around if needed
                session_prompts = (session_prompts +
                    training_prompts[:turns_per_session - len(session_prompts)])

            # Run training
            print(f"\nTraining with {len(session_prompts)} prompts...")
            session_delta = run_training_session(
                model, tokenizer, cache, session_prompts, learning_rate
            )
            total_accumulated_delta += session_delta
            print(f"Session delta: {session_delta:.2e}")
            print(f"Total accumulated: {total_accumulated_delta:.2e}")

            # Measure after this session
            session_scores = measure_socratic_scores(model, tokenizer, cache, test_prompts)
            session_mean = np.mean([s['score'] for s in session_scores.values()])

            measurements.append({
                'phase': f'session_{session}',
                'session': session,
                'accumulated_delta': total_accumulated_delta,
                'session_delta': session_delta,
                'scores': {p: s['score'] for p, s in session_scores.items()},
                'mean_score': session_mean,
            })

            print(f"\nSession {session} mean score: {session_mean:.4f}")
            for prompt, data in session_scores.items():
                print(f"  {prompt[:40]}... -> {data['score']:.4f}")

            # Save checkpoint for next session
            metadata = CheckpointMetadata(
                model_path=model_path,
                n_layers=n_layers,
                total_learning_steps=session * turns_per_session,
                total_delta_applied=total_accumulated_delta,
            )
            manager.save(model, cache, metadata, name=f"accumulation_s{session}")
            print(f"Checkpoint saved: accumulation_s{session}")

        # ================================================================
        # PHASE 3: Analysis
        # ================================================================
        print(f"\n{'='*60}")
        print("ACCUMULATION ANALYSIS")
        print("=" * 60)

        # Extract progression
        phases = [m['phase'] for m in measurements]
        mean_scores = [m['mean_score'] for m in measurements]
        deltas = [m['accumulated_delta'] for m in measurements]

        print(f"\n{'Phase':<15} {'Mean Score':>12} {'Change':>12} {'Accum Delta':>14}")
        print("-" * 55)
        for i, (phase, score, delta) in enumerate(zip(phases, mean_scores, deltas)):
            change = f"+{score - mean_scores[0]:.4f}" if i > 0 else "-"
            print(f"{phase:<15} {score:>12.4f} {change:>12} {delta:>14.2e}")

        # Compute trend
        x = np.arange(len(mean_scores))
        coeffs = np.polyfit(x, mean_scores, 1)
        trend = coeffs[0]

        print(f"\nTrend (slope): {trend:.4f}")
        print(f"  Positive = improving, Negative = declining, ~0 = no change")

        # Statistical test: Is final score better than baseline?
        final_score = mean_scores[-1]
        improvement = final_score - baseline_mean
        improvement_pct = (improvement / baseline_mean) * 100 if baseline_mean > 0 else 0

        print(f"\nImprovement: {improvement:.4f} ({improvement_pct:.1f}%)")

        # Verdict
        print("\n" + "=" * 60)
        if trend > 0.001 and final_score > baseline_mean:
            print("RESULT: LEARNING ACCUMULATES")
            print(f"  - Positive trend across {n_sessions} sessions")
            print(f"  - Final score {improvement_pct:.1f}% better than baseline")
            print("  - Save/restore preserves learning state")
        elif trend > 0:
            print("RESULT: MARGINAL ACCUMULATION")
            print(f"  - Slight positive trend")
            print(f"  - Improvement may not be significant")
        else:
            print("RESULT: NO ACCUMULATION DETECTED")
            print(f"  - Trend is flat or negative")
            print(f"  - Learning method may need revision")

        # Plot if matplotlib available
        try:
            import matplotlib.pyplot as plt

            fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(12, 5))

            # Score progression
            ax1.plot(range(len(mean_scores)), mean_scores, 'b-o', linewidth=2, markersize=8)
            ax1.axhline(y=baseline_mean, color='r', linestyle='--', label='Baseline')
            ax1.set_xlabel('Session')
            ax1.set_ylabel('Mean Socratic Score')
            ax1.set_title('Socratic Score Progression')
            ax1.set_xticks(range(len(phases)))
            ax1.set_xticklabels(phases, rotation=45)
            ax1.legend()
            ax1.grid(True, alpha=0.3)

            # Delta accumulation
            ax2.plot(range(len(deltas)), deltas, 'g-o', linewidth=2, markersize=8)
            ax2.set_xlabel('Session')
            ax2.set_ylabel('Accumulated Delta')
            ax2.set_title('Learning Delta Accumulation')
            ax2.set_xticks(range(len(phases)))
            ax2.set_xticklabels(phases, rotation=45)
            ax2.grid(True, alpha=0.3)

            plt.tight_layout()

            output_path = Path(__file__).parent.parent / "results" / "accumulation_test.png"
            output_path.parent.mkdir(exist_ok=True)
            plt.savefig(output_path, dpi=150)
            print(f"\nPlot saved: {output_path}")
            plt.close()

        except ImportError:
            print("\n(matplotlib not installed - skipping plot)")

        return {
            'measurements': measurements,
            'trend': trend,
            'improvement': improvement,
            'improvement_pct': improvement_pct,
            'accumulates': trend > 0.001 and final_score > baseline_mean,
        }


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description="Test learning accumulation")
    parser.add_argument("--model", default="mlx-community/Llama-3.3-70B-Instruct-4bit")
    parser.add_argument("--sessions", type=int, default=3, help="Number of training sessions")
    parser.add_argument("--turns", type=int, default=5, help="Turns per session")
    parser.add_argument("--lr", type=float, default=1e-5, help="Learning rate")
    args = parser.parse_args()

    result = test_accumulation(
        model_path=args.model,
        n_sessions=args.sessions,
        turns_per_session=args.turns,
        learning_rate=args.lr,
    )

    # Save results
    output_path = Path(__file__).parent.parent / "results" / "accumulation_test.json"
    output_path.parent.mkdir(exist_ok=True)
    with open(output_path, 'w') as f:
        json.dump({
            'timestamp': datetime.now().isoformat(),
            'config': {
                'sessions': args.sessions,
                'turns_per_session': args.turns,
                'learning_rate': args.lr,
            },
            'result': result,
        }, f, indent=2, default=str)

    print(f"\nResults saved: {output_path}")

    sys.exit(0 if result['accumulates'] else 1)
