//! Mind-Matrix Interaction Layer
//!
//! Defines the 69x69 interaction matrix between minds.
//! Captures how minds influence each other when activated together.
//!
//! Matrix interpretation:
//! - Diagonal = 1.0 (self-confidence)
//! - Same domain = 0.3 (mild reinforcement)
//! - Cross-domain = 0.1 (weak connection)
//! - Known synergies = 0.5 to 0.8 (strong collaboration)
//! - Known tensions = -0.2 to -0.5 (productive disagreement)

use std::collections::HashMap;
use crate::minds::params::{MindId, MIND_IDS, get_mind_vector, cosine_similarity};

/// Domain groupings for automatic affinity calculation
pub const DOMAIN_GROUPS: &[(&str, &[&str])] = &[
    ("ai_ml", &[
        "andrej-karpathy", "andrew-ng", "geoffrey-hinton", "yann-lecun",
        "yoshua-bengio", "ilya-sutskever", "demis-hassabis", "dave-ferrucci",
        "fei-fei-li", "edward-hu", "hugo-touvron", "llama-collective",
        "george-hotz", "jeff-dean"
    ]),
    ("systems", &[
        "ken-thompson", "dennis-ritchie", "linus-torvalds", "brendan-gregg",
        "fabrice-bellard", "martin-thompson", "seymour-cray"
    ]),
    ("pl_compilers", &[
        "chris-lattner", "bjarne-stroustrup", "guido-van-rossum", "james-gosling",
        "grace-hopper", "alan-kay", "john-mccarthy"
    ]),
    ("physics", &[
        "albert-einstein", "richard-feynman", "marie-curie", "nikola-tesla",
        "j-robert-oppenheimer"
    ]),
    ("neuroscience", &[
        "karl-friston", "donald-hebb", "eric-kandel", "david-marr",
        "terrence-sejnowski", "michael-hasselmo", "santiago-ramon-y-cajal",
        "warren-mcculloch"
    ]),
    ("psychology", &[
        "bf-skinner", "ivan-pavlov", "daniel-dennett", "herbert-simon"
    ]),
    ("philosophy", &[
        "socrates", "thomas-kuhn", "douglas-hofstadter", "daniel-dennett",
        "mikhail-bakhtin", "paulo-freire"
    ]),
    ("math_logic", &[
        "alan-turing", "kurt-godel", "john-von-neumann", "donald-knuth",
        "claude-shannon", "john-nash"
    ]),
    ("performance", &[
        "john-carmack", "casey-muratori", "mike-acton", "brendan-gregg",
        "martin-thompson", "fabrice-bellard", "seymour-cray"
    ]),
    ("visionaries", &[
        "ada-lovelace", "buckminster-fuller", "leonardo-da-vinci", "alan-kay",
        "christopher-alexander"
    ]),
    ("industry", &[
        "elon-musk", "steve-jobs", "jensen-huang"
    ]),
    ("ai_founders", &[
        "alan-turing", "john-mccarthy", "marvin-minsky", "herbert-simon",
        "warren-mcculloch"
    ]),
    ("cybernetics", &[
        "norbert-wiener", "warren-mcculloch", "karl-friston"
    ]),
];

