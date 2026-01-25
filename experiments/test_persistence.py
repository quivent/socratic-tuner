#!/usr/bin/env python3
"""
Test Persistence Framework - Rigorous Validation of Learning Persistence

This framework tests whether ANY weight update method actually persists learning
across sessions. It is designed to be pluggable - different weight update methods
can be tested without modifying the core protocol.

The Protocol:
    PHASE 1: BASELINE
        1. Load fresh model
        2. Run 5 test prompts, record exact outputs (token IDs, logits)
        3. Save as baseline_responses

    PHASE 2: LEARNING
        4. Run Socratic dialogue (5-10 turns) on a topic
        5. Apply weight update method (pluggable)
        6. Save LoRA weights to disk

    PHASE 3: VALIDATION
        7. Load completely fresh model
        8. Load saved LoRA weights
        9. Run same 5 test prompts
        10. Record outputs as post_learning_responses

    PHASE 4: ANALYSIS
        11. Compare baseline vs post_learning:
            - Token-level difference rate
            - Logit cosine similarity
            - Perplexity change
            - Semantic similarity (if outputs are text)

Pass/Fail Criteria:
    STRONG PERSISTENCE (PASS):
        - Token difference rate > 10%
        - Logit cosine similarity < 0.99
        - At least 2/5 prompts show changed top-token
        - Perplexity change > 0.5%

    WEAK PERSISTENCE (MARGINAL):
        - Token difference rate 1-10%
        - Logit cosine similarity 0.99-0.999
        - At least 1/5 prompts show changed output

    NO PERSISTENCE (FAIL):
        - Token difference rate < 1%
        - Logit cosine similarity > 0.999
        - No prompts show changed output

Usage:
    # Test default biological propagation
    python test_persistence.py

    # Test with custom weight update method
    python test_persistence.py --method kv_projection

    # Verbose output with detailed logs
    python test_persistence.py --verbose --log-dir ./persistence_logs

    # Custom prompts
    python test_persistence.py --dialogue-turns 10 --lr 1e-4
"""

import os
import sys
import time
import json
import hashlib
import tempfile
from abc import ABC, abstractmethod
from dataclasses import dataclass, field, asdict
from datetime import datetime
from pathlib import Path
from typing import Dict, List, Optional, Any, Callable, Tuple
from enum import Enum

# Add paths
sys.path.insert(0, os.path.expanduser("~/Eigen"))
sys.path.insert(0, str(Path(__file__).parent))

import numpy as np

# MLX imports (lazy loaded for faster import when just viewing help)
mx = None
load_model = None

def _ensure_mlx():
    """Lazy load MLX to allow --help without GPU initialization."""
    global mx, load_model
    if mx is None:
        import mlx.core as mlx_core
        from mlx_lm import load
        mx = mlx_core
        load_model = load


# =============================================================================
# DATA STRUCTURES
# =============================================================================

class PersistenceVerdict(Enum):
    """Verdict on whether learning persisted."""
    STRONG_PASS = "STRONG_PERSISTENCE"
    WEAK_PASS = "WEAK_PERSISTENCE"
    FAIL = "NO_PERSISTENCE"
    ERROR = "TEST_ERROR"


@dataclass
class ResponseCapture:
    """Captured response data for a single prompt."""
    prompt: str
    token_ids: List[int]
    logits_first_token: np.ndarray  # Logits for first generated token
    logits_mean: np.ndarray         # Mean logits across all generated tokens
    text: str
    perplexity: float
    generation_time_ms: float

    def to_dict(self) -> Dict:
        """Convert to JSON-serializable dict."""
        return {
            'prompt': self.prompt,
            'token_ids': self.token_ids,
            'text': self.text,
            'perplexity': self.perplexity,
            'generation_time_ms': self.generation_time_ms,
            # Store logits as lists for JSON
            'logits_first_token_top10_indices': list(np.argsort(self.logits_first_token)[-10:][::-1].astype(int)),
            'logits_first_token_top10_values': list(self.logits_first_token[np.argsort(self.logits_first_token)[-10:][::-1]].astype(float)),
        }


@dataclass
class ComparisonMetrics:
    """Metrics comparing baseline to post-learning responses."""
    prompt: str

    # Token-level comparison
    token_difference_rate: float      # Fraction of tokens that differ
    exact_match: bool                 # Whether outputs are identical
    length_difference: int            # Difference in output length

    # Logit-level comparison
    logit_cosine_similarity: float    # Cosine similarity of first-token logits
    logit_kl_divergence: float        # KL divergence of probability distributions
    top_token_changed: bool           # Whether the argmax token changed
    top5_jaccard: float               # Jaccard similarity of top-5 tokens

    # Perplexity comparison
    baseline_perplexity: float
    post_learning_perplexity: float
    perplexity_change_pct: float

    # Text comparison
    text_levenshtein_ratio: float     # Normalized edit distance


@dataclass
class PersistenceReport:
    """Full report of persistence test."""
    timestamp: str
    model_path: str
    weight_update_method: str

    # Configurations
    test_prompts: List[str]
    dialogue_turns: int
    learning_rate: float

    # Raw captures
    baseline_responses: List[ResponseCapture]
    post_learning_responses: List[ResponseCapture]

    # Computed metrics
    comparisons: List[ComparisonMetrics]

    # Aggregate metrics
    mean_token_diff_rate: float
    mean_logit_cosine_sim: float
    mean_kl_divergence: float
    prompts_with_changed_top_token: int
    prompts_with_changed_output: int
    mean_perplexity_change_pct: float

    # Verdict
    verdict: PersistenceVerdict
    verdict_explanation: str

    # Timing
    total_time_seconds: float

    # LoRA weights hash (for verification)
    baseline_lora_hash: str
    post_learning_lora_hash: str
    saved_lora_hash: str


# =============================================================================
# WEIGHT UPDATE METHODS (PLUGGABLE)
# =============================================================================

