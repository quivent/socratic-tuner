//! Database module for experiment tracking
//!
//! Tracks experiments, discourses, signals, and adapters using SQLite.

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[cfg(test)]
mod tests;

/// Signal data for a single token during generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenSignal {
    pub token_idx: i32,
    pub gaba_score: f64,
    pub dopamine_score: f64,
    pub ne_score: f64,
    pub glutamate_score: f64,
    pub ach_score: f64,
}

/// Aggregated signals for a turn
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnSignals {
    pub turn_idx: i32,
    pub gaba_mean: f64,
    pub dopamine_peak: f64,
    pub ne_mean: f64,
    pub ach_peak: f64,
    pub glutamate_mean: f64,
    pub serotonin_score: f64,
    pub consolidation_weight: f64,
}

/// Experiment record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub id: String,
    pub name: String,
    pub description: String,
    pub experiment_type: String, // e.g., "V7_EXP_21", "V7_EXP_22"
    pub status: String,          // pending, running, completed, failed
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub config: String,          // JSON config
    pub results: Option<String>, // JSON results
}

/// Discourse (conversation session)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Discourse {
    pub id: String,
    pub experiment_id: Option<String>,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub total_turns: i32,
    pub total_delta: f64,
    pub adapter_path: Option<String>,
    pub cache_path: Option<String>,
}

/// Turn within a discourse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Turn {
    pub id: String,
    pub discourse_id: String,
    pub turn_idx: i32,
    pub user_prompt: String,
    pub model_response: String,
    pub signals: TurnSignals,
    pub layer_distribution: String, // JSON array of percentages
    pub delta: f64,
    pub created_at: DateTime<Utc>,
}

/// LoRA adapter record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Adapter {
    pub id: String,
    pub name: String,
    pub path: String,
    pub discourse_id: Option<String>,
    pub parent_id: Option<String>,
    pub turn_count: i32,
    pub total_delta: f64,
    pub created_at: DateTime<Utc>,
    pub notes: Option<String>,
}

/// Current schema version for migration tracking
const SCHEMA_VERSION: i32 = 3;

