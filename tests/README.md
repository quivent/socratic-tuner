# Socratic Learning System - Integration Test Suite

Comprehensive integration tests for the Socratic Learning System, validating all components end-to-end.

## Overview

This test suite validates:

1. **MLX Server Endpoints**
   - Training with perplexity measurement (`/v1/train/socratic`)
   - Steering vector extraction (`/v1/steering/extract`)
   - Steering vector application (`/v1/steering/apply`)
   - Steering status and removal (`/v1/steering/status`, `/v1/steering/remove`)
   - Text embeddings (`/v1/embeddings`)

2. **Complete Pipeline**
   - Socratic session simulation
   - Signal extraction and quality scoring
   - Adapter training from high-quality turns
   - Steering vector extraction from sessions
   - Episodic memory storage and retrieval
   - Full system integration

3. **Error Handling**
   - Graceful failure scenarios
   - Input validation
   - Edge cases

## Prerequisites

### Required

- **Python 3.8+**
- **pytest** (`pip install pytest pytest-timeout`)
- **requests** (`pip install requests`)
- **MLX Server** running with a loaded model

### Starting MLX Server

The tests require a running MLX server. Start it with:

```bash
# Using the MLX fork
cd ~/mlx-fork/mlx-lm
python3 socratic_server.py --model mlx-community/Llama-3.2-3B-Instruct-4bit

# Or specify custom host/port
python3 socratic_server.py --model <model> --host 0.0.0.0 --port 8080
```

Wait for the server to fully load the model before running tests.

## Quick Start

### Run All Tests

```bash
# From socratic-tuner directory
python tests/run_integration_tests.py
```

### Run Specific Test Categories

```bash
# Skip slow tests (training)
python tests/run_integration_tests.py --skip-slow

# Run only MLX endpoint tests
python tests/run_integration_tests.py --file test_mlx_endpoints.py

# Run only pipeline tests
python tests/run_integration_tests.py --file test_full_pipeline.py

# Run specific test pattern
python tests/run_integration_tests.py --test test_steering_*
```

### Verbose Output

```bash
# See detailed test output
python tests/run_integration_tests.py -v

# Stop on first failure for debugging
python tests/run_integration_tests.py -v --stop-on-fail
```

### Custom MLX Server URL

```bash
# If MLX server is on different host/port
python tests/run_integration_tests.py --mlx-url http://192.168.1.100:8080
```

## Test Structure

```
tests/
├── __init__.py                  # Package init
├── README.md                    # This file
├── run_integration_tests.py     # Test runner script
│
└── integration/
    ├── __init__.py              # Integration tests package
    ├── conftest.py              # Pytest fixtures and configuration
    ├── generators.py            # Test data generators
    ├── test_mlx_endpoints.py    # MLX server endpoint tests
    └── test_full_pipeline.py    # Full pipeline integration tests
```

## Test Categories

### MLX Endpoint Tests (`test_mlx_endpoints.py`)

**Training Tests** (marked `@pytest.mark.slow`)
- `test_socratic_training_basic` - Verify training with perplexity measurement
- `test_socratic_training_with_parent_adapter` - Test incremental training
- `test_socratic_training_empty_turns` - Error handling

**Steering Tests**
- `test_steering_extraction_basic` - Extract steering vectors
- `test_steering_extraction_high_threshold` - High quality threshold
- `test_steering_application` - Apply steering with scale
- `test_steering_scale_adjustment` - Adjust steering scale
- `test_steering_removal` - Remove active steering
- `test_steering_status_without_vector` - Status when inactive
- `test_steering_generation_effect` - Verify steering affects output

**Embeddings Tests**
- `test_embeddings_basic` - Generate embeddings
- `test_embeddings_different_layers` - Extract from multiple layers
- `test_embeddings_different_texts` - Verify uniqueness
- `test_embeddings_empty_text` - Error handling
- `test_embeddings_long_text` - Handle long inputs

**Server Health Tests**
- `test_models_endpoint` - Verify model info
- `test_server_concurrent_requests` - Handle concurrent load

### Full Pipeline Tests (`test_full_pipeline.py`)

**Complete Cycle Test** (marked `@pytest.mark.slow`)
- `test_complete_pipeline` - End-to-end Socratic learning cycle
  1. Simulate session with realistic turns
  2. Compute quality scores
  3. Train adapter from high-quality turns
  4. Extract steering vector
  5. Store to episodic memory
  6. Retrieve from memory
  7. Verify system coherence

**Partial Pipeline Tests**
- `test_training_only_flow` - Training without steering/memory
- `test_steering_only_flow` - Steering without training
- `test_memory_only_flow` - Memory without training/steering

**Error Handling Tests**
- `test_training_with_invalid_turns` - Malformed data
- `test_steering_with_no_high_quality_turns` - Threshold failures
- `test_memory_retrieval_with_empty_query` - Edge cases

## Test Data Generators

### TurnGenerator (`generators.py`)

Generates realistic Socratic dialogue turns with neurotransmitter-analog signals.

```python
from tests.integration.generators import TurnGenerator

# Generate mixed quality turns
turns = TurnGenerator.generate_turns(10)

# Generate high-quality turns
high_quality = TurnGenerator.generate_high_quality_turns(5, min_quality=0.6)

# Generate specific quality session
session = TurnGenerator.generate_session(20, session_quality="high")
```

