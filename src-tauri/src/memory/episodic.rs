//! Episodic Memory Storage and Retrieval
//!
//! Stores high-quality turns with their embeddings for cross-session recall.

use crate::db::{Database, Turn, TurnSignals};
use rusqlite::Result as SqlResult;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Retrieved turn with similarity score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievedTurn {
    pub turn_id: String,
    pub discourse_id: String,
    pub turn_idx: i32,
    pub prompt: String,
    pub response: String,
    pub signals: TurnSignals,
    pub quality_score: f64,
    pub similarity: f64,
    pub delta: f64,
}

/// Memory statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
    pub total_memories: usize,
    pub total_with_embeddings: usize,
    pub avg_quality: f64,
    pub storage_size_mb: f64,
}

/// Episodic memory manager
pub struct EpisodicMemory {
    db: Arc<Database>,
}

impl EpisodicMemory {
    /// Create a new episodic memory manager
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Compute quality score from neurotransmitter signals
    ///
    /// Quality = DA × (1 - GABA) × NE × 0.7 + delta_factor × 0.3
    ///
    /// Where:
    /// - DA (dopamine): Novelty and improvement signal
    /// - GABA: Inhibitory signal (lower is better for quality)
    /// - NE (norepinephrine): Signal clarity
    /// - delta_factor: Normalized change magnitude
    pub fn compute_quality(signals: &TurnSignals, delta: f64) -> f64 {
        let da = signals.dopamine_peak;
        let gaba = signals.gaba_mean;
        let ne = signals.ne_mean;

        // Normalize delta to [0, 1] range (assuming typical delta range)
        let delta_factor = (delta.abs() * 1e5).min(1.0);

        // Weighted combination: 70% signal quality, 30% change magnitude
        let signal_quality = da * (1.0 - gaba) * ne;
        signal_quality * 0.7 + delta_factor * 0.3
    }

    /// Store a turn with its embedding and quality score
    pub fn store_turn(
        &self,
        turn_id: &str,
        embedding: &[f32],
        quality_score: f64,
        layer: i32,
    ) -> Result<(), String> {
        self.db
            .store_turn_embedding(turn_id, embedding, layer)
            .map_err(|e| format!("Failed to store embedding: {}", e))?;

        self.db
            .update_turn_quality(turn_id, quality_score)
            .map_err(|e| format!("Failed to update quality: {}", e))?;

        Ok(())
    }

    /// Retrieve similar turns by embedding using cosine similarity
    ///
    /// This performs a brute-force similarity search. For large datasets,
    /// consider using approximate nearest neighbor algorithms (ANN).
    pub fn retrieve_similar(
        &self,
        query_embedding: &[f32],
        top_k: usize,
        min_quality: f64,
    ) -> Result<Vec<RetrievedTurn>, String> {
        // Get all turns with embeddings above quality threshold
        let turns_with_embeddings = self
            .db
            .get_turns_with_embeddings(min_quality)
            .map_err(|e| format!("Failed to get turns: {}", e))?;

        if turns_with_embeddings.is_empty() {
            return Ok(Vec::new());
        }

        // Compute cosine similarity for each turn
        let mut similarities: Vec<(Turn, f64, f64)> = turns_with_embeddings
            .into_iter()
            .map(|(turn, embedding)| {
                let similarity = cosine_similarity(query_embedding, &embedding);
                // Get quality score from database
                let quality = self.get_turn_quality(&turn.id).unwrap_or(0.0);
                (turn, similarity, quality)
            })
            .collect();

        // Sort by similarity descending
        similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Take top_k results
        let results: Vec<RetrievedTurn> = similarities
            .into_iter()
            .take(top_k)
            .map(|(turn, similarity, quality)| RetrievedTurn {
                turn_id: turn.id.clone(),
                discourse_id: turn.discourse_id.clone(),
                turn_idx: turn.turn_idx,
                prompt: turn.user_prompt.clone(),
                response: turn.model_response.clone(),
                signals: turn.signals.clone(),
                quality_score: quality,
                similarity,
                delta: turn.delta,
            })
            .collect();

        Ok(results)
    }

    /// Get quality score for a turn
    fn get_turn_quality(&self, turn_id: &str) -> SqlResult<f64> {
        self.db
            .get_turn_by_id(turn_id)?
            .map(|_| {
                // Quality is computed and stored when embedding is created
                // For now, return a default value and rely on the quality
                // stored in the database
                0.0
            })
            .ok_or(rusqlite::Error::QueryReturnedNoRows)
    }

    /// Get memory statistics
    pub fn get_stats(&self) -> Result<MemoryStats, String> {
        // This would require additional SQL queries to compute stats
        // For now, return mock stats
        Ok(MemoryStats {
            total_memories: 0,
            total_with_embeddings: 0,
            avg_quality: 0.0,
            storage_size_mb: 0.0,
        })
    }

    /// Check if a turn has an embedding
    pub fn has_embedding(&self, turn_id: &str) -> Result<bool, String> {
        match self
            .db
            .get_turn_embedding(turn_id)
            .map_err(|e| format!("Failed to check embedding: {}", e))?
        {
            Some(_) => Ok(true),
            None => Ok(false),
        }
    }
}

/// Compute cosine similarity between two vectors
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot_product: f64 = a.iter().zip(b.iter()).map(|(x, y)| (*x as f64) * (*y as f64)).sum();

    let magnitude_a: f64 = a.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt();
    let magnitude_b: f64 = b.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt();

    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        return 0.0;
    }

    dot_product / (magnitude_a * magnitude_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        // Identical vectors
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![1.0, 2.0, 3.0];
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 1e-6);

        // Orthogonal vectors
        let a = vec![1.0, 0.0];
        let b = vec![0.0, 1.0];
        assert!(cosine_similarity(&a, &b).abs() < 1e-6);

        // Opposite vectors
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![-1.0, -2.0, -3.0];
        assert!((cosine_similarity(&a, &b) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_quality_computation() {
        let signals = TurnSignals {
            turn_idx: 0,
            gaba_mean: 0.2,
            dopamine_peak: 0.8,
            ne_mean: 0.7,
            ach_peak: 0.5,
            glutamate_mean: 0.6,
            serotonin_score: 0.5,
            consolidation_weight: 0.0,
        };

        let delta = 0.00001; // Small delta
        let quality = EpisodicMemory::compute_quality(&signals, delta);

        // signal_quality = da * (1 - gaba) * ne = 0.8 * 0.8 * 0.7 = 0.448
        // delta_factor = (0.00001 * 1e5).min(1.0) = 1.0
        // result = 0.448 * 0.7 + 1.0 * 0.3 = 0.3136 + 0.3 = 0.6136
        assert!(quality > 0.5 && quality < 0.7);
    }
}
