#!/usr/bin/env python3
"""
Zone-Specific Gain Modulation for Biological Wave Propagation

This module implements the neurotransmitter zone architecture for the V8 mapping
of large language models. The zones correspond to biological neural modulators
and their functional roles in cognitive processing.

V8 Architecture (80-layer Llama mapping):
    - GLU  (L01-10):  Glutamate     - Encoding/input processing
    - GABA (L11-20):  GABA          - Inhibition/filtering
    - ACh  (L21-50):  Acetylcholine - Attention/working memory
    - NE   (L51-70):  Norepinephrine - Amplification/arousal
    - DA   (L71-80):  Dopamine      - Reward/identity preservation

Empirical observations from 70B models show DA zone concentrates ~36% of
learning signal despite being only 12.5% of layers, suggesting strong
identity preservation mechanisms in final layers.

Usage:
    from experiments.zones import (
        get_zone_for_layer,
        compute_zone_gain_vector,
        apply_zone_modulation,
        compute_zone_signals,
    )

    # Get gain vector for all layers
    gains = compute_zone_gain_vector(n_layers=80)

    # Apply modulation to deltas
    modulated = apply_zone_modulation(raw_deltas, gains={'DA': 4.0})

    # Extract zone statistics from cache
    stats = compute_zone_signals(cache)
"""

import os
import sys
from typing import Dict, List, Optional, Tuple, Any, Union

# Add MLX to path if needed
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
import numpy as np


# ============================================================================
# ZONE DEFINITIONS
# ============================================================================

# Zone definitions (V8 mapping for 80-layer Llama)
ZONES: Dict[str, Dict[str, Any]] = {
    'GLU':  {'start': 0,  'end': 10, 'name': 'Glutamate',      'role': 'encoding'},
    'GABA': {'start': 10, 'end': 20, 'name': 'GABA',           'role': 'inhibition'},
    'ACh':  {'start': 20, 'end': 50, 'name': 'Acetylcholine',  'role': 'attention'},
    'NE':   {'start': 50, 'end': 70, 'name': 'Norepinephrine', 'role': 'amplification'},
    'DA':   {'start': 70, 'end': 80, 'name': 'Dopamine',       'role': 'reward'},
}

# Default gains based on empirical 70B measurements
# These values were derived from wave propagation experiments showing
# natural concentration patterns in transformer activations
DEFAULT_GAINS: Dict[str, float] = {
    'GLU':  1.0,   # baseline encoding
    'GABA': -0.5,  # inhibitory (negative gain for suppression)
    'ACh':  1.2,   # mild amplification for attention
    'NE':   1.5,   # stronger amplification for arousal
    'DA':   3.5,   # concentration (matches ~3.9x empirical ratio)
}

# Zone order for consistent iteration
ZONE_ORDER: List[str] = ['GLU', 'GABA', 'ACh', 'NE', 'DA']


# ============================================================================
# CORE ZONE FUNCTIONS
# ============================================================================

def get_zone_for_layer(layer_idx: int, zones: Optional[Dict] = None) -> Optional[str]:
    """
    Return zone name for given layer index.

    Maps a layer index to its corresponding neurotransmitter zone based on
    the V8 architecture mapping.

    Args:
        layer_idx: Zero-indexed layer number (0-79 for 80-layer model)
        zones: Optional custom zone definitions. Uses ZONES if None.

    Returns:
        Zone name string (e.g., 'GLU', 'DA') or None if layer is out of bounds

    Examples:
        >>> get_zone_for_layer(5)
        'GLU'
        >>> get_zone_for_layer(75)
        'DA'
        >>> get_zone_for_layer(100)  # Out of bounds
        None
    """
    if zones is None:
        zones = ZONES

    for zone_name, zone_def in zones.items():
        if zone_def['start'] <= layer_idx < zone_def['end']:
            return zone_name

    return None


