#!/usr/bin/env python3
"""
gh200-deploy.py — Unified GH200 deployment for the socratic-kv-signals llama.cpp fork.

Replaces deploy-llama-server.sh and gh200-pipeline.sh with a single script
that uses direct scp (no git patches), verifies signals + adapter endpoints,
and writes a v2 manifest with capabilities.

Usage:
    ./tools/gh200-deploy.py              # Full deploy + verify + manifest
    ./tools/gh200-deploy.py --status     # Check remote server health + GPU
    ./tools/gh200-deploy.py --verify     # Test signals + adapters on running server
    ./tools/gh200-deploy.py --stop       # Stop the remote server
    ./tools/gh200-deploy.py --restart    # Stop + start (no rebuild)
    ./tools/gh200-deploy.py --logs       # Tail remote server log
    ./tools/gh200-deploy.py --json       # Full deploy, JSON output for agents
    ./tools/gh200-deploy.py --dry-run    # Show what would be deployed

For agents:
    result=$(./tools/gh200-deploy.py --json 2>/dev/null)
"""

import argparse
import json
import os
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import URLError
from urllib.request import Request, urlopen

# ── Configuration ────────────────────────────────────────────────────

REMOTE_HOST = os.environ.get("GH200_HOST", "198.51.100.1")
REMOTE_USER = os.environ.get("GH200_USER", "ubuntu")
SSH_KEY = os.environ.get("GH200_SSH_KEY", str(Path.home() / ".ssh/Llama.pem"))
SERVER_PORT = int(os.environ.get("GH200_PORT", "8080"))
CTX_SIZE = int(os.environ.get("GH200_CTX", "131072"))
PARALLEL = int(os.environ.get("GH200_PARALLEL", "2"))
GPU_LAYERS = 99

LOCAL_LLAMA = Path.home() / "llama.cpp"
REMOTE_LLAMA = "/home/ubuntu/llama.cpp"
REMOTE_MODEL = "/home/ubuntu/models/Llama-3.3-70B-Instruct-Q4_K_M.gguf"
REMOTE_LOG = "/home/ubuntu/llama-server.log"

MANIFEST_DIR = Path.home() / ".conduct/deployments"
MANIFEST_PATH = MANIFEST_DIR / "active.json"

# ── File Manifest ────────────────────────────────────────────────────
# Exact files that make up the socratic-kv-signals fork.
# When we modify more files, we add them here.

SOURCE_FILES = [
    "tools/server/server.cpp",
    "tools/server/server-context.cpp",
    "tools/server/server-context.h",
    "tools/server/server-task.cpp",
    "tools/server/server-task.h",
    "tools/socratic-train.py",
]

# All 9 signal types we expect from the fork
SIGNAL_TYPES = [
    "layer_stats",
    "attention_stats",
    "residual_stats",
    "gate_stats",
    "rmsnorm_stats",
    "q_proj_stats",
    "logit_lens_stats",
    "entropy_lens_stats",
    "spectral_stats",
]

SIGNAL_NAMES = [
    "kv_cache", "attention", "residual", "gate", "rmsnorm",
    "q_proj", "logit_lens", "entropy_lens", "spectral",
]

REQUEST_FLAGS = [f"return_{name}" for name in SIGNAL_NAMES]

# ── Colors (all human output goes to stderr) ─────────────────────────

CYAN = "\033[0;36m"
GREEN = "\033[0;32m"
YELLOW = "\033[1;33m"
RED = "\033[0;31m"
NC = "\033[0m"


def log(msg):
    print(f"{CYAN}[deploy]{NC} {msg}", file=sys.stderr)


def ok(msg):
    print(f"{GREEN}[ok]{NC}     {msg}", file=sys.stderr)


def warn(msg):
    print(f"{YELLOW}[warn]{NC}   {msg}", file=sys.stderr)


def err(msg):
    print(f"{RED}[err]{NC}    {msg}", file=sys.stderr)


# ── SSH/SCP helpers ──────────────────────────────────────────────────

