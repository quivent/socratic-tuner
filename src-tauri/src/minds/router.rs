//! Mind-Matrix Router
//!
//! The Assembler routing function that selects which minds to activate
//! for a given query based on relevance, interaction effects, and diversity.

use std::collections::HashMap;
use crate::minds::params::{
    MindId, MIND_IDS, MIND_VECTORS, PARAM_DIMENSIONS,
    get_dimension_index, get_mind_vector, cosine_similarity,
};
use crate::minds::interaction::InteractionMatrix;

/// Keyword mappings to dimension weights for query embedding
/// Format: (keyword, &[(dimension_name, weight)])
const KEYWORD_MAPPINGS: &[(&str, &[(&str, f32)])] = &[
    // Cognitive style keywords
    ("experiment", &[("empirical_theoretical", 0.8), ("concrete_abstract", 0.5)]),
    ("theory", &[("empirical_theoretical", -0.8), ("concrete_abstract", -0.5)]),
    ("practical", &[("concrete_abstract", 0.8), ("builder_theorist", 0.6)]),
    ("abstract", &[("concrete_abstract", -0.8)]),
    ("question", &[("questioning_declarative", 0.8)]),
    ("why", &[("questioning_declarative", 0.7)]),
    ("how", &[("questioning_declarative", 0.4), ("concrete_abstract", 0.3)]),
    ("what", &[("questioning_declarative", -0.2)]),
    ("build", &[("builder_theorist", 0.9), ("concrete_abstract", 0.6)]),
    ("create", &[("builder_theorist", 0.8)]),
    ("implement", &[("builder_theorist", 0.7), ("concrete_abstract", 0.7)]),
    ("analyze", &[("builder_theorist", -0.5), ("reductionist_holistic", -0.3)]),
    ("system", &[("reductionist_holistic", 0.7)]),
    ("holistic", &[("reductionist_holistic", 0.9)]),
    ("reduce", &[("reductionist_holistic", -0.7)]),
    ("decompose", &[("reductionist_holistic", -0.6)]),

    // Domain keywords
    ("physics", &[("domain_physics", 0.9)]),
    ("quantum", &[("domain_physics", 0.8)]),
    ("relativity", &[("domain_physics", 0.8)]),
    ("thermodynamics", &[("domain_physics", 0.7)]),
    ("mechanics", &[("domain_physics", 0.6)]),

    ("mathematics", &[("domain_mathematics", 0.9)]),
    ("math", &[("domain_mathematics", 0.9)]),
    ("proof", &[("domain_mathematics", 0.7), ("domain_logic", 0.6)]),
    ("theorem", &[("domain_mathematics", 0.8)]),
    ("algebra", &[("domain_mathematics", 0.7)]),
    ("calculus", &[("domain_mathematics", 0.7)]),
    ("statistics", &[("domain_mathematics", 0.6)]),

    ("computer", &[("domain_computer_science", 0.7)]),
    ("algorithm", &[("domain_computer_science", 0.8)]),
    ("complexity", &[("domain_computer_science", 0.7)]),
    ("computation", &[("domain_computer_science", 0.8)]),
    ("turing", &[("domain_computer_science", 0.9)]),

    ("ai", &[("domain_ai_ml", 0.9)]),
    ("artificial intelligence", &[("domain_ai_ml", 0.95)]),
    ("machine learning", &[("domain_ai_ml", 0.95)]),
    ("ml", &[("domain_ai_ml", 0.9)]),
    ("deep learning", &[("domain_ai_ml", 0.9)]),
    ("neural", &[("domain_ai_ml", 0.8), ("domain_neuroscience", 0.5)]),
    ("network", &[("domain_ai_ml", 0.5)]),
    ("transformer", &[("domain_ai_ml", 0.9)]),
    ("attention", &[("domain_ai_ml", 0.8)]),
    ("llm", &[("domain_ai_ml", 0.9), ("domain_nlp", 0.7)]),
    ("gpt", &[("domain_ai_ml", 0.9), ("domain_nlp", 0.7)]),
    ("training", &[("domain_ai_ml", 0.7)]),
    ("finetuning", &[("domain_ai_ml", 0.8)]),
    ("lora", &[("domain_ai_ml", 0.9)]),

    ("brain", &[("domain_neuroscience", 0.9)]),
    ("neuron", &[("domain_neuroscience", 0.9)]),
    ("synapse", &[("domain_neuroscience", 0.8)]),
    ("cortex", &[("domain_neuroscience", 0.8)]),
    ("hippocampus", &[("domain_neuroscience", 0.8)]),
    ("memory", &[("domain_neuroscience", 0.6), ("domain_psychology", 0.5)]),

    ("psychology", &[("domain_psychology", 0.9)]),
    ("behavior", &[("domain_psychology", 0.7)]),
    ("cognition", &[("domain_psychology", 0.8), ("domain_neuroscience", 0.5)]),
    ("learning", &[("domain_psychology", 0.6), ("domain_ai_ml", 0.5), ("domain_education", 0.5)]),
    ("conditioning", &[("domain_psychology", 0.8)]),

    ("philosophy", &[("domain_philosophy", 0.9)]),
    ("consciousness", &[("domain_philosophy", 0.7), ("domain_neuroscience", 0.5)]),
    ("ethics", &[("domain_philosophy", 0.8)]),
    ("epistemology", &[("domain_philosophy", 0.9)]),
    ("metaphysics", &[("domain_philosophy", 0.8)]),
    ("dialectic", &[("domain_philosophy", 0.8)]),

    ("engineering", &[("domain_engineering", 0.9)]),
    ("design", &[("domain_design", 0.7), ("domain_engineering", 0.5)]),
    ("architecture", &[("domain_design", 0.8)]),
    ("pattern", &[("domain_design", 0.6)]),

    ("operating", &[("domain_systems", 0.8)]),
    ("kernel", &[("domain_systems", 0.9)]),
    ("linux", &[("domain_systems", 0.9), ("domain_open_source", 0.7)]),
    ("unix", &[("domain_systems", 0.9)]),
    ("file", &[("domain_systems", 0.5)]),
    ("process", &[("domain_systems", 0.6)]),

    ("language", &[("domain_programming_languages", 0.7), ("domain_linguistics", 0.5)]),
    ("compiler", &[("domain_programming_languages", 0.9)]),
    ("interpreter", &[("domain_programming_languages", 0.8)]),
    ("syntax", &[("domain_programming_languages", 0.7)]),
    ("semantics", &[("domain_programming_languages", 0.7)]),
    ("python", &[("domain_programming_languages", 0.8)]),
    ("rust", &[("domain_programming_languages", 0.8)]),
    ("c++", &[("domain_programming_languages", 0.8)]),
    ("java", &[("domain_programming_languages", 0.8)]),
    ("lisp", &[("domain_programming_languages", 0.8)]),

    ("graphics", &[("domain_graphics", 0.9)]),
    ("render", &[("domain_graphics", 0.8)]),
    ("3d", &[("domain_graphics", 0.8)]),
    ("shader", &[("domain_graphics", 0.9)]),
    ("gpu", &[("domain_graphics", 0.7), ("domain_hardware", 0.7)]),

    ("performance", &[("domain_performance", 0.9)]),
    ("optimize", &[("domain_performance", 0.8)]),
    ("latency", &[("domain_performance", 0.8)]),
    ("throughput", &[("domain_performance", 0.7)]),
    ("cache", &[("domain_performance", 0.7)]),
    ("benchmark", &[("domain_performance", 0.7)]),

    ("teach", &[("domain_education", 0.9)]),
    ("learn", &[("domain_education", 0.7)]),
    ("pedagogy", &[("domain_education", 0.9)]),
    ("student", &[("domain_education", 0.7)]),
    ("explain", &[("domain_education", 0.6), ("questioning_declarative", -0.3)]),

    ("information", &[("domain_information_theory", 0.8)]),
    ("entropy", &[("domain_information_theory", 0.9), ("domain_physics", 0.4)]),
    ("channel", &[("domain_information_theory", 0.7)]),
    ("bandwidth", &[("domain_information_theory", 0.6)]),
    ("compression", &[("domain_information_theory", 0.7)]),
    ("coding", &[("domain_information_theory", 0.6)]),

    ("game", &[("domain_game_theory", 0.5)]),
    ("strategy", &[("domain_game_theory", 0.7)]),
    ("equilibrium", &[("domain_game_theory", 0.9)]),
    ("nash", &[("domain_game_theory", 0.95)]),
    ("payoff", &[("domain_game_theory", 0.8)]),

    ("biology", &[("domain_biology", 0.9)]),
    ("cell", &[("domain_biology", 0.7)]),
    ("dna", &[("domain_biology", 0.8)]),
    ("evolution", &[("domain_biology", 0.7)]),
    ("protein", &[("domain_biology", 0.8)]),

    ("chemistry", &[("domain_chemistry", 0.9)]),
    ("molecule", &[("domain_chemistry", 0.8)]),
    ("reaction", &[("domain_chemistry", 0.7)]),
    ("compound", &[("domain_chemistry", 0.7)]),
    ("radioactive", &[("domain_chemistry", 0.8), ("domain_physics", 0.6)]),

    ("product", &[("domain_business", 0.6), ("domain_design", 0.5)]),
    ("startup", &[("domain_business", 0.8)]),
    ("market", &[("domain_business", 0.7)]),
    ("scale", &[("domain_business", 0.5)]),
    ("company", &[("domain_business", 0.6)]),

    ("open source", &[("domain_open_source", 0.95)]),
    ("github", &[("domain_open_source", 0.7)]),
    ("community", &[("domain_open_source", 0.6)]),
    ("license", &[("domain_open_source", 0.7)]),

    ("cybernetics", &[("domain_cybernetics", 0.9)]),
    ("feedback", &[("domain_cybernetics", 0.7)]),
    ("control", &[("domain_cybernetics", 0.6)]),
    ("free energy", &[("domain_cybernetics", 0.8), ("domain_neuroscience", 0.6)]),

    ("logic", &[("domain_logic", 0.9)]),
    ("predicate", &[("domain_logic", 0.8)]),
    ("inference", &[("domain_logic", 0.7)]),
    ("deduction", &[("domain_logic", 0.8)]),
    ("completeness", &[("domain_logic", 0.9)]),
    ("incompleteness", &[("domain_logic", 0.95)]),

    ("linguistics", &[("domain_linguistics", 0.9)]),
    ("grammar", &[("domain_linguistics", 0.7)]),
    ("dialogue", &[("domain_linguistics", 0.6), ("domain_philosophy", 0.5)]),
    ("discourse", &[("domain_linguistics", 0.7)]),

    ("art", &[("domain_art", 0.9)]),
    ("creativity", &[("domain_art", 0.7)]),
    ("aesthetic", &[("domain_art", 0.8)]),
    ("visual", &[("domain_art", 0.5), ("domain_vision", 0.5)]),

    ("vision", &[("domain_vision", 0.8)]),
    ("image", &[("domain_vision", 0.7)]),
    ("recognition", &[("domain_vision", 0.7)]),
    ("segmentation", &[("domain_vision", 0.8)]),
    ("imagenet", &[("domain_vision", 0.9)]),

    ("nlp", &[("domain_nlp", 0.9)]),
    ("natural language", &[("domain_nlp", 0.9)]),
    ("text", &[("domain_nlp", 0.6)]),
    ("token", &[("domain_nlp", 0.7), ("domain_ai_ml", 0.5)]),
    ("embedding", &[("domain_nlp", 0.7), ("domain_ai_ml", 0.6)]),

    ("hardware", &[("domain_hardware", 0.9)]),
    ("chip", &[("domain_hardware", 0.8)]),
    ("cpu", &[("domain_hardware", 0.8)]),
    ("cuda", &[("domain_hardware", 0.8)]),
    ("tensor", &[("domain_hardware", 0.6), ("domain_ai_ml", 0.6)]),
];

