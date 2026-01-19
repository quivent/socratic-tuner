# Integration Test Suite - Quick Start Guide

Get the Socratic Learning System integration tests running in 5 minutes.

## Prerequisites Check

Run the verification script:

```bash
cd ~/socratic-tuner
python3 tests/verify_setup.py
```

You should see all checks pass except possibly pytest (we'll install that next).

## Step 1: Install Dependencies

```bash
# Install test dependencies
pip install -r tests/requirements.txt
```

This installs:
- `pytest` (testing framework)
- `pytest-timeout` (timeout support)
- `requests` (HTTP client)

## Step 2: Start MLX Server

The tests require a running MLX server with a loaded model.

```bash
# Navigate to MLX fork
cd ~/mlx-fork/mlx-lm

# Start server with a model (choose one)
python3 socratic_server.py --model mlx-community/Llama-3.2-1B-Instruct-4bit   # Fastest
python3 socratic_server.py --model mlx-community/Llama-3.2-3B-Instruct-4bit   # Recommended
python3 socratic_server.py --model mlx-community/Llama-3.3-70B-Instruct-4bit  # Largest

# Wait for server to load (you'll see "Server running on...")
```

**Important**: Keep this terminal open. The server must stay running during tests.

## Step 3: Verify MLX Server

In a new terminal, check that the server is responding:

```bash
curl http://localhost:8080/v1/models
```

You should see JSON with model information.

## Step 4: Run Tests

### Option A: Run Everything (5-10 minutes)

```bash
cd ~/socratic-tuner
python tests/run_integration_tests.py
```

This runs all 24 tests including slow training tests.

### Option B: Skip Slow Tests (30-60 seconds)

```bash
python tests/run_integration_tests.py --skip-slow
```

This runs only fast tests (embeddings, steering, etc.), skipping training tests.

### Option C: Run Specific Category

```bash
# Only MLX endpoint tests
python tests/run_integration_tests.py --file test_mlx_endpoints.py

# Only pipeline tests
python tests/run_integration_tests.py --file test_full_pipeline.py

# Only steering tests
python tests/run_integration_tests.py --test test_steering_*
```

## Expected Output

When tests run successfully, you'll see:

```
======================================================================
        SOCRATIC LEARNING SYSTEM - INTEGRATION TESTS
======================================================================

Checking prerequisites...

✓ Python version: 3.11.5
✓ pytest installed: 7.4.3
✓ requests installed: 2.32.5
✓ Test directory found: ~/socratic-tuner/tests/integration
✓ Test files: 6
✓ MLX server running at http://localhost:8080
✓ Model loaded: mlx-community/Llama-3.2-3B-Instruct-4bit

✓ All prerequisite checks passed (6/6)

======================================================================
                          RUNNING TESTS
======================================================================

tests/integration/test_mlx_endpoints.py ................  [100%]
tests/integration/test_full_pipeline.py .......

======================================================================
                          TEST SUMMARY
======================================================================

✓ All tests passed in 45.2s
```

## Test Categories

### Fast Tests (< 5s each)
- `test_embeddings_*` - Embedding generation
- `test_steering_status_*` - Steering status checks
- `test_steering_removal` - Steering removal
- `test_models_endpoint` - Server health

### Medium Tests (5-30s each)
- `test_steering_extraction_*` - Steering vector extraction
- `test_steering_application` - Applying steering
- `test_memory_*` - Memory operations

### Slow Tests (30s - 2min each)
- `test_socratic_training_*` - Model training
- `test_complete_pipeline` - Full integration

## Common Issues

### Issue: "MLX server not accessible"

**Solution**: Make sure MLX server is running:
```bash
cd ~/mlx-fork/mlx-lm
python3 socratic_server.py --model <model>
```

### Issue: "pytest: command not found"

**Solution**: Install pytest:
```bash
pip install pytest pytest-timeout
```

### Issue: "Tests timing out"

**Solution**: Increase timeout:
```bash
python tests/run_integration_tests.py --timeout 600
```

### Issue: "Import errors"

**Solution**: Install all dependencies:
```bash
pip install -r tests/requirements.txt
```

## Next Steps

### View Detailed Results

Run with verbose output to see detailed test information:

```bash
python tests/run_integration_tests.py -v
```

### Run Tests During Development

Stop on first failure for quick debugging:

```bash
python tests/run_integration_tests.py -v --stop-on-fail
```

### Custom MLX Server Location

If your MLX server is on a different machine or port:

```bash
python tests/run_integration_tests.py --mlx-url http://192.168.1.100:8080
```

### Read Full Documentation

See `tests/README.md` for:
- Complete test descriptions
- Writing new tests
- CI/CD integration
- Coverage analysis
- Advanced options

## Test Structure

```
tests/
├── __init__.py                     # Package init
├── README.md                       # Full documentation
├── QUICKSTART.md                   # This file
├── requirements.txt                # Dependencies
├── verify_setup.py                 # Setup verification
├── run_integration_tests.py        # Main test runner
│
└── integration/
    ├── __init__.py                 # Integration package
    ├── conftest.py                 # Pytest fixtures
    ├── generators.py               # Test data generators
    ├── test_mlx_endpoints.py       # MLX endpoint tests (17 tests)
    └── test_full_pipeline.py       # Pipeline tests (7 tests)
```

## Success Criteria

All tests should pass if:

1. ✓ MLX server is running with a model loaded
2. ✓ All endpoints are implemented correctly
3. ✓ Training produces perplexity measurements
4. ✓ Steering vectors can be extracted and applied
5. ✓ Embeddings are generated correctly
6. ✓ Full pipeline integrates all components

## Getting Help

1. Check `tests/README.md` for detailed documentation
2. Run `python tests/verify_setup.py` to check setup
3. Use `-v` flag for verbose output
4. Check MLX server logs for errors
5. Verify all prerequisites are installed

## Summary

To run tests right now:

```bash
# 1. Install dependencies (if needed)
pip install -r tests/requirements.txt

# 2. Start MLX server (in separate terminal)
cd ~/mlx-fork/mlx-lm
python3 socratic_server.py --model mlx-community/Llama-3.2-3B-Instruct-4bit

# 3. Run tests
cd ~/socratic-tuner
python tests/run_integration_tests.py --skip-slow
```

That's it! You should see tests running and passing. 🎉
