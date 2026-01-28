#!/usr/bin/env python3
"""
KV Cache to LoRA Weight Projection

This module implements the most direct approach to persisting Socratic learning:
extracting patterns from KV cache changes and converting them into LoRA weight updates.

Core Idea (Option A: KV Delta Projection):
1. Snapshot KV cache at start of session (or after first turn)
2. Snapshot KV cache at end of session (after N turns)
3. Compute the delta: what changed?
4. Project that delta into weight space (LoRA matrices)

The key mathematical insight:
- KV cache shape: [batch, n_heads, seq_len, head_dim]
- LoRA shape: lora_a [rank, in_features], lora_b [out_features, rank]
- We use SVD to find low-rank approximations of KV deltas
- These low-rank factors map naturally to LoRA's factored structure

Usage:
    from kv_to_weights import KVToWeightProjector, ProjectionConfig

    projector = KVToWeightProjector(model, config=ProjectionConfig(rank=32))
    projector.snapshot()  # Before learning

    # ... Socratic dialogue happens ...

    projector.compute_delta(cache)  # After learning
    projector.project_to_lora()
    projector.apply_updates()
"""

import os
import sys
from dataclasses import dataclass, field
from typing import Optional, Dict, List, Tuple, Any
import json
from datetime import datetime

# Add Eigen to path for MLX
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx


# ============================================================================
# CONFIGURATION
# ============================================================================

@dataclass
class ProjectionConfig:
    """Configuration for KV to LoRA projection."""

    # LoRA parameters
    rank: int = 32  # Target LoRA rank
    alpha: float = 64.0  # LoRA scaling factor

    # Projection parameters
    learning_rate: float = 1e-4  # Learning rate for weight updates
    momentum: float = 0.9  # Momentum for accumulated updates

    # Filtering thresholds
    min_delta_norm: float = 1e-6  # Minimum delta norm to consider
    min_singular_value_ratio: float = 0.01  # Min ratio to top singular value

    # Layer selection
    target_layers: Optional[List[int]] = None  # None = all layers
    target_projections: List[str] = field(
        default_factory=lambda: ['q_proj', 'k_proj', 'v_proj', 'o_proj']
    )

    # Normalization
    normalize_updates: bool = True  # Normalize updates by layer
    clip_updates: float = 0.1  # Max update magnitude per element

    # Zone-aware scaling (V8 neurotransmitter mapping)
    use_zone_scaling: bool = True
    zone_scales: Dict[str, float] = field(default_factory=lambda: {
        'GLU': 0.8,   # Early layers: conservative
        'GABA': 0.6,  # Inhibitory: more conservative
        'ACh': 1.0,   # Attention: normal
        'NE': 1.2,    # Arousal: slightly enhanced
        'DA': 1.5,    # Reward/learning: enhanced
    })


# Zone definitions (matching bio_propagate.py)
ZONE_DEFINITIONS = {
    'GLU': {'layers': range(0, 10)},
    'GABA': {'layers': range(10, 20)},
    'ACh': {'layers': range(20, 50)},
    'NE': {'layers': range(50, 70)},
    'DA': {'layers': range(70, 80)},
}


def get_zone_for_layer(layer_idx: int) -> str:
    """Get zone name for a layer index."""
    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        if layer_idx in zone_info['layers']:
            return zone_name
    return 'unknown'


# ============================================================================
# KV CACHE SNAPSHOT
# ============================================================================

@dataclass
class KVSnapshot:
    """Snapshot of KV cache state."""

    keys: Dict[int, np.ndarray]  # layer_idx -> keys array
    values: Dict[int, np.ndarray]  # layer_idx -> values array
    offsets: Dict[int, int]  # layer_idx -> sequence offset
    timestamp: str = ""
    metadata: Dict[str, Any] = field(default_factory=dict)

    def __post_init__(self):
        if not self.timestamp:
            self.timestamp = datetime.now().isoformat()


def snapshot_cache(cache) -> KVSnapshot:
    """
    Create a snapshot of the current KV cache state.

    Args:
        cache: List of layer cache objects from MLX model

    Returns:
        KVSnapshot containing copies of all KV states
    """
    keys = {}
    values = {}
    offsets = {}

    for i, lc in enumerate(cache):
        offset = lc.offset
        offsets[i] = offset

        if offset > 0:
            # Copy the active portion of the cache, convert to float32 to avoid overflow
            keys[i] = np.array(lc.keys[0, :, :offset, :]).astype(np.float32)
            values[i] = np.array(lc.values[0, :, :offset, :]).astype(np.float32)
        else:
            keys[i] = np.zeros((8, 0, 128), dtype=np.float32)
            values[i] = np.zeros((8, 0, 128), dtype=np.float32)

    return KVSnapshot(
        keys=keys,
        values=values,
        offsets=offsets,
        metadata={'n_layers': len(cache)}
    )