/// Router configuration
#[derive(Debug, Clone)]
pub struct RouterConfig {
    /// Softmax temperature (higher = more uniform distribution)
    pub temperature: f32,
    /// Weight of interaction effects
    pub interaction_weight: f32,
    /// Weight of diversity bonus
    pub diversity_weight: f32,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            temperature: 1.0,
            interaction_weight: 0.3,
            diversity_weight: 0.2,
        }
    }
}

/// Activated mind with weight
#[derive(Debug, Clone)]
pub struct ActivatedMind {
    pub mind_id: MindId,
    pub weight: f32,
}

/// Activated mind with explanation
#[derive(Debug, Clone)]
pub struct ActivatedMindWithReasons {
    pub mind_id: MindId,
    pub weight: f32,
    pub reasons: Vec<String>,
}

/// Mind-Matrix Router
pub struct MindRouter {
    config: RouterConfig,
    interaction_matrix: InteractionMatrix,
}

impl MindRouter {
    /// Create a new router with default configuration
    pub fn new() -> Self {
        Self {
            config: RouterConfig::default(),
            interaction_matrix: InteractionMatrix::new(),
        }
    }

    /// Create a router with custom configuration
    pub fn with_config(config: RouterConfig) -> Self {
        Self {
            config,
            interaction_matrix: InteractionMatrix::new(),
        }
    }