### SessionSimulator

Simulates realistic learning patterns:

```python
from tests.integration.generators import SessionSimulator

# Progressive improvement
progressive = SessionSimulator.simulate_progressive_session(15)

# Sudden insight
aha = SessionSimulator.simulate_aha_moment_session(15, aha_turn=7)

# Declining attention
fatigue = SessionSimulator.simulate_fatigue_session(15)
```

## Signal Generation

Signals model neurotransmitter analogs:

- **dopamine_peak**: Reward/learning signal strength (0-1)
- **gaba_mean**: Inhibition level (0-1, lower = more plasticity)
- **ne_mean**: Arousal/attention level (0-1)
- **total_delta**: Total KV cache change magnitude

**Quality Score Formula**:
```python
quality = dopamine_peak * (1 - gaba_mean) * ne_mean
```

**Quality Levels**:
- **High** (0.6-0.9): Strong learning signals
- **Medium** (0.3-0.6): Moderate learning
- **Low** (0.0-0.3): Weak learning signals

## Performance Benchmarks

Expected test durations:

| Test Category | Duration | Notes |
|--------------|----------|-------|
| Embeddings | < 1s per test | Fast, no model changes |
| Steering extraction | 5-10s | Depends on turn count |
| Steering application | < 1s | Just hook registration |
| Training (10 iter) | 30-60s | Marked as `slow` |
| Complete pipeline | 2-5min | Includes training |

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Integration Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest

    steps:
      - uses: actions/checkout@v3

      - name: Set up Python
        uses: actions/setup-python@v4
        with:
          python-version: '3.10'

      - name: Install dependencies
        run: |
          pip install pytest pytest-timeout requests

      - name: Start MLX Server
        run: |
          # Start MLX server in background
          python3 ~/mlx-fork/mlx-lm/socratic_server.py --model <model> &
          sleep 30  # Wait for server to start

      - name: Run tests
        run: |
          python tests/run_integration_tests.py --skip-slow

      - name: Upload results
        if: always()
        uses: actions/upload-artifact@v3
        with:
          name: test-results
          path: test-results/
```

## Troubleshooting

### MLX Server Not Found

```
✗ MLX server not accessible at http://localhost:8080
```

**Solution**: Start the MLX server:
```bash
cd ~/mlx-fork/mlx-lm
python3 socratic_server.py --model mlx-community/Llama-3.2-3B-Instruct-4bit
```

### Tests Timing Out

```
FAILED test_socratic_training_basic - timeout
```

**Solution**: Increase timeout:
```bash
python tests/run_integration_tests.py --timeout 600
```

### Import Errors

```
ModuleNotFoundError: No module named 'pytest'
```

**Solution**: Install dependencies:
```bash
pip install pytest pytest-timeout requests
```

### Perplexity Not Improving

Training tests verify that perplexity *changes*, not necessarily improves. With only 10 iterations and small datasets, perplexity may increase. This is expected and the test will pass as long as training produces *some* change.

### Steering Has No Effect

The `test_steering_generation_effect` is a soft check. Due to randomness in generation, steered and baseline outputs may occasionally be identical. The test primarily verifies the process completes without errors.

## Writing New Tests

### Adding MLX Endpoint Test

```python
# tests/integration/test_mlx_endpoints.py

def test_new_endpoint(mlx_server, sample_turns):
    """Test description."""
    url = f"{mlx_server['url']}/v1/new/endpoint"

    response = requests.post(url, json={"data": sample_turns}, timeout=10)
    assert response.status_code == 200

    result = response.json()
    assert "expected_field" in result
```

### Adding Pipeline Test

```python
# tests/integration/test_full_pipeline.py

class TestNewPipeline:
    """Test new pipeline scenario."""

    def test_scenario(self, mlx_server, turn_generator, temp_dir):
        """Test description."""
        # Your test logic here
        pass
```

### Using Custom Fixtures

```python
# tests/integration/conftest.py

@pytest.fixture
def custom_fixture():
    """Custom test fixture."""
    # Setup
    resource = create_resource()
    yield resource
    # Teardown
    cleanup_resource(resource)
```

## Test Markers

Use markers to categorize tests:

```python
@pytest.mark.slow
def test_expensive_operation():
    """This test takes a long time."""
    pass

@pytest.mark.mlx
def test_requires_mlx_server():
    """This test requires MLX server."""
    pass
```

Run specific markers:
```bash
pytest -m "not slow"  # Skip slow tests
pytest -m "mlx and not slow"  # MLX tests but not slow ones
```

## Coverage Analysis

To generate coverage reports:

```bash
# Install coverage tool
pip install pytest-cov

# Run with coverage
pytest tests/integration/ --cov=src --cov-report=html --cov-report=term

# View HTML report
open htmlcov/index.html
```

## Support

For issues or questions:

1. Check this README
2. Review test output with `-v` flag
3. Verify MLX server is running and accessible
4. Check pytest.ini configuration
5. Examine test fixtures in conftest.py

## License

Part of the Socratic Learning System project.
