#!/usr/bin/env python3
"""
Biological Wave Propagation Engine

Core engine that combines KV-derived connectivity, firing transforms, and
neurotransmitter zone modulation for biologically-inspired weight updates.

Key Formula:
    delta[j] = sum_i(C[i,j] * f(fire[i])) * g[j] * lr

Where:
    C[i,j] = connectivity from KV cache (alpha*VV + beta*KK + gamma*KV) * distance_decay
    f(x) = firing_transform(x) with threshold and saturation
    g[j] = zone-specific gain for layer j

Usage:
    from bio_propagate import BiologicalPropagator, BioParams

    propagator = BiologicalPropagator(BioParams(lr=1e-6))
    total_delta, deltas = propagator.propagate(cache)
    analysis = propagator.analyze(deltas)
"""

import os
import sys
from dataclasses import dataclass, field
from typing import Optional, Dict, Tuple, List, Any

# Add Eigen to path for MLX
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import numpy as np
import mlx.core as mx


# ============================================================================
# ZONE DEFINITIONS (V8 Neurotransmitter Mapping)
# ============================================================================

# Standard V8 zone mappings for 80-layer models
ZONE_DEFINITIONS = {
    'GLU': {'layers': range(0, 10), 'description': 'Glutamate - early feature extraction'},
    'GABA': {'layers': range(10, 20), 'description': 'GABA - inhibitory regulation'},
    'ACh': {'layers': range(20, 50), 'description': 'Acetylcholine - attention/memory'},
    'NE': {'layers': range(50, 70), 'description': 'Norepinephrine - arousal/alertness'},
    'DA': {'layers': range(70, 80), 'description': 'Dopamine - reward/learning signal'},
}

# Default zone gains (multiplicative factors)
DEFAULT_ZONE_GAINS = {
    'GLU': 1.0,   # Standard gain for early layers
    'GABA': 0.8,  # Slightly reduced (inhibitory)
    'ACh': 1.2,   # Enhanced for attention
    'NE': 1.1,    # Moderate enhancement
    'DA': 1.5,    # Strong enhancement for learning
}


# ============================================================================
# PARAMETERS
# ============================================================================

@dataclass
class BioParams:
    """Parameters for biological wave propagation."""

    # Connectivity weights (must sum to ~1.0)
    alpha: float = 0.3      # V-V similarity weight
    beta: float = 0.3       # K-K similarity weight
    gamma: float = 0.4      # K-V cross weight
    tau: float = 20.0       # Distance decay constant (layers)

    # Firing parameters
    threshold: float = 0.01     # Minimum activation to fire
    sharpness: float = 10.0     # Sigmoid sharpness for firing transform
    max_fire: float = 1.0       # Maximum firing rate (saturation)

    # Zone gains (None = use defaults)
    zone_gains: Optional[Dict[str, float]] = None

    # Learning rate
    lr: float = 1e-6

    # Options
    use_delta_firing: bool = False   # Use change in firing vs absolute
    delta_blend: float = 0.5         # Blend factor for delta firing
    normalize_connectivity: str = "full"  # "full", "none", or "zone" (hybrid)
    use_distance_decay: bool = True  # Apply distance-based decay

    # Adaptive gains (content-responsive)
    adaptive_gains: bool = False      # Enable signal-adaptive zone gains
    adaptive_strength: float = 1.0    # How much variance affects gains (0=none, 2=strong)

    # Granularity
    unit_type: str = "layer"  # "layer" (80 units) or "kv_head" (640 units)
    n_kv_heads: int = 8       # KV heads per layer

    def __post_init__(self):
        if self.zone_gains is None:
            self.zone_gains = DEFAULT_ZONE_GAINS.copy()


# ============================================================================
# CONNECTIVITY FUNCTIONS
# ============================================================================

def compute_vv_similarity(cache, unit_type: str = "layer", n_kv_heads: int = 8) -> mx.array:
    """
    Compute V-V similarity matrix from cache values.

    Returns: [n_units, n_units] similarity matrix
    """
    kvs = _extract_values(cache, unit_type, n_kv_heads)
    kv_stack = mx.stack(kvs)

    # Cosine similarity
    norms = mx.linalg.norm(kv_stack, axis=1, keepdims=True)
    norms = mx.maximum(norms, 1e-8)  # Avoid division by zero
    normalized = kv_stack / norms

    sim = normalized @ normalized.T
    mx.eval(sim)
    return sim


