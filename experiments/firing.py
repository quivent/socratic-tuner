#!/usr/bin/env python3
"""
Biological Firing Transformation Functions

Implements biologically-inspired firing rate transformations for wave propagation
experiments. These functions model neural firing characteristics:

- Threshold: Neurons require minimum activation to fire
- Saturation: Neurons have maximum firing rates (refractory period)
- Delta firing: Neurons respond to change, not just absolute levels

Usage:
    from experiments.firing import (
        compute_raw_firing_layer,
        compute_raw_firing_head,
        firing_threshold,
        firing_saturation,
        firing_transform,
        compute_delta_firing,
    )

    fire = compute_raw_firing_layer(cache)
    fire = firing_transform(fire, {"threshold": 0.01, "sharpness": 10.0, "max_fire": 1.0})
"""

import mlx.core as mx
from typing import Dict, List, Any, Optional, Union


def compute_raw_firing_layer(cache: List[Any]) -> mx.array:
    """
    Extract raw firing magnitude per layer from KV cache values.

    Computes mean(abs(values)) for each layer, representing the average
    activation magnitude across all tokens and heads in that layer.

    Args:
        cache: List of KV cache objects, one per layer. Each cache object
               should have a `values` attribute with shape
               [batch, n_kv_heads, seq_len, head_dim] and an `offset` attribute.

    Returns:
        mx.array of shape [n_layers] containing mean absolute activation per layer.

    Example:
        >>> cache = model.make_cache()
        >>> # ... run forward pass to populate cache ...
        >>> fire = compute_raw_firing_layer(cache)
        >>> print(fire.shape)  # (80,) for 80-layer model
    """
    n_layers = len(cache)
    fire = mx.zeros(n_layers)

    for i, layer_cache in enumerate(cache):
        offset = getattr(layer_cache, 'offset', 0)
        if offset == 0:
            continue

        # Extract values: [batch, n_kv_heads, seq_len, head_dim]
        v = layer_cache.values
        if v is None:
            continue

        # Slice to actual sequence length and compute mean absolute
        v_slice = v[0, :, :offset, :].reshape(-1).astype(mx.float32)
        fire = fire.at[i].add(mx.mean(mx.abs(v_slice)))

    mx.eval(fire)
    return fire


def compute_raw_firing_head(cache: List[Any], n_kv_heads: int = 8) -> mx.array:
    """
    Extract raw firing magnitude per KV head.

    Computes mean(abs(values)) for each KV head across all layers,
    providing finer granularity than layer-level firing.

    Args:
        cache: List of KV cache objects, one per layer.
        n_kv_heads: Number of KV heads per layer (default 8 for Llama 70B).

    Returns:
        mx.array of shape [n_layers * n_kv_heads] containing mean absolute
        activation per head. Index i corresponds to layer (i // n_kv_heads)
        and head (i % n_kv_heads).

    Example:
        >>> fire = compute_raw_firing_head(cache, n_kv_heads=8)
        >>> print(fire.shape)  # (640,) for 80 layers * 8 heads
        >>> layer_5_head_3 = fire[5 * 8 + 3]
    """
    n_layers = len(cache)
    fire = mx.zeros(n_layers * n_kv_heads)

    for layer_idx, layer_cache in enumerate(cache):
        offset = getattr(layer_cache, 'offset', 0)
        if offset == 0:
            continue

        v = layer_cache.values
        if v is None:
            continue

        # v shape: [batch, n_kv_heads, seq_len, head_dim]
        v_slice = v[0, :, :offset, :]  # [n_kv_heads, seq_len, head_dim]

        for head_idx in range(n_kv_heads):
            head_v = v_slice[head_idx, :, :].reshape(-1).astype(mx.float32)
            idx = layer_idx * n_kv_heads + head_idx
            fire = fire.at[idx].add(mx.mean(mx.abs(head_v)))

    mx.eval(fire)
    return fire


def firing_threshold(fire: mx.array, threshold: float = 0.01) -> mx.array:
    """
    Apply firing threshold - neurons below threshold don't fire.

    Models the biological phenomenon where neurons require a minimum
    membrane potential (threshold) before generating an action potential.
    Sub-threshold activations are zeroed out.

    Args:
        fire: Input firing rates, shape [n_units].
        threshold: Minimum activation required to fire (default 0.01).

    Returns:
        mx.array of same shape with sub-threshold values zeroed:
        f(x) = x * (x > threshold)

    Example:
        >>> fire = mx.array([0.005, 0.02, 0.1, 0.001])
        >>> firing_threshold(fire, threshold=0.01)
        array([0.0, 0.02, 0.1, 0.0])
    """
    mask = fire > threshold
    return fire * mask


def firing_saturation(
    fire: mx.array,
    max_fire: float = 1.0,
    sharpness: float = 10.0
) -> mx.array:
    """
    Apply saturation - neurons can't fire above maximum rate.

    Models the biological refractory period where neurons have a maximum
    firing rate due to recovery time between action potentials. Uses
    tanh for smooth saturation approaching max_fire asymptotically.

    Args:
        fire: Input firing rates, shape [n_units].
        max_fire: Maximum firing rate (saturation ceiling), default 1.0.
        sharpness: Steepness of saturation curve, default 10.0.
                   Higher values = sharper transition to saturation.

    Returns:
        mx.array of same shape with saturated values:
        f(x) = max_fire * tanh(x * sharpness / max_fire)

    Example:
        >>> fire = mx.array([0.01, 0.1, 0.5, 1.0, 2.0])
        >>> firing_saturation(fire, max_fire=1.0, sharpness=10.0)
        # Values smoothly approach 1.0 as input increases
    """
    # Avoid division by zero
    if max_fire <= 0:
        return mx.zeros_like(fire)

    scaled = fire * sharpness / max_fire
    return max_fire * mx.tanh(scaled)