/// Database manager
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Create a new database connection
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    /// Initialize schema with version tracking and migrations
    fn init_schema(&self) -> Result<()> {
        // Create schema_version table first
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );
        "#,
        )?;

        // Check current version
        let current_version: i32 = self
            .conn
            .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
                row.get(0)
            })
            .unwrap_or(0);

        // Apply migrations in order
        if current_version < 1 {
            self.migrate_v1()?;
        }
        if current_version < 2 {
            self.migrate_v2()?;
        }
        if current_version < 3 {
            self.migrate_v3()?;
        }

        Ok(())
    }

    /// Initial schema creation (v1)
    fn migrate_v1(&self) -> Result<()> {
        self.conn.execute_batch(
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

            -- Basic indexes from v1
            CREATE INDEX IF NOT EXISTS idx_turns_discourse ON turns(discourse_id);
            CREATE INDEX IF NOT EXISTS idx_discourses_experiment ON discourses(experiment_id);
        "#,
        )?;

        // Record migration
        self.conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
            params![1, Utc::now().to_rfc3339()],
        )?;

        Ok(())
    }

    /// Performance indexes and optimizations (v2)
    fn migrate_v2(&self) -> Result<()> {
        self.conn.execute_batch(r#"
            -- Performance indexes for common queries

            -- Time-based queries on turns
            CREATE INDEX IF NOT EXISTS idx_turns_created_at ON turns(created_at DESC);

            -- Time-based queries on adapters
            CREATE INDEX IF NOT EXISTS idx_adapters_created_at ON adapters(created_at DESC);

            -- Adapter-discourse correlation
            CREATE INDEX IF NOT EXISTS idx_adapters_discourse ON adapters(discourse_id);

            -- Experiment status filtering
            CREATE INDEX IF NOT EXISTS idx_experiments_status ON experiments(status);

            -- Compound indexes for common query patterns

            -- Ordered turn retrieval (most frequent query)
            CREATE INDEX IF NOT EXISTS idx_turns_discourse_turn ON turns(discourse_id, turn_idx);

            -- Experiment timeline queries
            CREATE INDEX IF NOT EXISTS idx_discourses_exp_created ON discourses(experiment_id, created_at DESC);

            -- Adapter lineage queries
            CREATE INDEX IF NOT EXISTS idx_adapters_parent ON adapters(parent_id) WHERE parent_id IS NOT NULL;

            -- Optimize database
            ANALYZE;
        "#)?;

        // Record migration
        self.conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
            params![2, Utc::now().to_rfc3339()],
        )?;

        Ok(())
    }

    /// Episodic memory support and training metrics (v3)
    fn migrate_v3(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            -- Episodic memory: Add quality score and embedding flag to turns
            ALTER TABLE turns ADD COLUMN quality_score REAL DEFAULT 0.0;
            ALTER TABLE turns ADD COLUMN embedding_computed BOOLEAN DEFAULT 0;

            -- Training metrics: Add perplexity and training info to adapters
            ALTER TABLE adapters ADD COLUMN before_perplexity REAL;
            ALTER TABLE adapters ADD COLUMN after_perplexity REAL;
            ALTER TABLE adapters ADD COLUMN improvement REAL;
            ALTER TABLE adapters ADD COLUMN training_iterations INTEGER;
            ALTER TABLE adapters ADD COLUMN learning_rate REAL;

            -- Episodic memory: Vector embeddings table (JSON storage for vectors)
            -- We use JSON because sqlite-vec is not available in bundled rusqlite
            -- Each embedding is a 4096-dim vector from layer 40 of the model
            CREATE TABLE IF NOT EXISTS turn_embeddings (
                turn_id TEXT PRIMARY KEY REFERENCES turns(id) ON DELETE CASCADE,
                embedding_layer INTEGER NOT NULL DEFAULT 40,
                embedding_json TEXT NOT NULL,  -- JSON array of floats
                dimension INTEGER NOT NULL DEFAULT 4096,
                created_at TEXT NOT NULL
            );

            -- Index for quality-based retrieval
            CREATE INDEX IF NOT EXISTS idx_turns_quality ON turns(quality_score DESC)
                WHERE quality_score > 0.0;

            -- Index for embedding lookups
            CREATE INDEX IF NOT EXISTS idx_turn_embeddings_turn ON turn_embeddings(turn_id);

            -- Index for efficient embedding retrieval
            CREATE INDEX IF NOT EXISTS idx_turn_embeddings_computed ON turns(embedding_computed)
                WHERE embedding_computed = 1;

            ANALYZE;
        "#,
        )?;

        // Record migration
        self.conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
            params![3, Utc::now().to_rfc3339()],
        )?;

        Ok(())
    }

    /// Get current schema version
    pub fn get_schema_version(&self) -> Result<i32> {
        self.conn
            .query_row("SELECT MAX(version) FROM schema_version", [], |row| {
                row.get(0)
            })
            .or(Ok(0))
    }

    /// Optimize database (VACUUM and ANALYZE)
    pub fn optimize(&self) -> Result<()> {
        self.conn.execute_batch("VACUUM; ANALYZE;")?;
        Ok(())
    }

    // === Experiment CRUD ===

    pub fn create_experiment(
        &self,
        name: &str,
        description: &str,
        exp_type: &str,
        config: &str,
    ) -> Result<Experiment> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        self.conn.execute(
            "INSERT INTO experiments (id, name, description, experiment_type, status, created_at, updated_at, config)
             VALUES (?1, ?2, ?3, ?4, 'pending', ?5, ?5, ?6)",
            params![id, name, description, exp_type, now.to_rfc3339(), config],
        )?;

        Ok(Experiment {
            id,
            name: name.to_string(),
            description: description.to_string(),
            experiment_type: exp_type.to_string(),
            status: "pending".to_string(),
            created_at: now,
            updated_at: now,
            config: config.to_string(),
            results: None,
        })
    }

    pub fn get_experiments(&self) -> Result<Vec<Experiment>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, experiment_type, status, created_at, updated_at, config, results
             FROM experiments ORDER BY created_at DESC"
        )?;

        let experiments = stmt
            .query_map([], |row| {
                Ok(Experiment {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    experiment_type: row.get(3)?,
                    status: row.get(4)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(5)?)
                        .unwrap()
                        .into(),
                    updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(6)?)
                        .unwrap()
                        .into(),
                    config: row.get(7)?,
                    results: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(experiments)
    }

    pub fn update_experiment_status(
        &self,
        id: &str,
        status: &str,
        results: Option<&str>,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE experiments SET status = ?1, updated_at = ?2, results = ?3 WHERE id = ?4",
            params![status, now, results, id],
        )?;
        Ok(())
    }

    // === Discourse CRUD ===

    pub fn create_discourse(&self, name: &str, experiment_id: Option<&str>) -> Result<Discourse> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        self.conn.execute(
            "INSERT INTO discourses (id, experiment_id, name, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, experiment_id, name, now.to_rfc3339()],
        )?;

        Ok(Discourse {
            id,
            experiment_id: experiment_id.map(|s| s.to_string()),
            name: name.to_string(),
            created_at: now,
            total_turns: 0,
            total_delta: 0.0,
            adapter_path: None,
            cache_path: None,
        })
    }

    pub fn get_discourses(&self) -> Result<Vec<Discourse>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, experiment_id, name, created_at, total_turns, total_delta, adapter_path, cache_path
             FROM discourses ORDER BY created_at DESC"
        )?;

        let discourses = stmt
            .query_map([], |row| {
                Ok(Discourse {
                    id: row.get(0)?,
                    experiment_id: row.get(1)?,
                    name: row.get(2)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                        .unwrap()
                        .into(),
                    total_turns: row.get(4)?,
                    total_delta: row.get(5)?,
                    adapter_path: row.get(6)?,
                    cache_path: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(discourses)
    }

    pub fn update_discourse(
        &self,
        id: &str,
        total_turns: i32,
        total_delta: f64,
        adapter_path: Option<&str>,
        cache_path: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE discourses SET total_turns = ?1, total_delta = ?2, adapter_path = ?3, cache_path = ?4 WHERE id = ?5",
            params![total_turns, total_delta, adapter_path, cache_path, id],
        )?;
        Ok(())
    }

    // === Turn CRUD ===

    pub fn add_turn(
        &self,
        discourse_id: &str,
        turn_idx: i32,
        user_prompt: &str,
        model_response: &str,
        signals: &TurnSignals,
        layer_distribution: &str,
        delta: f64,
    ) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        self.conn.execute(
            "INSERT INTO turns (id, discourse_id, turn_idx, user_prompt, model_response,
             gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
             consolidation_weight, layer_distribution, delta, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                id,
                discourse_id,
                turn_idx,
                user_prompt,
                model_response,
                signals.gaba_mean,
                signals.dopamine_peak,
                signals.ne_mean,
                signals.ach_peak,
                signals.glutamate_mean,
                signals.serotonin_score,
                signals.consolidation_weight,
                layer_distribution,
                delta,
                now.to_rfc3339()
            ],
        )?;

        Ok(id)
    }

    /// Get all turns for a discourse, optimized with compound index
    pub fn get_turns(&self, discourse_id: &str) -> Result<Vec<Turn>> {
        // Uses idx_turns_discourse_turn (discourse_id, turn_idx) for optimal performance
        let mut stmt = self.conn.prepare(
            "SELECT id, discourse_id, turn_idx, user_prompt, model_response,
             gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
             consolidation_weight, layer_distribution, delta, created_at
             FROM turns WHERE discourse_id = ?1 ORDER BY turn_idx",
        )?;

        let turns = stmt
            .query_map([discourse_id], |row| {
                Ok(Turn {
                    id: row.get(0)?,
                    discourse_id: row.get(1)?,
                    turn_idx: row.get(2)?,
                    user_prompt: row.get(3)?,
                    model_response: row.get(4)?,
                    signals: TurnSignals {
                        turn_idx: row.get(2)?,
                        gaba_mean: row.get(5)?,
                        dopamine_peak: row.get(6)?,
                        ne_mean: row.get(7)?,
                        ach_peak: row.get(8)?,
                        glutamate_mean: row.get(9)?,
                        serotonin_score: row.get(10)?,
                        consolidation_weight: row.get(11)?,
                    },
                    layer_distribution: row.get(12)?,
                    delta: row.get(13)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(14)?)
                        .unwrap()
                        .into(),
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(turns)
    }

    // === Adapter CRUD ===

    pub fn create_adapter(
        &self,
        name: &str,
        path: &str,
        discourse_id: Option<&str>,
        parent_id: Option<&str>,
        turn_count: i32,
        total_delta: f64,
        notes: Option<&str>,
    ) -> Result<Adapter> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        self.conn.execute(
            "INSERT INTO adapters (id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![id, name, path, discourse_id, parent_id, turn_count, total_delta, now.to_rfc3339(), notes],
        )?;

        Ok(Adapter {
            id,
            name: name.to_string(),
            path: path.to_string(),
            discourse_id: discourse_id.map(|s| s.to_string()),
            parent_id: parent_id.map(|s| s.to_string()),
            turn_count,
            total_delta,
            created_at: now,
            notes: notes.map(|s| s.to_string()),
        })
    }

    pub fn get_adapters(&self) -> Result<Vec<Adapter>> {
        // Uses idx_adapters_created_at for efficient chronological sorting
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters ORDER BY created_at DESC"
        )?;

        let adapters = stmt
            .query_map([], |row| {
                Ok(Adapter {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    path: row.get(2)?,
                    discourse_id: row.get(3)?,
                    parent_id: row.get(4)?,
                    turn_count: row.get(5)?,
                    total_delta: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .unwrap()
                        .into(),
                    notes: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(adapters)
    }

    /// Get adapters for a specific discourse
    pub fn get_discourse_adapters(&self, discourse_id: &str) -> Result<Vec<Adapter>> {
        // Uses idx_adapters_discourse for efficient filtering
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters WHERE discourse_id = ?1 ORDER BY created_at DESC"
        )?;

        let adapters = stmt
            .query_map([discourse_id], |row| {
                Ok(Adapter {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    path: row.get(2)?,
                    discourse_id: row.get(3)?,
                    parent_id: row.get(4)?,
                    turn_count: row.get(5)?,
                    total_delta: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .unwrap()
                        .into(),
                    notes: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(adapters)
    }

    /// Get child adapters for a parent adapter
    pub fn get_child_adapters(&self, parent_id: &str) -> Result<Vec<Adapter>> {
        // Uses idx_adapters_parent for efficient lineage queries
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters WHERE parent_id = ?1 ORDER BY created_at DESC"
        )?;

        let adapters = stmt
            .query_map([parent_id], |row| {
                Ok(Adapter {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    path: row.get(2)?,
                    discourse_id: row.get(3)?,
                    parent_id: row.get(4)?,
                    turn_count: row.get(5)?,
                    total_delta: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .unwrap()
                        .into(),
                    notes: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(adapters)
    }

    /// Get an adapter by ID
    pub fn get_adapter_by_id(&self, id: &str) -> Result<Option<Adapter>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters WHERE id = ?1"
        )?;

        let adapter = stmt
            .query_row([id], |row| {
                Ok(Adapter {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    path: row.get(2)?,
                    discourse_id: row.get(3)?,
                    parent_id: row.get(4)?,
                    turn_count: row.get(5)?,
                    total_delta: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .unwrap()
                        .into(),
                    notes: row.get(8)?,
                })
            })
            .optional()?;

        Ok(adapter)
    }

    /// Get the lineage chain for an adapter (adapter → parent → grandparent → ...)
    /// Returns adapters in order from newest to oldest
    pub fn get_adapter_lineage(&self, adapter_id: &str) -> Result<Vec<Adapter>> {
        let mut lineage = Vec::new();
        let mut current_id = Some(adapter_id.to_string());

        // Prevent infinite loops with a max depth
        let max_depth = 100;
        let mut depth = 0;

        while let Some(id) = current_id {
            if depth >= max_depth {
                break;
            }

            if let Some(adapter) = self.get_adapter_by_id(&id)? {
                current_id = adapter.parent_id.clone();
                lineage.push(adapter);
                depth += 1;
            } else {
                break;
            }
        }

        Ok(lineage)
    }

    /// Update the parent_id for an adapter
    pub fn set_adapter_parent(&self, adapter_id: &str, parent_id: Option<&str>) -> Result<()> {
        self.conn.execute(
            "UPDATE adapters SET parent_id = ?1 WHERE id = ?2",
            params![parent_id, adapter_id],
        )?;
        Ok(())
    }

    // === Statistics and Aggregation Queries ===

    /// Get experiment statistics
    pub fn get_experiment_stats(&self, experiment_id: &str) -> Result<ExperimentStats> {
        // Uses idx_discourses_exp_created for efficient filtering
        let discourse_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM discourses WHERE experiment_id = ?1",
            [experiment_id],
            |row| row.get(0),
        )?;

        let total_turns: i32 = self.conn.query_row(
            "SELECT COALESCE(SUM(total_turns), 0) FROM discourses WHERE experiment_id = ?1",
            [experiment_id],
            |row| row.get(0),
        )?;

        let total_delta: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(total_delta), 0.0) FROM discourses WHERE experiment_id = ?1",
            [experiment_id],
            |row| row.get(0),
        )?;

        Ok(ExperimentStats {
            discourse_count,
            total_turns,
            total_delta,
        })
    }

    /// Get recent turns across all discourses
    pub fn get_recent_turns(&self, limit: i32) -> Result<Vec<Turn>> {
        // Uses idx_turns_created_at for efficient time-based retrieval
        let mut stmt = self.conn.prepare(
            "SELECT id, discourse_id, turn_idx, user_prompt, model_response,
             gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
             consolidation_weight, layer_distribution, delta, created_at
             FROM turns ORDER BY created_at DESC LIMIT ?1",
        )?;

        let turns = stmt
            .query_map([limit], |row| {
                Ok(Turn {
                    id: row.get(0)?,
                    discourse_id: row.get(1)?,
                    turn_idx: row.get(2)?,
                    user_prompt: row.get(3)?,
                    model_response: row.get(4)?,
                    signals: TurnSignals {
                        turn_idx: row.get(2)?,
                        gaba_mean: row.get(5)?,
                        dopamine_peak: row.get(6)?,
                        ne_mean: row.get(7)?,
                        ach_peak: row.get(8)?,
                        glutamate_mean: row.get(9)?,
                        serotonin_score: row.get(10)?,
                        consolidation_weight: row.get(11)?,
                    },
                    layer_distribution: row.get(12)?,
                    delta: row.get(13)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(14)?)
                        .unwrap()
                        .into(),
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(turns)
    }

    /// Get discourses for an experiment ordered by creation time
    pub fn get_experiment_discourses(&self, experiment_id: &str) -> Result<Vec<Discourse>> {
        // Uses idx_discourses_exp_created for optimal performance
        let mut stmt = self.conn.prepare(
            "SELECT id, experiment_id, name, created_at, total_turns, total_delta, adapter_path, cache_path
             FROM discourses WHERE experiment_id = ?1 ORDER BY created_at DESC"
        )?;

        let discourses = stmt
            .query_map([experiment_id], |row| {
                Ok(Discourse {
                    id: row.get(0)?,
                    experiment_id: row.get(1)?,
                    name: row.get(2)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                        .unwrap()
                        .into(),
                    total_turns: row.get(4)?,
                    total_delta: row.get(5)?,
                    adapter_path: row.get(6)?,
                    cache_path: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(discourses)
    }

    // === Episodic Memory Functions ===

    /// Store turn embedding vector
    pub fn store_turn_embedding(
        &self,
        turn_id: &str,
        embedding: &[f32],
        layer: i32,
    ) -> Result<()> {
        let dimension = embedding.len() as i32;
        let embedding_json = serde_json::to_string(&embedding).map_err(|e| {
            rusqlite::Error::ToSqlConversionFailure(Box::new(e))
        })?;
        let now = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT OR REPLACE INTO turn_embeddings (turn_id, embedding_layer, embedding_json, dimension, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![turn_id, layer, embedding_json, dimension, now],
        )?;

        // Mark embedding as computed
        self.conn.execute(
            "UPDATE turns SET embedding_computed = 1 WHERE id = ?1",
            params![turn_id],
        )?;

        Ok(())
    }

    /// Update turn quality score
    pub fn update_turn_quality(&self, turn_id: &str, quality_score: f64) -> Result<()> {
        self.conn.execute(
            "UPDATE turns SET quality_score = ?1 WHERE id = ?2",
            params![quality_score, turn_id],
        )?;
        Ok(())
    }

    /// Get turn embedding
    pub fn get_turn_embedding(&self, turn_id: &str) -> Result<Option<Vec<f32>>> {
        let embedding_json: Option<String> = self.conn
            .query_row(
                "SELECT embedding_json FROM turn_embeddings WHERE turn_id = ?1",
                [turn_id],
                |row| row.get(0),
            )
            .optional()?;

        match embedding_json {
            Some(json_str) => {
                let embedding: Vec<f32> = serde_json::from_str(&json_str)
                    .map_err(|e| rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e)
                    ))?;
                Ok(Some(embedding))
            }
            None => Ok(None),
        }
    }

    /// Get turn by ID
    pub fn get_turn_by_id(&self, turn_id: &str) -> Result<Option<Turn>> {
        let turn = self.conn
            .query_row(
                "SELECT id, discourse_id, turn_idx, user_prompt, model_response,
                 gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
                 consolidation_weight, layer_distribution, delta, created_at
                 FROM turns WHERE id = ?1",
                [turn_id],
                |row| {
                    Ok(Turn {
                        id: row.get(0)?,
                        discourse_id: row.get(1)?,
                        turn_idx: row.get(2)?,
                        user_prompt: row.get(3)?,
                        model_response: row.get(4)?,
                        signals: TurnSignals {
                            turn_idx: row.get(2)?,
                            gaba_mean: row.get(5)?,
                            dopamine_peak: row.get(6)?,
                            ne_mean: row.get(7)?,
                            ach_peak: row.get(8)?,
                            glutamate_mean: row.get(9)?,
                            serotonin_score: row.get(10)?,
                            consolidation_weight: row.get(11)?,
                        },
                        layer_distribution: row.get(12)?,
                        delta: row.get(13)?,
                        created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(14)?)
                            .unwrap()
                            .into(),
                    })
                },
            )
            .optional()?;

        Ok(turn)
    }

    /// Get all turns with embeddings (for similarity search)
    pub fn get_turns_with_embeddings(&self, min_quality: f64) -> Result<Vec<(Turn, Vec<f32>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.discourse_id, t.turn_idx, t.user_prompt, t.model_response,
             t.gaba_mean, t.dopamine_peak, t.ne_mean, t.ach_peak, t.glutamate_mean,
             t.serotonin_score, t.consolidation_weight, t.layer_distribution, t.delta,
             t.created_at, e.embedding_json
             FROM turns t
             JOIN turn_embeddings e ON t.id = e.turn_id
             WHERE t.quality_score >= ?1
             ORDER BY t.quality_score DESC",
        )?;

        let results = stmt
            .query_map([min_quality], |row| {
                let turn = Turn {
                    id: row.get(0)?,
                    discourse_id: row.get(1)?,
                    turn_idx: row.get(2)?,
                    user_prompt: row.get(3)?,
                    model_response: row.get(4)?,
                    signals: TurnSignals {
                        turn_idx: row.get(2)?,
                        gaba_mean: row.get(5)?,
                        dopamine_peak: row.get(6)?,
                        ne_mean: row.get(7)?,
                        ach_peak: row.get(8)?,
                        glutamate_mean: row.get(9)?,
                        serotonin_score: row.get(10)?,
                        consolidation_weight: row.get(11)?,
                    },
                    layer_distribution: row.get(12)?,
                    delta: row.get(13)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(14)?)
                        .unwrap()
                        .into(),
                };

                let embedding_json: String = row.get(15)?;
                let embedding: Vec<f32> = serde_json::from_str(&embedding_json)
                    .map_err(|e| rusqlite::Error::FromSqlConversionFailure(
                        15,
                        rusqlite::types::Type::Text,
                        Box::new(e)
                    ))?;

                Ok((turn, embedding))
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(results)
    }
}

/// Experiment statistics aggregate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentStats {
    pub discourse_count: i32,
    pub total_turns: i32,
    pub total_delta: f64,
}