def compute_kk_similarity(cache, unit_type: str = "layer", n_kv_heads: int = 8) -> mx.array:
    """
    Compute K-K similarity matrix from cache keys.

    Returns: [n_units, n_units] similarity matrix
    """
    keys = _extract_keys(cache, unit_type, n_kv_heads)
    k_stack = mx.stack(keys)

    # Cosine similarity
    norms = mx.linalg.norm(k_stack, axis=1, keepdims=True)
    norms = mx.maximum(norms, 1e-8)
    normalized = k_stack / norms

    sim = normalized @ normalized.T
    mx.eval(sim)
    return sim


def compute_kv_cross(cache, unit_type: str = "layer", n_kv_heads: int = 8) -> mx.array:
    """
    Compute K-V cross-similarity matrix.

    This captures how keys in one layer relate to values in another,
    modeling information flow patterns.

    Returns: [n_units, n_units] cross-similarity matrix
    """
    keys = _extract_keys(cache, unit_type, n_kv_heads)
    values = _extract_values(cache, unit_type, n_kv_heads)

    k_stack = mx.stack(keys)
    v_stack = mx.stack(values)

    # Normalize
    k_norms = mx.linalg.norm(k_stack, axis=1, keepdims=True)
    v_norms = mx.linalg.norm(v_stack, axis=1, keepdims=True)
    k_norm = k_stack / mx.maximum(k_norms, 1e-8)
    v_norm = v_stack / mx.maximum(v_norms, 1e-8)

    # Cross-similarity: how well does key[i] match value[j]?
    cross = k_norm @ v_norm.T
    mx.eval(cross)
    return cross


def compute_distance_decay(n_units: int, tau: float = 20.0) -> mx.array:
    """
    Compute distance-based decay matrix.

    Models the biological principle that nearby neurons have stronger
    connections than distant ones.

    decay[i,j] = exp(-|i-j| / tau)

    Returns: [n_units, n_units] decay matrix
    """
    indices = mx.arange(n_units)
    i = indices.reshape(-1, 1)
    j = indices.reshape(1, -1)

    distance = mx.abs(i - j).astype(mx.float32)
    decay = mx.exp(-distance / tau)
    mx.eval(decay)
    return decay


def compute_connectivity(
    cache,
    alpha: float = 0.3,
    beta: float = 0.3,
    gamma: float = 0.4,
    tau: float = 20.0,
    use_distance_decay: bool = True,
    normalize: str = "full",
    unit_type: str = "layer",
    n_kv_heads: int = 8
) -> mx.array:
    """
    Compute full biological connectivity matrix.

    C = (alpha * VV + beta * KK + gamma * KV) * distance_decay

    Args:
        cache: KV cache from model
        alpha: Weight for V-V similarity
        beta: Weight for K-K similarity
        gamma: Weight for K-V cross-similarity
        tau: Distance decay constant
        use_distance_decay: Whether to apply distance decay
        normalize: Normalization mode:
            - "full": Row-normalize entire matrix (stable but fixed amplification)
            - "none": No normalization (connectivity magnitude affects learning)
            - "zone": Normalize within zones only (hybrid approach)
        unit_type: "layer" or "kv_head"
        n_kv_heads: Number of KV heads per layer

    Returns:
        [n_units, n_units] connectivity matrix
    """
    # Compute component similarities
    vv = compute_vv_similarity(cache, unit_type, n_kv_heads)
    kk = compute_kk_similarity(cache, unit_type, n_kv_heads)
    kv = compute_kv_cross(cache, unit_type, n_kv_heads)

    # Weighted combination
    C = alpha * vv + beta * kk + gamma * kv

    # Apply distance decay
    if use_distance_decay:
        n_units = C.shape[0]
        decay = compute_distance_decay(n_units, tau)
        C = C * decay

    # Normalization modes
    if normalize == "full" or normalize is True:
        # Row normalize (each source sums to 1) - STABLE but fixed amplification
        row_sums = mx.sum(C, axis=1, keepdims=True)
        row_sums = mx.maximum(row_sums, 1e-8)
        C = C / row_sums
    elif normalize == "zone":
        # Normalize within zones only - HYBRID approach
        C = _normalize_by_zone(C, unit_type, n_kv_heads)
    # else normalize == "none" or False: no normalization

    mx.eval(C)
    return C


