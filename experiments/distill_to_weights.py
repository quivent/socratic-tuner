#!/usr/bin/env python3
"""
Distillation-Based Socratic Learning Persistence

After a Socratic dialogue, the model WITH the learned KV cache behaves differently
than a fresh model. This module trains LoRA weights so that a fresh model
approximates the cached model's behavior.

Core Idea:
    1. Teacher = model + learned KV cache (has Socratic "memory")
    2. Student = same model + fresh cache (no memory)
    3. Run same prompts through both
    4. Compute loss between their outputs (MSE or KL divergence on logits)
    5. Backpropagate through student only to update LoRA weights

This "distills" the knowledge from the cache into the weights, making the
learning persistent across sessions.

Usage:
    from distill_to_weights import DistillationTrainer

    trainer = DistillationTrainer(model, tokenizer)

    # After Socratic session, distill cache knowledge to weights
    metrics = trainer.distill_session(
        learned_cache=session_cache,
        training_prompts=["What is consciousness?", "Why do we dream?"],
        lr=1e-5,
        steps=10
    )

Author: Socratic Tuner Project
"""

import os
import sys
import time
import copy
from typing import List, Dict, Any, Optional, Tuple, Callable
from dataclasses import dataclass, field

# Add Eigen to path for MLX
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx
import mlx.nn as nn
import mlx.optimizers as optim


# ============================================================================
# DATA CLASSES
# ============================================================================

@dataclass
class DistillationConfig:
    """Configuration for distillation training."""

    # Learning rate
    lr: float = 1e-5

    # Number of optimization steps per prompt
    steps_per_prompt: int = 5

    # Total epochs over all prompts
    epochs: int = 1

    # Loss type: "mse", "kl", "combined"
    loss_type: str = "combined"

    # For combined loss: weight on KL vs MSE (1.0 = all KL, 0.0 = all MSE)
    kl_weight: float = 0.5

    # Temperature for KL divergence (softens distributions)
    temperature: float = 2.0

    # Whether to also distill hidden states (not just logits)
    distill_hidden_states: bool = False

    # Layer indices for hidden state distillation (if enabled)
    hidden_layers: Optional[List[int]] = None

    # Max sequence length for truncation
    max_seq_len: int = 512

    # Gradient clipping
    max_grad_norm: float = 1.0

    # Logging
    verbose: bool = True
    log_every: int = 1


@dataclass
class DistillationMetrics:
    """Metrics from a distillation run."""

    total_loss: float = 0.0
    mse_loss: float = 0.0
    kl_loss: float = 0.0

    # Per-step losses
    step_losses: List[float] = field(default_factory=list)

    # Per-prompt metrics
    prompt_metrics: List[Dict[str, float]] = field(default_factory=list)

    # Time taken
    total_time: float = 0.0

    # Number of prompts and steps
    n_prompts: int = 0
    n_steps: int = 0

    # Final weight delta magnitude
    weight_delta: float = 0.0


# ============================================================================
# CORE DISTILLATION TRAINER
# ============================================================================

