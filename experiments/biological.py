#!/usr/bin/env python3
"""
Biological Connectivity Computation Module

This module implements connectivity computation from KV cache for wave propagation
experiments. It provides biologically-inspired connectivity matrices based on
key-value relationships across transformer layers.

The connectivity model is based on the principle that:
- Layers with similar value outputs should be connected (V-V similarity)
- Layers responding to similar patterns should be connected (K-K similarity)
- Cross-layer connections emerge when what one layer looks for matches what another outputs (K-V)
- Local connections are stronger than distant ones (distance decay)

For biological firing transformations (threshold, saturation, delta firing), see:
    from experiments.firing import (
        compute_raw_firing_layer,
        compute_raw_firing_head,
        firing_threshold,
        firing_saturation,
        firing_transform,
        compute_delta_firing,
    )
"""

import mlx.core as mx
from dataclasses import dataclass
from typing import Optional, Dict, Any

# Re-export firing functions for convenience
from experiments.firing import (
    compute_raw_firing_layer,
    compute_raw_firing_head,
    firing_threshold,
    firing_saturation,
    firing_transform,
    compute_delta_firing,
    create_firing_params,
    firing_sparsity,
)


@dataclass
class ConnectivityParams:
    """Parameters for biological connectivity computation.

    Attributes:
        alpha: Weight for V-V similarity (layers with similar outputs)
        beta: Weight for K-K similarity (layers responding to similar patterns)
        gamma: Weight for K-V cross-similarity (what j looks for = what i outputs)
        tau: Distance decay constant (higher = slower decay with distance)
    """
    alpha: float = 0.3
    beta: float = 0.3
    gamma: float = 0.2
    tau: float = 20.0


def _normalize_vectors(vectors: mx.array) -> mx.array:
    """Normalize vectors to unit length along the last dimension.

    Args:
        vectors: Array of shape [..., d] where d is the vector dimension

    Returns:
        Normalized vectors of the same shape
    """
    norms = mx.sqrt(mx.sum(vectors * vectors, axis=-1, keepdims=True) + 1e-8)
    return vectors / norms


def _compute_similarity_matrix(vectors: mx.array) -> mx.array:
    """Compute cosine similarity matrix between all pairs of vectors.

    Args:
        vectors: Array of shape [n, d] where n is number of vectors

    Returns:
        Similarity matrix of shape [n, n] with values in [-1, 1]
    """
    normalized = _normalize_vectors(vectors)
    similarity = mx.matmul(normalized, normalized.T)
    return similarity


def compute_connectivity_vv(cache: Dict[str, mx.array], n_layers: int = 80) -> mx.array:
    """Compute V-V similarity connectivity matrix.

    Layers with similar value outputs are considered connected. This captures
    the intuition that layers producing similar representations should
    communicate more strongly.

    Args:
        cache: KV cache dictionary containing 'v' tensors per layer.
               Expected format: cache[f'layer_{i}_v'] or cache['v'][i]
               V tensor shape: [batch, heads, seq_len, head_dim]
        n_layers: Number of transformer layers

    Returns:
        Connectivity matrix of shape [n_layers, n_layers] with values in [0, 1]
    """
    v_means = []

    for i in range(n_layers):
        # Try different cache formats
        if f'layer_{i}_v' in cache:
            v = cache[f'layer_{i}_v']
        elif 'v' in cache and len(cache['v']) > i:
            v = cache['v'][i]
        elif i in cache:
            v = cache[i].get('v', cache[i])
        else:
            # If layer not in cache, create zero placeholder
            v_means.append(mx.zeros((1,)))
            continue

        # Average across batch, heads, and sequence to get mean V vector per layer
        # Shape: [batch, heads, seq_len, head_dim] -> [head_dim]
        v_mean = mx.mean(v.reshape(-1, v.shape[-1]), axis=0)
        v_means.append(v_mean)

    # Stack into [n_layers, head_dim]
    v_matrix = mx.stack(v_means, axis=0)

    # Compute similarity and shift to [0, 1] range
    similarity = _compute_similarity_matrix(v_matrix)
    connectivity = (similarity + 1.0) / 2.0

    mx.eval(connectivity)
    return connectivity