SSH_BASE = [
    "ssh", "-i", SSH_KEY,
    "-o", "ConnectTimeout=10",
    "-o", "StrictHostKeyChecking=no",
]


def ssh_target():
    return f"{REMOTE_USER}@{REMOTE_HOST}"


def ssh_run(command: str, check=True, capture=False) -> subprocess.CompletedProcess:
    """Run a command on the remote host via SSH."""
    args = SSH_BASE + [ssh_target(), command]
    return subprocess.run(
        args,
        capture_output=capture,
        text=True,
        check=check,
    )


def scp_upload(local_path: str, remote_path: str):
    """Upload a file via scp."""
    subprocess.run(
        ["scp", "-i", SSH_KEY, "-o", "StrictHostKeyChecking=no",
         local_path, f"{ssh_target()}:{remote_path}"],
        capture_output=True,
        check=True,
    )


def check_ssh():
    log(f"Testing SSH connection to {REMOTE_HOST}...")
    try:
        ssh_run("echo ok", capture=True)
        ok("SSH connection established")
    except subprocess.CalledProcessError:
        err(f"Cannot connect to {REMOTE_HOST}. Check SSH key and network.")
        raise SystemExit(1)


# ── HTTP helpers ─────────────────────────────────────────────────────

def endpoint():
    return f"http://{REMOTE_HOST}:{SERVER_PORT}"


def http_get(path: str, timeout: float = 10) -> dict | None:
    """GET a JSON endpoint. Returns parsed dict or None on failure."""
    try:
        req = Request(f"{endpoint()}{path}")
        with urlopen(req, timeout=timeout) as resp:
            return json.loads(resp.read())
    except (URLError, json.JSONDecodeError, OSError):
        return None


def http_post(path: str, body: dict, timeout: float = 60) -> dict | None:
    """POST JSON to an endpoint. Returns parsed dict or None on failure."""
    try:
        data = json.dumps(body).encode()
        req = Request(f"{endpoint()}{path}", data=data,
                      headers={"Content-Type": "application/json"})
        with urlopen(req, timeout=timeout) as resp:
            return json.loads(resp.read())
    except (URLError, json.JSONDecodeError, OSError):
        return None


def health_ok() -> bool:
    """Check if server /health returns ok."""
    try:
        req = Request(f"{endpoint()}/health")
        with urlopen(req, timeout=5) as resp:
            return resp.status == 200
    except (URLError, OSError):
        return False


# ── JSON output ──────────────────────────────────────────────────────

def output_json(status: str, signal_count: int = 0,
                adapter_endpoints: bool = False, message: str = ""):
    """Write machine-readable JSON to stdout."""
    print(json.dumps({
        "status": status,
        "endpoint": endpoint(),
        "signal_count": signal_count,
        "adapter_endpoints": adapter_endpoints,
        "message": message,
    }, indent=2))


# ── Server lifecycle ─────────────────────────────────────────────────

def stop_server():
    log("Stopping remote llama-server...")
    ssh_run(
        "if pgrep llama-server >/dev/null 2>&1; then "
        "kill $(pgrep llama-server) 2>/dev/null; sleep 2; "
        "if pgrep llama-server >/dev/null 2>&1; then "
        "kill -9 $(pgrep llama-server) 2>/dev/null; sleep 1; fi; fi",
        check=False,
    )
    result = ssh_run("pgrep llama-server", check=False, capture=True)
    if result.returncode == 0:
        err("Failed to stop server")
        raise SystemExit(1)
    ok("Server stopped")


