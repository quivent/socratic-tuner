#!/usr/bin/env python3
"""
Hebbian Update Engine for Socratic Learning

Implements Hebbian learning ("neurons that fire together, wire together")
for transformer KV caches. The core idea:

1. During Socratic dialogue, certain K-V patterns co-occur
2. Keys represent "what the model looked for" (queries encoded)
3. Values represent "what it found useful" (retrieved information)
4. Strengthening K->V associations reinforces learned behavior

Key Formula:
    Hebbian rule: Delta_W = eta * pre * post^T
    In KV terms: Delta_W = eta * K^T @ V

Challenge: K^T @ V produces a [dim, dim] matrix (~16M params for d=4096)
Solution: Low-rank factorization via SVD -> LoRA-compatible updates

Usage:
    from hebbian_update import HebbianUpdater, HebbianParams

    updater = HebbianUpdater(model, HebbianParams(learning_rate=1e-5))
    total_delta = updater.apply_updates(cache, zone_weights={'DA': 1.5})

    # Or with decay (emphasize recent tokens)
    total_delta = updater.apply_updates_with_decay(cache, decay_rate=0.9)
"""

import os
import sys
from dataclasses import dataclass, field
from typing import Optional, Dict, List, Tuple, Any

# Add Eigen to path for MLX
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx


# ============================================================================
# ZONE DEFINITIONS (V8 Neurotransmitter Mapping)
# ============================================================================

ZONE_DEFINITIONS = {
    'GLU': {'layers': range(0, 10), 'description': 'Glutamate - early feature extraction'},
    'GABA': {'layers': range(10, 20), 'description': 'GABA - inhibitory regulation'},
    'ACh': {'layers': range(20, 50), 'description': 'Acetylcholine - attention/memory'},
    'NE': {'layers': range(50, 70), 'description': 'Norepinephrine - arousal/alertness'},
    'DA': {'layers': range(70, 80), 'description': 'Dopamine - reward/learning signal'},
}

DEFAULT_ZONE_WEIGHTS = {
    'GLU': 0.5,   # Early layers: moderate learning
    'GABA': 0.3,  # Inhibitory: low learning (preserve structure)
    'ACh': 0.8,   # Attention: enhanced learning
    'NE': 1.0,    # Arousal: standard learning
    'DA': 1.5,    # Reward: strong learning (key for Socratic method)
}


# ============================================================================
# PARAMETERS
# ============================================================================

@dataclass
class HebbianParams:
    """Parameters for Hebbian learning updates."""

    # Learning rate
    learning_rate: float = 1e-5

    # LoRA configuration (must match model's LoRA setup)
    lora_rank: int = 32
    lora_alpha: int = 64

    # Normalization
    normalize_updates: bool = True      # Prevent unbounded growth
    max_update_norm: float = 0.1        # Clip updates exceeding this norm

    # Which projections to update
    update_q_proj: bool = True
    update_k_proj: bool = True
    update_v_proj: bool = True
    update_o_proj: bool = True

    # Hebbian variants
    use_anti_hebbian: bool = False      # Include inhibitory updates
    anti_hebbian_ratio: float = 0.1     # Strength of anti-Hebbian term

    # Zone configuration (None = use defaults)
    zone_weights: Optional[Dict[str, float]] = None

    # Attention weighting
    weight_by_attention: bool = True    # Scale by attention scores
    attention_temperature: float = 1.0  # Sharpen/soften attention weights

    def __post_init__(self):
        if self.zone_weights is None:
            self.zone_weights = DEFAULT_ZONE_WEIGHTS.copy()


# ============================================================================
# HEBBIAN UPDATER
# ============================================================================

