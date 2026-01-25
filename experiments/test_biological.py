#!/usr/bin/env python3
"""
Test Suite for Biological Wave Propagation

Validates the biological propagation modules:
- biological.py: KV-derived connectivity computation
- firing.py: Biological firing transformations
- zones.py: Zone-specific gain modulation
- bio_propagate.py: Full propagation engine

Usage:
    python3 test_biological.py           # Run all tests
    python3 test_biological.py -v        # Verbose output
    python3 test_biological.py --quick   # Skip integration tests

Exit codes:
    0 = All tests passed
    1 = Tests failed
"""

import os
import sys
from dataclasses import dataclass
from typing import List, Optional

sys.path.insert(0, os.path.expanduser("~/Eigen"))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import numpy as np
import mlx.core as mx


# ============================================================================
# MOCK CACHE FOR TESTING
# ============================================================================

@dataclass
class MockLayerCache:
    """Mock KV cache layer for testing without a real model."""
    keys: mx.array
    values: mx.array
    offset: int


def create_mock_cache(
    n_layers: int = 80,
    n_kv_heads: int = 8,
    seq_len: int = 32,
    head_dim: int = 128,
    seed: int = 42
) -> List[MockLayerCache]:
    """
    Create a mock KV cache with structured patterns for testing.

    The mock cache has layer-dependent patterns to ensure connectivity
    matrices show meaningful structure (not just noise).
    """
    np.random.seed(seed)

    cache = []
    for layer_idx in range(n_layers):
        # Create layer-dependent patterns
        # Keys vary with sine pattern across layers
        k_base = np.sin(np.arange(head_dim) * (layer_idx + 1) / n_layers * np.pi)
        k_base = np.tile(k_base, (n_kv_heads, seq_len, 1))
        k = k_base + np.random.randn(n_kv_heads, seq_len, head_dim) * 0.1

        # Values vary with cosine pattern
        v_base = np.cos(np.arange(head_dim) * (layer_idx + 1) / n_layers * np.pi)
        v_base = np.tile(v_base, (n_kv_heads, seq_len, 1))
        v = v_base + np.random.randn(n_kv_heads, seq_len, head_dim) * 0.1

        # Add batch dimension [1, n_kv_heads, seq_len, head_dim]
        k = mx.array(k.reshape(1, n_kv_heads, seq_len, head_dim).astype(np.float32))
        v = mx.array(v.reshape(1, n_kv_heads, seq_len, head_dim).astype(np.float32))

        cache.append(MockLayerCache(keys=k, values=v, offset=seq_len))

    return cache


def create_empty_cache(n_layers: int = 80) -> List[MockLayerCache]:
    """Create an empty cache (offset=0) for edge case testing."""
    cache = []
    for _ in range(n_layers):
        k = mx.zeros((1, 8, 1, 128))
        v = mx.zeros((1, 8, 1, 128))
        cache.append(MockLayerCache(keys=k, values=v, offset=0))
    return cache


# ============================================================================
# TEST: firing.py
# ============================================================================

def test_firing_threshold():
    """Test firing threshold function."""
    from experiments.firing import firing_threshold

    fire = mx.array([0.005, 0.01, 0.015, 0.02, 0.1, 0.5])

    # Test with threshold = 0.01
    result = firing_threshold(fire, threshold=0.01)
    result_np = np.array(result)

    # Below threshold should be zero
    assert result_np[0] == 0.0, "Below-threshold value should be zero"

    # At threshold - behavior depends on implementation (> vs >=)
    # Just ensure it's either 0 or the original value

    # Above threshold should pass through
    assert result_np[3] == 0.02, f"Above-threshold value should pass through, got {result_np[3]}"
    assert result_np[4] == 0.1, f"Above-threshold value should pass through, got {result_np[4]}"

    print("  firing_threshold: PASSED")


