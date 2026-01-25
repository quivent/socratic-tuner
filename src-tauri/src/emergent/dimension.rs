//! Emergent Dimension
//!
//! Dimensions emerge from DA (dopamine-analog) signal patterns.
//! They are directions in steering space that the model discovers
//! produce good responses. Not pre-defined axes.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::{SystemTime, UNIX_EPOCH};

/// Unique identifier for a dimension
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DimensionId(pub u64);

impl DimensionId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

impl From<u64> for DimensionId {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

/// A dimension that emerged from DA signal patterns
///
/// Dimensions are directions in the steering space that the model
/// discovered through Socratic interaction. They represent patterns
/// that correlate with good responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergentDimension {
    /// Unique identifier
    pub id: DimensionId,

    /// The direction vector in steering space
    /// Length matches the base model's steering dimension
    pub direction: Vec<f32>,

    /// Confidence in this dimension (0.0 to 1.0)
    /// Grows as the dimension consistently produces good DA
    pub confidence: f32,

    /// Recent gradient history for this dimension
    /// Used for momentum and adaptive learning
    pub gradient_history: VecDeque<f32>,

    /// Correlations with other dimensions
    /// Maps dimension_id -> correlation strength
    pub correlations: HashMap<u64, f32>,

    /// Which concepts activate this dimension
    /// Maps concept_id -> activation strength
    pub concept_activations: HashMap<u64, f32>,

    /// When this dimension first emerged (unix millis)
    pub created_at: u64,

    /// Last time this dimension contributed to steering (unix millis)
    pub last_contributed: u64,

    /// Running average of DA signal when this dimension is active
    pub average_da: f32,

    /// Number of times this dimension has been used
    pub usage_count: u64,
}

impl EmergentDimension {
    /// Create a new dimension with random initialization
    pub fn new(id: DimensionId, steering_size: usize) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        // Initialize with small random values
        let direction: Vec<f32> = (0..steering_size)
            .map(|i| {
                // Simple deterministic "random" based on id and index
                let seed = (id.0 as f32 * 0.1 + i as f32 * 0.01).sin();
                seed * 0.1
            })
            .collect();

        Self {
            id,
            direction,
            confidence: 0.1, // Low initial confidence
            gradient_history: VecDeque::with_capacity(32),
            correlations: HashMap::new(),
            concept_activations: HashMap::new(),
            created_at: now,
            last_contributed: now,
            average_da: 0.5, // Neutral starting point
            usage_count: 0,
        }
    }

    /// Create a dimension from a specific direction
    pub fn from_direction(id: DimensionId, direction: Vec<f32>) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        Self {
            id,
            direction,
            confidence: 0.1,
            gradient_history: VecDeque::with_capacity(32),
            correlations: HashMap::new(),
            concept_activations: HashMap::new(),
            created_at: now,
            last_contributed: now,
            average_da: 0.5,
            usage_count: 0,
        }
    }

    /// Update this dimension based on DA signal
    pub fn update(&mut self, da_signal: f32, learning_rate: f32) {
        // Update average DA
        self.average_da = self.average_da * 0.95 + da_signal * 0.05;

        // Calculate gradient (simple: positive DA = reinforce current direction)
        let gradient = (da_signal - 0.5) * 2.0; // Scale to [-1, 1]

        // Add to history
        if self.gradient_history.len() >= 32 {
            self.gradient_history.pop_front();
        }
        self.gradient_history.push_back(gradient);

        // Compute momentum from history
        let momentum: f32 = self.gradient_history.iter().sum::<f32>()
            / self.gradient_history.len().max(1) as f32;

        // Update direction with momentum
        for d in &mut self.direction {
            *d += learning_rate * (gradient * 0.5 + momentum * 0.5);
        }

        // Update confidence based on gradient consistency
        let gradient_variance = self.gradient_variance();
        if gradient_variance < 0.1 && da_signal > 0.6 {
            self.confidence = (self.confidence + 0.01).min(1.0);
        } else if da_signal < 0.4 {
            self.confidence = (self.confidence - 0.005).max(0.0);
        }

        // Normalize direction
        self.normalize();

        self.usage_count += 1;
        self.last_contributed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
    }

    /// Normalize the direction vector
    fn normalize(&mut self) {
        let norm: f32 = self.direction.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for d in &mut self.direction {
                *d /= norm;
            }
        }
    }

    /// Calculate variance of recent gradients
    fn gradient_variance(&self) -> f32 {
        if self.gradient_history.len() < 2 {
            return 1.0;
        }

        let mean: f32 = self.gradient_history.iter().sum::<f32>()
            / self.gradient_history.len() as f32;

        let variance: f32 = self.gradient_history
            .iter()
            .map(|g| (g - mean).powi(2))
            .sum::<f32>()
            / self.gradient_history.len() as f32;

        variance
    }

    /// Record a concept activation for this dimension
    pub fn record_concept_activation(&mut self, concept_id: u64, strength: f32) {
        let entry = self.concept_activations.entry(concept_id).or_insert(0.0);
        *entry = *entry * 0.9 + strength * 0.1;
    }

    /// Record correlation with another dimension
    pub fn record_correlation(&mut self, other_id: DimensionId, correlation: f32) {
        let entry = self.correlations.entry(other_id.0).or_insert(0.0);
        *entry = *entry * 0.9 + correlation * 0.1;
    }

    /// Get the dot product with another dimension
    pub fn dot(&self, other: &EmergentDimension) -> f32 {
        self.direction
            .iter()
            .zip(other.direction.iter())
            .map(|(a, b)| a * b)
            .sum()
    }

    /// Check if this dimension is redundant with another
    pub fn is_redundant_with(&self, other: &EmergentDimension, threshold: f32) -> bool {
        self.dot(other).abs() > threshold
    }

    /// Project away from another dimension (orthogonalize)
    pub fn orthogonalize_from(&mut self, other: &EmergentDimension) {
        let dot = self.dot(other);
        for (a, b) in self.direction.iter_mut().zip(other.direction.iter()) {
            *a -= dot * b;
        }
        self.normalize();
    }

    /// Scale direction by a factor
    pub fn scale(&mut self, factor: f32) {
        for d in &mut self.direction {
            *d *= factor;
        }
    }

    /// Check if dimension is stale (not used recently)
    pub fn is_stale(&self, stale_threshold_ms: u64) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        now - self.last_contributed > stale_threshold_ms
    }

    /// Check if dimension has low utility (poor DA consistently)
    pub fn is_low_utility(&self) -> bool {
        self.usage_count > 10 && self.average_da < 0.4 && self.confidence < 0.2
    }
}

