#!/usr/bin/env python3
"""
KV Cache Manager for Socratic Learning Experiments.

Handles saving, loading, and organizing KV caches on external storage.
All caches are saved to ~/Lexar/socratic-experiments/caches/
"""

import os
import json
import hashlib
from datetime import datetime
from pathlib import Path
from typing import Optional, Dict, Any, List

import numpy as np
import mlx.core as mx

# Storage paths
LEXAR_BASE = Path.home() / "Lexar" / "socratic-experiments"
CACHE_DIR = LEXAR_BASE / "caches"
ADAPTER_DIR = LEXAR_BASE / "adapters"
RESULTS_DIR = LEXAR_BASE / "results"
LOGS_DIR = LEXAR_BASE / "logs"


def ensure_dirs():
    """Ensure all storage directories exist."""
    for d in [CACHE_DIR, ADAPTER_DIR, RESULTS_DIR, LOGS_DIR]:
        d.mkdir(parents=True, exist_ok=True)


def cache_filename(
    experiment_name: str,
    turn: int,
    discourse_id: Optional[str] = None,
    timestamp: Optional[datetime] = None
) -> str:
    """Generate consistent cache filename.

    Format: {experiment}_{discourse}_{turn}_{timestamp}.npz
    Example: bio_structured_d001_turn05_20260124_145230.npz
    """
    ts = timestamp or datetime.now()
    ts_str = ts.strftime("%Y%m%d_%H%M%S")
    d_id = discourse_id or "d000"
    return f"{experiment_name}_{d_id}_turn{turn:02d}_{ts_str}.npz"


def save_kv_cache(
    cache: List,
    experiment_name: str,
    turn: int,
    discourse_id: Optional[str] = None,
    metadata: Optional[Dict[str, Any]] = None
) -> Path:
    """Save KV cache to Lexar drive.

    Args:
        cache: List of KVCache objects from model.make_cache()
        experiment_name: Name of the experiment (e.g., "bio_structured", "hebbian")
        turn: Dialogue turn number
        discourse_id: Optional discourse identifier
        metadata: Optional metadata dict to save alongside

    Returns:
        Path to saved cache file
    """
    ensure_dirs()

    # Extract keys and values from cache
    cache_data = {}
    for idx, lc in enumerate(cache):
        if hasattr(lc, 'keys') and hasattr(lc, 'values'):
            # Convert MLX arrays to numpy
            k = np.array(lc.keys)
            v = np.array(lc.values)
            cache_data[f"layer_{idx:02d}_keys"] = k
            cache_data[f"layer_{idx:02d}_values"] = v
            cache_data[f"layer_{idx:02d}_offset"] = np.array([lc.offset])

    # Add metadata
    meta = metadata or {}
    meta.update({
        "experiment": experiment_name,
        "turn": turn,
        "discourse_id": discourse_id,
        "timestamp": datetime.now().isoformat(),
        "n_layers": len(cache),
        "total_offset": cache[0].offset if cache else 0,
    })
    cache_data["metadata"] = np.array([json.dumps(meta)])

    # Generate filename and save
    filename = cache_filename(experiment_name, turn, discourse_id)
    filepath = CACHE_DIR / filename

    np.savez_compressed(filepath, **cache_data)

    # Also save metadata as JSON for easy inspection
    meta_path = filepath.with_suffix('.json')
    with open(meta_path, 'w') as f:
        json.dump(meta, f, indent=2)

    print(f"Saved cache: {filepath} ({filepath.stat().st_size / 1e6:.1f} MB)")
    return filepath


def load_kv_cache(filepath: Path) -> Dict[str, Any]:
    """Load KV cache from file.

    Returns dict with:
        - layers: List of (keys, values, offset) tuples
        - metadata: Dict of cache metadata
    """
    data = np.load(filepath, allow_pickle=True)

    # Extract metadata
    if "metadata" in data:
        metadata = json.loads(str(data["metadata"][0]))
    else:
        metadata = {}

    # Extract layers
    layers = []
    layer_idx = 0
    while f"layer_{layer_idx:02d}_keys" in data:
        k = data[f"layer_{layer_idx:02d}_keys"]
        v = data[f"layer_{layer_idx:02d}_values"]
        offset = int(data[f"layer_{layer_idx:02d}_offset"][0])
        layers.append({"keys": k, "values": v, "offset": offset})
        layer_idx += 1

    return {
        "layers": layers,
        "metadata": metadata,
        "n_layers": len(layers),
    }