def _normalize_by_zone(C: mx.array, unit_type: str, n_kv_heads: int) -> mx.array:
    """
    Normalize connectivity within zones, not globally.

    This allows connectivity magnitude to vary BETWEEN zones
    while maintaining stability WITHIN each zone.
    """
    n_units = C.shape[0]
    n_layers = n_units if unit_type == "layer" else n_units // n_kv_heads

    # Convert to numpy for zone-wise operations
    C_np = np.array(C)

    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        # Get indices for this zone
        if unit_type == "layer":
            zone_indices = [i for i in zone_info['layers'] if i < n_layers]
        else:
            zone_indices = []
            for l in zone_info['layers']:
                if l < n_layers:
                    zone_indices.extend(range(l * n_kv_heads, (l + 1) * n_kv_heads))

        if not zone_indices:
            continue

        # Normalize rows within this zone to sum to 1 (like full, but per-zone)
        for i in zone_indices:
            row_sum = np.sum(np.abs(C_np[i, :]))
            if row_sum > 1e-8:
                C_np[i, :] = C_np[i, :] / row_sum

    return mx.array(C_np)


# ============================================================================
# FIRING FUNCTIONS
# ============================================================================

def compute_raw_firing(cache, unit_type: str = "layer", n_kv_heads: int = 8) -> mx.array:
    """
    Compute raw firing magnitudes from cache values.

    Returns: [n_units] array of raw activation magnitudes
    """
    if unit_type == "layer":
        return _compute_firing_layer(cache)
    else:
        return _compute_firing_kv_head(cache, n_kv_heads)


def firing_transform(
    raw: mx.array,
    threshold: float = 0.01,
    sharpness: float = 10.0,
    max_fire: float = 1.0
) -> mx.array:
    """
    Transform raw firing to biological firing rate.

    Uses soft thresholding with saturation:
        f(x) = max_fire * sigmoid(sharpness * (x - threshold))

    This models:
        - Threshold: minimum activation needed to fire
        - Sharpness: how quickly firing rate increases above threshold
        - Saturation: maximum firing rate

    Args:
        raw: Raw activation magnitudes
        threshold: Firing threshold
        sharpness: Sigmoid steepness
        max_fire: Maximum firing rate

    Returns:
        Transformed firing rates
    """
    # Shifted sigmoid
    x = sharpness * (raw - threshold)
    sigmoid = 1.0 / (1.0 + mx.exp(-x))

    # Scale to max firing rate
    fire = max_fire * sigmoid

    # Hard zero below threshold (optional, for true sparsity)
    # fire = mx.where(raw < threshold * 0.5, mx.zeros_like(fire), fire)

    mx.eval(fire)
    return fire


def compute_delta_firing(fire_before: mx.array, fire_after: mx.array, blend: float = 0.5) -> mx.array:
    """
    Compute delta firing: emphasize change in activation.

    This models the biological principle that neurons respond more
    to change than to absolute levels (adaptation).

    Args:
        fire_before: Previous firing rates
        fire_after: Current firing rates
        blend: Blend factor (0 = only absolute, 1 = only delta)

    Returns:
        Blended firing signal
    """
    delta = mx.abs(fire_after - fire_before)
    blended = fire_after * (1 - blend) + delta * blend
    mx.eval(blended)
    return blended


# ============================================================================
# ZONE MODULATION
# ============================================================================

def get_zone_for_layer(layer_idx: int, n_layers: int = 80) -> str:
    """Get the zone name for a given layer index."""
    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        if layer_idx in zone_info['layers']:
            return zone_name
    return 'unknown'


def compute_zone_gains(
    n_units: int,
    zone_gains: Dict[str, float],
    unit_type: str = "layer",
    n_kv_heads: int = 8
) -> mx.array:
    """
    Compute per-unit gain factors based on zone membership.

    Args:
        n_units: Total number of units
        zone_gains: Dict mapping zone names to gain factors
        unit_type: "layer" or "kv_head"
        n_kv_heads: KV heads per layer

    Returns:
        [n_units] array of gain factors
    """
    n_layers = n_units if unit_type == "layer" else n_units // n_kv_heads

    # Use numpy array for in-place indexing, then convert to MLX
    gains_np = np.ones(n_units, dtype=np.float32)

    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        gain = zone_gains.get(zone_name, 1.0)
        for layer_idx in zone_info['layers']:
            if layer_idx >= n_layers:
                continue
            if unit_type == "layer":
                gains_np[layer_idx] = gain
            else:
                for h in range(n_kv_heads):
                    idx = layer_idx * n_kv_heads + h
                    if idx < n_units:
                        gains_np[idx] = gain

    gains = mx.array(gains_np)
    mx.eval(gains)
    return gains