/// Notable interactions between specific minds
/// Positive = synergy, Negative = productive tension
pub const NOTABLE_INTERACTIONS: &[(&str, &str, f32)] = &[
    // Questioners - strong synergy
    ("socrates", "richard-feynman", 0.7),
    ("richard-feynman", "socrates", 0.7),

    // Information theory to neuroscience connection
    ("claude-shannon", "karl-friston", 0.6),
    ("karl-friston", "claude-shannon", 0.6),

    // Systems pragmatism tension with abstraction
    ("linus-torvalds", "douglas-hofstadter", -0.3),
    ("douglas-hofstadter", "linus-torvalds", -0.3),

    // Experimental rigor connection
    ("marie-curie", "richard-feynman", 0.8),
    ("richard-feynman", "marie-curie", 0.8),

    // Deep learning pioneers synergy
    ("geoffrey-hinton", "yann-lecun", 0.7),
    ("yann-lecun", "geoffrey-hinton", 0.7),
    ("geoffrey-hinton", "yoshua-bengio", 0.7),
    ("yoshua-bengio", "geoffrey-hinton", 0.7),
    ("yann-lecun", "yoshua-bengio", 0.6),
    ("yoshua-bengio", "yann-lecun", 0.6),

    // Unix creators synergy
    ("ken-thompson", "dennis-ritchie", 0.9),
    ("dennis-ritchie", "ken-thompson", 0.9),

    // Bell Labs era
    ("claude-shannon", "alan-turing", 0.6),
    ("alan-turing", "claude-shannon", 0.6),

    // Neuroscience-AI bridge
    ("geoffrey-hinton", "david-marr", 0.6),
    ("david-marr", "geoffrey-hinton", 0.6),
    ("terrence-sejnowski", "geoffrey-hinton", 0.7),
    ("geoffrey-hinton", "terrence-sejnowski", 0.7),

    // Performance obsession
    ("john-carmack", "mike-acton", 0.8),
    ("mike-acton", "john-carmack", 0.8),
    ("casey-muratori", "mike-acton", 0.8),
    ("mike-acton", "casey-muratori", 0.8),
    ("john-carmack", "casey-muratori", 0.7),
    ("casey-muratori", "john-carmack", 0.7),

    // Anti-abstraction vs systems
    ("casey-muratori", "bjarne-stroustrup", -0.4),
    ("bjarne-stroustrup", "casey-muratori", -0.4),
    ("mike-acton", "bjarne-stroustrup", -0.3),
    ("bjarne-stroustrup", "mike-acton", -0.3),

    // Practical vs theoretical tension
    ("george-hotz", "yoshua-bengio", -0.2),
    ("yoshua-bengio", "george-hotz", -0.2),

    // Manhattan Project connection
    ("richard-feynman", "j-robert-oppenheimer", 0.6),
    ("j-robert-oppenheimer", "richard-feynman", 0.6),

    // Philosophy of science
    ("thomas-kuhn", "karl-friston", 0.5),
    ("karl-friston", "thomas-kuhn", 0.5),

    // Cybernetics era
    ("norbert-wiener", "warren-mcculloch", 0.8),
    ("warren-mcculloch", "norbert-wiener", 0.8),
    ("norbert-wiener", "claude-shannon", 0.6),
    ("claude-shannon", "norbert-wiener", 0.6),

    // Logic foundations
    ("alan-turing", "kurt-godel", 0.7),
    ("kurt-godel", "alan-turing", 0.7),
    ("john-von-neumann", "alan-turing", 0.7),
    ("alan-turing", "john-von-neumann", 0.7),
    ("john-von-neumann", "kurt-godel", 0.6),
    ("kurt-godel", "john-von-neumann", 0.6),

    // AI pioneers
    ("john-mccarthy", "marvin-minsky", 0.7),
    ("marvin-minsky", "john-mccarthy", 0.7),
    ("herbert-simon", "marvin-minsky", 0.6),
    ("marvin-minsky", "herbert-simon", 0.6),

    // Hebbian learning influence
    ("donald-hebb", "geoffrey-hinton", 0.6),
    ("geoffrey-hinton", "donald-hebb", 0.6),

    // Pattern language influence on software
    ("christopher-alexander", "alan-kay", 0.6),
    ("alan-kay", "christopher-alexander", 0.6),

    // LLVM ecosystem
    ("chris-lattner", "bjarne-stroustrup", 0.5),
    ("bjarne-stroustrup", "chris-lattner", 0.5),

    // Python ecosystem
    ("guido-van-rossum", "andrej-karpathy", 0.5),
    ("andrej-karpathy", "guido-van-rossum", 0.5),

    // Vision pioneers
    ("david-marr", "fei-fei-li", 0.5),
    ("fei-fei-li", "david-marr", 0.5),
    ("fei-fei-li", "yann-lecun", 0.6),
    ("yann-lecun", "fei-fei-li", 0.6),

    // Education focus
    ("richard-feynman", "andrej-karpathy", 0.6),
    ("andrej-karpathy", "richard-feynman", 0.6),
    ("andrew-ng", "andrej-karpathy", 0.6),
    ("andrej-karpathy", "andrew-ng", 0.6),

    // Consciousness studies tension
    ("daniel-dennett", "douglas-hofstadter", 0.5),
    ("douglas-hofstadter", "daniel-dennett", 0.5),

    // Systems design philosophy
    ("buckminster-fuller", "christopher-alexander", 0.5),
    ("christopher-alexander", "buckminster-fuller", 0.5),

    // GPU computing
    ("jensen-huang", "john-carmack", 0.5),
    ("john-carmack", "jensen-huang", 0.5),
    ("jensen-huang", "jeff-dean", 0.5),
    ("jeff-dean", "jensen-huang", 0.5),

    // Product vision
    ("steve-jobs", "alan-kay", 0.5),
    ("alan-kay", "steve-jobs", 0.5),

    // Open source
    ("linus-torvalds", "ken-thompson", 0.6),
    ("ken-thompson", "linus-torvalds", 0.6),
    ("linus-torvalds", "guido-van-rossum", 0.4),
    ("guido-van-rossum", "linus-torvalds", 0.4),

    // NLP/QA pioneers
    ("dave-ferrucci", "ilya-sutskever", 0.5),
    ("ilya-sutskever", "dave-ferrucci", 0.5),

    // Practical vs pure math tension
    ("donald-knuth", "john-carmack", 0.4),
    ("john-carmack", "donald-knuth", 0.4),

    // LoRA and efficiency
    ("edward-hu", "hugo-touvron", 0.6),
    ("hugo-touvron", "edward-hu", 0.6),

    // Free energy meets AI
    ("karl-friston", "geoffrey-hinton", 0.5),
    ("geoffrey-hinton", "karl-friston", 0.5),

    // Polymath connections
    ("leonardo-da-vinci", "buckminster-fuller", 0.6),
    ("buckminster-fuller", "leonardo-da-vinci", 0.6),

    // Behaviorism lineage
    ("ivan-pavlov", "bf-skinner", 0.7),
    ("bf-skinner", "ivan-pavlov", 0.7),

    // Neuroscience lineage
    ("santiago-ramon-y-cajal", "donald-hebb", 0.5),
    ("donald-hebb", "santiago-ramon-y-cajal", 0.5),

    // The Assembler orchestrates all
    ("the-assembler", "j-robert-oppenheimer", 0.6),
    ("j-robert-oppenheimer", "the-assembler", 0.6),
];