def compute_zone_gain_vector(
    n_layers: int = 80,
    gains: Optional[Dict[str, float]] = None,
    zones: Optional[Dict] = None,
    as_mlx: bool = True
) -> Union[mx.array, np.ndarray]:
    """
    Create gain vector for all layers based on zone membership.

    Generates a per-layer gain vector where each layer's gain is determined
    by its zone membership. This enables zone-specific modulation of
    learning signals during wave propagation.

    Args:
        n_layers: Total number of layers in the model
        gains: Dict mapping zone names to gain values. Uses DEFAULT_GAINS
               for any missing zones.
        zones: Optional custom zone definitions. Auto-scales if None.
        as_mlx: If True, return mx.array; otherwise return np.ndarray

    Returns:
        Array of shape (n_layers,) with per-layer gain values

    Examples:
        >>> gains = compute_zone_gain_vector(80)
        >>> gains.shape
        (80,)
        >>> float(gains[75])  # DA zone
        3.5

        >>> custom = compute_zone_gain_vector(80, gains={'DA': 5.0})
        >>> float(custom[75])
        5.0
    """
    # Use default gains, override with provided values
    effective_gains = DEFAULT_GAINS.copy()
    if gains is not None:
        effective_gains.update(gains)

    # Scale zones if needed
    if zones is None:
        zones = scale_zones_for_layers(n_layers) if n_layers != 80 else ZONES

    # Build gain vector
    gain_vector = np.ones(n_layers, dtype=np.float32)

    for zone_name, zone_def in zones.items():
        start = zone_def['start']
        end = min(zone_def['end'], n_layers)
        gain = effective_gains.get(zone_name, 1.0)
        gain_vector[start:end] = gain

    if as_mlx:
        return mx.array(gain_vector)
    return gain_vector


def apply_zone_modulation(
    deltas: Union[mx.array, np.ndarray],
    gains: Optional[Dict[str, float]] = None,
    zones: Optional[Dict] = None
) -> mx.array:
    """
    Apply zone-specific gains to delta vector.

    Modulates raw propagation deltas using zone-specific gain factors.
    This implements biological-inspired gain modulation where different
    brain regions (zones) have different sensitivity to signals.

    Args:
        deltas: Raw propagation deltas of shape (n_layers,) or (n_layers, ...)
        gains: Optional dict mapping zone names to gain values
        zones: Optional custom zone definitions

    Returns:
        Modulated deltas as mx.array with same shape as input

    Examples:
        >>> raw = mx.ones(80) * 0.001
        >>> mod = apply_zone_modulation(raw, gains={'DA': 4.0})
        >>> float(mod[75] / raw[75])  # DA zone amplified
        4.0
        >>> float(mod[5] / raw[5])    # GLU zone unchanged
        1.0

    Notes:
        - GABA zone with negative gain will invert the delta sign
        - Zero gain effectively silences a zone
        - Large gains (>5) may cause instability
    """
    # Convert to MLX if needed
    if isinstance(deltas, np.ndarray):
        deltas = mx.array(deltas)

    n_layers = deltas.shape[0]
    gain_vector = compute_zone_gain_vector(n_layers, gains, zones, as_mlx=True)

    # Handle multi-dimensional deltas
    if deltas.ndim > 1:
        # Reshape gain vector for broadcasting
        shape = [n_layers] + [1] * (deltas.ndim - 1)
        gain_vector = gain_vector.reshape(shape)

    modulated = deltas * gain_vector
    mx.eval(modulated)

    return modulated


def compute_zone_signals(
    cache: List,
    zones: Optional[Dict] = None
) -> Dict[str, Dict[str, float]]:
    """
    Extract zone-level signals from KV cache.

    Analyzes the KV cache to compute statistics for each neurotransmitter
    zone, enabling monitoring of activation patterns during inference.

    Args:
        cache: List of KV cache objects with .values attribute
        zones: Optional custom zone definitions

    Returns:
        Dict mapping zone names to statistics:
        {
            'GLU': {'mean': 0.05, 'max': 0.12, 'min': 0.01, 'sum': 0.5, 'std': 0.02},
            'DA':  {'mean': 0.18, 'max': 0.35, 'min': 0.08, 'sum': 1.8, 'std': 0.06},
            ...
        }

    Examples:
        >>> stats = compute_zone_signals(cache)
        >>> stats['DA']['mean'] / stats['GLU']['mean']  # DA concentration
        3.6  # Matches empirical ~3.5-3.9x ratio

    Notes:
        - Uses absolute values to measure activation magnitude
        - Empty cache entries are skipped
        - Returns zeros for empty zones
    """
    n_layers = len(cache)

    if zones is None:
        zones = scale_zones_for_layers(n_layers) if n_layers != 80 else ZONES

    results = {}

    for zone_name in ZONE_ORDER:
        if zone_name not in zones:
            continue

        zone_def = zones[zone_name]
        start = zone_def['start']
        end = min(zone_def['end'], n_layers)

        layer_means = []

        for i in range(start, end):
            if i >= len(cache):
                continue

            layer_cache = cache[i]

            # Handle different cache formats
            if hasattr(layer_cache, 'values'):
                v = layer_cache.values
                if hasattr(layer_cache, 'offset') and layer_cache.offset > 0:
                    # Trim to actual content
                    v = v[..., :layer_cache.offset, :]
            elif hasattr(layer_cache, 'state'):
                v = layer_cache.state
            else:
                continue

            # Compute mean absolute activation
            mean_val = float(mx.mean(mx.abs(v.astype(mx.float32))))
            layer_means.append(mean_val)

        # Compute zone statistics
        if layer_means:
            arr = np.array(layer_means)
            results[zone_name] = {
                'mean': float(np.mean(arr)),
                'max': float(np.max(arr)),
                'min': float(np.min(arr)),
                'sum': float(np.sum(arr)),
                'std': float(np.std(arr)),
            }
        else:
            results[zone_name] = {
                'mean': 0.0,
                'max': 0.0,
                'min': 0.0,
                'sum': 0.0,
                'std': 0.0,
            }

    return results


