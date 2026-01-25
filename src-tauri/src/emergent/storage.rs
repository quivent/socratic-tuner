//! Emergent Model Storage
//!
//! Persistence layer for the Emergent Identity Model.
//! Stores turn history for replay, model state for recovery,
//! and provides incremental backup capabilities.

use crate::emergent::model::{DaSignal, EmergentIdentityModel};
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Record of a single turn in discourse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnRecord {
    /// Turn ID
    pub id: u64,
    /// The prompt text
    pub prompt: String,
    /// DA signal received
    pub da_signal: DaSignal,
    /// Steering vector produced (serialized)
    pub steering: Vec<f32>,
    /// Active concept IDs
    pub active_concepts: Vec<u64>,
    /// Active dimension IDs
    pub active_dimensions: Vec<u64>,
    /// Timestamp (unix millis)
    pub timestamp: u64,
    /// Session identifier (for grouping turns by discourse)
    pub session_id: String,
}

/// Storage backend for the emergent model
pub struct EmergentStorage {
    conn: Connection,
}

impl EmergentStorage {
    /// Open or create storage at path
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path)?;
        let storage = Self { conn };
        storage.init_schema()?;
        Ok(storage)
    }

    /// Open in-memory storage (for testing)
    pub fn open_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let storage = Self { conn };
        storage.init_schema()?;
        Ok(storage)
    }

    /// Initialize database schema
    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            -- Turn history for replay
            CREATE TABLE IF NOT EXISTS turns (
                id INTEGER PRIMARY KEY,
                prompt TEXT NOT NULL,
                da_quality REAL NOT NULL,
                da_novelty REAL NOT NULL,
                da_coherence REAL NOT NULL,
                steering BLOB NOT NULL,
                active_concepts TEXT NOT NULL,
                active_dimensions TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                session_id TEXT NOT NULL
            );

            -- Concept snapshots
            CREATE TABLE IF NOT EXISTS concepts (
                id INTEGER PRIMARY KEY,
                data BLOB NOT NULL,
                updated_at INTEGER NOT NULL
            );

            -- Dimension snapshots
            CREATE TABLE IF NOT EXISTS dimensions (
                id INTEGER PRIMARY KEY,
                data BLOB NOT NULL,
                updated_at INTEGER NOT NULL
            );

            -- Connection weights
            CREATE TABLE IF NOT EXISTS connections (
                concept_id INTEGER NOT NULL,
                dimension_id INTEGER NOT NULL,
                weight REAL NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (concept_id, dimension_id)
            );

            -- Dimension interactions
            CREATE TABLE IF NOT EXISTS interactions (
                dim_a INTEGER NOT NULL,
                dim_b INTEGER NOT NULL,
                strength REAL NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (dim_a, dim_b)
            );

            -- Model metadata
            CREATE TABLE IF NOT EXISTS metadata (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            -- Indexes for efficient queries
            CREATE INDEX IF NOT EXISTS idx_turns_session ON turns(session_id);
            CREATE INDEX IF NOT EXISTS idx_turns_timestamp ON turns(timestamp);
            "#,
        )?;

        Ok(())
    }

    /// Save a turn record
    pub fn save_turn(&self, turn: &TurnRecord) -> Result<()> {
        let steering_bytes = bincode::serialize(&turn.steering).unwrap_or_default();
        let concepts_json = serde_json::to_string(&turn.active_concepts).unwrap_or_default();
        let dimensions_json = serde_json::to_string(&turn.active_dimensions).unwrap_or_default();

        self.conn.execute(
            r#"
            INSERT OR REPLACE INTO turns
            (id, prompt, da_quality, da_novelty, da_coherence, steering,
             active_concepts, active_dimensions, timestamp, session_id)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            "#,
            params![
                turn.id,
                turn.prompt,
                turn.da_signal.quality,
                turn.da_signal.novelty,
                turn.da_signal.coherence,
                steering_bytes,
                concepts_json,
                dimensions_json,
                turn.timestamp,
                turn.session_id,
            ],
        )?;

        Ok(())
    }

    /// Load all turns (for replay)
    pub fn load_turns(&self) -> Result<Vec<TurnRecord>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, prompt, da_quality, da_novelty, da_coherence,
                   steering, active_concepts, active_dimensions, timestamp, session_id
            FROM turns
            ORDER BY timestamp ASC
            "#,
        )?;

        let turns = stmt
            .query_map([], |row| {
                let steering_bytes: Vec<u8> = row.get(5)?;
                let concepts_json: String = row.get(6)?;
                let dimensions_json: String = row.get(7)?;

                Ok(TurnRecord {
                    id: row.get(0)?,
                    prompt: row.get(1)?,
                    da_signal: DaSignal::new(row.get(2)?, row.get(3)?, row.get(4)?),
                    steering: bincode::deserialize(&steering_bytes).unwrap_or_default(),
                    active_concepts: serde_json::from_str(&concepts_json).unwrap_or_default(),
                    active_dimensions: serde_json::from_str(&dimensions_json).unwrap_or_default(),
                    timestamp: row.get(8)?,
                    session_id: row.get(9)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(turns)
    }

    /// Load turns for a specific session
    pub fn load_session_turns(&self, session_id: &str) -> Result<Vec<TurnRecord>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, prompt, da_quality, da_novelty, da_coherence,
                   steering, active_concepts, active_dimensions, timestamp, session_id
            FROM turns
            WHERE session_id = ?1
            ORDER BY timestamp ASC
            "#,
        )?;

        let turns = stmt
            .query_map([session_id], |row| {
                let steering_bytes: Vec<u8> = row.get(5)?;
                let concepts_json: String = row.get(6)?;
                let dimensions_json: String = row.get(7)?;

                Ok(TurnRecord {
                    id: row.get(0)?,
                    prompt: row.get(1)?,
                    da_signal: DaSignal::new(row.get(2)?, row.get(3)?, row.get(4)?),
                    steering: bincode::deserialize(&steering_bytes).unwrap_or_default(),
                    active_concepts: serde_json::from_str(&concepts_json).unwrap_or_default(),
                    active_dimensions: serde_json::from_str(&dimensions_json).unwrap_or_default(),
                    timestamp: row.get(8)?,
                    session_id: row.get(9)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(turns)
    }

    /// Save full model state
    pub fn save_model(&self, model: &EmergentIdentityModel) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;

        // Save concepts
        for (id, concept) in &model.concepts {
            let data = bincode::serialize(concept).unwrap_or_default();
            tx.execute(
                "INSERT OR REPLACE INTO concepts (id, data, updated_at) VALUES (?1, ?2, ?3)",
                params![id, data, chrono_now()],
            )?;
        }

        // Save dimensions
        for (id, dimension) in &model.dimensions {
            let data = bincode::serialize(dimension).unwrap_or_default();
            tx.execute(
                "INSERT OR REPLACE INTO dimensions (id, data, updated_at) VALUES (?1, ?2, ?3)",
                params![id, data, chrono_now()],
            )?;
        }

        // Save connections
        for ((c_id, d_id), weight) in &model.connections {
            tx.execute(
                r#"
                INSERT OR REPLACE INTO connections
                (concept_id, dimension_id, weight, updated_at)
                VALUES (?1, ?2, ?3, ?4)
                "#,
                params![c_id, d_id, weight, chrono_now()],
            )?;
        }

        // Save interactions
        for ((d_a, d_b), strength) in &model.interactions {
            tx.execute(
                r#"
                INSERT OR REPLACE INTO interactions
                (dim_a, dim_b, strength, updated_at)
                VALUES (?1, ?2, ?3, ?4)
                "#,
                params![d_a, d_b, strength, chrono_now()],
            )?;
        }

        // Save metadata
        tx.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('next_concept_id', ?1)",
            params![model.next_concept_id.to_string()],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('next_dimension_id', ?1)",
            params![model.next_dimension_id.to_string()],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('turn_count', ?1)",
            params![model.turn_count.to_string()],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('learning_rate', ?1)",
            params![model.learning_rate.to_string()],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('exploration_rate', ?1)",
            params![model.exploration_rate.to_string()],
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('steering_size', ?1)",
            params![model.steering_size.to_string()],
        )?;

        tx.commit()?;
        Ok(())
    }

    /// Load model state
    pub fn load_model(&self) -> Result<EmergentIdentityModel> {
        // Load metadata
        let steering_size: usize = self
            .get_metadata("steering_size")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(64);

        let mut model = EmergentIdentityModel::new(steering_size);

        model.next_concept_id = self
            .get_metadata("next_concept_id")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        model.next_dimension_id = self
            .get_metadata("next_dimension_id")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);

        model.turn_count = self
            .get_metadata("turn_count")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        model.learning_rate = self
            .get_metadata("learning_rate")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.01);

        model.exploration_rate = self
            .get_metadata("exploration_rate")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.1);

        // Load concepts
        let mut stmt = self.conn.prepare("SELECT id, data FROM concepts")?;
        let concepts: Vec<_> = stmt
            .query_map([], |row| {
                let id: u64 = row.get(0)?;
                let data: Vec<u8> = row.get(1)?;
                Ok((id, data))
            })?
            .filter_map(|r| r.ok())
            .collect();

        for (id, data) in concepts {
            if let Ok(concept) = bincode::deserialize(&data) {
                model.concepts.insert(id, concept);
            }
        }

        // Load dimensions
        let mut stmt = self.conn.prepare("SELECT id, data FROM dimensions")?;
        let dimensions: Vec<_> = stmt
            .query_map([], |row| {
                let id: u64 = row.get(0)?;
                let data: Vec<u8> = row.get(1)?;
                Ok((id, data))
            })?
            .filter_map(|r| r.ok())
            .collect();

        for (id, data) in dimensions {
            if let Ok(dimension) = bincode::deserialize(&data) {
                model.dimensions.insert(id, dimension);
            }
        }

        // Load connections
        let mut stmt = self
            .conn
            .prepare("SELECT concept_id, dimension_id, weight FROM connections")?;
        let connections: Vec<_> = stmt
            .query_map([], |row| {
                let c_id: u64 = row.get(0)?;
                let d_id: u64 = row.get(1)?;
                let weight: f32 = row.get(2)?;
                Ok(((c_id, d_id), weight))
            })?
            .filter_map(|r| r.ok())
            .collect();

        for ((c_id, d_id), weight) in connections {
            model.connections.insert((c_id, d_id), weight);
        }

        // Load interactions
        let mut stmt = self
            .conn
            .prepare("SELECT dim_a, dim_b, strength FROM interactions")?;
        let interactions: Vec<_> = stmt
            .query_map([], |row| {
                let d_a: u64 = row.get(0)?;
                let d_b: u64 = row.get(1)?;
                let strength: f32 = row.get(2)?;
                Ok(((d_a, d_b), strength))
            })?
            .filter_map(|r| r.ok())
            .collect();

        for ((d_a, d_b), strength) in interactions {
            model.interactions.insert((d_a, d_b), strength);
        }

        // Initialize transient fields
        model.init_transients();

        Ok(model)
    }

    /// Get metadata value
    fn get_metadata(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM metadata WHERE key = ?1")?;

        let result = stmt.query_row([key], |row| row.get(0)).ok();

        Ok(result)
    }

    /// Replay all turns through a fresh model
    pub fn replay_all(&self) -> Result<EmergentIdentityModel> {
        let steering_size: usize = self
            .get_metadata("steering_size")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(64);

        let mut model = EmergentIdentityModel::new(steering_size);
        let turns = self.load_turns()?;

        for turn in turns {
            model.process_turn(&turn.prompt, turn.da_signal);
        }

        Ok(model)
    }

    /// Get turn count
    pub fn turn_count(&self) -> Result<u64> {
        let count: u64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM turns", [], |row| row.get(0))?;
        Ok(count)
    }

    /// Get session IDs
    pub fn list_sessions(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT session_id FROM turns ORDER BY MIN(timestamp)")?;

        let sessions = stmt
            .query_map([], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .collect();

        Ok(sessions)
    }

    /// Delete turns older than timestamp
    pub fn cleanup_old_turns(&self, before_timestamp: u64) -> Result<usize> {
        let deleted = self.conn.execute(
            "DELETE FROM turns WHERE timestamp < ?1",
            params![before_timestamp],
        )?;
        Ok(deleted)
    }
}