    /// Embed a query into the 32-dimensional parameter space
    pub fn embed_query(&self, question: &str) -> [f32; 32] {
        let mut embedding = [0.0f32; 32];
        let mut counts = [0u32; 32];
        let lower_question = question.to_lowercase();

        // Match keywords and accumulate dimension weights
        for &(keyword, weights) in KEYWORD_MAPPINGS {
            if lower_question.contains(keyword) {
                for &(dim_name, weight) in weights {
                    if let Some(idx) = get_dimension_index(dim_name) {
                        embedding[idx] += weight;
                        counts[idx] += 1;
                    }
                }
            }
        }

        // Normalize by count (average if multiple keywords hit same dimension)
        for i in 0..32 {
            if counts[i] > 0 {
                embedding[i] /= counts[i] as f32;
            }
        }

        // Detect question patterns for cognitive style
        if lower_question.contains('?') {
            if let Some(q_idx) = get_dimension_index("questioning_declarative") {
                embedding[q_idx] = embedding[q_idx].max(0.3);
            }
        }

        // Detect "why" questions - strong Socratic signal
        if lower_question.contains(" why ") || lower_question.starts_with("why ") {
            if let Some(q_idx) = get_dimension_index("questioning_declarative") {
                embedding[q_idx] = embedding[q_idx].max(0.7);
            }
        }

        // Detect "how to" - practical/builder signal
        if lower_question.contains("how to") || lower_question.contains("how do") ||
           lower_question.contains("how can") || lower_question.contains("how should") {
            if let Some(b_idx) = get_dimension_index("builder_theorist") {
                embedding[b_idx] = embedding[b_idx].max(0.5);
            }
            if let Some(c_idx) = get_dimension_index("concrete_abstract") {
                embedding[c_idx] = embedding[c_idx].max(0.4);
            }
        }

        embedding
    }