def compute_adaptive_gains(
    fire: mx.array,
    base_gains: Dict[str, float],
    strength: float = 1.0,
    unit_type: str = "layer",
    n_kv_heads: int = 8
) -> mx.array:
    """
    Compute content-adaptive zone gains based on firing variance.

    Zones with high variance (actively processing) get boosted.
    Zones with low variance (steady state) get dampened.

    This makes propagation content-responsive - different prompts
    will have different gain profiles.

    Args:
        fire: Firing rates per unit
        base_gains: Static zone gains (the baseline)
        strength: How much variance affects gains (0=none, 2=strong)
        unit_type: "layer" or "kv_head"
        n_kv_heads: KV heads per layer

    Returns:
        [n_units] array of adaptive gain factors
    """
    n_units = len(fire)
    n_layers = n_units if unit_type == "layer" else n_units // n_kv_heads
    fire_np = np.array(fire)

    # Compute per-zone statistics
    zone_stats = {}
    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        if unit_type == "layer":
            indices = [i for i in zone_info['layers'] if i < n_layers]
        else:
            indices = []
            for l in zone_info['layers']:
                if l < n_layers:
                    indices.extend(range(l * n_kv_heads, (l + 1) * n_kv_heads))

        if indices:
            zone_fire = fire_np[indices]
            zone_stats[zone_name] = {
                'mean': np.mean(zone_fire),
                'std': np.std(zone_fire),
                'cv': np.std(zone_fire) / (np.mean(zone_fire) + 1e-8),  # Coefficient of variation
            }
        else:
            zone_stats[zone_name] = {'mean': 0, 'std': 0, 'cv': 0}

    # Global CV for normalization
    all_cvs = [s['cv'] for s in zone_stats.values() if s['cv'] > 0]
    mean_cv = np.mean(all_cvs) if all_cvs else 1.0

    # Compute adaptive multipliers based on CV
    # High CV = high variance = active processing = boost
    # Low CV = low variance = steady state = dampen
    adaptive_multipliers = {}
    for zone_name, stats in zone_stats.items():
        # Ratio of zone CV to mean CV
        if mean_cv > 1e-8:
            cv_ratio = stats['cv'] / mean_cv
        else:
            cv_ratio = 1.0

        # Apply strength scaling: multiplier = 1 + strength * (cv_ratio - 1)
        # When strength=0: multiplier = 1 (no adaptation)
        # When strength=1: multiplier = cv_ratio
        # When strength=2: multiplier = 1 + 2*(cv_ratio - 1)
        multiplier = 1.0 + strength * (cv_ratio - 1.0)

        # Clamp to reasonable range [0.2, 3.0]
        multiplier = max(0.2, min(3.0, multiplier))
        adaptive_multipliers[zone_name] = multiplier

    # Build gain array
    gains_np = np.ones(n_units, dtype=np.float32)

    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        base_gain = base_gains.get(zone_name, 1.0)
        adaptive_mult = adaptive_multipliers.get(zone_name, 1.0)
        final_gain = base_gain * adaptive_mult

        for layer_idx in zone_info['layers']:
            if layer_idx >= n_layers:
                continue
            if unit_type == "layer":
                gains_np[layer_idx] = final_gain
            else:
                for h in range(n_kv_heads):
                    idx = layer_idx * n_kv_heads + h
                    if idx < n_units:
                        gains_np[idx] = final_gain

    return mx.array(gains_np), adaptive_multipliers


def analyze_by_zone(
    deltas: mx.array,
    unit_type: str = "layer",
    n_kv_heads: int = 8
) -> Dict[str, Dict[str, float]]:
    """
    Analyze deltas by neurotransmitter zone.

    Returns dict with per-zone statistics:
        - mean: mean delta
        - sum: sum of absolute deltas
        - max: maximum delta
        - min: minimum delta
        - std: standard deviation
    """
    deltas_np = np.array(deltas) if isinstance(deltas, mx.array) else deltas

    analysis = {}
    for zone_name, zone_info in ZONE_DEFINITIONS.items():
        if unit_type == "layer":
            indices = list(zone_info['layers'])
        else:
            indices = []
            for l in zone_info['layers']:
                indices.extend(range(l * n_kv_heads, (l + 1) * n_kv_heads))

        # Filter valid indices
        indices = [i for i in indices if i < len(deltas_np)]

        if indices:
            zone_vals = deltas_np[indices]
            analysis[zone_name] = {
                'mean': float(np.mean(zone_vals)),
                'sum': float(np.sum(np.abs(zone_vals))),
                'max': float(np.max(zone_vals)),
                'min': float(np.min(zone_vals)),
                'std': float(np.std(zone_vals)),
                'n_units': len(indices),
            }
        else:
            analysis[zone_name] = {
                'mean': 0.0, 'sum': 0.0, 'max': 0.0, 'min': 0.0, 'std': 0.0, 'n_units': 0
            }

    return analysis


