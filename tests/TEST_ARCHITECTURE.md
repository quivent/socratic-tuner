# Integration Test Suite Architecture

Visual overview of the comprehensive integration test suite for the Socratic Learning System.

## Directory Structure

```
socratic-tuner/
├── pytest.ini                          # Pytest configuration
├── INTEGRATION_TEST_SUITE.md           # Implementation summary
│
└── tests/
    ├── __init__.py                     # Package initialization
    ├── README.md                       # Complete documentation (577 lines)
    ├── QUICKSTART.md                   # Quick start guide
    ├── TEST_ARCHITECTURE.md            # This file
    ├── requirements.txt                # Python dependencies
    ├── verify_setup.py                 # Setup verification script
    ├── run_integration_tests.py        # Main test runner (346 lines)
    │
    └── integration/
        ├── __init__.py                 # Integration package
        ├── conftest.py                 # Pytest fixtures (395 lines)
        ├── generators.py               # Test data generators (525 lines)
        ├── test_mlx_endpoints.py       # MLX endpoint tests (528 lines)
        └── test_full_pipeline.py       # Pipeline tests (413 lines)
```

## Component Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    TEST RUNNER (run_integration_tests.py)       │
│                                                                 │
│  • Prerequisite checking (Python, pytest, MLX server)          │
│  • Flexible execution (skip slow, specific tests, etc.)        │
│  • Color-coded output                                           │
│  • Exit code management                                         │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                         PYTEST FRAMEWORK                        │
│                                                                 │
│  pytest.ini: Configuration, markers, timeouts                   │
│  conftest.py: Fixtures, test data, cleanup                      │
└─────────────────────────────────────────────────────────────────┘
                              │
                    ┌─────────┴─────────┐
                    ▼                   ▼
    ┌───────────────────────┐  ┌───────────────────────┐
    │  MLX ENDPOINT TESTS   │  │   PIPELINE TESTS      │
    │ (test_mlx_endpoints)  │  │ (test_full_pipeline)  │
    │                       │  │                       │
    │ • Training (3)        │  │ • Complete cycle (1)  │
    │ • Steering (8)        │  │ • Partial flows (3)   │
    │ • Embeddings (5)      │  │ • Error handling (3)  │
    │ • Health (2)          │  │                       │
    └───────────────────────┘  └───────────────────────┘
                    │                   │
                    └─────────┬─────────┘
                              ▼
              ┌───────────────────────────┐
              │   TEST DATA GENERATORS    │
              │      (generators.py)      │
              │                           │
              │ • TurnGenerator           │
              │ • SessionSimulator        │
              │ • Signal modeling         │
              │ • Quality computation     │
              └───────────────────────────┘
                              │
                              ▼
              ┌───────────────────────────┐
              │      MLX SERVER           │
              │   (External Service)      │
              │                           │
              │ • Training endpoints      │
              │ • Steering endpoints      │
              │ • Embedding endpoints     │
              │ • Health endpoints        │
              └───────────────────────────┘
```

## Test Data Flow

```
┌──────────────────────────────────────────────────────────────────┐
│                        Test Execution Flow                       │
└──────────────────────────────────────────────────────────────────┘

1. TEST INITIALIZATION
   ├── Load pytest configuration (pytest.ini)
   ├── Execute conftest.py fixtures
   ├── Verify MLX server connection
   └── Setup cleanup handlers

2. TEST DATA GENERATION
   ├── TurnGenerator.generate_turns()
   │   ├── Select prompts/responses
   │   ├── Generate realistic signals
   │   └── Compute quality scores
   │
   └── SessionSimulator (optional)
       ├── Progressive sessions
       ├── Aha moment sessions
       └── Fatigue sessions

3. TEST EXECUTION
   ├── MLX Endpoint Tests
   │   ├── Send HTTP requests to MLX server
   │   ├── Validate response structure
   │   ├── Check status codes
   │   └── Verify data correctness
   │
   └── Pipeline Tests
       ├── Simulate complete Socratic cycle
       ├── Coordinate multiple endpoints
       ├── Validate integration
       └── Check coherence