class HebbianUpdater:
    """
    Hebbian learning engine for transformer KV caches.

    The core Hebbian rule is: "neurons that fire together, wire together"

    In transformer terms:
    - Keys (K) represent "what is being looked for"
    - Values (V) represent "what is found/useful"
    - The outer product K^T @ V captures their co-activation
    - Strengthening this mapping reinforces the association

    The challenge is that K^T @ V produces a huge matrix. We solve this
    by using SVD to extract a low-rank approximation compatible with LoRA.

    Example:
        updater = HebbianUpdater(model, HebbianParams(learning_rate=1e-5))
        delta = updater.apply_updates(cache)
        print(f"Total update magnitude: {delta:.2e}")
    """

    def __init__(self, model, params: HebbianParams = None):
        """
        Initialize Hebbian updater.

        Args:
            model: MLX model with LoRA layers
            params: HebbianParams configuration
        """
        self.model = model
        self.params = params or HebbianParams()
        self.n_layers = len(model.model.layers)

        # Track update history for analysis
        self.update_history: List[Dict] = []

    def compute_hebbian_update(
        self,
        cache,
        layer_idx: int
    ) -> Tuple[mx.array, mx.array]:
        """
        Compute Hebbian update for a single layer.

        Hebbian rule: Delta_W = eta * pre * post^T
        In KV terms: Delta_W = eta * K^T @ V

        To make this LoRA-compatible, we factorize via truncated SVD:
            K^T @ V approx= U @ S @ V^T
            lora_a_update = U[:, :rank] @ sqrt(S[:rank])
            lora_b_update = sqrt(S[:rank]) @ V^T[:rank, :]

        Args:
            cache: KV cache from model
            layer_idx: Which layer to compute update for

        Returns:
            (lora_a_update, lora_b_update): Updates for LoRA matrices
        """
        lc = cache[layer_idx]
        offset = lc.offset

        if offset == 0:
            # Empty cache - return zero updates
            rank = self.params.lora_rank
            # Get dimensions from first layer with LoRA
            layer = self.model.model.layers[layer_idx]
            proj = getattr(layer.self_attn, 'v_proj')
            if hasattr(proj, 'lora_a'):
                in_dim = proj.lora_a.shape[0]
                out_dim = proj.lora_b.shape[1]
            else:
                in_dim = out_dim = 4096  # Default for Llama
            return mx.zeros((in_dim, rank)), mx.zeros((rank, out_dim))

        # Extract keys and values: [batch=1, heads, seq, dim]
        keys = lc.keys[0, :, :offset, :]    # [heads, seq, dim]
        values = lc.values[0, :, :offset, :]

        # Average across heads for aggregate signal
        # Shape: [seq, dim]
        k_mean = mx.mean(keys, axis=0)
        v_mean = mx.mean(values, axis=0)

        # Compute Hebbian outer product: K^T @ V
        # Shape: [dim, seq] @ [seq, dim] = [dim, dim]
        # This is the core Hebbian co-activation matrix
        hebbian_matrix = k_mean.T @ v_mean

        # Normalize to prevent unbounded growth
        if self.params.normalize_updates:
            norm = mx.linalg.norm(hebbian_matrix)
            if norm > 1e-8:
                hebbian_matrix = hebbian_matrix / norm

        # Apply learning rate
        hebbian_matrix = hebbian_matrix * self.params.learning_rate

        mx.eval(hebbian_matrix)

        # Low-rank factorization via SVD
        # This gives us LoRA-compatible updates
        lora_a, lora_b = self._svd_factorize(
            hebbian_matrix,
            rank=self.params.lora_rank
        )

        return lora_a, lora_b

    def compute_with_decay(
        self,
        cache,
        layer_idx: int,
        decay_rate: float = 0.9
    ) -> Tuple[mx.array, mx.array]:
        """
        Hebbian update with recency weighting.

        Later tokens (more recent in dialogue) get higher weight.
        This emphasizes learning from the END of dialogue where
        understanding has developed.

        Decay formula: weight[t] = decay_rate^(T - t)
        where T is the final position and t is the current position.

        Args:
            cache: KV cache from model
            layer_idx: Which layer to compute update for
            decay_rate: How much to weight recent tokens (0.9 = 10x at end vs start)

        Returns:
            (lora_a_update, lora_b_update): Updates for LoRA matrices
        """
        lc = cache[layer_idx]
        offset = lc.offset

        if offset == 0:
            rank = self.params.lora_rank
            layer = self.model.model.layers[layer_idx]
            proj = getattr(layer.self_attn, 'v_proj')
            if hasattr(proj, 'lora_a'):
                in_dim = proj.lora_a.shape[0]
                out_dim = proj.lora_b.shape[1]
            else:
                in_dim = out_dim = 4096
            return mx.zeros((in_dim, rank)), mx.zeros((rank, out_dim))

        # Extract keys and values
        keys = lc.keys[0, :, :offset, :]    # [heads, seq, dim]
        values = lc.values[0, :, :offset, :]

        # Average across heads
        k_mean = mx.mean(keys, axis=0)  # [seq, dim]
        v_mean = mx.mean(values, axis=0)

        # Compute position weights with exponential decay
        # Position 0 (oldest) gets decay_rate^(seq_len-1)
        # Position seq_len-1 (newest) gets decay_rate^0 = 1.0
        seq_len = offset
        positions = mx.arange(seq_len, dtype=mx.float32)
        weights = mx.power(decay_rate, (seq_len - 1 - positions))

        # Normalize weights to sum to 1
        weights = weights / mx.sum(weights)
        weights = weights.reshape(-1, 1)  # [seq, 1] for broadcasting

        # Weight keys and values by position
        k_weighted = k_mean * weights  # [seq, dim]
        v_weighted = v_mean * weights

        # Compute weighted Hebbian outer product
        hebbian_matrix = k_weighted.T @ v_weighted

        # Normalize
        if self.params.normalize_updates:
            norm = mx.linalg.norm(hebbian_matrix)
            if norm > 1e-8:
                hebbian_matrix = hebbian_matrix / norm

        # Apply learning rate
        hebbian_matrix = hebbian_matrix * self.params.learning_rate

        mx.eval(hebbian_matrix)

        # Low-rank factorization
        lora_a, lora_b = self._svd_factorize(
            hebbian_matrix,
            rank=self.params.lora_rank
        )

        return lora_a, lora_b

    def compute_with_attention_weighting(
        self,
        cache,
        layer_idx: int,
        attention_scores: Optional[mx.array] = None
    ) -> Tuple[mx.array, mx.array]:
        """
        Hebbian update weighted by attention scores.

        The idea: positions that received more attention should
        contribute more to learning. This makes the update
        "pay attention to what the model paid attention to."

        Args:
            cache: KV cache from model
            layer_idx: Which layer to compute update for
            attention_scores: Optional [heads, seq, seq] attention weights.
                             If None, uses uniform weighting.

        Returns:
            (lora_a_update, lora_b_update): Updates for LoRA matrices
        """
        lc = cache[layer_idx]
        offset = lc.offset

        if offset == 0:
            rank = self.params.lora_rank
            layer = self.model.model.layers[layer_idx]
            proj = getattr(layer.self_attn, 'v_proj')
            if hasattr(proj, 'lora_a'):
                in_dim = proj.lora_a.shape[0]
                out_dim = proj.lora_b.shape[1]
            else:
                in_dim = out_dim = 4096
            return mx.zeros((in_dim, rank)), mx.zeros((rank, out_dim))

        # Extract keys and values
        keys = lc.keys[0, :, :offset, :]    # [heads, seq, dim]
        values = lc.values[0, :, :offset, :]

        if attention_scores is not None:
            # Use attention to weight positions
            # attention_scores: [heads, query_seq, key_seq]
            # Average attention received by each key position
            # Sum across query positions, average across heads
            attn_weights = mx.mean(mx.sum(attention_scores, axis=1), axis=0)  # [key_seq]
            attn_weights = attn_weights / mx.sum(attn_weights)

            # Apply temperature
            if self.params.attention_temperature != 1.0:
                attn_weights = mx.softmax(
                    mx.log(attn_weights + 1e-10) / self.params.attention_temperature
                )

            attn_weights = attn_weights.reshape(-1, 1)  # [seq, 1]

            # Weight K and V
            k_mean = mx.mean(keys, axis=0) * attn_weights
            v_mean = mx.mean(values, axis=0) * attn_weights
        else:
            # Uniform weighting
            k_mean = mx.mean(keys, axis=0)
            v_mean = mx.mean(values, axis=0)

        # Compute Hebbian matrix
        hebbian_matrix = k_mean.T @ v_mean

        # Normalize and scale
        if self.params.normalize_updates:
            norm = mx.linalg.norm(hebbian_matrix)
            if norm > 1e-8:
                hebbian_matrix = hebbian_matrix / norm

        hebbian_matrix = hebbian_matrix * self.params.learning_rate
        mx.eval(hebbian_matrix)

        return self._svd_factorize(hebbian_matrix, self.params.lora_rank)

    def apply_updates(
        self,
        cache,
        zone_weights: Optional[Dict[str, float]] = None,
        use_decay: bool = False,
        decay_rate: float = 0.9
    ) -> float:
        """
        Apply Hebbian updates to all layers.

        Args:
            cache: KV cache from model
            zone_weights: Optional per-zone scaling (e.g., {'DA': 1.5})
            use_decay: Whether to use recency-weighted updates
            decay_rate: Decay rate for recency weighting (if use_decay=True)

        Returns:
            Total update magnitude applied
        """
        zone_weights = zone_weights or self.params.zone_weights
        total_delta = 0.0
        layer_deltas = []

        for layer_idx in range(self.n_layers):
            # Compute update for this layer
            if use_decay:
                lora_a_update, lora_b_update = self.compute_with_decay(
                    cache, layer_idx, decay_rate
                )
            else:
                lora_a_update, lora_b_update = self.compute_hebbian_update(
                    cache, layer_idx
                )

            # Get zone weight for this layer
            zone_weight = self._get_zone_weight(layer_idx, zone_weights)

            # Scale by zone weight
            lora_a_update = lora_a_update * zone_weight
            lora_b_update = lora_b_update * zone_weight

            # Clip if needed
            if self.params.max_update_norm > 0:
                a_norm = float(mx.linalg.norm(lora_a_update))
                b_norm = float(mx.linalg.norm(lora_b_update))
                if a_norm > self.params.max_update_norm:
                    lora_a_update = lora_a_update * (self.params.max_update_norm / a_norm)
                if b_norm > self.params.max_update_norm:
                    lora_b_update = lora_b_update * (self.params.max_update_norm / b_norm)

            # Apply to model
            layer_delta = self._apply_to_layer(layer_idx, lora_a_update, lora_b_update)
            total_delta += layer_delta
            layer_deltas.append(layer_delta)

        # Record for analysis
        self.update_history.append({
            'total_delta': total_delta,
            'layer_deltas': layer_deltas,
            'zone_weights': zone_weights,
            'use_decay': use_decay,
        })

        return total_delta

    def apply_updates_with_decay(
        self,
        cache,
        decay_rate: float = 0.9,
        zone_weights: Optional[Dict[str, float]] = None
    ) -> float:
        """
        Convenience method: Apply Hebbian updates with recency weighting.

        Args:
            cache: KV cache from model
            decay_rate: How much to weight recent tokens
            zone_weights: Optional per-zone scaling

        Returns:
            Total update magnitude applied
        """
        return self.apply_updates(
            cache,
            zone_weights=zone_weights,
            use_decay=True,
            decay_rate=decay_rate
        )

    def _svd_factorize(
        self,
        matrix: mx.array,
        rank: int
    ) -> Tuple[mx.array, mx.array]:
        """
        Factorize matrix via truncated SVD for LoRA compatibility.

        Given M = U @ S @ V^T, we want:
            lora_a = U[:, :rank] @ sqrt(S[:rank, :rank])
            lora_b = sqrt(S[:rank, :rank]) @ V^T[:rank, :]

        So that lora_a @ lora_b approximates M.
        """
        # Convert to numpy for SVD (MLX SVD can be slow)
        matrix_np = np.array(matrix)

        # Handle potential numerical issues
        if np.any(np.isnan(matrix_np)) or np.any(np.isinf(matrix_np)):
            # Return zero updates if matrix is invalid
            return mx.zeros((matrix.shape[0], rank)), mx.zeros((rank, matrix.shape[1]))

        # Truncated SVD
        try:
            U, S, Vt = np.linalg.svd(matrix_np, full_matrices=False)
        except np.linalg.LinAlgError:
            # SVD failed - return zero updates
            return mx.zeros((matrix.shape[0], rank)), mx.zeros((rank, matrix.shape[1]))

        # Truncate to rank
        actual_rank = min(rank, len(S))
        U_r = U[:, :actual_rank]
        S_r = S[:actual_rank]
        Vt_r = Vt[:actual_rank, :]

        # Split singular values between A and B
        sqrt_S = np.sqrt(S_r + 1e-10)

        # lora_a: [in_dim, rank]
        lora_a = U_r * sqrt_S  # Broadcasting: [in_dim, rank] * [rank]

        # lora_b: [rank, out_dim]
        lora_b = sqrt_S.reshape(-1, 1) * Vt_r  # [rank, 1] * [rank, out_dim]

        # Pad to full rank if needed
        if actual_rank < rank:
            lora_a = np.pad(lora_a, ((0, 0), (0, rank - actual_rank)))
            lora_b = np.pad(lora_b, ((0, rank - actual_rank), (0, 0)))

        return mx.array(lora_a.astype(np.float32)), mx.array(lora_b.astype(np.float32))

    def _get_zone_weight(self, layer_idx: int, zone_weights: Dict[str, float]) -> float:
        """Get the zone weight for a layer."""
        for zone_name, zone_info in ZONE_DEFINITIONS.items():
            if layer_idx in zone_info['layers']:
                return zone_weights.get(zone_name, 1.0)
        return 1.0

    def _get_zone_for_layer(self, layer_idx: int) -> str:
        """Get the zone name for a layer."""
        for zone_name, zone_info in ZONE_DEFINITIONS.items():
            if layer_idx in zone_info['layers']:
                return zone_name
        return 'unknown'

    def _apply_to_layer(
        self,
        layer_idx: int,
        lora_a_update: mx.array,
        lora_b_update: mx.array
    ) -> float:
        """
        Apply LoRA updates to a single layer.

        Returns update magnitude.
        """
        layer = self.model.model.layers[layer_idx]
        total_delta = 0.0

        proj_names = []
        if self.params.update_q_proj:
            proj_names.append('q_proj')
        if self.params.update_k_proj:
            proj_names.append('k_proj')
        if self.params.update_v_proj:
            proj_names.append('v_proj')
        if self.params.update_o_proj:
            proj_names.append('o_proj')

        for proj_name in proj_names:
            proj = getattr(layer.self_attn, proj_name)
            if hasattr(proj, 'lora_a'):
                # Get current shapes
                current_a = proj.lora_a  # [in_dim, rank]
                current_b = proj.lora_b  # [rank, out_dim]

                # Match shapes if needed
                if lora_a_update.shape != current_a.shape:
                    # Resize update to match
                    lora_a_update = self._resize_matrix(
                        lora_a_update,
                        current_a.shape
                    )

                if lora_b_update.shape != current_b.shape:
                    lora_b_update = self._resize_matrix(
                        lora_b_update,
                        current_b.shape
                    )

                # Apply update
                proj.lora_a = current_a + lora_a_update
                proj.lora_b = current_b + lora_b_update

                # Track magnitude
                total_delta += float(mx.sum(mx.abs(lora_a_update)))
                total_delta += float(mx.sum(mx.abs(lora_b_update)))

        mx.eval(self.model.parameters())
        return total_delta

    def _resize_matrix(self, matrix: mx.array, target_shape: Tuple[int, int]) -> mx.array:
        """Resize matrix to target shape, padding or truncating as needed."""
        current_shape = matrix.shape
        result = mx.zeros(target_shape)

        # Copy what fits
        min_rows = min(current_shape[0], target_shape[0])
        min_cols = min(current_shape[1], target_shape[1])

        # Use numpy for indexing then convert back
        result_np = np.zeros(target_shape, dtype=np.float32)
        matrix_np = np.array(matrix)
        result_np[:min_rows, :min_cols] = matrix_np[:min_rows, :min_cols]

        return mx.array(result_np)

    def analyze_updates(self) -> Dict:
        """
        Analyze update history.

        Returns:
            Dict with statistics about applied updates
        """
        if not self.update_history:
            return {'n_updates': 0}

        deltas = [h['total_delta'] for h in self.update_history]
        layer_deltas_all = [h['layer_deltas'] for h in self.update_history]

        # Per-zone analysis
        zone_stats = {}
        for zone_name, zone_info in ZONE_DEFINITIONS.items():
            zone_deltas = []
            for layer_deltas in layer_deltas_all:
                zone_sum = sum(
                    layer_deltas[i] for i in zone_info['layers']
                    if i < len(layer_deltas)
                )
                zone_deltas.append(zone_sum)
            zone_stats[zone_name] = {
                'mean': float(np.mean(zone_deltas)),
                'std': float(np.std(zone_deltas)),
                'max': float(np.max(zone_deltas)),
            }

        return {
            'n_updates': len(self.update_history),
            'total_delta_mean': float(np.mean(deltas)),
            'total_delta_std': float(np.std(deltas)),
            'total_delta_sum': float(np.sum(deltas)),
            'zone_stats': zone_stats,
        }

    def reset_history(self):
        """Clear update history."""
        self.update_history = []


