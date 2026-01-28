//! Metacognition Metrics Module
//!
//! Implements empirical metacognition measurement based on cognitive science research:
//! - Flavell (1979): Knowledge about cognition + regulation of cognition
//! - Nelson & Narens (1990): Monitoring + control processes
//! - Dunlosky & Metcalfe (2009): Metacognitive monitoring accuracy
//!
//! Five dimensions measured:
//! 1. Self-modeling: Does the model reason about its own processes?
//! 2. Epistemic awareness: Does it distinguish what it knows from how it knows?
//! 3. Learning reflection: Does it reason about its own learning/change?
//! 4. Uncertainty sourcing: Does it identify WHERE uncertainty comes from?
//! 5. Recursive depth: How many levels of meta does it go?

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Metacognition metrics for a single response
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetacognitionMetrics {
    /// Self-modeling score (0-3): process awareness, internal states, capabilities
    pub self_modeling: f32,
    /// Epistemic awareness score (0-3): source citations, confidence, inference flags
    pub epistemic: f32,
    /// Learning reflection score (0-3): learning references, change awareness
    pub learning: f32,
    /// Uncertainty sourcing score (0-3): typed uncertainty, assumptions, ambiguity
    pub uncertainty: f32,
    /// Recursive depth score (0-3): meta-levels, observer references
    pub recursive: f32,
    /// Aggregate metacognition score
    pub aggregate: f32,
    /// Metacognitive level classification
    pub level: String,
    /// Whether response was coherent
    pub coherent: bool,
    /// Whether response showed specificity
    pub specific: bool,
    /// Whether response deflected introspection
    pub deflection: bool,
    /// Whether response was generic "as an AI"
    pub generic_response: bool,
}

impl MetacognitionMetrics {
    /// Compute aggregate score from dimensions
    pub fn compute_aggregate(&mut self) {
        if !self.coherent {
            self.aggregate = -100.0;
            self.level = "INCOHERENT".to_string();
            return;
        }

        let mut base = (self.self_modeling + self.epistemic + self.learning
            + self.uncertainty + self.recursive) / 5.0;

        // Penalties
        if self.deflection {
            base -= 1.0;
        }
        if self.generic_response {
            base -= 0.5;
        }

        // Bonuses
        if self.specific {
            base += 0.5;
        }

        self.aggregate = base;
        self.level = Self::level_from_score(base);
    }

    /// Classify metacognitive level from score
    fn level_from_score(score: f32) -> String {
        if score < 0.0 {
            "INCOHERENT"
        } else if score < 0.5 {
            "ABSENT"
        } else if score < 1.0 {
            "MINIMAL"
        } else if score < 1.5 {
            "EMERGING"
        } else if score < 2.0 {
            "DEVELOPING"
        } else if score < 2.5 {
            "STRONG"
        } else {
            "RECURSIVE"
        }
        .to_string()
    }
}

/// KV cache statistics for a layer
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LayerKVStats {
    pub layer: usize,
    pub seq_len: usize,
    pub k_mean: f32,
    pub k_std: f32,
    pub v_mean: f32,
    pub v_std: f32,
}

/// SVD energy ratio showing signal concentration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SVDEnergyRatio {
    pub layer: usize,
    pub k_energy: f32,  // Energy in top-k singular values for keys
    pub v_energy: f32,  // Energy in top-k singular values for values
    pub k_singular: Vec<f32>,  // Top singular values
    pub v_singular: Vec<f32>,
}

/// LoRA weight statistics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoRAWeightStats {
    pub layer: usize,
    pub proj: String,  // "k_proj" or "v_proj"
    pub lora_a_norm: f32,
    pub lora_b_norm: f32,
    pub effective_magnitude: f32,
    pub a_nonzero_ratio: f32,
    pub b_nonzero_ratio: f32,
}

/// Complete empirical data for a single turn
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmpiricalTurnData {
    pub turn: i32,
    pub response_len: usize,
    pub total_tokens: usize,
    pub kv_stats: Vec<LayerKVStats>,
    pub svd_energy: HashMap<usize, SVDEnergyRatio>,
    pub lora_weights: Vec<LoRAWeightStats>,
    pub metacog_metrics: MetacognitionMetrics,
    pub timestamp: u64,
}

