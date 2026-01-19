# Socratic Learning System - Integration Test Suite

Complete test orchestration for the Socratic Learning System's MLX server integration.

## Quick Start

```bash
# 1. Start test environment
./scripts/start_test_environment.sh

# 2. Run full integration tests (60-90 seconds)
./scripts/run_full_integration_test.sh

# 3. Stop test environment
./scripts/stop_test_environment.sh
```

## Test Scripts

### 1. `start_test_environment.sh`

Starts the MLX server with the Socratic Learning System extensions.

**Configuration (environment variables):**
- `MLX_MODEL`: Model to load (default: `mlx-community/Llama-3.2-1B-Instruct-4bit`)
- `MLX_PORT`: Server port (default: `8080`)
- `MLX_FORK_PATH`: Path to mlx-lm fork (default: `$HOME/mlx-fork/mlx-lm`)

**What it does:**
1. Validates prerequisites (Python3, socratic_server.py)
2. Starts MLX server in background
3. Waits for server to become ready (60-second timeout)
4. Saves PID to `/tmp/mlx_server.pid` for cleanup

**Logs:** `/tmp/mlx_server.log`

**Example:**
```bash
# Use different model
MLX_MODEL=mlx-community/Llama-3.2-3B-Instruct-4bit ./scripts/start_test_environment.sh

# Use custom port
MLX_PORT=9000 ./scripts/start_test_environment.sh
```

### 2. `stop_test_environment.sh`

Gracefully stops the MLX server.

**What it does:**
1. Reads PID from `/tmp/mlx_server.pid`
2. Sends SIGTERM to server process
3. Cleans up PID file

**Safe to run:** Will not error if server is already stopped.

### 3. `run_full_integration_test.sh`

Complete integration test suite covering all Socratic Learning System features.

**Test Coverage:**

1. **Embeddings** (5 seconds)
   - Validates layer-wise embedding extraction
   - Checks dimensionality

2. **Steering Vector Extraction** (10 seconds)
   - Tests enhanced extraction with neuromodulator signals
   - Validates quality thresholding

3. **Steering Vector Application** (5 seconds)
   - Tests apply/remove cycle
   - Validates status endpoint

4. **LoRA Training** (30-60 seconds)
   - Tests Socratic turn weighting
   - Validates gradient computation
   - Measures perplexity improvement

5. **Adapter Management** (10 seconds)
   - Tests load/unload cycle
   - Validates status tracking

**Expected Runtime:** 60-90 seconds

**Exit Codes:**
- `0`: All tests passed
- `1`: Server not running or test failure

**Example:**
```bash
# Run against different port
MLX_URL=http://localhost:9000 ./scripts/run_full_integration_test.sh
```

### 4. `quick_smoke_test.sh`

Fast 30-second smoke test for rapid iteration.

**What it tests:**
- Server health endpoint
- Embeddings endpoint basic functionality
- Steering status endpoint
- Adapter status endpoint

**Use when:** You need quick validation after code changes.

**Example:**
```bash
# Quick check
./scripts/quick_smoke_test.sh
```

## Typical Workflow

### Development Iteration
```bash
# Make code changes to mlx-fork/mlx-lm/socratic_server.py

# Restart test environment
./scripts/stop_test_environment.sh
./scripts/start_test_environment.sh

# Quick validation
./scripts/quick_smoke_test.sh

# Full test if smoke test passes
./scripts/run_full_integration_test.sh
```

### Pre-Commit Validation
```bash
./scripts/start_test_environment.sh
./scripts/run_full_integration_test.sh
./scripts/stop_test_environment.sh
```

### Continuous Integration (Future)
```bash
#!/bin/bash
# .github/workflows/test.yml equivalent

set -e

./scripts/start_test_environment.sh
trap './scripts/stop_test_environment.sh' EXIT

./scripts/run_full_integration_test.sh
```

## Troubleshooting

### Server Won't Start

**Check logs:**
```bash
cat /tmp/mlx_server.log
```

**Common issues:**
1. Model not downloaded: First run downloads model (may take 5-10 minutes)
2. Port already in use: Change `MLX_PORT`
3. MLX not installed: `pip install mlx mlx-lm`

### Tests Fail

**Check server is responding:**
```bash
curl http://localhost:8080/health
```

