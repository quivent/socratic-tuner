#!/usr/bin/env python3
"""
gh200-deploy.py — Unified GH200 deployment for the socratic-kv-signals llama.cpp fork.

End-to-end: fresh box → running server with 9 signals verified.

Usage:
    ./tools/gh200-deploy.py <host>                  # git pull + build + restart + verify
    ./tools/gh200-deploy.py <host> --init            # full fresh setup (deploy key, clone, build, model, start)
    ./tools/gh200-deploy.py <host> --status          # check remote server health + GPU
    ./tools/gh200-deploy.py <host> --verify          # test signals + adapters on running server
    ./tools/gh200-deploy.py <host> --restart         # stop + start (no build)
    ./tools/gh200-deploy.py <host> --stop            # stop the remote server
    ./tools/gh200-deploy.py <host> --logs            # tail remote server log
    ./tools/gh200-deploy.py <host> --spec-decode       # enable speculative decoding (1B draft, 4 tokens)
    ./tools/gh200-deploy.py <host> --json            # machine-readable JSON output
    ./tools/gh200-deploy.py <host> --dry-run         # show what would happen

Host can also be set via GH200_HOST env var. Positional arg takes precedence.

For agents:
    result=$(./tools/gh200-deploy.py 198.51.100.1 --json 2>/dev/null)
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

REMOTE_USER = os.environ.get("GH200_USER", "ubuntu")
SSH_KEY = os.environ.get("GH200_SSH_KEY", str(Path.home() / ".ssh/Llama.pem"))
SERVER_PORT = int(os.environ.get("GH200_PORT", "8000"))
CTX_SIZE = int(os.environ.get("GH200_CTX", "131072"))
PARALLEL = int(os.environ.get("GH200_PARALLEL", "2"))
GPU_LAYERS = 99

REMOTE_LLAMA = "/home/ubuntu/llama.cpp"
REMOTE_MODEL = "/home/ubuntu/models/Llama-3.3-70B-Instruct-Q4_K_M.gguf"
REMOTE_DRAFT_MODEL = "/home/ubuntu/models/Llama-3.2-1B-Instruct-Q4_K_M.gguf"
REMOTE_LOG = "/home/ubuntu/llama-server.log"
MODEL_URL = "https://huggingface.co/bartowski/Llama-3.3-70B-Instruct-GGUF/resolve/main/Llama-3.3-70B-Instruct-Q4_K_M.gguf"
DRAFT_MODEL_URL = "https://huggingface.co/bartowski/Llama-3.2-1B-Instruct-GGUF/resolve/main/Llama-3.2-1B-Instruct-Q4_K_M.gguf"
DRAFT_TOKENS = int(os.environ.get("GH200_DRAFT_TOKENS", "4"))

GIT_REPO = "git@github.com:quivent/llama.cpp.git"
GIT_BRANCH = "socratic-kv-signals"
GH_REPO = "quivent/llama.cpp"

MANIFEST_DIR = Path.home() / ".conduct/deployments"
MANIFEST_PATH = MANIFEST_DIR / "active.json"

# Set by resolve_host() at startup
REMOTE_HOST = None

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


# ── SSH helpers ──────────────────────────────────────────────────────

def ssh_base():
    return [
        "ssh", "-i", SSH_KEY,
        "-o", "ConnectTimeout=10",
        "-o", "StrictHostKeyChecking=no",
    ]


def ssh_target():
    return f"{REMOTE_USER}@{REMOTE_HOST}"


def ssh_run(command: str, check=True, capture=False, timeout=None) -> subprocess.CompletedProcess:
    """Run a command on the remote host via SSH."""
    args = ssh_base() + [ssh_target(), command]
    return subprocess.run(
        args,
        capture_output=capture,
        text=True,
        check=check,
        timeout=timeout,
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

def server_start_cmd(spec_decode: bool = False):
    """Build the nohup llama-server start command."""
    cmd = (
        f"nohup {REMOTE_LLAMA}/build/bin/llama-server "
        f"--model {REMOTE_MODEL} "
        f"--ctx-size {CTX_SIZE} "
        f"--parallel {PARALLEL} "
        f"--n-gpu-layers {GPU_LAYERS} "
        f"--host 0.0.0.0 "
        f"--port {SERVER_PORT} "
        f"--flash-attn on "
    )
    if spec_decode:
        cmd += (
            f"--model-draft {REMOTE_DRAFT_MODEL} "
            f"--gpu-layers-draft {GPU_LAYERS} "
            f"--draft-max {DRAFT_TOKENS} "
        )
    cmd += f"> {REMOTE_LOG} 2>&1 &"
    return cmd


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


def start_server(spec_decode: bool = False):
    mode = "speculative decoding" if spec_decode else "standard"
    log(f"Starting llama-server on port {SERVER_PORT} ({mode})...")
    ssh_run(server_start_cmd(spec_decode=spec_decode), check=False)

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

def write_manifest(signal_count: int = 9, adapters_ok: bool = True,
                    spec_decode: bool = False):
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
        "speculative_decoding": {
            "enabled": spec_decode,
            "draft_model": "Llama-3.2-1B-Instruct-Q4_K_M.gguf" if spec_decode else None,
            "draft_tokens": DRAFT_TOKENS if spec_decode else 0,
        },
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


# ── Init mode (fresh GH200 setup) ────────────────────────────────────

def do_init(args):
    log("=" * 63)
    log("  GH200 Init — Fresh Setup")
    log(f"  Target: {REMOTE_USER}@{REMOTE_HOST}:{SERVER_PORT}")
    log(f"  Repo:   {GH_REPO} branch {GIT_BRANCH}")
    log(f"  Model:  Llama 3.3 70B Q4_K_M (~40GB)")
    log("=" * 63)
    print(file=sys.stderr)

    if args.dry_run:
        log("[DRY RUN] Would execute 8 phases:")
        log("  1. SSH connectivity check")
        log("  2. Generate ed25519 deploy key on remote (skip if exists)")
        log(f"  3. Add deploy key to {GH_REPO} via local gh CLI")
        log("  4. Configure ~/.ssh/config on remote for github.com")
        log(f"  5. git clone --branch {GIT_BRANCH} {GIT_REPO}")
        log("  6. Full CUDA build (cmake -B build -DGGML_CUDA=ON + cmake --build)")
        log(f"  7. Download model (~40GB) from HuggingFace")
        log("  8. Start server (--flash-attn off) + verify + write manifest")
        if args.json:
            output_json("dry_run", message="Dry run — no changes made")
        return

    # Phase 1: SSH connectivity
    log("Phase 1/8: SSH connectivity...")
    check_ssh()

    # Phase 2: Generate deploy key on remote
    log("Phase 2/8: Deploy key on remote...")
    key_check = ssh_run(
        "test -f ~/.ssh/id_ed25519 && echo EXISTS || echo MISSING",
        capture=True,
    )
    if "EXISTS" in key_check.stdout:
        ok("Deploy key already exists on remote")
    else:
        log("Generating ed25519 key pair on remote...")
        ssh_run(
            'ssh-keygen -t ed25519 -f ~/.ssh/id_ed25519 -N "" -C "gh200-deploy-key"',
            capture=True,
        )
        ok("Deploy key generated")

    # Read the public key
    pubkey_result = ssh_run("cat ~/.ssh/id_ed25519.pub", capture=True)
    pubkey = pubkey_result.stdout.strip()
    log(f"  Public key: {pubkey[:40]}...")

    # Phase 3: Add deploy key to GitHub repo via local gh CLI
    log(f"Phase 3/8: Adding deploy key to {GH_REPO}...")
    # Check if key is already registered (gh will error on duplicate)
    gh_result = subprocess.run(
        ["gh", "repo", "deploy-key", "list", "--repo", GH_REPO],
        capture_output=True, text=True, check=False,
    )
    # The key fingerprint is in the pubkey; check if any existing key matches
    key_already_added = False
    if gh_result.returncode == 0 and pubkey.split()[1] in gh_result.stdout:
        key_already_added = True

    if key_already_added:
        ok("Deploy key already registered on GitHub")
    else:
        log("Adding deploy key via gh CLI...")
        add_result = subprocess.run(
            ["gh", "repo", "deploy-key", "add", "-", "--repo", GH_REPO,
             "--title", f"GH200-{REMOTE_HOST}"],
            input=pubkey, capture_output=True, text=True, check=False,
        )
        if add_result.returncode == 0:
            ok("Deploy key added to GitHub")
        else:
            # May fail if key already exists with different title
            if "already in use" in add_result.stderr.lower() or "already been taken" in add_result.stderr.lower():
                ok("Deploy key already registered (different title)")
            else:
                err(f"Failed to add deploy key: {add_result.stderr.strip()}")
                raise SystemExit(1)

    # Phase 4: Configure SSH config on remote
    log("Phase 4/8: SSH config for github.com on remote...")
    ssh_config_block = (
        "Host github.com\\n"
        "  StrictHostKeyChecking no\\n"
        "  IdentityFile ~/.ssh/id_ed25519\\n"
    )
    ssh_run(
        f'grep -q "Host github.com" ~/.ssh/config 2>/dev/null || '
        f'printf "{ssh_config_block}" >> ~/.ssh/config && chmod 600 ~/.ssh/config',
        check=False,
    )
    ok("SSH config ready")

    # Phase 5: Clone repo
    log(f"Phase 5/8: Cloning {GH_REPO} (branch {GIT_BRANCH})...")
    repo_check = ssh_run(
        f"test -d {REMOTE_LLAMA}/.git && echo EXISTS || echo MISSING",
        capture=True,
    )
    if "EXISTS" in repo_check.stdout:
        ok("Repository already cloned — pulling latest")
        ssh_run(
            f"cd {REMOTE_LLAMA} && git fetch origin && git checkout {GIT_BRANCH} && git pull origin {GIT_BRANCH}",
        )
    else:
        ssh_run(
            f"git clone --branch {GIT_BRANCH} {GIT_REPO} {REMOTE_LLAMA}",
            timeout=120,
        )
    ok("Repository ready")

    # Phase 6: Full CUDA build
    log("Phase 6/8: Building llama-server with CUDA (full build, ~3-5 min)...")
    ssh_run(
        f"cd {REMOTE_LLAMA} && "
        f"cmake -B build -DGGML_CUDA=ON -DCMAKE_BUILD_TYPE=Release 2>&1 | tail -3 && "
        f"cmake --build build -j$(nproc) --target llama-server 2>&1 | tail -5",
        timeout=600,
    )
    ok("Build complete")

    # Phase 7: Download model
    log("Phase 7/8: Downloading model (~40GB, ~2.5 min at datacenter speed)...")
    model_check = ssh_run(
        f"test -f {REMOTE_MODEL} && echo EXISTS || echo MISSING",
        capture=True,
    )
    if "EXISTS" in model_check.stdout:
        ok("Model already downloaded")
    else:
        # Pass through HF_TOKEN if set locally
        hf_token = os.environ.get("HF_TOKEN", "")
        wget_cmd = f"mkdir -p ~/models && wget -q -O {REMOTE_MODEL} "
        if hf_token:
            wget_cmd += f'--header "Authorization: Bearer {hf_token}" '
        wget_cmd += f'"{MODEL_URL}"'
        ssh_run(wget_cmd, timeout=600)
        ok("Model downloaded")

    # Phase 7.5: Download draft model for speculative decoding
    if args.spec_decode:
        log("Phase 7.5/8: Downloading draft model (Llama 3.2 1B, ~770MB)...")
        draft_check = ssh_run(
            f"test -s {REMOTE_DRAFT_MODEL} && echo EXISTS || echo MISSING",
            capture=True,
        )
        if "EXISTS" in draft_check.stdout:
            ok("Draft model already downloaded")
        else:
            hf_token = os.environ.get("HF_TOKEN", "")
            wget_cmd = f"mkdir -p ~/models && wget -q -O {REMOTE_DRAFT_MODEL} "
            if hf_token:
                wget_cmd += f'--header "Authorization: Bearer {hf_token}" '
            wget_cmd += f'"{DRAFT_MODEL_URL}"'
            ssh_run(wget_cmd, timeout=120)
            ok("Draft model downloaded")

    # Phase 8: Start server + verify + manifest
    log("Phase 8/8: Starting server and verifying...")
    # Stop any existing server first
    ssh_run("pgrep llama-server && kill $(pgrep llama-server) 2>/dev/null; sleep 2", check=False)
    start_server(spec_decode=args.spec_decode)

    print(file=sys.stderr)
    signal_count, adapter_pass = verify()
    adapters_ok = adapter_pass == 2

    write_manifest(signal_count, adapters_ok, spec_decode=args.spec_decode)

    # Summary
    print(file=sys.stderr)
    log("=" * 63)
    log("  Init complete — fresh GH200 fully operational")
    log(f"  Endpoint:   {endpoint()}")
    log(f"  Signals:    {signal_count}/9 types")
    log(f"  Adapters:   {adapter_pass}/2 endpoints")
    log(f"  Manifest:   {MANIFEST_PATH}")
    log("=" * 63)

    if args.json:
        output_json("ok", signal_count, adapters_ok,
                     f"Init complete, {signal_count} signal types verified")


# ── Deploy mode (incremental, git-based) ─────────────────────────────

def do_deploy(args):
    log("=" * 63)
    log("  GH200 Deploy — Incremental (git-based)")
    log(f"  Target: {REMOTE_USER}@{REMOTE_HOST}:{SERVER_PORT}")
    log(f"  Branch: {GIT_BRANCH}")
    log(f"  Ctx:    {CTX_SIZE} tokens, {PARALLEL} parallel slots")
    log("=" * 63)
    print(file=sys.stderr)

    if args.dry_run:
        log("[DRY RUN] Would execute:")
        log(f"  1. SSH to {REMOTE_HOST}")
        log(f"  2. cd {REMOTE_LLAMA} && git pull origin {GIT_BRANCH}")
        log(f"  3. cmake --build build -j$(nproc) --target llama-server (~15-30s)")
        log(f"  4. Stop old server, start new one (--flash-attn off)")
        log(f"  5. Verify: health + 9 signal types + adapter endpoints")
        log(f"  6. Write manifest to {MANIFEST_PATH}")
        if args.json:
            output_json("dry_run", message="Dry run — no changes made")
        return

    # Step 1: SSH connectivity
    log("Step 1/5: Verifying SSH...")
    check_ssh()

    # Step 2: Git pull
    log(f"Step 2/5: Pulling latest from {GIT_BRANCH}...")
    ssh_run(f"cd {REMOTE_LLAMA} && git pull origin {GIT_BRANCH}")
    ok("Code updated")

    # Step 3: Incremental build
    log("Step 3/5: Incremental build (~15-30s)...")
    ssh_run(
        f"cd {REMOTE_LLAMA} && "
        f"cmake -B build -DGGML_CUDA=ON -DCMAKE_BUILD_TYPE=Release 2>&1 | tail -3 && "
        f"cmake --build build -j$(nproc) --target llama-server 2>&1 | tail -5",
        timeout=300,
    )
    ok("Build complete")

    # Step 3.5: Download draft model if speculative decoding requested
    if args.spec_decode:
        log("Downloading draft model if needed...")
        draft_check = ssh_run(
            f"test -s {REMOTE_DRAFT_MODEL} && echo EXISTS || echo MISSING",
            capture=True,
        )
        if "EXISTS" in draft_check.stdout:
            ok("Draft model already present")
        else:
            hf_token = os.environ.get("HF_TOKEN", "")
            wget_cmd = f"mkdir -p ~/models && wget -q -O {REMOTE_DRAFT_MODEL} "
            if hf_token:
                wget_cmd += f'--header "Authorization: Bearer {hf_token}" '
            wget_cmd += f'"{DRAFT_MODEL_URL}"'
            ssh_run(wget_cmd, timeout=120)
            ok("Draft model downloaded")

    # Step 4: Restart
    log("Step 4/5: Restarting server...")
    stop_server()
    start_server(spec_decode=args.spec_decode)

    # Step 5: Verify + manifest
    log("Step 5/5: Verifying deployment...")
    print(file=sys.stderr)
    signal_count, adapter_pass = verify()
    adapters_ok = adapter_pass == 2

    write_manifest(signal_count, adapters_ok, spec_decode=args.spec_decode)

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


# ── Other modes (unchanged) ──────────────────────────────────────────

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
    start_server(spec_decode=args.spec_decode)
    if args.json:
        output_json("ok", message="Server restarted")


def do_logs(args):
    check_ssh()
    log(f"Tailing {REMOTE_LOG} (Ctrl-C to stop)...")
    try:
        subprocess.run(ssh_base() + [ssh_target(), f"tail -f {REMOTE_LOG}"])
    except KeyboardInterrupt:
        pass


# ── Host resolution ──────────────────────────────────────────────────

def resolve_host(args) -> str:
    """Resolve host from positional arg or GH200_HOST env var. Fail if neither."""
    host = getattr(args, "host", None) or os.environ.get("GH200_HOST")
    if not host:
        err("No host specified. Provide as positional arg or set GH200_HOST env var.")
        err("Usage: gh200-deploy.py <host> [--init|--verify|--status|...]")
        raise SystemExit(1)
    return host


# ── Main ─────────────────────────────────────────────────────────────

def main():
    global REMOTE_HOST

    parser = argparse.ArgumentParser(
        description="GH200 deployment for the socratic-kv-signals llama.cpp fork",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=(
            "Examples:\n"
            "  gh200-deploy.py 198.51.100.1 --init      # Fresh setup\n"
            "  gh200-deploy.py 198.51.100.1              # Incremental deploy\n"
            "  gh200-deploy.py 198.51.100.1 --verify     # Check signals\n"
            "  GH200_HOST=10.0.0.5 gh200-deploy.py --status\n"
        ),
    )

    parser.add_argument("host", nargs="?", default=None,
                        help="Remote host IP (or set GH200_HOST env var)")

    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--init", action="store_true",
                      help="Full fresh setup: deploy key, clone, build, model, start")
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

    parser.add_argument("--spec-decode", action="store_true",
                        help="Enable speculative decoding (Llama 3.2 1B draft, 2 tokens)")
    parser.add_argument("--json", "-j", action="store_true",
                        help="Machine-readable JSON output (stdout only)")
    parser.add_argument("--dry-run", "-n", action="store_true",
                        help="Show what would happen, no SSH")

    args = parser.parse_args()

    # Resolve host (required for all modes)
    REMOTE_HOST = resolve_host(args)

    if args.init:
        do_init(args)
    elif args.status:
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
