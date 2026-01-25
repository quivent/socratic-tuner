#!/usr/bin/env python3
"""
Checkpoint Manager for Socratic Tuner

Save and restore training state across sessions using safetensors format.
Falls back to npz if safetensors not available.

Features:
- KV cache persistence (keys, values, offsets per layer)
- LoRA weight persistence (lora_a, lora_b per projection)
- Metadata and conversation history
- Checkpoint listing and management

Usage:
    from checkpoint import CheckpointManager, CheckpointMetadata

    manager = CheckpointManager("./checkpoints")

    # Save
    metadata = CheckpointMetadata(model_path="...", n_layers=80)
    manager.save(model, cache, metadata, conversation, wave_results)

    # Later - restore
    data = manager.load("./checkpoints/checkpoint_20240115_143022", model, cache)
"""

import os
import json
from datetime import datetime
from pathlib import Path
from typing import Dict, Any, Optional, List
from dataclasses import dataclass, asdict, field

import numpy as np

# Try safetensors, fall back to npz
try:
    from safetensors.numpy import save_file, load_file
    HAS_SAFETENSORS = True
except ImportError:
    HAS_SAFETENSORS = False
    print("Warning: safetensors not installed. Using npz format (slower).")
    print("Install with: pip install safetensors")


@dataclass
class CheckpointMetadata:
    """Metadata saved alongside checkpoint."""

    # Version for compatibility
    version: str = "1.0"

    # Model info
    model_path: str = ""
    n_layers: int = 80
    n_kv_heads: int = 8
    lora_rank: int = 32
    lora_alpha: int = 64

    # Session info
    created_at: str = ""
    cache_tokens: int = 0
    total_learning_steps: int = 0
    total_delta_applied: float = 0.0

    # Wave params at save time
    wave_params: Optional[Dict[str, Any]] = None

    # Conversation summary
    n_turns: int = 0
    topics: Optional[List[str]] = None

    # Bio params if used
    bio_mode: bool = False
    zone_gains: Optional[Dict[str, float]] = None

    def __post_init__(self):
        if self.wave_params is None:
            self.wave_params = {}
        if self.topics is None:
            self.topics = []


