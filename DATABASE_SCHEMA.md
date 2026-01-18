# Socratic Tuner Database Schema

## Overview

The socratic-tuner application uses SQLite for persistent storage of experiments, discourses, turns, and adapters. This document describes the schema, indexes, and migration system.

## Schema Version: 2

Current schema includes performance optimizations and migration tracking.

## Tables

### `schema_version`
Tracks applied database migrations.

| Column | Type | Description |
|--------|------|-------------|
| version | INTEGER | Migration version number (PRIMARY KEY) |
| applied_at | TEXT | ISO 8601 timestamp of migration application |

### `experiments`
Top-level experiment tracking.

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT | UUID primary key |
| name | TEXT | Experiment name |
| description | TEXT | Experiment description |
| experiment_type | TEXT | Experiment type (e.g., "V7_EXP_21") |
| status | TEXT | Status: pending, running, completed, failed |
| created_at | TEXT | ISO 8601 creation timestamp |
| updated_at | TEXT | ISO 8601 last update timestamp |
| config | TEXT | JSON configuration |
| results | TEXT | JSON results (nullable) |

**Indexes:**
- `idx_experiments_status` - Efficient filtering by status

### `discourses`
Conversation sessions within experiments.

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT | UUID primary key |
| experiment_id | TEXT | Foreign key to experiments (nullable) |
| name | TEXT | Discourse name |
| created_at | TEXT | ISO 8601 creation timestamp |
| total_turns | INTEGER | Total number of turns |
| total_delta | REAL | Cumulative delta value |
| adapter_path | TEXT | Path to associated adapter (nullable) |
| cache_path | TEXT | Path to cache directory (nullable) |

**Indexes:**
- `idx_discourses_experiment` - Filter by experiment
- `idx_discourses_exp_created` (compound) - Experiment timeline queries

### `turns`
Individual conversation turns with neurotransmitter signals.

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT | UUID primary key |
| discourse_id | TEXT | Foreign key to discourses |
| turn_idx | INTEGER | Turn sequence number |
| user_prompt | TEXT | User input |
| model_response | TEXT | Model output |
| gaba_mean | REAL | Mean GABA inhibition score |
| dopamine_peak | REAL | Peak dopamine score |
| ne_mean | REAL | Mean norepinephrine score |
| ach_peak | REAL | Peak acetylcholine score |
| glutamate_mean | REAL | Mean glutamate score |
| serotonin_score | REAL | Serotonin modulation score |
| consolidation_weight | REAL | Memory consolidation weight |
| layer_distribution | TEXT | JSON array of layer percentages |
| delta | REAL | Turn-specific delta value |
| created_at | TEXT | ISO 8601 creation timestamp |

**Indexes:**
- `idx_turns_discourse` - Filter by discourse
- `idx_turns_created_at` - Time-based queries
- `idx_turns_discourse_turn` (compound) - **Primary query path** for ordered turn retrieval

### `adapters`
LoRA adapter tracking with lineage.

| Column | Type | Description |
|--------|------|-------------|
| id | TEXT | UUID primary key |
| name | TEXT | Adapter name |
| path | TEXT | Filesystem path to adapter |
| discourse_id | TEXT | Foreign key to discourses (nullable) |
| parent_id | TEXT | Foreign key to parent adapter (nullable) |
| turn_count | INTEGER | Number of turns used in training |
| total_delta | REAL | Cumulative delta from training |
| created_at | TEXT | ISO 8601 creation timestamp |
| notes | TEXT | Optional notes (nullable) |

**Indexes:**
- `idx_adapters_created_at` - Chronological sorting
- `idx_adapters_discourse` - Discourse-adapter correlation
- `idx_adapters_parent` (partial) - Adapter lineage queries (WHERE parent_id IS NOT NULL)

## Performance Indexes

### Simple Indexes
1. `idx_experiments_status` - Filter experiments by status
2. `idx_discourses_experiment` - Get discourses for experiment
3. `idx_turns_discourse` - Get turns for discourse
4. `idx_turns_created_at` - Recent turns across all discourses
5. `idx_adapters_created_at` - Recent adapters
6. `idx_adapters_discourse` - Adapters for discourse

### Compound Indexes
1. `idx_turns_discourse_turn` (discourse_id, turn_idx)
   - **Most critical index** - Used by `get_turns()` for ordered retrieval
   - Covers WHERE and ORDER BY in single index scan

2. `idx_discourses_exp_created` (experiment_id, created_at DESC)
   - Efficient experiment timeline queries
   - Used by `get_experiment_discourses()`

### Partial Indexes
1. `idx_adapters_parent` ON adapters(parent_id) WHERE parent_id IS NOT NULL
   - Space-efficient index for lineage queries
   - Only indexes adapters with parents

## Query Patterns

