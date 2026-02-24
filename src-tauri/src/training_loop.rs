//! Training loop: DA extraction → emergent model update → LoRA training data.
//!
//! Core pipeline logic lives in `eigen_pipeline` crate.
//! This module re-exports those types and adds the app-level state wrappers
//! (Mutex, SQLite persistence, steering attenuation).

// Re-export everything from the crate
pub use eigen_pipeline::{
    TrainingLoop, TrainingCandidate, TrainingMetrics, TrainingLoopStats,
    DaSignal, DaSignalRecord,
    extract_da_from_signals,
    SocraticTrainingRequest, TrainingTurn, TrainingConfig, SignalsJson,
    ProjectionConfig, ZoneScalesConfig, TrainingResult,
};

use log::info;
use rusqlite;
use std::sync::Mutex;

/// App-level state wrapper: Mutex<TrainingLoop> + SQLite persistence + steering attenuation.
/// This stays in the app because it manages concurrency and database I/O.
pub struct TrainingLoopState {
    pub loop_: Mutex<TrainingLoop>,
    pub db_path: Mutex<Option<String>>,
    /// Feedback loop attenuation: (discourse_id, consecutive_apply_count).
    /// Scale = 0.9^count — prevents runaway self-reinforcing steering amplification.
    pub steering_attenuation: Mutex<(String, u32)>,
}

impl TrainingLoopState {
    pub fn new() -> Self {
        Self {
            loop_: Mutex::new(TrainingLoop::new()),
            db_path: Mutex::new(None),
            steering_attenuation: Mutex::new((String::new(), 0)),
        }
    }

    pub fn with_persistence(data_dir: &str) -> Self {
        let db_path = format!("{}/training_candidates.db", data_dir);

        if let Ok(conn) = rusqlite::Connection::open(&db_path) {
            let _ = conn.execute(
                "CREATE TABLE IF NOT EXISTS training_candidates (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    prompt TEXT NOT NULL,
                    response TEXT NOT NULL,
                    da_quality REAL NOT NULL,
                    da_novelty REAL NOT NULL,
                    da_coherence REAL NOT NULL,
                    da_aggregate REAL NOT NULL,
                    steering TEXT,
                    turn_idx INTEGER NOT NULL,
                    discourse_id TEXT NOT NULL,
                    timestamp INTEGER NOT NULL,
                    trained INTEGER DEFAULT 0
                )",
                [],
            );
        }

        let mut loop_ = TrainingLoop::new();
        if let Ok(conn) = rusqlite::Connection::open(&db_path) {
            if let Ok(mut stmt) = conn.prepare(
                "SELECT prompt, response, da_quality, da_novelty, da_coherence, da_aggregate,
                        steering, turn_idx, discourse_id, timestamp, trained
                 FROM training_candidates ORDER BY timestamp DESC LIMIT 1000"
            ) {
                let candidates = stmt.query_map([], |row| {
                    let steering_json: Option<String> = row.get(6)?;
                    let steering = steering_json.and_then(|s| serde_json::from_str(&s).ok());

                    Ok(TrainingCandidate {
                        prompt: row.get(0)?,
                        response: row.get(1)?,
                        da_signal: DaSignalRecord {
                            quality: row.get(2)?,
                            novelty: row.get(3)?,
                            coherence: row.get(4)?,
                            aggregate: row.get(5)?,
                        },
                        steering,
                        turn_idx: row.get(7)?,
                        discourse_id: row.get(8)?,
                        timestamp: row.get(9)?,
                        trained: row.get::<_, i32>(10)? != 0,
                        confidence: 0.0, // backward compat with old DB rows
                        active_concepts: 0,
                        active_dimensions: 0,
                    })
                });

                if let Ok(candidates) = candidates {
                    for candidate in candidates.flatten() {
                        loop_.candidates_mut().push_back(candidate);
                    }
                }
            }
        }

        info!("[Training] Loaded candidates from {}", db_path);

        Self {
            loop_: Mutex::new(loop_),
            db_path: Mutex::new(Some(db_path)),
            steering_attenuation: Mutex::new((String::new(), 0)),
        }
    }

    /// Save a candidate to the database
    pub fn persist_candidate(&self, candidate: &TrainingCandidate) -> Result<(), String> {
        let db_path = self.db_path.lock().map_err(|e| e.to_string())?;
        let db_path = match db_path.as_ref() {
            Some(p) => p,
            None => return Ok(()), // No persistence configured
        };

        let conn = rusqlite::Connection::open(db_path).map_err(|e| e.to_string())?;
        let steering_json = candidate.steering.as_ref().map(|s| serde_json::to_string(s).unwrap_or_default());

        conn.execute(
            "INSERT INTO training_candidates
             (prompt, response, da_quality, da_novelty, da_coherence, da_aggregate,
              steering, turn_idx, discourse_id, timestamp, trained)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![
                candidate.prompt,
                candidate.response,
                candidate.da_signal.quality,
                candidate.da_signal.novelty,
                candidate.da_signal.coherence,
                candidate.da_signal.aggregate,
                steering_json,
                candidate.turn_idx,
                candidate.discourse_id,
                candidate.timestamp,
                if candidate.trained { 1 } else { 0 }
            ],
        ).map_err(|e| e.to_string())?;

        Ok(())
    }
}

impl Default for TrainingLoopState {
    fn default() -> Self {
        Self::new()
    }
}