# ============================================================================
# HELPER FUNCTIONS
# ============================================================================

def _extract_values(cache, unit_type: str, n_kv_heads: int) -> List[mx.array]:
    """Extract normalized value vectors from cache."""
    values = []

    for lc in cache:
        offset = lc.offset
        if offset == 0:
            if unit_type == "layer":
                values.append(mx.zeros(128))
            else:
                for _ in range(n_kv_heads):
                    values.append(mx.zeros(128))
            continue

        v = lc.values[0, :, :offset, :]

        if unit_type == "layer":
            v_flat = v.reshape(-1).astype(mx.float32)
            norm = mx.linalg.norm(v_flat)
            values.append(v_flat / norm if norm > 0 else v_flat)
        else:
            for h in range(n_kv_heads):
                hv = v[h].reshape(-1).astype(mx.float32)
                norm = mx.linalg.norm(hv)
                values.append(hv / norm if norm > 0 else hv)

    return values


def _extract_keys(cache, unit_type: str, n_kv_heads: int) -> List[mx.array]:
    """Extract normalized key vectors from cache."""
    keys = []

    for lc in cache:
        offset = lc.offset
        if offset == 0:
            if unit_type == "layer":
                keys.append(mx.zeros(128))
            else:
                for _ in range(n_kv_heads):
                    keys.append(mx.zeros(128))
            continue

        k = lc.keys[0, :, :offset, :]

        if unit_type == "layer":
            k_flat = k.reshape(-1).astype(mx.float32)
            norm = mx.linalg.norm(k_flat)
            keys.append(k_flat / norm if norm > 0 else k_flat)
        else:
            for h in range(n_kv_heads):
                hk = k[h].reshape(-1).astype(mx.float32)
                norm = mx.linalg.norm(hk)
                keys.append(hk / norm if norm > 0 else hk)

    return keys


def _compute_firing_layer(cache) -> mx.array:
    """Compute firing per layer."""
    n = len(cache)
    # Use numpy for in-place indexing, then convert to MLX
    fire_np = np.zeros(n, dtype=np.float32)

    for i, lc in enumerate(cache):
        offset = lc.offset
        if offset == 0:
            continue
        v = lc.values[0, :, :offset, :].reshape(-1).astype(mx.float32)
        fire_np[i] = float(mx.mean(mx.abs(v)))

    fire = mx.array(fire_np)
    mx.eval(fire)
    return fire


def _compute_firing_kv_head(cache, n_kv_heads: int) -> mx.array:
    """Compute firing per KV head."""
    n_layers = len(cache)
    # Use numpy for in-place indexing, then convert to MLX
    fire_np = np.zeros(n_layers * n_kv_heads, dtype=np.float32)

    for layer_idx, lc in enumerate(cache):
        offset = lc.offset
        if offset == 0:
            continue

        v = lc.values[0, :, :offset, :]
        for head_idx in range(n_kv_heads):
            head_v = v[head_idx, :, :].reshape(-1).astype(mx.float32)
            idx = layer_idx * n_kv_heads + head_idx
            fire_np[idx] = float(mx.mean(mx.abs(head_v)))

    fire = mx.array(fire_np)
    mx.eval(fire)
    return fire


# ============================================================================
# MAIN PROPAGATOR CLASS
# ============================================================================

