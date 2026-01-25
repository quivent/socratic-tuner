#!/usr/bin/env python3
"""
Biological Propagation with Structured Updates

This module combines biological wave propagation (zone gains, connectivity,
firing dynamics) with structured matrix updates (Hebbian K^T @ V).

The insight: biological propagation computes WHERE and HOW MUCH to update.
Hebbian captures WHAT pattern to encode. Combining them:

    structured_update = bio_magnitude * hebbian_direction

This preserves:
- Zone modulation (DA boosted, GABA dampened)
- Connectivity patterns (layer interactions)
- Firing dynamics (activation cascades)

While adding:
- Structure (different values per weight)
- Direction (what actually changed in the cache)

Usage:
    from bio_structured import BioStructuredUpdater, BioStructuredParams

    updater = BioStructuredUpdater(model, BioStructuredParams(
        learning_rate=1e-4,
        zone_gains={'DA': 3.5, 'ACh': 1.25, 'GABA': 0.75}
    ))

    delta = updater.update(cache)
"""

import os
import sys
from dataclasses import dataclass, field
from typing import Optional, Dict, List, Tuple, Any

sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx


# ============================================================================
# ZONE DEFINITIONS
# ============================================================================

ZONE_DEFINITIONS = {
    'GLU': {'layers': range(0, 10), 'description': 'Glutamate - early features'},
    'GABA': {'layers': range(10, 20), 'description': 'GABA - inhibitory'},
    'ACh': {'layers': range(20, 50), 'description': 'Acetylcholine - attention'},
    'NE': {'layers': range(50, 70), 'description': 'Norepinephrine - arousal'},
    'DA': {'layers': range(70, 80), 'description': 'Dopamine - reward/learning'},
}

DEFAULT_ZONE_GAINS = {
    'GLU': 1.0,
    'GABA': 0.75,
    'ACh': 1.25,
    'NE': 1.0,
    'DA': 3.5,  # Strong boost for reward/identity layers
}


def get_zone_for_layer(layer_idx: int) -> str:
    """Get zone name for a layer index."""
    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        if layer_idx in zone_info['layers']:
            return zone_name
    return 'unknown'


def get_zone_gain(layer_idx: int, zone_gains: Dict[str, float]) -> float:
    """Get zone gain for a layer."""
    zone = get_zone_for_layer(layer_idx)
    return zone_gains.get(zone, 1.0)


# ============================================================================
# PARAMETERS
# ============================================================================

@dataclass
class BioStructuredParams:
    """Parameters for biological structured updates."""

    # Learning rate
    learning_rate: float = 1e-4

    # LoRA configuration
    lora_rank: int = 32

    # Zone gains (biological modulation)
    zone_gains: Dict[str, float] = field(default_factory=lambda: DEFAULT_ZONE_GAINS.copy())

    # Normalization
    normalize_hebbian: bool = True
    max_update_norm: float = 0.1

    # Which projections to update
    update_projections: List[str] = field(
        default_factory=lambda: ['v_proj', 'o_proj']
    )

    # Recency weighting (emphasize recent tokens)
    use_decay: bool = True
    decay_rate: float = 0.9

    # Connectivity (biological wave propagation)
    use_connectivity: bool = True
    connectivity_alpha: float = 0.3  # Self-attention weight
    connectivity_beta: float = 0.3   # Skip connections weight
    connectivity_gamma: float = 0.4  # Local connections weight

    # Firing dynamics
    firing_transform: str = "tanh"  # "tanh", "sigmoid", "relu", "linear"
    firing_threshold: float = 0.0


# ============================================================================
# BIOLOGICAL STRUCTURED UPDATER
# ============================================================================