4. CLEANUP
   ├── Remove steering vectors
   ├── Clear temporary files
   └── Reset server state

5. REPORTING
   ├── Collect test results
   ├── Generate summary
   └── Exit with appropriate code
```

## Signal Generation Model

```
┌─────────────────────────────────────────────────────────────────┐
│              Neurotransmitter-Analog Signal Model               │
└─────────────────────────────────────────────────────────────────┘

Quality Level: HIGH
├── dopamine_peak: 0.65 - 0.90  (Strong reward signal)
├── gaba_mean:     0.10 - 0.25  (Low inhibition)
├── ne_mean:       0.60 - 0.90  (High arousal)
└── total_delta:   0.7e-4 - 1.0e-4  (Large change)

Quality Level: MEDIUM
├── dopamine_peak: 0.35 - 0.70  (Moderate reward)
├── gaba_mean:     0.25 - 0.55  (Medium inhibition)
├── ne_mean:       0.35 - 0.80  (Medium arousal)
└── total_delta:   0.4e-4 - 0.8e-4  (Medium change)

Quality Level: LOW
├── dopamine_peak: 0.10 - 0.40  (Weak reward)
├── gaba_mean:     0.50 - 0.85  (High inhibition)
├── ne_mean:       0.10 - 0.40  (Low arousal)
└── total_delta:   0.0 - 0.3e-4  (Small change)

Quality Score = dopamine_peak × (1 - gaba_mean) × ne_mean
```

## Test Categories and Markers

```
┌─────────────────────────────────────────────────────────────────┐
│                         Test Markers                            │
└─────────────────────────────────────────────────────────────────┘

@pytest.mark.slow
├── test_socratic_training_basic
├── test_socratic_training_with_parent_adapter
└── test_complete_pipeline

@pytest.mark.integration
└── All tests in integration/

@pytest.mark.mlx
└── All tests requiring MLX server

@pytest.mark.steering
├── test_steering_extraction_*
├── test_steering_application
├── test_steering_scale_adjustment
├── test_steering_removal
└── test_steering_status_*

@pytest.mark.training
├── test_socratic_training_*
└── test_training_only_flow

@pytest.mark.memory
├── test_memory_only_flow
└── test_memory_retrieval_*
```

## Fixture Hierarchy

```
┌─────────────────────────────────────────────────────────────────┐
│                       Pytest Fixtures                           │
└─────────────────────────────────────────────────────────────────┘

Session-scoped (one-time setup):
├── mlx_url                 # MLX server URL
└── mlx_server              # Verified MLX connection
    ├── url
    └── model

Function-scoped (per-test):
├── temp_dir                # Temporary directory
├── test_adapter_path       # Adapter output path
├── test_steering_path      # Steering vector path
├── turn_generator          # TurnGenerator instance
├── sample_turns            # 10 mixed-quality turns
└── high_quality_turns      # 5 high-quality turns

Auto-use fixtures:
└── cleanup_steering        # Removes steering after each test
```

## Test Execution Paths

```
┌─────────────────────────────────────────────────────────────────┐
│                    Common Test Patterns                         │
└─────────────────────────────────────────────────────────────────┘

Pattern 1: Endpoint Test
1. Get MLX server URL from fixture
2. Prepare request payload
3. Send HTTP request
4. Assert status code == 200
5. Validate response structure
6. Check specific fields
7. Verify data correctness

Pattern 2: Pipeline Test
1. Generate test turns
2. Filter by quality
3. Call multiple endpoints in sequence
4. Verify each stage
5. Check final integration
6. Validate coherence

Pattern 3: Error Handling Test
1. Prepare invalid input
2. Send request
3. Expect error response (4xx)
4. Verify error message
5. Check system remains stable
```

## Performance Characteristics

```
┌─────────────────────────────────────────────────────────────────┐
│                    Performance Profile                          │
└─────────────────────────────────────────────────────────────────┘

Fast Tests (< 5s):
├── Embeddings (network + inference)
├── Steering status (state check)
├── Steering removal (cleanup)
└── Server health (simple query)