/// Interaction matrix for mind relationships
pub struct InteractionMatrix {
    /// Sparse representation: only non-default interactions stored
    interactions: HashMap<(MindId, MindId), f32>,
}

impl InteractionMatrix {
    /// Create a new interaction matrix
    pub fn new() -> Self {
        let mut matrix = Self {
            interactions: HashMap::new(),
        };

        // Load notable interactions
        for &(mind_a, mind_b, weight) in NOTABLE_INTERACTIONS {
            matrix.interactions.insert((mind_a, mind_b), weight);
        }

        matrix
    }

    /// Get interaction strength between two minds
    pub fn get(&self, mind_a: &str, mind_b: &str) -> f32 {
        if mind_a == mind_b {
            return 1.0; // Self-confidence
        }

        // Check explicit interactions first
        // Need to find the static str keys
        for ((a, b), weight) in &self.interactions {
            if *a == mind_a && *b == mind_b {
                return *weight;
            }
        }

        // Fall back to computed base interaction
        compute_base_interaction(mind_a, mind_b)
    }

    /// Set interaction strength between two minds
    pub fn set(&mut self, mind_a: MindId, mind_b: MindId, weight: f32, symmetric: bool) {
        self.interactions.insert((mind_a, mind_b), weight);
        if symmetric {
            self.interactions.insert((mind_b, mind_a), weight);
        }
    }