    /// Compute relevance scores for all minds given a query embedding
    /// Returns vec of (mind_id, dot_product_score)
    pub fn compute_relevance(&self, query_embedding: &[f32; 32]) -> Vec<(MindId, f32)> {
        MIND_VECTORS
            .iter()
            .map(|(id, vec)| {
                // Use dot product for relevance (not cosine - we want magnitude to matter)
                let mut score = 0.0f32;
                for i in 0..32 {
                    score += query_embedding[i] * vec[i];
                }
                (*id, score)
            })
            .collect()
    }

    /// Apply softmax to convert scores to probabilities
    pub fn softmax(&self, scores: &[(MindId, f32)]) -> Vec<(MindId, f32)> {
        let temperature = self.config.temperature;

        // Scale by temperature
        let scaled: Vec<f32> = scores.iter()
            .map(|(_, s)| s / temperature)
            .collect();

        // Subtract max for numerical stability
        let max_score = scaled.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let exp_scores: Vec<f32> = scaled.iter()
            .map(|s| (s - max_score).exp())
            .collect();
        let sum_exp: f32 = exp_scores.iter().sum();

        scores.iter()
            .zip(exp_scores.iter())
            .map(|((id, _), exp)| (*id, exp / sum_exp))
            .collect()
    }

    /// Apply interaction effects to activations
    fn apply_interaction(&self, activations: &mut HashMap<MindId, f32>) {
        let ids: Vec<MindId> = activations.keys().cloned().collect();
        let original = activations.clone();

        for &mind_a in &ids {
            let mut interaction_effect = 0.0f32;

            for &mind_b in &ids {
                if mind_a != mind_b {
                    let interaction = self.interaction_matrix.get(mind_a, mind_b);
                    interaction_effect += interaction * original[&mind_b];
                }
            }

            // Apply interaction effect weighted by mind's own activation
            let adjustment = interaction_effect * original[&mind_a] * self.config.interaction_weight;
            *activations.get_mut(&mind_a).unwrap() = (original[&mind_a] + adjustment).max(0.0);
        }

        // Renormalize
        let total: f32 = activations.values().sum();
        if total > 0.0 {
            for val in activations.values_mut() {
                *val /= total;
            }
        }
    }