def compute_connectivity_kk(cache: Dict[str, mx.array], n_layers: int = 80) -> mx.array:
    """Compute K-K similarity connectivity matrix.

    Layers responding to similar patterns (similar key vectors) are considered
    connected. This captures shared "receptive fields" across layers.

    Args:
        cache: KV cache dictionary containing 'k' tensors per layer.
               Expected format: cache[f'layer_{i}_k'] or cache['k'][i]
               K tensor shape: [batch, heads, seq_len, head_dim]
        n_layers: Number of transformer layers

    Returns:
        Connectivity matrix of shape [n_layers, n_layers] with values in [0, 1]
    """
    k_means = []

    for i in range(n_layers):
        # Try different cache formats
        if f'layer_{i}_k' in cache:
            k = cache[f'layer_{i}_k']
        elif 'k' in cache and len(cache['k']) > i:
            k = cache['k'][i]
        elif i in cache:
            k = cache[i].get('k', cache[i])
        else:
            k_means.append(mx.zeros((1,)))
            continue

        # Average across batch, heads, and sequence
        k_mean = mx.mean(k.reshape(-1, k.shape[-1]), axis=0)
        k_means.append(k_mean)

    # Stack into [n_layers, head_dim]
    k_matrix = mx.stack(k_means, axis=0)

    # Compute similarity and shift to [0, 1] range
    similarity = _compute_similarity_matrix(k_matrix)
    connectivity = (similarity + 1.0) / 2.0

    mx.eval(connectivity)
    return connectivity


def compute_connectivity_kv(cache: Dict[str, mx.array], n_layers: int = 80) -> mx.array:
    """Compute K-V cross connectivity matrix.

    Layer j connects to layer i if K[j] matches V[i]. This captures the
    biological intuition that connections form when what one layer "looks for"
    (its keys) matches what another layer "outputs" (its values).

    This creates asymmetric connectivity where information flows from
    layers that produce what other layers are searching for.

    Args:
        cache: KV cache dictionary containing both 'k' and 'v' tensors per layer.
        n_layers: Number of transformer layers

    Returns:
        Connectivity matrix of shape [n_layers, n_layers] with values in [0, 1]
        connectivity[i, j] = how strongly j's keys match i's values
    """
    k_means = []
    v_means = []

    for i in range(n_layers):
        # Extract K vectors
        if f'layer_{i}_k' in cache:
            k = cache[f'layer_{i}_k']
        elif 'k' in cache and len(cache['k']) > i:
            k = cache['k'][i]
        elif i in cache:
            k = cache[i].get('k', mx.zeros((1, 1, 1, 1)))
        else:
            k = None

        # Extract V vectors
        if f'layer_{i}_v' in cache:
            v = cache[f'layer_{i}_v']
        elif 'v' in cache and len(cache['v']) > i:
            v = cache['v'][i]
        elif i in cache:
            v = cache[i].get('v', mx.zeros((1, 1, 1, 1)))
        else:
            v = None

        if k is not None:
            k_mean = mx.mean(k.reshape(-1, k.shape[-1]), axis=0)
        else:
            k_mean = mx.zeros((1,))
        k_means.append(k_mean)

        if v is not None:
            v_mean = mx.mean(v.reshape(-1, v.shape[-1]), axis=0)
        else:
            v_mean = mx.zeros((1,))
        v_means.append(v_mean)

    # Stack into matrices
    k_matrix = mx.stack(k_means, axis=0)  # [n_layers, head_dim]
    v_matrix = mx.stack(v_means, axis=0)  # [n_layers, head_dim]

    # Normalize both
    k_normalized = _normalize_vectors(k_matrix)
    v_normalized = _normalize_vectors(v_matrix)

    # Cross-similarity: K[j] dot V[i] -> connectivity[i, j]
    # Result[i, j] = how well layer j's keys match layer i's values
    cross_similarity = mx.matmul(v_normalized, k_normalized.T)

    # Shift to [0, 1] range
    connectivity = (cross_similarity + 1.0) / 2.0

    mx.eval(connectivity)
    return connectivity