    /// Get all interactions for a specific mind (excluding self)
    pub fn get_mind_interactions(&self, mind_id: &str) -> Vec<(&str, f32)> {
        MIND_IDS.iter()
            .filter(|&&id| id != mind_id)
            .map(|&id| (id, self.get(mind_id, id)))
            .collect()
    }
}

impl Default for InteractionMatrix {
    fn default() -> Self {
        Self::new()
    }
}

/// Compute base interaction between two minds based on domain overlap and vector similarity
pub fn compute_base_interaction(mind_a: &str, mind_b: &str) -> f32 {
    if mind_a == mind_b {
        return 1.0;
    }

    // Check domain group overlap
    let mut shared_groups = 0;
    let mut total_groups = 0;

    for (_, members) in DOMAIN_GROUPS {
        let a_in = members.contains(&mind_a);
        let b_in = members.contains(&mind_b);
        if a_in || b_in {
            total_groups += 1;
            if a_in && b_in {
                shared_groups += 1;
            }
        }
    }

    // Compute vector similarity
    let vec_a = get_mind_vector(mind_a);
    let vec_b = get_mind_vector(mind_b);

    if let (Some(va), Some(vb)) = (vec_a, vec_b) {
        let similarity = cosine_similarity(va, vb);

        // Combine group overlap and vector similarity
        let group_factor = if total_groups > 0 {
            shared_groups as f32 / total_groups as f32
        } else {
            0.0
        };

        0.1 + (group_factor * 0.2) + (similarity * 0.3)
    } else {
        // Fallback based on groups only
        if total_groups > 0 && shared_groups > 0 {
            0.1 + (shared_groups as f32 / total_groups as f32) * 0.2
        } else {
            0.1 // Weak base connection
        }
    }
}

/// Get minds with strongest positive interactions
pub fn get_strongest_allies(mind_id: &str, top_k: usize) -> Vec<(MindId, f32)> {
    let matrix = InteractionMatrix::new();
    let mut interactions: Vec<_> = matrix.get_mind_interactions(mind_id)
        .into_iter()
        .filter(|(_, w)| *w > 0.0)
        .map(|(id, w)| {
            // Find the static MindId
            MIND_IDS.iter().find(|&&mid| mid == id).map(|&mid| (mid, w)).unwrap()
        })
        .collect();

    interactions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    interactions.truncate(top_k);
    interactions
}

/// Get minds with strongest negative interactions (productive tensions)
pub fn get_productive_tensions(mind_id: &str, top_k: usize) -> Vec<(MindId, f32)> {
    let matrix = InteractionMatrix::new();
    let mut interactions: Vec<_> = matrix.get_mind_interactions(mind_id)
        .into_iter()
        .filter(|(_, w)| *w < 0.0)
        .map(|(id, w)| {
            MIND_IDS.iter().find(|&&mid| mid == id).map(|&mid| (mid, w)).unwrap()
        })
        .collect();

    interactions.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    interactions.truncate(top_k);
    interactions
}

/// Compute total interaction energy for a set of activated minds
/// Higher energy = more synergistic combination
/// Negative energy = tension (can still be productive)
pub fn compute_interaction_energy(activated_minds: &[&str]) -> f32 {
    let matrix = InteractionMatrix::new();
    let n = activated_minds.len();

    if n < 2 {
        return 0.0;
    }

    let mut energy = 0.0;
    for i in 0..n {
        for j in (i + 1)..n {
            energy += matrix.get(activated_minds[i], activated_minds[j]);
        }
    }

    // Normalize by number of pairs
    let pairs = (n * (n - 1)) / 2;
    energy / pairs as f32
}

