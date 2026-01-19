#!/bin/bash
# Quick 30-second smoke test

MLX_URL="${MLX_URL:-http://localhost:8080}"

echo "🔥 Quick smoke test..."

# Health check
curl -s "$MLX_URL/health" > /dev/null && echo "✅ Health" || echo "❌ Health"

# Embeddings
curl -s -X POST "$MLX_URL/v1/embeddings" -H "Content-Type: application/json" \
    -d '{"text": "test"}' | grep -q "embedding" && echo "✅ Embeddings" || echo "❌ Embeddings"

# Steering status
curl -s "$MLX_URL/v1/steering/status" | grep -q "active" && echo "✅ Steering" || echo "❌ Steering"

# Adapter status
curl -s "$MLX_URL/v1/adapters/current" > /dev/null && echo "✅ Adapters" || echo "❌ Adapters"

echo "Done!"