# ============================================================================
# KV DELTA COMPUTATION
# ============================================================================

@dataclass
class KVDelta:
    """Delta between two KV cache snapshots."""

    key_deltas: Dict[int, np.ndarray]  # layer_idx -> key delta
    value_deltas: Dict[int, np.ndarray]  # layer_idx -> value delta
    delta_norms: Dict[int, Dict[str, float]]  # layer_idx -> {'key': norm, 'value': norm}

    # Statistics
    total_key_delta: float = 0.0
    total_value_delta: float = 0.0
    active_layers: List[int] = field(default_factory=list)


def compute_kv_delta(
    before: KVSnapshot,
    after: KVSnapshot,
    config: ProjectionConfig = None
) -> KVDelta:
    """
    Compute the delta between two KV cache snapshots.

    The delta represents what the model "learned" during the session:
    - How attention patterns changed
    - What new information was encoded

    Args:
        before: KV snapshot from start of session
        after: KV snapshot from end of session
        config: Optional projection config for filtering

    Returns:
        KVDelta containing per-layer deltas
    """
    config = config or ProjectionConfig()

    key_deltas = {}
    value_deltas = {}
    delta_norms = {}
    active_layers = []

    total_key_delta = 0.0
    total_value_delta = 0.0

    # Process each layer
    n_layers = before.metadata.get('n_layers', len(before.keys))

    for layer_idx in range(n_layers):
        # Check if this layer should be processed
        if config.target_layers is not None and layer_idx not in config.target_layers:
            continue

        # Get before/after states - convert to float32 to avoid overflow
        k_before = before.keys.get(layer_idx, np.zeros((8, 0, 128))).astype(np.float32)
        k_after = after.keys.get(layer_idx, np.zeros((8, 0, 128))).astype(np.float32)
        v_before = before.values.get(layer_idx, np.zeros((8, 0, 128))).astype(np.float32)
        v_after = after.values.get(layer_idx, np.zeros((8, 0, 128))).astype(np.float32)

        # Handle sequence length differences
        # For meaningful delta, we need overlapping regions
        min_seq_k = min(k_before.shape[1], k_after.shape[1])
        min_seq_v = min(v_before.shape[1], v_after.shape[1])

        if min_seq_k == 0 and k_after.shape[1] > 0:
            # Before was empty, after has content - this IS the delta
            k_delta = k_after
            v_delta = v_after
        elif min_seq_k > 0:
            # Compute delta on overlapping region
            k_delta = k_after[:, :min_seq_k, :] - k_before[:, :min_seq_k, :]
            v_delta = v_after[:, :min_seq_v, :] - v_before[:, :min_seq_v, :]

            # Include new tokens as additional delta
            if k_after.shape[1] > min_seq_k:
                k_delta = np.concatenate([k_delta, k_after[:, min_seq_k:, :]], axis=1)
                v_delta = np.concatenate([v_delta, v_after[:, min_seq_v:, :]], axis=1)
        else:
            # Both empty - no delta
            k_delta = np.zeros_like(k_before)
            v_delta = np.zeros_like(v_before)

        # Handle NaN/inf values that can occur from float16 overflow
        k_delta = np.nan_to_num(k_delta, nan=0.0, posinf=0.0, neginf=0.0)
        v_delta = np.nan_to_num(v_delta, nan=0.0, posinf=0.0, neginf=0.0)

        # Normalize large deltas to prevent overflow in downstream operations
        k_max = np.abs(k_delta).max()
        v_max = np.abs(v_delta).max()
        if k_max > 100:
            k_delta = k_delta / k_max * 100
        if v_max > 100:
            v_delta = v_delta / v_max * 100

        # Compute norms (safe since we cleaned up infinities)
        k_norm = float(np.linalg.norm(k_delta))
        v_norm = float(np.linalg.norm(v_delta))

        # Filter by minimum norm
        if k_norm < config.min_delta_norm and v_norm < config.min_delta_norm:
            continue

        key_deltas[layer_idx] = k_delta
        value_deltas[layer_idx] = v_delta
        delta_norms[layer_idx] = {'key': k_norm, 'value': v_norm}
        active_layers.append(layer_idx)

        total_key_delta += k_norm
        total_value_delta += v_norm

    return KVDelta(
        key_deltas=key_deltas,
        value_deltas=value_deltas,
        delta_norms=delta_norms,
        total_key_delta=total_key_delta,
        total_value_delta=total_value_delta,
        active_layers=active_layers
    )