    /// Apply diversity bonus to encourage selecting from different domains
    fn apply_diversity_bonus(&self, activations: &mut HashMap<MindId, f32>, already_selected: &[MindId]) {
        if already_selected.is_empty() {
            return;
        }

        for (mind_id, weight) in activations.iter_mut() {
            if already_selected.contains(mind_id) {
                continue;
            }

            // Compute average similarity to already selected
            let mut avg_similarity = 0.0f32;
            for &selected_id in already_selected {
                if let (Some(vec_a), Some(vec_b)) = (get_mind_vector(mind_id), get_mind_vector(selected_id)) {
                    avg_similarity += cosine_similarity(vec_a, vec_b);
                }
            }
            avg_similarity /= already_selected.len() as f32;

            // Bonus for dissimilar minds
            let diversity_bonus = (1.0 - avg_similarity) * self.config.diversity_weight;
            *weight *= 1.0 + diversity_bonus;
        }

        // Renormalize
        let total: f32 = activations.values().sum();
        if total > 0.0 {
            for val in activations.values_mut() {
                *val /= total;
            }
        }
    }

    /// Main routing function: select top-K minds for a query
    pub fn route(&self, question: &str, k: usize) -> Vec<ActivatedMind> {
        let query_embedding = self.embed_query(question);
        self.route_with_embedding(&query_embedding, k, true, true)
    }

    /// Route with a pre-computed embedding
    pub fn route_with_embedding(
        &self,
        query_embedding: &[f32; 32],
        k: usize,
        use_interaction: bool,
        use_diversity: bool,
    ) -> Vec<ActivatedMind> {
        // Get base relevance scores
        let relevance = self.compute_relevance(query_embedding);

        // Apply softmax
        let probabilities = self.softmax(&relevance);

        // Convert to HashMap for manipulation
        let mut activations: HashMap<MindId, f32> = probabilities.into_iter().collect();

        // Apply interaction effects
        if use_interaction {
            self.apply_interaction(&mut activations);
        }

        // Select with diversity
        let mut selected = Vec::with_capacity(k);
        for i in 0..k {
            if use_diversity && i > 0 {
                let already: Vec<MindId> = selected.iter().map(|s: &ActivatedMind| s.mind_id).collect();
                self.apply_diversity_bonus(&mut activations, &already);
            }

            // Find best remaining
            let best = activations.iter()
                .filter(|(id, _)| !selected.iter().any(|s: &ActivatedMind| s.mind_id == **id))
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal));