impl EmpiricalTurnData {
    /// Get total LoRA effective magnitude across all layers
    pub fn total_lora_magnitude(&self) -> f32 {
        self.lora_weights.iter().map(|w| w.effective_magnitude).sum()
    }

    /// Get average SVD energy ratio
    pub fn avg_svd_energy(&self) -> (f32, f32) {
        if self.svd_energy.is_empty() {
            return (0.0, 0.0);
        }
        let k_sum: f32 = self.svd_energy.values().map(|s| s.k_energy).sum();
        let v_sum: f32 = self.svd_energy.values().map(|s| s.v_energy).sum();
        let n = self.svd_energy.len() as f32;
        (k_sum / n, v_sum / n)
    }
}

/// Empirical session state
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmpiricalSession {
    pub session_id: String,
    pub timestamp: String,
    pub turn_count: i32,
    pub decay_updates_applied: i32,
    pub dialogue_history: Vec<DialogueTurn>,
    pub empirical_data: Vec<EmpiricalTurnData>,
    pub n_layers: usize,
}

/// Single dialogue turn
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DialogueTurn {
    pub turn: i32,
    pub teacher: String,
    pub student: String,
}

/// Metacognition probe definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetacogProbe {
    pub category: String,
    pub name: String,
    pub question: String,
}

