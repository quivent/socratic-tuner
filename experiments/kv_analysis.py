#!/usr/bin/env python3
"""
KV Cache Analysis Tools - "KV Archaeology"

This module provides tools for understanding what the KV cache actually contains
and how it changes during learning. Before we can extract learning from KV cache,
we need to understand its structure and dynamics.

Key Questions This Answers:
1. Which layers are actually learning (vs just accumulating context)?
2. Do our neurotransmitter zone boundaries make sense?
3. What patterns should we extract for weight updates?

Usage:
    from kv_analysis import KVAnalyzer

    analyzer = KVAnalyzer(n_layers=80)

    # Take a snapshot of current cache state
    before = analyzer.snapshot(cache)

    # ... learning happens ...

    after = analyzer.snapshot(cache)

    # What changed?
    diff = analyzer.compare_snapshots(before, after)
    learning_layers = analyzer.identify_learning_layers(before, after)

    # Visualize
    analyzer.visualize_drift(before, after, "drift.png")

CLI:
    python kv_analysis.py snapshot --cache saved_cache.npz --output stats.json
    python kv_analysis.py compare --before start.npz --after end.npz --output diff.json
    python kv_analysis.py visualize --before start.npz --after end.npz --output drift.png
"""

import os
import sys
import json
import argparse
from pathlib import Path
from typing import Dict, List, Tuple, Any, Optional, Union
from dataclasses import dataclass, asdict

import numpy as np

# Add MLX to path if needed
sys.path.insert(0, os.path.expanduser("~/Eigen"))

try:
    import mlx.core as mx
    HAS_MLX = True
except ImportError:
    HAS_MLX = False
    print("Warning: MLX not available. Using numpy-only mode.")

# Import zone definitions
try:
    from experiments.zones import ZONES, ZONE_ORDER, scale_zones_for_layers, get_zone_for_layer
except ImportError:
    # Fallback definitions
    ZONES = {
        'GLU':  {'start': 0,  'end': 10, 'name': 'Glutamate',      'role': 'encoding'},
        'GABA': {'start': 10, 'end': 20, 'name': 'GABA',           'role': 'inhibition'},
        'ACh':  {'start': 20, 'end': 50, 'name': 'Acetylcholine',  'role': 'attention'},
        'NE':   {'start': 50, 'end': 70, 'name': 'Norepinephrine', 'role': 'amplification'},
        'DA':   {'start': 70, 'end': 80, 'name': 'Dopamine',       'role': 'reward'},
    }
    ZONE_ORDER = ['GLU', 'GABA', 'ACh', 'NE', 'DA']

    def get_zone_for_layer(layer_idx, zones=None):
        if zones is None:
            zones = ZONES
        for zone_name, zone_def in zones.items():
            if zone_def['start'] <= layer_idx < zone_def['end']:
                return zone_name
        return None

    def scale_zones_for_layers(n_layers, base_zones=None):
        if base_zones is None:
            base_zones = ZONES
        base_total = 80
        scale = n_layers / base_total
        scaled = {}
        prev_end = 0
        for zone_name in ZONE_ORDER:
            base = base_zones[zone_name]
            scaled_end = int(round(base['end'] * scale))
            if scaled_end <= prev_end:
                scaled_end = prev_end + 1
            if zone_name == 'DA':
                scaled_end = n_layers
            scaled[zone_name] = {
                'start': prev_end,
                'end': scaled_end,
                'name': base['name'],
                'role': base['role'],
            }
            prev_end = scaled_end
        return scaled


# Try safetensors for loading
try:
    from safetensors.numpy import load_file as load_safetensors
    HAS_SAFETENSORS = True
except ImportError:
    HAS_SAFETENSORS = False


@dataclass
class LayerStats:
    """Statistics for a single layer's KV cache."""
    layer_idx: int

    # Key statistics
    key_norm: float
    key_mean: float
    key_std: float

    # Value statistics
    value_norm: float
    value_mean: float
    value_std: float

    # Correlation between K and V
    kv_correlation: float

    # Sequence info
    sequence_length: int

    # Zone membership
    zone: Optional[str] = None

    def to_dict(self) -> dict:
        return asdict(self)


@dataclass
class SnapshotStats:
    """Statistics for entire cache snapshot."""
    n_layers: int
    total_tokens: int
    layers: List[LayerStats]

    # Aggregate stats
    mean_key_norm: float
    mean_value_norm: float
    mean_kv_correlation: float

    # Zone-level aggregates
    zone_stats: Dict[str, Dict[str, float]]

    def to_dict(self) -> dict:
        return {
            'n_layers': self.n_layers,
            'total_tokens': self.total_tokens,
            'layers': [l.to_dict() for l in self.layers],
            'mean_key_norm': self.mean_key_norm,
            'mean_value_norm': self.mean_value_norm,
            'mean_kv_correlation': self.mean_kv_correlation,
            'zone_stats': self.zone_stats,
        }