class DistillationTrainer:
    """
    Distill knowledge from KV cache to LoRA weights.

    After a Socratic dialogue, the model with the learned cache behaves
    differently. This trainer updates LoRA weights so a fresh model
    approximates the cached behavior.
    """

    def __init__(self, model, tokenizer):
        """
        Initialize the distillation trainer.

        Args:
            model: MLX model with LoRA layers initialized
            tokenizer: Tokenizer for the model
        """
        self.model = model
        self.tokenizer = tokenizer
        self.n_layers = len(model.model.layers)

        # Store initial LoRA state for delta computation
        self._initial_lora_state = None

    def distill_session(
        self,
        learned_cache,
        training_prompts: List[str],
        config: DistillationConfig = None
    ) -> DistillationMetrics:
        """
        Train model weights to reproduce learned_cache behavior.

        This is the main entry point. After a Socratic session with wave
        propagation applied to the cache, call this to distill that
        knowledge into the LoRA weights.

        Args:
            learned_cache: KV cache from completed Socratic session
            training_prompts: List of prompts to use for distillation
                             (typically the prompts FROM the session)
            config: DistillationConfig with hyperparameters

        Returns:
            DistillationMetrics with training statistics
        """
        config = config or DistillationConfig()
        metrics = DistillationMetrics()

        t0 = time.time()

        if config.verbose:
            print("=" * 60)
            print("DISTILLATION: Cache -> Weights")
            print("=" * 60)
            print(f"  Prompts: {len(training_prompts)}")
            print(f"  Steps per prompt: {config.steps_per_prompt}")
            print(f"  Learning rate: {config.lr}")
            print(f"  Loss type: {config.loss_type}")
            print()

        # Store initial LoRA state
        self._initial_lora_state = self._snapshot_lora_weights()

        # Create optimizer for LoRA parameters only
        lora_params = self._get_lora_parameters()
        optimizer = optim.Adam(learning_rate=config.lr)

        # Create fresh cache for student
        student_cache = self.model.make_cache()

        # Training loop
        total_steps = 0

        for epoch in range(config.epochs):
            for prompt_idx, prompt in enumerate(training_prompts):
                prompt_t0 = time.time()
                prompt_losses = []

                # Format prompt
                formatted = self._format_prompt(prompt)
                tokens = mx.array([self.tokenizer.encode(formatted)])

                # Truncate if needed
                if tokens.shape[1] > config.max_seq_len:
                    tokens = tokens[:, :config.max_seq_len]

                # Get teacher output (with learned cache)
                # Teacher uses the cache state from the session
                teacher_logits = self._get_teacher_output(tokens, learned_cache)

                # Multiple optimization steps per prompt
                for step in range(config.steps_per_prompt):
                    # Reset student cache for fresh forward pass
                    self._reset_cache(student_cache)

                    # Compute loss and gradients
                    loss, grads = self._compute_loss_and_grad(
                        tokens, teacher_logits, student_cache, config
                    )

                    # Clip gradients
                    if config.max_grad_norm > 0:
                        grads = self._clip_gradients(grads, config.max_grad_norm)

                    # Update LoRA weights
                    optimizer.update(self.model, grads)
                    mx.eval(self.model.parameters(), optimizer.state)

                    loss_val = float(loss)
                    prompt_losses.append(loss_val)
                    metrics.step_losses.append(loss_val)
                    total_steps += 1

                    if config.verbose and total_steps % config.log_every == 0:
                        print(f"  Step {total_steps}: loss={loss_val:.6f}")

                # Record prompt metrics
                prompt_metrics = {
                    'prompt': prompt[:50] + '...' if len(prompt) > 50 else prompt,
                    'avg_loss': np.mean(prompt_losses),
                    'final_loss': prompt_losses[-1],
                    'time': time.time() - prompt_t0,
                }
                metrics.prompt_metrics.append(prompt_metrics)

                if config.verbose:
                    print(f"  Prompt {prompt_idx + 1}/{len(training_prompts)}: "
                          f"avg_loss={prompt_metrics['avg_loss']:.6f}")

        # Compute final metrics
        metrics.total_time = time.time() - t0
        metrics.n_prompts = len(training_prompts)
        metrics.n_steps = total_steps
        metrics.total_loss = np.mean(metrics.step_losses) if metrics.step_losses else 0.0
        metrics.weight_delta = self._compute_weight_delta()

        if config.verbose:
            print()
            print("=" * 60)
            print("DISTILLATION COMPLETE")
            print("=" * 60)
            print(f"  Total steps: {total_steps}")
            print(f"  Final avg loss: {metrics.total_loss:.6f}")
            print(f"  Weight delta: {metrics.weight_delta:.4e}")
            print(f"  Time: {metrics.total_time:.1f}s")

        return metrics

    def _format_prompt(self, prompt: str) -> str:
        """Format prompt for Llama-style chat."""
        return f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"

    def _get_teacher_output(self, tokens: mx.array, cache) -> mx.array:
        """
        Get teacher logits using the learned cache.

        The teacher is the model with the Socratic session's KV cache,
        which contains the learned associations from wave propagation.
        """
        # Save current cache state
        original_offsets = [lc.offset for lc in cache]

        # Get logits with learned cache context
        # The cache already has the session history - we just run the new tokens
        logits = self.model(tokens, cache=cache)
        mx.eval(logits)

        # Restore cache offsets (don't modify the learned cache)
        for lc, offset in zip(cache, original_offsets):
            lc.offset = offset

        return logits

    def _reset_cache(self, cache):
        """Reset cache to empty state."""
        for lc in cache:
            lc.offset = 0

    def _compute_loss_and_grad(
        self,
        tokens: mx.array,
        teacher_logits: mx.array,
        student_cache,
        config: DistillationConfig
    ) -> Tuple[mx.array, Dict]:
        """
        Compute distillation loss and gradients w.r.t. LoRA parameters.

        Uses nn.value_and_grad to efficiently compute both the loss value
        and gradients in a single forward-backward pass.
        """

        def loss_fn(model):
            """Loss function for distillation."""
            # Student forward pass (fresh cache)
            student_logits = model(tokens, cache=student_cache)

            # Compute distillation loss
            loss = self._compute_distillation_loss(
                teacher_logits, student_logits, config
            )

            return loss

        # Compute loss and gradients
        loss_and_grad_fn = nn.value_and_grad(self.model, loss_fn)
        loss, grads = loss_and_grad_fn(self.model)

        return loss, grads

    def _compute_distillation_loss(
        self,
        teacher_logits: mx.array,
        student_logits: mx.array,
        config: DistillationConfig
    ) -> mx.array:
        """
        Compute distillation loss between teacher and student outputs.

        Supports MSE, KL divergence, or combined loss.
        """
        if config.loss_type == "mse":
            return self._mse_loss(teacher_logits, student_logits)

        elif config.loss_type == "kl":
            return self._kl_divergence_loss(
                teacher_logits, student_logits, config.temperature
            )

        elif config.loss_type == "combined":
            mse = self._mse_loss(teacher_logits, student_logits)
            kl = self._kl_divergence_loss(
                teacher_logits, student_logits, config.temperature
            )
            return config.kl_weight * kl + (1 - config.kl_weight) * mse

        else:
            raise ValueError(f"Unknown loss type: {config.loss_type}")

    def _mse_loss(self, teacher_logits: mx.array, student_logits: mx.array) -> mx.array:
        """Mean squared error between logits."""
        # Normalize logits for stable comparison
        teacher_norm = teacher_logits - mx.mean(teacher_logits, axis=-1, keepdims=True)
        student_norm = student_logits - mx.mean(student_logits, axis=-1, keepdims=True)

        diff = teacher_norm - student_norm
        mse = mx.mean(diff * diff)

        return mse

    def _kl_divergence_loss(
        self,
        teacher_logits: mx.array,
        student_logits: mx.array,
        temperature: float = 2.0
    ) -> mx.array:
        """
        KL divergence from student to teacher distribution.

        Uses temperature scaling to soften the distributions, which
        reveals more information about the relative probabilities of
        non-top tokens.
        """
        # Apply temperature scaling
        teacher_scaled = teacher_logits / temperature
        student_scaled = student_logits / temperature

        # Softmax to get probabilities
        teacher_probs = mx.softmax(teacher_scaled, axis=-1)
        student_log_probs = mx.log_softmax(student_scaled, axis=-1)

        # KL divergence: sum_x P(x) * log(P(x) / Q(x))
        # = sum_x P(x) * (log P(x) - log Q(x))
        # We use the form: sum_x P(x) * log P(x) - sum_x P(x) * log Q(x)
        # The first term is constant w.r.t. student, so we minimize:
        # -sum_x P(x) * log Q(x) = cross_entropy(teacher, student)

        # Cross entropy: -sum_x P(x) * log Q(x)
        cross_entropy = -mx.sum(teacher_probs * student_log_probs, axis=-1)

        # Mean over all positions
        kl = mx.mean(cross_entropy)

        # Scale by temperature^2 to make gradient magnitude temperature-invariant
        kl = kl * (temperature ** 2)

        return kl

    def _clip_gradients(self, grads: Dict, max_norm: float) -> Dict:
        """Clip gradients by global norm."""
        # Compute global norm
        total_norm_sq = 0.0

        def accumulate_norm(g):
            nonlocal total_norm_sq
            if isinstance(g, mx.array):
                total_norm_sq += float(mx.sum(g * g))
            elif isinstance(g, dict):
                for v in g.values():
                    accumulate_norm(v)
            elif isinstance(g, list):
                for v in g:
                    accumulate_norm(v)

        accumulate_norm(grads)
        total_norm = np.sqrt(total_norm_sq)

        # Clip if needed
        if total_norm > max_norm:
            scale = max_norm / (total_norm + 1e-6)

            def scale_grads(g):
                if isinstance(g, mx.array):
                    return g * scale
                elif isinstance(g, dict):
                    return {k: scale_grads(v) for k, v in g.items()}
                elif isinstance(g, list):
                    return [scale_grads(v) for v in g]
                return g

            grads = scale_grads(grads)

        return grads

    def _get_lora_parameters(self) -> Dict:
        """Get dictionary of LoRA parameters only."""
        lora_params = {}

        for idx, layer in enumerate(self.model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    key_a = f"layers.{idx}.{proj_name}.lora_a"
                    key_b = f"layers.{idx}.{proj_name}.lora_b"
                    lora_params[key_a] = proj.lora_a
                    lora_params[key_b] = proj.lora_b

        return lora_params

    def _snapshot_lora_weights(self) -> Dict[str, np.ndarray]:
        """Snapshot current LoRA weights as numpy arrays."""
        snapshot = {}

        for idx, layer in enumerate(self.model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    key_a = f"layers.{idx}.{proj_name}.lora_a"
                    key_b = f"layers.{idx}.{proj_name}.lora_b"
                    snapshot[key_a] = np.array(proj.lora_a)
                    snapshot[key_b] = np.array(proj.lora_b)

        return snapshot

    def _compute_weight_delta(self) -> float:
        """Compute total change in LoRA weights from initial state."""
        if self._initial_lora_state is None:
            return 0.0

        total_delta = 0.0

        for idx, layer in enumerate(self.model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    key_a = f"layers.{idx}.{proj_name}.lora_a"
                    key_b = f"layers.{idx}.{proj_name}.lora_b"

                    if key_a in self._initial_lora_state:
                        delta_a = np.array(proj.lora_a) - self._initial_lora_state[key_a]
                        delta_b = np.array(proj.lora_b) - self._initial_lora_state[key_b]
                        total_delta += np.abs(delta_a).sum() + np.abs(delta_b).sum()

        return total_delta


# ============================================================================
# CONVENIENCE FUNCTIONS
# ============================================================================

def distill_socratic_session(
    model,
    tokenizer,
    learned_cache,
    session_prompts: List[str],
    lr: float = 1e-5,
    steps: int = 10,
    verbose: bool = True
) -> DistillationMetrics:
    """
    Convenience function to distill a Socratic session.

    Args:
        model: MLX model with LoRA
        tokenizer: Tokenizer
        learned_cache: KV cache from session
        session_prompts: Prompts used in the session
        lr: Learning rate
        steps: Total optimization steps
        verbose: Print progress

    Returns:
        DistillationMetrics
    """
    trainer = DistillationTrainer(model, tokenizer)

    # Distribute steps across prompts
    steps_per_prompt = max(1, steps // len(session_prompts))

    config = DistillationConfig(
        lr=lr,
        steps_per_prompt=steps_per_prompt,
        loss_type="combined",
        verbose=verbose
    )

    return trainer.distill_session(learned_cache, session_prompts, config)


def compare_before_after(
    model,
    tokenizer,
    test_prompts: List[str],
    learned_cache,
    fresh_cache
) -> Dict[str, Any]:
    """
    Compare model outputs before and after distillation.

    Useful for verifying that distillation worked - the fresh cache
    should now produce similar outputs to the learned cache.

    Args:
        model: Model (after distillation)
        tokenizer: Tokenizer
        test_prompts: Prompts to test
        learned_cache: Original learned cache (teacher)
        fresh_cache: Fresh cache (student)

    Returns:
        Dict with comparison metrics
    """
    results = []

    for prompt in test_prompts:
        # Format prompt
        formatted = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(formatted)])

        # Save and restore cache states
        teacher_offsets = [lc.offset for lc in learned_cache]

        # Teacher output
        teacher_logits = model(tokens, cache=learned_cache)
        mx.eval(teacher_logits)

        # Restore teacher cache
        for lc, offset in zip(learned_cache, teacher_offsets):
            lc.offset = offset

        # Reset student cache
        for lc in fresh_cache:
            lc.offset = 0

        # Student output
        student_logits = model(tokens, cache=fresh_cache)
        mx.eval(student_logits)

        # Compare
        teacher_probs = np.array(mx.softmax(teacher_logits[0, -1, :]))
        student_probs = np.array(mx.softmax(student_logits[0, -1, :]))

        # KL divergence
        kl = np.sum(teacher_probs * np.log((teacher_probs + 1e-10) / (student_probs + 1e-10)))

        # Top token match
        teacher_top = np.argmax(teacher_probs)
        student_top = np.argmax(student_probs)

        results.append({
            'prompt': prompt[:50],
            'kl_divergence': float(kl),
            'teacher_top': tokenizer.decode([int(teacher_top)]),
            'student_top': tokenizer.decode([int(student_top)]),
            'top_match': teacher_top == student_top,
        })

    # Summary
    avg_kl = np.mean([r['kl_divergence'] for r in results])
    match_rate = np.mean([r['top_match'] for r in results])

    return {
        'prompts': results,
        'avg_kl_divergence': avg_kl,
        'top_token_match_rate': match_rate,
    }


# ============================================================================
# TEST FUNCTION
# ============================================================================

def test_distillation(model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
    """
    Test distillation with a simulated Socratic session.

    This test:
    1. Loads model and initializes LoRA
    2. Creates a "learned" cache by running prompts and applying wave updates
    3. Distills the cache knowledge to weights
    4. Compares fresh model outputs before and after
    """
    from mlx_lm import load
    from mlx_lm.tuner import linear_to_lora_layers

    print("=" * 70)
    print("TEST: Distillation-Based Socratic Learning Persistence")
    print("=" * 70)

    # Load model
    print(f"\nLoading model: {model_path}")
    t0 = time.time()
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"Loaded: {n_layers} layers ({time.time() - t0:.1f}s)")

    # Initialize LoRA
    print("\nInitializing LoRA...")
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Create caches
    learned_cache = model.make_cache()
    fresh_cache = model.make_cache()

    # Simulate a Socratic session by processing some prompts
    session_prompts = [
        "What is the relationship between consciousness and memory?",
        "How do we know that our memories are accurate?",
        "Can a machine have genuine memories?",
    ]

    print("\nSimulating Socratic session...")
    for prompt in session_prompts:
        formatted = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(formatted)])

        # Process through model (builds cache)
        logits = model(tokens, cache=learned_cache)
        mx.eval(logits, learned_cache)

        # Generate a few tokens
        for _ in range(32):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=learned_cache)
            mx.eval(logits, learned_cache)

        print(f"  Processed: {prompt[:50]}... (cache: {learned_cache[0].offset} tokens)")

    # Apply simulated wave propagation (modify cache values to simulate learning)
    print("\nApplying simulated wave propagation to cache...")
    for lc in learned_cache:
        if lc.offset > 0:
            # Slightly modify cache values (simulate what wave propagation does)
            # This creates a "learned" cache that differs from fresh
            lc.values = lc.values * 1.01  # Small perturbation
    mx.eval(learned_cache)

    # Test prompts for comparison
    test_prompts = [
        "What defines human consciousness?",
        "Are memories stored or constructed?",
    ]

    # Compare BEFORE distillation
    print("\n" + "-" * 50)
    print("BEFORE DISTILLATION:")
    before_comparison = compare_before_after(
        model, tokenizer, test_prompts, learned_cache, fresh_cache
    )
    print(f"  Avg KL divergence: {before_comparison['avg_kl_divergence']:.6f}")
    print(f"  Top token match rate: {before_comparison['top_token_match_rate']:.0%}")

    # Run distillation
    print("\n" + "-" * 50)
    print("RUNNING DISTILLATION...")

    trainer = DistillationTrainer(model, tokenizer)
    config = DistillationConfig(
        lr=1e-4,  # Higher LR for test
        steps_per_prompt=3,
        loss_type="combined",
        verbose=True
    )

    metrics = trainer.distill_session(learned_cache, session_prompts, config)

    # Compare AFTER distillation
    print("\n" + "-" * 50)
    print("AFTER DISTILLATION:")

    # Reset fresh cache for clean comparison
    for lc in fresh_cache:
        lc.offset = 0

    after_comparison = compare_before_after(
        model, tokenizer, test_prompts, learned_cache, fresh_cache
    )
    print(f"  Avg KL divergence: {after_comparison['avg_kl_divergence']:.6f}")
    print(f"  Top token match rate: {after_comparison['top_token_match_rate']:.0%}")

    # Summary
    print("\n" + "=" * 70)
    print("SUMMARY")
    print("=" * 70)
    print(f"  KL divergence: {before_comparison['avg_kl_divergence']:.6f} -> {after_comparison['avg_kl_divergence']:.6f}")
    print(f"  Match rate: {before_comparison['top_token_match_rate']:.0%} -> {after_comparison['top_token_match_rate']:.0%}")
    print(f"  Weight delta: {metrics.weight_delta:.4e}")
    print(f"  Training time: {metrics.total_time:.1f}s")

    improvement = (
        (before_comparison['avg_kl_divergence'] - after_comparison['avg_kl_divergence']) /
        (before_comparison['avg_kl_divergence'] + 1e-10) * 100
    )
    print(f"  KL reduction: {improvement:.1f}%")

    if improvement > 10:
        print("\n  [SUCCESS] Distillation reduced KL divergence significantly!")
    elif improvement > 0:
        print("\n  [PARTIAL] Distillation had some effect.")
    else:
        print("\n  [WARN] Distillation did not improve alignment. May need more steps or different hyperparameters.")

    return {
        'before': before_comparison,
        'after': after_comparison,
        'metrics': metrics,
    }


