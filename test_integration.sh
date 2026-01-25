#!/bin/bash
# Integration test for Socratic Tuner
# Run this before wasting time on the UI

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo "=== Socratic Tuner Integration Test ==="
echo ""

# 1. Check MLX server process
echo -n "1. MLX server process: "
MLX_PID=$(pgrep -f "mlx_lm.server" 2>/dev/null | head -1 || echo "")
if [ -z "$MLX_PID" ]; then
    echo -e "${RED}NOT RUNNING${NC}"
    echo "   Start with: python3 -m mlx_lm.server --model mlx-community/Llama-3.2-3B-Instruct-4bit --port 8081"
    exit 1
else
    echo -e "${GREEN}RUNNING${NC} (PID: $MLX_PID)"
fi

# 2. Check what port it's on
echo -n "2. MLX server port: "
MLX_PORT=$(lsof -p $MLX_PID -i -P 2>/dev/null | grep "Python.*LISTEN" | awk '{print $9}' | sed 's/.*://' | head -1)
if [ -z "$MLX_PORT" ]; then
    echo -e "${RED}NO PORT FOUND${NC}"
    exit 1
else
    echo -e "${GREEN}$MLX_PORT${NC}"
fi

# 3. Check if port matches config
echo -n "3. Config port (8081): "
if [ "$MLX_PORT" = "8081" ]; then
    echo -e "${GREEN}MATCHES${NC}"
else
    echo -e "${RED}MISMATCH${NC} (server on $MLX_PORT, code expects 8081)"
    echo "   Either restart server with --port 8081"
    echo "   Or update src-tauri/src/generation.rs"
    exit 1
fi

# 4. Test basic connectivity
echo -n "4. HTTP connectivity: "
HTTP_CODE=$(curl -s -o /dev/null -w "%{http_code}" --connect-timeout 2 http://localhost:$MLX_PORT/ 2>/dev/null || echo "000")
if [ "$HTTP_CODE" = "000" ]; then
    echo -e "${RED}NO RESPONSE${NC} - server may be hung"
    echo "   Try: kill $MLX_PID && python3 -m mlx_lm.server ..."
    exit 1
else
    echo -e "${GREEN}OK${NC} (HTTP $HTTP_CODE)"
fi

# 5. Test chat completions (non-streaming)
echo -n "5. Chat completions: "
RESPONSE=$(curl -s --connect-timeout 5 --max-time 60 \
    -X POST http://localhost:$MLX_PORT/v1/chat/completions \
    -H "Content-Type: application/json" \
    -d '{"messages":[{"role":"user","content":"Say OK"}],"stream":false,"max_tokens":5}' 2>/dev/null)

if [ -z "$RESPONSE" ]; then
    echo -e "${RED}NO RESPONSE${NC}"
    echo "   Server accepted connection but returned nothing"
    exit 1
elif echo "$RESPONSE" | grep -q "choices"; then
    echo -e "${GREEN}OK${NC}"
else
    echo -e "${RED}UNEXPECTED${NC}"
    echo "   $RESPONSE"
    exit 1
fi

# 6. Test streaming
echo -n "6. Streaming: "
STREAM_RESPONSE=$(curl -s --connect-timeout 5 --max-time 60 \
    -X POST http://localhost:$MLX_PORT/v1/chat/completions \
    -H "Content-Type: application/json" \
    -d '{"messages":[{"role":"user","content":"Say OK"}],"stream":true,"max_tokens":5}' 2>/dev/null | head -1)

if [ -z "$STREAM_RESPONSE" ]; then
    echo -e "${RED}NO RESPONSE${NC}"
    exit 1
elif echo "$STREAM_RESPONSE" | grep -q "data:"; then
    echo -e "${GREEN}OK${NC}"
else
    echo -e "${YELLOW}UNEXPECTED${NC}: $STREAM_RESPONSE"
fi

echo ""
echo -e "${GREEN}=== ALL CHECKS PASSED ===${NC}"
echo "MLX server is ready. App should work now."
