//! Database module for experiment tracking
//!
//! Tracks experiments, discourses, signals, and adapters using SQLite.

mod migrations;
mod models;

#[cfg(test)]
mod tests;

pub use models::*;

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Result};
use uuid::Uuid;

/// Database manager
pub struct Database {
    conn: Connection,
}

/// Parse RFC3339 datetime string, converting parse errors to rusqlite errors
fn parse_datetime(s: &str) -> std::result::Result<DateTime<Utc>, rusqlite::Error> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.into())
        .map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                0,
                rusqlite::types::Type::Text,
                Box::new(e),
            )
        })
}

impl Database {
    /// Create a new database connection
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        migrations::init_schema(&conn)?;
        Ok(Self { conn })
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
             FROM experiments ORDER BY created_at DESC",
        )?;

        let experiments = stmt
            .query_map([], |row| {
                Ok(Experiment {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    experiment_type: row.get(3)?,
                    status: row.get(4)?,
                    created_at: parse_datetime(&row.get::<_, String>(5)?)?,
                    updated_at: parse_datetime(&row.get::<_, String>(6)?)?,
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
             FROM discourses ORDER BY created_at DESC",
        )?;

        let discourses = stmt
            .query_map([], |row| {
                Ok(Discourse {
                    id: row.get(0)?,
                    experiment_id: row.get(1)?,
                    name: row.get(2)?,
                    created_at: parse_datetime(&row.get::<_, String>(3)?)?,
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

    pub fn add_turn(&self, data: &TurnData) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        self.conn.execute(
            "INSERT INTO turns (id, discourse_id, turn_idx, user_prompt, model_response,
             gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
             consolidation_weight, layer_distribution, delta, created_at, mind_id, mind_name)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                id,
                data.discourse_id,
                data.turn_idx,
                data.user_prompt,
                data.model_response,
                data.signals.gaba_mean,
                data.signals.dopamine_peak,
                data.signals.ne_mean,
                data.signals.ach_peak,
                data.signals.glutamate_mean,
                data.signals.serotonin_score,
                data.signals.consolidation_weight,
                data.layer_distribution,
                data.delta,
                now.to_rfc3339(),
                data.mind_id,
                data.mind_name
            ],
        )?;

        Ok(id)
    }

    pub fn get_turns(&self, discourse_id: &str) -> Result<Vec<Turn>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, discourse_id, turn_idx, user_prompt, model_response,
             gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
             consolidation_weight, layer_distribution, delta, created_at, mind_id, mind_name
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
                    created_at: parse_datetime(&row.get::<_, String>(14)?)?,
                    mind_id: row.get(15)?,
                    mind_name: row.get(16)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(turns)
    }

    // === Adapter CRUD ===

    pub fn create_adapter(&self, params: &AdapterParams) -> Result<Adapter> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        self.conn.execute(
            "INSERT INTO adapters (id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                params.name,
                params.path,
                params.discourse_id,
                params.parent_id,
                params.turn_count,
                params.total_delta,
                now.to_rfc3339(),
                params.notes
            ],
        )?;

        Ok(Adapter {
            id,
            name: params.name.to_string(),
            path: params.path.to_string(),
            discourse_id: params.discourse_id.map(|s| s.to_string()),
            parent_id: params.parent_id.map(|s| s.to_string()),
            turn_count: params.turn_count,
            total_delta: params.total_delta,
            created_at: now,
            notes: params.notes.map(|s| s.to_string()),
        })
    }

    pub fn get_adapters(&self) -> Result<Vec<Adapter>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters ORDER BY created_at DESC",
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
                    created_at: parse_datetime(&row.get::<_, String>(7)?)?,
                    notes: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(adapters)
    }

    pub fn get_discourse_adapters(&self, discourse_id: &str) -> Result<Vec<Adapter>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters WHERE discourse_id = ?1 ORDER BY created_at DESC",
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
                    created_at: parse_datetime(&row.get::<_, String>(7)?)?,
                    notes: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(adapters)
    }

    pub fn get_child_adapters(&self, parent_id: &str) -> Result<Vec<Adapter>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters WHERE parent_id = ?1 ORDER BY created_at DESC",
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
                    created_at: parse_datetime(&row.get::<_, String>(7)?)?,
                    notes: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(adapters)
    }

    pub fn get_adapter_by_id(&self, id: &str) -> Result<Option<Adapter>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, path, discourse_id, parent_id, turn_count, total_delta, created_at, notes
             FROM adapters WHERE id = ?1",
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
                    created_at: parse_datetime(&row.get::<_, String>(7)?)?,
                    notes: row.get(8)?,
                })
            })
            .optional()?;

        Ok(adapter)
    }

    pub fn get_adapter_lineage(&self, adapter_id: &str) -> Result<Vec<Adapter>> {
        let mut lineage = Vec::new();
        let mut current_id = Some(adapter_id.to_string());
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

    pub fn set_adapter_parent(&self, adapter_id: &str, parent_id: Option<&str>) -> Result<()> {
        self.conn.execute(
            "UPDATE adapters SET parent_id = ?1 WHERE id = ?2",
            params![parent_id, adapter_id],
        )?;
        Ok(())
    }

    // === Statistics ===

    pub fn get_experiment_stats(&self, experiment_id: &str) -> Result<ExperimentStats> {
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

    pub fn get_recent_turns(&self, limit: i32) -> Result<Vec<Turn>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, discourse_id, turn_idx, user_prompt, model_response,
             gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
             consolidation_weight, layer_distribution, delta, created_at, mind_id, mind_name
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
                    created_at: parse_datetime(&row.get::<_, String>(14)?)?,
                    mind_id: row.get(15)?,
                    mind_name: row.get(16)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(turns)
    }

    pub fn get_experiment_discourses(&self, experiment_id: &str) -> Result<Vec<Discourse>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, experiment_id, name, created_at, total_turns, total_delta, adapter_path, cache_path
             FROM discourses WHERE experiment_id = ?1 ORDER BY created_at DESC",
        )?;

        let discourses = stmt
            .query_map([experiment_id], |row| {
                Ok(Discourse {
                    id: row.get(0)?,
                    experiment_id: row.get(1)?,
                    name: row.get(2)?,
                    created_at: parse_datetime(&row.get::<_, String>(3)?)?,
                    total_turns: row.get(4)?,
                    total_delta: row.get(5)?,
                    adapter_path: row.get(6)?,
                    cache_path: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(discourses)
    }

    // === Episodic Memory ===

    pub fn store_turn_embedding(
        &self,
        turn_id: &str,
        embedding: &[f32],
        layer: i32,
    ) -> Result<()> {
        let dimension = embedding.len() as i32;
        let embedding_json = serde_json::to_string(&embedding)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        let now = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT OR REPLACE INTO turn_embeddings (turn_id, embedding_layer, embedding_json, dimension, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![turn_id, layer, embedding_json, dimension, now],
        )?;

        self.conn.execute(
            "UPDATE turns SET embedding_computed = 1 WHERE id = ?1",
            params![turn_id],
        )?;

        Ok(())
    }

    pub fn update_turn_quality(&self, turn_id: &str, quality_score: f64) -> Result<()> {
        self.conn.execute(
            "UPDATE turns SET quality_score = ?1 WHERE id = ?2",
            params![quality_score, turn_id],
        )?;
        Ok(())
    }

    pub fn get_turn_embedding(&self, turn_id: &str) -> Result<Option<Vec<f32>>> {
        let embedding_json: Option<String> = self
            .conn
            .query_row(
                "SELECT embedding_json FROM turn_embeddings WHERE turn_id = ?1",
                [turn_id],
                |row| row.get(0),
            )
            .optional()?;

        match embedding_json {
            Some(json_str) => {
                let embedding: Vec<f32> = serde_json::from_str(&json_str).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;
                Ok(Some(embedding))
            }
            None => Ok(None),
        }
    }

    pub fn get_turn_by_id(&self, turn_id: &str) -> Result<Option<Turn>> {
        let turn = self
            .conn
            .query_row(
                "SELECT id, discourse_id, turn_idx, user_prompt, model_response,
                 gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
                 consolidation_weight, layer_distribution, delta, created_at, mind_id, mind_name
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
                        created_at: parse_datetime(&row.get::<_, String>(14)?)?,
                        mind_id: row.get(15)?,
                        mind_name: row.get(16)?,
                    })
                },
            )
            .optional()?;

        Ok(turn)
    }

    pub fn get_turns_with_embeddings(&self, min_quality: f64) -> Result<Vec<(Turn, Vec<f32>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.discourse_id, t.turn_idx, t.user_prompt, t.model_response,
             t.gaba_mean, t.dopamine_peak, t.ne_mean, t.ach_peak, t.glutamate_mean,
             t.serotonin_score, t.consolidation_weight, t.layer_distribution, t.delta,
             t.created_at, e.embedding_json, t.mind_id, t.mind_name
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
                    created_at: parse_datetime(&row.get::<_, String>(14)?)?,
                    mind_id: row.get(16)?,
                    mind_name: row.get(17)?,
                };

                let embedding_json: String = row.get(15)?;
                let embedding: Vec<f32> = serde_json::from_str(&embedding_json).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        15,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;

                Ok((turn, embedding))
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(results)
    }

    pub fn get_turns_by_mind(&self, mind_id: &str) -> Result<Vec<Turn>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, discourse_id, turn_idx, user_prompt, model_response,
             gaba_mean, dopamine_peak, ne_mean, ach_peak, glutamate_mean, serotonin_score,
             consolidation_weight, layer_distribution, delta, created_at, mind_id, mind_name
             FROM turns WHERE mind_id = ?1 ORDER BY created_at DESC",
        )?;

        let turns = stmt
            .query_map([mind_id], |row| {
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
                    created_at: parse_datetime(&row.get::<_, String>(14)?)?,
                    mind_id: row.get(15)?,
                    mind_name: row.get(16)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(turns)
    }

    pub fn get_active_minds(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT mind_id, mind_name FROM turns
             WHERE mind_id IS NOT NULL
             ORDER BY mind_name",
        )?;

        let minds = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(minds)
    }

    // === Epistemological Tensions: Cross-Evaluations ===

    /// Get all cross-evaluations for a given specialty
    pub fn get_cross_evaluations(&self, specialty_id: &str) -> Result<Vec<CrossEvaluation>> {
        let mut stmt = self.conn.prepare(
            "SELECT evaluator_slug, evaluated_slug, specialty_id, score, confidence
             FROM mind_cross_evaluations WHERE specialty_id = ?1",
        )?;

        let evals = stmt
            .query_map([specialty_id], |row| {
                Ok(CrossEvaluation {
                    evaluator_slug: row.get(0)?,
                    evaluated_slug: row.get(1)?,
                    specialty_id: row.get(2)?,
                    score: row.get(3)?,
                    confidence: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(evals)
    }

    /// Get all specialty variances, ordered by variance descending
    pub fn get_specialty_variances(&self) -> Result<Vec<SpecialtyVariance>> {
        let mut stmt = self.conn.prepare(
            "SELECT specialty_id, mean_score, variance, min_score, max_score, evaluator_count
             FROM specialty_variances ORDER BY variance DESC",
        )?;

        let vars = stmt
            .query_map([], |row| {
                Ok(SpecialtyVariance {
                    specialty_id: row.get(0)?,
                    mean_score: row.get(1)?,
                    variance: row.get(2)?,
                    min_score: row.get(3)?,
                    max_score: row.get(4)?,
                    evaluator_count: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(vars)
    }

    /// Get frontier zones: specialties with variance above a threshold,
    /// each annotated with the top evaluators who diverge most from the mean.
    pub fn get_frontier_zones(&self, min_variance: f64) -> Result<Vec<FrontierZone>> {
        let variances = self.get_specialty_variances()?;

        let mut zones = Vec::new();
        for sv in variances {
            if sv.variance < min_variance {
                continue;
            }

            // Get evaluators for this specialty, find those furthest from mean
            let evals = self.get_cross_evaluations(&sv.specialty_id)?;

            let mut evaluator_deviations: Vec<(String, f64)> = evals
                .iter()
                .map(|e| (e.evaluator_slug.clone(), (e.score - sv.mean_score).abs()))
                .collect();
            evaluator_deviations.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            evaluator_deviations.truncate(5);

            zones.push(FrontierZone {
                specialty_id: sv.specialty_id,
                variance: sv.variance,
                top_evaluators: evaluator_deviations,
            });
        }

        Ok(zones)
    }

    /// Upsert a cross-evaluation (insert or replace)
    pub fn upsert_cross_evaluation(&self, eval: &CrossEvaluation) -> Result<()> {
        self.conn.execute(
            "INSERT INTO mind_cross_evaluations (evaluator_slug, evaluated_slug, specialty_id, score, confidence)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(evaluator_slug, evaluated_slug, specialty_id)
             DO UPDATE SET score = ?4, confidence = ?5",
            params![
                eval.evaluator_slug,
                eval.evaluated_slug,
                eval.specialty_id,
                eval.score,
                eval.confidence
            ],
        )?;
        Ok(())
    }

    /// Recompute all specialty variances from the cross_evaluations table.
    /// Groups by specialty_id, calculates mean, variance, min, max, and count.
    pub fn recompute_specialty_variances(&self) -> Result<()> {
        let now = Utc::now().to_rfc3339();

        // Clear existing variances
        self.conn.execute("DELETE FROM specialty_variances", [])?;

        // Compute and insert fresh variances from cross-evaluations
        self.conn.execute(
            "INSERT INTO specialty_variances (specialty_id, mean_score, variance, min_score, max_score, evaluator_count, updated_at)
             SELECT
                 specialty_id,
                 AVG(score) AS mean_score,
                 -- Population variance: avg((x - mean)^2)
                 -- Using the identity: var = avg(x^2) - avg(x)^2
                 CASE WHEN COUNT(*) > 1
                      THEN AVG(score * score) - AVG(score) * AVG(score)
                      ELSE 0.0
                 END AS variance,
                 MIN(score) AS min_score,
                 MAX(score) AS max_score,
                 COUNT(DISTINCT evaluator_slug) AS evaluator_count,
                 ?1
             FROM mind_cross_evaluations
             GROUP BY specialty_id",
            params![now],
        )?;

        Ok(())
    }

    // === Mind Vectors and Routing ===

    /// Store a 32-dimensional mind parameter vector
    pub fn store_mind_vector(&self, mind_id: &str, vector: &[f32; 32]) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let blob = f32_array_to_blob(vector);

        self.conn.execute(
            "INSERT INTO mind_vectors (mind_id, vector, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?3)
             ON CONFLICT(mind_id) DO UPDATE SET vector = ?2, updated_at = ?3",
            params![mind_id, blob, now],
        )?;

        Ok(())
    }

    /// Get a mind's parameter vector
    pub fn get_mind_vector(&self, mind_id: &str) -> Result<Option<[f32; 32]>> {
        let blob: Option<Vec<u8>> = self
            .conn
            .query_row(
                "SELECT vector FROM mind_vectors WHERE mind_id = ?1",
                [mind_id],
                |row| row.get(0),
            )
            .optional()?;

        match blob {
            Some(bytes) => Ok(Some(blob_to_f32_array(&bytes)?)),
            None => Ok(None),
        }
    }

    /// Get all mind vectors
    pub fn get_all_mind_vectors(&self) -> Result<Vec<(String, [f32; 32])>> {
        let mut stmt = self
            .conn
            .prepare("SELECT mind_id, vector FROM mind_vectors")?;

        let results = stmt
            .query_map([], |row| {
                let mind_id: String = row.get(0)?;
                let blob: Vec<u8> = row.get(1)?;
                let vector = blob_to_f32_array(&blob)?;
                Ok((mind_id, vector))
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(results)
    }

    /// Store or update an interaction weight between two minds
    pub fn store_interaction(
        &self,
        mind_a: &str,
        mind_b: &str,
        weight: f32,
        learned: bool,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO mind_interactions (mind_a, mind_b, weight, learned, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(mind_a, mind_b) DO UPDATE SET weight = ?3, learned = ?4, updated_at = ?5",
            params![mind_a, mind_b, weight as f64, learned, now],
        )?;

        Ok(())
    }

    /// Get the interaction weight between two minds
    pub fn get_interaction(&self, mind_a: &str, mind_b: &str) -> Result<Option<f32>> {
        let weight: Option<f64> = self
            .conn
            .query_row(
                "SELECT weight FROM mind_interactions WHERE mind_a = ?1 AND mind_b = ?2",
                params![mind_a, mind_b],
                |row| row.get(0),
            )
            .optional()?;

        Ok(weight.map(|w| w as f32))
    }

    /// Record a routing decision for learning
    pub fn record_routing(
        &self,
        query: &str,
        embedding: &[f32; 32],
        minds: &[&str],
        da: Option<f32>,
        rating: Option<i32>,
    ) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let embedding_blob = f32_array_to_blob(embedding);
        let minds_json = serde_json::to_string(&minds)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;

        self.conn.execute(
            "INSERT INTO routing_history (id, query, query_embedding, selected_minds, da_signal, user_rating, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                query,
                embedding_blob,
                minds_json,
                da.map(|d| d as f64),
                rating,
                now
            ],
        )?;

        Ok(id)
    }

    // === Mind Categories ===

    /// Get all mind categories ordered by sort_order
    pub fn get_mind_categories(&self) -> Result<Vec<MindCategory>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, color, sort_order FROM mind_categories ORDER BY sort_order",
        )?;

        let categories = stmt
            .query_map([], |row| {
                Ok(MindCategory {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    sort_order: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(categories)
    }

    /// Get mind_slug → category_id mapping
    pub fn get_mind_category_map(&self) -> Result<std::collections::HashMap<String, String>> {
        let mut stmt = self.conn.prepare(
            "SELECT mind_slug, category_id FROM mind_category_assignments",
        )?;

        let map = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<std::collections::HashMap<String, String>>>()?;

        Ok(map)
    }

    /// Get all sub-specialties for a given category
    pub fn get_sub_specialties(&self, category_id: &str) -> Result<Vec<MindSubSpecialty>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, category_id, name, description, sort_order
             FROM mind_sub_specialties WHERE category_id = ?1 ORDER BY sort_order",
        )?;

        let specs = stmt
            .query_map([category_id], |row| {
                Ok(MindSubSpecialty {
                    id: row.get(0)?,
                    category_id: row.get(1)?,
                    name: row.get(2)?,
                    description: row.get(3)?,
                    sort_order: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(specs)
    }

    /// Get all sub-specialties across all categories
    pub fn get_all_sub_specialties(&self) -> Result<Vec<MindSubSpecialty>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, category_id, name, description, sort_order
             FROM mind_sub_specialties ORDER BY category_id, sort_order",
        )?;

        let specs = stmt
            .query_map([], |row| {
                Ok(MindSubSpecialty {
                    id: row.get(0)?,
                    category_id: row.get(1)?,
                    name: row.get(2)?,
                    description: row.get(3)?,
                    sort_order: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(specs)
    }

    /// Get all specialty scores for all minds
    pub fn get_all_specialty_scores(&self) -> Result<Vec<MindSpecialtyScore>> {
        let mut stmt = self.conn.prepare(
            "SELECT mind_slug, specialty_id, score FROM mind_specialty_scores",
        )?;

        let scores = stmt
            .query_map([], |row| {
                Ok(MindSpecialtyScore {
                    mind_slug: row.get(0)?,
                    specialty_id: row.get(1)?,
                    score: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(scores)
    }

    // ========================================================================
    // Strange Loops: Emergent Identity (The 65th Mind)
    // ========================================================================

    /// Get the emergent identity state (singleton)
    pub fn get_emergent_identity(&self) -> Result<EmergentIdentity> {
        self.conn.query_row(
            "SELECT training_progress, total_sessions, active_dimensions, novel_dimensions,
                    cross_talk_score, last_updated, created_at
             FROM emergent_identity WHERE id = 1",
            [],
            |row| {
                Ok(EmergentIdentity {
                    training_progress: row.get(0)?,
                    total_sessions: row.get(1)?,
                    active_dimensions: row.get(2)?,
                    novel_dimensions: row.get(3)?,
                    cross_talk_score: row.get(4)?,
                    last_updated: row.get(5)?,
                    created_at: row.get(6)?,
                })
            },
        )
    }

    /// Get emergent specialty scores
    pub fn get_emergent_specialty_scores(&self) -> Result<Vec<EmergentSpecialtyScore>> {
        let mut stmt = self.conn.prepare(
            "SELECT specialty_id, score, delta, is_novel, first_emerged_at, last_updated
             FROM emergent_specialty_scores ORDER BY score DESC",
        )?;

        let scores = stmt
            .query_map([], |row| {
                Ok(EmergentSpecialtyScore {
                    specialty_id: row.get(0)?,
                    score: row.get(1)?,
                    delta: row.get(2)?,
                    is_novel: row.get::<_, i32>(3)? == 1,
                    first_emerged_at: row.get(4)?,
                    last_updated: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(scores)
    }

    /// Get emergent dimensional state
    pub fn get_emergent_dimensional_state(&self) -> Result<Vec<EmergentDimensionalState>> {
        let mut stmt = self.conn.prepare(
            "SELECT dimension_id, activation, expected_activation, is_surprising, last_updated
             FROM emergent_dimensional_state ORDER BY activation DESC",
        )?;

        let dims = stmt
            .query_map([], |row| {
                Ok(EmergentDimensionalState {
                    dimension_id: row.get(0)?,
                    activation: row.get(1)?,
                    expected_activation: row.get(2)?,
                    is_surprising: row.get::<_, i32>(3)? == 1,
                    last_updated: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(dims)
    }

    /// Get frontier zones (high-variance specialties)
    pub fn get_emergent_frontier_zones(&self) -> Result<Vec<EmergentFrontierZone>> {
        let mut stmt = self.conn.prepare(
            "SELECT specialty_id, variance, is_frontier, last_calculated
             FROM emergent_frontier_zones WHERE is_frontier = 1 ORDER BY variance DESC",
        )?;

        let zones = stmt
            .query_map([], |row| {
                Ok(EmergentFrontierZone {
                    specialty_id: row.get(0)?,
                    variance: row.get(1)?,
                    is_frontier: row.get::<_, i32>(2)? == 1,
                    last_calculated: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(zones)
    }

    /// Get settled knowledge (low-variance specialties)
    pub fn get_settled_knowledge(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.name FROM emergent_frontier_zones f
             JOIN mind_sub_specialties s ON s.id = f.specialty_id
             WHERE f.is_frontier = 0 AND f.variance < 0.15
             ORDER BY f.variance ASC LIMIT 10",
        )?;

        let names = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<String>>>()?;

        Ok(names)
    }

    /// Get complete emergent state for Strange Loops UI
    pub fn get_emergent_state(&self) -> Result<EmergentState> {
        let identity = self.get_emergent_identity()?;
        let specialties = self.get_emergent_specialty_scores().unwrap_or_default();
        let dimensions = self.get_emergent_dimensional_state().unwrap_or_default();
        let frontier_zones = self.get_emergent_frontier_zones().unwrap_or_default();
        let settled_knowledge = self.get_settled_knowledge().unwrap_or_default();

        Ok(EmergentState {
            identity,
            specialties,
            dimensions,
            frontier_zones,
            settled_knowledge,
        })
    }

    /// Get the primary specialty for each mind (highest-scored specialty per mind_slug).
    /// Returns a map from mind_slug -> specialty_id.
    pub fn get_mind_primary_specialties(&self) -> Result<std::collections::HashMap<String, String>> {
        let mut stmt = self.conn.prepare(
            "SELECT ms.mind_slug, ms.specialty_id
             FROM mind_specialty_scores ms
             INNER JOIN (
                 SELECT mind_slug, MAX(score) AS max_score
                 FROM mind_specialty_scores
                 GROUP BY mind_slug
             ) best ON ms.mind_slug = best.mind_slug AND ms.score = best.max_score",
        )?;

        let map = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<std::collections::HashMap<String, String>>>()?;

        Ok(map)
    }

    /// Get routing history for learning, ordered by most recent
    pub fn get_routing_history(&self, limit: usize) -> Result<Vec<RoutingRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, query, query_embedding, selected_minds, da_signal, user_rating, created_at
             FROM routing_history ORDER BY created_at DESC LIMIT ?1",
        )?;

        let records = stmt
            .query_map([limit as i64], |row| {
                let id: String = row.get(0)?;
                let query: String = row.get(1)?;
                let embedding_blob: Option<Vec<u8>> = row.get(2)?;
                let minds_json: String = row.get(3)?;
                let da_signal: Option<f64> = row.get(4)?;
                let user_rating: Option<i32> = row.get(5)?;
                let created_at_str: String = row.get(6)?;

                let query_embedding = match embedding_blob {
                    Some(bytes) => Some(blob_to_f32_array(&bytes)?),
                    None => None,
                };

                let selected_minds: Vec<String> = serde_json::from_str(&minds_json).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        3,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;

                let created_at = parse_datetime(&created_at_str)?;

                Ok(RoutingRecord {
                    id,
                    query,
                    query_embedding,
                    selected_minds,
                    da_signal,
                    user_rating,
                    created_at,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(records)
    }

    // === Generic SQL execution for experiment runs API ===

    /// Execute a raw SQL statement with JSON parameters
    /// Returns the number of rows affected
    pub fn execute_raw(&self, sql: &str, params: &[serde_json::Value]) -> Result<usize> {
        let params: Vec<Box<dyn rusqlite::ToSql>> = params
            .iter()
            .map(|v| json_to_sql(v))
            .collect();

        let params_refs: Vec<&dyn rusqlite::ToSql> = params
            .iter()
            .map(|b| b.as_ref())
            .collect();

        self.conn
            .execute(sql, params_refs.as_slice())
    }

    /// Query with raw SQL and JSON parameters
    /// Returns results as JSON objects
    pub fn query_raw(&self, sql: &str, params: &[serde_json::Value]) -> Result<Vec<serde_json::Value>> {
        let params: Vec<Box<dyn rusqlite::ToSql>> = params
            .iter()
            .map(|v| json_to_sql(v))
            .collect();

        let params_refs: Vec<&dyn rusqlite::ToSql> = params
            .iter()
            .map(|b| b.as_ref())
            .collect();

        let mut stmt = self.conn.prepare(sql)?;
        let column_names: Vec<String> = stmt
            .column_names()
            .iter()
            .map(|s| s.to_string())
            .collect();

        let rows = stmt.query_map(params_refs.as_slice(), |row| {
            let mut obj = serde_json::Map::new();
            for (idx, name) in column_names.iter().enumerate() {
                let value = row_value_to_json(row, idx)?;
                obj.insert(name.clone(), value);
            }
            Ok(serde_json::Value::Object(obj))
        })?;

        let results: Result<Vec<_>> = rows.collect();
        results
    }
}

/// Convert a JSON value to a rusqlite ToSql type
fn json_to_sql(value: &serde_json::Value) -> Box<dyn rusqlite::ToSql> {
    match value {
        serde_json::Value::Null => Box::new(Option::<String>::None),
        serde_json::Value::Bool(b) => Box::new(*b as i32),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Box::new(i)
            } else if let Some(f) = n.as_f64() {
                Box::new(f)
            } else {
                Box::new(n.to_string())
            }
        }
        serde_json::Value::String(s) => Box::new(s.clone()),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
            Box::new(value.to_string())
        }
    }
}

/// Convert a rusqlite row value to JSON
fn row_value_to_json(row: &rusqlite::Row, idx: usize) -> rusqlite::Result<serde_json::Value> {
    use rusqlite::types::ValueRef;

    match row.get_ref(idx)? {
        ValueRef::Null => Ok(serde_json::Value::Null),
        ValueRef::Integer(i) => Ok(serde_json::Value::Number(i.into())),
        ValueRef::Real(f) => {
            Ok(serde_json::Number::from_f64(f)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null))
        }
        ValueRef::Text(t) => {
            let s = std::str::from_utf8(t).unwrap_or("");
            Ok(serde_json::Value::String(s.to_string()))
        }
        ValueRef::Blob(b) => {
            // Convert blob to base64 string
            Ok(serde_json::Value::String(base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                b,
            )))
        }
    }
}

/// Convert a 32-element f32 array to a 128-byte blob (little-endian)
fn f32_array_to_blob(arr: &[f32; 32]) -> Vec<u8> {
    let mut blob = Vec::with_capacity(128);
    for &val in arr {
        blob.extend_from_slice(&val.to_le_bytes());
    }
    blob
}

/// Convert a 128-byte blob back to a 32-element f32 array (little-endian)
fn blob_to_f32_array(blob: &[u8]) -> rusqlite::Result<[f32; 32]> {
    if blob.len() != 128 {
        return Err(rusqlite::Error::FromSqlConversionFailure(
            0,
            rusqlite::types::Type::Blob,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "Invalid blob size for mind vector: expected 128 bytes, got {}",
                    blob.len()
                ),
            )),
        ));
    }

    let mut arr = [0.0f32; 32];
    for (i, chunk) in blob.chunks_exact(4).enumerate() {
        arr[i] = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    Ok(arr)
}
