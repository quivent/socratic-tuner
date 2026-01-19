#!/bin/bash
# Start all services needed for integration testing

set -e

echo "🚀 Starting Socratic Learning System Test Environment"

# Configuration
MLX_MODEL="${MLX_MODEL:-mlx-community/Llama-3.2-1B-Instruct-4bit}"
MLX_PORT="${MLX_PORT:-8080}"
MLX_FORK_PATH="${MLX_FORK_PATH:-$HOME/mlx-fork/mlx-lm}"

# Check prerequisites
echo "📋 Checking prerequisites..."

if ! command -v python3 &> /dev/null; then
    echo "❌ Python3 not found"
    exit 1
fi

if [ ! -f "$MLX_FORK_PATH/socratic_server.py" ]; then
    echo "❌ socratic_server.py not found at $MLX_FORK_PATH"
    exit 1
fi

# Start MLX server in background
echo "🧠 Starting MLX server with $MLX_MODEL..."
cd "$MLX_FORK_PATH"
python3 socratic_server.py \
    --model "$MLX_MODEL" \
    --port "$MLX_PORT" \
    --enhanced-extraction \
    &> /tmp/mlx_server.log &

MLX_PID=$!
echo "   PID: $MLX_PID"

# Wait for server to be ready
echo "⏳ Waiting for MLX server..."
for i in {1..60}; do
    if curl -s "http://localhost:$MLX_PORT/health" > /dev/null 2>&1; then
        echo "✅ MLX server ready"
        break
    fi
    if [ $i -eq 60 ]; then
        echo "❌ MLX server failed to start"
        cat /tmp/mlx_server.log
        kill $MLX_PID 2>/dev/null
        exit 1
    fi
    sleep 1
done

# Save PID for cleanup
echo $MLX_PID > /tmp/mlx_server.pid
echo ""
echo "✅ Test environment ready!"
echo "   MLX Server: http://localhost:$MLX_PORT"
echo "   Log: /tmp/mlx_server.log"
echo ""
echo "To stop: ./scripts/stop_test_environment.sh"