/// Manages emergence of new dimensions
#[derive(Debug, Clone)]
pub struct DimensionEmergence {
    /// Threshold for creating new dimension
    residual_threshold: f32,
    /// Maximum number of dimensions
    max_dimensions: usize,
    /// Steering vector size for base model
    steering_size: usize,
}

impl Default for DimensionEmergence {
    fn default() -> Self {
        Self {
            residual_threshold: 0.3,
            max_dimensions: 256,
            steering_size: 64,
        }
    }
}

impl DimensionEmergence {
    pub fn new(steering_size: usize) -> Self {
        Self {
            residual_threshold: 0.3,
            max_dimensions: 256,
            steering_size,
        }
    }

    /// Check if a new dimension should emerge from residual patterns
    pub fn should_emerge<'a, I>(&self, residual: &[f32], existing_dimensions: I) -> bool
    where
        I: IntoIterator<Item = &'a EmergentDimension>,
    {
        let dims: Vec<_> = existing_dimensions.into_iter().collect();

        if dims.len() >= self.max_dimensions {
            return false;
        }

        // Calculate residual magnitude
        let residual_mag: f32 = residual.iter().map(|x| x * x).sum::<f32>().sqrt();

        if residual_mag < self.residual_threshold {
            return false;
        }

        // Check if residual is orthogonal to existing dimensions
        for dim in dims {
            let dot: f32 = residual
                .iter()
                .zip(dim.direction.iter())
                .map(|(a, b)| a * b)
                .sum();

            if dot.abs() / residual_mag > 0.8 {
                // Too aligned with existing dimension
                return false;
            }
        }

        true
    }

    /// Create a new dimension from residual
    pub fn create_from_residual(&self, id: DimensionId, residual: Vec<f32>) -> EmergentDimension {
        let mut dim = EmergentDimension::from_direction(id, residual);
        dim.normalize();
        dim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dimension_creation() {
        let dim = EmergentDimension::new(DimensionId::new(1), 64);

        assert_eq!(dim.direction.len(), 64);
        assert!(dim.confidence < 0.5);
        assert_eq!(dim.usage_count, 0);
    }

    #[test]
    fn test_dimension_update() {
        let mut dim = EmergentDimension::new(DimensionId::new(1), 64);
        let initial_confidence = dim.confidence;

        // Positive DA signal
        dim.update(0.9, 0.01);

        assert!(dim.usage_count == 1);
        assert!(dim.average_da > 0.5);
    }

    #[test]
    fn test_orthogonalization() {
        let mut dim1 = EmergentDimension::new(DimensionId::new(1), 64);
        let dim2 = EmergentDimension::new(DimensionId::new(2), 64);

        let initial_dot = dim1.dot(&dim2);
        dim1.orthogonalize_from(&dim2);
        let final_dot = dim1.dot(&dim2);

        assert!(final_dot.abs() < initial_dot.abs() + 0.01);
    }

    #[test]
    fn test_dimension_emergence() {
        let emergence = DimensionEmergence::new(64);
        let existing: Vec<EmergentDimension> = vec![];

        let residual: Vec<f32> = (0..64).map(|i| (i as f32 * 0.1).sin() * 0.5).collect();

        assert!(emergence.should_emerge(&residual, &existing));
    }
}