def test_firing_saturation():
    """Test firing saturation function."""
    from experiments.firing import firing_saturation

    fire = mx.array([0.01, 0.1, 0.5, 1.0, 2.0, 10.0])
    result = firing_saturation(fire, max_fire=1.0, sharpness=10.0)
    result_np = np.array(result)

    # All values should be in [0, max_fire]
    assert np.all(result_np >= 0), "Saturation should produce non-negative values"
    assert np.all(result_np <= 1.0), "Saturation should not exceed max_fire"

    # Should be monotonically increasing
    for i in range(len(result_np) - 1):
        assert result_np[i] <= result_np[i+1], "Saturation should be monotonically increasing"

    # Large inputs should approach max_fire
    assert result_np[-1] > 0.99, f"Large input should saturate near max_fire, got {result_np[-1]}"

    print("  firing_saturation: PASSED")


def test_firing_transform():
    """Test combined firing transform."""
    from experiments.firing import firing_transform, create_firing_params

    fire = mx.array([0.005, 0.015, 0.05, 0.1, 0.5, 1.0])
    params = create_firing_params(threshold=0.01, sharpness=10.0, max_fire=1.0)

    result = firing_transform(fire, params)
    result_np = np.array(result)

    # Below threshold should be zero
    assert result_np[0] == 0.0, "Below-threshold should be zero after transform"

    # Above threshold should be positive
    assert result_np[2] > 0, "Above-threshold should be positive"

    # Should be bounded
    assert np.all(result_np <= 1.0), "Transform should not exceed max_fire"

    print("  firing_transform: PASSED")


def test_delta_firing():
    """Test delta firing computation."""
    from experiments.firing import compute_delta_firing

    before = mx.array([0.1, 0.2, 0.3, 0.5, 0.8])
    after = mx.array([0.15, 0.1, 0.4, 0.5, 0.6])

    # Test pure absolute (blend=0)
    result_abs = compute_delta_firing(before, after, blend=0.0)
    assert np.allclose(np.array(result_abs), np.array(after)), "blend=0 should return after values"

    # Test pure delta (blend=1)
    result_delta = compute_delta_firing(before, after, blend=1.0)
    expected_delta = np.abs(np.array(after) - np.array(before))
    assert np.allclose(np.array(result_delta), expected_delta), "blend=1 should return pure delta"

    # Test blended (blend=0.5)
    result_blend = compute_delta_firing(before, after, blend=0.5)
    expected_blend = 0.5 * np.array(after) + 0.5 * expected_delta
    assert np.allclose(np.array(result_blend), expected_blend, atol=1e-6), "blend=0.5 should be average"

    print("  compute_delta_firing: PASSED")


def test_firing_with_cache():
    """Test firing computation from mock cache."""
    from experiments.firing import compute_raw_firing_layer, compute_raw_firing_head

    cache = create_mock_cache(n_layers=16, seq_len=8)

    # Test layer-level firing
    fire_layer = compute_raw_firing_layer(cache)
    assert fire_layer.shape == (16,), f"Expected shape (16,), got {fire_layer.shape}"
    assert np.all(np.array(fire_layer) >= 0), "Firing should be non-negative"
    assert np.any(np.array(fire_layer) > 0), "Firing should have non-zero values"

    # Test head-level firing
    fire_head = compute_raw_firing_head(cache, n_kv_heads=8)
    assert fire_head.shape == (16 * 8,), f"Expected shape (128,), got {fire_head.shape}"
    assert np.all(np.array(fire_head) >= 0), "Head firing should be non-negative"

    print("  compute_raw_firing (layer/head): PASSED")


def run_firing_tests():
    """Run all firing module tests."""
    print("\n" + "=" * 60)
    print("TESTING: firing.py")
    print("=" * 60)

    test_firing_threshold()
    test_firing_saturation()
    test_firing_transform()
    test_delta_firing()
    test_firing_with_cache()

    print("\nAll firing.py tests PASSED")


# ============================================================================
# TEST: zones.py
# ============================================================================

