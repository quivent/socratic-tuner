#!/usr/bin/env bash
#
# gh200-pipeline.sh — Full GH200 deployment pipeline for agents
#
# Deploys the socratic-kv-signals llama.cpp fork to a GH200,
# verifies signal extraction, writes the deployment manifest,
# and outputs a machine-readable summary.
#
# Usage:
#   ./tools/gh200-pipeline.sh                    # Full deploy + verify + manifest
#   ./tools/gh200-pipeline.sh --status           # Check current deployment status
#   ./tools/gh200-pipeline.sh --manifest-only    # Write manifest from running server (no deploy)
#   ./tools/gh200-pipeline.sh --json             # Full deploy, JSON output only (for agents)
#   ./tools/gh200-pipeline.sh --verify           # Test signal extraction on running server
#   ./tools/gh200-pipeline.sh --dry-run          # Show what would happen
#
# For agents (Claude Code, Eigen, etc.):
#   ./tools/gh200-pipeline.sh --json 2>/dev/null
#   Returns JSON: { "status": "ok", "endpoint": "...", "signals": [...], ... }
#
# Prerequisites:
#   - SSH key at ~/.ssh/Llama.pem
#   - llama.cpp fork at ~/llama.cpp on branch socratic-kv-signals
#   - Remote GH200 with CUDA + cmake

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEPLOY_SCRIPT="$SCRIPT_DIR/deploy-llama-server.sh"

# ── Configuration (inherit from deploy script defaults) ──────────────
REMOTE_HOST="${GH200_HOST:-198.51.100.1}"
REMOTE_USER="${GH200_USER:-ubuntu}"
SSH_KEY="${GH200_SSH_KEY:-$HOME/.ssh/Llama.pem}"
SERVER_PORT="${GH200_PORT:-8080}"
CTX_SIZE="${GH200_CTX:-131072}"
MANIFEST_DIR="$HOME/.conduct/deployments"
MANIFEST_PATH="$MANIFEST_DIR/active.json"

SSH_CMD="ssh -i $SSH_KEY -o ConnectTimeout=10 -o StrictHostKeyChecking=no ${REMOTE_USER}@${REMOTE_HOST}"

# ── Mode flags ────────────────────────────────────────────────────────
MODE="full"
JSON_OUTPUT=false
DRY_RUN=false

# ── Colors (stderr only) ─────────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

log()  { echo -e "${CYAN}[pipeline]${NC} $*" >&2; }
ok()   { echo -e "${GREEN}[ok]${NC}       $*" >&2; }
warn() { echo -e "${YELLOW}[warn]${NC}     $*" >&2; }
err()  { echo -e "${RED}[err]${NC}      $*" >&2; }

# ── Parse arguments ──────────────────────────────────────────────────
while [[ $# -gt 0 ]]; do
    case "$1" in
        --status|-s)       MODE="status"; shift ;;
        --manifest-only)   MODE="manifest"; shift ;;
        --verify|-v)       MODE="verify"; shift ;;
        --json|-j)         JSON_OUTPUT=true; shift ;;
        --dry-run|-n)      DRY_RUN=true; shift ;;
        --host)            REMOTE_HOST="$2"; shift 2 ;;
        --port)            SERVER_PORT="$2"; shift 2 ;;
        --help|-h)
            echo "Usage: $0 [options]"
            echo ""
            echo "Modes:"
            echo "  (default)        Full deploy + verify + manifest"
            echo "  --status         Check current deployment status"
            echo "  --manifest-only  Write manifest from running server"
            echo "  --verify         Test signal extraction on running server"
            echo ""
            echo "Options:"
            echo "  --json           Machine-readable JSON output (stdout)"
            echo "  --dry-run        Show what would happen"
            echo "  --host HOST      Override remote host (default: $REMOTE_HOST)"
            echo "  --port PORT      Override server port (default: $SERVER_PORT)"
            echo ""
            echo "Environment variables:"
            echo "  GH200_HOST       Remote host (default: 198.51.100.1)"
            echo "  GH200_USER       SSH user (default: ubuntu)"
            echo "  GH200_SSH_KEY    SSH key path (default: ~/.ssh/Llama.pem)"
            echo "  GH200_PORT       Server port (default: 8080)"
            echo "  GH200_CTX        Context size (default: 131072)"
            exit 0
            ;;
        *)
            err "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Rebuild SSH command in case --host changed it
SSH_CMD="ssh -i $SSH_KEY -o ConnectTimeout=10 -o StrictHostKeyChecking=no ${REMOTE_USER}@${REMOTE_HOST}"

# ── Helper: output JSON result ───────────────────────────────────────
output_json() {
    local status="$1"
    local endpoint="http://${REMOTE_HOST}:${SERVER_PORT}"
    local signals_ok="${2:-false}"
    local signal_count="${3:-0}"
    local message="${4:-}"

    cat <<JSON_EOF
{
  "status": "${status}",
  "endpoint": "${endpoint}",
  "host": "${REMOTE_HOST}",
  "port": ${SERVER_PORT},
  "context_length": ${CTX_SIZE},
  "model": "Llama-3.3-70B-Instruct-Q4_K_M",
  "backend": "llama.cpp",
  "fork": "socratic-kv-signals",
  "signals_enabled": ${signals_ok},
  "signal_count": ${signal_count},
  "manifest": "${MANIFEST_PATH}",
  "message": "${message}"
}
JSON_EOF
}

