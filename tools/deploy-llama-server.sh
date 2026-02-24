#!/usr/bin/env bash
#
# deploy-llama-server.sh — Deploy the socratic-kv-signals llama.cpp fork to a remote GPU server
#
# Usage:
#   ./tools/deploy-llama-server.sh                    # Deploy + restart
#   ./tools/deploy-llama-server.sh --status           # Check remote server status
#   ./tools/deploy-llama-server.sh --restart           # Just restart (no rebuild)
#   ./tools/deploy-llama-server.sh --test              # Send a test request with signal extraction
#   ./tools/deploy-llama-server.sh --stop              # Stop the remote server
#
# Prerequisites:
#   - llama.cpp fork at ~/llama.cpp on branch socratic-kv-signals
#   - SSH key at ~/.ssh/Llama.pem
#   - Remote server with CUDA GPU and cmake/gcc installed

set -euo pipefail

# ── Configuration ──────────────────────────────────────────────────────
REMOTE_HOST="198.51.100.1"
REMOTE_USER="ubuntu"
SSH_KEY="$HOME/.ssh/Llama.pem"
LOCAL_FORK="$HOME/llama.cpp"
FORK_BRANCH="socratic-kv-signals"
REMOTE_LLAMA_DIR="/home/ubuntu/llama.cpp"
REMOTE_MODEL="/home/ubuntu/models/Llama-3.3-70B-Instruct-Q4_K_M.gguf"
REMOTE_LOG="/home/ubuntu/llama-server.log"
SERVER_PORT="8080"
CTX_SIZE="131072"
PARALLEL="2"
GPU_LAYERS="99"

SSH_CMD="ssh -i $SSH_KEY -o ConnectTimeout=10 ${REMOTE_USER}@${REMOTE_HOST}"
SCP_CMD="scp -i $SSH_KEY"

# ── Colors ─────────────────────────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

info()  { echo -e "${CYAN}[info]${NC}  $*"; }
ok()    { echo -e "${GREEN}[ok]${NC}    $*"; }
warn()  { echo -e "${YELLOW}[warn]${NC}  $*"; }
err()   { echo -e "${RED}[err]${NC}   $*" >&2; }

# ── Functions ──────────────────────────────────────────────────────────
check_ssh() {
    info "Testing SSH connection to ${REMOTE_HOST}..."
    if ! $SSH_CMD "echo ok" &>/dev/null; then
        err "Cannot connect to ${REMOTE_HOST}. Check SSH key and network."
        exit 1
    fi
    ok "SSH connection established"
}

status() {
    info "Remote server status:"
    $SSH_CMD bash -s <<'REMOTE_EOF'
        echo "  Host:     $(hostname)"
        echo "  Arch:     $(uname -m)"
        echo "  GPU:"
        nvidia-smi --query-gpu=name,memory.used,memory.total,temperature.gpu --format=csv,noheader 2>/dev/null | sed 's/^/    /'
        echo "  llama.cpp branch:"
        cd /home/ubuntu/llama.cpp && git branch --show-current | sed 's/^/    /'
        echo "  llama-server:"
        if pgrep -a llama-server >/dev/null 2>&1; then
            echo "    RUNNING (PID $(pgrep llama-server))"
            curl -s http://localhost:8080/health 2>/dev/null | sed 's/^/    /'
        else
            echo "    NOT RUNNING"
        fi
        echo "  Model: /home/ubuntu/models/Llama-3.3-70B-Instruct-Q4_K_M.gguf"
        ls -lh /home/ubuntu/models/Llama-3.3-70B-Instruct-Q4_K_M.gguf 2>/dev/null | awk '{print "    Size: " $5}' || echo "    NOT FOUND"
REMOTE_EOF
}

stop_server() {
    info "Stopping remote llama-server..."
    $SSH_CMD "
        if pgrep llama-server >/dev/null 2>&1; then
            kill \$(pgrep llama-server) 2>/dev/null
            sleep 2
            # Force kill if still running
            if pgrep llama-server >/dev/null 2>&1; then
                kill -9 \$(pgrep llama-server) 2>/dev/null
                sleep 1
            fi
        fi
    "
    if $SSH_CMD "pgrep llama-server >/dev/null 2>&1"; then
        err "Failed to stop server"
        exit 1
    fi
    ok "Server stopped"
}

start_server() {
    info "Starting llama-server on port ${SERVER_PORT}..."
    $SSH_CMD "
        nohup ${REMOTE_LLAMA_DIR}/build/bin/llama-server \
            --model ${REMOTE_MODEL} \
            --ctx-size ${CTX_SIZE} \
            --parallel ${PARALLEL} \
            --n-gpu-layers ${GPU_LAYERS} \
            --host 0.0.0.0 \
            --port ${SERVER_PORT} \
            > ${REMOTE_LOG} 2>&1 &
    "

    info "Waiting for model to load (this takes ~20-30s for 70B Q4)..."
    for i in $(seq 1 60); do
        sleep 2
        if $SSH_CMD "curl -s http://localhost:${SERVER_PORT}/health 2>/dev/null | grep -q ok" 2>/dev/null; then
            ok "Server healthy on port ${SERVER_PORT}"
            return 0
        fi
        # Check if process died
        if ! $SSH_CMD "pgrep llama-server >/dev/null 2>&1" 2>/dev/null; then
            err "Server process died during startup. Check log:"
            $SSH_CMD "tail -10 ${REMOTE_LOG}" 2>/dev/null
            exit 1
        fi
        printf "."
    done
    echo
    err "Server did not become healthy after 120s"
    exit 1
}