# ============================================================================
# CLI
# ============================================================================

def main():
    """CLI for distillation testing."""
    import argparse

    parser = argparse.ArgumentParser(
        description="Distillation-Based Socratic Learning Persistence"
    )
    parser.add_argument(
        "--model",
        default="mlx-community/Llama-3.3-70B-Instruct-4bit",
        help="Model path"
    )
    parser.add_argument(
        "--test",
        action="store_true",
        help="Run distillation test"
    )
    parser.add_argument(
        "--lr",
        type=float,
        default=1e-5,
        help="Learning rate"
    )
    parser.add_argument(
        "--steps",
        type=int,
        default=10,
        help="Training steps per prompt"
    )

    args = parser.parse_args()

    if args.test:
        results = test_distillation(args.model)

        # Save results
        import json
        from pathlib import Path

        output_path = Path(__file__).parent / "results" / "distillation_test.json"
        output_path.parent.mkdir(exist_ok=True)

        # Convert metrics to serializable format
        serializable = {
            'before': results['before'],
            'after': results['after'],
            'metrics': {
                'total_loss': results['metrics'].total_loss,
                'weight_delta': results['metrics'].weight_delta,
                'total_time': results['metrics'].total_time,
                'n_steps': results['metrics'].n_steps,
            }
        }

        with open(output_path, 'w') as f:
            json.dump(serializable, f, indent=2)

        print(f"\nResults saved: {output_path}")

    else:
        parser.print_help()
        print("\nRun with --test to test distillation")


