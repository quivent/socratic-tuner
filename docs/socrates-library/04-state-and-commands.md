# 04 — State and Commands

## Mutex States

All backend state is held in `Mutex<T>` containers registered via `.manage()` in `lib.rs`. There are 11 state containers:

| State | Contains | Registered In |
|-------|----------|---------------|
| `AppState` | `db: Mutex<Database>`, `python: Mutex<PythonManager>`, `mlx: Mutex<MLXManager>`, `signal_tracker: Mutex<SignalTracker>` | `lib.rs:125` |
| `KVCacheState` | Tiered KV pools (25 hot, 60 GB budget) | `lib.rs:141` |
| `CompetitionState` | 4 signal predictors, scoring history | `lib.rs:142` |
| `EmergentState` | NeurotransmitterModel (41K params), concepts, dimensions | `lib.rs:143` |
| `TrainingLoopState` | DA queue, training candidates, session config | `lib.rs:144` |
| `BenchmarkState` | Statistical benchmark data | `lib.rs:145` |
| `RepositoryBenchmarkState` | Portfolio technical health scoring | `lib.rs:146` |
| `CalibratedBenchmarkState` | Ferrucci/Shannon honest measurement | `lib.rs:147` |
| `MultiClassBenchmarkState` | Multi-class outcomes (grade A/B/C/D/F) | `lib.rs:148` |
| `GeniusState` | 64 minds × 64 dimensions semantic index | `lib.rs:149` |
| `InferenceEngineState` | Candle Metal GPU inference (`Arc<Mutex<InferenceEngine>>`) | `lib.rs:150` |

### Lock Ordering

When locking multiple states, scope the locks to prevent deadlocks:
```rust
let (result_a, result_b) = {
    let mut x = state_x.lock().map_err(|e| e.to_string())?;
    let mut y = state_y.lock().map_err(|e| e.to_string())?;
    (x.compute(), y.compute())
};  // both locks released here
```

### AppState is Special

`AppState` contains 4 nested Mutexes. It's the only state with sub-locks. When you need both `db` and `mlx`, lock them within a single scope block.

## Command Pattern

All commands follow: **lock → validate → operate → return**.

```rust
#[tauri::command]
pub fn command_name(state: State<AppState>, param: Type) -> Result<Output, String> {
    validate_param(&param)?;                                    // fail fast
    let resource = state.resource.lock().map_err(|e| e.to_string())?;  // uniform lock
    resource.operation(&param)                                  // delegate
}
```

All commands return `Result<T, String>`. Errors are converted with `.map_err(|e| e.to_string())?` with context in format strings.

## Command Modules

`commands/mod.rs` defines `AppState` and re-exports all command functions. 18 command modules:

| Module | Lines | Commands | Backend It Calls |
|--------|-------|----------|-----------------|
| `emergent.rs` | 716 | 26 | emergent_mind crate (NeurotransmitterModel) |
| `repository_benchmark.rs` | 699 | 24 | repository_benchmark |
| `calibrated_benchmark.rs` | 659 | 25 | calibrated_benchmark |
| `training_loop.rs` | 497 | 21 | training_loop, mlx |
| `inference.rs` | 460 | 15 | mlx, speculative, inference_engine |
| `candle_inference.rs` | 423 | 11 | inference_engine (Candle Metal) |
| `misc.rs` | 412 | 8 | db, python, mlx |
| `genius.rs` | 407 | 12 | genius_matrix |
| `benchmarking.rs` | 387 | 20 | benchmarking |
| `signals_integration.rs` | 358 | — | signals, math, python |
| `competition.rs` | 322 | 7 | signals_competition |
| `training.rs` | 289 | 9 | training_loop, mlx |
| `generation.rs` | 259 | 1 | generation, mlx, python |
| `metacognition.rs` | 250 | 13 | metacognition |
| `experiments.rs` | 244 | 4 | db, arena |
| `kv_cache.rs` | 242 | 18 | kv_cache |
| `adapters.rs` | 225 | 8 | adapter |

Total: ~200 registered commands in `lib.rs:151-452`.

## HTTP Helpers

All communication to the Python Socratic server goes through two generic helpers in `mlx.rs`:

```rust
pub fn socratic_post<B: Serialize, R: DeserializeOwned>(
    path: &str, body: &B, timeout_secs: u64, context: &str
) -> Result<R, String>

pub fn socratic_post_ok<B: Serialize>(
    path: &str, body: &B, timeout_secs: u64, context: &str
) -> Result<(), String>
```

Use `socratic_post` when you need the response parsed. Use `socratic_post_ok` for status-only calls.

## Network Constants

Single source of truth in `mlx.rs`:

```rust
pub const SOCRATIC_SERVER_PORT: u16 = 8081;
pub const EIGEN_SERVER_PORT: u16 = 8000;
pub const MLX_SERVER_HOST: &str = "127.0.0.1";
```

## Data Directory

Set by `SOCRATIC_DATA_PATH` env var, defaults to `~/.socratic-tuner`. Contains:
- `socratic_tuner.db` (SQLite database)
- Training loop persistence files
- Emergent model checkpoints
- KV cache cold storage

## Initialization Order (lib.rs)

1. `env_logger` initialized
2. `memory_watchdog::start_global_watchdog()` — circuit breaker
3. Data directory resolved and created
4. `Database::new()` — SQLite with migrations
5. `PythonManager::new()` — Python process manager
6. `MLXManager::new()` — MLX server lifecycle
7. `SignalTracker::new()`
8. `KVCacheState::new(&data_dir)` — tiered pools
9. `CompetitionState::new()` — 5 predictors
10. `EmergentState::new(&data_dir)` — NeurotransmitterModel
11. `TrainingLoopState::with_persistence(&data_dir)`
12. `BenchmarkState::new()`
13. `RepositoryBenchmarkState::new()`
14. `CalibratedBenchmarkState::new()`
15. `MultiClassBenchmarkState::new()`
16. `GeniusState::new()` — 64×64 matrix
17. `InferenceEngineState::new()` — Candle Metal
18. All states registered via `.manage()`
19. ~200 commands registered via `generate_handler![]`
20. Tauri app launched