def firing_transform(
    fire: mx.array,
    params: Optional[Dict[str, float]] = None
) -> mx.array:
    """
    Full biological firing transform: threshold + saturation.

    Combines threshold and saturation effects to model realistic
    neural firing characteristics. Below-threshold activations are
    zeroed, and above-threshold activations are passed through
    saturation with the threshold subtracted.

    Args:
        fire: Input firing rates, shape [n_units].
        params: Dictionary with optional keys:
            - threshold: Minimum activation to fire (default 0.01)
            - sharpness: Steepness of saturation curve (default 10.0)
            - max_fire: Maximum firing rate (default 1.0)

    Returns:
        mx.array of same shape with biologically-transformed values:
        f(x) = max * tanh((x - threshold) * sharpness / max) * (x > threshold)

    Example:
        >>> fire = mx.array([0.005, 0.02, 0.1, 0.5, 1.0])
        >>> params = {"threshold": 0.01, "sharpness": 10.0, "max_fire": 1.0}
        >>> transformed = firing_transform(fire, params)
        # [0.0, ~0.09, ~0.66, ~0.99, ~1.0]

    Notes:
        The formula ensures:
        1. Sub-threshold inputs produce zero output
        2. Just-above-threshold inputs produce small outputs
        3. Large inputs asymptotically approach max_fire
        4. The transition is smooth and differentiable (except at threshold)
    """
    if params is None:
        params = {}

    threshold = params.get("threshold", 0.01)
    sharpness = params.get("sharpness", 10.0)
    max_fire = params.get("max_fire", 1.0)

    # Create threshold mask
    mask = fire > threshold

    # Compute shifted input (subtract threshold for above-threshold values)
    shifted = mx.maximum(fire - threshold, mx.zeros_like(fire))

    # Apply saturation to shifted values
    if max_fire <= 0:
        return mx.zeros_like(fire)

    scaled = shifted * sharpness / max_fire
    saturated = max_fire * mx.tanh(scaled)

    # Apply mask to zero out sub-threshold
    result = saturated * mask

    mx.eval(result)
    return result


def compute_delta_firing(
    fire_before: mx.array,
    fire_after: mx.array,
    blend: float = 0.5
) -> mx.array:
    """
    Delta firing: use change in activation rather than absolute.

    Models biological adaptation where neurons respond more strongly
    to changes in stimulation than to constant stimulation. This
    implements a blend between absolute firing and change-based firing.

    Args:
        fire_before: Firing rates before the event, shape [n_units].
        fire_after: Firing rates after the event, shape [n_units].
        blend: Blending factor between 0 and 1.
               - 0.0 = pure absolute (uses fire_after only)
               - 1.0 = pure delta (uses only change)
               - 0.5 = equal mix (default)

    Returns:
        mx.array of same shape:
        f = fire_after * (1 - blend) + abs(fire_after - fire_before) * blend

    Example:
        >>> before = mx.array([0.1, 0.2, 0.3, 0.5])
        >>> after = mx.array([0.15, 0.1, 0.4, 0.5])
        >>> compute_delta_firing(before, after, blend=0.5)
        # Combines absolute level with change magnitude

    Notes:
        Delta firing is useful for:
        - Detecting salient changes in activation
        - Reducing response to constant background activity
        - Highlighting layers/heads that changed during processing
    """
    # Clamp blend to valid range
    blend = max(0.0, min(1.0, blend))

    # Compute absolute change
    delta = mx.abs(fire_after - fire_before)

    # Blend absolute and delta
    result = fire_after * (1.0 - blend) + delta * blend

    mx.eval(result)
    return result


# =============================================================================
# CONVENIENCE FUNCTIONS
# =============================================================================

def create_firing_params(
    threshold: float = 0.01,
    sharpness: float = 10.0,
    max_fire: float = 1.0
) -> Dict[str, float]:
    """
    Create a parameter dictionary for firing_transform.

    Args:
        threshold: Minimum activation to fire.
        sharpness: Steepness of saturation curve.
        max_fire: Maximum firing rate.

    Returns:
        Dict with threshold, sharpness, and max_fire keys.
    """
    return {
        "threshold": threshold,
        "sharpness": sharpness,
        "max_fire": max_fire,
    }


def firing_sparsity(fire: mx.array, threshold: float = 0.01) -> float:
    """
    Compute firing sparsity: fraction of units above threshold.

    Args:
        fire: Firing rates, shape [n_units].
        threshold: Threshold for considering a unit as "firing".

    Returns:
        Float in [0, 1] representing fraction of active units.
    """
    n_active = mx.sum(fire > threshold).item()
    n_total = fire.size
    return n_active / n_total if n_total > 0 else 0.0


# =============================================================================
# MODULE EXPORTS
# =============================================================================

__all__ = [
    "compute_raw_firing_layer",
    "compute_raw_firing_head",
    "firing_threshold",
    "firing_saturation",
    "firing_transform",
    "compute_delta_firing",
    "create_firing_params",
    "firing_sparsity",
]
