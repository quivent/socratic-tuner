//! Emergent Identity Model
//!
//! The core model that maps prompts to steering vectors.
//! Concepts and dimensions emerge from Socratic discourse.
//! No pre-defined structure - everything crystallizes from interaction.

use crate::emergent::concept::{ConceptId, ConceptTokenizer, EmergentConcept};
use crate::emergent::dimension::{DimensionEmergence, DimensionId, EmergentDimension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// DA (Dopamine-Analog) signal from response quality
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DaSignal {
    /// Quality rating (0.0 = terrible, 1.0 = excellent)
    pub quality: f32,
    /// Novelty rating (0.0 = redundant, 1.0 = novel insight)
    pub novelty: f32,
    /// Coherence rating (0.0 = incoherent, 1.0 = perfectly coherent)
    pub coherence: f32,
}

impl DaSignal {
    /// Create a new DA signal
    pub fn new(quality: f32, novelty: f32, coherence: f32) -> Self {
        Self {
            quality: quality.clamp(0.0, 1.0),
            novelty: novelty.clamp(0.0, 1.0),
            coherence: coherence.clamp(0.0, 1.0),
        }
    }

    /// Aggregate DA signal into a single value
    pub fn aggregate(&self) -> f32 {
        // Weighted combination
        self.quality * 0.5 + self.novelty * 0.3 + self.coherence * 0.2
    }

    /// Create from simple thumbs up/down
    pub fn from_binary(positive: bool) -> Self {
        if positive {
            Self::new(0.8, 0.6, 0.8)
        } else {
            Self::new(0.2, 0.4, 0.2)
        }
    }

    /// Create from 1-5 rating
    pub fn from_rating(rating: u8) -> Self {
        let normalized = (rating.clamp(1, 5) as f32 - 1.0) / 4.0;
        Self::new(normalized, normalized * 0.8, normalized)
    }
}

/// Steering vector for the base model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteeringVector {
    /// The actual steering values
    pub values: Vec<f32>,
    /// Confidence in this steering (from dimension confidences)
    pub confidence: f32,
    /// Which concepts contributed
    pub active_concepts: Vec<ConceptId>,
    /// Which dimensions contributed
    pub active_dimensions: Vec<DimensionId>,
}

impl SteeringVector {
    /// Create empty steering vector
    pub fn empty(size: usize) -> Self {
        Self {
            values: vec![0.0; size],
            confidence: 0.0,
            active_concepts: Vec::new(),
            active_dimensions: Vec::new(),
        }
    }

    /// Add contribution from a dimension
    pub fn add_dimension(
        &mut self,
        dimension: &EmergentDimension,
        weight: f32,
    ) {
        for (i, d) in dimension.direction.iter().enumerate() {
            if i < self.values.len() {
                self.values[i] += d * weight * dimension.confidence;
            }
        }
        self.active_dimensions.push(dimension.id);
        self.confidence = (self.confidence + dimension.confidence * weight) / 2.0;
    }

    /// Get the residual after projecting out known dimensions
    pub fn residual(&self, dimensions: &[&EmergentDimension]) -> Vec<f32> {
        let mut residual = self.values.clone();

        for dim in dimensions {
            // Project out this dimension
            let dot: f32 = residual
                .iter()
                .zip(dim.direction.iter())
                .map(|(a, b)| a * b)
                .sum();

            for (r, d) in residual.iter_mut().zip(dim.direction.iter()) {
                *r -= dot * d;
            }
        }

        residual
    }
}

/// The Emergent Identity Model
///
/// Starts from nothing. Concepts and dimensions emerge from Socratic
/// discourse. The atom of learning is a single turn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentIdentityModel {
    /// Emerged concepts
    pub concepts: HashMap<u64, EmergentConcept>,
    /// Next concept ID to assign
    pub next_concept_id: u64,

    /// Emerged dimensions
    pub dimensions: HashMap<u64, EmergentDimension>,
    /// Next dimension ID to assign
    pub next_dimension_id: u64,

    /// Concept -> Dimension connections (sparse)
    /// Key: (concept_id, dimension_id), Value: connection weight
    pub connections: HashMap<(u64, u64), f32>,

    /// Dimension -> Dimension interactions
    /// Key: (dim_a, dim_b), Value: interaction strength
    pub interactions: HashMap<(u64, u64), f32>,

    /// Learning rate for weight updates
    pub learning_rate: f32,

    /// Exploration rate (how much to try new directions)
    pub exploration_rate: f32,

    /// Total turns processed
    pub turn_count: u64,

    /// Steering vector size (base model specific)
    pub steering_size: usize,

    #[serde(skip)]
    tokenizer: ConceptTokenizer,

    #[serde(skip)]
    emergence: DimensionEmergence,
}

