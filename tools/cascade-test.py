#!/usr/bin/env python3
"""
Cascade extraction test — fires metacognition queries at the GH200 server
with different signal levels and granularities, saves raw responses as
packets, and verifies data volumes match expectations.

Usage: python3 tools/cascade-test.py [--server URL]
"""

import json
import gzip
import os
import sys
import time
import hashlib
from datetime import datetime
from pathlib import Path

import requests

SERVER = os.environ.get("GH200_HOST", "http://198.51.100.1:8000")

# ── Metacognition queries ──────────────────────────────────────────────
QUERIES = [
    "What is the difference between pattern matching and genuine understanding?",
    "If you had to doubt one thing about your own reasoning right now, what would it be?",
    "Explain how you decide which words to generate next — not the textbook answer, your actual experience of it.",
    "What happens in your processing when you encounter a question you've never seen before versus one you've seen thousands of times?",
    "Can a system that predicts the next token ever truly be said to think?",
]

# ── Signal configurations at different cascade levels ──────────────────
CONFIGS = [
    {
        "name": "1_minimal",
        "desc": "No signals — baseline response only",
        "params": {},
        "expect_signals": [],
    },
    {
        "name": "2_light_kv",
        "desc": "KV cache only, zones mode, all 80 layers",
        "params": {
            "return_kv_cache": True,
            "signal_level": "zones",
        },
        "expect_signals": ["layer_stats"],
    },
    {
        "name": "3_standard",
        "desc": "KV + attention + residual + entropy_lens, all layers",
        "params": {
            "return_kv_cache": True,
            "signal_level": "zones",
            "return_attention": True,
            "return_residual": True,
            "return_entropy_lens": True,
        },
        "expect_signals": ["layer_stats", "attention_stats", "residual_stats", "entropy_lens_stats"],
    },
    {
        "name": "4_full_sampled",
        "desc": "All signals except logit_lens, heads mode, every 4th layer",
        "params": {
            "return_kv_cache": True,
            "signal_level": "heads",
            "kv_layer_step": 4,
            "return_attention": True,
            "return_residual": True,
            "return_gate": True,
            "return_rmsnorm": True,
            "return_q_proj": True,
            "return_entropy_lens": True,
            "return_spectral": True,
        },
        "expect_signals": ["layer_stats", "attention_stats", "residual_stats", "gate_stats",
                           "rmsnorm_stats", "q_proj_stats", "entropy_lens_stats", "spectral_stats"],
    },
    {
        "name": "5_research_all",
        "desc": "All 9 signals, heads mode, all 80 layers — maximum extraction",
        "params": {
            "return_kv_cache": True,
            "signal_level": "heads",
            "return_attention": True,
            "return_residual": True,
            "return_gate": True,
            "return_rmsnorm": True,
            "return_q_proj": True,
            "return_logit_lens": True,
            "return_entropy_lens": True,
            "return_spectral": True,
        },
        "expect_signals": ["layer_stats", "attention_stats", "residual_stats", "gate_stats",
                           "rmsnorm_stats", "q_proj_stats", "logit_lens_stats", "entropy_lens_stats",
                           "spectral_stats"],
    },
]

# ── Packet storage (matches eigen-packets format) ──────────────────────

PACKETS_DIR = Path.home() / ".gemma-studio" / "packets"

def save_packet(session_id: str, turn_idx: int, internals: dict, meta: dict) -> Path:
    """Save a packet in eigen-packets format (gzipped JSON)."""
    session_dir = PACKETS_DIR / session_id
    session_dir.mkdir(parents=True, exist_ok=True)

    packet = {
        "version": 1,
        "metadata": {
            "session_id": session_id,
            "turn_idx": turn_idx,
            "timestamp": meta["timestamp"],
            "server_url": SERVER,
            "model": meta.get("model", ""),
            "prompt": meta["prompt"],
            "elapsed_secs": meta["elapsed_secs"],
        },
        "internals": internals,
    }

    # Write compressed packet
    raw_json = json.dumps(packet).encode()
    compressed = gzip.compress(raw_json)
    packet_path = session_dir / f"{turn_idx:04d}.packet.gz"
    packet_path.write_bytes(compressed)

    # Update index
    index_path = session_dir / "index.json"
    if index_path.exists():
        idx = json.loads(index_path.read_text())
    else:
        idx = {
            "session_id": session_id,
            "server_url": SERVER,
            "model": meta.get("model", ""),
            "turns": [],
        }

    # Remove existing entry for this turn (idempotent)
    idx["turns"] = [t for t in idx["turns"] if t["turn_idx"] != turn_idx]
    idx["turns"].append({
        "turn_idx": turn_idx,
        "timestamp": meta["timestamp"],
        "prompt": meta["prompt"],
        "elapsed_secs": meta["elapsed_secs"],
        "compressed_bytes": len(compressed),
    })
    idx["turns"].sort(key=lambda t: t["turn_idx"])
    index_path.write_text(json.dumps(idx, indent=2))

    return packet_path, len(raw_json), len(compressed)