### High-Frequency Queries
1. **Get discourse turns** (most frequent)
   ```sql
   SELECT * FROM turns
   WHERE discourse_id = ?
   ORDER BY turn_idx
   -- Uses: idx_turns_discourse_turn
   ```

2. **List recent adapters**
   ```sql
   SELECT * FROM adapters
   ORDER BY created_at DESC
   -- Uses: idx_adapters_created_at
   ```

3. **Experiment discourses**
   ```sql
   SELECT * FROM discourses
   WHERE experiment_id = ?
   ORDER BY created_at DESC
   -- Uses: idx_discourses_exp_created
   ```

### Aggregation Queries
1. **Experiment statistics**
   ```sql
   SELECT COUNT(*), SUM(total_turns), SUM(total_delta)
   FROM discourses
   WHERE experiment_id = ?
   -- Uses: idx_discourses_experiment
   ```

2. **Adapter lineage**
   ```sql
   SELECT * FROM adapters
   WHERE parent_id = ?
   -- Uses: idx_adapters_parent
   ```

## Migration System

### How It Works
1. On database initialization, check `schema_version` table
2. Apply migrations in sequence from current version to latest
3. Record each migration with timestamp
4. Migrations are idempotent (use `IF NOT EXISTS`)

### Migration History

**Version 1** (Initial schema)
- Created base tables: experiments, discourses, turns, adapters
- Basic indexes: idx_turns_discourse, idx_discourses_experiment

**Version 2** (Performance optimization)
- Added time-based indexes for turns and adapters
- Added compound indexes for common query patterns
- Added partial index for adapter lineage
- Added status index for experiments
- Ran ANALYZE for query optimizer statistics

### Adding New Migrations

1. Increment `SCHEMA_VERSION` constant in `src-tauri/src/db/mod.rs`
2. Add new `migrate_vN()` method
3. Call migration in `init_schema()` if version check passes
4. Migration should:
   - Use `IF NOT EXISTS` / `IF NOT NULL` for safety
   - Include descriptive comments
   - Record version with timestamp
   - Be idempotent (safe to run multiple times)

Example:
```rust
fn migrate_v3(&self) -> Result<()> {
    self.conn.execute_batch(r#"
        -- Add new column with default
        ALTER TABLE turns ADD COLUMN new_field TEXT DEFAULT '';

        -- Add index if needed
        CREATE INDEX IF NOT EXISTS idx_new_field ON turns(new_field);

        ANALYZE;
    "#)?;

    self.conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![3, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}
```

## Optimization

### Automatic Optimization
- `ANALYZE` runs after each migration to update query optimizer statistics
- Statistics guide the query planner to choose optimal index strategies

### Manual Optimization
Call `db.optimize()` to run:
```sql
VACUUM;  -- Reclaim space, defragment
ANALYZE; -- Update statistics
```

Run optimization:
- After bulk data deletion
- Periodically in production (e.g., weekly)
- After significant schema changes

### Database Location
Default: `$SOCRATIC_DATA_PATH/socratic_tuner.db`
Fallback: `~/.socratic-tuner/socratic_tuner.db`

## New API Methods

### Statistics
- `get_schema_version()` - Current schema version
- `get_experiment_stats(experiment_id)` - Aggregate statistics
- `optimize()` - Manual VACUUM and ANALYZE

### Filtered Queries
- `get_discourse_adapters(discourse_id)` - Adapters for specific discourse
- `get_child_adapters(parent_id)` - Adapter lineage queries
- `get_recent_turns(limit)` - Recent turns across all discourses
- `get_experiment_discourses(experiment_id)` - Discourses for experiment

## Performance Characteristics

### Expected Query Times (on typical hardware)
- Get discourse turns (100 turns): < 5ms
- List recent adapters (50 adapters): < 2ms
- Experiment statistics: < 10ms
- Adapter lineage (3 levels deep): < 5ms

### Index Coverage
- 9 total indexes (3 compound, 1 partial, 5 simple)
- Covers all primary query patterns
- No table scans on production queries

## Testing

Run tests with:
```bash
cd src-tauri
cargo test db::tests
```

Tests verify:
- Schema migration sequence
- Index creation
- Compound index usage
- Adapter lineage queries
- Chronological ordering
- Optimization commands

## Schema Diagram

```
experiments (1) ──< (N) discourses (1) ──< (N) turns
                           │
                           └──> (1) adapters (self-referential lineage)
                                    │
                                    └──< (N) adapters (children)
```

## Future Improvements

Potential optimizations for consideration:
1. Materialized views for complex aggregations
2. Full-text search indexes for prompts/responses
3. Covering indexes for read-heavy queries
4. Partitioning for very large datasets (>1M turns)
5. WAL mode for concurrent access
6. Prepared statement caching