impl EmergentIdentityModel {
    /// Create a new empty model
    pub fn new(steering_size: usize) -> Self {
        Self {
            concepts: HashMap::new(),
            next_concept_id: 1,
            dimensions: HashMap::new(),
            next_dimension_id: 1,
            connections: HashMap::new(),
            interactions: HashMap::new(),
            learning_rate: 0.01,
            exploration_rate: 0.1,
            turn_count: 0,
            steering_size,
            tokenizer: ConceptTokenizer::default(),
            emergence: DimensionEmergence::new(steering_size),
        }
    }

    /// Forward pass: prompt -> steering vector
    pub fn forward(&self, prompt: &str) -> SteeringVector {
        let mut steering = SteeringVector::empty(self.steering_size);

        // Step 1: Tokenize prompt
        let tokens = self.tokenizer.tokenize(prompt);
        if tokens.is_empty() {
            return steering;
        }

        // Step 2: Find activated concepts
        let mut activated_concepts: Vec<(ConceptId, f32)> = Vec::new();
        for concept in self.concepts.values() {
            let strength = concept.activation_strength(&tokens);
            if strength > 0.1 {
                activated_concepts.push((concept.id, strength));
                steering.active_concepts.push(concept.id);
            }
        }

        if activated_concepts.is_empty() {
            // No known concepts - pure exploration
            steering.confidence = 0.0;
            return steering;
        }

        // Step 3: Compute dimension activations via connections
        let mut dimension_activations: HashMap<u64, f32> = HashMap::new();

        for (concept_id, concept_strength) in &activated_concepts {
            for (&(c_id, d_id), &weight) in &self.connections {
                if c_id == concept_id.0 {
                    let entry = dimension_activations.entry(d_id).or_insert(0.0);
                    *entry += concept_strength * weight;
                }
            }
        }

        // Step 4: Apply dimension interactions (second-order)
        let mut interaction_adjustments: HashMap<u64, f32> = HashMap::new();
        for (&(d_a, d_b), &strength) in &self.interactions {
            if let (Some(&act_a), Some(&act_b)) = (
                dimension_activations.get(&d_a),
                dimension_activations.get(&d_b),
            ) {
                // If both dimensions are active, apply interaction
                let adjustment = strength * act_a * act_b;
                *interaction_adjustments.entry(d_a).or_insert(0.0) += adjustment;
                *interaction_adjustments.entry(d_b).or_insert(0.0) += adjustment;
            }
        }

        for (d_id, adjustment) in interaction_adjustments {
            if let Some(act) = dimension_activations.get_mut(&d_id) {
                *act += adjustment;
            }
        }

        // Step 5: Compute steering vector from dimension activations
        for (&d_id, &activation) in &dimension_activations {
            if let Some(dimension) = self.dimensions.get(&d_id) {
                steering.add_dimension(dimension, activation);
            }
        }

        // Normalize steering
        let norm: f32 = steering.values.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for v in &mut steering.values {
                *v /= norm;
            }
        }