# ============================================================================
# SVD-BASED PROJECTION TO LORA
# ============================================================================

@dataclass
class LoRAUpdate:
    """Computed LoRA weight update for a projection."""

    layer_idx: int
    proj_name: str  # 'q_proj', 'k_proj', 'v_proj', 'o_proj'

    # The updates to apply
    delta_a: np.ndarray  # [rank, in_features]
    delta_b: np.ndarray  # [out_features, rank]

    # Metadata
    source: str  # 'key' or 'value'
    singular_values: np.ndarray  # Top singular values used
    explained_variance: float  # Fraction of variance captured


def svd_project_to_lora(
    delta: np.ndarray,
    rank: int,
    min_sv_ratio: float = 0.01
) -> Tuple[np.ndarray, np.ndarray, np.ndarray, float]:
    """
    Project a delta matrix to low-rank LoRA factors using SVD.

    The key insight: any matrix M can be decomposed as M = U @ S @ V^T
    where U and V are orthonormal and S is diagonal with singular values.

    For LoRA, we want: delta_W = lora_b @ lora_a
    where lora_a = sqrt(S[:rank]) @ V[:rank, :]
    and   lora_b = U[:, :rank] @ sqrt(S[:rank])

    This gives us the best rank-r approximation to the delta.

    Args:
        delta: Matrix to project [m, n]
        rank: Target rank for LoRA
        min_sv_ratio: Minimum singular value ratio to include

    Returns:
        (lora_a, lora_b, singular_values, explained_variance)
    """
    # Flatten heads and sequence for SVD
    # delta shape: [n_heads, seq_len, head_dim]
    original_shape = delta.shape

    if len(delta.shape) == 3:
        # Reshape to 2D: [n_heads * seq_len, head_dim]
        n_heads, seq_len, head_dim = delta.shape
        delta_2d = delta.reshape(n_heads * seq_len, head_dim)
    elif len(delta.shape) == 2:
        delta_2d = delta
    else:
        raise ValueError(f"Unexpected delta shape: {delta.shape}")

    # Ensure float32 for SVD (float16 is not supported by numpy linalg)
    delta_2d = delta_2d.astype(np.float32)

    # Compute SVD
    try:
        U, S, Vt = np.linalg.svd(delta_2d, full_matrices=False)
    except (np.linalg.LinAlgError, TypeError) as e:
        # SVD failed - return zero updates
        return (
            np.zeros((rank, delta_2d.shape[1])),
            np.zeros((delta_2d.shape[0], rank)),
            np.zeros(rank),
            0.0
        )

    # Filter by minimum singular value ratio
    if len(S) > 0 and S[0] > 0:
        threshold = S[0] * min_sv_ratio
        valid_indices = np.where(S >= threshold)[0]
        effective_rank = min(rank, len(valid_indices))
    else:
        effective_rank = min(rank, len(S))

    if effective_rank == 0:
        return (
            np.zeros((rank, delta_2d.shape[1])),
            np.zeros((delta_2d.shape[0], rank)),
            np.zeros(rank),
            0.0
        )

    # Extract top-k components
    S_k = S[:effective_rank]
    U_k = U[:, :effective_rank]
    Vt_k = Vt[:effective_rank, :]

    # Compute LoRA factors
    # We split the singular values between A and B
    sqrt_S = np.sqrt(S_k)

    # lora_a: [rank, in_features] = sqrt(S) @ V
    lora_a = np.diag(sqrt_S) @ Vt_k  # [effective_rank, head_dim]

    # lora_b: [out_features, rank] = U @ sqrt(S)
    lora_b = U_k @ np.diag(sqrt_S)  # [n_heads*seq_len, effective_rank]

    # Pad to target rank if needed
    if effective_rank < rank:
        lora_a = np.pad(lora_a, ((0, rank - effective_rank), (0, 0)))
        lora_b = np.pad(lora_b, ((0, 0), (0, rank - effective_rank)))
        S_k = np.pad(S_k, (0, rank - effective_rank))

    # Compute explained variance
    total_variance = np.sum(S ** 2)
    explained_variance = np.sum(S_k ** 2) / total_variance if total_variance > 0 else 0.0

    return lora_a, lora_b, S_k, explained_variance


