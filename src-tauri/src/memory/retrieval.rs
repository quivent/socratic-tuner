//! Memory Retrieval for Context Injection
//!
//! Retrieves relevant memories for new prompts and formats them as context.

use super::{EmbeddingClient, EpisodicMemory, RetrievedTurn};
use crate::db::Database;
use std::sync::Arc;

/// Memory retriever that combines embedding and episodic memory
pub struct MemoryRetriever {
    memory: EpisodicMemory,
    embedding_client: EmbeddingClient,
}

impl MemoryRetriever {
    /// Create a new memory retriever
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            memory: EpisodicMemory::new(db),
            embedding_client: EmbeddingClient::new(),
        }
    }

    /// Retrieve relevant context for a new prompt
    ///
    /// Returns top_k most similar turns with quality >= 0.5
    pub async fn retrieve_context(
        &self,
        prompt: &str,
        top_k: usize,
    ) -> Result<Vec<RetrievedTurn>, String> {
        // Get embedding for prompt from MLX server
        let embedding = self
            .embedding_client
            .get_semantic_embedding(prompt)
            .await?;

        // Search episodic memory for similar turns
        let turns = self.memory.retrieve_similar(&embedding, top_k, 0.5)?;

        Ok(turns)
    }

    /// Retrieve context with custom quality threshold
    pub async fn retrieve_context_with_quality(
        &self,
        prompt: &str,
        top_k: usize,
        min_quality: f64,
    ) -> Result<Vec<RetrievedTurn>, String> {
        let embedding = self
            .embedding_client
            .get_semantic_embedding(prompt)
            .await?;

        let turns = self.memory.retrieve_similar(&embedding, top_k, min_quality)?;

        Ok(turns)
    }

    /// Format retrieved turns as context prefix for prompt
    ///
    /// Creates a compact context string with key information from retrieved memories.
    pub fn format_context(turns: &[RetrievedTurn]) -> String {
        if turns.is_empty() {
            return String::new();
        }

        let mut context = String::from("Relevant context from previous sessions:\n\n");

        for (i, turn) in turns.iter().enumerate() {
            // Format: Memory N (similarity: X.XX, quality: Y.YY): [first 200 chars]
            let response_preview: String = turn.response.chars().take(200).collect();
            let continuation = if turn.response.len() > 200 {
                "..."
            } else {
                ""
            };

            context.push_str(&format!(
                "Memory {} (similarity: {:.2}, quality: {:.2}):\n{}{}\n\n",
                i + 1,
                turn.similarity,
                turn.quality_score,
                response_preview,
                continuation
            ));
        }

        context.push_str("---\n\n");
        context
    }

    /// Format context with full responses (no truncation)
    pub fn format_context_full(turns: &[RetrievedTurn]) -> String {
        if turns.is_empty() {
            return String::new();
        }

        let mut context = String::from("Relevant context from previous sessions:\n\n");

        for (i, turn) in turns.iter().enumerate() {
            context.push_str(&format!(
                "Memory {} (similarity: {:.2}, quality: {:.2}):\nPrompt: {}\nResponse: {}\n\n",
                i + 1, turn.similarity, turn.quality_score, turn.prompt, turn.response
            ));
        }

        context.push_str("---\n\n");
        context
    }

    /// Check if embedding server is available
    pub async fn check_server(&self) -> bool {
        self.embedding_client.check_availability().await
    }

    /// Get access to episodic memory (for direct operations)
    pub fn episodic_memory(&self) -> &EpisodicMemory {
        &self.memory
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::TurnSignals;

    #[test]
    fn test_format_context() {
        let turns = vec![
            RetrievedTurn {
                turn_id: "turn1".to_string(),
                discourse_id: "disc1".to_string(),
                turn_idx: 1,
                prompt: "Test prompt".to_string(),
                response: "This is a test response".to_string(),
                signals: TurnSignals {
                    turn_idx: 1,
                    gaba_mean: 0.2,
                    dopamine_peak: 0.8,
                    ne_mean: 0.7,
                    ach_peak: 0.5,
                    glutamate_mean: 0.6,
                    serotonin_score: 0.5,
                    consolidation_weight: 0.0,
                },
                quality_score: 0.75,
                similarity: 0.85,
                delta: 0.00001,
            },
        ];

        let context = MemoryRetriever::format_context(&turns);

        assert!(context.contains("Memory 1"));
        assert!(context.contains("similarity: 0.85"));
        assert!(context.contains("quality: 0.75"));
        assert!(context.contains("This is a test response"));
    }

    #[test]
    fn test_format_context_truncation() {
        let long_response = "a".repeat(300);
        let turns = vec![RetrievedTurn {
            turn_id: "turn1".to_string(),
            discourse_id: "disc1".to_string(),
            turn_idx: 1,
            prompt: "Test".to_string(),
            response: long_response.clone(),
            signals: TurnSignals {
                turn_idx: 1,
                gaba_mean: 0.2,
                dopamine_peak: 0.8,
                ne_mean: 0.7,
                ach_peak: 0.5,
                glutamate_mean: 0.6,
                serotonin_score: 0.5,
                consolidation_weight: 0.0,
            },
            quality_score: 0.75,
            similarity: 0.85,
            delta: 0.00001,
        }];

        let context = MemoryRetriever::format_context(&turns);

        // Should be truncated to 200 chars
        assert!(context.contains("..."));
        assert!(!context.contains(&long_response));
    }
}
