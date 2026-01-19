# Integration Test Suite - Quick Reference

## One-Line Commands

```bash
# Start → Test → Stop
./scripts/start_test_environment.sh && ./scripts/run_full_integration_test.sh && ./scripts/stop_test_environment.sh

# Quick smoke test only
./scripts/start_test_environment.sh && ./scripts/quick_smoke_test.sh

# Stop everything
./scripts/stop_test_environment.sh
```

## Common Scenarios

### First Time Setup
```bash
# Check MLX is installed
python3 -c "import mlx; print('MLX OK')"

# Set MLX fork path if not at default location
export MLX_FORK_PATH=/path/to/your/mlx-lm

# Start and test
./scripts/start_test_environment.sh
./scripts/run_full_integration_test.sh
```

### Daily Development
```bash
# Start environment (once per day)
./scripts/start_test_environment.sh

# Make changes to code...

# Quick validation
./scripts/quick_smoke_test.sh

# Full test before commit
./scripts/run_full_integration_test.sh

# End of day cleanup
./scripts/stop_test_environment.sh
```

### Debugging Failures
```bash
# Check server logs
cat /tmp/mlx_server.log

# Check server is alive
curl http://localhost:8080/health

# Manual test of embeddings
curl -X POST http://localhost:8080/v1/embeddings \
  -H "Content-Type: application/json" \
  -d '{"text": "test", "layer": 40}'

# Kill and restart
./scripts/stop_test_environment.sh
./scripts/start_test_environment.sh
```

## Environment Variables

```bash
# Model selection
MLX_MODEL=mlx-community/Llama-3.2-3B-Instruct-4bit

# Port configuration
MLX_PORT=9000

# MLX fork location
MLX_FORK_PATH=$HOME/custom/path/mlx-lm

# Server URL for tests
MLX_URL=http://localhost:9000
```

## Test Timing

| Test | Time | What It Validates |
|------|------|-------------------|
| Smoke | 5-10s | Basic connectivity |
| Embeddings | 1-2s | Layer extraction |
| Steering | 10-15s | Vector operations |
| Training | 30-60s | Gradient computation |
| Full Suite | 60-90s | Everything |

## Exit Codes

- `0` - All tests passed
- `1` - Server not running or test failure

## Expected Results

### Successful Training
```
Before perplexity: 12.45
After perplexity:  11.23
Improvement:       9.8%
```

Typical improvement range: 5-15%

### Successful Embeddings
```
Embeddings: 2048-dimensional vectors
```

Dimension should match model hidden size.

## Troubleshooting

| Problem | Solution |
|---------|----------|
| Server won't start | Check `MLX_FORK_PATH`, verify `socratic_server.py` exists |
| Port in use | Change `MLX_PORT` |
| Tests hang | First run compiles model (60s), subsequent runs faster |
| Training fails | Check logs for memory issues, try smaller model |
| Import errors | `pip install mlx mlx-lm` |

## File Locations

- Server log: `/tmp/mlx_server.log`
- PID file: `/tmp/mlx_server.pid`
- Test adapter: `/tmp/integration_test_adapter`
- Test steering: `/tmp/test_steering.safetensors`

## Clean Shutdown

```bash
# Graceful
./scripts/stop_test_environment.sh

# Force (if hung)
kill $(cat /tmp/mlx_server.pid)
rm /tmp/mlx_server.pid
```
