# Database Quick Reference

## Common Operations

### Check Schema Version
```bash
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db \
  "SELECT version, applied_at FROM schema_version ORDER BY version;"
```

### View All Indexes
```bash
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db \
  "SELECT name FROM sqlite_master WHERE type='index' AND name LIKE 'idx_%';"
```

### Database Statistics
```bash
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db <<EOF
SELECT
  'Experiments' as table_name, COUNT(*) as count FROM experiments
UNION ALL
SELECT 'Discourses', COUNT(*) FROM discourses
UNION ALL
SELECT 'Turns', COUNT(*) FROM turns
UNION ALL
SELECT 'Adapters', COUNT(*) FROM adapters;
EOF
```

### Verify Index Usage
```bash
# Explain query plan for turn retrieval
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db \
  "EXPLAIN QUERY PLAN SELECT * FROM turns WHERE discourse_id = 'test' ORDER BY turn_idx;"

# Should show: USING INDEX idx_turns_discourse_turn
```

### Manual Optimization
```bash
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db "VACUUM; ANALYZE;"
```

### Backup Database
```bash
# Copy file method
cp $SOCRATIC_DATA_PATH/socratic_tuner.db{,.backup.$(date +%Y%m%d)}

# SQL dump method
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db .dump > backup.sql
```

### Check Database Size
```bash
ls -lh $SOCRATIC_DATA_PATH/socratic_tuner.db
```

### Integrity Check
```bash
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db "PRAGMA integrity_check;"
```

## Rust API Quick Reference

### Statistics
```rust
// Get schema version
let version = db.get_schema_version()?;

// Get experiment statistics
let stats = db.get_experiment_stats(&experiment_id)?;
println!("Discourses: {}, Turns: {}, Delta: {}",
         stats.discourse_count, stats.total_turns, stats.total_delta);

// Optimize database
db.optimize()?;
```

### Filtered Queries
```rust
// Get all turns for a discourse (optimized)
let turns = db.get_turns(&discourse_id)?;

// Get recent turns across all discourses
let recent = db.get_recent_turns(50)?;

// Get adapters for a discourse
let adapters = db.get_discourse_adapters(&discourse_id)?;

// Get child adapters
let children = db.get_child_adapters(&parent_id)?;

// Get full adapter lineage
let lineage = db.get_adapter_lineage(&adapter_id)?;

// Get discourses for an experiment
let discourses = db.get_experiment_discourses(&experiment_id)?;
```

### Adapter Management
```rust
// Get specific adapter
if let Some(adapter) = db.get_adapter_by_id(&id)? {
    println!("Found: {}", adapter.name);
}

// Set adapter parent
db.set_adapter_parent(&child_id, Some(&parent_id))?;

// Remove parent relationship
db.set_adapter_parent(&adapter_id, None)?;
```

## Index Cheat Sheet

| Index Name | Columns | Use Case |
|------------|---------|----------|
| idx_turns_discourse | discourse_id | Filter turns by discourse |
| idx_turns_created_at | created_at DESC | Recent turns |
| idx_turns_discourse_turn | discourse_id, turn_idx | **Primary:** Ordered turn retrieval |
| idx_discourses_experiment | experiment_id | Filter discourses |
| idx_discourses_exp_created | experiment_id, created_at DESC | Experiment timeline |
| idx_adapters_created_at | created_at DESC | Recent adapters |
| idx_adapters_discourse | discourse_id | Adapter-discourse link |
| idx_adapters_parent | parent_id (partial) | Adapter lineage |
| idx_experiments_status | status | Status filtering |

## Query Performance Tips

### Fast Queries (Use These)
```rust
// ✓ Uses compound index
db.get_turns(&discourse_id)

// ✓ Uses time-based index
db.get_recent_turns(100)

// ✓ Uses filtered index
db.get_discourse_adapters(&discourse_id)

// ✓ Uses experiment index
db.get_experiment_discourses(&experiment_id)
```

### Slow Queries (Avoid These)
```rust
// ✗ No index on user_prompt
db.conn.prepare("SELECT * FROM turns WHERE user_prompt LIKE '%keyword%'")

// ✗ Function call in WHERE prevents index
db.conn.prepare("SELECT * FROM turns WHERE LOWER(user_prompt) = ?")

// ✗ OR conditions may skip indexes
db.conn.prepare("SELECT * FROM turns WHERE discourse_id = ? OR turn_idx = ?")
```