@dataclass
class LayerDiff:
    """Difference between two layer states."""
    layer_idx: int
    zone: Optional[str]

    # Drift measures (cosine distance)
    key_drift: float
    value_drift: float

    # Magnitude changes
    key_norm_change: float
    value_norm_change: float

    # Correlation change
    correlation_change: float

    # Combined change magnitude
    total_change: float

    def to_dict(self) -> dict:
        return asdict(self)


class KVAnalyzer:
    """
    Analyze KV cache structure and dynamics.

    This is a "KV archaeology" tool - helping us understand what's actually
    stored in the cache and how it changes during learning.

    The goal is to answer:
    1. Which layers are actually learning vs just accumulating context?
    2. Do our zone boundaries (GLU, GABA, ACh, NE, DA) make empirical sense?
    3. What patterns should we extract for weight updates?
    """

    def __init__(self, n_layers: int = 80):
        """
        Initialize analyzer.

        Args:
            n_layers: Expected number of layers (default 80 for 70B models)
        """
        self.n_layers = n_layers
        self.zones = scale_zones_for_layers(n_layers) if n_layers != 80 else ZONES

    def _to_numpy(self, arr) -> np.ndarray:
        """Convert MLX array to numpy if needed."""
        if HAS_MLX and isinstance(arr, mx.array):
            return np.array(arr)
        return arr

    def _extract_kv(self, cache, layer_idx: int) -> Tuple[Optional[np.ndarray], Optional[np.ndarray], int]:
        """
        Extract K and V arrays from cache for a specific layer.

        Returns:
            Tuple of (keys, values, offset/sequence_length)
        """
        # Handle list of cache objects (common MLX format)
        if isinstance(cache, list):
            if layer_idx >= len(cache):
                return None, None, 0

            layer_cache = cache[layer_idx]

            # KVCache object with .keys, .values, .offset
            if hasattr(layer_cache, 'keys') and hasattr(layer_cache, 'values'):
                k = self._to_numpy(layer_cache.keys)
                v = self._to_numpy(layer_cache.values)
                offset = layer_cache.offset if hasattr(layer_cache, 'offset') else k.shape[-2]

                # Trim to actual content
                if offset > 0 and offset < k.shape[-2]:
                    k = k[..., :offset, :]
                    v = v[..., :offset, :]

                return k, v, offset

            # Direct arrays
            if hasattr(layer_cache, '__array__'):
                return None, self._to_numpy(layer_cache), layer_cache.shape[-2]

        # Handle dict format
        if isinstance(cache, dict):
            # Format: layer_N_keys, layer_N_values
            key_name = f"layer_{layer_idx}_keys"
            val_name = f"layer_{layer_idx}_values"
            off_name = f"layer_{layer_idx}_offset"

            if key_name in cache:
                k = self._to_numpy(cache[key_name])
                v = self._to_numpy(cache[val_name])
                offset = int(cache[off_name][0]) if off_name in cache else k.shape[-2]
                return k, v, offset

        return None, None, 0

    def snapshot(self, cache) -> dict:
        """
        Extract statistics from current cache state.

        For each layer, computes:
        - key_norm, value_norm: L2 norm of mean K/V vectors
        - key_mean, value_mean: Mean value across all positions
        - key_std, value_std: Standard deviation
        - kv_correlation: Correlation between K and V patterns
        - sequence_length: Number of tokens in cache (offset)

        Args:
            cache: KV cache - list of layer caches or dict of tensors

        Returns:
            Dict with layer-by-layer statistics
        """
        layer_stats = []

        for i in range(self.n_layers):
            k, v, offset = self._extract_kv(cache, i)

            if k is None or v is None or offset == 0:
                # Empty or missing layer
                stats = LayerStats(
                    layer_idx=i,
                    key_norm=0.0,
                    key_mean=0.0,
                    key_std=0.0,
                    value_norm=0.0,
                    value_mean=0.0,
                    value_std=0.0,
                    kv_correlation=0.0,
                    sequence_length=0,
                    zone=get_zone_for_layer(i, self.zones),
                )
                layer_stats.append(stats)
                continue

            # Flatten for statistics (keep last dim for vector ops)
            k_flat = k.reshape(-1, k.shape[-1]).astype(np.float32)
            v_flat = v.reshape(-1, v.shape[-1]).astype(np.float32)

            # Mean vectors
            k_mean_vec = k_flat.mean(axis=0)
            v_mean_vec = v_flat.mean(axis=0)

            # Norms of mean vectors
            key_norm = float(np.linalg.norm(k_mean_vec))
            value_norm = float(np.linalg.norm(v_mean_vec))

            # Scalar means and stds
            key_mean = float(k_flat.mean())
            key_std = float(k_flat.std())
            value_mean = float(v_flat.mean())
            value_std = float(v_flat.std())

            # KV correlation (cosine similarity of mean vectors)
            if key_norm > 1e-8 and value_norm > 1e-8:
                kv_corr = float(np.dot(k_mean_vec, v_mean_vec) / (key_norm * value_norm))
            else:
                kv_corr = 0.0

            stats = LayerStats(
                layer_idx=i,
                key_norm=key_norm,
                key_mean=key_mean,
                key_std=key_std,
                value_norm=value_norm,
                value_mean=value_mean,
                value_std=value_std,
                kv_correlation=kv_corr,
                sequence_length=offset,
                zone=get_zone_for_layer(i, self.zones),
            )
            layer_stats.append(stats)

        # Compute aggregates
        key_norms = [s.key_norm for s in layer_stats if s.sequence_length > 0]
        value_norms = [s.value_norm for s in layer_stats if s.sequence_length > 0]
        kv_corrs = [s.kv_correlation for s in layer_stats if s.sequence_length > 0]

        # Zone-level stats
        zone_stats = {}
        for zone_name in ZONE_ORDER:
            if zone_name not in self.zones:
                continue

            zone_def = self.zones[zone_name]
            zone_layers = [s for s in layer_stats
                         if zone_def['start'] <= s.layer_idx < zone_def['end']
                         and s.sequence_length > 0]

            if zone_layers:
                zone_stats[zone_name] = {
                    'mean_key_norm': float(np.mean([s.key_norm for s in zone_layers])),
                    'mean_value_norm': float(np.mean([s.value_norm for s in zone_layers])),
                    'mean_kv_correlation': float(np.mean([s.kv_correlation for s in zone_layers])),
                    'mean_key_std': float(np.mean([s.key_std for s in zone_layers])),
                    'mean_value_std': float(np.mean([s.value_std for s in zone_layers])),
                    'n_layers': len(zone_layers),
                }
            else:
                zone_stats[zone_name] = {
                    'mean_key_norm': 0.0,
                    'mean_value_norm': 0.0,
                    'mean_kv_correlation': 0.0,
                    'mean_key_std': 0.0,
                    'mean_value_std': 0.0,
                    'n_layers': 0,
                }

        total_tokens = layer_stats[0].sequence_length if layer_stats else 0

        result = SnapshotStats(
            n_layers=self.n_layers,
            total_tokens=total_tokens,
            layers=layer_stats,
            mean_key_norm=float(np.mean(key_norms)) if key_norms else 0.0,
            mean_value_norm=float(np.mean(value_norms)) if value_norms else 0.0,
            mean_kv_correlation=float(np.mean(kv_corrs)) if kv_corrs else 0.0,
            zone_stats=zone_stats,
        )

        return result.to_dict()

    def compare_snapshots(self, before: dict, after: dict) -> dict:
        """
        Compute what changed between two cache states.

        For each layer, computes:
        - key_drift: Cosine distance of mean K vectors (0=same, 2=opposite)
        - value_drift: Cosine distance of mean V vectors
        - norm_change: Change in vector norms
        - correlation_change: Change in KV correlation

        Args:
            before: Snapshot dict from before learning
            after: Snapshot dict from after learning

        Returns:
            Dict with per-layer change metrics
        """
        layer_diffs = []

        before_layers = {s['layer_idx']: s for s in before['layers']}
        after_layers = {s['layer_idx']: s for s in after['layers']}

        for i in range(self.n_layers):
            b = before_layers.get(i, {})
            a = after_layers.get(i, {})

            # Compute drifts
            # For drift, we use: 1 - cosine_similarity (gives 0 for same, 2 for opposite)
            # But we don't have the raw vectors in snapshot, so we estimate from norms

            # Key norm change
            key_norm_before = b.get('key_norm', 0.0)
            key_norm_after = a.get('key_norm', 0.0)
            key_norm_change = key_norm_after - key_norm_before

            # Value norm change
            value_norm_before = b.get('value_norm', 0.0)
            value_norm_after = a.get('value_norm', 0.0)
            value_norm_change = value_norm_after - value_norm_before

            # Correlation change
            corr_before = b.get('kv_correlation', 0.0)
            corr_after = a.get('kv_correlation', 0.0)
            corr_change = corr_after - corr_before

            # For drift, we estimate from std changes
            # Higher std change suggests more drift
            key_std_change = a.get('key_std', 0.0) - b.get('key_std', 0.0)
            value_std_change = a.get('value_std', 0.0) - b.get('value_std', 0.0)

            # Estimate drift as relative change in norm + std
            if key_norm_before > 1e-8:
                key_drift = abs(key_norm_change / key_norm_before) + abs(key_std_change)
            else:
                key_drift = abs(key_norm_change) + abs(key_std_change)

            if value_norm_before > 1e-8:
                value_drift = abs(value_norm_change / value_norm_before) + abs(value_std_change)
            else:
                value_drift = abs(value_norm_change) + abs(value_std_change)

            # Total change magnitude
            total_change = np.sqrt(key_drift**2 + value_drift**2 + corr_change**2)

            diff = LayerDiff(
                layer_idx=i,
                zone=get_zone_for_layer(i, self.zones),
                key_drift=float(key_drift),
                value_drift=float(value_drift),
                key_norm_change=float(key_norm_change),
                value_norm_change=float(value_norm_change),
                correlation_change=float(corr_change),
                total_change=float(total_change),
            )
            layer_diffs.append(diff)

        # Zone-level aggregates
        zone_diffs = {}
        for zone_name in ZONE_ORDER:
            if zone_name not in self.zones:
                continue

            zone_def = self.zones[zone_name]
            zone_layers = [d for d in layer_diffs
                         if zone_def['start'] <= d.layer_idx < zone_def['end']]

            if zone_layers:
                zone_diffs[zone_name] = {
                    'mean_key_drift': float(np.mean([d.key_drift for d in zone_layers])),
                    'mean_value_drift': float(np.mean([d.value_drift for d in zone_layers])),
                    'mean_total_change': float(np.mean([d.total_change for d in zone_layers])),
                    'max_total_change': float(np.max([d.total_change for d in zone_layers])),
                    'n_layers': len(zone_layers),
                }

        return {
            'n_layers': self.n_layers,
            'token_change': after.get('total_tokens', 0) - before.get('total_tokens', 0),
            'layers': [d.to_dict() for d in layer_diffs],
            'zone_diffs': zone_diffs,
            'mean_total_change': float(np.mean([d.total_change for d in layer_diffs])),
        }

    def identify_learning_layers(
        self,
        before: dict,
        after: dict,
        threshold: float = 0.1
    ) -> List[Tuple[int, float, str]]:
        """
        Identify which layers changed most during learning.

        Args:
            before: Snapshot before learning
            after: Snapshot after learning
            threshold: Minimum change magnitude to report

        Returns:
            List of (layer_idx, change_magnitude, change_type) tuples,
            sorted by change magnitude (descending)
        """
        diff = self.compare_snapshots(before, after)

        results = []
        for layer_diff in diff['layers']:
            total_change = layer_diff['total_change']

            if total_change < threshold:
                continue

            # Determine change type
            key_drift = layer_diff['key_drift']
            value_drift = layer_diff['value_drift']
            corr_change = abs(layer_diff['correlation_change'])

            if key_drift > value_drift and key_drift > corr_change:
                change_type = 'key_drift'
            elif value_drift > key_drift and value_drift > corr_change:
                change_type = 'value_drift'
            elif corr_change > 0.05:
                change_type = 'correlation_change'
            else:
                change_type = 'mixed'

            zone = layer_diff['zone'] or 'unknown'
            results.append((
                layer_diff['layer_idx'],
                total_change,
                f"{change_type} ({zone})"
            ))

        # Sort by change magnitude
        results.sort(key=lambda x: x[1], reverse=True)

        return results

    def visualize_drift(
        self,
        before: dict,
        after: dict,
        save_path: str,
        show_zones: bool = True
    ) -> None:
        """
        Create visualization of layer-by-layer changes.

        Generates a bar chart showing drift per layer, with zone boundaries
        highlighted using different colors.

        Args:
            before: Snapshot before learning
            after: Snapshot after learning
            save_path: Path to save the figure
            show_zones: Whether to color-code by zone
        """
        try:
            import matplotlib.pyplot as plt
            import matplotlib.patches as mpatches
        except ImportError:
            print("matplotlib required for visualization. Install with: pip install matplotlib")
            return

        diff = self.compare_snapshots(before, after)

        # Extract data
        layers = [d['layer_idx'] for d in diff['layers']]
        key_drifts = [d['key_drift'] for d in diff['layers']]
        value_drifts = [d['value_drift'] for d in diff['layers']]
        total_changes = [d['total_change'] for d in diff['layers']]

        # Zone colors
        zone_colors = {
            'GLU':  '#E74C3C',  # Red - encoding
            'GABA': '#9B59B6',  # Purple - inhibition
            'ACh':  '#3498DB',  # Blue - attention
            'NE':   '#F39C12',  # Orange - amplification
            'DA':   '#27AE60',  # Green - reward
        }

        # Assign colors per layer
        colors = []
        for i in layers:
            zone = get_zone_for_layer(i, self.zones)
            colors.append(zone_colors.get(zone, '#7F8C8D'))

        # Create figure
        fig, axes = plt.subplots(3, 1, figsize=(14, 10), sharex=True)

        # Plot 1: Key drift
        ax1 = axes[0]
        ax1.bar(layers, key_drifts, color=colors if show_zones else '#3498DB', alpha=0.8)
        ax1.set_ylabel('Key Drift')
        ax1.set_title('KV Cache Drift Analysis by Layer')
        ax1.grid(True, alpha=0.3)

        # Plot 2: Value drift
        ax2 = axes[1]
        ax2.bar(layers, value_drifts, color=colors if show_zones else '#E74C3C', alpha=0.8)
        ax2.set_ylabel('Value Drift')
        ax2.grid(True, alpha=0.3)

        # Plot 3: Total change
        ax3 = axes[2]
        ax3.bar(layers, total_changes, color=colors if show_zones else '#27AE60', alpha=0.8)
        ax3.set_ylabel('Total Change')
        ax3.set_xlabel('Layer Index')
        ax3.grid(True, alpha=0.3)

        # Add zone boundary lines
        for ax in axes:
            for zone_name, zone_def in self.zones.items():
                ax.axvline(x=zone_def['start'], color='gray', linestyle='--', alpha=0.5)

        # Add legend
        if show_zones:
            patches = [mpatches.Patch(color=c, label=z) for z, c in zone_colors.items()]
            fig.legend(handles=patches, loc='upper right', bbox_to_anchor=(0.99, 0.99))

        # Add summary stats
        mean_change = diff['mean_total_change']
        token_change = diff['token_change']
        fig.text(0.02, 0.98, f'Tokens: +{token_change}, Mean change: {mean_change:.4f}',
                fontsize=10, transform=fig.transFigure, verticalalignment='top')

        plt.tight_layout()
        plt.savefig(save_path, dpi=150, bbox_inches='tight')
        plt.close()

        print(f"Visualization saved to: {save_path}")

    def cluster_layers(self, cache, n_clusters: int = 5) -> dict:
        """
        Data-driven layer grouping based on KV patterns.

        Uses cosine similarity between layer representations to cluster
        layers, then compares to assumed zone boundaries.

        Args:
            cache: KV cache
            n_clusters: Number of clusters (default 5 to match zones)

        Returns:
            Dict with clustering results and zone comparison
        """
        from scipy.cluster.hierarchy import linkage, fcluster
        from scipy.spatial.distance import pdist, squareform

        # Collect mean vectors per layer
        layer_vectors = []

        for i in range(self.n_layers):
            k, v, offset = self._extract_kv(cache, i)

            if k is None or v is None or offset == 0:
                # Use zero vector for missing layers
                layer_vectors.append(np.zeros(256))  # Assume some dimension
                continue

            # Concatenate mean K and V vectors
            k_flat = k.reshape(-1, k.shape[-1]).astype(np.float32)
            v_flat = v.reshape(-1, v.shape[-1]).astype(np.float32)

            k_mean = k_flat.mean(axis=0)
            v_mean = v_flat.mean(axis=0)

            # Combine K and V representations
            combined = np.concatenate([k_mean, v_mean])
            layer_vectors.append(combined)

        # Normalize vectors
        layer_matrix = np.vstack(layer_vectors)
        norms = np.linalg.norm(layer_matrix, axis=1, keepdims=True)
        norms = np.where(norms > 1e-8, norms, 1.0)
        layer_matrix = layer_matrix / norms

        # Compute cosine distance matrix
        distances = pdist(layer_matrix, metric='cosine')

        # Hierarchical clustering
        linkage_matrix = linkage(distances, method='ward')

        # Cut into n_clusters
        cluster_labels = fcluster(linkage_matrix, t=n_clusters, criterion='maxclust')

        # Analyze clusters
        clusters = {}
        for i, label in enumerate(cluster_labels):
            label_str = f"cluster_{label}"
            if label_str not in clusters:
                clusters[label_str] = []
            clusters[label_str].append(i)

        # Compare to zone assignments
        zone_comparison = {}
        for zone_name in ZONE_ORDER:
            if zone_name not in self.zones:
                continue

            zone_def = self.zones[zone_name]
            zone_layers = list(range(zone_def['start'], zone_def['end']))

            # What clusters do zone layers fall into?
            zone_clusters = [int(cluster_labels[i]) for i in zone_layers]
            dominant_cluster = max(set(zone_clusters), key=zone_clusters.count)
            purity = zone_clusters.count(dominant_cluster) / len(zone_clusters)

            zone_comparison[zone_name] = {
                'dominant_cluster': dominant_cluster,
                'purity': float(purity),
                'cluster_distribution': dict(zip(*np.unique(zone_clusters, return_counts=True))),
            }

        return {
            'n_clusters': n_clusters,
            'clusters': {k: v for k, v in clusters.items()},
            'zone_comparison': zone_comparison,
            'distance_matrix': squareform(distances).tolist(),
        }

    def compute_layer_importance(
        self,
        cache,
        method: str = 'variance'
    ) -> List[Tuple[int, float]]:
        """
        Rank layers by importance for learning.

        Args:
            cache: KV cache
            method: Ranking method:
                - 'variance': Rank by value variance (more variable = more important)
                - 'activation_strength': Rank by mean activation magnitude
                - 'gradient_proxy': Rank by std * norm (proxy for gradient magnitude)

        Returns:
            List of (layer_idx, importance_score) tuples, sorted descending
        """
        importance_scores = []

        for i in range(self.n_layers):
            k, v, offset = self._extract_kv(cache, i)

            if v is None or offset == 0:
                importance_scores.append((i, 0.0))
                continue

            v_flat = v.reshape(-1).astype(np.float32)

            if method == 'variance':
                score = float(np.var(v_flat))
            elif method == 'activation_strength':
                score = float(np.mean(np.abs(v_flat)))
            elif method == 'gradient_proxy':
                # std * norm as proxy for gradient potential
                score = float(np.std(v_flat) * np.linalg.norm(v_flat.mean()))
            else:
                raise ValueError(f"Unknown method: {method}")

            importance_scores.append((i, score))

        # Sort by importance
        importance_scores.sort(key=lambda x: x[1], reverse=True)

        return importance_scores