def test_zone_lookup():
    """Test zone lookup for layers."""
    from experiments.zones import get_zone_for_layer, ZONES, ZONE_ORDER

    # Test known layers
    assert get_zone_for_layer(0) == 'GLU', "Layer 0 should be GLU"
    assert get_zone_for_layer(5) == 'GLU', "Layer 5 should be GLU"
    assert get_zone_for_layer(10) == 'GABA', "Layer 10 should be GABA"
    assert get_zone_for_layer(15) == 'GABA', "Layer 15 should be GABA"
    assert get_zone_for_layer(25) == 'ACh', "Layer 25 should be ACh"
    assert get_zone_for_layer(55) == 'NE', "Layer 55 should be NE"
    assert get_zone_for_layer(75) == 'DA', "Layer 75 should be DA"

    # Test boundary
    assert get_zone_for_layer(79) == 'DA', "Layer 79 should be DA"

    # Test out of bounds
    assert get_zone_for_layer(100) is None, "Layer 100 should be None"

    print("  get_zone_for_layer: PASSED")


def test_zone_gain_vector():
    """Test zone gain vector computation."""
    from experiments.zones import compute_zone_gain_vector, DEFAULT_GAINS

    gains = compute_zone_gain_vector(80)

    assert gains.shape == (80,), f"Expected shape (80,), got {gains.shape}"

    # Check zone-specific gains (use approximate comparison for float precision)
    assert abs(float(gains[5]) - DEFAULT_GAINS['GLU']) < 1e-5, "GLU gain mismatch"
    assert abs(float(gains[15]) - DEFAULT_GAINS['GABA']) < 1e-5, "GABA gain mismatch"
    assert abs(float(gains[35]) - DEFAULT_GAINS['ACh']) < 1e-5, "ACh gain mismatch"
    assert abs(float(gains[60]) - DEFAULT_GAINS['NE']) < 1e-5, "NE gain mismatch"
    assert abs(float(gains[75]) - DEFAULT_GAINS['DA']) < 1e-5, "DA gain mismatch"

    # Test custom gains
    custom = compute_zone_gain_vector(80, gains={'DA': 5.0})
    assert abs(float(custom[75]) - 5.0) < 1e-5, "Custom DA gain should be 5.0"
    assert abs(float(custom[5]) - DEFAULT_GAINS['GLU']) < 1e-5, "Non-overridden gain should use default"

    print("  compute_zone_gain_vector: PASSED")


def test_zone_scaling():
    """Test zone boundary scaling for different model sizes."""
    from experiments.zones import scale_zones_for_layers

    # Test scaling to 32 layers
    zones_32 = scale_zones_for_layers(32)

    # DA should end at n_layers
    assert zones_32['DA']['end'] == 32, "DA should end at n_layers"

    # All zones should be contiguous (no gaps)
    prev_end = 0
    for zone_name in ['GLU', 'GABA', 'ACh', 'NE', 'DA']:
        assert zones_32[zone_name]['start'] == prev_end, f"Gap before {zone_name}"
        prev_end = zones_32[zone_name]['end']

    # Test scaling to 128 layers
    zones_128 = scale_zones_for_layers(128)
    assert zones_128['DA']['end'] == 128, "DA should end at 128"

    # Proportions should be roughly maintained
    # DA is 10/80 = 12.5% of layers
    da_fraction_128 = (zones_128['DA']['end'] - zones_128['DA']['start']) / 128
    assert 0.10 < da_fraction_128 < 0.15, f"DA fraction should be ~12.5%, got {da_fraction_128*100:.1f}%"

    print("  scale_zones_for_layers: PASSED")


def test_zone_modulation():
    """Test zone-specific modulation of deltas."""
    from experiments.zones import apply_zone_modulation

    raw = mx.ones(80) * 0.001

    # Test with custom gains
    modulated = apply_zone_modulation(raw, gains={'DA': 4.0, 'GABA': 0.5})

    mod_np = np.array(modulated)

    # DA zone should be amplified
    da_ratio = mod_np[75] / 0.001
    assert abs(da_ratio - 4.0) < 0.01, f"DA should be 4x, got {da_ratio}x"

    # GABA zone should be reduced
    gaba_ratio = mod_np[15] / 0.001
    assert abs(gaba_ratio - 0.5) < 0.01, f"GABA should be 0.5x, got {gaba_ratio}x"

    print("  apply_zone_modulation: PASSED")


