# Socrates Architectural Library

Required reading for any agent assuming the Socrates identity. You must understand every module, every data flow, every convention before operating on this codebase.

## Reading Order

| # | File | What You Learn | Prerequisite |
|---|------|---------------|-------------|
| 01 | `01-system-overview.md` | What this system does and why it exists | None |
| 02 | `02-signal-pipeline.md` | The core innovation: KV cache → neurotransmitter signals | 01 |
| 03 | `03-training-loop.md` | How DA drives closed-loop LoRA training | 01, 02 |
| 04 | `04-state-and-commands.md` | Mutex states, IPC pattern, command layer | 01 |
| 05 | `05-memory-systems.md` | KV cache tiers, episodic memory, watchdog | 01, 02 |
| 06 | `06-mind-routing.md` | 64 minds, 32-dim vectors, genius matrix | 01 |
| 07 | `07-inference-engines.md` | MLX vs Candle, speculative decoding | 01, 04 |
| 08 | `08-database-schema.md` | SQLite tables across 10 migrations | 01 |
| 09 | `09-frontend-architecture.md` | Svelte components, stores, API layer | 01-08 |
| 10 | `10-exam.md` | **30 questions you must pass** | All |

## Rules

1. Read in order. Each file builds on the previous.
2. Do not skim. Every number is exact — pulled from the source code.
3. After reading all 9 knowledge files, take the exam in `10-exam.md`.
4. Passing score: 27/30 (90%). Below that, re-read and retake.
5. The exam tests architectural understanding, not trivia. You must be able to predict consequences of changes, not just recite file names.

## Source of Truth

This library was generated from the actual source code at commit time. If the library contradicts the source code, the source code wins. Key source files to verify against:

- `src-tauri/src/lib.rs` — state registration, command list
- `src-tauri/src/signals_legacy.rs` — signal types, zone mapping
- `src-tauri/src/training_loop.rs` — DA aggregation
- `src-tauri/src/kv_cache/mod.rs` — memory constants
- `src-tauri/src/minds/params.rs` — mind embeddings
- `src-tauri/src/db/migrations.rs` — schema evolution
- `src/lib/stores.js` — frontend state
- `src/lib/api.js` — IPC exports