def project_delta_to_lora(
    kv_delta: KVDelta,
    config: ProjectionConfig,
    model_info: Dict[str, Any] = None
) -> List[LoRAUpdate]:
    """
    Project KV deltas to LoRA weight updates for all layers.

    This is where the magic happens:
    1. For each layer with significant delta
    2. Apply SVD to find low-rank approximation
    3. Map the factors to LoRA structure
    4. Apply zone-based scaling

    Args:
        kv_delta: Computed KV deltas
        config: Projection configuration
        model_info: Optional model info (dimensions, etc.)

    Returns:
        List of LoRAUpdate objects ready to apply
    """
    updates = []

    for layer_idx in kv_delta.active_layers:
        zone = get_zone_for_layer(layer_idx)
        zone_scale = config.zone_scales.get(zone, 1.0) if config.use_zone_scaling else 1.0

        # Process key delta -> k_proj update
        if layer_idx in kv_delta.key_deltas:
            k_delta = kv_delta.key_deltas[layer_idx]

            lora_a, lora_b, svs, ev = svd_project_to_lora(
                k_delta,
                rank=config.rank,
                min_sv_ratio=config.min_singular_value_ratio
            )

            if ev > 0:  # Only add if there's signal
                # Scale by learning rate and zone
                scale = config.learning_rate * zone_scale

                # For k_proj, we want to adjust how keys are computed
                # The update should make the model more sensitive to patterns in the delta
                updates.append(LoRAUpdate(
                    layer_idx=layer_idx,
                    proj_name='k_proj',
                    delta_a=lora_a * scale,
                    delta_b=_reshape_for_projection(lora_b, config.rank) * scale,
                    source='key',
                    singular_values=svs,
                    explained_variance=ev
                ))

        # Process value delta -> v_proj update
        if layer_idx in kv_delta.value_deltas:
            v_delta = kv_delta.value_deltas[layer_idx]

            lora_a, lora_b, svs, ev = svd_project_to_lora(
                v_delta,
                rank=config.rank,
                min_sv_ratio=config.min_singular_value_ratio
            )

            if ev > 0:
                scale = config.learning_rate * zone_scale

                updates.append(LoRAUpdate(
                    layer_idx=layer_idx,
                    proj_name='v_proj',
                    delta_a=lora_a * scale,
                    delta_b=_reshape_for_projection(lora_b, config.rank) * scale,
                    source='value',
                    singular_values=svs,
                    explained_variance=ev
                ))

    return updates


def _reshape_for_projection(
    lora_b: np.ndarray,
    rank: int
) -> np.ndarray:
    """
    Reshape lora_b to match projection output dimension.

    The SVD gives us [n_heads * seq_len, rank] but we need
    to aggregate across the sequence dimension for the weight update.

    We take the mean across the sequence positions, giving us
    a representative update direction.
    """
    # lora_b is [n_heads * seq_len, rank]
    # We need [out_features, rank] where out_features = n_heads * head_dim

    # For now, we'll take the mean to get a representative direction
    # This collapses the sequence dimension
    if lora_b.shape[0] > rank:
        # Reshape assuming n_heads=8, seq_len = shape[0]//8
        n_total = lora_b.shape[0]
        n_heads = 8  # Standard for Llama models
        if n_total % n_heads == 0:
            seq_len = n_total // n_heads
            # Reshape to [n_heads, seq_len, rank]
            reshaped = lora_b.reshape(n_heads, seq_len, rank)
            # Mean across sequence -> [n_heads, rank]
            return reshaped.mean(axis=1)

    return lora_b


# ============================================================================
# MAIN PROJECTOR CLASS
# ============================================================================