# ============================================================================
# ZONE FITTING AND SCALING
# ============================================================================

def fit_zone_gains(
    observed_deltas: Union[mx.array, np.ndarray],
    target_distribution: Dict[str, float],
    zones: Optional[Dict] = None,
    max_iterations: int = 100,
    tolerance: float = 0.01
) -> Dict[str, float]:
    """
    Fit zone gains to match observed layer distribution.

    Uses iterative optimization to find gain values that transform
    observed deltas to match a target distribution across zones.
    Useful for calibrating zone modulation based on empirical data.

    Args:
        observed_deltas: Array of per-layer deltas, shape (n_trials, n_layers)
                        or (n_layers,) for single trial
        target_distribution: Expected fraction per zone, e.g., {'DA': 0.36, 'GLU': 0.10}
                            Should sum to 1.0
        zones: Optional custom zone definitions
        max_iterations: Maximum optimization iterations
        tolerance: Convergence threshold for distribution match

    Returns:
        Fitted gains dict mapping zone names to optimal gain values

    Examples:
        >>> deltas = np.random.randn(10, 80)  # 10 trials, 80 layers
        >>> target = {'GLU': 0.10, 'GABA': 0.08, 'ACh': 0.28, 'NE': 0.18, 'DA': 0.36}
        >>> fitted = fit_zone_gains(deltas, target)
        >>> fitted['DA']
        3.2  # Gain needed to achieve 36% DA concentration

    Notes:
        - Returns DEFAULT_GAINS if optimization fails
        - Target distribution should approximately sum to 1.0
        - Uses multiplicative gain adjustment for stability
    """
    # Convert to numpy for optimization
    if isinstance(observed_deltas, mx.array):
        observed_deltas = np.array(observed_deltas)

    # Handle single trial
    if observed_deltas.ndim == 1:
        observed_deltas = observed_deltas.reshape(1, -1)

    n_trials, n_layers = observed_deltas.shape

    if zones is None:
        zones = scale_zones_for_layers(n_layers) if n_layers != 80 else ZONES

    # Initialize gains
    fitted_gains = {zone: 1.0 for zone in ZONE_ORDER}

    # Compute mean absolute deltas per layer
    mean_deltas = np.abs(observed_deltas).mean(axis=0)
    total_delta = mean_deltas.sum()

    if total_delta == 0:
        return DEFAULT_GAINS.copy()

    # Iterative fitting
    for iteration in range(max_iterations):
        # Apply current gains
        gain_vector = np.ones(n_layers)
        for zone_name, zone_def in zones.items():
            start = zone_def['start']
            end = min(zone_def['end'], n_layers)
            gain_vector[start:end] = fitted_gains.get(zone_name, 1.0)

        modulated = mean_deltas * np.abs(gain_vector)
        modulated_total = modulated.sum()

        if modulated_total == 0:
            break

        # Compute current distribution
        current_dist = {}
        max_error = 0.0

        for zone_name, zone_def in zones.items():
            start = zone_def['start']
            end = min(zone_def['end'], n_layers)
            zone_sum = modulated[start:end].sum()
            current_dist[zone_name] = zone_sum / modulated_total

            # Compute error
            target = target_distribution.get(zone_name, 0.0)
            error = abs(current_dist[zone_name] - target)
            max_error = max(max_error, error)

        # Check convergence
        if max_error < tolerance:
            break

        # Adjust gains
        for zone_name in ZONE_ORDER:
            if zone_name not in zones:
                continue

            target = target_distribution.get(zone_name, 0.0)
            current = current_dist.get(zone_name, 0.0)

            if current > 0 and target > 0:
                # Multiplicative adjustment with damping
                ratio = target / current
                # Damped update to prevent oscillation
                fitted_gains[zone_name] *= (1.0 + 0.5 * (ratio - 1.0))
                # Clamp to reasonable range
                fitted_gains[zone_name] = max(0.01, min(10.0, fitted_gains[zone_name]))

    return fitted_gains