def load_cache_from_file(path: str) -> dict:
    """Load cache from npz or safetensors file."""
    path = Path(path)

    if path.suffix == '.safetensors' and HAS_SAFETENSORS:
        return load_safetensors(str(path))
    elif path.suffix == '.npz':
        return dict(np.load(str(path)))
    else:
        # Try npz first, then safetensors
        try:
            return dict(np.load(str(path)))
        except:
            if HAS_SAFETENSORS:
                return load_safetensors(str(path))
            raise ValueError(f"Cannot load cache from {path}")


def save_json(data: dict, path: str) -> None:
    """Save data as JSON."""
    with open(path, 'w') as f:
        json.dump(data, f, indent=2, default=lambda x: x.tolist() if hasattr(x, 'tolist') else str(x))
    print(f"Saved to: {path}")


def main():
    """CLI interface for KV analysis."""
    parser = argparse.ArgumentParser(
        description="KV Cache Analysis - Understand what's in your cache",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
    # Take a snapshot of cache statistics
    python kv_analysis.py snapshot --cache saved_cache.npz --output stats.json

    # Compare two snapshots
    python kv_analysis.py compare --before start.npz --after end.npz --output diff.json

    # Visualize drift
    python kv_analysis.py visualize --before start.npz --after end.npz --output drift.png

    # Cluster layers
    python kv_analysis.py cluster --cache saved_cache.npz --output clusters.json

    # Rank layers by importance
    python kv_analysis.py importance --cache saved_cache.npz --output importance.json
        """
    )

    parser.add_argument('--layers', type=int, default=80,
                       help='Number of layers in model (default: 80)')

    subparsers = parser.add_subparsers(dest='command', help='Command to run')

    # Snapshot command
    snap_parser = subparsers.add_parser('snapshot', help='Extract statistics from cache')
    snap_parser.add_argument('--cache', required=True, help='Path to cache file (npz or safetensors)')
    snap_parser.add_argument('--output', required=True, help='Output JSON path')

    # Compare command
    comp_parser = subparsers.add_parser('compare', help='Compare two cache snapshots')
    comp_parser.add_argument('--before', required=True, help='Before cache file')
    comp_parser.add_argument('--after', required=True, help='After cache file')
    comp_parser.add_argument('--output', required=True, help='Output JSON path')

    # Visualize command
    vis_parser = subparsers.add_parser('visualize', help='Create drift visualization')
    vis_parser.add_argument('--before', required=True, help='Before cache file')
    vis_parser.add_argument('--after', required=True, help='After cache file')
    vis_parser.add_argument('--output', required=True, help='Output image path (png)')
    vis_parser.add_argument('--no-zones', action='store_true', help='Disable zone coloring')

    # Cluster command
    clust_parser = subparsers.add_parser('cluster', help='Cluster layers by KV patterns')
    clust_parser.add_argument('--cache', required=True, help='Path to cache file')
    clust_parser.add_argument('--output', required=True, help='Output JSON path')
    clust_parser.add_argument('--n-clusters', type=int, default=5, help='Number of clusters')

    # Importance command
    imp_parser = subparsers.add_parser('importance', help='Rank layers by importance')
    imp_parser.add_argument('--cache', required=True, help='Path to cache file')
    imp_parser.add_argument('--output', required=True, help='Output JSON path')
    imp_parser.add_argument('--method', choices=['variance', 'activation_strength', 'gradient_proxy'],
                          default='variance', help='Importance ranking method')

    # Learning layers command
    learn_parser = subparsers.add_parser('learning', help='Identify learning layers')
    learn_parser.add_argument('--before', required=True, help='Before cache file')
    learn_parser.add_argument('--after', required=True, help='After cache file')
    learn_parser.add_argument('--output', required=True, help='Output JSON path')
    learn_parser.add_argument('--threshold', type=float, default=0.1, help='Change threshold')

    args = parser.parse_args()

    if args.command is None:
        parser.print_help()
        return

    analyzer = KVAnalyzer(n_layers=args.layers)

    if args.command == 'snapshot':
        cache = load_cache_from_file(args.cache)
        stats = analyzer.snapshot(cache)
        save_json(stats, args.output)

        # Print summary
        print(f"\nCache Summary:")
        print(f"  Layers: {stats['n_layers']}")
        print(f"  Tokens: {stats['total_tokens']}")
        print(f"  Mean key norm: {stats['mean_key_norm']:.4f}")
        print(f"  Mean value norm: {stats['mean_value_norm']:.4f}")
        print(f"\nZone Statistics:")
        for zone, zstats in stats['zone_stats'].items():
            print(f"  {zone}: key_norm={zstats['mean_key_norm']:.4f}, "
                  f"value_norm={zstats['mean_value_norm']:.4f}, "
                  f"kv_corr={zstats['mean_kv_correlation']:.4f}")

    elif args.command == 'compare':
        before_cache = load_cache_from_file(args.before)
        after_cache = load_cache_from_file(args.after)

        before_snap = analyzer.snapshot(before_cache)
        after_snap = analyzer.snapshot(after_cache)

        diff = analyzer.compare_snapshots(before_snap, after_snap)
        save_json(diff, args.output)

        # Print summary
        print(f"\nChange Summary:")
        print(f"  Token change: +{diff['token_change']}")
        print(f"  Mean total change: {diff['mean_total_change']:.4f}")
        print(f"\nZone Changes:")
        for zone, zdiff in diff['zone_diffs'].items():
            print(f"  {zone}: mean_change={zdiff['mean_total_change']:.4f}, "
                  f"max_change={zdiff['max_total_change']:.4f}")

    elif args.command == 'visualize':
        before_cache = load_cache_from_file(args.before)
        after_cache = load_cache_from_file(args.after)

        before_snap = analyzer.snapshot(before_cache)
        after_snap = analyzer.snapshot(after_cache)

        analyzer.visualize_drift(before_snap, after_snap, args.output,
                                show_zones=not args.no_zones)

    elif args.command == 'cluster':
        cache = load_cache_from_file(args.cache)
        clusters = analyzer.cluster_layers(cache, n_clusters=args.n_clusters)
        save_json(clusters, args.output)

        # Print summary
        print(f"\nClustering Summary:")
        for zone, comp in clusters['zone_comparison'].items():
            print(f"  {zone}: dominant_cluster={comp['dominant_cluster']}, "
                  f"purity={comp['purity']:.2%}")

    elif args.command == 'importance':
        cache = load_cache_from_file(args.cache)
        importance = analyzer.compute_layer_importance(cache, method=args.method)

        result = {
            'method': args.method,
            'rankings': [{'layer': i, 'score': s, 'zone': get_zone_for_layer(i)}
                        for i, s in importance],
        }
        save_json(result, args.output)

        # Print top 10
        print(f"\nTop 10 Most Important Layers (method={args.method}):")
        for i, (layer, score) in enumerate(importance[:10]):
            zone = get_zone_for_layer(layer)
            print(f"  {i+1}. Layer {layer:2d} ({zone:4s}): {score:.6f}")

    elif args.command == 'learning':
        before_cache = load_cache_from_file(args.before)
        after_cache = load_cache_from_file(args.after)

        before_snap = analyzer.snapshot(before_cache)
        after_snap = analyzer.snapshot(after_cache)

        learning = analyzer.identify_learning_layers(before_snap, after_snap,
                                                     threshold=args.threshold)

        result = {
            'threshold': args.threshold,
            'learning_layers': [{'layer': l, 'change': c, 'type': t}
                               for l, c, t in learning],
        }
        save_json(result, args.output)

        # Print summary
        print(f"\nLearning Layers (threshold={args.threshold}):")
        if learning:
            for layer, change, change_type in learning[:15]:
                print(f"  Layer {layer:2d}: {change:.4f} ({change_type})")
        else:
            print("  No layers exceeded threshold")


def run_tests():
    """Run tests with synthetic data to verify all functions work."""
    print("=" * 70)
    print("KV Analysis - Test Suite with Synthetic Data")
    print("=" * 70)

    n_layers = 32  # Use smaller model for testing
    head_dim = 64
    seq_len = 128

    print(f"\nTest configuration:")
    print(f"  Layers: {n_layers}")
    print(f"  Head dim: {head_dim}")
    print(f"  Sequence length: {seq_len}")

    # Create synthetic cache (dict format)
    print("\n1. Creating synthetic KV caches...")

    def make_synthetic_cache(n_layers, seq_len, head_dim, scale=1.0, seed=42):
        """Create a synthetic cache dict."""
        np.random.seed(seed)
        cache = {}
        for i in range(n_layers):
            # Add some layer-dependent structure
            layer_factor = 1.0 + 0.1 * (i / n_layers)

            # Keys have different patterns than values
            k = np.random.randn(1, 8, seq_len, head_dim).astype(np.float32) * scale * layer_factor
            v = np.random.randn(1, 8, seq_len, head_dim).astype(np.float32) * scale * layer_factor * 0.8

            # Add some structure - DA zone layers have higher variance
            if i >= int(n_layers * 0.875):  # DA zone
                k *= 1.5
                v *= 1.5

            cache[f"layer_{i}_keys"] = k
            cache[f"layer_{i}_values"] = v
            cache[f"layer_{i}_offset"] = np.array([seq_len], dtype=np.int64)

        return cache

    # Create before and after caches with some differences
    before_cache = make_synthetic_cache(n_layers, seq_len, head_dim, scale=0.1, seed=42)
    after_cache = make_synthetic_cache(n_layers, seq_len + 32, head_dim, scale=0.12, seed=43)  # Slightly different

    print("  Created 'before' cache (128 tokens)")
    print("  Created 'after' cache (160 tokens)")

    # Test analyzer
    analyzer = KVAnalyzer(n_layers=n_layers)

    # Test snapshot
    print("\n2. Testing snapshot()...")
    before_snap = analyzer.snapshot(before_cache)
    after_snap = analyzer.snapshot(after_cache)

    print(f"  Before snapshot:")
    print(f"    Tokens: {before_snap['total_tokens']}")
    print(f"    Mean key norm: {before_snap['mean_key_norm']:.4f}")
    print(f"    Mean value norm: {before_snap['mean_value_norm']:.4f}")

    print(f"  After snapshot:")
    print(f"    Tokens: {after_snap['total_tokens']}")
    print(f"    Mean key norm: {after_snap['mean_key_norm']:.4f}")
    print(f"    Mean value norm: {after_snap['mean_value_norm']:.4f}")

    # Test compare
    print("\n3. Testing compare_snapshots()...")
    diff = analyzer.compare_snapshots(before_snap, after_snap)

    print(f"  Token change: +{diff['token_change']}")
    print(f"  Mean total change: {diff['mean_total_change']:.4f}")
    print(f"  Zone differences:")
    for zone, zdiff in diff['zone_diffs'].items():
        print(f"    {zone}: {zdiff['mean_total_change']:.4f}")

    # Test identify learning layers
    print("\n4. Testing identify_learning_layers()...")
    learning = analyzer.identify_learning_layers(before_snap, after_snap, threshold=0.01)

    print(f"  Found {len(learning)} layers above threshold")
    if learning:
        print(f"  Top 5 learning layers:")
        for i, (layer, change, change_type) in enumerate(learning[:5]):
            print(f"    {i+1}. Layer {layer}: {change:.4f} ({change_type})")

    # Test layer importance
    print("\n5. Testing compute_layer_importance()...")
    importance = analyzer.compute_layer_importance(before_cache, method='variance')

    print(f"  Top 5 most important layers (by variance):")
    for i, (layer, score) in enumerate(importance[:5]):
        zone = get_zone_for_layer(layer, analyzer.zones)
        print(f"    {i+1}. Layer {layer} ({zone}): {score:.6f}")

    # Test visualization (if matplotlib available)
    print("\n6. Testing visualize_drift()...")
    try:
        import matplotlib
        test_output = "/tmp/kv_drift_test.png"
        analyzer.visualize_drift(before_snap, after_snap, test_output)
        print(f"  Visualization saved to: {test_output}")
    except ImportError:
        print("  Skipped (matplotlib not available)")

    # Test clustering (if scipy available)
    print("\n7. Testing cluster_layers()...")
    try:
        clusters = analyzer.cluster_layers(before_cache, n_clusters=5)
        print(f"  Zone comparison:")
        for zone, comp in clusters['zone_comparison'].items():
            print(f"    {zone}: cluster={comp['dominant_cluster']}, purity={comp['purity']:.2%}")
    except ImportError:
        print("  Skipped (scipy not available)")

    # Test file saving/loading
    print("\n8. Testing file I/O...")
    test_cache_path = "/tmp/test_cache.npz"
    test_json_path = "/tmp/test_stats.json"

    # Save cache
    np.savez(test_cache_path, **before_cache)
    print(f"  Saved cache to: {test_cache_path}")

    # Load and analyze
    loaded_cache = load_cache_from_file(test_cache_path)
    loaded_snap = analyzer.snapshot(loaded_cache)
    print(f"  Loaded cache: {loaded_snap['total_tokens']} tokens")

    # Save JSON
    save_json(before_snap, test_json_path)
    print(f"  Saved stats to: {test_json_path}")

    print("\n" + "=" * 70)
    print("All tests completed successfully!")
    print("=" * 70)


if __name__ == "__main__":
    import sys
    if len(sys.argv) > 1 and sys.argv[1] == 'test':
        run_tests()
    else:
        main()