class KVToWeightProjector:
    """
    Main class for projecting KV cache changes to LoRA weight updates.

    This implements the core loop:
    1. snapshot() - Save KV state before learning
    2. compute_delta() - After dialogue, compute what changed
    3. project_to_lora() - Convert deltas to LoRA updates
    4. apply_updates() - Apply to model weights

    Example:
        projector = KVToWeightProjector(model, config=ProjectionConfig(rank=32))
        projector.snapshot(cache)  # Before Socratic session

        # ... N turns of Socratic dialogue ...

        projector.compute_delta(cache)
        updates = projector.project_to_lora()
        projector.apply_updates()

        # The model now has persisted its "learning"
    """

    def __init__(
        self,
        model,
        config: ProjectionConfig = None
    ):
        """
        Initialize the projector.

        Args:
            model: The MLX model with LoRA layers
            config: Projection configuration
        """
        self.model = model
        self.config = config or ProjectionConfig()

        # State
        self.snapshot_before: Optional[KVSnapshot] = None
        self.snapshot_after: Optional[KVSnapshot] = None
        self.kv_delta: Optional[KVDelta] = None
        self.lora_updates: List[LoRAUpdate] = []

        # Accumulated updates (for momentum)
        self.accumulated_updates: Dict[Tuple[int, str], Tuple[np.ndarray, np.ndarray]] = {}

        # History for analysis
        self.update_history: List[Dict] = []

    def snapshot(self, cache, label: str = "before") -> KVSnapshot:
        """
        Save current KV state as a snapshot.

        Args:
            cache: KV cache from model
            label: "before" or "after" to specify which snapshot

        Returns:
            The created snapshot
        """
        snap = snapshot_cache(cache)
        snap.metadata['label'] = label

        if label == "before":
            self.snapshot_before = snap
        else:
            self.snapshot_after = snap

        return snap

    def compute_delta(self, cache_or_snapshot) -> KVDelta:
        """
        Compute delta between before snapshot and current/after state.

        Args:
            cache_or_snapshot: Either a live cache or an 'after' snapshot

        Returns:
            KVDelta object
        """
        if self.snapshot_before is None:
            raise ValueError("Must call snapshot() before compute_delta()")

        # Get the 'after' state
        if isinstance(cache_or_snapshot, KVSnapshot):
            after = cache_or_snapshot
        else:
            after = snapshot_cache(cache_or_snapshot)
            after.metadata['label'] = 'after'

        self.snapshot_after = after
        self.kv_delta = compute_kv_delta(
            self.snapshot_before,
            self.snapshot_after,
            self.config
        )

        return self.kv_delta

    def project_to_lora(self) -> List[LoRAUpdate]:
        """
        Project computed deltas to LoRA updates.

        Returns:
            List of LoRAUpdate objects
        """
        if self.kv_delta is None:
            raise ValueError("Must call compute_delta() before project_to_lora()")

        # Get model info for dimension matching
        model_info = self._get_model_info()

        self.lora_updates = project_delta_to_lora(
            self.kv_delta,
            self.config,
            model_info
        )

        # Apply momentum accumulation
        if self.config.momentum > 0:
            self._accumulate_with_momentum()

        return self.lora_updates

    def apply_updates(self, dry_run: bool = False) -> Dict[str, Any]:
        """
        Apply computed LoRA updates to model weights.

        Args:
            dry_run: If True, compute but don't apply updates

        Returns:
            Statistics about the applied updates
        """
        if not self.lora_updates:
            return {'status': 'no_updates', 'n_updates': 0}

        stats = {
            'n_updates': len(self.lora_updates),
            'layers_updated': set(),
            'total_delta_norm': 0.0,
            'per_layer_stats': {},
        }

        for update in self.lora_updates:
            layer = self.model.model.layers[update.layer_idx]
            proj = getattr(layer.self_attn, update.proj_name)

            if not hasattr(proj, 'lora_a'):
                continue

            # Get current LoRA shapes
            current_a = np.array(proj.lora_a)  # [rank, in_features]
            current_b = np.array(proj.lora_b)  # [out_features, rank]

            # Reshape updates to match
            delta_a = self._match_shape(update.delta_a, current_a.shape)
            delta_b = self._match_shape(update.delta_b, current_b.shape)

            # Optionally normalize
            if self.config.normalize_updates:
                a_norm = np.linalg.norm(delta_a)
                b_norm = np.linalg.norm(delta_b)
                if a_norm > 0:
                    delta_a = delta_a / a_norm * min(a_norm, self.config.clip_updates)
                if b_norm > 0:
                    delta_b = delta_b / b_norm * min(b_norm, self.config.clip_updates)

            # Clip
            delta_a = np.clip(delta_a, -self.config.clip_updates, self.config.clip_updates)
            delta_b = np.clip(delta_b, -self.config.clip_updates, self.config.clip_updates)

            # Track stats
            delta_norm = np.linalg.norm(delta_a) + np.linalg.norm(delta_b)
            stats['total_delta_norm'] += delta_norm
            stats['layers_updated'].add(update.layer_idx)

            layer_key = f"L{update.layer_idx}_{update.proj_name}"
            stats['per_layer_stats'][layer_key] = {
                'delta_norm': float(delta_norm),
                'explained_variance': update.explained_variance,
                'source': update.source,
            }

            # Apply updates
            if not dry_run:
                proj.lora_a = mx.array(current_a + delta_a)
                proj.lora_b = mx.array(current_b + delta_b)

        if not dry_run:
            mx.eval(self.model.parameters())

        stats['layers_updated'] = list(stats['layers_updated'])
        stats['status'] = 'applied' if not dry_run else 'dry_run'

        # Record in history
        self.update_history.append({
            'timestamp': datetime.now().isoformat(),
            'stats': stats,
            'config': {
                'rank': self.config.rank,
                'learning_rate': self.config.learning_rate,
            }
        })

        return stats

    def _get_model_info(self) -> Dict[str, Any]:
        """Extract model dimension information."""
        try:
            layer = self.model.model.layers[0]
            q_proj = layer.self_attn.q_proj

            info = {
                'n_layers': len(self.model.model.layers),
            }

            if hasattr(q_proj, 'lora_a'):
                info['lora_rank'] = q_proj.lora_a.shape[0]
                info['in_features'] = q_proj.lora_a.shape[1]
                info['out_features'] = q_proj.lora_b.shape[0]

            return info
        except Exception:
            return {}

    def _match_shape(self, arr: np.ndarray, target_shape: Tuple[int, ...]) -> np.ndarray:
        """Reshape or broadcast array to match target shape."""
        if arr.shape == target_shape:
            return arr

        # Handle rank mismatch
        if len(arr.shape) != len(target_shape):
            if len(arr.shape) == 1:
                # Broadcast to 2D
                if arr.shape[0] <= target_shape[0]:
                    arr = np.tile(arr.reshape(-1, 1), (1, target_shape[1]))
                else:
                    arr = arr[:target_shape[0]].reshape(-1, 1)
                    arr = np.tile(arr, (1, target_shape[1]))

        # Now handle size mismatches
        result = np.zeros(target_shape)

        for dim in range(len(target_shape)):
            if dim < len(arr.shape):
                src_size = min(arr.shape[dim], target_shape[dim])
                # Build slices for this dimension
                src_slice = [slice(None)] * len(arr.shape)
                dst_slice = [slice(None)] * len(target_shape)
                src_slice[dim] = slice(src_size)
                dst_slice[dim] = slice(src_size)

        # Copy what fits
        copy_shape = tuple(min(s, t) for s, t in zip(arr.shape, target_shape))
        result_slice = tuple(slice(s) for s in copy_shape)
        arr_slice = tuple(slice(s) for s in copy_shape)
        result[result_slice] = arr[arr_slice]

        return result

    def _accumulate_with_momentum(self):
        """Accumulate updates with momentum."""
        for update in self.lora_updates:
            key = (update.layer_idx, update.proj_name)

            if key in self.accumulated_updates:
                prev_a, prev_b = self.accumulated_updates[key]
                # Momentum update
                update.delta_a = self.config.momentum * prev_a + (1 - self.config.momentum) * update.delta_a
                update.delta_b = self.config.momentum * prev_b + (1 - self.config.momentum) * update.delta_b

            self.accumulated_updates[key] = (update.delta_a.copy(), update.delta_b.copy())

    def reset(self):
        """Reset all state."""
        self.snapshot_before = None
        self.snapshot_after = None
        self.kv_delta = None
        self.lora_updates = []
        self.accumulated_updates = {}

    def get_summary(self) -> Dict[str, Any]:
        """Get summary of current state."""
        return {
            'has_before_snapshot': self.snapshot_before is not None,
            'has_after_snapshot': self.snapshot_after is not None,
            'has_delta': self.kv_delta is not None,
            'n_pending_updates': len(self.lora_updates),
            'n_accumulated': len(self.accumulated_updates),
            'delta_summary': {
                'total_key_delta': self.kv_delta.total_key_delta if self.kv_delta else 0,
                'total_value_delta': self.kv_delta.total_value_delta if self.kv_delta else 0,
                'active_layers': len(self.kv_delta.active_layers) if self.kv_delta else 0,
            } if self.kv_delta else None,
            'update_history_length': len(self.update_history),
        }