        steering
    }

    /// Backward pass: update based on DA signal
    pub fn backward(&mut self, prompt: &str, steering: &SteeringVector, da: DaSignal) {
        let da_value = da.aggregate();

        // Step 1: Update dimensions that were active
        for dim_id in &steering.active_dimensions {
            if let Some(dimension) = self.dimensions.get_mut(&dim_id.0) {
                dimension.update(da_value, self.learning_rate);

                // Record which concepts activated this dimension
                for concept_id in &steering.active_concepts {
                    dimension.record_concept_activation(concept_id.0, da_value);
                }
            }
        }

        // Step 2: Update connections
        for concept_id in &steering.active_concepts {
            for dim_id in &steering.active_dimensions {
                let key = (concept_id.0, dim_id.0);
                let entry = self.connections.entry(key).or_insert(0.0);

                // Reinforce or weaken connection based on DA
                if da_value > 0.5 {
                    *entry += self.learning_rate * (da_value - 0.5);
                } else {
                    *entry -= self.learning_rate * (0.5 - da_value);
                }

                // Clamp connection weights
                *entry = entry.clamp(-2.0, 2.0);
            }
        }

        // Step 3: Update dimension interactions
        for i in 0..steering.active_dimensions.len() {
            for j in (i + 1)..steering.active_dimensions.len() {
                let d_a = steering.active_dimensions[i].0;
                let d_b = steering.active_dimensions[j].0;
                let key = if d_a < d_b { (d_a, d_b) } else { (d_b, d_a) };

                let entry = self.interactions.entry(key).or_insert(0.0);

                // If both dimensions together produce good DA, strengthen interaction
                if da_value > 0.5 {
                    *entry += self.learning_rate * 0.1 * (da_value - 0.5);
                }
            }
        }

        // Step 4: Check for concept emergence
        let tokens = self.tokenizer.tokenize(prompt);
        self.maybe_create_concept(&tokens);

        // Step 5: Check for dimension emergence
        let existing_dims: Vec<&EmergentDimension> = self.dimensions.values().collect();
        let residual = steering.residual(&existing_dims);

        if self.emergence.should_emerge(&residual, existing_dims.iter().copied()) && da_value > 0.6 {
            self.create_dimension(residual);
        }

        // Step 6: Activate concepts
        for concept in self.concepts.values_mut() {
            if concept.activation_strength(&tokens) > 0.1 {
                concept.activate();
            }
        }

        self.turn_count += 1;
    }

    /// Maybe create a new concept from tokens
    fn maybe_create_concept(&mut self, tokens: &[String]) {
        // Look for token patterns not covered by existing concepts
        let bigrams = self.tokenizer.extract_ngrams(tokens, 2);

        for bigram in bigrams {
            // Check if any existing concept covers this bigram
            let mut covered = false;
            for concept in self.concepts.values() {
                if concept.activation_strength(&bigram) > 0.5 {
                    covered = true;
                    break;
                }
            }

            if !covered {
                // Create new concept
                let concept_id = ConceptId::new(self.next_concept_id);
                self.next_concept_id += 1;

                let concept = EmergentConcept::new(concept_id, bigram.clone());
                self.concepts.insert(concept_id.0, concept);
            }
        }
    }

    /// Create a new dimension from residual
    fn create_dimension(&mut self, residual: Vec<f32>) {
        let dim_id = DimensionId::new(self.next_dimension_id);
        self.next_dimension_id += 1;

        let dimension = self.emergence.create_from_residual(dim_id, residual);
        self.dimensions.insert(dim_id.0, dimension);
    }

    /// Process a single turn (the atomic unit of learning)
    pub fn process_turn(&mut self, prompt: &str, da: DaSignal) -> SteeringVector {
        let steering = self.forward(prompt);
        self.backward(prompt, &steering, da);
        steering
    }

    /// Get current model statistics
    pub fn stats(&self) -> ModelStats {
        ModelStats {
            concept_count: self.concepts.len(),
            dimension_count: self.dimensions.len(),
            connection_count: self.connections.len(),
            interaction_count: self.interactions.len(),
            turn_count: self.turn_count,
            steering_size: self.steering_size,
        }
    }

    /// Prune low-utility dimensions
    pub fn prune_dimensions(&mut self) {
        let to_remove: Vec<u64> = self
            .dimensions
            .iter()
            .filter(|(_, d)| d.is_low_utility())
            .map(|(&id, _)| id)
            .collect();

        for id in to_remove {
            self.dimensions.remove(&id);

            // Remove associated connections
            self.connections.retain(|&(_, d_id), _| d_id != id);

            // Remove associated interactions
            self.interactions.retain(|&(d_a, d_b), _| d_a != id && d_b != id);
        }
    }

    /// Orthogonalize dimensions to reduce redundancy
    pub fn orthogonalize(&mut self) {
        let dim_ids: Vec<u64> = self.dimensions.keys().copied().collect();

        for i in 0..dim_ids.len() {
            for j in 0..i {
                let id_i = dim_ids[i];
                let id_j = dim_ids[j];

                // Get copies to avoid borrow issues
                let dim_j_direction = if let Some(d) = self.dimensions.get(&id_j) {
                    d.direction.clone()
                } else {
                    continue;
                };

                if let Some(dim_i) = self.dimensions.get_mut(&id_i) {
                    // Check if they're too aligned
                    let dot: f32 = dim_i
                        .direction
                        .iter()
                        .zip(dim_j_direction.iter())
                        .map(|(a, b)| a * b)
                        .sum();

                    if dot.abs() > 0.8 {
                        // Project away
                        for (a, b) in dim_i.direction.iter_mut().zip(dim_j_direction.iter()) {
                            *a -= dot * b;
                        }

                        // Normalize
                        let norm: f32 = dim_i.direction.iter().map(|x| x * x).sum::<f32>().sqrt();
                        if norm > 0.0 {
                            for d in &mut dim_i.direction {
                                *d /= norm;
                            }
                        }
                    }
                }
            }
        }
    }

    /// Initialize tokenizer and emergence (for deserialized models)
    pub fn init_transients(&mut self) {
        self.tokenizer = ConceptTokenizer::default();
        self.emergence = DimensionEmergence::new(self.steering_size);
    }
}