/// Apply interaction effects to activation weights
/// Minds that interact positively reinforce each other
/// Minds that interact negatively create productive tension
pub fn apply_interaction_effects(
    activations: &HashMap<MindId, f32>,
    interaction_weight: f32,
) -> HashMap<MindId, f32> {
    let matrix = InteractionMatrix::new();
    let mind_ids: Vec<_> = activations.keys().cloned().collect();
    let mut result = HashMap::new();

    for &mind_a in &mind_ids {
        let mut adjusted_weight = activations[mind_a];

        for &mind_b in &mind_ids {
            if mind_a != mind_b {
                let interaction = matrix.get(mind_a, mind_b);
                let other_weight = activations[mind_b];

                // Interaction effect scales with both weights
                adjusted_weight += interaction * other_weight * activations[mind_a] * interaction_weight;
            }
        }

        result.insert(mind_a, adjusted_weight.max(0.0));
    }

    result
}

/// Find optimal complement minds for a given set
/// Returns minds that would maximize interaction energy
pub fn find_complement_minds(
    current_minds: &[&str],
    num_to_add: usize,
) -> Vec<(MindId, f32)> {
    let current_energy = compute_interaction_energy(current_minds);

    let mut gains: Vec<_> = MIND_IDS.iter()
        .filter(|&&id| !current_minds.contains(&id))
        .map(|&candidate| {
            let mut new_set: Vec<_> = current_minds.to_vec();
            new_set.push(candidate);
            let new_energy = compute_interaction_energy(&new_set);
            (candidate, new_energy - current_energy)
        })
        .collect();

    gains.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    gains.truncate(num_to_add);
    gains
}

/// Find minds that would create productive tension with current set
pub fn find_tension_minds(
    current_minds: &[&str],
    num_to_add: usize,
) -> Vec<(MindId, f32)> {
    let matrix = InteractionMatrix::new();

    let mut tensions: Vec<_> = MIND_IDS.iter()
        .filter(|&&id| !current_minds.contains(&id))
        .map(|&candidate| {
            let mut total_tension = 0.0f32;
            for &current in current_minds {
                let interaction = matrix.get(current, candidate);
                if interaction < 0.0 {
                    total_tension += interaction.abs();
                }
            }
            (candidate, total_tension)
        })
        .filter(|(_, t)| *t > 0.0)
        .collect();

    tensions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    tensions.truncate(num_to_add);
    tensions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_self_interaction() {
        let matrix = InteractionMatrix::new();
        assert_eq!(matrix.get("richard-feynman", "richard-feynman"), 1.0);
    }

    #[test]
    fn test_notable_interaction() {
        let matrix = InteractionMatrix::new();
        // Unix creators synergy
        let interaction = matrix.get("ken-thompson", "dennis-ritchie");
        assert!((interaction - 0.9).abs() < 0.01);
    }

    #[test]
    fn test_tension_interaction() {
        let matrix = InteractionMatrix::new();
        // Casey vs Bjarne tension
        let interaction = matrix.get("casey-muratori", "bjarne-stroustrup");
        assert!(interaction < 0.0);
    }

    #[test]
    fn test_base_interaction() {
        // Two minds from same domain group
        let interaction = compute_base_interaction("geoffrey-hinton", "yann-lecun");
        // Should be higher than base (0.1) due to domain overlap
        assert!(interaction > 0.1);
    }

    #[test]
    fn test_interaction_energy() {
        // Performance minds should have high synergy
        let energy = compute_interaction_energy(&["john-carmack", "mike-acton", "casey-muratori"]);
        assert!(energy > 0.5);
    }

    #[test]
    fn test_get_strongest_allies() {
        let allies = get_strongest_allies("geoffrey-hinton", 3);
        assert!(!allies.is_empty());
        // Deep learning pioneers should be allies
        let ally_ids: Vec<_> = allies.iter().map(|(id, _)| *id).collect();
        assert!(ally_ids.contains(&"yann-lecun") || ally_ids.contains(&"yoshua-bengio"));
    }
}
