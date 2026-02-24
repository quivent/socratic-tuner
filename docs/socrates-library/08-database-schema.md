# 08 — Database Schema

SQLite database at `~/.socratic-tuner/socratic_tuner.db`. Version-tracked migrations in `db/migrations.rs`. Current version: 10.

## Migration History

| Version | Purpose | Key Tables |
|---------|---------|-----------|
| v1 | Core schema | experiments, discourses, turns, adapters |
| v2 | Performance indexes | 7 indexes + ANALYZE |
| v3 | Episodic memory | turn_embeddings, quality_score column |
| v4 | Mind tracking | mind_id/mind_name columns on turns |
| v5 | Experiment runs | experiment_runs, run_parameters, run_results, run_comparisons |
| v6 | Mind vectors | mind_vectors, mind_interactions, routing_history |
| v7 | Mind categories | mind_categories (7), mind_category_assignments (64) |
| v8 | Sub-specialties | mind_sub_specialties (35), mind_specialty_scores (64×5) |
| v9 | Emergent identity | emergent_identity (singleton), emergent_specialty_scores, emergent_identity_history, emergent_dimensional_state, emergent_frontier_zones |
| v10 | Epistemic tensions | mind_cross_evaluations, specialty_variances |

## Core Tables (v1)

### experiments
```sql
id TEXT PRIMARY KEY,
name TEXT NOT NULL,
description TEXT,
experiment_type TEXT NOT NULL,
status TEXT NOT NULL DEFAULT 'pending',
created_at TEXT NOT NULL,
updated_at TEXT NOT NULL,
config TEXT,
results TEXT
```

### discourses
```sql
id TEXT PRIMARY KEY,
experiment_id TEXT REFERENCES experiments(id),
name TEXT NOT NULL,
created_at TEXT NOT NULL,
total_turns INTEGER DEFAULT 0,
total_delta REAL DEFAULT 0.0,
adapter_path TEXT,
cache_path TEXT
```

### turns
```sql
id TEXT PRIMARY KEY,
discourse_id TEXT NOT NULL REFERENCES discourses(id),
turn_idx INTEGER NOT NULL,
user_prompt TEXT,
model_response TEXT,
gaba_mean REAL, dopamine_peak REAL, ne_mean REAL, ach_peak REAL,
glutamate_mean REAL, serotonin_score REAL, consolidation_weight REAL,
layer_distribution TEXT,
delta REAL,
created_at TEXT NOT NULL,
-- Added v3:
quality_score REAL DEFAULT 0.0,
embedding_computed BOOLEAN DEFAULT 0,
-- Added v4:
mind_id TEXT,
mind_name TEXT
```

### adapters
```sql
id TEXT PRIMARY KEY,
name TEXT NOT NULL,
path TEXT NOT NULL,
discourse_id TEXT REFERENCES discourses(id),
parent_id TEXT REFERENCES adapters(id),
turn_count INTEGER DEFAULT 0,
total_delta REAL DEFAULT 0.0,
created_at TEXT NOT NULL,
notes TEXT,
-- Added v3:
before_perplexity REAL,
after_perplexity REAL,
improvement REAL,
training_iterations INTEGER,
learning_rate REAL
```

## Experiment Run System (v5)

Definitions live in code (`experiments.js`), instances live in the database.

### experiment_runs
Tracks each execution of an experiment definition (F1-F7, etc.).
- Links to `discourses` via `discourse_id`
- Supports variant lineage via `parent_run_id`
- Status: pending → running → completed/failed/cancelled

### run_parameters
Per-run parameter values (learning_rate, consolidation_timing, etc.). Typed as string/number/boolean/json with `is_default` flag.

### run_results
Structured outcomes: metric_name, metric_value, condition, is_primary.

### run_comparisons
Links related runs for A/B analysis: baseline_run_id + treatment_run_ids (JSON array).

## Mind Knowledge Graph (v6-v10)

### mind_vectors (v6)
32-dimensional parameter vectors stored as 128-byte little-endian BLOBs.

### mind_interactions (v6)
Pairwise weights (-1.0 to 1.0) between minds. `learned` flag distinguishes preset from DA-learned.

### routing_history (v6)
Tracks routing decisions for learning from outcomes.

### mind_categories (v7)
7 color-coded categories with 64 minds assigned.

### mind_sub_specialties (v8)
5 specialties per category = 35 total.

### mind_specialty_scores (v8)
Each of 64 minds scored 0.0-1.0 on each specialty in its category = 320 scores.

### emergent_identity (v9)
Singleton table (CHECK id = 1) tracking the 65th Mind's progress.

### mind_cross_evaluations (v10)
How minds score each other on specialties. Composite PK: (evaluator, evaluated, specialty).

### specialty_variances (v10)
Aggregated disagreement: mean_score, variance, min, max, evaluator_count per specialty.

## Rust Model Types (`db/models.rs`)

Key structs that map to database rows:

| Struct | Table | Purpose |
|--------|-------|---------|
| `Experiment` | experiments | Experiment record |
| `Discourse` | discourses | Conversation session |
| `Turn` | turns | Single prompt→response |
| `Adapter` | adapters | LoRA adapter metadata |
| `TokenSignal` | (embedded) | Per-token signal data |
| `TurnSignals` | (embedded in turns) | Aggregated per-turn signals |
| `RoutingRecord` | routing_history | Routing decision |
| `MindCategory` | mind_categories | Category metadata |
| `MindSubSpecialty` | mind_sub_specialties | Specialty metadata |
| `MindSpecialtyScore` | mind_specialty_scores | Per-mind score |
| `CrossEvaluation` | mind_cross_evaluations | Cross-evaluation |
| `SpecialtyVariance` | specialty_variances | Disagreement stats |
| `EmergentIdentity` | emergent_identity | 65th Mind state |
| `EmergentSpecialtyScore` | emergent_specialty_scores | 65th Mind capabilities |
| `FrontierZone` | emergent_frontier_zones | Training opportunities |

## Database Manager (`db/mod.rs`)

1,390 lines. The `Database` struct wraps a `rusqlite::Connection` and provides methods for all CRUD operations grouped by domain: experiments, discourses, turns, adapters, documents, minds, routing.

## Key Design Decisions

1. **UUIDs as text** — All IDs are UUID v4 stored as TEXT. No auto-increment.
2. **Timestamps as text** — RFC 3339 format via chrono.
3. **JSON in TEXT columns** — `config`, `results`, `layer_distribution`, `selected_minds` stored as JSON strings.
4. **BLOBs for vectors** — `mind_vectors.vector` and `routing_history.query_embedding` stored as little-endian f32 arrays.
5. **Singleton pattern** — `emergent_identity` uses `CHECK (id = 1)` to enforce single row.
6. **Definitions in code, instances in DB** — Experiment definitions live in `experiments.js`, runs live in database.