class BioStructuredUpdater:
    """
    Combines biological propagation with structured Hebbian updates.

    The biological machinery determines:
    - WHICH layers to update (zone modulation)
    - HOW MUCH to update (firing magnitude, connectivity)

    The Hebbian machinery determines:
    - WHAT pattern to encode (K^T @ V co-activation)

    Combined: structured_update = bio_magnitude * hebbian_direction
    """

    def __init__(self, model, params: BioStructuredParams = None):
        """
        Initialize the updater.

        Args:
            model: MLX model with LoRA layers
            params: Configuration parameters
        """
        self.model = model
        self.params = params or BioStructuredParams()
        self.n_layers = len(model.model.layers)

        # State tracking
        self.update_history: List[Dict] = []

    def update(self, cache) -> Dict[str, Any]:
        """
        Apply biological-structured update from cache.

        This is the main entry point. It:
        1. Computes biological magnitude per layer (zone-modulated)
        2. Computes Hebbian direction per layer (K^T @ V)
        3. Combines: magnitude * direction
        4. Applies structured update to LoRA

        Args:
            cache: KV cache from model

        Returns:
            Dict with update statistics
        """
        total_delta = 0.0
        layer_deltas = []
        zone_contributions = {z: 0.0 for z in ZONE_DEFINITIONS.keys()}

        for layer_idx in range(self.n_layers):
            lc = cache[layer_idx]

            if lc.offset == 0:
                layer_deltas.append(0.0)
                continue

            # 1. Compute biological magnitude
            bio_magnitude = self._compute_bio_magnitude(cache, layer_idx)

            # 2. Compute Hebbian direction
            hebbian_a, hebbian_b = self._compute_hebbian_direction(lc)

            # 3. Combine: magnitude * direction
            scaled_a = hebbian_a * bio_magnitude
            scaled_b = hebbian_b * bio_magnitude

            # 4. Apply to LoRA
            layer_delta = self._apply_to_layer(layer_idx, scaled_a, scaled_b)

            layer_deltas.append(layer_delta)
            total_delta += layer_delta

            # Track zone contribution
            zone = get_zone_for_layer(layer_idx)
            zone_contributions[zone] += layer_delta

        mx.eval(self.model.parameters())

        result = {
            'total_delta': total_delta,
            'layer_deltas': layer_deltas,
            'zone_contributions': zone_contributions,
            'params': {
                'learning_rate': self.params.learning_rate,
                'zone_gains': self.params.zone_gains,
            }
        }

        self.update_history.append(result)
        return result

    def _compute_bio_magnitude(self, cache, layer_idx: int) -> float:
        """
        Compute biological magnitude for a layer.

        This combines:
        - Firing magnitude (cache activity)
        - Zone gain (biological modulation)
        - Connectivity influence (optional)

        Args:
            cache: Full KV cache
            layer_idx: Which layer

        Returns:
            Scalar magnitude for this layer's update
        """
        lc = cache[layer_idx]

        # Base firing from cache activity
        values = lc.values[0, :, :lc.offset, :]  # [heads, seq, dim]
        v_norm = float(mx.linalg.norm(mx.mean(values, axis=0)))

        # Firing transform
        if self.params.firing_transform == "tanh":
            fire = float(mx.tanh(mx.array(v_norm - self.params.firing_threshold)))
        elif self.params.firing_transform == "sigmoid":
            fire = float(mx.sigmoid(mx.array(v_norm - self.params.firing_threshold)))
        elif self.params.firing_transform == "relu":
            fire = max(0.0, v_norm - self.params.firing_threshold)
        else:  # linear
            fire = v_norm

        # Zone gain
        zone_gain = get_zone_gain(layer_idx, self.params.zone_gains)

        # Connectivity influence (optional)
        if self.params.use_connectivity:
            conn_factor = self._compute_connectivity_factor(cache, layer_idx)
        else:
            conn_factor = 1.0

        # Combine
        magnitude = fire * zone_gain * conn_factor * self.params.learning_rate

        return magnitude

    def _compute_connectivity_factor(self, cache, layer_idx: int) -> float:
        """
        Compute connectivity influence from neighboring layers.

        This implements biological wave propagation:
        - Alpha: self-attention (own activity)
        - Beta: skip connections (distant layers)
        - Gamma: local connections (adjacent layers)

        Args:
            cache: Full KV cache
            layer_idx: Which layer

        Returns:
            Connectivity multiplier
        """
        alpha = self.params.connectivity_alpha
        beta = self.params.connectivity_beta
        gamma = self.params.connectivity_gamma

        # Self activity
        self_activity = float(mx.linalg.norm(
            cache[layer_idx].values[0, :, :cache[layer_idx].offset, :]
        )) if cache[layer_idx].offset > 0 else 0.0

        # Local neighbors (±2 layers)
        local_activity = 0.0
        local_count = 0
        for offset in [-2, -1, 1, 2]:
            neighbor_idx = layer_idx + offset
            if 0 <= neighbor_idx < self.n_layers:
                lc = cache[neighbor_idx]
                if lc.offset > 0:
                    local_activity += float(mx.linalg.norm(lc.values[0, :, :lc.offset, :]))
                    local_count += 1
        if local_count > 0:
            local_activity /= local_count

        # Skip connections (layers at similar relative position in different zones)
        skip_activity = 0.0
        skip_count = 0
        for zone_name, zone_info in ZONE_DEFINITIONS.items():
            zone_layers = list(zone_info['layers'])
            if zone_layers and layer_idx not in zone_layers:
                # Find corresponding position in other zone
                relative_pos = (layer_idx % 10) / 10.0  # Assuming 10 layers per zone roughly
                target_idx = zone_layers[0] + int(relative_pos * len(zone_layers))
                if 0 <= target_idx < self.n_layers:
                    lc = cache[target_idx]
                    if lc.offset > 0:
                        skip_activity += float(mx.linalg.norm(lc.values[0, :, :lc.offset, :]))
                        skip_count += 1
        if skip_count > 0:
            skip_activity /= skip_count

        # Combine with weights
        total = alpha * self_activity + beta * skip_activity + gamma * local_activity

        # Normalize to avoid explosion
        if self_activity > 0:
            factor = total / self_activity
        else:
            factor = 1.0

        return min(max(factor, 0.1), 10.0)  # Clamp to reasonable range

    def _compute_hebbian_direction(
        self,
        lc
    ) -> Tuple[mx.array, mx.array]:
        """
        Compute Hebbian update direction from layer cache.

        Hebbian rule: K^T @ V captures co-activation patterns.
        SVD factorization makes it LoRA-compatible.

        Args:
            lc: Layer cache with keys and values

        Returns:
            (lora_a_direction, lora_b_direction): Normalized update directions
        """
        offset = lc.offset
        if offset == 0:
            return mx.zeros((32, 128)), mx.zeros((32, 128))

        # Get K and V, average across heads
        keys = lc.keys[0, :, :offset, :]      # [heads, seq, dim]
        values = lc.values[0, :, :offset, :]

        k_mean = mx.mean(keys, axis=0)    # [seq, dim]
        v_mean = mx.mean(values, axis=0)

        # Apply recency decay if enabled
        if self.params.use_decay:
            seq_len = offset
            positions = mx.arange(seq_len, dtype=mx.float32)
            weights = mx.power(self.params.decay_rate, (seq_len - 1 - positions))
            weights = weights / mx.sum(weights)
            weights = weights.reshape(-1, 1)

            k_mean = k_mean * weights
            v_mean = v_mean * weights

        # Hebbian: K^T @ V
        hebbian = k_mean.T @ v_mean  # [dim, dim]

        # Normalize
        if self.params.normalize_hebbian:
            norm = mx.linalg.norm(hebbian)
            if norm > 1e-8:
                hebbian = hebbian / norm

        mx.eval(hebbian)

        # SVD factorization for LoRA compatibility
        hebbian_np = np.array(hebbian)

        try:
            U, S, Vt = np.linalg.svd(hebbian_np, full_matrices=False)
            rank = min(self.params.lora_rank, len(S))
            sqrt_S = np.sqrt(S[:rank] + 1e-10)

            # lora_a: [in_dim, rank]
            lora_a = (U[:, :rank] * sqrt_S).astype(np.float32)
            # lora_b: [rank, out_dim]
            lora_b = (sqrt_S.reshape(-1, 1) * Vt[:rank, :]).astype(np.float32)

            # Pad to full rank if needed
            if rank < self.params.lora_rank:
                lora_a = np.pad(lora_a, ((0, 0), (0, self.params.lora_rank - rank)))
                lora_b = np.pad(lora_b, ((0, self.params.lora_rank - rank), (0, 0)))

            return mx.array(lora_a), mx.array(lora_b)

        except np.linalg.LinAlgError:
            # SVD failed, return zeros
            return mx.zeros((128, self.params.lora_rank)), mx.zeros((self.params.lora_rank, 128))

    def _apply_to_layer(
        self,
        layer_idx: int,
        update_a: mx.array,
        update_b: mx.array
    ) -> float:
        """
        Apply structured update to a layer's LoRA weights.

        Args:
            layer_idx: Which layer
            update_a: Update for lora_a
            update_b: Update for lora_b

        Returns:
            Total update magnitude
        """
        layer = self.model.model.layers[layer_idx]
        total_delta = 0.0

        for proj_name in self.params.update_projections:
            proj = getattr(layer.self_attn, proj_name)
            if not hasattr(proj, 'lora_a'):
                continue

            # Get current shapes
            current_a = proj.lora_a  # [rank, in_features] or similar
            current_b = proj.lora_b

            # Resize update to match
            resized_a = self._resize_matrix(update_a, current_a.shape)
            resized_b = self._resize_matrix(update_b, current_b.shape)

            # Clip if needed
            if self.params.max_update_norm > 0:
                a_norm = float(mx.linalg.norm(resized_a))
                b_norm = float(mx.linalg.norm(resized_b))
                if a_norm > self.params.max_update_norm:
                    resized_a = resized_a * (self.params.max_update_norm / a_norm)
                if b_norm > self.params.max_update_norm:
                    resized_b = resized_b * (self.params.max_update_norm / b_norm)

            # Apply
            proj.lora_a = current_a + resized_a
            proj.lora_b = current_b + resized_b

            total_delta += float(mx.sum(mx.abs(resized_a)))
            total_delta += float(mx.sum(mx.abs(resized_b)))

        return total_delta

    def _resize_matrix(self, matrix: mx.array, target_shape: Tuple[int, int]) -> mx.array:
        """Resize matrix to target shape."""
        current_shape = matrix.shape
        if current_shape == target_shape:
            return matrix

        result = mx.zeros(target_shape)
        result_np = np.zeros(target_shape, dtype=np.float32)
        matrix_np = np.array(matrix)

        min_rows = min(current_shape[0], target_shape[0])
        min_cols = min(current_shape[1], target_shape[1])
        result_np[:min_rows, :min_cols] = matrix_np[:min_rows, :min_cols]

        return mx.array(result_np)

    def analyze(self) -> Dict[str, Any]:
        """Analyze update history."""
        if not self.update_history:
            return {'n_updates': 0}

        total_deltas = [h['total_delta'] for h in self.update_history]

        zone_totals = {z: 0.0 for z in ZONE_DEFINITIONS.keys()}
        for h in self.update_history:
            for z, v in h.get('zone_contributions', {}).items():
                zone_totals[z] += v

        return {
            'n_updates': len(self.update_history),
            'total_delta_sum': sum(total_deltas),
            'total_delta_mean': np.mean(total_deltas),
            'zone_totals': zone_totals,
            'da_glu_ratio': zone_totals['DA'] / zone_totals['GLU'] if zone_totals['GLU'] > 0 else 0,
        }