class CheckpointManager:
    """
    Save and restore training state across sessions.

    Handles:
    - KV cache (keys, values, offsets per layer)
    - LoRA weights (lora_a, lora_b per projection)
    - Metadata (model info, params, timestamps)
    - Session data (conversation, wave results)

    Directory structure:
        checkpoints/
            checkpoint_20240115_143022/
                cache.safetensors       # KV cache
                lora.safetensors        # LoRA weights
                metadata.json           # Checkpoint metadata
                session.json            # Conversation and results
    """

    def __init__(self, checkpoint_dir: str = "./checkpoints"):
        self.checkpoint_dir = Path(checkpoint_dir)
        self.checkpoint_dir.mkdir(parents=True, exist_ok=True)

    def save(
        self,
        model,
        cache,
        metadata: CheckpointMetadata,
        conversation: List[Dict] = None,
        wave_results: List[Dict] = None,
        name: str = None
    ) -> str:
        """
        Save complete training state.

        Args:
            model: The MLX model with LoRA layers
            cache: KV cache from model
            metadata: CheckpointMetadata with model/session info
            conversation: List of conversation turns (optional)
            wave_results: List of wave propagation results (optional)
            name: Checkpoint name (auto-generated if None)

        Returns:
            Path to saved checkpoint directory
        """
        import mlx.core as mx

        if name is None:
            name = f"checkpoint_{datetime.now().strftime('%Y%m%d_%H%M%S')}"

        checkpoint_path = self.checkpoint_dir / name
        checkpoint_path.mkdir(exist_ok=True)

        # 1. Save KV cache
        print(f"Saving KV cache...")
        cache_tensors = {}
        for i, lc in enumerate(cache):
            cache_tensors[f"layer_{i}_keys"] = np.array(lc.keys)
            cache_tensors[f"layer_{i}_values"] = np.array(lc.values)
            # Store offset in array (safetensors requires arrays)
            cache_tensors[f"layer_{i}_offset"] = np.array([lc.offset], dtype=np.int64)

        if HAS_SAFETENSORS:
            save_file(cache_tensors, str(checkpoint_path / "cache.safetensors"))
        else:
            np.savez(str(checkpoint_path / "cache.npz"), **cache_tensors)

        # 2. Save LoRA weights
        print(f"Saving LoRA weights...")
        lora_tensors = {}
        lora_count = 0
        for idx, layer in enumerate(model.model.layers):
            for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                proj = getattr(layer.self_attn, proj_name)
                if hasattr(proj, 'lora_a'):
                    lora_tensors[f"layers.{idx}.{proj_name}.lora_a"] = np.array(proj.lora_a)
                    lora_tensors[f"layers.{idx}.{proj_name}.lora_b"] = np.array(proj.lora_b)
                    lora_count += 1

        if HAS_SAFETENSORS:
            save_file(lora_tensors, str(checkpoint_path / "lora.safetensors"))
        else:
            np.savez(str(checkpoint_path / "lora.npz"), **lora_tensors)

        # 3. Save metadata
        metadata.created_at = datetime.now().isoformat()
        metadata.cache_tokens = cache[0].offset if cache else 0
        metadata.n_turns = len(conversation) if conversation else 0

        with open(checkpoint_path / "metadata.json", 'w') as f:
            json.dump(asdict(metadata), f, indent=2, default=str)

        # 4. Save session data
        session_data = {
            "conversation": conversation or [],
            "wave_results": wave_results or [],
        }
        with open(checkpoint_path / "session.json", 'w') as f:
            json.dump(session_data, f, indent=2, default=_json_default)

        print(f"Checkpoint saved: {checkpoint_path}")
        print(f"  Cache: {len(cache_tensors) // 3} layers, {metadata.cache_tokens} tokens")
        print(f"  LoRA: {lora_count} projections")
        print(f"  Conversation: {metadata.n_turns} turns")

        return str(checkpoint_path)

    def load(
        self,
        checkpoint_path: str,
        model=None,
        cache=None
    ) -> Dict[str, Any]:
        """
        Load checkpoint. Returns metadata and optionally restores model/cache.

        Args:
            checkpoint_path: Path to checkpoint directory
            model: If provided, restore LoRA weights to this model
            cache: If provided, restore KV cache

        Returns:
            Dict with:
                - metadata: CheckpointMetadata as dict
                - conversation: List of conversation turns
                - wave_results: List of wave results
        """
        import mlx.core as mx

        checkpoint_path = Path(checkpoint_path)

        if not checkpoint_path.exists():
            raise FileNotFoundError(f"Checkpoint not found: {checkpoint_path}")

        # 1. Load metadata
        with open(checkpoint_path / "metadata.json") as f:
            metadata = json.load(f)

        print(f"Loading checkpoint: {checkpoint_path.name}")
        print(f"  Created: {metadata.get('created_at', 'unknown')}")
        print(f"  Cache tokens: {metadata.get('cache_tokens', 0)}")
        print(f"  Turns: {metadata.get('n_turns', 0)}")

        # 2. Load session data
        with open(checkpoint_path / "session.json") as f:
            session = json.load(f)

        # 3. Restore cache if provided
        if cache is not None:
            print("Restoring KV cache...")

            if HAS_SAFETENSORS and (checkpoint_path / "cache.safetensors").exists():
                cache_tensors = load_file(str(checkpoint_path / "cache.safetensors"))
            elif (checkpoint_path / "cache.npz").exists():
                cache_tensors = dict(np.load(str(checkpoint_path / "cache.npz")))
            else:
                raise FileNotFoundError("No cache file found in checkpoint")

            for i, lc in enumerate(cache):
                key_keys = f"layer_{i}_keys"
                key_values = f"layer_{i}_values"
                key_offset = f"layer_{i}_offset"

                if key_keys in cache_tensors:
                    lc.keys = mx.array(cache_tensors[key_keys])
                    lc.values = mx.array(cache_tensors[key_values])
                    lc.offset = int(cache_tensors[key_offset][0])

            mx.eval(cache)
            print(f"  Restored {len(cache)} cache layers")

        # 4. Restore LoRA if provided
        if model is not None:
            print("Restoring LoRA weights...")

            if HAS_SAFETENSORS and (checkpoint_path / "lora.safetensors").exists():
                lora_tensors = load_file(str(checkpoint_path / "lora.safetensors"))
            elif (checkpoint_path / "lora.npz").exists():
                lora_tensors = dict(np.load(str(checkpoint_path / "lora.npz")))
            else:
                raise FileNotFoundError("No LoRA file found in checkpoint")

            restored_count = 0
            for idx, layer in enumerate(model.model.layers):
                for proj_name in ['q_proj', 'k_proj', 'v_proj', 'o_proj']:
                    key_a = f"layers.{idx}.{proj_name}.lora_a"
                    key_b = f"layers.{idx}.{proj_name}.lora_b"

                    if key_a in lora_tensors:
                        proj = getattr(layer.self_attn, proj_name)
                        proj.lora_a = mx.array(lora_tensors[key_a])
                        proj.lora_b = mx.array(lora_tensors[key_b])
                        restored_count += 1

            mx.eval(model.parameters())
            print(f"  Restored {restored_count} LoRA projections")

        return {
            "metadata": metadata,
            "conversation": session.get("conversation", []),
            "wave_results": session.get("wave_results", []),
        }

    def list_checkpoints(self) -> List[Dict[str, Any]]:
        """
        List all available checkpoints.

        Returns:
            List of dicts with checkpoint info, sorted by creation time
        """
        checkpoints = []

        for path in sorted(self.checkpoint_dir.iterdir()):
            if path.is_dir() and (path / "metadata.json").exists():
                try:
                    with open(path / "metadata.json") as f:
                        meta = json.load(f)

                    checkpoints.append({
                        "path": str(path),
                        "name": path.name,
                        "created_at": meta.get("created_at"),
                        "cache_tokens": meta.get("cache_tokens", 0),
                        "n_turns": meta.get("n_turns", 0),
                        "total_delta": meta.get("total_delta_applied", 0),
                        "model_path": meta.get("model_path", "unknown"),
                        "topics": meta.get("topics", []),
                    })
                except Exception as e:
                    print(f"Warning: Could not read checkpoint {path.name}: {e}")

        return sorted(checkpoints, key=lambda x: x.get("created_at", ""))

    def delete(self, checkpoint_path: str) -> bool:
        """
        Delete a checkpoint.

        Args:
            checkpoint_path: Path to checkpoint directory

        Returns:
            True if deleted, False if not found
        """
        import shutil

        path = Path(checkpoint_path)
        if not path.exists():
            return False

        shutil.rmtree(path)
        print(f"Deleted checkpoint: {path}")
        return True

    def get_latest(self) -> Optional[str]:
        """Get path to most recent checkpoint."""
        checkpoints = self.list_checkpoints()
        if checkpoints:
            return checkpoints[-1]["path"]
        return None