def start_server():
    log(f"Starting llama-server on port {SERVER_PORT}...")
    ssh_run(
        f"nohup {REMOTE_LLAMA}/build/bin/llama-server "
        f"--model {REMOTE_MODEL} "
        f"--ctx-size {CTX_SIZE} "
        f"--parallel {PARALLEL} "
        f"--n-gpu-layers {GPU_LAYERS} "
        f"--host 0.0.0.0 "
        f"--port {SERVER_PORT} "
        f"> {REMOTE_LOG} 2>&1 &",
        check=False,
    )

    log("Waiting for model to load (~20-30s for 70B Q4)...")
    for _ in range(60):
        time.sleep(2)
        if health_ok():
            ok(f"Server healthy on port {SERVER_PORT}")
            return
        # Check if process died
        result = ssh_run("pgrep llama-server", check=False, capture=True)
        if result.returncode != 0:
            err("Server process died during startup. Last 10 lines of log:")
            ssh_run(f"tail -10 {REMOTE_LOG}", check=False)
            raise SystemExit(1)
        print(".", end="", file=sys.stderr, flush=True)

    print(file=sys.stderr)
    err("Server did not become healthy after 120s")
    raise SystemExit(1)


# ── Verify ───────────────────────────────────────────────────────────

def verify() -> tuple[int, int]:
    """Three-phase verification. Returns (signal_count, adapter_pass)."""

    # Phase 1: Health
    log("Phase 1/3: Health check...")
    if not health_ok():
        err(f"Health: server not responding at {endpoint()}")
        raise SystemExit(1)
    ok("Health: server responding")

    # Phase 2: Signals
    log("Phase 2/3: Signal extraction test...")
    result = http_post("/v1/chat/completions", {
        "model": "llama",
        "messages": [{"role": "user", "content": "What is 2+2?"}],
        "max_tokens": 8,
        "return_kv_cache": True,
        "kv_layer_step": 8,
        "return_attention": True,
        "return_residual": True,
        "return_gate": True,
        "return_rmsnorm": True,
        "return_q_proj": True,
        "return_logit_lens": True,
        "return_entropy_lens": True,
        "return_spectral": True,
    }, timeout=120)

    signal_count = 0
    if result:
        internals = result.get("internals", {})
        for st in SIGNAL_TYPES:
            arr = internals.get(st, [])
            n = len(arr)
            if n > 0:
                ok(f"  {st:24s} {n} entries")
                signal_count += 1
            else:
                warn(f"  {st:24s} EMPTY")

        if signal_count >= 5:
            ok(f"Signals: {signal_count}/9 types returning data")
        elif signal_count > 0:
            warn(f"Signals: only {signal_count}/9 types (5 minimum expected)")
        else:
            err("Signals: no data returned")
    else:
        err("Signals: failed to get chat completion")

    # Phase 3: Adapter endpoints
    log("Phase 3/3: Adapter endpoint test...")
    adapter_pass = 0

    current = http_get("/v1/adapters/current")
    if current and "adapters" in current:
        ok("  GET  /v1/adapters/current  — ok")
        adapter_pass += 1
    else:
        warn("  GET  /v1/adapters/current  — failed or missing")

    unload = http_post("/v1/adapters/unload", {})
    if unload and unload.get("status") == "unloaded":
        ok("  POST /v1/adapters/unload   — ok")
        adapter_pass += 1
    else:
        warn("  POST /v1/adapters/unload   — failed or missing")

    if adapter_pass == 2:
        ok(f"Adapters: {adapter_pass}/2 endpoints verified")
    else:
        warn(f"Adapters: {adapter_pass}/2 endpoints (load/train skipped — no test fixtures)")

    # Summary table
    print(file=sys.stderr)
    log("Verification Summary")
    log(f"  Health:    ok")
    log(f"  Signals:   {signal_count}/9 types")
    log(f"  Adapters:  {adapter_pass}/2 endpoints")

    return signal_count, adapter_pass


# ── Manifest ─────────────────────────────────────────────────────────