**Verify MLX_FORK_PATH:**
```bash
ls $MLX_FORK_PATH/socratic_server.py
```

**Check Python environment:**
```bash
python3 -c "import mlx; import mlx.nn; print('MLX OK')"
```

### Tests Hang

**Timeout during training is normal for first run:**
- Model compilation can take 60+ seconds on first LoRA training
- Subsequent runs will be faster (30-40 seconds)

**Kill hung server:**
```bash
./scripts/stop_test_environment.sh
# Or manually:
kill $(cat /tmp/mlx_server.pid)
```

## Expected Test Output

### Success Output
```
╔════════════════════════════════════════════════════════════╗
║     SOCRATIC LEARNING SYSTEM - INTEGRATION TEST SUITE      ║
╚════════════════════════════════════════════════════════════╝

1️⃣  Checking MLX server at http://localhost:8080...
   ✅ MLX server responding

2️⃣  Testing embeddings endpoint...
   ✅ Embeddings: 2048-dimensional vectors

3️⃣  Testing steering vector extraction...
   ✅ Steering extraction: 1 source turns

4️⃣  Testing steering vector application...
   Status: {"active":false,"vector_path":null,"scale":1.0}
   ✅ Steering apply/remove cycle complete

5️⃣  Testing LoRA training endpoint...
   (This may take 30-60 seconds...)
   ✅ Training complete!
      Before perplexity: 12.45
      After perplexity:  11.23
      Improvement:       9.8%

6️⃣  Testing adapter loading...
   Adapter status: {"loaded":false,"adapter_path":null}
   ✅ Adapter load/unload cycle complete

╔════════════════════════════════════════════════════════════╗
║                    TEST RESULTS SUMMARY                    ║
╠════════════════════════════════════════════════════════════╣
║  ✅ Embeddings:     Working (2048-dim)                     ║
║  ✅ Steering:       Extract/Apply/Remove working           ║
║  ✅ Training:       Real gradients, 9.8% improvement       ║
║  ✅ Adapters:       Load/Unload working                    ║
╠════════════════════════════════════════════════════════════╣
║              ALL INTEGRATION TESTS PASSED                  ║
╚════════════════════════════════════════════════════════════╝
```

## Integration with CI/CD

### GitHub Actions (Future)
```yaml
name: Integration Tests
on: [push, pull_request]

jobs:
  test:
    runs-on: macos-latest
    steps:
      - uses: actions/checkout@v3
      - name: Setup Python
        uses: actions/setup-python@v4
        with:
          python-version: '3.11'
      - name: Install dependencies
        run: pip install mlx mlx-lm
      - name: Run tests
        run: |
          ./scripts/start_test_environment.sh
          ./scripts/run_full_integration_test.sh
          ./scripts/stop_test_environment.sh
```

## Test Data

The integration tests use minimal synthetic data to validate functionality:

**Training Data (3 turns):**
- Neural plasticity question
- Memory formation question
- Attention question

**Neuromodulator Signals:**
- Dopamine: 0.72-0.85 (high reward prediction)
- GABA: 0.15-0.28 (low inhibition)
- Norepinephrine: 0.65-0.75 (moderate arousal)

**Training Parameters:**
- Iterations: 5 (minimal for speed)
- Learning rate: 1e-4
- LoRA rank: 8

These are chosen for:
1. Fast execution (5 iterations vs. 100 production)
2. Measurable improvement (still see 5-15% perplexity reduction)
3. Minimal resource usage (rank 8 vs. rank 16-32 production)

## Performance Benchmarks

**Target Times (M4 Mac Studio):**
- Embeddings: 1-2 seconds
- Steering extraction: 5-10 seconds
- Steering apply/remove: 1-2 seconds
- Training (5 iterations): 30-60 seconds (first run), 20-40 seconds (cached)
- Adapter load/unload: 2-5 seconds

**Total Suite:** 60-90 seconds

**Smoke Test:** 5-10 seconds

## Future Enhancements

1. **Parallel Testing:** Run independent tests concurrently
2. **Performance Regression:** Track execution times across runs
3. **GPU Metrics:** Monitor memory usage, compute utilization
4. **Snapshot Testing:** Validate exact steering vector outputs
5. **Fuzzing:** Random neuromodulator signals, edge cases