def _json_default(obj):
    """JSON serializer for objects not serializable by default."""
    if hasattr(obj, 'tolist'):
        return obj.tolist()
    if hasattr(obj, '__dict__'):
        return obj.__dict__
    return str(obj)


# ============================================================================
# CLI
# ============================================================================

def main():
    """CLI for checkpoint management."""
    import argparse

    parser = argparse.ArgumentParser(description="Checkpoint Manager for Socratic Tuner")
    parser.add_argument("--dir", default="./checkpoints", help="Checkpoint directory")

    subparsers = parser.add_subparsers(dest="command")

    # List command
    list_parser = subparsers.add_parser("list", help="List all checkpoints")

    # Info command
    info_parser = subparsers.add_parser("info", help="Show checkpoint details")
    info_parser.add_argument("name", help="Checkpoint name or path")

    # Delete command
    delete_parser = subparsers.add_parser("delete", help="Delete a checkpoint")
    delete_parser.add_argument("name", help="Checkpoint name or path")

    args = parser.parse_args()

    manager = CheckpointManager(args.dir)

    if args.command == "list":
        checkpoints = manager.list_checkpoints()
        if not checkpoints:
            print("No checkpoints found.")
            return

        print(f"\nCheckpoints in {args.dir}:")
        print("-" * 80)
        print(f"{'Name':<35} {'Created':<20} {'Tokens':>8} {'Turns':>6} {'Delta':>12}")
        print("-" * 80)

        for cp in checkpoints:
            created = cp['created_at'][:19] if cp['created_at'] else 'unknown'
            print(f"{cp['name']:<35} {created:<20} {cp['cache_tokens']:>8} "
                  f"{cp['n_turns']:>6} {cp['total_delta']:>12.2e}")

    elif args.command == "info":
        # Find checkpoint
        path = Path(args.name)
        if not path.exists():
            path = manager.checkpoint_dir / args.name

        if not path.exists():
            print(f"Checkpoint not found: {args.name}")
            return

        with open(path / "metadata.json") as f:
            meta = json.load(f)

        print(f"\nCheckpoint: {path.name}")
        print("=" * 60)

        for key, value in meta.items():
            if isinstance(value, dict):
                print(f"{key}:")
                for k, v in value.items():
                    print(f"  {k}: {v}")
            else:
                print(f"{key}: {value}")

    elif args.command == "delete":
        path = Path(args.name)
        if not path.exists():
            path = manager.checkpoint_dir / args.name

        confirm = input(f"Delete checkpoint {path}? [y/N] ")
        if confirm.lower() == 'y':
            manager.delete(str(path))
        else:
            print("Cancelled.")

    else:
        parser.print_help()


if __name__ == "__main__":
    main()
