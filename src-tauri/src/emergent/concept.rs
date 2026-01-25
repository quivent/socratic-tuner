//! Emergent Concept
//!
//! Concepts emerge from discourse through token co-occurrence patterns.
//! They are not pre-defined - they crystallize from the semantic structure
//! of conversations.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Unique identifier for a concept
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConceptId(pub u64);

impl ConceptId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

impl From<u64> for ConceptId {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

/// A concept that emerged from discourse
///
/// Concepts start as token clusters and grow connections to dimensions
/// through Socratic interaction. They are not defined upfront - they
/// crystallize from patterns in the conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentConcept {
    /// Unique identifier
    pub id: ConceptId,

    /// Core tokens that define this concept
    /// These are the tokens that consistently co-occur to form this semantic unit
    pub core_tokens: Vec<String>,

    /// Weights for each core token (how central is each to the concept)
    pub token_weights: Vec<f32>,

    /// The concept's embedding in dimension space
    /// This vector grows as new dimensions emerge
    pub embedding: Vec<f32>,

    /// How many times this concept has been activated
    pub occurrence_count: u64,

    /// Timestamp of last activation (unix millis)
    pub last_activated: u64,

    /// Concepts that frequently co-occur with this one
    /// Maps concept_id -> co-occurrence strength
    pub co_occurring_concepts: HashMap<u64, f32>,

    /// When this concept first emerged (unix millis)
    pub created_at: u64,

    /// Parent concepts (more general)
    pub parent_concepts: Vec<ConceptId>,

    /// Child concepts (more specific)
    pub child_concepts: Vec<ConceptId>,
}

impl EmergentConcept {
    /// Create a new concept from initial tokens
    pub fn new(id: ConceptId, initial_tokens: Vec<String>) -> Self {
        let token_count = initial_tokens.len();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        Self {
            id,
            core_tokens: initial_tokens,
            token_weights: vec![1.0 / token_count as f32; token_count],
            embedding: Vec::new(), // Starts empty, grows with dimensions
            occurrence_count: 1,
            last_activated: now,
            co_occurring_concepts: HashMap::new(),
            created_at: now,
            parent_concepts: Vec::new(),
            child_concepts: Vec::new(),
        }
    }

    /// Activate this concept (called when detected in discourse)
    pub fn activate(&mut self) {
        self.occurrence_count += 1;
        self.last_activated = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
    }

    /// Record co-occurrence with another concept
    pub fn record_co_occurrence(&mut self, other_id: ConceptId, strength: f32) {
        let entry = self.co_occurring_concepts.entry(other_id.0).or_insert(0.0);
        // Exponential moving average for co-occurrence strength
        *entry = *entry * 0.9 + strength * 0.1;
    }

    /// Add a token to this concept
    pub fn add_token(&mut self, token: String, weight: f32) {
        if !self.core_tokens.contains(&token) {
            self.core_tokens.push(token);
            self.token_weights.push(weight);
            self.normalize_weights();
        }
    }

    /// Normalize token weights to sum to 1
    fn normalize_weights(&mut self) {
        let sum: f32 = self.token_weights.iter().sum();
        if sum > 0.0 {
            for w in &mut self.token_weights {
                *w /= sum;
            }
        }
    }

    /// Extend embedding to accommodate new dimensions
    pub fn extend_embedding(&mut self, new_dimension_count: usize) {
        while self.embedding.len() < new_dimension_count {
            self.embedding.push(0.0);
        }
    }

    /// Update embedding value for a specific dimension
    pub fn update_embedding(&mut self, dimension_index: usize, value: f32) {
        if dimension_index >= self.embedding.len() {
            self.extend_embedding(dimension_index + 1);
        }
        self.embedding[dimension_index] = value;
    }

    /// Get the activation strength for this concept given input tokens
    pub fn activation_strength(&self, input_tokens: &[String]) -> f32 {
        let mut total_weight = 0.0;

        for (token, weight) in self.core_tokens.iter().zip(self.token_weights.iter()) {
            if input_tokens.contains(token) {
                total_weight += weight;
            }
        }

        total_weight
    }

    /// Check if this concept should merge with another based on token overlap
    pub fn should_merge_with(&self, other: &EmergentConcept, threshold: f32) -> bool {
        let mut overlap = 0;
        for token in &self.core_tokens {
            if other.core_tokens.contains(token) {
                overlap += 1;
            }
        }

        let min_len = self.core_tokens.len().min(other.core_tokens.len());
        if min_len == 0 {
            return false;
        }

        (overlap as f32 / min_len as f32) >= threshold
    }