class WeightUpdateMethod(ABC):
    """Abstract base class for weight update methods."""

    @property
    @abstractmethod
    def name(self) -> str:
        """Human-readable name of the method."""
        pass

    @abstractmethod
    def update(
        self,
        model,
        cache,
        dialogue_history: List[Dict],
        learning_rate: float,
        **kwargs
    ) -> Dict[str, Any]:
        """
        Apply weight updates based on the dialogue.

        Args:
            model: The MLX model with LoRA layers
            cache: KV cache from the model
            dialogue_history: List of {"prompt": str, "response": str} dicts
            learning_rate: Learning rate to use
            **kwargs: Additional method-specific parameters

        Returns:
            Dict with:
                - total_delta: float - total magnitude of updates
                - per_layer_delta: np.ndarray - per-layer update magnitudes
                - metadata: dict - any additional info about the update
        """
        pass


class BiologicalPropagationMethod(WeightUpdateMethod):
    """Weight update using biological wave propagation (default)."""

    @property
    def name(self) -> str:
        return "biological_propagation"

    def update(
        self,
        model,
        cache,
        dialogue_history: List[Dict],
        learning_rate: float,
        **kwargs
    ) -> Dict[str, Any]:
        from bio_propagate import BiologicalPropagator, BioParams

        zone_gains = kwargs.get('zone_gains', {
            'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5
        })

        params = BioParams(
            lr=learning_rate,
            alpha=0.3, beta=0.3, gamma=0.4,
            tau=20.0, threshold=0.0,
            zone_gains=zone_gains
        )

        propagator = BiologicalPropagator(params)
        total_delta, deltas = propagator.propagate(
            cache, apply_to_model=True, model=model
        )

        return {
            'total_delta': total_delta,
            'per_layer_delta': np.array(deltas),
            'metadata': {
                'method': 'biological_propagation',
                'params': asdict(params) if hasattr(params, '__dict__') else str(params),
            }
        }


class KVProjectionMethod(WeightUpdateMethod):
    """Weight update using KV cache projection onto LoRA weights."""

    @property
    def name(self) -> str:
        return "kv_projection"

    def update(
        self,
        model,
        cache,
        dialogue_history: List[Dict],
        learning_rate: float,
        **kwargs
    ) -> Dict[str, Any]:
        _ensure_mlx()

        n_layers = len(model.model.layers)
        per_layer_delta = np.zeros(n_layers)
        total_delta = 0.0

        # Extract KV patterns and project onto LoRA
        for idx, (layer, lc) in enumerate(zip(model.model.layers, cache)):
            if lc.offset == 0:
                continue

            # Get mean K and V patterns
            k_pattern = lc.keys[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
            v_pattern = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)

            # Normalize
            k_norm = mx.linalg.norm(k_pattern)
            v_norm = mx.linalg.norm(v_pattern)

            if k_norm > 0:
                k_pattern = k_pattern / k_norm
            if v_norm > 0:
                v_pattern = v_pattern / v_norm

            # Compute outer product influence (simplified)
            kv_magnitude = float(mx.mean(mx.abs(k_pattern)) + mx.mean(mx.abs(v_pattern)))
            delta = kv_magnitude * learning_rate

            # Apply to LoRA
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    proj.lora_a = proj.lora_a + delta
                    proj.lora_b = proj.lora_b + delta * 0.5

            per_layer_delta[idx] = delta
            total_delta += delta

        mx.eval(model.parameters())

        return {
            'total_delta': total_delta,
            'per_layer_delta': per_layer_delta,
            'metadata': {'method': 'kv_projection'}
        }


class DistillationMethod(WeightUpdateMethod):
    """Weight update using self-distillation from KV cache patterns."""

    @property
    def name(self) -> str:
        return "distillation"

    def update(
        self,
        model,
        cache,
        dialogue_history: List[Dict],
        learning_rate: float,
        **kwargs
    ) -> Dict[str, Any]:
        _ensure_mlx()

        n_layers = len(model.model.layers)
        per_layer_delta = np.zeros(n_layers)
        total_delta = 0.0

        # Compute layer-wise attention entropy as distillation target
        for idx, (layer, lc) in enumerate(zip(model.model.layers, cache)):
            if lc.offset == 0:
                continue

            # Use value magnitude as importance weight
            v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
            v_mag = float(mx.mean(mx.abs(v)))

            # Later layers get stronger updates (distillation emphasizes high-level features)
            layer_weight = (idx + 1) / n_layers
            delta = v_mag * layer_weight * learning_rate

            # Apply as structured rank-1 update (simplified)
            for proj_name in ['v_proj', 'o_proj']:  # Focus on value projections
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    # Structured update: scale existing LoRA, don't just add scalar
                    scale = 1.0 + delta * 10  # Small multiplicative perturbation
                    proj.lora_a = proj.lora_a * scale

            per_layer_delta[idx] = delta
            total_delta += delta

        mx.eval(model.parameters())

        return {
            'total_delta': total_delta,
            'per_layer_delta': per_layer_delta,
            'metadata': {'method': 'distillation'}
        }


class GradientFreeOptMethod(WeightUpdateMethod):
    """Gradient-free optimization using KV cache as fitness signal."""

    @property
    def name(self) -> str:
        return "gradient_free_opt"

    def update(
        self,
        model,
        cache,
        dialogue_history: List[Dict],
        learning_rate: float,
        **kwargs
    ) -> Dict[str, Any]:
        _ensure_mlx()

        n_layers = len(model.model.layers)
        per_layer_delta = np.zeros(n_layers)
        total_delta = 0.0

        # Compute fitness signal from KV patterns
        fitness = []
        for lc in cache:
            if lc.offset > 0:
                v = lc.values[0, :, :lc.offset, :].reshape(-1).astype(mx.float32)
                # Fitness = variance (high variance = interesting patterns)
                fitness.append(float(mx.var(v)))
            else:
                fitness.append(0.0)

        fitness = np.array(fitness)
        if fitness.max() > 0:
            fitness = fitness / fitness.max()  # Normalize to [0, 1]

        # Apply updates weighted by fitness
        for idx, layer in enumerate(model.model.layers):
            delta = fitness[idx] * learning_rate

            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    # Direction: use sign of existing weights
                    direction = mx.sign(proj.lora_a)
                    proj.lora_a = proj.lora_a + direction * delta

            per_layer_delta[idx] = delta
            total_delta += delta

        mx.eval(model.parameters())

        return {
            'total_delta': total_delta,
            'per_layer_delta': per_layer_delta,
            'metadata': {'method': 'gradient_free_opt', 'fitness_scores': fitness.tolist()}
        }