            if let Some((&mind_id, &weight)) = best {
                selected.push(ActivatedMind { mind_id, weight });
            }
        }

        // Normalize weights
        let total_weight: f32 = selected.iter().map(|s| s.weight).sum();
        if total_weight > 0.0 {
            for s in &mut selected {
                s.weight /= total_weight;
            }
        }

        selected
    }

    /// Route with explanation of why each mind was selected
    pub fn route_with_explanation(&self, question: &str, k: usize) -> Vec<ActivatedMindWithReasons> {
        let embedding = self.embed_query(question);
        let selected = self.route_with_embedding(&embedding, k, true, true);

        selected.into_iter().map(|activated| {
            let mind_vector = get_mind_vector(activated.mind_id).unwrap();
            let mut reasons = Vec::new();

            // Find strongest dimension matches
            let mut matches: Vec<(usize, f32)> = (0..32)
                .filter(|&i| embedding[i] != 0.0 && mind_vector[i] != 0.0)
                .map(|i| {
                    let agreement = embedding[i] * mind_vector[i];
                    (i, agreement)
                })
                .filter(|(_, agreement)| *agreement > 0.0)
                .collect();

            matches.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

            for (dim_idx, _) in matches.into_iter().take(3) {
                let dim_name = PARAM_DIMENSIONS[dim_idx].name
                    .strip_prefix("domain_")
                    .unwrap_or(PARAM_DIMENSIONS[dim_idx].name)
                    .replace('_', " ");
                reasons.push(format!("Strong match on {}", dim_name));
            }

            ActivatedMindWithReasons {
                mind_id: activated.mind_id,
                weight: activated.weight,
                reasons,
            }
        }).collect()
    }

    /// Get minds that would complement the current selection
    pub fn get_complement_minds(
        &self,
        current_minds: &[MindId],
        question: &str,
        num_to_add: usize,
    ) -> Vec<ActivatedMind> {
        let query_embedding = self.embed_query(question);

        // Get activations excluding current minds
        let relevance = self.compute_relevance(&query_embedding);
        let probabilities = self.softmax(&relevance);

        let mut activations: HashMap<MindId, f32> = probabilities.into_iter()
            .filter(|(id, _)| !current_minds.contains(id))
            .collect();

        // Heavy diversity bonus for complements
        let high_diversity = 0.5f32;
        for (mind_id, weight) in activations.iter_mut() {
            let mut avg_similarity = 0.0f32;
            for &current_id in current_minds {
                if let (Some(vec_a), Some(vec_b)) = (get_mind_vector(mind_id), get_mind_vector(current_id)) {
                    avg_similarity += cosine_similarity(vec_a, vec_b);
                }
            }
            if !current_minds.is_empty() {
                avg_similarity /= current_minds.len() as f32;
            }
            let diversity_bonus = (1.0 - avg_similarity) * high_diversity;
            *weight *= 1.0 + diversity_bonus;
        }

        // Renormalize and select top
        let total: f32 = activations.values().sum();
        if total > 0.0 {
            for val in activations.values_mut() {
                *val /= total;
            }
        }

        let mut sorted: Vec<_> = activations.into_iter().collect();
        sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        sorted.truncate(num_to_add);

        sorted.into_iter()
            .map(|(mind_id, weight)| ActivatedMind { mind_id, weight })
            .collect()
    }

    /// Get minds that would create productive tension
    pub fn get_tension_minds(
        &self,
        current_minds: &[MindId],
        num_to_add: usize,
    ) -> Vec<(MindId, f32, Vec<MindId>)> {
        let mut results = Vec::new();

        for &mind_id in &MIND_IDS {
            if current_minds.contains(&mind_id) {
                continue;
            }

            let mut tension_with = Vec::new();
            let mut total_tension = 0.0f32;

            for &current_id in current_minds {
                let interaction = self.interaction_matrix.get(mind_id, current_id);
                if interaction < 0.0 {
                    tension_with.push(current_id);
                    total_tension += interaction.abs();
                }
            }

            if !tension_with.is_empty() {
                results.push((mind_id, total_tension, tension_with));
            }
        }

        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(num_to_add);
        results
    }
}