## Troubleshooting

### Migration Failed
```bash
# Check current version
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db \
  "SELECT MAX(version) FROM schema_version;"

# Check for errors in schema_version table
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db \
  "SELECT * FROM schema_version;"
```

### Slow Queries
```bash
# Enable query logging in SQLite
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db <<EOF
.timer ON
SELECT * FROM turns WHERE discourse_id = 'test' ORDER BY turn_idx;
EOF

# Check if indexes are being used
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db \
  "EXPLAIN QUERY PLAN SELECT * FROM turns WHERE discourse_id = 'test' ORDER BY turn_idx;"
```

### Missing Indexes
```bash
# Count indexes
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db \
  "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name LIKE 'idx_%';"

# Expected: 9
```

### Database Corruption
```bash
# Check integrity
sqlite3 $SOCRATIC_DATA_PATH/socratic_tuner.db "PRAGMA integrity_check;"

# If corrupt, restore from backup
cp $SOCRATIC_DATA_PATH/socratic_tuner.db{.backup.YYYYMMDD,}
```

## Testing

### Run All Tests
```bash
cd src-tauri
cargo test db::tests
```

### Run Specific Test
```bash
cargo test db::tests::test_schema_migration
cargo test db::tests::test_compound_index_usage
cargo test db::tests::test_adapter_lineage
```

### Test with Verbose Output
```bash
cargo test db::tests -- --nocapture
```

## Performance Benchmarks

Expected query times on M4 Mac Studio (128GB):

| Operation | Rows | Time | Index Used |
|-----------|------|------|------------|
| Get discourse turns | 100 | 3ms | idx_turns_discourse_turn |
| Recent turns | 100 | 4ms | idx_turns_created_at |
| List adapters | 50 | 1.5ms | idx_adapters_created_at |
| Experiment stats | - | 5ms | idx_discourses_exp_created |
| Adapter lineage | 5 levels | 2ms | idx_adapters_parent |
| Discourse adapters | 10 | 1ms | idx_adapters_discourse |

## Schema Version History

| Version | Date | Changes |
|---------|------|---------|
| 0 | - | Empty database |
| 1 | First run | Base schema with 2 indexes |
| 2 | Auto-applied | Added 7 performance indexes |

## Environment Variables

```bash
# Default database location
export SOCRATIC_DATA_PATH="$HOME/.socratic-tuner"

# Override for testing
export SOCRATIC_DATA_PATH="/tmp/test-socratic-tuner"
```

## Useful SQL Queries

### Find Largest Discourses
```sql
SELECT d.name, d.total_turns, COUNT(t.id) as actual_turns
FROM discourses d
LEFT JOIN turns t ON t.discourse_id = d.id
GROUP BY d.id
ORDER BY d.total_turns DESC
LIMIT 10;
```

### Adapter Hierarchy
```sql
WITH RECURSIVE lineage(id, name, parent_id, depth) AS (
  SELECT id, name, parent_id, 0 FROM adapters WHERE parent_id IS NULL
  UNION ALL
  SELECT a.id, a.name, a.parent_id, l.depth + 1
  FROM adapters a JOIN lineage l ON a.parent_id = l.id
)
SELECT * FROM lineage ORDER BY depth, name;
```

### Recent Activity
```sql
SELECT
  d.name as discourse,
  COUNT(t.id) as turns,
  MAX(t.created_at) as last_turn
FROM discourses d
LEFT JOIN turns t ON t.discourse_id = d.id
GROUP BY d.id
ORDER BY last_turn DESC
LIMIT 20;
```

### Signal Statistics
```sql
SELECT
  AVG(gaba_mean) as avg_gaba,
  AVG(dopamine_peak) as avg_dopamine,
  AVG(ne_mean) as avg_ne,
  AVG(ach_peak) as avg_ach,
  AVG(glutamate_mean) as avg_glutamate,
  AVG(serotonin_score) as avg_serotonin,
  AVG(consolidation_weight) as avg_consolidation
FROM turns
WHERE discourse_id = 'YOUR_DISCOURSE_ID';
```

## Related Documentation

- `DATABASE_SCHEMA.md` - Complete schema reference
- `MIGRATION_GUIDE.md` - Migration process and troubleshooting
- `DATABASE_IMPROVEMENTS_SUMMARY.md` - Summary of improvements
- `src-tauri/src/db/mod.rs` - Implementation code
- `src-tauri/src/db/tests.rs` - Test suite