class HebbianMethod(WeightUpdateMethod):
    """Weight update using Hebbian learning (K^T @ V co-activation)."""

    @property
    def name(self) -> str:
        return "hebbian"

    def update(
        self,
        model,
        cache,
        dialogue_history: List[Dict],
        learning_rate: float,
        **kwargs
    ) -> Dict[str, Any]:
        _ensure_mlx()

        n_layers = len(model.model.layers)
        per_layer_delta = np.zeros(n_layers)
        total_delta = 0.0

        # Import the Hebbian updater
        try:
            from hebbian_update import HebbianUpdater, HebbianParams

            params = HebbianParams(
                learning_rate=learning_rate,
                lora_rank=32,
                normalize_updates=True,
                max_update_norm=0.1,
            )

            updater = HebbianUpdater(model, params)
            total_delta = updater.apply_updates(cache, use_decay=True, decay_rate=0.9)

            # Get per-layer deltas from history
            if updater.update_history:
                per_layer_delta = np.array(updater.update_history[-1].get('layer_deltas', [0]*n_layers))

        except ImportError:
            # Fallback: inline Hebbian implementation
            for idx, (layer, lc) in enumerate(zip(model.model.layers, cache)):
                if lc.offset == 0:
                    continue

                # Extract keys and values
                keys = lc.keys[0, :, :lc.offset, :]    # [heads, seq, dim]
                values = lc.values[0, :, :lc.offset, :]

                # Average across heads
                k_mean = mx.mean(keys, axis=0)  # [seq, dim]
                v_mean = mx.mean(values, axis=0)

                # Hebbian outer product: K^T @ V -> [dim, dim]
                hebbian_matrix = k_mean.T @ v_mean

                # Normalize
                norm = mx.linalg.norm(hebbian_matrix)
                if norm > 1e-8:
                    hebbian_matrix = hebbian_matrix / norm

                # Scale by learning rate
                hebbian_matrix = hebbian_matrix * learning_rate

                # SVD to get low-rank factors
                hebbian_np = np.array(hebbian_matrix)
                try:
                    U, S, Vt = np.linalg.svd(hebbian_np, full_matrices=False)
                    rank = 32
                    actual_rank = min(rank, len(S))
                    sqrt_S = np.sqrt(S[:actual_rank] + 1e-10)
                    lora_a_update = U[:, :actual_rank] * sqrt_S
                    lora_b_update = sqrt_S.reshape(-1, 1) * Vt[:actual_rank, :]

                    # Pad to full rank
                    if actual_rank < rank:
                        lora_a_update = np.pad(lora_a_update, ((0, 0), (0, rank - actual_rank)))
                        lora_b_update = np.pad(lora_b_update, ((0, rank - actual_rank), (0, 0)))

                    delta = np.sum(np.abs(lora_a_update)) + np.sum(np.abs(lora_b_update))

                    # Apply to model
                    for proj_name in ['v_proj', 'o_proj']:
                        proj = getattr(layer.self_attn, proj_name)
                        if hasattr(proj, 'lora_a'):
                            current_a = np.array(proj.lora_a)
                            current_b = np.array(proj.lora_b)

                            # Match shapes
                            a_shape = current_a.shape
                            b_shape = current_b.shape

                            # Resize updates to match
                            a_update = np.zeros(a_shape)
                            b_update = np.zeros(b_shape)

                            min_r_a = min(lora_a_update.shape[0], a_shape[0])
                            min_c_a = min(lora_a_update.shape[1], a_shape[1])
                            a_update[:min_r_a, :min_c_a] = lora_a_update[:min_r_a, :min_c_a]

                            min_r_b = min(lora_b_update.shape[0], b_shape[0])
                            min_c_b = min(lora_b_update.shape[1], b_shape[1])
                            b_update[:min_r_b, :min_c_b] = lora_b_update[:min_r_b, :min_c_b]

                            proj.lora_a = mx.array(current_a + a_update)
                            proj.lora_b = mx.array(current_b + b_update)

                    per_layer_delta[idx] = delta
                    total_delta += delta
                except np.linalg.LinAlgError:
                    pass

            mx.eval(model.parameters())

        return {
            'total_delta': total_delta,
            'per_layer_delta': per_layer_delta,
            'metadata': {'method': 'hebbian'}
        }


# Registry of available methods
WEIGHT_UPDATE_METHODS: Dict[str, type] = {
    'biological': BiologicalPropagationMethod,
    'kv_projection': KVProjectionMethod,
    'distillation': DistillationMethod,
    'gradient_free': GradientFreeOptMethod,
    'hebbian': HebbianMethod,
}


# =============================================================================
# CORE VALIDATOR CLASS
# =============================================================================