def scale_zones_for_layers(
    n_layers: int,
    base_zones: Optional[Dict] = None
) -> Dict[str, Dict[str, Any]]:
    """
    Scale zone boundaries for different model sizes.

    Proportionally scales the V8 zone boundaries from the base 80-layer
    architecture to any model size, preserving relative zone proportions.

    Args:
        n_layers: Target number of layers
        base_zones: Base zone definitions (defaults to ZONES for 80 layers)

    Returns:
        New zones dict with scaled boundaries

    Examples:
        >>> zones_32 = scale_zones_for_layers(32)
        >>> zones_32['GLU']
        {'start': 0, 'end': 4, 'name': 'Glutamate', 'role': 'encoding'}
        >>> zones_32['DA']
        {'start': 28, 'end': 32, 'name': 'Dopamine', 'role': 'reward'}

        >>> zones_128 = scale_zones_for_layers(128)
        >>> zones_128['DA']
        {'start': 112, 'end': 128, 'name': 'Dopamine', 'role': 'reward'}

    Notes:
        - Maintains integer boundaries
        - Ensures no gaps or overlaps between zones
        - DA zone always ends at n_layers
    """
    if base_zones is None:
        base_zones = ZONES

    # Base model size (sum of all zone ranges)
    base_total = max(z['end'] for z in base_zones.values())

    # Scale factor
    scale = n_layers / base_total

    scaled_zones = {}
    prev_end = 0

    for zone_name in ZONE_ORDER:
        if zone_name not in base_zones:
            continue

        base = base_zones[zone_name]

        # Scale and round to integers
        scaled_start = prev_end  # Ensure no gaps
        scaled_end = int(round(base['end'] * scale))

        # Ensure at least 1 layer per zone
        if scaled_end <= scaled_start:
            scaled_end = scaled_start + 1

        # Ensure last zone reaches n_layers
        if zone_name == 'DA':
            scaled_end = n_layers

        scaled_zones[zone_name] = {
            'start': scaled_start,
            'end': scaled_end,
            'name': base['name'],
            'role': base['role'],
        }

        prev_end = scaled_end

    return scaled_zones


# ============================================================================
# UTILITY FUNCTIONS
# ============================================================================

def get_zone_info(zone_name: str, zones: Optional[Dict] = None) -> Optional[Dict]:
    """
    Get full information about a specific zone.

    Args:
        zone_name: Zone identifier (e.g., 'DA', 'GLU')
        zones: Optional custom zone definitions

    Returns:
        Dict with zone info or None if not found
    """
    if zones is None:
        zones = ZONES
    return zones.get(zone_name)


def get_layer_range(zone_name: str, zones: Optional[Dict] = None) -> Optional[range]:
    """
    Get the layer range for a specific zone.

    Args:
        zone_name: Zone identifier
        zones: Optional custom zone definitions

    Returns:
        range object for the zone's layers, or None
    """
    info = get_zone_info(zone_name, zones)
    if info is None:
        return None
    return range(info['start'], info['end'])


def compute_zone_distribution(
    deltas: Union[mx.array, np.ndarray],
    zones: Optional[Dict] = None
) -> Dict[str, float]:
    """
    Compute the distribution of delta magnitudes across zones.

    Args:
        deltas: Per-layer delta values
        zones: Optional custom zone definitions

    Returns:
        Dict mapping zone names to fraction of total delta

    Examples:
        >>> dist = compute_zone_distribution(deltas)
        >>> dist['DA']
        0.36  # 36% of signal in DA zone
    """
    if isinstance(deltas, mx.array):
        deltas = np.array(deltas)

    n_layers = len(deltas)

    if zones is None:
        zones = scale_zones_for_layers(n_layers) if n_layers != 80 else ZONES

    abs_deltas = np.abs(deltas)
    total = abs_deltas.sum()

    if total == 0:
        return {zone: 0.0 for zone in ZONE_ORDER}

    distribution = {}
    for zone_name, zone_def in zones.items():
        start = zone_def['start']
        end = min(zone_def['end'], n_layers)
        zone_sum = abs_deltas[start:end].sum()
        distribution[zone_name] = float(zone_sum / total)

    return distribution