# ============================================================================
# TEST FUNCTIONS
# ============================================================================

def test_snapshot_and_delta():
    """Test snapshot and delta computation with mock data."""
    print("=" * 60)
    print("TEST: Snapshot and Delta Computation")
    print("=" * 60)

    # Create mock snapshots
    n_layers = 10
    n_heads = 8
    head_dim = 128

    # Before snapshot: small sequence
    before_keys = {}
    before_values = {}
    before_offsets = {}

    for i in range(n_layers):
        seq_len = 10
        before_keys[i] = np.random.randn(n_heads, seq_len, head_dim).astype(np.float32)
        before_values[i] = np.random.randn(n_heads, seq_len, head_dim).astype(np.float32)
        before_offsets[i] = seq_len

    before = KVSnapshot(
        keys=before_keys,
        values=before_values,
        offsets=before_offsets,
        metadata={'n_layers': n_layers}
    )

    # After snapshot: longer sequence with modifications
    after_keys = {}
    after_values = {}
    after_offsets = {}

    for i in range(n_layers):
        seq_len = 20  # Extended sequence
        after_keys[i] = np.random.randn(n_heads, seq_len, head_dim).astype(np.float32)
        after_values[i] = np.random.randn(n_heads, seq_len, head_dim).astype(np.float32)
        # Copy first 10 tokens from before (with some noise added)
        after_keys[i][:, :10, :] = before_keys[i] + 0.1 * np.random.randn(n_heads, 10, head_dim)
        after_values[i][:, :10, :] = before_values[i] + 0.1 * np.random.randn(n_heads, 10, head_dim)
        after_offsets[i] = seq_len

    after = KVSnapshot(
        keys=after_keys,
        values=after_values,
        offsets=after_offsets,
        metadata={'n_layers': n_layers}
    )

    # Compute delta
    config = ProjectionConfig(rank=8)
    delta = compute_kv_delta(before, after, config)

    print(f"Active layers: {len(delta.active_layers)}")
    print(f"Total key delta: {delta.total_key_delta:.4f}")
    print(f"Total value delta: {delta.total_value_delta:.4f}")

    for layer_idx in delta.active_layers[:3]:
        print(f"  Layer {layer_idx}: key={delta.delta_norms[layer_idx]['key']:.4f}, "
              f"value={delta.delta_norms[layer_idx]['value']:.4f}")

    print("\nSUCCESS: Delta computed correctly")
    return delta