def compute_distance_decay(n_layers: int, tau: float = 20.0) -> mx.array:
    """Compute distance-based decay matrix.

    Models the biological principle that local connections are stronger
    than distant ones. Uses exponential decay with distance.

    decay[i, j] = exp(-|i - j| / tau)

    Args:
        n_layers: Number of layers
        tau: Decay constant. Higher values = slower decay.
             tau=20 means connection strength halves roughly every 14 layers.

    Returns:
        Decay matrix of shape [n_layers, n_layers] with values in (0, 1]
    """
    # Create layer indices
    indices = mx.arange(n_layers, dtype=mx.float32)

    # Compute pairwise absolute distances
    # |i - j| for all pairs
    distances = mx.abs(indices[:, None] - indices[None, :])

    # Apply exponential decay
    decay = mx.exp(-distances / tau)

    mx.eval(decay)
    return decay


def compute_biological_connectivity(
    cache: Dict[str, mx.array],
    params: Optional[ConnectivityParams] = None,
    n_layers: int = 80
) -> mx.array:
    """Compute combined biological connectivity matrix.

    Blends multiple connectivity measures to create a biologically-plausible
    connectivity matrix for wave propagation experiments:

    1. V-V similarity: Layers with similar outputs connect
    2. K-K similarity: Layers with similar receptive fields connect
    3. K-V cross: Layers connect when outputs match what others seek
    4. Distance decay: Local connections are stronger

    Final connectivity = distance_decay * (alpha*VV + beta*KK + gamma*KV)

    The result is normalized to [0, 1] range.

    Args:
        cache: KV cache dictionary from transformer forward pass
        params: ConnectivityParams with blending weights. Uses defaults if None.
        n_layers: Number of transformer layers

    Returns:
        Connectivity matrix of shape [n_layers, n_layers] with values in [0, 1]
    """
    if params is None:
        params = ConnectivityParams()

    # Compute individual connectivity matrices
    vv_connectivity = compute_connectivity_vv(cache, n_layers)
    kk_connectivity = compute_connectivity_kk(cache, n_layers)
    kv_connectivity = compute_connectivity_kv(cache, n_layers)
    distance_decay = compute_distance_decay(n_layers, params.tau)

    # Blend similarities
    # Normalize weights
    total_weight = params.alpha + params.beta + params.gamma
    if total_weight > 0:
        alpha_norm = params.alpha / total_weight
        beta_norm = params.beta / total_weight
        gamma_norm = params.gamma / total_weight
    else:
        alpha_norm = beta_norm = gamma_norm = 1.0 / 3.0

    blended = (
        alpha_norm * vv_connectivity +
        beta_norm * kk_connectivity +
        gamma_norm * kv_connectivity
    )

    # Apply distance decay
    connectivity = distance_decay * blended

    # Ensure values are in [0, 1]
    connectivity = mx.clip(connectivity, 0.0, 1.0)

    mx.eval(connectivity)
    return connectivity


def analyze_connectivity(connectivity: mx.array) -> Dict[str, Any]:
    """Analyze a connectivity matrix and return summary statistics.

    Args:
        connectivity: Square connectivity matrix

    Returns:
        Dictionary with analysis results
    """
    n = connectivity.shape[0]

    # Convert to numpy for analysis
    conn_np = connectivity

    # Compute statistics
    stats = {
        'n_layers': n,
        'mean': float(mx.mean(connectivity)),
        'std': float(mx.std(connectivity)),
        'min': float(mx.min(connectivity)),
        'max': float(mx.max(connectivity)),
        'diagonal_mean': float(mx.mean(mx.diag(connectivity))),
        'off_diagonal_mean': float(
            (mx.sum(connectivity) - mx.sum(mx.diag(connectivity))) / (n * n - n)
        ) if n > 1 else 0.0,
    }

    # Compute degree (sum of connections per layer)
    in_degree = mx.sum(connectivity, axis=0)
    out_degree = mx.sum(connectivity, axis=1)

    stats['in_degree_mean'] = float(mx.mean(in_degree))
    stats['out_degree_mean'] = float(mx.mean(out_degree))
    stats['in_degree_std'] = float(mx.std(in_degree))
    stats['out_degree_std'] = float(mx.std(out_degree))

    mx.eval(in_degree, out_degree)

    return stats


# =============================================================================
# Standalone Test
# =============================================================================