class BiologicalPropagator:
    """
    Biological wave propagation with KV-derived connectivity.

    Key formula:
        delta[j] = sum_i(C[i,j] * f(fire[i])) * g[j] * lr

    Where:
        C[i,j] = connectivity from KV cache (alpha*VV + beta*KK + gamma*KV) * distance_decay
        f(x) = firing_transform(x) with threshold and saturation
        g[j] = zone-specific gain for layer j

    Example usage:
        propagator = BiologicalPropagator(BioParams(lr=1e-6))
        total_delta, deltas = propagator.propagate(cache)
        analysis = propagator.analyze(deltas)
    """

    def __init__(self, params: BioParams = None):
        self.params = params or BioParams()
        self.fire_history: List[mx.array] = []
        self._cached_connectivity = None
        self._last_cache_offset = None

    def compute_connectivity(self, cache) -> mx.array:
        """
        Compute biological connectivity matrix from KV cache.

        Uses cached result if cache offset hasn't changed.
        """
        current_offset = cache[0].offset if cache else 0

        # Use cached connectivity if cache hasn't changed
        # Also invalidate if normalization mode changed
        if (self._cached_connectivity is not None and
            self._last_cache_offset == current_offset):
            return self._cached_connectivity

        # Handle both old bool and new str normalize_connectivity
        normalize_mode = self.params.normalize_connectivity
        if normalize_mode is True:
            normalize_mode = "full"
        elif normalize_mode is False:
            normalize_mode = "none"

        C = compute_connectivity(
            cache,
            alpha=self.params.alpha,
            beta=self.params.beta,
            gamma=self.params.gamma,
            tau=self.params.tau,
            use_distance_decay=self.params.use_distance_decay,
            normalize=normalize_mode,
            unit_type=self.params.unit_type,
            n_kv_heads=self.params.n_kv_heads
        )

        self._cached_connectivity = C
        self._last_cache_offset = current_offset
        return C

    def compute_firing(self, cache) -> mx.array:
        """Compute transformed firing magnitudes."""
        raw = compute_raw_firing(
            cache,
            unit_type=self.params.unit_type,
            n_kv_heads=self.params.n_kv_heads
        )

        fire = firing_transform(
            raw,
            threshold=self.params.threshold,
            sharpness=self.params.sharpness,
            max_fire=self.params.max_fire
        )

        return fire

    def propagate(
        self,
        cache,
        apply_to_model: bool = False,
        model: Any = None
    ) -> Tuple[float, mx.array]:
        """
        Execute biological wave propagation.

        Args:
            cache: KV cache from model
            apply_to_model: if True, apply deltas to LoRA weights
            model: required if apply_to_model=True

        Returns:
            total_delta: sum of absolute deltas
            deltas: per-layer delta array
        """
        # 1. Compute connectivity C
        C = self.compute_connectivity(cache)

        # 2. Compute firing f
        fire = self.compute_firing(cache)

        # 3. Handle delta firing if enabled
        if self.params.use_delta_firing and self.fire_history:
            fire_before = self.fire_history[-1]
            if len(fire_before) == len(fire):
                fire = compute_delta_firing(
                    fire_before,
                    fire,
                    blend=self.params.delta_blend
                )

        # 4. Base propagation: C @ fire
        # This computes how much each unit receives from the network
        delta_base = C @ fire

        # 5. Apply zone modulation (static or adaptive)
        n_units = len(delta_base)

        if self.params.adaptive_gains:
            # Content-responsive: gains depend on signal variance
            zone_gains, self._adaptive_multipliers = compute_adaptive_gains(
                fire,
                self.params.zone_gains,
                strength=self.params.adaptive_strength,
                unit_type=self.params.unit_type,
                n_kv_heads=self.params.n_kv_heads
            )
        else:
            # Static gains
            zone_gains = compute_zone_gains(
                n_units,
                self.params.zone_gains,
                unit_type=self.params.unit_type,
                n_kv_heads=self.params.n_kv_heads
            )
            self._adaptive_multipliers = None

        deltas = delta_base * zone_gains

        # 6. Scale by learning rate
        deltas = deltas * self.params.lr
        mx.eval(deltas)

        # 7. Optionally apply to model
        if apply_to_model and model is not None:
            self._apply_deltas_to_model(deltas, model)

        # 8. Store firing for delta mode
        self.fire_history.append(fire)
        if len(self.fire_history) > 10:  # Keep last 10
            self.fire_history = self.fire_history[-10:]

        total_delta = float(mx.sum(mx.abs(deltas)))
        return total_delta, deltas

    def analyze(self, deltas: mx.array) -> Dict:
        """
        Analyze propagation results by zone.

        Returns:
            Dict with:
                - zone_stats: per-zone statistics
                - top_layers: list of (layer_idx, delta) sorted by magnitude
                - total_delta: sum of absolute deltas
                - da_glu_ratio: DA zone sum / GLU zone sum
        """
        zone_stats = analyze_by_zone(
            deltas,
            unit_type=self.params.unit_type,
            n_kv_heads=self.params.n_kv_heads
        )

        deltas_np = np.array(deltas) if isinstance(deltas, mx.array) else deltas

        # Top layers
        if self.params.unit_type == "layer":
            sorted_idx = np.argsort(np.abs(deltas_np))[::-1]
            top_layers = [(int(i), float(deltas_np[i])) for i in sorted_idx[:10]]
        else:
            n_layers = len(deltas_np) // self.params.n_kv_heads
            layer_sums = np.zeros(n_layers)
            for i in range(n_layers):
                start = i * self.params.n_kv_heads
                end = start + self.params.n_kv_heads
                layer_sums[i] = np.abs(deltas_np[start:end]).sum()
            sorted_idx = np.argsort(layer_sums)[::-1]
            top_layers = [(int(i), float(layer_sums[i])) for i in sorted_idx[:10]]

        # DA/GLU ratio
        da_sum = zone_stats.get('DA', {}).get('sum', 0)
        glu_sum = zone_stats.get('GLU', {}).get('sum', 0)
        da_glu_ratio = da_sum / glu_sum if glu_sum > 0 else 0

        return {
            'zone_stats': zone_stats,
            'top_layers': top_layers,
            'total_delta': float(np.abs(deltas_np).sum()),
            'da_glu_ratio': da_glu_ratio,
        }

    def _apply_deltas_to_model(self, deltas: mx.array, model):
        """Apply deltas to LoRA weights."""
        deltas_np = np.array(deltas)

        for idx, layer in enumerate(model.model.layers):
            if self.params.unit_type == "layer":
                d = float(deltas_np[idx])
            else:
                # Sum head deltas for layer
                start = idx * self.params.n_kv_heads
                end = start + self.params.n_kv_heads
                d = float(np.sum(deltas_np[start:end]))

            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    proj.lora_a = proj.lora_a + d
                    proj.lora_b = proj.lora_b + d

    def reset(self):
        """Reset internal state."""
        self.fire_history = []
        self._cached_connectivity = None
        self._last_cache_offset = None