    /// Merge another concept into this one
    pub fn merge(&mut self, other: EmergentConcept) {
        // Add tokens we don't have
        for (token, weight) in other.core_tokens.iter().zip(other.token_weights.iter()) {
            if !self.core_tokens.contains(token) {
                self.core_tokens.push(token.clone());
                self.token_weights.push(*weight * 0.5); // Reduce weight for merged tokens
            }
        }
        self.normalize_weights();

        // Merge co-occurrences
        for (id, strength) in other.co_occurring_concepts {
            let entry = self.co_occurring_concepts.entry(id).or_insert(0.0);
            *entry = (*entry + strength) / 2.0;
        }

        // Update counts
        self.occurrence_count += other.occurrence_count;

        // Record as child
        self.child_concepts.push(other.id);
    }

    /// Calculate similarity to another concept
    pub fn similarity(&self, other: &EmergentConcept) -> f32 {
        if self.embedding.is_empty() || other.embedding.is_empty() {
            return 0.0;
        }

        let len = self.embedding.len().min(other.embedding.len());
        let mut dot_product = 0.0;
        let mut norm_a = 0.0;
        let mut norm_b = 0.0;

        for i in 0..len {
            dot_product += self.embedding[i] * other.embedding[i];
            norm_a += self.embedding[i] * self.embedding[i];
            norm_b += other.embedding[i] * other.embedding[i];
        }

        if norm_a > 0.0 && norm_b > 0.0 {
            dot_product / (norm_a.sqrt() * norm_b.sqrt())
        } else {
            0.0
        }
    }
}

/// Tokenizer for extracting concepts from text
#[derive(Debug, Clone)]
pub struct ConceptTokenizer {
    /// Minimum token length to consider
    min_token_length: usize,
    /// Stop words to filter out
    stop_words: Vec<String>,
}

impl Default for ConceptTokenizer {
    fn default() -> Self {
        Self {
            min_token_length: 2,
            stop_words: vec![
                "the", "a", "an", "is", "are", "was", "were", "be", "been",
                "being", "have", "has", "had", "do", "does", "did", "will",
                "would", "could", "should", "may", "might", "must", "shall",
                "can", "need", "dare", "ought", "used", "to", "of", "in",
                "for", "on", "with", "at", "by", "from", "as", "into", "like",
                "through", "after", "over", "between", "out", "against",
                "during", "without", "before", "under", "around", "among",
                "this", "that", "these", "those", "i", "you", "he", "she",
                "it", "we", "they", "what", "which", "who", "whom", "whose",
                "where", "when", "why", "how", "all", "each", "every", "both",
                "few", "more", "most", "other", "some", "such", "no", "nor",
                "not", "only", "own", "same", "so", "than", "too", "very",
                "just", "and", "but", "or", "if", "then", "else", "because",
            ].into_iter().map(String::from).collect(),
        }
    }
}

impl ConceptTokenizer {
    /// Tokenize text into concept-relevant tokens
    pub fn tokenize(&self, text: &str) -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphanumeric() && c != '\'')
            .filter(|s| {
                s.len() >= self.min_token_length
                    && !self.stop_words.contains(&s.to_string())
            })
            .map(String::from)
            .collect()
    }

    /// Extract n-grams (multi-word concepts)
    pub fn extract_ngrams(&self, tokens: &[String], n: usize) -> Vec<Vec<String>> {
        if tokens.len() < n {
            return vec![];
        }

        tokens.windows(n)
            .map(|window| window.to_vec())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concept_creation() {
        let concept = EmergentConcept::new(
            ConceptId::new(1),
            vec!["quantum".to_string(), "mechanics".to_string()],
        );

        assert_eq!(concept.core_tokens.len(), 2);
        assert_eq!(concept.occurrence_count, 1);
        assert!(concept.embedding.is_empty());
    }

    #[test]
    fn test_concept_activation() {
        let mut concept = EmergentConcept::new(
            ConceptId::new(1),
            vec!["test".to_string()],
        );

        concept.activate();
        assert_eq!(concept.occurrence_count, 2);
    }

    #[test]
    fn test_tokenizer() {
        let tokenizer = ConceptTokenizer::default();
        let tokens = tokenizer.tokenize("Why does quantum mechanics seem counterintuitive?");

        assert!(tokens.contains(&"quantum".to_string()));
        assert!(tokens.contains(&"mechanics".to_string()));
        assert!(tokens.contains(&"counterintuitive".to_string()));
        assert!(!tokens.contains(&"does".to_string())); // stop word
        assert!(!tokens.contains(&"why".to_string())); // stop word
    }

    #[test]
    fn test_activation_strength() {
        let concept = EmergentConcept::new(
            ConceptId::new(1),
            vec!["quantum".to_string(), "mechanics".to_string()],
        );

        let input = vec!["quantum".to_string(), "physics".to_string()];
        let strength = concept.activation_strength(&input);

        assert!(strength > 0.0);
        assert!(strength < 1.0); // Only partial match
    }
}