def write_manifest(signal_count: int = 9, adapters_ok: bool = True):
    MANIFEST_DIR.mkdir(parents=True, exist_ok=True)
    timestamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    manifest = {
        "version": "2",
        "backend": "llama.cpp",
        "fork": "socratic-kv-signals",
        "model": "Llama 3.3 70B Instruct",
        "model_id": "llama-3.3-70b",
        "gguf_file": "Llama-3.3-70B-Instruct-Q4_K_M.gguf",
        "precision": "Q4_K_M",
        "host": REMOTE_HOST,
        "port": SERVER_PORT,
        "endpoint": endpoint(),
        "context_length": CTX_SIZE,
        "deployed_at": timestamp,
        "signals": {
            "enabled": signal_count > 0,
            "types": SIGNAL_NAMES,
            "request_flags": REQUEST_FLAGS,
        },
        "capabilities": {
            "adapters": adapters_ok,
            "training": True,
            "steering": False,
            "sessions": False,
            "merge": False,
        },
    }

    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n")
    ok(f"Manifest written: {MANIFEST_PATH}")


# ── Modes ────────────────────────────────────────────────────────────

def do_deploy(args):
    log("=" * 63)
    log("  GH200 Deploy — socratic-kv-signals")
    log(f"  Target: {REMOTE_USER}@{REMOTE_HOST}:{SERVER_PORT}")
    log(f"  Model:  Llama 3.3 70B Q4_K_M")
    log(f"  Files:  {len(SOURCE_FILES)} source files via scp")
    log(f"  Ctx:    {CTX_SIZE} tokens, {PARALLEL} parallel slots")
    log("=" * 63)
    print(file=sys.stderr)

    if args.dry_run:
        log(f"[DRY RUN] Files to deploy from {LOCAL_LLAMA}:")
        for f in SOURCE_FILES:
            p = LOCAL_LLAMA / f
            if p.exists():
                size = p.stat().st_size
                if size >= 1024 * 1024:
                    human = f"{size / 1024 / 1024:.1f}M"
                elif size >= 1024:
                    human = f"{size / 1024:.0f}K"
                else:
                    human = f"{size}B"
                log(f"  {f} ({human})")
            else:
                warn(f"  {f} — NOT FOUND locally")
        print(file=sys.stderr)
        log("[DRY RUN] Would then:")
        log(f"  1. scp {len(SOURCE_FILES)} files to {REMOTE_HOST}:{REMOTE_LLAMA}")
        log(f"  2. cmake -B build -DGGML_CUDA=ON && cmake --build build --target llama-server")
        log(f"  3. Stop old server, start new one")
        log(f"  4. Verify: health + 9 signal types + adapter endpoints")
        log(f"  5. Write manifest to {MANIFEST_PATH}")
        if args.json:
            output_json("dry_run", message="Dry run — no changes made")
        return

    # Step 1: Verify local files
    log("Step 1/6: Checking local files...")
    missing = [f for f in SOURCE_FILES if not (LOCAL_LLAMA / f).exists()]
    if missing:
        for f in missing:
            err(f"  Missing: {LOCAL_LLAMA / f}")
        err(f"{len(missing)} files not found in {LOCAL_LLAMA}")
        if args.json:
            output_json("error", message=f"{len(missing)} source files missing locally")
        raise SystemExit(1)
    ok(f"All {len(SOURCE_FILES)} source files found")

    # Step 2: SSH connectivity
    log("Step 2/6: Verifying SSH...")
    check_ssh()

    # Step 3: scp files
    log(f"Step 3/6: Uploading {len(SOURCE_FILES)} files via scp...")
    for f in SOURCE_FILES:
        remote_dir = os.path.dirname(f"{REMOTE_LLAMA}/{f}")
        ssh_run(f"mkdir -p {remote_dir}", capture=True)
        scp_upload(str(LOCAL_LLAMA / f), f"{REMOTE_LLAMA}/{f}")
        log(f"  {f}")
    ok("All files uploaded")

    # Step 4: Build
    log("Step 4/6: Building llama-server with CUDA (~2-3 min)...")
    ssh_run(
        f"cd {REMOTE_LLAMA} && "
        f"cmake -B build -DGGML_CUDA=ON -DCMAKE_BUILD_TYPE=Release 2>&1 | tail -3 && "
        f"cmake --build build -j$(nproc) --target llama-server 2>&1 | tail -5"
    )
    ok("Build complete")

    # Step 5: Restart
    log("Step 5/6: Restarting server...")
    stop_server()
    start_server()

    # Step 6: Verify + manifest
    log("Step 6/6: Verifying deployment...")
    print(file=sys.stderr)
    signal_count, adapter_pass = verify()
    adapters_ok = adapter_pass == 2

    write_manifest(signal_count, adapters_ok)

    # Summary
    print(file=sys.stderr)
    log("=" * 63)
    log("  Deploy complete")
    log(f"  Endpoint:   {endpoint()}")
    log(f"  Signals:    {signal_count}/9 types")
    log(f"  Adapters:   {adapter_pass}/2 endpoints")
    log(f"  Manifest:   {MANIFEST_PATH}")
    log("=" * 63)

    if args.json:
        output_json("ok", signal_count, adapters_ok,
                     f"Deploy complete, {signal_count} signal types verified")


