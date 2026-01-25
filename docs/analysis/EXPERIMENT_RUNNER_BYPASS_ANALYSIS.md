# Experiment Runner Bypass Analysis

**Date**: 2026-01-24
**Files Analyzed**:
- `~/socratic-tuner/experiment_runner.py`
- `~/socratic-tuner/run_experiment.py`
- `~/socratic-tuner/src-tauri/src/mlx.rs`
- `~/socratic-tuner/docs/experiments/RUN_EXPERIMENTS.md`

## Executive Summary

The Python experiment runners **intentionally bypass Tauri** and connect directly to MLX via HTTP. This is a **deliberate design decision** documented in the codebase, not a bug or architectural violation.

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                     socratic-tuner                              │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  GUI Path (Tauri):                                              │
│  ┌──────────┐    ┌─────────────┐    ┌──────────────┐           │
│  │ Svelte   │───>│ Rust/Tauri  │───>│ MLX Server   │           │
│  │ Frontend │    │ (mlx.rs)    │    │ (port 8080)  │           │
│  └──────────┘    └─────────────┘    └──────────────┘           │
│                        │                                        │
│                        v                                        │
│                  ┌─────────────┐                                │
│                  │ SQLite DB   │                                │
│                  │ (socratic_  │                                │
│                  │  tuner.db)  │                                │
│                  └─────────────┘                                │
│                                                                 │
│  CLI Path (Python):                                             │
│  ┌──────────────────┐    ┌──────────────┐                      │
│  │ experiment_      │───>│ MLX Server   │                      │
│  │ runner.py        │    │ (port 8080)  │                      │
│  └──────────────────┘    └──────────────┘                      │
│           │                                                     │
│           v                                                     │
│  ┌──────────────────┐                                          │
│  │ experiments.db   │  <-- Note: DIFFERENT database!           │
│  └──────────────────┘                                          │
│                                                                 │
│  ┌──────────────────┐    ┌──────────────┐                      │
│  │ run_experiment   │───>│ MLX Server   │                      │
│  │ .py              │    │ (port 8080)  │                      │
│  └──────────────────┘    └──────────────┘                      │
│           │                                                     │
│           v                                                     │
│  ┌──────────────────┐                                          │
│  │ socratic_        │  <-- Same DB as Tauri                    │
│  │ tuner.db         │                                          │
│  └──────────────────┘                                          │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

## How the Python Runners Connect to MLX

### Connection Method: Direct HTTP

Both Python experiment runners connect to the MLX server via **direct HTTP requests** to `localhost:8080`:

**experiment_runner.py** (lines 27-28):
```python
MLX_URL = "http://localhost:8080"
DB_PATH = Path.home() / ".socratic-tuner" / "experiments.db"
```

**run_experiment.py** (lines 31-33):
```python
MLX_SERVER_PORT = 8080
MLX_SERVER_HOST = "127.0.0.1"
DB_PATH = os.path.expanduser("~/.socratic-tuner/socratic_tuner.db")
```

### Key HTTP Endpoints Used

Both runners make direct HTTP calls to:

1. **Health check**: `GET /health`
2. **Chat completions**: `POST /v1/chat/completions` with `return_kv_cache: true`
3. **Training**: `POST /v1/train/socratic`
4. **Model info**: `GET /v1/models`

Example from `generate_with_signals()` in experiment_runner.py:
```python
r = requests.post(
    f"{MLX_URL}/v1/chat/completions",
    json=payload,
    timeout=120
)
```

## Intentional Design Decision

The documentation in `docs/experiments/RUN_EXPERIMENTS.md` explicitly states this is intentional:

> "The Tauri app with 22 Svelte components is irrelevant. Here's what actually matters..."

And later:

> "The Tauri app has:
> - 22 Svelte components (visualization fluff)
> - Complex Rust IPC layer
> - Adapter management UI
> - Steering vector UI
> - Memory embedding UI
>
> None of that is needed for the core experiment. This script goes direct:
> `Python -> HTTP -> MLX Server -> Model -> Signals -> Database`"

## Implications

### 1. Database Divergence (Potential Issue)

**experiment_runner.py** uses: `~/.socratic-tuner/experiments.db`
**run_experiment.py** uses: `~/.socratic-tuner/socratic_tuner.db`
**Tauri app** uses: `~/.socratic-tuner/socratic_tuner.db`

This means:
- Data from `experiment_runner.py` is stored in a **separate database** and won't appear in the Tauri GUI
- Data from `run_experiment.py` **will** appear in the Tauri GUI (same database)

### 2. Server Management Conflicts (Potential Issue)

Both Tauri and Python scripts can:
- Start/stop the MLX server
- Load different models
- Run training operations

If both are used simultaneously, they could conflict (e.g., one tries to load a model while the other is mid-generation).

### 3. No UI for Python-Generated Data

Experiments run via `experiment_runner.py` won't have:
- Real-time visualization
- Signal charts
- Adapter management UI
- Training progress UI

This is intentional - the CLI tools are for batch research, not interactive exploration.

## Is This a Problem?

**No, this is intentional and appropriate for the use case.**

### Rationale: CLI vs GUI Separation

| Use Case | Tool | Reason |
|----------|------|--------|
| Batch experiments | Python CLI | No UI overhead, scriptable, headless servers |
| Interactive exploration | Tauri GUI | Real-time feedback, visualization |
| Research automation | Python CLI | Can run overnight, SSH sessions |
| Demo/presentation | Tauri GUI | Visual appeal, live charts |

The Python runners exist because:
1. **Research experiments** often run on headless servers via SSH
2. **Batch processing** (50+ conversations) doesn't benefit from UI
3. **Scripting** allows integration with other research tools
4. **Lower overhead** - no Svelte/Rust/IPC layers

## Recommendations

### Keep (No Changes Needed)
- Direct HTTP connection pattern is correct
- CLI tools serve a valid purpose separate from GUI

### Consider Fixing
1. **Database consistency**: `experiment_runner.py` should use `socratic_tuner.db` instead of `experiments.db` so all data is visible in Tauri GUI
2. **Server lock file**: Add a lock mechanism to prevent Tauri and Python from conflicting on server control
3. **Shared config**: Both could read MLX_SERVER_PORT from a shared config file

### Current Status
The bypass is:
- **Documented**: Yes (RUN_EXPERIMENTS.md)
- **Intentional**: Yes (explicitly stated as design choice)
- **Functional**: Yes (both paths work correctly)
- **A problem**: No (serves distinct use cases)

## Conclusion

The experiment runners bypass Tauri by design. This is not a bug but a conscious architectural decision to support CLI-based research workflows. The only minor issue is the database path inconsistency between `experiment_runner.py` and the rest of the system.