impl Default for MindRouter {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a router with default configuration
pub fn create_router() -> MindRouter {
    MindRouter::new()
}

/// Quick routing function for simple use cases
pub fn route_question(question: &str, top_k: usize) -> Vec<ActivatedMind> {
    let router = MindRouter::new();
    router.route(question, top_k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embed_query_physics() {
        let router = MindRouter::new();
        let embedding = router.embed_query("How does quantum physics work?");

        // Should have physics domain activated
        let physics_idx = get_dimension_index("domain_physics").unwrap();
        assert!(embedding[physics_idx] > 0.5);
    }

    #[test]
    fn test_embed_query_ai() {
        let router = MindRouter::new();
        let embedding = router.embed_query("Train a neural network with deep learning");

        // Should have AI/ML domain activated
        let ai_idx = get_dimension_index("domain_ai_ml").unwrap();
        assert!(embedding[ai_idx] > 0.5);
    }

    #[test]
    fn test_embed_query_why() {
        let router = MindRouter::new();
        let embedding = router.embed_query("Why does the universe exist?");

        // Should have questioning style activated
        let q_idx = get_dimension_index("questioning_declarative").unwrap();
        assert!(embedding[q_idx] > 0.5);
    }

    #[test]
    fn test_route_physics() {
        let router = MindRouter::new();
        let results = router.route("Explain quantum mechanics and relativity", 5);

        assert_eq!(results.len(), 5);

        // Physics minds or related domain experts should be in top results
        let ids: Vec<_> = results.iter().map(|r| r.mind_id).collect();
        let physics_related = [
            "albert-einstein", "richard-feynman", "marie-curie", "nikola-tesla",
            "j-robert-oppenheimer", "john-von-neumann", "seymour-cray",
        ];
        assert!(physics_related.iter().any(|pm| ids.contains(pm)),
            "Expected physics-related mind in top 5, got: {:?}", ids);
    }

    #[test]
    fn test_route_ai() {
        let router = MindRouter::new();
        let results = router.route("How to train a transformer model for NLP?", 5);

        assert_eq!(results.len(), 5);

        // AI minds should be in top results
        let ids: Vec<_> = results.iter().map(|r| r.mind_id).collect();
        let ai_minds = ["andrej-karpathy", "geoffrey-hinton", "yann-lecun", "ilya-sutskever"];
        assert!(ai_minds.iter().any(|am| ids.contains(am)));
    }

    #[test]
    fn test_route_socratic() {
        let router = MindRouter::new();
        let results = router.route("Why is knowledge important? What is truth?", 3);

        // Socrates should appear for philosophical questioning
        let ids: Vec<_> = results.iter().map(|r| r.mind_id).collect();
        assert!(ids.contains(&"socrates") || ids.contains(&"richard-feynman"));
    }

    #[test]
    fn test_route_performance() {
        let router = MindRouter::new();
        let results = router.route("How to optimize graphics rendering and reduce latency?", 3);

        // Performance minds should appear
        let ids: Vec<_> = results.iter().map(|r| r.mind_id).collect();
        let perf_minds = ["john-carmack", "casey-muratori", "mike-acton"];
        assert!(perf_minds.iter().any(|pm| ids.contains(pm)));
    }

    #[test]
    fn test_route_with_explanation() {
        let router = MindRouter::new();
        let results = router.route_with_explanation("Explain neural networks", 2);

        assert_eq!(results.len(), 2);
        for result in &results {
            assert!(!result.reasons.is_empty());
        }
    }

    #[test]
    fn test_softmax_normalizes() {
        let router = MindRouter::new();
        let scores: Vec<(MindId, f32)> = MIND_IDS.iter().map(|&id| (id, 0.5)).collect();

        let probs = router.softmax(&scores);
        let sum: f32 = probs.iter().map(|(_, p)| p).sum();

        // Should sum to 1.0
        assert!((sum - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_weights_normalize() {
        let router = MindRouter::new();
        let results = router.route("test query", 5);

        let sum: f32 = results.iter().map(|r| r.weight).sum();
        assert!((sum - 1.0).abs() < 0.001);
    }
}