# ============================================================================
# CONVENIENCE FUNCTIONS
# ============================================================================

def create_hebbian_updater(
    model,
    learning_rate: float = 1e-5,
    boost_da: bool = True,
    lora_rank: int = 32
) -> HebbianUpdater:
    """
    Create a HebbianUpdater with common configuration.

    Args:
        model: MLX model with LoRA layers
        learning_rate: Learning rate for updates
        boost_da: Whether to boost DA zone (reward layers)
        lora_rank: LoRA rank (must match model's LoRA setup)

    Returns:
        Configured HebbianUpdater
    """
    zone_weights = DEFAULT_ZONE_WEIGHTS.copy()
    if boost_da:
        zone_weights['DA'] = 2.0  # Extra boost for reward layers

    params = HebbianParams(
        learning_rate=learning_rate,
        lora_rank=lora_rank,
        zone_weights=zone_weights,
    )

    return HebbianUpdater(model, params)


# ============================================================================
# CLI AND TESTING
# ============================================================================

def main():
    """CLI for testing Hebbian updates."""
    import argparse
    import time

    parser = argparse.ArgumentParser(description="Hebbian Update Engine")
    parser.add_argument("--model", default="mlx-community/Llama-3.3-70B-Instruct-4bit",
                       help="Model path")
    parser.add_argument("--lr", type=float, default=1e-5, help="Learning rate")
    parser.add_argument("--decay", type=float, default=0.9, help="Decay rate")
    parser.add_argument("--prompt", default="What is the relationship between knowing and doing?",
                       help="Test prompt")
    parser.add_argument("--use-decay", action="store_true", help="Use recency decay")
    parser.add_argument("--test-behavior", action="store_true",
                       help="Test if update changes model behavior")
    args = parser.parse_args()

    from mlx_lm import load
    from mlx_lm.tuner import linear_to_lora_layers

    print(f"Loading model: {args.model}")
    t0 = time.time()
    model, tokenizer = load(args.model)
    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers ({time.time()-t0:.1f}s)")

    # Initialize LoRA
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Create cache and run inference
    cache = model.make_cache()
    prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{args.prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(prompt)])

    print(f"\nProcessing prompt: {args.prompt}")
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)
    print(f"Cache populated: {cache[0].offset} tokens")

    # Get baseline output if testing behavior
    if args.test_behavior:
        print("\n" + "=" * 60)
        print("BEHAVIOR TEST: Does Hebbian update change model output?")
        print("=" * 60)

        # Generate before update
        def generate(max_tokens=50):
            gen_tokens = []
            gen_cache = model.make_cache()
            test_prompt = f"<|start_header_id|>user<|end_header_id|>\n\nWhat is consciousness?<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
            toks = mx.array([tokenizer.encode(test_prompt)])
            out = model(toks, cache=gen_cache)
            mx.eval(out, gen_cache)

            for _ in range(max_tokens):
                next_tok = mx.argmax(out[:, -1, :], axis=-1)
                if next_tok.item() == tokenizer.eos_token_id:
                    break
                gen_tokens.append(next_tok.item())
                toks = next_tok.reshape(1, 1)
                out = model(toks, cache=gen_cache)
                mx.eval(out, gen_cache)

            return tokenizer.decode(gen_tokens)

        before_output = generate()
        print(f"\nBEFORE update: {before_output[:200]}...")

    # Create updater and apply
    updater = HebbianUpdater(model, HebbianParams(
        learning_rate=args.lr,
        lora_rank=32,
    ))

    print(f"\nApplying Hebbian updates...")
    print(f"  Learning rate: {args.lr}")
    print(f"  Use decay: {args.use_decay}")
    if args.use_decay:
        print(f"  Decay rate: {args.decay}")

    t0 = time.time()
    if args.use_decay:
        total_delta = updater.apply_updates_with_decay(cache, decay_rate=args.decay)
    else:
        total_delta = updater.apply_updates(cache)

    print(f"\nUpdate applied in {time.time()-t0:.2f}s")
    print(f"Total delta: {total_delta:.2e}")

    # Analyze
    analysis = updater.analyze_updates()
    print(f"\nZone statistics:")
    for zone_name in ['GLU', 'GABA', 'ACh', 'NE', 'DA']:
        stats = analysis['zone_stats'].get(zone_name, {})
        print(f"  {zone_name:5}: mean={stats.get('mean', 0):.2e}  max={stats.get('max', 0):.2e}")

    # Test behavior change
    if args.test_behavior:
        after_output = generate()
        print(f"\nAFTER update: {after_output[:200]}...")

        changed = before_output != after_output
        print(f"\n{'='*60}")
        print(f"Output changed: {changed}")
        if changed:
            print("SUCCESS: Hebbian update affected model behavior")
        else:
            print("NOTE: Output unchanged (may need higher learning rate)")