def count_scalars(internals: dict) -> int:
    """Count total numeric scalars in the internals response."""
    count = 0
    for key, val in internals.items():
        if isinstance(val, list):
            for entry in val:
                if isinstance(entry, dict):
                    count += sum(1 for v in entry.values() if isinstance(v, (int, float)))
        elif isinstance(val, dict):
            count += sum(1 for v in val.values() if isinstance(v, (int, float)))
    return count


def fire_query(query: str, signal_params: dict, timeout: int = 300) -> dict:
    """Send a completion request to the GH200 server."""
    body = {
        "messages": [{"role": "user", "content": query}],
        "max_tokens": 256,
        "temperature": 0.7,
    }
    body.update(signal_params)

    t0 = time.time()
    resp = requests.post(f"{SERVER}/v1/chat/completions", json=body, timeout=timeout)
    elapsed = time.time() - t0
    resp.raise_for_status()
    data = resp.json()
    data["_elapsed"] = elapsed
    return data


# ── Main ───────────────────────────────────────────────────────────────

def main():
    server = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else SERVER

    # Health check
    try:
        r = requests.get(f"{server}/health", timeout=5)
        r.raise_for_status()
        print(f"Server OK: {server}")
    except Exception as e:
        print(f"Server unreachable: {server} — {e}")
        sys.exit(1)

    session_id = f"cascade-test-{datetime.now().strftime('%Y%m%d-%H%M%S')}"
    print(f"Session: {session_id}")
    print(f"Queries: {len(QUERIES)} x {len(CONFIGS)} configs = {len(QUERIES) * len(CONFIGS)} requests")
    print("=" * 80)

    results = []
    turn_idx = 0

    for qi, query in enumerate(QUERIES):
        q_short = query[:60] + "..." if len(query) > 60 else query
        print(f"\nQ{qi+1}: {q_short}")

        for config in CONFIGS:
            t0 = time.time()
            sys.stdout.write(f"  [{config['name']:20s}] ")
            sys.stdout.flush()

            try:
                data = fire_query(query, config["params"])
                elapsed = data["_elapsed"]

                # Extract response
                choice = data.get("choices", [{}])[0]
                response = choice.get("message", {}).get("content", "")
                model = data.get("model", "unknown")

                # Extract internals
                internals = data.get("internals", {})
                if internals is None:
                    internals = {}

                # Check which signal arrays are present
                found_signals = []
                signal_details = {}
                for key in ["layer_stats", "attention_stats", "attn_stats",
                            "residual_stats", "gate_stats", "rmsnorm_stats",
                            "q_proj_stats", "logit_lens_stats", "entropy_lens_stats",
                            "spectral_stats"]:
                    arr = internals.get(key, [])
                    if isinstance(arr, list) and len(arr) > 0:
                        canonical = key.replace("attn_stats", "attention_stats")
                        found_signals.append(canonical)
                        signal_details[canonical] = len(arr)

                # Count scalars
                n_scalars = count_scalars(internals)

                # Save packet
                meta = {
                    "timestamp": datetime.now().isoformat(),
                    "prompt": query,
                    "elapsed_secs": elapsed,
                    "model": model,
                }
                packet_path, raw_size, gz_size = save_packet(
                    session_id, turn_idx, internals, meta
                )

                # Verify expected signals
                expected = set(config["expect_signals"])
                actual = set(found_signals)
                missing = expected - actual
                extra = actual - expected

                status = "OK" if not missing else f"MISSING: {missing}"
                if extra:
                    status += f" +EXTRA: {extra}"

                print(f"{elapsed:5.1f}s | {n_scalars:6d} scalars | "
                      f"raw {raw_size:7,d}B → gz {gz_size:6,d}B "
                      f"({100*gz_size/max(raw_size,1):.0f}%) | "
                      f"{len(found_signals)}/9 sigs | {status}")

                # Show signal array layer counts
                if signal_details:
                    detail_str = ", ".join(f"{k.replace('_stats','')}: {v}L"
                                          for k, v in sorted(signal_details.items()))
                    print(f"  {'':20s} signals: {detail_str}")

                results.append({
                    "turn_idx": turn_idx,
                    "query_idx": qi,
                    "config": config["name"],
                    "elapsed": elapsed,
                    "scalars": n_scalars,
                    "raw_bytes": raw_size,
                    "gz_bytes": gz_size,
                    "signals_found": len(found_signals),
                    "signals_expected": len(config["expect_signals"]),
                    "missing": list(missing),
                    "response_len": len(response),
                    "packet_path": str(packet_path),
                })

                turn_idx += 1

            except Exception as e:
                print(f"ERROR: {e}")
                results.append({
                    "turn_idx": turn_idx,
                    "query_idx": qi,
                    "config": config["name"],
                    "error": str(e),
                })
                turn_idx += 1

    # ── Summary ────────────────────────────────────────────────────────
    print("\n" + "=" * 80)
    print("SUMMARY")
    print("=" * 80)

    ok = [r for r in results if "error" not in r]
    errors = [r for r in results if "error" in r]
    missing_sigs = [r for r in ok if r.get("missing")]

    print(f"Total requests: {len(results)}")
    print(f"Successful:     {len(ok)}")
    print(f"Errors:         {len(errors)}")
    print(f"Missing sigs:   {len(missing_sigs)}")

    if ok:
        print(f"\nPackets saved:  {len(ok)}")
        total_raw = sum(r["raw_bytes"] for r in ok)
        total_gz = sum(r["gz_bytes"] for r in ok)
        print(f"Total raw:      {total_raw:,} bytes ({total_raw/1024:.1f} KB)")
        print(f"Total gzip:     {total_gz:,} bytes ({total_gz/1024:.1f} KB)")
        print(f"Compression:    {100*total_gz/max(total_raw,1):.0f}%")

        # Per-config summary
        print(f"\n{'Config':20s} {'Avg Time':>10s} {'Avg Scalars':>12s} {'Avg GZ':>10s}")
        print("-" * 55)
        for config in CONFIGS:
            cfg_results = [r for r in ok if r["config"] == config["name"]]
            if cfg_results:
                avg_time = sum(r["elapsed"] for r in cfg_results) / len(cfg_results)
                avg_scalars = sum(r["scalars"] for r in cfg_results) / len(cfg_results)
                avg_gz = sum(r["gz_bytes"] for r in cfg_results) / len(cfg_results)
                print(f"{config['name']:20s} {avg_time:9.1f}s {avg_scalars:11.0f} {avg_gz:9,.0f}B")

    # Verify packets on disk
    session_dir = PACKETS_DIR / session_id
    if session_dir.exists():
        packet_files = list(session_dir.glob("*.packet.gz"))
        index = session_dir / "index.json"
        print(f"\nPacket store: {session_dir}")
        print(f"Files:        {len(packet_files)} .packet.gz + index.json")
        if index.exists():
            idx = json.loads(index.read_text())
            print(f"Index turns:  {len(idx['turns'])}")
    else:
        print(f"\nWARNING: No packets directory at {session_dir}")

    if errors:
        print("\nERRORS:")
        for r in errors:
            print(f"  Turn {r['turn_idx']} ({r['config']}): {r['error']}")

    if missing_sigs:
        print("\nMISSING SIGNALS:")
        for r in missing_sigs:
            print(f"  Turn {r['turn_idx']} ({r['config']}): {r['missing']}")

    print(f"\nSession ID: {session_id}")
    return 0 if not errors and not missing_sigs else 1


if __name__ == "__main__":
    sys.exit(main())