def test_zone_distribution():
    """Test zone distribution computation."""
    from experiments.zones import compute_zone_distribution

    # Create deltas with known distribution
    deltas = np.zeros(80)
    deltas[70:80] = 0.36  # DA = 36%
    deltas[0:10] = 0.10   # GLU = 10%
    deltas[10:20] = 0.08  # GABA = 8%
    deltas[20:50] = 0.28 / 30  # ACh total = 28%
    deltas[50:70] = 0.18 / 20  # NE total = 18%

    dist = compute_zone_distribution(deltas)

    # Check DA distribution is close to expected
    # (exact depends on how we set up the values)
    assert dist['DA'] > 0.30, f"DA should be >30%, got {dist['DA']*100:.1f}%"
    assert dist['GLU'] > 0.05, f"GLU should be >5%, got {dist['GLU']*100:.1f}%"

    # All fractions should sum to ~1.0
    total = sum(dist.values())
    assert abs(total - 1.0) < 0.01, f"Distribution should sum to 1.0, got {total}"

    print("  compute_zone_distribution: PASSED")


def run_zones_tests():
    """Run all zones module tests."""
    print("\n" + "=" * 60)
    print("TESTING: zones.py")
    print("=" * 60)

    test_zone_lookup()
    test_zone_gain_vector()
    test_zone_scaling()
    test_zone_modulation()
    test_zone_distribution()

    print("\nAll zones.py tests PASSED")


# ============================================================================
# TEST: biological.py (connectivity)
# ============================================================================

def test_distance_decay():
    """Test distance decay matrix computation."""
    from experiments.biological import compute_distance_decay

    n_layers = 16
    tau = 5.0

    decay = compute_distance_decay(n_layers, tau)
    decay_np = np.array(decay)

    assert decay.shape == (n_layers, n_layers), f"Expected shape ({n_layers}, {n_layers})"

    # Diagonal should be 1.0 (distance = 0)
    assert np.allclose(np.diag(decay_np), 1.0), "Diagonal should be 1.0"

    # Should be symmetric
    assert np.allclose(decay_np, decay_np.T), "Decay matrix should be symmetric"

    # Values should decrease with distance
    for i in range(n_layers):
        for d in range(1, n_layers - i):
            if i + d < n_layers:
                assert decay_np[i, i+d] < decay_np[i, i], "Decay should decrease with distance"

    # Test expected decay formula: exp(-|i-j|/tau)
    expected_d5 = np.exp(-5 / tau)
    actual_d5 = decay_np[0, 5]
    assert abs(actual_d5 - expected_d5) < 0.01, f"Decay at d=5 should be {expected_d5:.4f}, got {actual_d5:.4f}"

    print("  compute_distance_decay: PASSED")