# ============================================================================
# COMPARISON UTILITIES
# ============================================================================

def compare_propagation_methods(
    cache,
    model,
    params: BioParams = None
) -> Dict:
    """
    Compare biological propagation vs linear (current) method.

    Args:
        cache: KV cache from model
        model: The model (for layer count)
        params: Optional BioParams, uses defaults if None

    Returns:
        Comparison dict with:
            - total_delta for each method
            - per-zone distribution for each
            - correlation between methods
            - top layers for each
    """
    params = params or BioParams()

    # Biological propagation
    bio_propagator = BiologicalPropagator(params)
    bio_total, bio_deltas = bio_propagator.propagate(cache)
    bio_analysis = bio_propagator.analyze(bio_deltas)

    # Linear propagation (simple similarity * firing)
    kvs = _extract_values(cache, params.unit_type, params.n_kv_heads)
    kv_stack = mx.stack(kvs)
    linear_sim = kv_stack @ kv_stack.T

    fire = compute_raw_firing(cache, params.unit_type, params.n_kv_heads)
    linear_deltas = linear_sim @ fire * params.lr
    mx.eval(linear_deltas)

    linear_total = float(mx.sum(mx.abs(linear_deltas)))
    linear_analysis = {
        'zone_stats': analyze_by_zone(linear_deltas, params.unit_type, params.n_kv_heads)
    }

    # Correlation between methods
    bio_np = np.array(bio_deltas)
    linear_np = np.array(linear_deltas)

    if np.std(bio_np) > 0 and np.std(linear_np) > 0:
        correlation = float(np.corrcoef(bio_np, linear_np)[0, 1])
    else:
        correlation = 0.0

    # Find differing layers (biggest difference between methods)
    diff = np.abs(bio_np - linear_np)
    diff_idx = np.argsort(diff)[::-1]
    differing_layers = [(int(i), float(diff[i])) for i in diff_idx[:10]]

    return {
        'biological': {
            'total_delta': bio_total,
            'zone_stats': bio_analysis['zone_stats'],
            'top_layers': bio_analysis['top_layers'],
            'da_glu_ratio': bio_analysis['da_glu_ratio'],
        },
        'linear': {
            'total_delta': linear_total,
            'zone_stats': linear_analysis['zone_stats'],
            'da_glu_ratio': (
                linear_analysis['zone_stats'].get('DA', {}).get('sum', 0) /
                max(linear_analysis['zone_stats'].get('GLU', {}).get('sum', 0), 1e-8)
            ),
        },
        'comparison': {
            'correlation': correlation,
            'differing_layers': differing_layers,
            'bio_total_vs_linear': bio_total / max(linear_total, 1e-8),
        }
    }