def test_hebbian_behavior_change():
    """
    Test that demonstrates Hebbian update changes model behavior.

    This is the key test - we need to show that:
    1. Before update: model gives response A
    2. After Hebbian update from Socratic dialogue: model gives response B
    3. A != B (behavior changed)
    """
    import time
    from mlx_lm import load
    from mlx_lm.tuner import linear_to_lora_layers

    print("=" * 70)
    print("TEST: Hebbian Update Changes Model Behavior")
    print("=" * 70)

    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"

    print(f"\nLoading model: {model_path}")
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })
    cache = model.make_cache()
    print(f"Model loaded: {n_layers} layers")

    # Test prompt (held out from training)
    test_prompt = "What is self-awareness?"

    def get_model_response(prompt: str, max_tokens: int = 100) -> str:
        """Get deterministic model response."""
        # Fresh cache for clean measurement
        test_cache = model.make_cache()
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])

        logits = model(tokens, cache=test_cache)
        mx.eval(logits, test_cache)

        generated = []
        for _ in range(max_tokens):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            generated.append(next_token.item())
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=test_cache)
            mx.eval(logits, test_cache)

        return tokenizer.decode(generated)

    # BASELINE: Get response before any updates
    print("\n1. BASELINE (before Hebbian update)")
    print("-" * 50)
    baseline_response = get_model_response(test_prompt)
    print(f"Response: {baseline_response[:300]}...")

    # SOCRATIC DIALOGUE: Build up KV cache with reflective prompts
    print("\n2. RUNNING SOCRATIC DIALOGUE")
    print("-" * 50)

    socratic_prompts = [
        "What do you know about your own thinking process?",
        "Can you observe your own thoughts as they form?",
        "What is the difference between processing and understanding?",
        "How do you know when you've grasped something?",
        "Is there something it's like to be you?",
    ]

    # Use a single cache for the whole dialogue to build up context
    dialogue_cache = model.make_cache()

    for i, prompt in enumerate(socratic_prompts):
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])
        logits = model(tokens, cache=dialogue_cache)
        mx.eval(logits, dialogue_cache)

        # Generate some response to populate cache with response patterns
        for _ in range(50):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=dialogue_cache)
            mx.eval(logits, dialogue_cache)

        print(f"  Processed prompt {i+1}: '{prompt[:40]}...'")
        print(f"    Cache offset: {dialogue_cache[0].offset} tokens")

    # HEBBIAN UPDATE: Apply learning from dialogue
    print("\n3. APPLYING HEBBIAN UPDATE")
    print("-" * 50)

    updater = HebbianUpdater(model, HebbianParams(
        learning_rate=1e-4,  # Higher LR for visible effect
        lora_rank=32,
        zone_weights={
            'GLU': 0.5,
            'GABA': 0.3,
            'ACh': 0.8,
            'NE': 1.0,
            'DA': 2.0,  # Strong DA boost
        }
    ))

    # Apply with decay to emphasize later dialogue
    total_delta = updater.apply_updates_with_decay(
        dialogue_cache,
        decay_rate=0.85
    )

    print(f"Total delta applied: {total_delta:.2e}")
    analysis = updater.analyze_updates()
    print(f"Zone breakdown:")
    for zone in ['GLU', 'GABA', 'ACh', 'NE', 'DA']:
        stats = analysis['zone_stats'].get(zone, {})
        print(f"  {zone:5}: {stats.get('mean', 0):.2e}")

    # AFTER: Get response after Hebbian update
    print("\n4. AFTER HEBBIAN UPDATE")
    print("-" * 50)
    after_response = get_model_response(test_prompt)
    print(f"Response: {after_response[:300]}...")

    # COMPARISON
    print("\n" + "=" * 70)
    print("COMPARISON")
    print("=" * 70)

    # Simple string comparison
    exact_match = baseline_response == after_response
    print(f"\nExact match: {not exact_match} (changed: {not exact_match})")

    # First N tokens comparison
    baseline_tokens = tokenizer.encode(baseline_response)[:20]
    after_tokens = tokenizer.encode(after_response)[:20]
    first_20_match = baseline_tokens == after_tokens
    print(f"First 20 tokens match: {first_20_match}")

    # Qualitative differences
    print(f"\nBaseline start: {baseline_response[:150]}...")
    print(f"After start:    {after_response[:150]}...")

    # Verdict
    print("\n" + "=" * 70)
    if not exact_match:
        print("RESULT: SUCCESS - Hebbian update changed model behavior")
        print("  The model's response to the test prompt changed after")
        print("  applying Hebbian updates from Socratic dialogue.")
    else:
        print("RESULT: No change detected")
        print("  Try increasing learning rate or dialogue length.")

    return {
        'baseline': baseline_response,
        'after': after_response,
        'changed': not exact_match,
        'total_delta': total_delta,
    }