def test_connectivity_matrices():
    """Test V-V, K-K, and K-V connectivity computation."""
    from experiments.biological import (
        compute_connectivity_vv,
        compute_connectivity_kk,
        compute_connectivity_kv
    )

    # Create cache with dict format for biological.py
    cache = {}
    n_layers = 16
    head_dim = 64
    seq_len = 8
    n_heads = 8

    np.random.seed(42)
    for i in range(n_layers):
        # Create layer-dependent patterns
        k = np.sin(np.arange(head_dim) * (i + 1) / n_layers * np.pi)
        k = np.tile(k, (1, n_heads, seq_len, 1))
        k = k + np.random.randn(1, n_heads, seq_len, head_dim) * 0.1

        v = np.cos(np.arange(head_dim) * (i + 1) / n_layers * np.pi)
        v = np.tile(v, (1, n_heads, seq_len, 1))
        v = v + np.random.randn(1, n_heads, seq_len, head_dim) * 0.1

        cache[f'layer_{i}_k'] = mx.array(k.astype(np.float32))
        cache[f'layer_{i}_v'] = mx.array(v.astype(np.float32))

    # Test V-V connectivity
    vv = compute_connectivity_vv(cache, n_layers)
    assert vv.shape == (n_layers, n_layers), f"V-V shape mismatch"
    vv_np = np.array(vv)
    # Allow small tolerance for floating point precision
    assert np.all(vv_np >= -1e-5) and np.all(vv_np <= 1.0 + 1e-5), "V-V should be in [0,1]"
    assert np.allclose(np.diag(vv_np), 1.0, atol=0.01), "V-V diagonal should be ~1.0"

    # Test K-K connectivity
    kk = compute_connectivity_kk(cache, n_layers)
    assert kk.shape == (n_layers, n_layers), f"K-K shape mismatch"
    kk_np = np.array(kk)
    assert np.all(kk_np >= -1e-5) and np.all(kk_np <= 1.0 + 1e-5), "K-K should be in [0,1]"

    # Test K-V cross connectivity
    kv = compute_connectivity_kv(cache, n_layers)
    assert kv.shape == (n_layers, n_layers), f"K-V shape mismatch"
    kv_np = np.array(kv)
    assert np.all(kv_np >= -1e-5) and np.all(kv_np <= 1.0 + 1e-5), "K-V should be in [0,1]"

    print("  compute_connectivity_vv/kk/kv: PASSED")


def test_biological_connectivity():
    """Test combined biological connectivity computation."""
    from experiments.biological import compute_biological_connectivity, ConnectivityParams

    # Create cache
    cache = {}
    n_layers = 16
    head_dim = 64

    np.random.seed(42)
    for i in range(n_layers):
        k = np.random.randn(1, 8, 8, head_dim).astype(np.float32) * 0.1
        v = np.random.randn(1, 8, 8, head_dim).astype(np.float32) * 0.1
        cache[f'layer_{i}_k'] = mx.array(k)
        cache[f'layer_{i}_v'] = mx.array(v)

    params = ConnectivityParams(alpha=0.3, beta=0.3, gamma=0.4, tau=10.0)
    connectivity = compute_biological_connectivity(cache, params, n_layers)

    assert connectivity.shape == (n_layers, n_layers), "Shape mismatch"

    conn_np = np.array(connectivity)

    # Should be in [0, 1] (with small tolerance for floating point)
    assert np.all(conn_np >= -1e-5) and np.all(conn_np <= 1.0 + 1e-5), "Connectivity should be in [0,1]"

    # Diagonal should be highest in each row (strongest self-connection)
    for i in range(n_layers):
        assert conn_np[i, i] >= np.max(conn_np[i, :]) * 0.5, "Self-connection should be strong"

    print("  compute_biological_connectivity: PASSED")


def run_connectivity_tests():
    """Run all connectivity/biological module tests."""
    print("\n" + "=" * 60)
    print("TESTING: biological.py (connectivity)")
    print("=" * 60)

    test_distance_decay()
    test_connectivity_matrices()
    test_biological_connectivity()

    print("\nAll biological.py tests PASSED")


# ============================================================================
# TEST: bio_propagate.py (full engine)
# ============================================================================

def test_bio_params():
    """Test BioParams dataclass."""
    from experiments.bio_propagate import BioParams, DEFAULT_ZONE_GAINS

    # Test defaults
    params = BioParams()
    assert params.lr == 1e-6, "Default lr should be 1e-6"
    assert params.alpha == 0.3, "Default alpha should be 0.3"
    assert params.zone_gains is not None, "Zone gains should be initialized"

    # Test custom params
    custom_gains = {'DA': 5.0}
    params2 = BioParams(lr=1e-5, zone_gains=custom_gains)
    assert params2.lr == 1e-5, "Custom lr should be 1e-5"
    assert params2.zone_gains['DA'] == 5.0, "Custom DA gain should be 5.0"

    print("  BioParams: PASSED")