/// Model statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStats {
    pub concept_count: usize,
    pub dimension_count: usize,
    pub connection_count: usize,
    pub interaction_count: usize,
    pub turn_count: u64,
    pub steering_size: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_creation() {
        let model = EmergentIdentityModel::new(64);

        assert!(model.concepts.is_empty());
        assert!(model.dimensions.is_empty());
        assert_eq!(model.turn_count, 0);
    }

    #[test]
    fn test_forward_empty() {
        let model = EmergentIdentityModel::new(64);
        let steering = model.forward("Hello world");

        assert_eq!(steering.values.len(), 64);
        assert_eq!(steering.confidence, 0.0);
    }

    #[test]
    fn test_process_turn() {
        let mut model = EmergentIdentityModel::new(64);

        let da = DaSignal::new(0.8, 0.7, 0.9);
        let steering = model.process_turn("Why does quantum mechanics work?", da);

        assert!(model.turn_count == 1);
        // Should have created some concepts
        assert!(!model.concepts.is_empty());
    }

    #[test]
    fn test_da_signal() {
        let da = DaSignal::new(0.9, 0.8, 0.7);
        let agg = da.aggregate();

        assert!(agg > 0.7);
        assert!(agg < 1.0);

        let da_binary = DaSignal::from_binary(true);
        assert!(da_binary.quality > 0.5);

        let da_rating = DaSignal::from_rating(4);
        assert!(da_rating.aggregate() > 0.5);
    }

    #[test]
    fn test_model_stats() {
        let model = EmergentIdentityModel::new(64);
        let stats = model.stats();

        assert_eq!(stats.concept_count, 0);
        assert_eq!(stats.steering_size, 64);
    }

    #[test]
    fn test_blank_to_emergence() {
        // Prove: Model starts blank, structure emerges from discourse
        let mut model = EmergentIdentityModel::new(64);

        // === Turn 0: Verify completely blank ===
        let initial_stats = model.stats();
        assert_eq!(initial_stats.concept_count, 0, "Turn 0: Should have 0 concepts");
        assert_eq!(initial_stats.dimension_count, 0, "Turn 0: Should have 0 dimensions");
        assert_eq!(initial_stats.connection_count, 0, "Turn 0: Should have 0 connections");
        assert_eq!(initial_stats.turn_count, 0, "Turn 0: Should have 0 turns");

        // Forward pass on blank model returns 0 confidence
        let steering0 = model.forward("What is entropy?");
        assert_eq!(steering0.confidence, 0.0, "Blank model has 0 confidence");
        assert!(steering0.active_concepts.is_empty(), "Blank model has no active concepts");

        // === Turn 1: First Socratic interaction ===
        let da1 = DaSignal::new(0.7, 0.8, 0.6);
        let _steering1 = model.process_turn("What is the nature of information?", da1);

        let stats1 = model.stats();
        assert!(stats1.concept_count > 0, "Turn 1: Concepts should emerge");
        assert_eq!(stats1.turn_count, 1, "Turn 1: turn_count should be 1");
        println!("After Turn 1: {} concepts emerged", stats1.concept_count);

        // === Turns 2-10: Continue Socratic discourse ===
        let prompts = [
            "How does entropy relate to information?",
            "Why is redundancy important in communication?",
            "What role does noise play in channels?",
            "How do we measure uncertainty?",
            "What is the capacity of a channel?",
            "Why does compression have limits?",
            "How does error correction work?",
            "What connects thermodynamics to information?",
            "Why is information physical?",
        ];

        for (i, prompt) in prompts.iter().enumerate() {
            // Vary DA to simulate real discourse (some good, some poor)
            let quality = 0.5 + (i as f32 * 0.05);
            let da = DaSignal::new(quality, 0.6, 0.7);
            let _steering = model.process_turn(prompt, da);
        }

        let stats10 = model.stats();
        assert!(stats10.concept_count > stats1.concept_count,
            "Turn 10: More concepts should emerge ({} vs {})",
            stats10.concept_count, stats1.concept_count);
        assert_eq!(stats10.turn_count, 10, "Should have 10 turns");

        println!("After Turn 10: {} concepts, {} dimensions, {} connections",
            stats10.concept_count, stats10.dimension_count, stats10.connection_count);

        // === Verify emergence: Forward pass now has structure ===
        let steering_final = model.forward("What is information entropy?");

        // After training, should recognize concepts from discourse
        assert!(steering_final.active_concepts.len() > 0 || steering_final.confidence > 0.0,
            "After discourse, model should have learned structure");

        // === Reset proves blank model capability ===
        let size = model.steering_size;
        model = EmergentIdentityModel::new(size);

        let reset_stats = model.stats();
        assert_eq!(reset_stats.concept_count, 0, "Reset: Back to 0 concepts");
        assert_eq!(reset_stats.dimension_count, 0, "Reset: Back to 0 dimensions");
        assert_eq!(reset_stats.turn_count, 0, "Reset: Back to 0 turns");

        println!("✓ Proved: Blank → Emergence → Reset to Blank");
    }
}