# ── Helper: check server health ──────────────────────────────────────
check_health() {
    local endpoint="http://${REMOTE_HOST}:${SERVER_PORT}"
    if curl -sf "${endpoint}/health" >/dev/null 2>&1; then
        return 0
    fi
    return 1
}

# ── Helper: test signal extraction ───────────────────────────────────
test_signals() {
    local endpoint="http://${REMOTE_HOST}:${SERVER_PORT}"
    local result
    result=$(curl -sf "${endpoint}/v1/chat/completions" \
        -H 'Content-Type: application/json' \
        -d '{
            "model": "llama",
            "messages": [{"role": "user", "content": "What is 2+2?"}],
            "max_tokens": 8,
            "return_kv_cache": true,
            "kv_layer_step": 8,
            "return_attention": true,
            "return_residual": true,
            "return_gate": true,
            "return_rmsnorm": true,
            "return_q_proj": true,
            "return_logit_lens": true,
            "return_entropy_lens": true,
            "return_spectral": true
        }' 2>/dev/null) || return 1

    # Count how many signal types came back with data (all 9)
    local count=0
    for sig in layer_stats attn_stats residual_stats gate_stats rmsnorm_stats q_proj_stats logit_lens_stats entropy_lens_stats spectral_stats; do
        local n
        n=$(echo "$result" | python3 -c "
import json, sys
d = json.load(sys.stdin)
arr = d.get('internals', {}).get('$sig', [])
print(len(arr))
" 2>/dev/null) || continue
        if [[ "$n" -gt 0 ]]; then
            ((count++))
        fi
    done
    echo "$count"
}

# ── Mode: status ─────────────────────────────────────────────────────
do_status() {
    log "Checking deployment status..."

    local health_ok=false
    if check_health; then
        health_ok=true
        ok "Server healthy at http://${REMOTE_HOST}:${SERVER_PORT}"
    else
        warn "Server not responding at http://${REMOTE_HOST}:${SERVER_PORT}"
    fi

    local manifest_ok=false
    if [[ -f "$MANIFEST_PATH" ]]; then
        manifest_ok=true
        ok "Manifest exists: $MANIFEST_PATH"
    else
        warn "No manifest at $MANIFEST_PATH"
    fi

    if $JSON_OUTPUT; then
        local sig_count=0
        if $health_ok; then
            sig_count=$(test_signals 2>/dev/null || echo "0")
        fi
        local signals_bool="false"
        [[ "$sig_count" -gt 0 ]] && signals_bool="true"
        local status="not_running"
        $health_ok && status="healthy"
        output_json "$status" "$signals_bool" "$sig_count" "Status check complete"
    else
        if $health_ok; then
            local sig_count
            sig_count=$(test_signals 2>/dev/null || echo "0")
            if [[ "$sig_count" -gt 0 ]]; then
                ok "Signal extraction: ${sig_count} signal types returning data"
            else
                warn "Signal extraction: no data (may not be socratic fork)"
            fi
        fi
    fi
}

# ── Mode: verify ─────────────────────────────────────────────────────
do_verify() {
    log "Testing signal extraction on http://${REMOTE_HOST}:${SERVER_PORT}..."

    if ! check_health; then
        err "Server not healthy"
        $JSON_OUTPUT && output_json "error" "false" "0" "Server not healthy"
        exit 1
    fi

    ok "Server healthy"
    log "Sending signal extraction test..."

    local sig_count
    sig_count=$(test_signals 2>/dev/null || echo "0")

    if [[ "$sig_count" -gt 0 ]]; then
        ok "Signal extraction working: ${sig_count} signal types"
        if $JSON_OUTPUT; then
            output_json "ok" "true" "$sig_count" "Signal extraction verified"
        fi
    else
        err "No signal data returned — server may not be socratic fork"
        if $JSON_OUTPUT; then
            output_json "error" "false" "0" "No signal data returned"
        fi
        exit 1
    fi
}

# ── Mode: manifest-only ─────────────────────────────────────────────
do_manifest() {
    log "Writing manifest from running server..."

    if ! check_health; then
        err "Server not healthy at http://${REMOTE_HOST}:${SERVER_PORT}"
        $JSON_OUTPUT && output_json "error" "false" "0" "Server not healthy"
        exit 1
    fi

    # Test signals to determine capabilities
    local sig_count
    sig_count=$(test_signals 2>/dev/null || echo "0")
    local signals_enabled="false"
    [[ "$sig_count" -gt 0 ]] && signals_enabled="true"

    write_manifest "$signals_enabled"
    ok "Manifest written to $MANIFEST_PATH"

    if $JSON_OUTPUT; then
        output_json "ok" "$signals_enabled" "$sig_count" "Manifest written"
    fi
}

# ── Write manifest ───────────────────────────────────────────────────
write_manifest() {
    local signals_enabled="${1:-true}"
    mkdir -p "$MANIFEST_DIR"
    local endpoint="http://${REMOTE_HOST}:${SERVER_PORT}"
    local timestamp
    timestamp=$(date -u +"%Y-%m-%dT%H:%M:%SZ")

    local signals_block
    if [[ "$signals_enabled" == "true" ]]; then
        signals_block='"signals": {
    "enabled": true,
    "fork": "socratic-kv-signals",
    "types": ["kv_cache", "attention", "residual", "gate", "rmsnorm", "q_proj", "logit_lens", "entropy_lens", "spectral"],
    "request_flags": ["return_kv_cache", "return_attention", "return_residual", "return_gate", "return_rmsnorm", "return_q_proj", "return_logit_lens", "return_entropy_lens", "return_spectral"]
  }'
    else
        signals_block='"signals": { "enabled": false }'
    fi

    cat > "$MANIFEST_PATH" <<MANIFEST_EOF
{
  "version": "1",
  "backend": "llama.cpp",
  "model": "Llama 3.3 70B Instruct",
  "model_id": "llama-3.3-70b",
  "hf_path": "bartowski/Llama-3.3-70B-Instruct-GGUF",
  "gguf_file": "Llama-3.3-70B-Instruct-Q4_K_M.gguf",
  "precision": "Q4_K_M",
  "port": ${SERVER_PORT},
  "host": "${REMOTE_HOST}",
  "endpoint": "${endpoint}",
  "context_length": ${CTX_SIZE},
  "gpus": [0],
  "log_path": "/home/${REMOTE_USER:-ubuntu}/llama-server.log",
  "started_at": "${timestamp}",
  ${signals_block}
}
MANIFEST_EOF
}