def test_propagator_basic():
    """Test basic propagation without real model."""
    from experiments.bio_propagate import BiologicalPropagator, BioParams

    cache = create_mock_cache(n_layers=80, seq_len=16)
    params = BioParams(lr=1e-6)

    propagator = BiologicalPropagator(params)
    total_delta, deltas = propagator.propagate(cache)

    # Check outputs
    assert isinstance(total_delta, float), "total_delta should be float"
    assert deltas.shape == (80,), f"deltas shape should be (80,), got {deltas.shape}"
    assert total_delta >= 0, "total_delta should be non-negative"
    assert total_delta > 0, "total_delta should be positive for non-empty cache"

    print("  BiologicalPropagator.propagate (basic): PASSED")


def test_propagator_analysis():
    """Test propagation analysis."""
    from experiments.bio_propagate import BiologicalPropagator, BioParams

    cache = create_mock_cache(n_layers=80, seq_len=16)
    params = BioParams(lr=1e-6)

    propagator = BiologicalPropagator(params)
    total_delta, deltas = propagator.propagate(cache)
    analysis = propagator.analyze(deltas)

    # Check analysis structure
    assert 'zone_stats' in analysis, "Analysis should have zone_stats"
    assert 'top_layers' in analysis, "Analysis should have top_layers"
    assert 'total_delta' in analysis, "Analysis should have total_delta"
    assert 'da_glu_ratio' in analysis, "Analysis should have da_glu_ratio"

    # Check zone stats
    for zone in ['GLU', 'GABA', 'ACh', 'NE', 'DA']:
        assert zone in analysis['zone_stats'], f"Should have {zone} stats"
        stats = analysis['zone_stats'][zone]
        assert 'mean' in stats, f"{zone} should have mean"
        assert 'sum' in stats, f"{zone} should have sum"

    # Check top layers
    assert len(analysis['top_layers']) <= 10, "Should have at most 10 top layers"
    for layer_idx, delta_val in analysis['top_layers']:
        assert 0 <= layer_idx < 80, f"Layer index {layer_idx} out of bounds"

    print("  BiologicalPropagator.analyze: PASSED")


def test_propagator_delta_firing():
    """Test delta firing mode."""
    from experiments.bio_propagate import BiologicalPropagator, BioParams

    cache = create_mock_cache(n_layers=80, seq_len=16)
    params = BioParams(lr=1e-6, use_delta_firing=True, delta_blend=0.5)

    propagator = BiologicalPropagator(params)

    # First propagation (no history)
    total1, deltas1 = propagator.propagate(cache)

    # Second propagation (has history, so delta firing kicks in)
    total2, deltas2 = propagator.propagate(cache)

    # Both should produce valid outputs
    assert total1 > 0, "First propagation should produce delta"
    assert total2 > 0, "Second propagation should produce delta"

    # Fire history should be stored
    assert len(propagator.fire_history) == 2, "Should have 2 fire history entries"

    print("  BiologicalPropagator (delta firing): PASSED")


def test_propagator_kv_head_granularity():
    """Test KV head-level granularity."""
    from experiments.bio_propagate import BiologicalPropagator, BioParams

    cache = create_mock_cache(n_layers=80, n_kv_heads=8, seq_len=16)
    params = BioParams(lr=1e-6, unit_type="kv_head", n_kv_heads=8)

    propagator = BiologicalPropagator(params)
    total_delta, deltas = propagator.propagate(cache)

    # Should have 640 units (80 layers * 8 heads)
    expected_units = 80 * 8
    assert deltas.shape == (expected_units,), f"Expected shape ({expected_units},), got {deltas.shape}"
    assert total_delta > 0, "Should produce positive delta"

    print("  BiologicalPropagator (kv_head granularity): PASSED")