# ============================================================================
# WAVE_REPL INTEGRATION
# ============================================================================

def distill_from_wave_session(repl_instance, lr: float = 1e-5, steps: int = 10) -> DistillationMetrics:
    """
    Distill knowledge from a WaveREPL session.

    This integrates with wave_repl.py to extract session prompts
    and the learned cache, then run distillation.

    Args:
        repl_instance: WaveREPL instance with completed session
        lr: Learning rate for distillation
        steps: Number of optimization steps

    Returns:
        DistillationMetrics

    Example:
        >>> repl = WaveREPL()
        >>> repl.do_init("")
        >>> repl.do_socratic("consciousness 5 learn")
        >>> # Now distill the learned cache to weights
        >>> from distill_to_weights import distill_from_wave_session
        >>> metrics = distill_from_wave_session(repl)
    """
    if repl_instance.model is None:
        raise ValueError("REPL model not initialized")

    if repl_instance.cache is None:
        raise ValueError("REPL cache not initialized")

    # Extract prompts from conversation history
    prompts = []

    # From regular conversation
    for turn in repl_instance.conversation:
        if 'user' in turn:
            prompts.append(turn['user'])

    # From Socratic dialogue if available
    if hasattr(repl_instance, 'socratic_dialogue') and repl_instance.socratic_dialogue:
        for turn in repl_instance.socratic_dialogue.get('turns', []):
            if 'probe' in turn:
                prompts.append(turn['probe'])

    if not prompts:
        raise ValueError("No prompts found in session. Run some conversation first.")

    print(f"Distilling from {len(prompts)} session prompts...")

    # Run distillation
    trainer = DistillationTrainer(repl_instance.model, repl_instance.tokenizer)

    config = DistillationConfig(
        lr=lr,
        steps_per_prompt=max(1, steps // len(prompts)),
        loss_type="combined",
        verbose=True
    )

    return trainer.distill_session(
        learned_cache=repl_instance.cache,
        training_prompts=prompts,
        config=config
    )


class SocraticDistillationSession:
    """
    Complete Socratic session with integrated distillation.

    This class combines dialogue, wave propagation, and distillation
    into a single workflow.

    Example:
        session = SocraticDistillationSession(model, tokenizer)

        # Run dialogue with learning
        session.run_dialogue("consciousness", turns=5)

        # Distill to make learning persistent
        session.distill()

        # Save checkpoint
        session.save_checkpoint("./my_session")

        # Later, load and continue
        session.load_checkpoint("./my_session")
    """

    def __init__(self, model, tokenizer):
        self.model = model
        self.tokenizer = tokenizer
        self.n_layers = len(model.model.layers)

        # Caches
        self.learned_cache = model.make_cache()
        self.fresh_cache = model.make_cache()

        # Session history
        self.dialogue_history: List[Dict] = []
        self.prompts: List[str] = []
        self.distillation_history: List[DistillationMetrics] = []

        # Trainer
        self.trainer = DistillationTrainer(model, tokenizer)

    def add_turn(self, prompt: str, apply_wave: bool = True) -> str:
        """
        Add a dialogue turn and optionally apply wave propagation.

        Args:
            prompt: User prompt
            apply_wave: Whether to apply wave propagation after

        Returns:
            Model response
        """
        self.prompts.append(prompt)

        # Format and tokenize
        formatted = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([self.tokenizer.encode(formatted)])

        # Process through model
        logits = self.model(tokens, cache=self.learned_cache)
        mx.eval(logits, self.learned_cache)

        # Generate response
        generated = []
        for _ in range(256):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            token_id = next_token.item()
            if token_id == self.tokenizer.eos_token_id:
                break
            generated.append(token_id)
            tokens = next_token.reshape(1, 1)
            logits = self.model(tokens, cache=self.learned_cache)
            mx.eval(logits, self.learned_cache)

        response = self.tokenizer.decode(generated)

        # Record
        self.dialogue_history.append({
            'prompt': prompt,
            'response': response,
            'cache_offset': self.learned_cache[0].offset,
        })

        # Apply wave propagation if requested
        if apply_wave:
            self._apply_wave()

        return response

    def _apply_wave(self, lr: float = 1e-6):
        """Apply wave propagation to update LoRA weights based on cache state."""
        # Simple wave: update LoRA based on cache value magnitudes
        for idx, lc in enumerate(self.learned_cache):
            if lc.offset > 0:
                # Get firing magnitude from cache values
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                fire = float(mx.mean(mx.abs(v))) * lr

                # Apply to LoRA weights
                layer = self.model.model.layers[idx]
                for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                    proj = getattr(layer.self_attn, proj_name)
                    if hasattr(proj, 'lora_a'):
                        proj.lora_a = proj.lora_a + fire
                        proj.lora_b = proj.lora_b + fire

    def distill(self, lr: float = 1e-5, steps: int = 10) -> DistillationMetrics:
        """
        Distill learned cache knowledge to weights.

        Call this after dialogue to make learning persistent.
        """
        if not self.prompts:
            raise ValueError("No dialogue history. Run add_turn() first.")

        config = DistillationConfig(
            lr=lr,
            steps_per_prompt=max(1, steps // len(self.prompts)),
            loss_type="combined",
            verbose=True
        )

        metrics = self.trainer.distill_session(
            self.learned_cache,
            self.prompts,
            config
        )

        self.distillation_history.append(metrics)
        return metrics

    def compare_caches(self, test_prompt: str) -> Dict[str, Any]:
        """Compare learned cache vs fresh cache on a test prompt."""
        return compare_before_after(
            self.model,
            self.tokenizer,
            [test_prompt],
            self.learned_cache,
            self.fresh_cache
        )

    def reset_fresh_cache(self):
        """Reset fresh cache for clean comparison."""
        for lc in self.fresh_cache:
            lc.offset = 0

    def save_checkpoint(self, path: str):
        """Save session checkpoint."""
        try:
            from checkpoint import CheckpointManager, CheckpointMetadata

            manager = CheckpointManager(path)

            metadata = CheckpointMetadata(
                n_layers=self.n_layers,
                cache_tokens=self.learned_cache[0].offset,
                n_turns=len(self.dialogue_history),
            )

            return manager.save(
                self.model,
                self.learned_cache,
                metadata,
                conversation=self.dialogue_history
            )
        except ImportError:
            raise ImportError("checkpoint.py required for save_checkpoint")

    def load_checkpoint(self, path: str):
        """Load session checkpoint."""
        try:
            from checkpoint import CheckpointManager

            manager = CheckpointManager()

            data = manager.load(path, self.model, self.learned_cache)
            self.dialogue_history = data.get('conversation', [])
            self.prompts = [t['prompt'] for t in self.dialogue_history if 'prompt' in t]

            return data
        except ImportError:
            raise ImportError("checkpoint.py required for load_checkpoint")


if __name__ == "__main__":
    main()