def do_status(args):
    check_ssh()
    log("Remote server status:")
    ssh_run(
        'echo "  Host:     $(hostname)"; '
        'echo "  Arch:     $(uname -m)"; '
        'echo "  GPU:"; '
        'nvidia-smi --query-gpu=name,memory.used,memory.total,temperature.gpu '
        '--format=csv,noheader 2>/dev/null | sed "s/^/    /"; '
        'echo "  llama-server:"; '
        'if pgrep -a llama-server >/dev/null 2>&1; then '
        '  echo "    RUNNING (PID $(pgrep llama-server))"; '
        f'  curl -s http://localhost:{SERVER_PORT}/health 2>/dev/null | sed "s/^/    /"; '
        'else echo "    NOT RUNNING"; fi; '
        'echo "  Model:"; '
        f'ls -lh {REMOTE_MODEL} 2>/dev/null | awk \'{{print "    " $5 "  " $NF}}\' '
        '|| echo "    NOT FOUND"',
        check=False,
    )
    if args.json:
        status = "healthy" if health_ok() else "not_running"
        output_json(status, message="Status check complete")


def do_verify(args):
    signal_count, adapter_pass = verify()
    if args.json:
        output_json("ok", signal_count, adapter_pass == 2,
                     f"Verified: {signal_count} signals, {adapter_pass}/2 adapter endpoints")


def do_stop(args):
    check_ssh()
    stop_server()
    if args.json:
        output_json("ok", message="Server stopped")


def do_restart(args):
    check_ssh()
    stop_server()
    start_server()
    if args.json:
        output_json("ok", message="Server restarted")


def do_logs(args):
    check_ssh()
    log(f"Tailing {REMOTE_LOG} (Ctrl-C to stop)...")
    try:
        subprocess.run(SSH_BASE + [ssh_target(), f"tail -f {REMOTE_LOG}"])
    except KeyboardInterrupt:
        pass


# ── Main ─────────────────────────────────────────────────────────────

def main():
    parser = argparse.ArgumentParser(
        description="GH200 deployment for the socratic-kv-signals llama.cpp fork",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=f"Remote: {REMOTE_USER}@{REMOTE_HOST}:{SERVER_PORT}",
    )
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--status", "-s", action="store_true",
                      help="Check remote server health + GPU info")
    mode.add_argument("--verify", "-v", action="store_true",
                      help="Test signals + adapter endpoints on running server")
    mode.add_argument("--stop", action="store_true",
                      help="Stop the remote server")
    mode.add_argument("--restart", "-r", action="store_true",
                      help="Stop + start (no rebuild)")
    mode.add_argument("--logs", "-l", action="store_true",
                      help="Tail remote server log")

    parser.add_argument("--json", "-j", action="store_true",
                        help="Machine-readable JSON output (stdout only)")
    parser.add_argument("--dry-run", "-n", action="store_true",
                        help="Show what would be deployed, no SSH")

    args = parser.parse_args()

    if args.status:
        do_status(args)
    elif args.verify:
        do_verify(args)
    elif args.stop:
        do_stop(args)
    elif args.restart:
        do_restart(args)
    elif args.logs:
        do_logs(args)
    else:
        do_deploy(args)


if __name__ == "__main__":
    main()