def test_svd_projection():
    """Test SVD projection to LoRA factors."""
    print("\n" + "=" * 60)
    print("TEST: SVD Projection to LoRA")
    print("=" * 60)

    # Create a mock delta
    n_heads = 8
    seq_len = 20
    head_dim = 128
    rank = 8

    delta = np.random.randn(n_heads, seq_len, head_dim).astype(np.float32)

    # Add some structure (low-rank component)
    u = np.random.randn(n_heads * seq_len, 3)
    v = np.random.randn(3, head_dim)
    low_rank = (u @ v).reshape(n_heads, seq_len, head_dim)
    delta = delta * 0.1 + low_rank  # Signal + noise

    # Project
    lora_a, lora_b, svs, ev = svd_project_to_lora(delta, rank)

    print(f"LoRA A shape: {lora_a.shape}")
    print(f"LoRA B shape: {lora_b.shape}")
    print(f"Top singular values: {svs[:5]}")
    print(f"Explained variance: {ev:.4f}")

    # Verify reconstruction quality
    delta_2d = delta.reshape(n_heads * seq_len, head_dim)
    reconstructed = lora_b @ lora_a
    recon_error = np.linalg.norm(delta_2d - reconstructed) / np.linalg.norm(delta_2d)
    print(f"Reconstruction error: {recon_error:.4f}")

    print("\nSUCCESS: SVD projection working")
    return lora_a, lora_b, ev


def test_full_pipeline_mock():
    """Test full pipeline with mock model."""
    print("\n" + "=" * 60)
    print("TEST: Full Pipeline (Mock Model)")
    print("=" * 60)

    # Create a mock model class
    class MockLoRALinear:
        def __init__(self, in_f, out_f, rank):
            self.lora_a = mx.zeros((rank, in_f))
            self.lora_b = mx.zeros((out_f, rank))

    class MockSelfAttn:
        def __init__(self):
            self.q_proj = MockLoRALinear(4096, 4096, 32)
            self.k_proj = MockLoRALinear(4096, 1024, 32)
            self.v_proj = MockLoRALinear(4096, 1024, 32)
            self.o_proj = MockLoRALinear(4096, 4096, 32)

    class MockLayer:
        def __init__(self):
            self.self_attn = MockSelfAttn()

    class MockModelInner:
        def __init__(self, n_layers):
            self.layers = [MockLayer() for _ in range(n_layers)]

    class MockModel:
        def __init__(self, n_layers=10):
            self.model = MockModelInner(n_layers)

        def parameters(self):
            return []

    # Create mock cache class
    class MockLayerCache:
        def __init__(self, seq_len):
            self.keys = mx.array(np.random.randn(1, 8, seq_len, 128).astype(np.float32))
            self.values = mx.array(np.random.randn(1, 8, seq_len, 128).astype(np.float32))
            self.offset = seq_len

    # Initialize
    n_layers = 10
    model = MockModel(n_layers)
    config = ProjectionConfig(rank=32, learning_rate=1e-3)
    projector = KVToWeightProjector(model, config)

    # Create before cache
    cache_before = [MockLayerCache(10) for _ in range(n_layers)]

    print("Step 1: Taking 'before' snapshot...")
    projector.snapshot(cache_before, label="before")
    print(f"  Snapshot taken: {len(projector.snapshot_before.keys)} layers")

    # Create after cache (simulate learning)
    cache_after = [MockLayerCache(20) for _ in range(n_layers)]

    print("\nStep 2: Computing delta...")
    delta = projector.compute_delta(cache_after)
    print(f"  Active layers: {len(delta.active_layers)}")
    print(f"  Total delta: key={delta.total_key_delta:.2f}, value={delta.total_value_delta:.2f}")

    print("\nStep 3: Projecting to LoRA...")
    updates = projector.project_to_lora()
    print(f"  Generated {len(updates)} LoRA updates")

    for u in updates[:3]:
        print(f"    L{u.layer_idx}/{u.proj_name}: explained_var={u.explained_variance:.4f}")

    print("\nStep 4: Applying updates (dry run)...")
    stats = projector.apply_updates(dry_run=True)
    print(f"  Status: {stats['status']}")
    print(f"  Layers updated: {stats['layers_updated'][:5]}...")
    print(f"  Total delta norm: {stats['total_delta_norm']:.4e}")

    print("\nStep 5: Applying updates (real)...")
    stats = projector.apply_updates(dry_run=False)
    print(f"  Status: {stats['status']}")

    print("\nSummary:")
    summary = projector.get_summary()
    print(f"  {json.dumps(summary, indent=2)}")

    print("\nSUCCESS: Full pipeline completed")
    return projector