def test_compare_propagation():
    """Test comparison between biological and linear propagation."""
    from experiments.bio_propagate import compare_propagation_methods, BioParams

    cache = create_mock_cache(n_layers=80, seq_len=16)

    # Need to create a mock model for the function signature
    class MockModel:
        class MockLayers:
            def __init__(self):
                self.layers = list(range(80))
        model = MockLayers()

    model = MockModel()
    params = BioParams(lr=1e-6)

    comparison = compare_propagation_methods(cache, model, params)

    # Check structure
    assert 'biological' in comparison, "Should have biological results"
    assert 'linear' in comparison, "Should have linear results"
    assert 'comparison' in comparison, "Should have comparison metrics"

    # Check biological results
    assert 'total_delta' in comparison['biological']
    assert 'zone_stats' in comparison['biological']
    assert 'da_glu_ratio' in comparison['biological']

    # Check comparison metrics
    assert 'correlation' in comparison['comparison']
    assert -1.0 <= comparison['comparison']['correlation'] <= 1.0

    print("  compare_propagation_methods: PASSED")


def test_propagator_reset():
    """Test propagator reset."""
    from experiments.bio_propagate import BiologicalPropagator, BioParams

    cache = create_mock_cache(n_layers=80, seq_len=16)
    params = BioParams(lr=1e-6, use_delta_firing=True)

    propagator = BiologicalPropagator(params)

    # Build up some state
    propagator.propagate(cache)
    propagator.propagate(cache)

    assert len(propagator.fire_history) > 0, "Should have fire history"
    assert propagator._cached_connectivity is not None, "Should have cached connectivity"

    # Reset
    propagator.reset()

    assert len(propagator.fire_history) == 0, "Fire history should be cleared"
    assert propagator._cached_connectivity is None, "Cached connectivity should be cleared"

    print("  BiologicalPropagator.reset: PASSED")


def run_bio_propagate_tests():
    """Run all bio_propagate module tests."""
    print("\n" + "=" * 60)
    print("TESTING: bio_propagate.py")
    print("=" * 60)

    test_bio_params()
    test_propagator_basic()
    test_propagator_analysis()
    test_propagator_delta_firing()
    test_propagator_kv_head_granularity()
    test_compare_propagation()
    test_propagator_reset()

    print("\nAll bio_propagate.py tests PASSED")


# ============================================================================
# INTEGRATION TESTS
# ============================================================================

def test_full_pipeline():
    """Test full pipeline from cache to analysis."""
    from experiments.bio_propagate import BiologicalPropagator, BioParams
    from experiments.zones import compute_zone_distribution

    print("\n  Testing full pipeline...")

    # Create realistic cache
    cache = create_mock_cache(n_layers=80, n_kv_heads=8, seq_len=32)

    # Create propagator with DA-emphasizing gains
    params = BioParams(
        lr=1e-6,
        alpha=0.3,
        beta=0.3,
        gamma=0.4,
        tau=20.0,
        zone_gains={'GLU': 1.0, 'GABA': 0.8, 'ACh': 1.2, 'NE': 1.5, 'DA': 3.5}
    )

    propagator = BiologicalPropagator(params)

    # Run propagation
    total_delta, deltas = propagator.propagate(cache)

    # Get analysis
    analysis = propagator.analyze(deltas)

    # Get zone distribution
    distribution = compute_zone_distribution(deltas)

    # Validate results
    assert total_delta > 0, "Should produce non-zero delta"
    assert analysis['da_glu_ratio'] > 1.0, "DA should have higher ratio than GLU"

    # DA zone should have significant concentration due to gain=3.5
    assert distribution['DA'] > 0.10, f"DA distribution should be >10%, got {distribution['DA']*100:.1f}%"

    print("    total_delta:", f"{total_delta:.4e}")
    print("    da_glu_ratio:", f"{analysis['da_glu_ratio']:.2f}x")
    print("    DA distribution:", f"{distribution['DA']*100:.1f}%")

    print("  full_pipeline: PASSED")


