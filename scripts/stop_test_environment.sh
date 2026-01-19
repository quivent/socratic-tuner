#!/bin/bash
# Stop all test services

echo "🛑 Stopping test environment..."

if [ -f /tmp/mlx_server.pid ]; then
    PID=$(cat /tmp/mlx_server.pid)
    if kill -0 $PID 2>/dev/null; then
        echo "   Stopping MLX server (PID: $PID)..."
        kill $PID
        rm /tmp/mlx_server.pid
    fi
fi

echo "✅ Test environment stopped"