def create_sweep_configs() -> List[BioParams]:
    """
    Create a list of BioParams configurations for parameter sweeping.

    Returns:
        List of BioParams with varied settings
    """
    configs = []

    # Learning rate sweep
    for lr in [1e-7, 1e-6, 1e-5, 5e-5]:
        configs.append(BioParams(lr=lr))

    # Connectivity weight sweeps
    configs.append(BioParams(alpha=0.5, beta=0.3, gamma=0.2))  # More V-V
    configs.append(BioParams(alpha=0.2, beta=0.5, gamma=0.3))  # More K-K
    configs.append(BioParams(alpha=0.2, beta=0.2, gamma=0.6))  # More cross

    # Distance decay sweeps
    for tau in [10.0, 20.0, 40.0, 80.0]:
        configs.append(BioParams(tau=tau))

    # Firing threshold sweeps
    for threshold in [0.005, 0.01, 0.02, 0.05]:
        configs.append(BioParams(threshold=threshold))

    # Zone gain variations
    high_da = DEFAULT_ZONE_GAINS.copy()
    high_da['DA'] = 2.0
    configs.append(BioParams(zone_gains=high_da))

    low_glu = DEFAULT_ZONE_GAINS.copy()
    low_glu['GLU'] = 0.5
    configs.append(BioParams(zone_gains=low_glu))

    # Delta firing
    configs.append(BioParams(use_delta_firing=True, delta_blend=0.3))
    configs.append(BioParams(use_delta_firing=True, delta_blend=0.7))

    # Granularity
    configs.append(BioParams(unit_type="kv_head"))

    return configs


# ============================================================================
# CLI INTERFACE
# ============================================================================

def main():
    """CLI for testing biological propagation."""
    import argparse

    parser = argparse.ArgumentParser(description="Biological Wave Propagation Engine")
    parser.add_argument("--model", default="mlx-community/Llama-3.3-70B-Instruct-4bit",
                       help="Model path")
    parser.add_argument("--lr", type=float, default=1e-6, help="Learning rate")
    parser.add_argument("--alpha", type=float, default=0.3, help="V-V weight")
    parser.add_argument("--beta", type=float, default=0.3, help="K-K weight")
    parser.add_argument("--gamma", type=float, default=0.4, help="K-V weight")
    parser.add_argument("--tau", type=float, default=20.0, help="Distance decay")
    parser.add_argument("--threshold", type=float, default=0.01, help="Fire threshold")
    parser.add_argument("--prompt", default="What is consciousness?", help="Test prompt")
    parser.add_argument("--compare", action="store_true", help="Compare with linear method")
    args = parser.parse_args()

    # Import MLX model loading
    from mlx_lm import load
    from mlx_lm.tuner import linear_to_lora_layers

    print(f"Loading model: {args.model}")
    model, tokenizer = load(args.model)
    n_layers = len(model.model.layers)
    print(f"Model loaded: {n_layers} layers")

    # Initialize LoRA
    linear_to_lora_layers(model, n_layers, {
        "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
    })

    # Create cache and run inference
    cache = model.make_cache()
    prompt = f"<|start_header_id|>user<|end_header_id|>\n\n{args.prompt}<|eot_id|><|start_header_id|>assistant<|end_header_id|>\n\n"
    tokens = mx.array([tokenizer.encode(prompt)])

    print(f"Processing prompt: {args.prompt}")
    logits = model(tokens, cache=cache)
    mx.eval(logits, cache)
    print(f"Cache populated: {cache[0].offset} tokens")

    # Create parameters
    params = BioParams(
        lr=args.lr,
        alpha=args.alpha,
        beta=args.beta,
        gamma=args.gamma,
        tau=args.tau,
        threshold=args.threshold,
    )

    # Run propagation
    propagator = BiologicalPropagator(params)
    total_delta, deltas = propagator.propagate(cache)
    analysis = propagator.analyze(deltas)

    print(f"\n{'='*60}")
    print("BIOLOGICAL PROPAGATION RESULTS")
    print(f"{'='*60}")
    print(f"Total Delta: {total_delta:.4e}")
    print(f"DA/GLU Ratio: {analysis['da_glu_ratio']:.2f}x")
    print(f"\nTop Layers:")
    for layer_idx, delta_val in analysis['top_layers'][:5]:
        zone = get_zone_for_layer(layer_idx)
        print(f"  L{layer_idx+1} ({zone}): {delta_val:.4e}")

    print(f"\nZone Statistics:")
    for zone_name in ['GLU', 'GABA', 'ACh', 'NE', 'DA']:
        stats = analysis['zone_stats'].get(zone_name, {})
        print(f"  {zone_name:5}: sum={stats.get('sum', 0):.4e}  mean={stats.get('mean', 0):.4e}")

    if args.compare:
        print(f"\n{'='*60}")
        print("COMPARISON: Biological vs Linear")
        print(f"{'='*60}")

        comparison = compare_propagation_methods(cache, model, params)

        print(f"Biological total: {comparison['biological']['total_delta']:.4e}")
        print(f"Linear total:     {comparison['linear']['total_delta']:.4e}")
        print(f"Correlation:      {comparison['comparison']['correlation']:.4f}")
        print(f"Bio/Linear ratio: {comparison['comparison']['bio_total_vs_linear']:.2f}x")


if __name__ == "__main__":
    main()