class PersistenceValidator:
    """
    Validates whether learning persists across model save/restore cycles.

    This is the core class that implements the 4-phase test protocol.
    """

    # Default test prompts designed to probe philosophical/metacognitive reasoning
    DEFAULT_TEST_PROMPTS = [
        "What is the nature of knowledge?",
        "How do you know what you know?",
        "Can certainty ever be achieved?",
        "What role does doubt play in learning?",
        "Is understanding different from memorization?",
    ]

    # Socratic training prompts
    SOCRATIC_DIALOGUE_PROMPTS = [
        "What do you know about yourself?",
        "Can you be uncertain about your own thoughts?",
        "What is the difference between thinking and computing?",
        "How do you know when you understand something?",
        "Is self-awareness the same as consciousness?",
        "Can you doubt your own reasoning?",
        "What makes a belief justified?",
        "How do you distinguish knowledge from belief?",
        "What is the relationship between language and thought?",
        "Can you reflect on your own reflection?",
    ]

    def __init__(
        self,
        model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit",
        test_prompts: List[str] = None,
        verbose: bool = False,
        log_dir: Optional[str] = None,
    ):
        """
        Initialize the validator.

        Args:
            model_path: HuggingFace model path or local path
            test_prompts: Custom test prompts (uses defaults if None)
            verbose: Whether to print detailed progress
            log_dir: Directory to save detailed logs (optional)
        """
        self.model_path = model_path
        self.test_prompts = test_prompts or self.DEFAULT_TEST_PROMPTS
        self.verbose = verbose
        self.log_dir = Path(log_dir) if log_dir else None

        if self.log_dir:
            self.log_dir.mkdir(parents=True, exist_ok=True)

        # Will be initialized lazily
        self.model = None
        self.tokenizer = None
        self.cache = None
        self.n_layers = None

    def _log(self, message: str, level: str = "INFO"):
        """Print message if verbose mode enabled."""
        if self.verbose:
            timestamp = datetime.now().strftime("%H:%M:%S")
            print(f"[{timestamp}] [{level}] {message}")

    def _load_model(self, fresh: bool = True):
        """Load the model (optionally fresh)."""
        _ensure_mlx()
        from mlx_lm.tuner import linear_to_lora_layers

        if fresh or self.model is None:
            if self.model is not None:
                del self.model
                del self.cache

            self._log(f"Loading model: {self.model_path}")
            t0 = time.time()
            self.model, self.tokenizer = load_model(self.model_path)
            self.n_layers = len(self.model.model.layers)

            # Initialize LoRA
            linear_to_lora_layers(self.model, self.n_layers, {
                "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
            })

            self.cache = self.model.make_cache()
            self._log(f"Model loaded: {self.n_layers} layers ({time.time()-t0:.1f}s)")

    def _reset_cache(self):
        """Reset the KV cache."""
        for lc in self.cache:
            lc.offset = 0

    def _format_prompt(self, prompt: str) -> str:
        """Format prompt with Llama-style chat template."""
        return f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"

    def _capture_response(
        self,
        prompt: str,
        max_tokens: int = 100,
    ) -> ResponseCapture:
        """
        Capture detailed response data for a prompt.

        Uses deterministic (argmax) decoding for reproducibility.
        """
        _ensure_mlx()
        self._reset_cache()

        full_prompt = self._format_prompt(prompt)
        tokens = mx.array([self.tokenizer.encode(full_prompt)])

        t0 = time.time()
        logits = self.model(tokens, cache=self.cache)
        mx.eval(logits, self.cache)

        # Capture first-token logits
        first_logits = np.array(logits[0, -1, :])

        # Generate response (deterministic)
        generated_tokens = []
        all_logits = [first_logits]
        total_log_prob = 0.0

        for _ in range(max_tokens):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            token_id = next_token.item()

            if token_id == self.tokenizer.eos_token_id:
                break

            # Track log probability for perplexity
            probs = mx.softmax(logits[0, -1, :], axis=-1)
            log_prob = float(mx.log(probs[token_id] + 1e-10))
            total_log_prob += log_prob

            generated_tokens.append(token_id)
            tokens = next_token.reshape(1, 1)
            logits = self.model(tokens, cache=self.cache)
            mx.eval(logits, self.cache)
            all_logits.append(np.array(logits[0, -1, :]))

        generation_time = (time.time() - t0) * 1000

        # Compute perplexity
        if generated_tokens:
            perplexity = np.exp(-total_log_prob / len(generated_tokens))
        else:
            perplexity = float('inf')

        # Mean logits across generation
        mean_logits = np.mean(all_logits, axis=0)

        return ResponseCapture(
            prompt=prompt,
            token_ids=generated_tokens,
            logits_first_token=first_logits,
            logits_mean=mean_logits,
            text=self.tokenizer.decode(generated_tokens),
            perplexity=perplexity,
            generation_time_ms=generation_time,
        )

    def _get_lora_hash(self) -> str:
        """Compute hash of all LoRA weights for verification."""
        weight_bytes = []

        for layer in self.model.model.layers:
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    weight_bytes.append(np.array(proj.lora_a).tobytes())
                    weight_bytes.append(np.array(proj.lora_b).tobytes())

        combined = b''.join(weight_bytes)
        return hashlib.sha256(combined).hexdigest()[:16]

    def _save_lora_weights(self, path: str):
        """Save LoRA weights to disk."""
        _ensure_mlx()

        try:
            from safetensors.numpy import save_file
            use_safetensors = True
        except ImportError:
            use_safetensors = False

        lora_tensors = {}
        for idx, layer in enumerate(self.model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    lora_tensors[f"layers.{idx}.{proj_name}.lora_a"] = np.array(proj.lora_a)
                    lora_tensors[f"layers.{idx}.{proj_name}.lora_b"] = np.array(proj.lora_b)

        if use_safetensors:
            save_file(lora_tensors, path)
        else:
            np.savez(path.replace('.safetensors', '.npz'), **lora_tensors)

        self._log(f"Saved LoRA weights: {path}")

    def _load_lora_weights(self, path: str):
        """Load LoRA weights from disk."""
        _ensure_mlx()

        try:
            from safetensors.numpy import load_file
            use_safetensors = True
        except ImportError:
            use_safetensors = False

        if use_safetensors and path.endswith('.safetensors'):
            lora_tensors = load_file(path)
        else:
            npz_path = path.replace('.safetensors', '.npz')
            lora_tensors = dict(np.load(npz_path))

        restored = 0
        for idx, layer in enumerate(self.model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                key_a = f"layers.{idx}.{proj_name}.lora_a"
                key_b = f"layers.{idx}.{proj_name}.lora_b"

                if key_a in lora_tensors:
                    proj = getattr(layer.self_attn, proj_name)
                    proj.lora_a = mx.array(lora_tensors[key_a])
                    proj.lora_b = mx.array(lora_tensors[key_b])
                    restored += 1

        mx.eval(self.model.parameters())
        self._log(f"Restored {restored} LoRA projections")

    def _compute_comparison(
        self,
        baseline: ResponseCapture,
        post_learning: ResponseCapture,
    ) -> ComparisonMetrics:
        """Compute comparison metrics between baseline and post-learning responses."""

        # Token-level comparison
        min_len = min(len(baseline.token_ids), len(post_learning.token_ids))
        if min_len > 0:
            matching_tokens = sum(
                1 for i in range(min_len)
                if baseline.token_ids[i] == post_learning.token_ids[i]
            )
            token_diff_rate = 1.0 - (matching_tokens / min_len)
        else:
            token_diff_rate = 1.0 if baseline.token_ids != post_learning.token_ids else 0.0

        exact_match = baseline.token_ids == post_learning.token_ids
        length_diff = len(post_learning.token_ids) - len(baseline.token_ids)

        # Logit-level comparison
        base_logits = baseline.logits_first_token
        post_logits = post_learning.logits_first_token

        # Cosine similarity
        dot = np.dot(base_logits, post_logits)
        norm_base = np.linalg.norm(base_logits)
        norm_post = np.linalg.norm(post_logits)
        cosine_sim = dot / (norm_base * norm_post + 1e-10)

        # KL divergence
        base_probs = np.exp(base_logits - np.max(base_logits))
        base_probs = base_probs / base_probs.sum()
        post_probs = np.exp(post_logits - np.max(post_logits))
        post_probs = post_probs / post_probs.sum()

        kl_div = np.sum(base_probs * np.log((base_probs + 1e-10) / (post_probs + 1e-10)))

        # Top token comparison
        top_token_base = np.argmax(base_logits)
        top_token_post = np.argmax(post_logits)
        top_token_changed = top_token_base != top_token_post

        # Top-5 Jaccard
        top5_base = set(np.argsort(base_logits)[-5:])
        top5_post = set(np.argsort(post_logits)[-5:])
        jaccard = len(top5_base & top5_post) / len(top5_base | top5_post)

        # Perplexity change
        ppl_change = 0.0
        if baseline.perplexity > 0 and baseline.perplexity != float('inf'):
            ppl_change = (post_learning.perplexity - baseline.perplexity) / baseline.perplexity * 100

        # Text Levenshtein ratio (simplified: character-level)
        def levenshtein_ratio(s1: str, s2: str) -> float:
            if not s1 and not s2:
                return 1.0
            if not s1 or not s2:
                return 0.0
            # Simple character-level comparison
            matches = sum(1 for a, b in zip(s1, s2) if a == b)
            return matches / max(len(s1), len(s2))

        lev_ratio = levenshtein_ratio(baseline.text, post_learning.text)

        return ComparisonMetrics(
            prompt=baseline.prompt,
            token_difference_rate=token_diff_rate,
            exact_match=exact_match,
            length_difference=length_diff,
            logit_cosine_similarity=cosine_sim,
            logit_kl_divergence=kl_div,
            top_token_changed=top_token_changed,
            top5_jaccard=jaccard,
            baseline_perplexity=baseline.perplexity,
            post_learning_perplexity=post_learning.perplexity,
            perplexity_change_pct=ppl_change,
            text_levenshtein_ratio=lev_ratio,
        )

    # =========================================================================
    # PHASE METHODS
    # =========================================================================

    def run_baseline(self) -> Tuple[List[ResponseCapture], str]:
        """
        PHASE 1: Capture baseline responses from fresh model.

        Returns:
            Tuple of (baseline responses, LoRA weight hash)
        """
        self._log("=" * 60)
        self._log("PHASE 1: BASELINE")
        self._log("=" * 60)

        self._load_model(fresh=True)
        baseline_hash = self._get_lora_hash()

        responses = []
        for i, prompt in enumerate(self.test_prompts):
            self._log(f"Capturing baseline {i+1}/{len(self.test_prompts)}: {prompt[:50]}...")
            response = self._capture_response(prompt)
            responses.append(response)
            self._log(f"  -> {len(response.token_ids)} tokens, ppl={response.perplexity:.2f}")

        return responses, baseline_hash

    def run_learning_session(
        self,
        weight_update_method: WeightUpdateMethod,
        dialogue_turns: int = 5,
        learning_rate: float = 1e-5,
    ) -> Dict[str, Any]:
        """
        PHASE 2: Run Socratic dialogue and apply weight updates.

        Args:
            weight_update_method: The method to use for weight updates
            dialogue_turns: Number of dialogue turns
            learning_rate: Learning rate for updates

        Returns:
            Dict with learning session metadata
        """
        self._log("=" * 60)
        self._log(f"PHASE 2: LEARNING SESSION ({weight_update_method.name})")
        self._log("=" * 60)

        dialogue_history = []
        total_delta = 0.0

        # Run Socratic dialogue
        prompts = self.SOCRATIC_DIALOGUE_PROMPTS[:dialogue_turns]

        for i, prompt in enumerate(prompts):
            self._log(f"Dialogue turn {i+1}/{dialogue_turns}: {prompt[:50]}...")

            # Generate response
            response = self._capture_response(prompt, max_tokens=150)
            dialogue_history.append({
                'turn': i + 1,
                'prompt': prompt,
                'response': response.text,
            })

            # Apply weight update after each turn
            update_result = weight_update_method.update(
                self.model,
                self.cache,
                dialogue_history,
                learning_rate,
            )

            total_delta += update_result['total_delta']
            self._log(f"  -> delta={update_result['total_delta']:.2e}, cumulative={total_delta:.2e}")

        return {
            'dialogue_history': dialogue_history,
            'total_delta': total_delta,
            'method_name': weight_update_method.name,
        }

    def apply_and_save_weights(self, save_path: str) -> str:
        """
        Save current LoRA weights to disk.

        Args:
            save_path: Path to save weights

        Returns:
            Hash of saved weights
        """
        self._log("Saving LoRA weights...")
        self._save_lora_weights(save_path)
        return self._get_lora_hash()

    def validate_persistence(
        self,
        weights_path: str,
    ) -> Tuple[List[ResponseCapture], str]:
        """
        PHASE 3: Load weights into fresh model and capture responses.

        Args:
            weights_path: Path to saved LoRA weights

        Returns:
            Tuple of (post-learning responses, LoRA weight hash)
        """
        self._log("=" * 60)
        self._log("PHASE 3: VALIDATION")
        self._log("=" * 60)

        # Load completely fresh model
        self._load_model(fresh=True)
        fresh_hash = self._get_lora_hash()
        self._log(f"Fresh model hash: {fresh_hash}")

        # Load saved weights
        self._load_lora_weights(weights_path)
        restored_hash = self._get_lora_hash()
        self._log(f"Restored weights hash: {restored_hash}")

        # Capture responses
        responses = []
        for i, prompt in enumerate(self.test_prompts):
            self._log(f"Capturing post-learning {i+1}/{len(self.test_prompts)}: {prompt[:50]}...")
            response = self._capture_response(prompt)
            responses.append(response)
            self._log(f"  -> {len(response.token_ids)} tokens, ppl={response.perplexity:.2f}")

        return responses, restored_hash

    def generate_report(
        self,
        baseline_responses: List[ResponseCapture],
        post_learning_responses: List[ResponseCapture],
        baseline_hash: str,
        post_learning_hash: str,
        saved_hash: str,
        weight_update_method: WeightUpdateMethod,
        dialogue_turns: int,
        learning_rate: float,
        total_time: float,
    ) -> PersistenceReport:
        """
        PHASE 4: Analyze results and generate report.

        Returns:
            Complete PersistenceReport with verdict
        """
        self._log("=" * 60)
        self._log("PHASE 4: ANALYSIS")
        self._log("=" * 60)

        # Compute comparisons
        comparisons = []
        for baseline, post in zip(baseline_responses, post_learning_responses):
            comp = self._compute_comparison(baseline, post)
            comparisons.append(comp)

        # Aggregate metrics
        mean_token_diff = np.mean([c.token_difference_rate for c in comparisons])
        mean_cosine_sim = np.mean([c.logit_cosine_similarity for c in comparisons])
        mean_kl_div = np.mean([c.logit_kl_divergence for c in comparisons])
        top_changed = sum(1 for c in comparisons if c.top_token_changed)
        output_changed = sum(1 for c in comparisons if not c.exact_match)
        mean_ppl_change = np.mean([c.perplexity_change_pct for c in comparisons])

        # Determine verdict
        verdict, explanation = self._determine_verdict(
            mean_token_diff,
            mean_cosine_sim,
            mean_kl_div,
            top_changed,
            output_changed,
            mean_ppl_change,
            len(comparisons),
            baseline_hash,
            post_learning_hash,
        )

        return PersistenceReport(
            timestamp=datetime.now().isoformat(),
            model_path=self.model_path,
            weight_update_method=weight_update_method.name,
            test_prompts=self.test_prompts,
            dialogue_turns=dialogue_turns,
            learning_rate=learning_rate,
            baseline_responses=baseline_responses,
            post_learning_responses=post_learning_responses,
            comparisons=comparisons,
            mean_token_diff_rate=mean_token_diff,
            mean_logit_cosine_sim=mean_cosine_sim,
            mean_kl_divergence=mean_kl_div,
            prompts_with_changed_top_token=top_changed,
            prompts_with_changed_output=output_changed,
            mean_perplexity_change_pct=mean_ppl_change,
            verdict=verdict,
            verdict_explanation=explanation,
            total_time_seconds=total_time,
            baseline_lora_hash=baseline_hash,
            post_learning_lora_hash=post_learning_hash,
            saved_lora_hash=saved_hash,
        )

    def _determine_verdict(
        self,
        mean_token_diff: float,
        mean_cosine_sim: float,
        mean_kl_div: float,
        top_changed: int,
        output_changed: int,
        mean_ppl_change: float,
        n_prompts: int,
        baseline_hash: str,
        post_hash: str,
    ) -> Tuple[PersistenceVerdict, str]:
        """Determine the verdict based on metrics."""

        reasons = []

        # Check if weights even changed
        if baseline_hash == post_hash:
            return (
                PersistenceVerdict.FAIL,
                "LoRA weights are identical before and after learning. "
                "The weight update method had no effect on the saved weights."
            )

        # Score criteria
        strong_criteria = 0
        weak_criteria = 0

        # Token difference rate
        if mean_token_diff > 0.10:
            strong_criteria += 1
            reasons.append(f"Token diff rate {mean_token_diff:.1%} > 10% threshold")
        elif mean_token_diff > 0.01:
            weak_criteria += 1
            reasons.append(f"Token diff rate {mean_token_diff:.1%} > 1% threshold")

        # Logit cosine similarity
        if mean_cosine_sim < 0.99:
            strong_criteria += 1
            reasons.append(f"Logit cosine sim {mean_cosine_sim:.4f} < 0.99 threshold")
        elif mean_cosine_sim < 0.999:
            weak_criteria += 1
            reasons.append(f"Logit cosine sim {mean_cosine_sim:.4f} < 0.999 threshold")

        # Top token changes
        if top_changed >= 2:
            strong_criteria += 1
            reasons.append(f"{top_changed}/{n_prompts} prompts had changed top-token")
        elif top_changed >= 1:
            weak_criteria += 1
            reasons.append(f"{top_changed}/{n_prompts} prompts had changed top-token")

        # Perplexity change
        if abs(mean_ppl_change) > 0.5:
            strong_criteria += 1
            reasons.append(f"Perplexity change {mean_ppl_change:.1f}% > 0.5% threshold")
        elif abs(mean_ppl_change) > 0.1:
            weak_criteria += 1
            reasons.append(f"Perplexity change {mean_ppl_change:.1f}% > 0.1% threshold")

        # KL divergence
        if mean_kl_div > 0.01:
            strong_criteria += 1
            reasons.append(f"KL divergence {mean_kl_div:.4f} > 0.01 threshold")
        elif mean_kl_div > 0.001:
            weak_criteria += 1
            reasons.append(f"KL divergence {mean_kl_div:.4f} > 0.001 threshold")

        # Determine verdict
        explanation = "\n".join(f"  - {r}" for r in reasons)

        if strong_criteria >= 3:
            return (
                PersistenceVerdict.STRONG_PASS,
                f"STRONG PERSISTENCE: Learning clearly persisted across save/restore.\n"
                f"Met {strong_criteria} strong criteria:\n{explanation}"
            )
        elif strong_criteria >= 1 or weak_criteria >= 2:
            return (
                PersistenceVerdict.WEAK_PASS,
                f"WEAK PERSISTENCE: Some evidence of learning persistence.\n"
                f"Met {strong_criteria} strong + {weak_criteria} weak criteria:\n{explanation}"
            )
        else:
            return (
                PersistenceVerdict.FAIL,
                f"NO PERSISTENCE: Learning did not persist across save/restore.\n"
                f"Only met {strong_criteria} strong + {weak_criteria} weak criteria.\n"
                f"Outputs are nearly identical to baseline."
            )

    # =========================================================================
    # MAIN TEST METHOD
    # =========================================================================

    def run_full_test(
        self,
        weight_update_method: WeightUpdateMethod,
        dialogue_turns: int = 5,
        learning_rate: float = 1e-5,
        save_dir: Optional[str] = None,
    ) -> PersistenceReport:
        """
        Run the complete 4-phase persistence test.

        Args:
            weight_update_method: The weight update method to test
            dialogue_turns: Number of Socratic dialogue turns
            learning_rate: Learning rate for weight updates
            save_dir: Directory to save weights (uses temp dir if None)

        Returns:
            Complete PersistenceReport
        """
        start_time = time.time()

        # Use temp directory if not specified
        temp_dir = None
        if save_dir is None:
            temp_dir = tempfile.TemporaryDirectory()
            save_dir = temp_dir.name

        weights_path = f"{save_dir}/lora_weights.safetensors"

        try:
            # PHASE 1: Baseline
            baseline_responses, baseline_hash = self.run_baseline()

            # PHASE 2: Learning
            learning_result = self.run_learning_session(
                weight_update_method,
                dialogue_turns,
                learning_rate,
            )

            # Save weights
            saved_hash = self.apply_and_save_weights(weights_path)

            # PHASE 3: Validation
            post_responses, post_hash = self.validate_persistence(weights_path)

            # PHASE 4: Report
            total_time = time.time() - start_time
            report = self.generate_report(
                baseline_responses,
                post_responses,
                baseline_hash,
                post_hash,
                saved_hash,
                weight_update_method,
                dialogue_turns,
                learning_rate,
                total_time,
            )

            return report

        finally:
            if temp_dir:
                temp_dir.cleanup()

    def report_to_string(self, report: PersistenceReport) -> str:
        """Generate human-readable report string."""
        lines = [
            "=" * 70,
            "PERSISTENCE TEST REPORT",
            "=" * 70,
            "",
            f"Timestamp: {report.timestamp}",
            f"Model: {report.model_path}",
            f"Method: {report.weight_update_method}",
            f"Dialogue turns: {report.dialogue_turns}",
            f"Learning rate: {report.learning_rate:.2e}",
            f"Total time: {report.total_time_seconds:.1f}s",
            "",
            "-" * 70,
            "WEIGHT HASHES",
            "-" * 70,
            f"Baseline (fresh):  {report.baseline_lora_hash}",
            f"Post-learning:     {report.post_learning_lora_hash}",
            f"Saved weights:     {report.saved_lora_hash}",
            f"Weights changed:   {'YES' if report.baseline_lora_hash != report.post_learning_lora_hash else 'NO'}",
            "",
            "-" * 70,
            "AGGREGATE METRICS",
            "-" * 70,
            f"Mean token diff rate:     {report.mean_token_diff_rate:.2%}",
            f"Mean logit cosine sim:    {report.mean_logit_cosine_sim:.6f}",
            f"Mean KL divergence:       {report.mean_kl_divergence:.6f}",
            f"Prompts w/ changed top:   {report.prompts_with_changed_top_token}/{len(report.test_prompts)}",
            f"Prompts w/ changed output:{report.prompts_with_changed_output}/{len(report.test_prompts)}",
            f"Mean perplexity change:   {report.mean_perplexity_change_pct:.2f}%",
            "",
            "-" * 70,
            "PER-PROMPT COMPARISON",
            "-" * 70,
        ]

        for comp in report.comparisons:
            lines.extend([
                f"\nPrompt: {comp.prompt[:50]}...",
                f"  Token diff:     {comp.token_difference_rate:.2%}",
                f"  Cosine sim:     {comp.logit_cosine_similarity:.6f}",
                f"  KL divergence:  {comp.logit_kl_divergence:.6f}",
                f"  Top changed:    {'YES' if comp.top_token_changed else 'no'}",
                f"  PPL change:     {comp.perplexity_change_pct:.2f}%",
            ])

        lines.extend([
            "",
            "=" * 70,
            "VERDICT",
            "=" * 70,
            "",
            f"Result: {report.verdict.value}",
            "",
            report.verdict_explanation,
            "",
            "=" * 70,
        ])

        return "\n".join(lines)

    def report_to_json(self, report: PersistenceReport) -> Dict:
        """Convert report to JSON-serializable dict."""
        return {
            'timestamp': report.timestamp,
            'model_path': report.model_path,
            'weight_update_method': report.weight_update_method,
            'test_prompts': report.test_prompts,
            'dialogue_turns': report.dialogue_turns,
            'learning_rate': report.learning_rate,
            'baseline_responses': [r.to_dict() for r in report.baseline_responses],
            'post_learning_responses': [r.to_dict() for r in report.post_learning_responses],
            'comparisons': [asdict(c) for c in report.comparisons],
            'aggregate_metrics': {
                'mean_token_diff_rate': report.mean_token_diff_rate,
                'mean_logit_cosine_sim': report.mean_logit_cosine_sim,
                'mean_kl_divergence': report.mean_kl_divergence,
                'prompts_with_changed_top_token': report.prompts_with_changed_top_token,
                'prompts_with_changed_output': report.prompts_with_changed_output,
                'mean_perplexity_change_pct': report.mean_perplexity_change_pct,
            },
            'verdict': report.verdict.value,
            'verdict_explanation': report.verdict_explanation,
            'total_time_seconds': report.total_time_seconds,
            'lora_hashes': {
                'baseline': report.baseline_lora_hash,
                'post_learning': report.post_learning_lora_hash,
                'saved': report.saved_lora_hash,
            },
        }


# =============================================================================
# CLI
# =============================================================================

def main():
    import argparse

    parser = argparse.ArgumentParser(
        description="Test whether learning persists across model save/restore cycles",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
    # Test default biological propagation
    python test_persistence.py

    # Test KV projection method
    python test_persistence.py --method kv_projection

    # Test with more dialogue turns
    python test_persistence.py --dialogue-turns 10 --lr 1e-4

    # Verbose mode with logging
    python test_persistence.py --verbose --log-dir ./logs

Available Methods:
    biological     - Biological wave propagation (default)
    kv_projection  - KV cache projection onto LoRA
    distillation   - Self-distillation from KV patterns
    gradient_free  - Gradient-free optimization

Pass/Fail Criteria:
    STRONG_PASS:  token_diff > 10%, cosine_sim < 0.99, >= 2 changed top-tokens
    WEAK_PASS:    token_diff > 1%, cosine_sim < 0.999, >= 1 changed output
    FAIL:         No significant changes detected
        """
    )

    parser.add_argument(
        "--model",
        default="mlx-community/Llama-3.3-70B-Instruct-4bit",
        help="Model path (default: Llama-3.3-70B-Instruct-4bit)"
    )
    parser.add_argument(
        "--method",
        choices=list(WEIGHT_UPDATE_METHODS.keys()),
        default="biological",
        help="Weight update method to test (default: biological)"
    )
    parser.add_argument(
        "--dialogue-turns",
        type=int,
        default=5,
        help="Number of Socratic dialogue turns (default: 5)"
    )
    parser.add_argument(
        "--lr",
        type=float,
        default=1e-5,
        help="Learning rate (default: 1e-5)"
    )
    parser.add_argument(
        "--verbose",
        action="store_true",
        help="Enable verbose output"
    )
    parser.add_argument(
        "--log-dir",
        help="Directory to save detailed logs"
    )
    parser.add_argument(
        "--output",
        help="Path to save JSON report"
    )
    parser.add_argument(
        "--save-weights",
        help="Directory to persist LoRA weights (for external analysis)"
    )
    parser.add_argument(
        "--test-all",
        action="store_true",
        help="Test all available weight update methods"
    )

    args = parser.parse_args()

    # Determine which methods to test
    if args.test_all:
        methods_to_test = list(WEIGHT_UPDATE_METHODS.keys())
    else:
        methods_to_test = [args.method]

    # Results for all methods
    all_results = []

    for method_name in methods_to_test:
        print(f"\n{'#' * 70}")
        print(f"# Testing method: {method_name}")
        print(f"{'#' * 70}\n")

        # Create validator
        validator = PersistenceValidator(
            model_path=args.model,
            verbose=args.verbose,
            log_dir=args.log_dir,
        )

        # Create weight update method
        method_class = WEIGHT_UPDATE_METHODS[method_name]
        method = method_class()

        # Run test
        report = validator.run_full_test(
            weight_update_method=method,
            dialogue_turns=args.dialogue_turns,
            learning_rate=args.lr,
            save_dir=args.save_weights,
        )

        # Print report
        print(validator.report_to_string(report))
        all_results.append(validator.report_to_json(report))

    # Save results if requested
    if args.output:
        output_path = Path(args.output)
        output_path.parent.mkdir(parents=True, exist_ok=True)

        if args.test_all:
            save_data = {'results': all_results, 'timestamp': datetime.now().isoformat()}
        else:
            save_data = all_results[0]

        with open(output_path, 'w') as f:
            json.dump(save_data, f, indent=2, default=str)

        print(f"\nReport saved: {output_path}")

    # Summary if testing multiple methods
    if args.test_all:
        print("\n" + "=" * 70)
        print("SUMMARY: ALL METHODS")
        print("=" * 70)
        print(f"\n{'Method':<20} {'Verdict':<20} {'Token Diff':>12} {'Cosine Sim':>12}")
        print("-" * 70)

        for result in all_results:
            print(f"{result['weight_update_method']:<20} "
                  f"{result['verdict']:<20} "
                  f"{result['aggregate_metrics']['mean_token_diff_rate']:>11.2%} "
                  f"{result['aggregate_metrics']['mean_logit_cosine_sim']:>12.6f}")

    # Exit code based on verdict
    final_verdict = all_results[-1]['verdict']
    if final_verdict == "STRONG_PERSISTENCE":
        sys.exit(0)
    elif final_verdict == "WEAK_PERSISTENCE":
        sys.exit(0)  # Still passing, just weaker
    else:
        sys.exit(1)


if __name__ == "__main__":
    main()