# ============================================================================
# TEST
# ============================================================================

def test_bio_structured():
    """Test biological structured updates."""
    print("=" * 70)
    print("BIOLOGICAL STRUCTURED UPDATER TEST")
    print("=" * 70)

    from mlx_lm import load
    from mlx_lm.tuner import linear_to_lora_layers

    model_path = "mlx-community/Llama-3.3-70B-Instruct-4bit"
    print(f"\nLoading model: {model_path}")
    model, tokenizer = load(model_path)
    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers")

    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Test prompt baseline
    def generate(prompt, max_tokens=50):
        cache = model.make_cache()
        full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full)])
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
        return tokenizer.decode(generated)

    test_prompt = "What is the relationship between knowing and understanding?"

    print(f"\nBEFORE update:")
    print(f"  Prompt: {test_prompt}")
    before = generate(test_prompt)
    print(f"  Response: {before[:150]}...")

    # Run Socratic dialogue
    print("\nRunning Socratic dialogue...")
    cache = model.make_cache()
    dialogue_prompts = [
        "What do you know about yourself?",
        "Can you be uncertain about your own thoughts?",
        "What is the difference between thinking and understanding?",
    ]

    for prompt in dialogue_prompts:
        full = f"<|start_header_id|>user<|end_header_id|>\n\n{prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
        tokens = mx.array([tokenizer.encode(full)])
        logits = model(tokens, cache=cache)
        mx.eval(logits, cache)
        for _ in range(50):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == tokenizer.eos_token_id:
                break
            logits = model(next_tok.reshape(1, 1), cache=cache)
            mx.eval(logits, cache)

    print(f"  Cache offset: {cache[0].offset}")

    # Apply biological structured update
    print("\nApplying BIOLOGICAL STRUCTURED update...")
    updater = BioStructuredUpdater(model, BioStructuredParams(
        learning_rate=1e-3,
        zone_gains={'GLU': 1.0, 'GABA': 0.75, 'ACh': 1.25, 'NE': 1.0, 'DA': 3.5},
        use_decay=True,
        decay_rate=0.9,
    ))

    result = updater.update(cache)
    print(f"  Total delta: {result['total_delta']:.2e}")
    print(f"  Zone contributions:")
    for zone, val in result['zone_contributions'].items():
        print(f"    {zone}: {val:.2e}")

    # Test after
    print(f"\nAFTER update:")
    after = generate(test_prompt)
    print(f"  Response: {after[:150]}...")

    # Compare
    changed = before != after
    print(f"\n{'=' * 70}")
    print(f"OUTPUT CHANGED: {changed}")
    if changed:
        print("SUCCESS: Biological structured update affected model behavior")
    else:
        print("NOTE: Output unchanged, may need higher learning rate")

    # Test math (destructiveness check)
    print(f"\nDESTRUCTIVENESS CHECK:")
    math_resp = generate("What is 15 * 17?")
    math_ok = "255" in math_resp
    print(f"  Math (15*17=255): {'✓ PRESERVED' if math_ok else '✗ DEGRADED'}")

    return {
        'before': before,
        'after': after,
        'changed': changed,
        'delta': result['total_delta'],
        'math_preserved': math_ok,
    }


if __name__ == "__main__":
    results = test_bio_structured()