# ── Mode: full deploy ────────────────────────────────────────────────
do_full_deploy() {
    log "═══════════════════════════════════════════════════════════════"
    log "  GH200 Signal Extraction Pipeline"
    log "  Target: ${REMOTE_USER}@${REMOTE_HOST}:${SERVER_PORT}"
    log "  Model:  Llama 3.3 70B Q4_K_M"
    log "  Fork:   socratic-kv-signals (9 signal types)"
    log "  Ctx:    ${CTX_SIZE} tokens"
    log "═══════════════════════════════════════════════════════════════"
    echo >&2

    if $DRY_RUN; then
        log "[DRY RUN] Would execute:"
        log "  1. ${DEPLOY_SCRIPT} (deploy fork + build + start)"
        log "  2. Signal extraction test (6 signal types verified)"
        log "  3. Write manifest to ${MANIFEST_PATH}"
        log "  4. Output JSON summary"
        if $JSON_OUTPUT; then
            output_json "dry_run" "true" "9" "Dry run — no changes made"
        fi
        return 0
    fi

    # Step 1: Deploy
    log "Step 1/4: Deploying llama.cpp fork..."
    if [[ ! -f "$DEPLOY_SCRIPT" ]]; then
        err "Deploy script not found: $DEPLOY_SCRIPT"
        $JSON_OUTPUT && output_json "error" "false" "0" "Deploy script not found"
        exit 1
    fi
    "$DEPLOY_SCRIPT" deploy
    echo >&2

    # Step 2: Verify health
    log "Step 2/4: Verifying server health..."
    if ! check_health; then
        err "Server failed health check after deploy"
        $JSON_OUTPUT && output_json "error" "false" "0" "Health check failed after deploy"
        exit 1
    fi
    ok "Server healthy"

    # Step 3: Test signal extraction
    log "Step 3/4: Testing signal extraction..."
    local sig_count
    sig_count=$(test_signals 2>/dev/null || echo "0")

    if [[ "$sig_count" -gt 0 ]]; then
        ok "Signal extraction verified: ${sig_count} signal types returning data"
    else
        warn "No signal data returned — may need fork patches"
    fi

    local signals_enabled="false"
    [[ "$sig_count" -gt 0 ]] && signals_enabled="true"

    # Step 4: Write manifest
    log "Step 4/4: Writing deployment manifest..."
    write_manifest "$signals_enabled"
    ok "Manifest: ${MANIFEST_PATH}"

    # Summary
    echo >&2
    log "═══════════════════════════════════════════════════════════════"
    log "  Pipeline complete"
    log "  Endpoint:  http://${REMOTE_HOST}:${SERVER_PORT}"
    log "  Signals:   ${sig_count} types active"
    log "  Manifest:  ${MANIFEST_PATH}"
    log ""
    log "  Socratic Tuner: click 'Discover' or import manifest"
    log "  Agent:          cat ${MANIFEST_PATH}"
    log "  Direct API:     curl http://${REMOTE_HOST}:${SERVER_PORT}/v1/chat/completions"
    log "═══════════════════════════════════════════════════════════════"

    if $JSON_OUTPUT; then
        output_json "ok" "$signals_enabled" "$sig_count" "Pipeline complete"
    fi
}

# ── Main ─────────────────────────────────────────────────────────────
case "$MODE" in
    full)     do_full_deploy ;;
    status)   do_status ;;
    verify)   do_verify ;;
    manifest) do_manifest ;;
esac