/// Get current timestamp in milliseconds
fn chrono_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_creation() {
        let storage = EmergentStorage::open_memory().unwrap();
        assert_eq!(storage.turn_count().unwrap(), 0);
    }

    #[test]
    fn test_turn_save_load() {
        let storage = EmergentStorage::open_memory().unwrap();

        let turn = TurnRecord {
            id: 1,
            prompt: "Why does entropy increase?".to_string(),
            da_signal: DaSignal::new(0.8, 0.7, 0.9),
            steering: vec![0.1, 0.2, 0.3],
            active_concepts: vec![1, 2, 3],
            active_dimensions: vec![1, 2],
            timestamp: chrono_now(),
            session_id: "test_session".to_string(),
        };

        storage.save_turn(&turn).unwrap();

        let loaded = storage.load_turns().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].prompt, "Why does entropy increase?");
    }

    #[test]
    fn test_model_save_load() {
        let storage = EmergentStorage::open_memory().unwrap();

        let mut model = EmergentIdentityModel::new(64);
        model.process_turn("Test prompt", DaSignal::new(0.8, 0.7, 0.9));
        model.process_turn("Another prompt", DaSignal::new(0.9, 0.8, 0.85));

        storage.save_model(&model).unwrap();

        let loaded = storage.load_model().unwrap();
        assert_eq!(loaded.turn_count, model.turn_count);
        assert_eq!(loaded.concepts.len(), model.concepts.len());
    }

    #[test]
    fn test_replay() {
        let storage = EmergentStorage::open_memory().unwrap();

        // Save some turns
        for i in 0..5 {
            let turn = TurnRecord {
                id: i,
                prompt: format!("Prompt {}", i),
                da_signal: DaSignal::new(0.8, 0.7, 0.9),
                steering: vec![0.1; 64],
                active_concepts: vec![],
                active_dimensions: vec![],
                timestamp: chrono_now() + i,
                session_id: "test".to_string(),
            };
            storage.save_turn(&turn).unwrap();
        }

        let model = storage.replay_all().unwrap();
        assert_eq!(model.turn_count, 5);
    }
}
