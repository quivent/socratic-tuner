# 10 — Socrates Certification Exam

30 questions. Passing score: 27/30 (90%).

These test architectural understanding — the ability to predict consequences, navigate to the right code, and understand why things are the way they are. Memorizing file names is not enough.

---

## Section A: Data Flow (10 questions)

**A1.** A user types a prompt in DiscourseRunner. Trace the exact path from keystroke to stored turn, naming every module the data passes through (minimum 6 stops).

**A2.** The DA aggregate formula is `0.5*quality + 0.25*novelty + 0.25*coherence`. If quality=0.8, novelty=0.6, coherence=0.4, what is the aggregate? Now: where exactly in the code is this formula defined? (file, struct, method name)

**A3.** A `TrainingCandidate` has a `steering` field of type `Option<Vec<f32>>`. What is the dimensionality of this vector? Where does it come from, and where does it go?

**A4.** The KV cache can be in nested (`KVCache`) or contiguous (`KVCacheFlat`) layout. Both produce identical signals. What shared function guarantees this? What are its exact parameters?

**A5.** A user enables speculative decoding with `set_kl_as_dopamine(true)`. Explain what this does in terms of the signal pipeline. What serves as the dopamine analog in this mode?

**A6.** A turn is generated. List every piece of data that gets written to the SQLite database for this single turn. (Hint: multiple tables are involved.)

**A7.** The training loop has a `min_weight_floor` of 0.05. What does this mean concretely? What happens if you set it to 0.0? What happens if you set it to 1.0?

**A8.** When the EmergentMind component loads, it calls approximately 23 API functions. Name at least 8 of the distinct API categories it queries and explain why it needs data from so many sources.

**A9.** The `multi_frame()` function in `signals_competition.rs` takes a `KVCache` and an optional previous `KVCache`. Trace exactly what happens inside: what functions does it call, in what order, and what does it return?

**A10.** A LoRA adapter is trained. Describe every step from "batch is ready" to "adapter loaded on server", including which processes (Rust, Python) handle which steps.

---

## Section B: Architecture (10 questions)

**B1.** There are 11 `Mutex<T>` states registered in `lib.rs`. `AppState` is special — why? What problem does its design solve, and what problem does it create?

**B2.** The genius matrix is 64×64. The mind router uses 64×32 vectors. Why are these different systems with different dimensions? What does each optimize for?

**B3.** Explain why the 13 deprecated structs in `signals_legacy.rs` cannot be deleted. Name the specific dependency chain that keeps them alive.

**B4.** The memory watchdog kills the process at 96% system memory. Why 96% specifically? What happens to an ML process if the OS starts swapping on a Mac with unified memory?

**B5.** `commands/mod.rs` defines `AppState` with 4 nested Mutexes. If a command needs both `state.db` and `state.mlx`, what is the correct locking pattern? Write the code.

**B6.** The database uses UUIDs stored as TEXT, not auto-increment integers. What advantage does this have for a desktop app that might be backed up, restored, or have data merged across sessions?

**B7.** `LayerMapping::from_layer_count(n)` allocates zone percentages as: GLU 12.5%, GABA 12.5%, ACh 37.5%, NE 25%, DA 12.5%. Why is ACh (attention/focus) the largest zone? What would break if you made all zones equal (20% each)?

**B8.** Two inference engines exist: MLX (Python) and Candle (Rust). Under what circumstances would you use each? When would you run both simultaneously?

**B9.** The sub-folder convention says "create a sub-folder when a parent has 3+ related sub-components." `EmergentMind.svelte` has 7 children but no sub-folder. Explain why this is listed as a known issue and what the migration would involve.

**B10.** The `training_loop_setter!` macro replaces 8 repetitive command functions. What pattern does each setter follow? Why is a macro preferable to a generic function here?

---

## Section C: Consequences (10 questions)

**C1.** You delete `compute_single_layer_stats` from `signals_legacy.rs`. What breaks? List every function that would fail to compile.

**C2.** You change `MindVector` from `[f32; 32]` to `[f32; 64]`. List every file and system that would need to change, and explain why each breaks.

**C3.** The Socratic server port is changed from 8081 to 9090. Where is the single place you change it? What happens to in-flight requests during the transition?

**C4.** You add a new column to the `turns` table without creating a new migration. What happens the next time the app starts on a user's machine that already has the database?

**C5.** The `emergent_identity` table has `CHECK (id = 1)`. Someone inserts a row with id=2. What does SQLite do? Why is this constraint important for the 65th Mind concept?

**C6.** You want to add a 5th theoretical frame (say, "Quantum"). List every file you'd need to modify and every struct you'd need to create, in order.

**C7.** The memory watchdog is disabled, and a user loads all 64 minds into hot memory simultaneously. Calculate the approximate memory usage and explain what happens on a 128 GB Mac running Llama 70B.

**C8.** You refactor `signals_legacy.rs` by moving all KV cache types to a separate `kv_types.rs` file. What re-export must you add to maintain backward compatibility? Where would callers break if you forget?

**C9.** A user reports that the DA signal is always 0.0 for every turn. List 5 distinct root causes that could produce this symptom, ordered from most to least likely.

**C10.** You want to replace SQLite with PostgreSQL. List the 3 hardest migration challenges specific to this codebase's schema design.

---

## Answer Key Format

For each answer, provide:
1. The direct answer
2. The file(s) and line number(s) that prove it
3. One sentence explaining why this matters architecturally

## Grading

- Full credit: correct answer with source reference
- Partial credit: correct answer without source, or correct source with wrong conclusion
- No credit: wrong answer or "I don't know"

27/30 to pass. Below that, re-read the library and retake.