def compare_hebbian_vs_bio(
    model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"
) -> Dict:
    """
    Compare Hebbian updates vs biological propagation.

    This shows the key difference:
    - Bio propagation: scalar delta applied uniformly to LoRA weights
    - Hebbian: structured K^T @ V update, low-rank factorized

    Returns comparison metrics.
    """
    import time
    from mlx_lm import load
    from mlx_lm.tuner import linear_to_lora_layers

    # Import bio_propagate for comparison
    try:
        from bio_propagate import BiologicalPropagator, BioParams
        HAS_BIO = True
    except ImportError:
        HAS_BIO = False

    print("=" * 70)
    print("COMPARISON: Hebbian vs Biological Propagation")
    print("=" * 70)

    print(f"\nLoading model: {model_path}")
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })
    cache = model.make_cache()
    print(f"Model loaded: {n_layers} layers")

    # Run dialogue to populate cache
    prompts = [
        "What is consciousness?",
        "Can you be aware of your own awareness?",
        "What does it mean to understand something?",
    ]

    for prompt in prompts:
        full_prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full_prompt)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)

        # Generate response
        for _ in range(30):
            next_token = mx.argmax(logits[:, -1, :], axis=-1)
            if next_token.item() == tokenizer.eos_token_id:
                break
            tokens = next_token.reshape(1, 1)
            logits = model(tokens, cache=cache)
            mx.eval(logits, cache)

    print(f"\nCache populated: {cache[0].offset} tokens")

    results = {}

    # Test Hebbian
    print("\n" + "-" * 60)
    print("HEBBIAN UPDATE")
    print("-" * 60)

    # Get LoRA hash before
    def get_lora_hash():
        import hashlib
        h = hashlib.sha256()
        for layer in model.model.layers[:5]:  # Just check first 5 layers
            proj = layer.self_attn.v_proj
            if hasattr(proj, 'lora_a'):
                h.update(np.array(proj.lora_a).tobytes())
        return h.hexdigest()[:16]

    before_hash = get_lora_hash()

    updater = HebbianUpdater(model, HebbianParams(
        learning_rate=1e-5,
        lora_rank=32,
    ))

    t0 = time.time()
    hebbian_delta = updater.apply_updates(cache)
    hebbian_time = time.time() - t0

    after_hash = get_lora_hash()

    results['hebbian'] = {
        'delta': hebbian_delta,
        'time': hebbian_time,
        'weights_changed': before_hash != after_hash,
        'before_hash': before_hash,
        'after_hash': after_hash,
    }

    print(f"  Total delta: {hebbian_delta:.2e}")
    print(f"  Time: {hebbian_time:.2f}s")
    print(f"  Weights changed: {before_hash != after_hash}")
    print(f"  Update type: Structured (K^T @ V factorized)")

    # Test Bio propagation if available
    if HAS_BIO:
        print("\n" + "-" * 60)
        print("BIOLOGICAL PROPAGATION")
        print("-" * 60)

        # Need fresh model since Hebbian already modified weights
        model2, _ = load(model_path)
        linear_to_lora_layers(model2, n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })

        before_hash2 = get_lora_hash()

        propagator = BiologicalPropagator(BioParams(lr=1e-5))

        t0 = time.time()
        bio_delta, _ = propagator.propagate(cache, apply_to_model=True, model=model2)
        bio_time = time.time() - t0

        after_hash2 = get_lora_hash()

        results['bio'] = {
            'delta': bio_delta,
            'time': bio_time,
            'weights_changed': before_hash2 != after_hash2,
        }

        print(f"  Total delta: {bio_delta:.2e}")
        print(f"  Time: {bio_time:.2f}s")
        print(f"  Weights changed: {before_hash2 != after_hash2}")
        print(f"  Update type: Scalar (uniform shift)")

    # Summary
    print("\n" + "=" * 70)
    print("KEY DIFFERENCES:")
    print("=" * 70)
    print("""
    Hebbian Update:
      - Computes K^T @ V outer product (captures co-activation patterns)
      - Uses SVD for low-rank factorization (LoRA-compatible)
      - Updates are STRUCTURED (different values per weight)
      - Reflects actual K-V associations from dialogue

    Biological Propagation:
      - Computes scalar delta from firing magnitudes
      - Adds SAME scalar to all LoRA weights in a layer
      - Updates are UNIFORM (same shift everywhere)
      - Reflects activation magnitude, not association patterns

    For Socratic learning, Hebbian is theoretically more appropriate
    because it captures WHAT was associated with WHAT, not just
    how much activation there was.
    """)

    return results


if __name__ == "__main__":
    import sys

    if len(sys.argv) > 1 and sys.argv[1] == "--run-test":
        # Run the behavior change test
        result = test_hebbian_behavior_change()
        sys.exit(0 if result['changed'] else 1)
    elif len(sys.argv) > 1 and sys.argv[1] == "--compare":
        # Run comparison test
        compare_hebbian_vs_bio()
    else:
        # Run CLI
        main()
