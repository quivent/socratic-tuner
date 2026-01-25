//! Database schema migrations
//!
//! Version-tracked schema migrations for the experiment database.

use chrono::Utc;
use rusqlite::{params, Connection, Result};

/// Current schema version
/// Used for external version queries and documentation; migrations check versions individually
#[allow(dead_code)]
pub const SCHEMA_VERSION: i32 = 6;

/// Initialize schema with version tracking and run migrations
pub fn init_schema(conn: &Connection) -> Result<()> {
    // Create schema_version table first
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );
    "#,
    )?;

    // Check current version
    let current_version: i32 = conn
        .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);

    // Apply migrations in order
    if current_version < 1 {
        migrate_v1(conn)?;
    }
    if current_version < 2 {
        migrate_v2(conn)?;
    }
    if current_version < 3 {
        migrate_v3(conn)?;
    }
    if current_version < 4 {
        migrate_v4(conn)?;
    }
    if current_version < 5 {
        migrate_v5(conn)?;
    }
    if current_version < 6 {
        migrate_v6(conn)?;
    }

    Ok(())
}

/// Initial schema creation (v1)
fn migrate_v1(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS experiments (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT,
            experiment_type TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            config TEXT,
            results TEXT
        );

        CREATE TABLE IF NOT EXISTS discourses (
            id TEXT PRIMARY KEY,
            experiment_id TEXT REFERENCES experiments(id),
            name TEXT NOT NULL,
            created_at TEXT NOT NULL,
            total_turns INTEGER DEFAULT 0,
            total_delta REAL DEFAULT 0.0,
            adapter_path TEXT,
            cache_path TEXT
        );

        CREATE TABLE IF NOT EXISTS turns (
            id TEXT PRIMARY KEY,
            discourse_id TEXT NOT NULL REFERENCES discourses(id),
            turn_idx INTEGER NOT NULL,
            user_prompt TEXT,
            model_response TEXT,
            gaba_mean REAL,
            dopamine_peak REAL,
            ne_mean REAL,
            ach_peak REAL,
            glutamate_mean REAL,
            serotonin_score REAL,
            consolidation_weight REAL,
            layer_distribution TEXT,
            delta REAL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS adapters (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            path TEXT NOT NULL,
            discourse_id TEXT REFERENCES discourses(id),
            parent_id TEXT REFERENCES adapters(id),
            turn_count INTEGER DEFAULT 0,
            total_delta REAL DEFAULT 0.0,
            created_at TEXT NOT NULL,
            notes TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_turns_discourse ON turns(discourse_id);
        CREATE INDEX IF NOT EXISTS idx_discourses_experiment ON discourses(experiment_id);
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![1, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Performance indexes (v2)
fn migrate_v2(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        CREATE INDEX IF NOT EXISTS idx_turns_created_at ON turns(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_adapters_created_at ON adapters(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_adapters_discourse ON adapters(discourse_id);
        CREATE INDEX IF NOT EXISTS idx_experiments_status ON experiments(status);
        CREATE INDEX IF NOT EXISTS idx_turns_discourse_turn ON turns(discourse_id, turn_idx);
        CREATE INDEX IF NOT EXISTS idx_discourses_exp_created ON discourses(experiment_id, created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_adapters_parent ON adapters(parent_id) WHERE parent_id IS NOT NULL;
        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![2, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Episodic memory support (v3)
fn migrate_v3(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        ALTER TABLE turns ADD COLUMN quality_score REAL DEFAULT 0.0;
        ALTER TABLE turns ADD COLUMN embedding_computed BOOLEAN DEFAULT 0;

        ALTER TABLE adapters ADD COLUMN before_perplexity REAL;
        ALTER TABLE adapters ADD COLUMN after_perplexity REAL;
        ALTER TABLE adapters ADD COLUMN improvement REAL;
        ALTER TABLE adapters ADD COLUMN training_iterations INTEGER;
        ALTER TABLE adapters ADD COLUMN learning_rate REAL;

        CREATE TABLE IF NOT EXISTS turn_embeddings (
            turn_id TEXT PRIMARY KEY REFERENCES turns(id) ON DELETE CASCADE,
            embedding_layer INTEGER NOT NULL DEFAULT 40,
            embedding_json TEXT NOT NULL,
            dimension INTEGER NOT NULL DEFAULT 4096,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_turns_quality ON turns(quality_score DESC)
            WHERE quality_score > 0.0;
        CREATE INDEX IF NOT EXISTS idx_turn_embeddings_turn ON turn_embeddings(turn_id);
        CREATE INDEX IF NOT EXISTS idx_turn_embeddings_computed ON turns(embedding_computed)
            WHERE embedding_computed = 1;

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![3, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Mind tracking support (v4)
fn migrate_v4(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        ALTER TABLE turns ADD COLUMN mind_id TEXT;
        ALTER TABLE turns ADD COLUMN mind_name TEXT;

        CREATE INDEX IF NOT EXISTS idx_turns_mind ON turns(mind_id)
            WHERE mind_id IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_turns_mind_created ON turns(mind_id, created_at DESC)
            WHERE mind_id IS NOT NULL;

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![4, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Experiment runs, variants, and results tracking (v5)
///
/// Philosophy: Definitions live in code (experiments.js), instances live in database.
/// This enables: variant tracking, run history, results storage, queryability.
fn migrate_v5(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- Experiment runs: each execution of an experiment definition
        CREATE TABLE IF NOT EXISTS experiment_runs (
            id TEXT PRIMARY KEY,
            definition_id TEXT NOT NULL,      -- F1, F2, iter1, etc. (matches experiments.js)
            name TEXT,                         -- Optional human-readable name
            status TEXT NOT NULL DEFAULT 'pending',  -- pending, running, completed, failed, cancelled
            model_id TEXT NOT NULL,            -- 1B, 3B, 70B
            condition TEXT,                    -- which condition of the experiment
            parent_run_id TEXT REFERENCES experiment_runs(id),  -- For variant lineage
            discourse_id TEXT REFERENCES discourses(id),        -- Link to discourse if applicable
            started_at TEXT,
            completed_at TEXT,
            created_at TEXT NOT NULL
        );

        -- Run parameters: the specific values used for each run
        CREATE TABLE IF NOT EXISTS run_parameters (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            run_id TEXT NOT NULL REFERENCES experiment_runs(id) ON DELETE CASCADE,
            param_name TEXT NOT NULL,          -- learning_rate, consolidation_timing, gaba_threshold, etc.
            param_value TEXT NOT NULL,         -- Stored as text, parsed by consumer
            param_type TEXT DEFAULT 'string',  -- string, number, boolean, json
            is_default BOOLEAN DEFAULT 1,      -- Was this the default value or overridden?
            UNIQUE(run_id, param_name)
        );

        -- Run results: structured outcomes from each run
        CREATE TABLE IF NOT EXISTS run_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            run_id TEXT NOT NULL REFERENCES experiment_runs(id) ON DELETE CASCADE,
            metric_name TEXT NOT NULL,         -- recall, p_value, correlation, effect_size, etc.
            metric_value REAL,                 -- Numeric value
            metric_json TEXT,                  -- Complex values (arrays, objects)
            condition TEXT,                    -- Which condition this result is for
            is_primary BOOLEAN DEFAULT 0,      -- Is this a primary outcome metric?
            created_at TEXT NOT NULL
        );

        -- Run comparisons: link related runs for A/B analysis
        CREATE TABLE IF NOT EXISTS run_comparisons (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            comparison_type TEXT NOT NULL,     -- falsification, a_b, multivariate
            definition_id TEXT NOT NULL,       -- Which experiment definition
            baseline_run_id TEXT REFERENCES experiment_runs(id),
            treatment_run_ids TEXT NOT NULL,   -- JSON array of run IDs
            conclusion TEXT,                   -- pass, fail, inconclusive
            notes TEXT,
            created_at TEXT NOT NULL
        );

        -- Indexes for common queries
        CREATE INDEX IF NOT EXISTS idx_runs_definition ON experiment_runs(definition_id);
        CREATE INDEX IF NOT EXISTS idx_runs_status ON experiment_runs(status);
        CREATE INDEX IF NOT EXISTS idx_runs_model ON experiment_runs(model_id);
        CREATE INDEX IF NOT EXISTS idx_runs_created ON experiment_runs(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_runs_parent ON experiment_runs(parent_run_id)
            WHERE parent_run_id IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_params_run ON run_parameters(run_id);
        CREATE INDEX IF NOT EXISTS idx_params_name ON run_parameters(param_name);
        CREATE INDEX IF NOT EXISTS idx_results_run ON run_results(run_id);
        CREATE INDEX IF NOT EXISTS idx_results_metric ON run_results(metric_name);
        CREATE INDEX IF NOT EXISTS idx_results_primary ON run_results(is_primary)
            WHERE is_primary = 1;
        CREATE INDEX IF NOT EXISTS idx_comparisons_definition ON run_comparisons(definition_id);

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![5, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}

/// Mind parameter vectors and routing history (v6)
///
/// Stores 32-dimensional parameter vectors for minds, interaction weights between
/// minds, and routing history for learning from dopamine signals and user feedback.
fn migrate_v6(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        -- Mind vectors: 32-dimensional parameter vectors for each mind
        CREATE TABLE IF NOT EXISTS mind_vectors (
            mind_id TEXT PRIMARY KEY,
            vector BLOB NOT NULL,              -- 32 x f32 = 128 bytes, stored as little-endian binary
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        -- Mind interactions: weighted relationships between minds
        CREATE TABLE IF NOT EXISTS mind_interactions (
            mind_a TEXT NOT NULL,
            mind_b TEXT NOT NULL,
            weight REAL NOT NULL,              -- -1.0 to 1.0
            learned BOOLEAN DEFAULT 0,         -- false = preset, true = learned from DA signals
            updated_at TEXT NOT NULL,
            PRIMARY KEY (mind_a, mind_b)
        );

        -- Routing history: tracks routing decisions for learning
        CREATE TABLE IF NOT EXISTS routing_history (
            id TEXT PRIMARY KEY,
            query TEXT NOT NULL,
            query_embedding BLOB,              -- 32 x f32
            selected_minds TEXT NOT NULL,      -- JSON array of mind_ids
            da_signal REAL,                    -- dopamine signal after response
            user_rating INTEGER,               -- 1-5 if explicit
            created_at TEXT NOT NULL
        );

        -- Indexes for efficient queries
        CREATE INDEX IF NOT EXISTS idx_mind_interactions_a ON mind_interactions(mind_a);
        CREATE INDEX IF NOT EXISTS idx_mind_interactions_b ON mind_interactions(mind_b);
        CREATE INDEX IF NOT EXISTS idx_mind_interactions_learned ON mind_interactions(learned);
        CREATE INDEX IF NOT EXISTS idx_routing_history_created ON routing_history(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_routing_history_da ON routing_history(da_signal)
            WHERE da_signal IS NOT NULL;

        ANALYZE;
    "#,
    )?;

    conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
        params![6, Utc::now().to_rfc3339()],
    )?;

    Ok(())
}