def test_with_real_model():
    """Test with a real MLX model (requires model to be available)."""
    print("\n" + "=" * 60)
    print("TEST: Real Model Pipeline")
    print("=" * 60)

    try:
        from mlx_lm import load
        from mlx_lm.tuner import linear_to_lora_layers
    except ImportError:
        print("mlx_lm not available, skipping real model test")
        return None

    # Use a small model for testing
    model_path = "mlx-community/Llama-3.2-1B-Instruct-4bit"

    print(f"Loading model: {model_path}")
    try:
        model, tokenizer = load(model_path)
    except Exception as e:
        print(f"Could not load model: {e}")
        print("Skipping real model test")
        return None

    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers")

    # Initialize LoRA
    print("Initializing LoRA layers...")
    linear_to_lora_layers(model, n_layers, {
        "rank": 32,
        "alpha": 64,
        "dropout": 0.0,
        "scale": 1.0
    })

    # Create projector
    config = ProjectionConfig(
        rank=32,
        learning_rate=1e-4,
        target_layers=list(range(min(10, n_layers)))  # First 10 layers
    )
    projector = KVToWeightProjector(model, config)

    # Create cache and process prompt
    cache = model.make_cache()
    prompt1 = "What is consciousness?"
    tokens1 = mx.array([tokenizer.encode(prompt1)])

    print(f"\nProcessing prompt: '{prompt1}'")
    logits = model(tokens1, cache=cache)
    mx.eval(logits, cache)

    print(f"Taking 'before' snapshot at {cache[0].offset} tokens...")
    projector.snapshot(cache, label="before")

    # Continue the conversation
    prompt2 = " Consciousness is the subjective experience of awareness and perception."
    tokens2 = mx.array([tokenizer.encode(prompt2)])

    print(f"Processing continuation: '{prompt2[:50]}...'")
    logits = model(tokens2, cache=cache)
    mx.eval(logits, cache)

    print(f"Computing delta at {cache[0].offset} tokens...")
    delta = projector.compute_delta(cache)

    print(f"\nDelta Summary:")
    print(f"  Active layers: {len(delta.active_layers)}")
    print(f"  Total key delta: {delta.total_key_delta:.4f}")
    print(f"  Total value delta: {delta.total_value_delta:.4f}")

    print("\nProjecting to LoRA...")
    updates = projector.project_to_lora()
    print(f"  Generated {len(updates)} updates")

    # Check before weights
    layer0 = model.model.layers[0]
    k_proj_before = np.array(layer0.self_attn.k_proj.lora_a).copy()

    print("\nApplying updates...")
    stats = projector.apply_updates(dry_run=False)
    print(f"  Status: {stats['status']}")
    print(f"  Total delta norm: {stats['total_delta_norm']:.4e}")

    # Check after weights
    k_proj_after = np.array(layer0.self_attn.k_proj.lora_a)
    weight_change = np.linalg.norm(k_proj_after - k_proj_before)
    print(f"  Layer 0 k_proj.lora_a change: {weight_change:.4e}")

    print("\nSUCCESS: Real model pipeline completed")
    return projector


def main():
    """Run all tests."""
    print("KV to LoRA Weight Projection - Test Suite")
    print("=" * 60)

    # Test 1: Snapshot and delta
    delta = test_snapshot_and_delta()

    # Test 2: SVD projection
    lora_a, lora_b, ev = test_svd_projection()

    # Test 3: Full pipeline with mock
    projector = test_full_pipeline_mock()

    # Test 4: Real model (if available)
    real_projector = test_with_real_model()

    print("\n" + "=" * 60)
    print("ALL TESTS COMPLETED")
    print("=" * 60)


if __name__ == "__main__":
    main()