deploy() {
    info "Deploying llama.cpp fork (branch: ${FORK_BRANCH})..."

    # Verify local fork
    if [ ! -d "$LOCAL_FORK/.git" ]; then
        err "Local llama.cpp fork not found at $LOCAL_FORK"
        exit 1
    fi

    local current_branch
    current_branch=$(cd "$LOCAL_FORK" && git branch --show-current)
    if [ "$current_branch" != "$FORK_BRANCH" ]; then
        err "Local fork is on branch '$current_branch', expected '$FORK_BRANCH'"
        exit 1
    fi

    # Create patch from our commit (latest on the branch)
    local patch_dir
    patch_dir=$(mktemp -d)
    info "Creating patch from local fork..."
    (cd "$LOCAL_FORK" && git format-patch -1 "$FORK_BRANCH" -o "$patch_dir") || {
        err "Failed to create patch"
        exit 1
    }
    local patch_file
    patch_file=$(ls "$patch_dir"/*.patch | head -1)
    ok "Patch created: $(basename "$patch_file")"

    # Upload patch
    info "Uploading patch to remote..."
    $SCP_CMD "$patch_file" "${REMOTE_USER}@${REMOTE_HOST}:/tmp/socratic-kv.patch"
    ok "Patch uploaded"

    # Apply on remote
    info "Applying patch on remote..."
    $SSH_CMD "
        cd ${REMOTE_LLAMA_DIR} &&
        git checkout master 2>/dev/null &&
        git branch -D ${FORK_BRANCH} 2>/dev/null || true &&
        git checkout -b ${FORK_BRANCH} &&
        git am /tmp/socratic-kv.patch
    "
    ok "Patch applied on branch ${FORK_BRANCH}"

    # Build
    info "Building llama-server with CUDA (this takes ~2-3 min)..."
    $SSH_CMD "
        cd ${REMOTE_LLAMA_DIR} &&
        cmake -B build -DGGML_CUDA=ON -DCMAKE_BUILD_TYPE=Release 2>&1 | tail -3 &&
        cmake --build build -j\$(nproc) --target llama-server 2>&1 | tail -5
    "
    ok "Build complete"

    # Cleanup
    rm -rf "$patch_dir"

    # Restart server
    stop_server
    start_server
}

test_signals() {
    info "Sending test request with signal extraction..."
    $SSH_CMD "
        curl -s http://localhost:${SERVER_PORT}/v1/chat/completions \
            -H 'Content-Type: application/json' \
            -d '{
                \"model\": \"llama\",
                \"messages\": [{\"role\": \"user\", \"content\": \"Explain the concept of entropy in information theory.\"}],
                \"max_tokens\": 64,
                \"return_kv_cache\": true,
                \"kv_layer_step\": 10
            }' | python3 -c '
import json, sys
d = json.load(sys.stdin)

# Response content
choice = d.get(\"choices\", [{}])[0]
msg = choice.get(\"message\", {}).get(\"content\", choice.get(\"text\", \"(no content)\"))
print(\"Response:\", msg[:200])

# Signal extraction
internals = d.get(\"internals\", {})
stats = internals.get(\"layer_stats\", [])
print()
print(\"Signal extraction: %d layers\" % len(stats))
if stats:
    print(\"%-6s %-12s %-12s %-10s %-12s %-8s\" % (\"Layer\", \"mean_abs_k\", \"mean_abs_v\", \"max_abs\", \"std_dev\", \"sparsity\"))
    print(\"-\" * 66)
    for s in stats:
        li = s[\"layer_idx\"]
        print(\"L%-5d %-12.5f %-12.5f %-10.2f %-12.5f %-8.3f\" % (
            li, s[\"mean_abs_k\"], s[\"mean_abs_v\"], s[\"max_abs\"], s[\"std_dev\"], s[\"sparsity\"]))

    # Zone summary
    zones = {\"GLU(0-10)\": [], \"GABA(10-20)\": [], \"ACh(20-50)\": [], \"NE(50-70)\": [], \"DA(70-80)\": []}
    for s in stats:
        li = s[\"layer_idx\"]
        v = s[\"mean_abs_v\"]
        if li < 10: zones[\"GLU(0-10)\"].append(v)
        elif li < 20: zones[\"GABA(10-20)\"].append(v)
        elif li < 50: zones[\"ACh(20-50)\"].append(v)
        elif li < 70: zones[\"NE(50-70)\"].append(v)
        else: zones[\"DA(70-80)\"].append(v)
    print()
    print(\"Zone averages (mean_abs_v):\")
    for name, vals in zones.items():
        if vals:
            avg = sum(vals) / len(vals)
            print(\"  %s: %.5f\" % (name, avg))

heads = internals.get(\"head_signals\", [])
if heads:
    print(\"Head signals: %d entries\" % len(heads))
'
    "
}

# ── Main ───────────────────────────────────────────────────────────────
case "${1:-deploy}" in
    --status|-s)
        check_ssh
        status
        ;;
    --stop)
        check_ssh
        stop_server
        ;;
    --restart|-r)
        check_ssh
        stop_server
        start_server
        ;;
    --test|-t)
        test_signals
        ;;
    --help|-h)
        echo "Usage: $0 [--status|--stop|--restart|--test|--help]"
        echo ""
        echo "  (default)    Deploy fork, rebuild, restart server"
        echo "  --status     Show remote server status"
        echo "  --stop       Stop the remote server"
        echo "  --restart    Restart without rebuilding"
        echo "  --test       Send a test request with signal extraction"
        echo "  --help       Show this help"
        echo ""
        echo "Remote: ${REMOTE_USER}@${REMOTE_HOST}"
        echo "Model:  ${REMOTE_MODEL}"
        echo "Port:   ${SERVER_PORT}"
        ;;
    deploy|--deploy|-d)
        check_ssh
        deploy
        ;;
    *)
        err "Unknown option: $1"
        echo "Run '$0 --help' for usage"
        exit 1
        ;;
esac