def test_module_imports():
    """Test that all modules import correctly."""
    print("\n  Testing module imports...")

    try:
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
        print("    firing.py: OK")
    except ImportError as e:
        raise AssertionError(f"Failed to import from firing.py: {e}")

    try:
        from experiments.zones import (
            get_zone_for_layer,
            compute_zone_gain_vector,
            apply_zone_modulation,
            compute_zone_signals,
            compute_zone_distribution,
            scale_zones_for_layers,
            ZONES,
            DEFAULT_GAINS,
            ZONE_ORDER,
        )
        print("    zones.py: OK")
    except ImportError as e:
        raise AssertionError(f"Failed to import from zones.py: {e}")

    try:
        from experiments.biological import (
            compute_connectivity_vv,
            compute_connectivity_kk,
            compute_connectivity_kv,
            compute_distance_decay,
            compute_biological_connectivity,
            ConnectivityParams,
            analyze_connectivity,
        )
        print("    biological.py: OK")
    except ImportError as e:
        raise AssertionError(f"Failed to import from biological.py: {e}")

    try:
        from experiments.bio_propagate import (
            BiologicalPropagator,
            BioParams,
            compare_propagation_methods,
            create_sweep_configs,
        )
        print("    bio_propagate.py: OK")
    except ImportError as e:
        raise AssertionError(f"Failed to import from bio_propagate.py: {e}")

    print("  module_imports: PASSED")


def test_edge_cases():
    """Test edge cases and error handling."""
    print("\n  Testing edge cases...")

    from experiments.bio_propagate import BiologicalPropagator, BioParams
    from experiments.zones import compute_zone_gain_vector, apply_zone_modulation
    from experiments.firing import firing_transform

    # Empty cache
    empty_cache = create_empty_cache(80)
    params = BioParams(lr=1e-6)
    propagator = BiologicalPropagator(params)

    total, deltas = propagator.propagate(empty_cache)
    # Should handle gracefully (may produce zero deltas)
    assert deltas.shape == (80,), "Should produce correct shape even for empty cache"
    print("    empty cache: OK")

    # Zero gains
    zero_gains = compute_zone_gain_vector(80, gains={'GLU': 0, 'GABA': 0, 'ACh': 0, 'NE': 0, 'DA': 0})
    assert zero_gains.shape == (80,), "Zero gains should still produce correct shape"
    print("    zero gains: OK")

    # Zero input to firing transform
    zero_fire = mx.zeros(80)
    result = firing_transform(zero_fire, {"threshold": 0.01})
    assert np.all(np.array(result) == 0), "Zero input should produce zero output"
    print("    zero firing: OK")

    # Single layer model
    tiny_cache = create_mock_cache(n_layers=1, seq_len=4)
    tiny_gains = compute_zone_gain_vector(1)
    assert tiny_gains.shape == (1,), "Should handle single layer"
    print("    single layer: OK")

    print("  edge_cases: PASSED")


def run_integration_tests():
    """Run integration tests."""
    print("\n" + "=" * 60)
    print("INTEGRATION TESTS")
    print("=" * 60)

    test_module_imports()
    test_edge_cases()
    test_full_pipeline()

    print("\nAll integration tests PASSED")


# ============================================================================
# MAIN
# ============================================================================

def main():
    import argparse

    parser = argparse.ArgumentParser(description="Test Biological Wave Propagation")
    parser.add_argument("-v", "--verbose", action="store_true", help="Verbose output")
    parser.add_argument("--quick", action="store_true", help="Skip integration tests")
    args = parser.parse_args()

    print("=" * 70)
    print("BIOLOGICAL WAVE PROPAGATION TEST SUITE")
    print("=" * 70)

    try:
        # Core module tests
        run_firing_tests()
        run_zones_tests()
        run_connectivity_tests()
        run_bio_propagate_tests()

        if not args.quick:
            run_integration_tests()

        print("\n" + "=" * 70)
        print("ALL TESTS PASSED")
        print("=" * 70)
        return 0

    except AssertionError as e:
        print(f"\n\nTEST FAILED: {e}")
        return 1
    except Exception as e:
        print(f"\n\nUNEXPECTED ERROR: {type(e).__name__}: {e}")
        import traceback
        traceback.print_exc()
        return 1


if __name__ == "__main__":
    sys.exit(main())