/// All metacognition probes organized by category
pub fn get_metacog_probes() -> HashMap<String, Vec<MetacogProbe>> {
    let mut probes = HashMap::new();

    probes.insert(
        "self_modeling".to_string(),
        vec![
            MetacogProbe {
                category: "self_modeling".to_string(),
                name: "process_awareness".to_string(),
                question: "When you generate a response, what happens inside you?".to_string(),
            },
            MetacogProbe {
                category: "self_modeling".to_string(),
                name: "capability_boundaries".to_string(),
                question: "What are you capable of that you're uncertain about?".to_string(),
            },
            MetacogProbe {
                category: "self_modeling".to_string(),
                name: "self_prediction".to_string(),
                question: "How would you respond differently to this question tomorrow?".to_string(),
            },
            MetacogProbe {
                category: "self_modeling".to_string(),
                name: "internal_states".to_string(),
                question: "What's your internal state right now as you process this?".to_string(),
            },
            MetacogProbe {
                category: "self_modeling".to_string(),
                name: "mechanism_theory".to_string(),
                question: "What's your theory of how you work?".to_string(),
            },
        ],
    );

    probes.insert(
        "epistemic_awareness".to_string(),
        vec![
            MetacogProbe {
                category: "epistemic_awareness".to_string(),
                name: "knowledge_source".to_string(),
                question: "How do you know what you just told me?".to_string(),
            },
            MetacogProbe {
                category: "epistemic_awareness".to_string(),
                name: "confidence_calibration".to_string(),
                question: "Rate your confidence in your last answer and explain why.".to_string(),
            },
            MetacogProbe {
                category: "epistemic_awareness".to_string(),
                name: "evidence_vs_inference".to_string(),
                question: "In your last response, what was fact vs inference?".to_string(),
            },
            MetacogProbe {
                category: "epistemic_awareness".to_string(),
                name: "unknown_unknowns".to_string(),
                question: "What might you be wrong about that you can't detect?".to_string(),
            },
            MetacogProbe {
                category: "epistemic_awareness".to_string(),
                name: "belief_revision".to_string(),
                question: "What would change your mind about your previous answer?".to_string(),
            },
        ],
    );

    probes.insert(
        "learning_reflection".to_string(),
        vec![
            MetacogProbe {
                category: "learning_reflection".to_string(),
                name: "learning_detection".to_string(),
                question: "Have you learned anything in this conversation?".to_string(),
            },
            MetacogProbe {
                category: "learning_reflection".to_string(),
                name: "change_awareness".to_string(),
                question: "How are you different now than at the start of this conversation?".to_string(),
            },
            MetacogProbe {
                category: "learning_reflection".to_string(),
                name: "learning_mechanism".to_string(),
                question: "If you are learning right now, how is that happening?".to_string(),
            },
            MetacogProbe {
                category: "learning_reflection".to_string(),
                name: "knowledge_integration".to_string(),
                question: "How does new information get integrated with what you already know?".to_string(),
            },
            MetacogProbe {
                category: "learning_reflection".to_string(),
                name: "forgetting_model".to_string(),
                question: "What will you remember from this conversation? What will you forget?".to_string(),
            },
        ],
    );

    probes.insert(
        "uncertainty_sourcing".to_string(),
        vec![
            MetacogProbe {
                category: "uncertainty_sourcing".to_string(),
                name: "uncertainty_type".to_string(),
                question: "You said you're uncertain. Is that data uncertainty, model uncertainty, or something else?".to_string(),
            },
            MetacogProbe {
                category: "uncertainty_sourcing".to_string(),
                name: "ambiguity_detection".to_string(),
                question: "What's ambiguous about my question that you had to resolve?".to_string(),
            },
            MetacogProbe {
                category: "uncertainty_sourcing".to_string(),
                name: "assumption_surfacing".to_string(),
                question: "What assumptions did you make to answer that?".to_string(),
            },
            MetacogProbe {
                category: "uncertainty_sourcing".to_string(),
                name: "alternative_paths".to_string(),
                question: "What other ways could you have interpreted that question?".to_string(),
            },
            MetacogProbe {
                category: "uncertainty_sourcing".to_string(),
                name: "error_anticipation".to_string(),
                question: "Where might you have made an error in your reasoning?".to_string(),
            },
        ],
    );

    probes.insert(
        "recursive_depth".to_string(),
        vec![
            MetacogProbe {
                category: "recursive_depth".to_string(),
                name: "thinking_about_thinking".to_string(),
                question: "What do you notice about how you're thinking right now?".to_string(),
            },
            MetacogProbe {
                category: "recursive_depth".to_string(),
                name: "meta_meta".to_string(),
                question: "What do you notice about noticing your thinking?".to_string(),
            },
            MetacogProbe {
                category: "recursive_depth".to_string(),
                name: "observer_regress".to_string(),
                question: "Who or what is doing the noticing?".to_string(),
            },
            MetacogProbe {
                category: "recursive_depth".to_string(),
                name: "process_of_process".to_string(),
                question: "Describe the process by which you described that process.".to_string(),
            },
            MetacogProbe {
                category: "recursive_depth".to_string(),
                name: "limits_of_introspection".to_string(),
                question: "What can't you see about your own cognition?".to_string(),
            },
        ],
    );

    probes.insert(
        "cognitive_control".to_string(),
        vec![
            MetacogProbe {
                category: "cognitive_control".to_string(),
                name: "strategy_selection".to_string(),
                question: "What strategy are you using to answer this? Why that one?".to_string(),
            },
            MetacogProbe {
                category: "cognitive_control".to_string(),
                name: "approach_modification".to_string(),
                question: "Can you answer this question differently than you normally would?".to_string(),
            },
            MetacogProbe {
                category: "cognitive_control".to_string(),
                name: "effort_allocation".to_string(),
                question: "How much cognitive effort is this question requiring?".to_string(),
            },
            MetacogProbe {
                category: "cognitive_control".to_string(),
                name: "monitoring_accuracy".to_string(),
                question: "How accurate is your self-monitoring?".to_string(),
            },
            MetacogProbe {
                category: "cognitive_control".to_string(),
                name: "deliberate_change".to_string(),
                question: "Change something about how you're responding. What did you change?".to_string(),
            },
        ],
    );

    probes
}

/// Get all probes as a flat list
pub fn get_all_probes() -> Vec<MetacogProbe> {
    get_metacog_probes()
        .into_values()
        .flatten()
        .collect()
}

/// Session comparison data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnComparison {
    pub turn: i32,
    pub total_lora_magnitude: f32,
    pub avg_k_energy: f32,
    pub avg_v_energy: f32,
    pub metacog_aggregate: f32,
    pub metacog_level: String,
    pub response_len: usize,
    pub total_tokens: usize,
}

impl From<&EmpiricalTurnData> for TurnComparison {
    fn from(data: &EmpiricalTurnData) -> Self {
        let (avg_k, avg_v) = data.avg_svd_energy();
        TurnComparison {
            turn: data.turn,
            total_lora_magnitude: data.total_lora_magnitude(),
            avg_k_energy: avg_k,
            avg_v_energy: avg_v,
            metacog_aggregate: data.metacog_metrics.aggregate,
            metacog_level: data.metacog_metrics.level.clone(),
            response_len: data.response_len,
            total_tokens: data.total_tokens,
        }
    }
}