if __name__ == "__main__":
    print("=" * 60)
    print("Biological Connectivity Module - Test Suite")
    print("=" * 60)

    # Test parameters
    n_layers = 16  # Smaller for testing
    head_dim = 64
    batch = 1
    heads = 8
    seq_len = 32

    print(f"\nTest configuration:")
    print(f"  Layers: {n_layers}")
    print(f"  Head dimension: {head_dim}")
    print(f"  Heads: {heads}")
    print(f"  Sequence length: {seq_len}")

    # Create synthetic KV cache with some structure
    print("\nCreating synthetic KV cache with layer-dependent patterns...")
    cache = {}

    for i in range(n_layers):
        # Create K and V with some layer-dependent structure
        # K vectors have a pattern that varies slowly across layers
        k_base = mx.sin(mx.arange(head_dim, dtype=mx.float32) * (i + 1) / n_layers)
        k = mx.broadcast_to(k_base, (batch, heads, seq_len, head_dim))
        k = k + mx.random.normal(k.shape) * 0.1

        # V vectors have a different pattern
        v_base = mx.cos(mx.arange(head_dim, dtype=mx.float32) * (i + 1) / n_layers)
        v = mx.broadcast_to(v_base, (batch, heads, seq_len, head_dim))
        v = v + mx.random.normal(v.shape) * 0.1

        cache[f'layer_{i}_k'] = k
        cache[f'layer_{i}_v'] = v

    mx.eval(cache)

    # Test individual connectivity functions
    print("\n" + "-" * 40)
    print("Testing V-V Connectivity")
    print("-" * 40)
    vv = compute_connectivity_vv(cache, n_layers)
    print(f"Shape: {vv.shape}")
    print(f"Range: [{float(mx.min(vv)):.4f}, {float(mx.max(vv)):.4f}]")
    print(f"Mean: {float(mx.mean(vv)):.4f}")

    print("\n" + "-" * 40)
    print("Testing K-K Connectivity")
    print("-" * 40)
    kk = compute_connectivity_kk(cache, n_layers)
    print(f"Shape: {kk.shape}")
    print(f"Range: [{float(mx.min(kk)):.4f}, {float(mx.max(kk)):.4f}]")
    print(f"Mean: {float(mx.mean(kk)):.4f}")

    print("\n" + "-" * 40)
    print("Testing K-V Cross Connectivity")
    print("-" * 40)
    kv = compute_connectivity_kv(cache, n_layers)
    print(f"Shape: {kv.shape}")
    print(f"Range: [{float(mx.min(kv)):.4f}, {float(mx.max(kv)):.4f}]")
    print(f"Mean: {float(mx.mean(kv)):.4f}")

    print("\n" + "-" * 40)
    print("Testing Distance Decay")
    print("-" * 40)
    decay = compute_distance_decay(n_layers, tau=5.0)
    print(f"Shape: {decay.shape}")
    print(f"Range: [{float(mx.min(decay)):.4f}, {float(mx.max(decay)):.4f}]")
    print(f"decay[0,0]: {float(decay[0,0]):.4f} (should be 1.0)")
    print(f"decay[0,5]: {float(decay[0,5]):.4f} (distance=5, tau=5)")
    print(f"decay[0,10]: {float(decay[0,10]):.4f} (distance=10, tau=5)")

    print("\n" + "-" * 40)
    print("Testing Combined Biological Connectivity")
    print("-" * 40)
    params = ConnectivityParams(
        alpha=0.4,  # V-V weight
        beta=0.3,   # K-K weight
        gamma=0.3,  # K-V weight
        tau=8.0     # Distance decay
    )
    print(f"Parameters: alpha={params.alpha}, beta={params.beta}, "
          f"gamma={params.gamma}, tau={params.tau}")

    connectivity = compute_biological_connectivity(cache, params, n_layers)
    print(f"Shape: {connectivity.shape}")
    print(f"Range: [{float(mx.min(connectivity)):.4f}, {float(mx.max(connectivity)):.4f}]")

    # Analyze connectivity
    print("\n" + "-" * 40)
    print("Connectivity Analysis")
    print("-" * 40)
    stats = analyze_connectivity(connectivity)
    for key, value in stats.items():
        if isinstance(value, float):
            print(f"  {key}: {value:.4f}")
        else:
            print(f"  {key}: {value}")

    # Print a small section of the matrix
    print("\n" + "-" * 40)
    print("Connectivity Matrix (first 8x8 corner)")
    print("-" * 40)
    for i in range(min(8, n_layers)):
        row = [f"{float(connectivity[i, j]):.2f}" for j in range(min(8, n_layers))]
        print("  " + " ".join(row))

    print("\n" + "=" * 60)
    print("All tests completed successfully!")
    print("=" * 60)