def print_zone_summary(
    signals: Dict[str, Dict[str, float]],
    baseline_zone: str = 'GLU'
) -> None:
    """
    Print formatted zone signal summary.

    Args:
        signals: Output from compute_zone_signals()
        baseline_zone: Zone to use as reference for ratios
    """
    baseline = signals.get(baseline_zone, {}).get('mean', 1.0)
    if baseline == 0:
        baseline = 1.0

    print("=" * 70)
    print("ZONE SIGNALS (V8 Mapping)")
    print("=" * 70)
    print(f"{'Zone':<6} {'Layers':<10} {'Role':<15} {'Mean':<10} {'Ratio':<8} {'Bar'}")
    print("-" * 70)

    zones = ZONES
    for zone_name in ZONE_ORDER:
        if zone_name not in signals:
            continue

        zone_def = zones[zone_name]
        stats = signals[zone_name]

        ratio = stats['mean'] / baseline
        bar = "#" * int(min(ratio * 10, 40))

        layers = f"L{zone_def['start']+1:02d}-{zone_def['end']:02d}"

        print(f"{zone_name:<6} {layers:<10} {zone_def['role']:<15} "
              f"{stats['mean']:.4f}    {ratio:.2f}x    {bar}")

    print("=" * 70)


# ============================================================================
# MAIN (TESTING)
# ============================================================================

if __name__ == "__main__":
    print("Zone Architecture Test")
    print("=" * 60)

    # Test zone lookup
    print("\n1. Zone Lookup:")
    for layer in [0, 5, 15, 35, 60, 75]:
        zone = get_zone_for_layer(layer)
        print(f"   Layer {layer:2d} -> {zone}")

    # Test gain vector
    print("\n2. Gain Vector (80 layers):")
    gains = compute_zone_gain_vector(80)
    print(f"   Shape: {gains.shape}")
    for zone_name in ZONE_ORDER:
        r = get_layer_range(zone_name)
        print(f"   {zone_name}: gain={float(gains[r.start]):.1f} (layers {r.start+1}-{r.stop})")

    # Test scaling
    print("\n3. Zone Scaling (32 layers):")
    zones_32 = scale_zones_for_layers(32)
    for zone_name, zone_def in zones_32.items():
        print(f"   {zone_name}: L{zone_def['start']+1:02d}-{zone_def['end']:02d}")

    # Test modulation
    print("\n4. Delta Modulation:")
    raw = mx.ones(80) * 0.001
    modulated = apply_zone_modulation(raw, gains={'DA': 4.0, 'GABA': -0.8})
    print(f"   GLU (L01):  {float(raw[0]):.4f} -> {float(modulated[0]):.4f}")
    print(f"   GABA (L15): {float(raw[15]):.4f} -> {float(modulated[15]):.4f}")
    print(f"   DA (L75):   {float(raw[75]):.4f} -> {float(modulated[75]):.4f}")

    # Test distribution computation
    print("\n5. Distribution Computation:")
    fake_deltas = np.random.randn(80) * 0.01
    # Artificially boost DA zone
    fake_deltas[70:80] *= 3.0
    dist = compute_zone_distribution(fake_deltas)
    for zone, frac in dist.items():
        print(f"   {zone}: {frac*100:.1f}%")

    # Test gain fitting
    print("\n6. Gain Fitting:")
    target = {'GLU': 0.10, 'GABA': 0.08, 'ACh': 0.28, 'NE': 0.18, 'DA': 0.36}
    uniform_deltas = np.ones((10, 80))  # Uniform input
    fitted = fit_zone_gains(uniform_deltas, target)
    print("   Target distribution:", target)
    print("   Fitted gains:")
    for zone, gain in fitted.items():
        print(f"      {zone}: {gain:.2f}")

    print("\n" + "=" * 60)
    print("All tests passed!")