def list_caches(experiment_filter: Optional[str] = None) -> List[Dict[str, Any]]:
    """List all saved caches, optionally filtered by experiment name."""
    ensure_dirs()

    caches = []
    for npz_file in sorted(CACHE_DIR.glob("*.npz")):
        # Load just metadata
        meta_file = npz_file.with_suffix('.json')
        if meta_file.exists():
            with open(meta_file) as f:
                meta = json.load(f)
        else:
            try:
                data = np.load(npz_file, allow_pickle=True)
                if "metadata" in data:
                    meta = json.loads(str(data["metadata"][0]))
                else:
                    meta = {"experiment": "unknown"}
            except:
                meta = {"experiment": "unknown"}

        if experiment_filter and meta.get("experiment") != experiment_filter:
            continue

        caches.append({
            "path": npz_file,
            "size_mb": npz_file.stat().st_size / 1e6,
            "metadata": meta,
        })

    return caches


def compute_cache_hash(cache: List) -> str:
    """Compute hash of cache content for change detection."""
    hasher = hashlib.md5()
    for idx, lc in enumerate(cache):
        if hasattr(lc, 'keys') and hasattr(lc, 'values'):
            k = np.array(lc.keys[:, :, :lc.offset, :]).tobytes()
            v = np.array(lc.values[:, :, :lc.offset, :]).tobytes()
            hasher.update(k)
            hasher.update(v)
    return hasher.hexdigest()[:16]


class CacheTracker:
    """Track cache changes across dialogue turns for an experiment."""

    def __init__(self, experiment_name: str, discourse_id: Optional[str] = None):
        self.experiment_name = experiment_name
        self.discourse_id = discourse_id or f"d{datetime.now().strftime('%H%M%S')}"
        self.turn = 0
        self.hashes = []
        self.paths = []

    def save_turn(self, cache: List, metadata: Optional[Dict[str, Any]] = None) -> Path:
        """Save cache for current turn and increment."""
        meta = metadata or {}
        meta["cache_hash"] = compute_cache_hash(cache)
        meta["previous_hash"] = self.hashes[-1] if self.hashes else None

        path = save_kv_cache(
            cache,
            self.experiment_name,
            self.turn,
            self.discourse_id,
            meta
        )

        self.hashes.append(meta["cache_hash"])
        self.paths.append(path)
        self.turn += 1

        return path

    def summary(self) -> Dict[str, Any]:
        """Get summary of tracked caches."""
        return {
            "experiment": self.experiment_name,
            "discourse_id": self.discourse_id,
            "turns": self.turn,
            "hashes": self.hashes,
            "paths": [str(p) for p in self.paths],
            "total_size_mb": sum(p.stat().st_size for p in self.paths) / 1e6,
        }


# Convenience function for quick cache saving in experiments
def quick_save(cache: List, name: str, turn: int = 0, **kwargs) -> Path:
    """Quick save a cache with minimal arguments."""
    return save_kv_cache(cache, name, turn, metadata=kwargs)


if __name__ == "__main__":
    # Show cache listing
    print("=" * 60)
    print("KV Cache Manager")
    print("=" * 60)
    print(f"\nStorage: {CACHE_DIR}")

    caches = list_caches()
    if caches:
        print(f"\nFound {len(caches)} cached experiments:\n")
        for c in caches:
            meta = c['metadata']
            print(f"  {c['path'].name}")
            print(f"    Experiment: {meta.get('experiment', 'unknown')}")
            print(f"    Turn: {meta.get('turn', '?')}, Size: {c['size_mb']:.1f} MB")
            print()
    else:
        print("\nNo caches found yet.")

    print("\nUsage:")
    print("  from cache_manager import CacheTracker, quick_save")
    print("  tracker = CacheTracker('my_experiment')")
    print("  tracker.save_turn(model_cache, {'prompt': 'What is consciousness?'})")