Medium Tests (5-30s):
├── Steering extraction (activation analysis)
├── Steering application (hook registration)
└── Memory operations (embedding + search)

Slow Tests (30s - 5min):
├── Training (multiple iterations)
└── Complete pipeline (full cycle)

Optimization Points:
├── Parallel execution for independent tests
├── Shared fixtures for common setup
├── Lazy loading of heavy resources
└── Cleanup only when necessary
```

## CI/CD Integration Points

```
┌─────────────────────────────────────────────────────────────────┐
│                     CI/CD Integration                           │
└─────────────────────────────────────────────────────────────────┘

Pre-Test:
├── Start MLX server
├── Wait for model load
├── Verify endpoints respond
└── Install dependencies

Test Execution:
├── Run fast tests first
├── Run slow tests if time permits
├── Generate test reports
└── Capture artifacts

Post-Test:
├── Collect coverage data
├── Generate HTML reports
├── Upload test results
└── Shutdown MLX server

Environment Variables:
├── MLX_URL (server location)
├── TEST_TIMEOUT (max duration)
└── PYTEST_ARGS (custom options)
```

## Success Criteria Validation

```
┌─────────────────────────────────────────────────────────────────┐
│                   Success Criteria Matrix                       │
└─────────────────────────────────────────────────────────────────┘

Criterion 1: MLX endpoints respond correctly
├── Test Coverage: test_mlx_endpoints.py (18 tests)
├── Validation: Status codes, response structure
└── Status: ✓ COMPLETE

Criterion 2: Training produces measurable change
├── Test Coverage: test_socratic_training_* (3 tests)
├── Validation: Before/after perplexity, improvement
└── Status: ✓ COMPLETE

Criterion 3: Steering vectors work
├── Test Coverage: test_steering_* (8 tests)
├── Validation: Extract, apply, scale, remove
└── Status: ✓ COMPLETE

Criterion 4: Embeddings have correct dimension
├── Test Coverage: test_embeddings_* (5 tests)
├── Validation: Dimension, uniqueness, layers
└── Status: ✓ COMPLETE

Criterion 5: Full pipeline completes
├── Test Coverage: test_complete_pipeline (1 test)
├── Validation: 7-stage integration
└── Status: ✓ COMPLETE

Criterion 6: Memory retrieval returns results
├── Test Coverage: test_memory_* (2 tests)
├── Validation: Embedding, similarity, ranking
└── Status: ✓ COMPLETE
```

## Usage Patterns

### Development Workflow

```bash
# Quick validation during development
python tests/run_integration_tests.py --skip-slow

# Test specific feature
python tests/run_integration_tests.py --test test_steering_*

# Debug failing test
python tests/run_integration_tests.py -v --stop-on-fail
```

### Pre-Commit Checks

```bash
# Fast tests only
python tests/run_integration_tests.py --skip-slow

# If fast tests pass, run all
python tests/run_integration_tests.py
```

### CI/CD Pipeline

```bash
# PR checks (fast)
python tests/run_integration_tests.py --skip-slow --timeout 300

# Main branch (complete)
python tests/run_integration_tests.py --timeout 600
```

## Extensibility Points

Add new tests by:

1. **New endpoint**: Add test to `test_mlx_endpoints.py`
2. **New pipeline stage**: Add test to `test_full_pipeline.py`
3. **New fixture**: Add to `conftest.py`
4. **New generator**: Add to `generators.py`
5. **New marker**: Update `pytest.ini`

## File Sizes and Complexity

```
File                        Lines  Complexity  Purpose
─────────────────────────────────────────────────────────────
conftest.py                  395   Medium      Fixtures & config
test_mlx_endpoints.py        528   Medium      Endpoint tests
test_full_pipeline.py        413   High        Integration tests
generators.py                525   Medium      Test data
run_integration_tests.py     346   Medium      Test runner
README.md                    577   Low         Documentation
pytest.ini                    36   Low         Configuration
requirements.txt              11   Low         Dependencies
```

Total: ~2,831 lines of production-quality test infrastructure
