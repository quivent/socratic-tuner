//! Genius Matrix - Semantic embedding of famous minds
//!
//! 64 minds × 64 dimensions = a queryable space of genius archetypes
//! Dimensions are meaningful characteristics, weights are heuristic (to be calibrated)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Number of genius minds to embed
pub const NUM_MINDS: usize = 64;

/// Number of semantic dimensions
pub const NUM_DIMENSIONS: usize = 64;

/// A semantic dimension that characterizes genius minds
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dimension {
    pub id: usize,
    pub name: String,
    pub description: String,
    /// Opposite pole (for bipolar dimensions)
    pub opposite: Option<String>,
}

/// A genius mind with its dimensional embedding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeniusMind {
    pub id: usize,
    pub name: String,
    pub slug: String,  // e.g., "richard-feynman"
    pub era: String,
    pub domain: Vec<String>,
    /// Embedding: weights for each dimension [0.0 - 1.0]
    pub embedding: Vec<f32>,
}

/// The full genius matrix
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeniusMatrix {
    pub dimensions: Vec<Dimension>,
    pub minds: Vec<GeniusMind>,
    /// Version for calibration tracking
    pub version: u32,
    /// Calibration notes
    pub notes: Vec<String>,
}

impl GeniusMatrix {
    /// Create initial matrix with heuristic dimensions and weights
    pub fn new_heuristic() -> Self {
        let dimensions = Self::initial_dimensions();
        let minds = Self::initial_minds(&dimensions);

        Self {
            dimensions,
            minds,
            version: 1,
            notes: vec!["Initial heuristic encoding - needs calibration".to_string()],
        }
    }

    /// Define the initial 64 dimensions (to be refined through calibration)
    fn initial_dimensions() -> Vec<Dimension> {
        let dim_specs = [
            // Cognitive Style (0-15)
            ("mathematical_rigor", "Preference for formal mathematical reasoning", Some("intuitive_informal")),
            ("visual_spatial", "Thinks in images, diagrams, spatial relationships", Some("verbal_symbolic")),
            ("first_principles", "Reasons from fundamentals, questions assumptions", Some("builds_on_existing")),
            ("analogical", "Uses analogies and metaphors to explain/discover", Some("literal_direct")),
            ("systems_thinking", "Sees interconnections, emergent properties", Some("reductionist")),
            ("abstract_concrete", "Prefers abstract theory vs concrete examples", None),
            ("synthetic_analytic", "Combines ideas vs breaks them apart", None),
            ("divergent_convergent", "Generates many ideas vs focuses on one", None),
            ("intuitive_deliberate", "Relies on intuition vs careful analysis", None),
            ("pattern_recognition", "Spots patterns across domains", None),
            ("mental_simulation", "Runs thought experiments", None),
            ("probabilistic", "Thinks in probabilities and uncertainty", Some("deterministic")),
            ("temporal_reasoning", "Considers time, history, evolution", None),
            ("counterfactual", "Explores what-ifs and alternatives", None),
            ("meta_cognitive", "Thinks about thinking", None),
            ("embodied", "Connects knowledge to physical/sensory experience", None),

            // Domain Expertise (16-31)
            ("physics_depth", "Deep knowledge of physics", None),
            ("mathematics_depth", "Deep knowledge of mathematics", None),
            ("computer_science", "Deep knowledge of CS/algorithms", None),
            ("neuroscience", "Deep knowledge of brain/cognition", None),
            ("philosophy", "Deep knowledge of philosophy", None),
            ("biology", "Deep knowledge of biology/evolution", None),
            ("engineering", "Practical engineering/building skills", None),
            ("psychology", "Understanding of human behavior", None),
            ("economics", "Understanding of economics/incentives", None),
            ("art_aesthetics", "Appreciation of beauty/design", None),
            ("language_linguistics", "Deep knowledge of language", None),
            ("history", "Deep knowledge of history", None),
            ("chemistry", "Deep knowledge of chemistry", None),
            ("information_theory", "Understanding of information/entropy", None),
            ("complexity_science", "Understanding of complex systems", None),
            ("cross_disciplinary", "Bridges multiple fields", None),

            // Methodology (32-47)
            ("experimental", "Conducts experiments, empirical testing", Some("theoretical")),
            ("formal_proof", "Prefers rigorous mathematical proof", None),
            ("simulation", "Uses computational simulation", None),
            ("observation", "Careful observation of phenomena", None),
            ("invention", "Creates new tools/devices/methods", None),
            ("critique", "Critically analyzes existing ideas", None),
            ("synthesis", "Combines existing ideas into new wholes", None),
            ("simplification", "Seeks elegant simplicity", Some("embraces_complexity")),
            ("formalization", "Makes implicit knowledge explicit", None),
            ("iteration", "Refines through repeated cycles", None),
            ("collaboration", "Works with others effectively", Some("solo_genius")),
            ("documentation", "Writes clearly, teaches well", None),
            ("questioning", "Asks deep questions", None),
            ("contrarian", "Challenges conventional wisdom", Some("conventional")),
            ("risk_taking", "Intellectual risk-taking", Some("cautious")),
            ("persistence", "Long-term focus on hard problems", None),

            // Communication & Impact (48-63)
            ("clarity", "Explains complex ideas simply", None),
            ("technical_writing", "Precise technical communication", None),
            ("storytelling", "Uses narrative to convey ideas", None),
            ("teaching", "Effective at teaching others", None),
            ("inspiration", "Inspires others to pursue ideas", None),
            ("debate", "Effective in intellectual debate", None),
            ("popularization", "Makes ideas accessible to public", None),
            ("mentorship", "Develops other thinkers", None),
            ("institution_building", "Creates lasting organizations", None),
            ("paradigm_shifting", "Changes how fields think", None),
            ("practical_impact", "Ideas have real-world application", None),
            ("aesthetic_impact", "Ideas have beauty/elegance", None),
            ("ethical_consideration", "Considers moral implications", None),
            ("humility", "Acknowledges limits of knowledge", Some("arrogant")),
            ("humor", "Uses humor in communication", None),
            ("provocation", "Deliberately provocative/challenging", None),
        ];

        dim_specs
            .iter()
            .enumerate()
            .map(|(id, (name, desc, opposite))| Dimension {
                id,
                name: name.to_string(),
                description: desc.to_string(),
                opposite: opposite.map(|s| s.to_string()),
            })
            .collect()
    }

    /// Define the initial 64 minds with heuristic embeddings
    fn initial_minds(_dimensions: &[Dimension]) -> Vec<GeniusMind> {
        // Mind definitions with heuristic dimension weights
        // Format: (slug, name, era, domains, key_dimensions_high, key_dimensions_low)
        let mind_specs: Vec<(&str, &str, &str, &[&str], &[usize], &[usize])> = vec![
            // AI & ML Pioneers
            ("geoffrey-hinton", "Geoffrey Hinton", "contemporary", &["AI", "Neural Networks"],
             &[0, 2, 9, 17, 18, 29, 32, 48], &[14, 55]),
            ("yann-lecun", "Yann LeCun", "contemporary", &["AI", "Computer Vision"],
             &[0, 1, 18, 22, 32, 39, 48], &[13]),
            ("yoshua-bengio", "Yoshua Bengio", "contemporary", &["AI", "Deep Learning"],
             &[0, 17, 18, 29, 31, 40, 48], &[]),
            ("ilya-sutskever", "Ilya Sutskever", "contemporary", &["AI", "Language Models"],
             &[0, 2, 9, 18, 29, 44], &[]),
            ("andrej-karpathy", "Andrej Karpathy", "contemporary", &["AI", "Education"],
             &[1, 18, 22, 48, 50, 51, 54], &[]),
            ("demis-hassabis", "Demis Hassabis", "contemporary", &["AI", "Games", "Neuroscience"],
             &[4, 18, 19, 31, 37, 56, 57], &[]),

            // Computer Science
            ("alan-turing", "Alan Turing", "20th_century", &["CS", "Mathematics", "AI"],
             &[0, 2, 6, 10, 17, 18, 29, 33, 56], &[47, 54]),
            ("claude-shannon", "Claude Shannon", "20th_century", &["Information Theory", "Mathematics"],
             &[0, 2, 6, 9, 17, 22, 29, 33, 37, 58], &[]),
            ("john-von-neumann", "John von Neumann", "20th_century", &["Mathematics", "CS", "Physics"],
             &[0, 2, 5, 10, 17, 18, 22, 29, 31, 33], &[61]),
            ("donald-knuth", "Donald Knuth", "contemporary", &["CS", "Mathematics", "Typography"],
             &[0, 17, 18, 22, 33, 37, 38, 43, 49, 58], &[]),
            ("ken-thompson", "Ken Thompson", "contemporary", &["Systems", "Programming"],
             &[18, 22, 36, 37, 40, 57], &[49, 54]),
            ("dennis-ritchie", "Dennis Ritchie", "20th_century", &["Systems", "Programming"],
             &[18, 22, 36, 37, 57], &[54]),
            ("linus-torvalds", "Linus Torvalds", "contemporary", &["Systems", "Open Source"],
             &[18, 22, 36, 40, 43, 45, 57], &[61, 63]),
            ("edsger-dijkstra", "Edsger Dijkstra", "20th_century", &["CS", "Algorithms"],
             &[0, 2, 17, 18, 33, 37, 43, 49, 63], &[40, 54]),

            // Physics
            ("richard-feynman", "Richard Feynman", "20th_century", &["Physics", "Education"],
             &[1, 2, 3, 10, 16, 32, 37, 48, 50, 51, 62], &[]),
            ("albert-einstein", "Albert Einstein", "20th_century", &["Physics", "Philosophy"],
             &[1, 2, 5, 10, 11, 16, 20, 43, 56, 60], &[32, 40]),
            ("niels-bohr", "Niels Bohr", "20th_century", &["Physics", "Philosophy"],
             &[2, 5, 10, 11, 16, 20, 40, 53, 55], &[37]),
            ("werner-heisenberg", "Werner Heisenberg", "20th_century", &["Physics"],
             &[0, 5, 10, 11, 16, 17, 33], &[]),
            ("paul-dirac", "Paul Dirac", "20th_century", &["Physics", "Mathematics"],
             &[0, 5, 17, 33, 37, 58], &[48, 54, 62]),
            ("john-wheeler", "John Wheeler", "20th_century", &["Physics", "Cosmology"],
             &[1, 3, 10, 13, 16, 50, 51, 56], &[]),
            ("murray-gell-mann", "Murray Gell-Mann", "20th_century", &["Physics", "Complexity"],
             &[0, 9, 16, 17, 30, 31], &[61]),

            // Mathematics
            ("kurt-godel", "Kurt Gödel", "20th_century", &["Mathematics", "Logic"],
             &[0, 2, 5, 14, 17, 20, 33, 56], &[48, 54, 57]),
            ("alan-kay", "Alan Kay", "contemporary", &["CS", "Education", "Design"],
             &[1, 3, 4, 7, 18, 25, 36, 50, 51, 56], &[]),
            ("stephen-wolfram", "Stephen Wolfram", "contemporary", &["Mathematics", "CS", "Physics"],
             &[4, 5, 17, 18, 30, 34, 36, 57], &[40, 61]),
            ("terence-tao", "Terence Tao", "contemporary", &["Mathematics"],
             &[0, 7, 17, 31, 33, 40, 43, 48], &[]),

            // Neuroscience & Cognitive Science
            ("david-marr", "David Marr", "20th_century", &["Neuroscience", "Vision", "CS"],
             &[1, 2, 4, 5, 19, 33, 38], &[]),
            ("karl-friston", "Karl Friston", "contemporary", &["Neuroscience", "Physics"],
             &[0, 4, 5, 16, 19, 29, 33, 38], &[48, 54]),
            ("terrence-sejnowski", "Terrence Sejnowski", "contemporary", &["Neuroscience", "AI"],
             &[4, 19, 29, 31, 32, 40], &[]),
            ("michael-gazzaniga", "Michael Gazzaniga", "contemporary", &["Neuroscience", "Psychology"],
             &[19, 23, 32, 35, 48, 54], &[]),
            ("antonio-damasio", "Antonio Damasio", "contemporary", &["Neuroscience", "Emotion"],
             &[15, 19, 23, 48, 50, 60], &[]),
            ("eric-kandel", "Eric Kandel", "contemporary", &["Neuroscience", "Memory"],
             &[19, 21, 32, 43, 48, 55], &[]),

            // Philosophy
            ("daniel-dennett", "Daniel Dennett", "contemporary", &["Philosophy", "Cognitive Science"],
             &[3, 4, 14, 20, 35, 48, 50, 53, 62], &[]),
            ("douglas-hofstadter", "Douglas Hofstadter", "contemporary", &["Cognitive Science", "AI"],
             &[3, 6, 9, 14, 18, 20, 50, 58], &[]),
            ("david-chalmers", "David Chalmers", "contemporary", &["Philosophy", "Consciousness"],
             &[2, 5, 13, 14, 20, 35, 53], &[57]),
            ("thomas-kuhn", "Thomas Kuhn", "20th_century", &["Philosophy", "History of Science"],
             &[12, 14, 20, 27, 35, 56], &[32]),
            ("karl-popper", "Karl Popper", "20th_century", &["Philosophy", "Science"],
             &[2, 14, 20, 32, 35, 43, 56], &[]),

            // Engineers & Inventors
            ("nikola-tesla", "Nikola Tesla", "19th_century", &["Engineering", "Physics"],
             &[1, 7, 10, 16, 22, 36, 44, 57], &[40, 49]),
            ("buckminster-fuller", "Buckminster Fuller", "20th_century", &["Design", "Systems"],
             &[1, 3, 4, 7, 22, 25, 36, 50, 56, 57], &[0]),

            // Contemporary Tech
            ("jeff-dean", "Jeff Dean", "contemporary", &["Systems", "AI"],
             &[18, 22, 37, 40, 57], &[]),
            ("chris-lattner", "Chris Lattner", "contemporary", &["Compilers", "Programming Languages"],
             &[18, 22, 36, 37, 40, 48], &[]),
            ("john-carmack", "John Carmack", "contemporary", &["Graphics", "Games", "VR"],
             &[1, 18, 22, 32, 36, 43, 57], &[]),
            ("fabrice-bellard", "Fabrice Bellard", "contemporary", &["Systems", "Compression"],
             &[18, 22, 36, 37, 57], &[48, 54]),
            ("george-hotz", "George Hotz", "contemporary", &["Hacking", "AI", "Autonomy"],
             &[18, 22, 36, 43, 44, 45, 63], &[61]),

            // Biology & Evolution
            ("charles-darwin", "Charles Darwin", "19th_century", &["Biology", "Evolution"],
             &[9, 12, 21, 27, 32, 35, 43, 61], &[0]),
            ("francis-crick", "Francis Crick", "20th_century", &["Biology", "Neuroscience"],
             &[2, 9, 19, 21, 31, 32, 44], &[]),
            ("sydney-brenner", "Sydney Brenner", "20th_century", &["Biology", "Genetics"],
             &[2, 21, 32, 36, 44, 62], &[]),

            // Psychology & Behavior
            ("bf-skinner", "B.F. Skinner", "20th_century", &["Psychology", "Behaviorism"],
             &[2, 23, 32, 37, 38, 43, 57], &[8, 14]),
            ("daniel-kahneman", "Daniel Kahneman", "contemporary", &["Psychology", "Economics"],
             &[8, 11, 23, 24, 32, 48, 60], &[]),
            ("amos-tversky", "Amos Tversky", "20th_century", &["Psychology", "Decision Making"],
             &[0, 11, 17, 23, 32, 40], &[]),

            // Educators & Communicators
            ("carl-sagan", "Carl Sagan", "20th_century", &["Astronomy", "Communication"],
             &[3, 16, 48, 50, 51, 54, 60], &[0]),
            ("neil-degrasse-tyson", "Neil deGrasse Tyson", "contemporary", &["Astronomy", "Communication"],
             &[3, 16, 48, 50, 51, 54, 62], &[0, 33]),
            ("steven-pinker", "Steven Pinker", "contemporary", &["Psychology", "Linguistics"],
             &[23, 26, 48, 49, 50, 53, 54], &[]),

            // Economics & Game Theory
            ("john-nash", "John Nash", "20th_century", &["Mathematics", "Game Theory"],
             &[0, 5, 17, 24, 33], &[40, 48]),
            ("herbert-simon", "Herbert Simon", "20th_century", &["AI", "Economics", "Psychology"],
             &[4, 14, 18, 23, 24, 30, 31, 38], &[]),

            // Systems & Complexity
            ("norbert-wiener", "Norbert Wiener", "20th_century", &["Cybernetics", "Mathematics"],
             &[0, 4, 17, 22, 29, 30, 60], &[]),
            ("warren-mcculloch", "Warren McCulloch", "20th_century", &["Neuroscience", "Cybernetics"],
             &[4, 5, 19, 29, 30, 33], &[]),

            // Additional Geniuses
            ("ada-lovelace", "Ada Lovelace", "19th_century", &["Mathematics", "Computing"],
             &[1, 5, 10, 17, 18, 56], &[]),
            ("marvin-minsky", "Marvin Minsky", "20th_century", &["AI", "Cognitive Science"],
             &[2, 4, 7, 14, 18, 19, 35, 55, 56], &[]),
            ("seymour-papert", "Seymour Papert", "20th_century", &["AI", "Education"],
             &[3, 14, 15, 18, 50, 51], &[]),
            ("christopher-alexander", "Christopher Alexander", "contemporary", &["Architecture", "Patterns"],
             &[1, 4, 9, 25, 38, 50, 58], &[]),
            ("edward-tufte", "Edward Tufte", "contemporary", &["Visualization", "Design"],
             &[1, 25, 48, 49, 58], &[]),
            ("donald-norman", "Donald Norman", "contemporary", &["Design", "Psychology"],
             &[15, 23, 25, 48, 57, 60], &[]),
            ("grace-hopper", "Grace Hopper", "20th_century", &["Computing", "Programming"],
             &[18, 22, 36, 48, 50, 51, 56, 57], &[]),
            ("barbara-liskov", "Barbara Liskov", "contemporary", &["CS", "Programming Languages"],
             &[0, 2, 18, 33, 38, 40, 49], &[]),
        ];

        mind_specs
            .into_iter()
            .enumerate()
            .map(|(id, (slug, name, era, domains, high_dims, low_dims))| {
                // Start with baseline 0.3 for all dimensions
                let mut embedding = vec![0.3f32; NUM_DIMENSIONS];

                // Set high dimensions to 0.8-0.95
                for &dim in high_dims {
                    if dim < NUM_DIMENSIONS {
                        embedding[dim] = 0.8 + (id as f32 * 0.01) % 0.15;
                    }
                }

                // Set low dimensions to 0.1-0.2
                for &dim in low_dims {
                    if dim < NUM_DIMENSIONS {
                        embedding[dim] = 0.1 + (id as f32 * 0.01) % 0.1;
                    }
                }

                GeniusMind {
                    id,
                    name: name.to_string(),
                    slug: slug.to_string(),
                    era: era.to_string(),
                    domain: domains.iter().map(|s| s.to_string()).collect(),
                    embedding,
                }
            })
            .collect()
    }

    /// Query the matrix with a dimension weight vector
    /// Returns minds sorted by similarity (highest first)
    pub fn query(&self, query_weights: &[f32], top_k: usize) -> Vec<(usize, f32, &GeniusMind)> {
        let mut scores: Vec<(usize, f32)> = self.minds
            .iter()
            .enumerate()
            .map(|(idx, mind)| {
                let similarity = cosine_similarity(&mind.embedding, query_weights);
                (idx, similarity)
            })
            .collect();

        // Sort by similarity descending
        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        scores
            .into_iter()
            .take(top_k)
            .map(|(idx, score)| (idx, score, &self.minds[idx]))
            .collect()
    }

    /// Query by dimension names with weights
    pub fn query_by_names(&self, dimension_weights: &HashMap<String, f32>, top_k: usize) -> Vec<(usize, f32, &GeniusMind)> {
        let mut query = vec![0.0f32; NUM_DIMENSIONS];

        for (name, weight) in dimension_weights {
            if let Some(dim) = self.dimensions.iter().find(|d| &d.name == name) {
                query[dim.id] = *weight;
            }
        }

        self.query(&query, top_k)
    }

    /// Get the embedding for a specific mind
    pub fn get_mind(&self, slug: &str) -> Option<&GeniusMind> {
        self.minds.iter().find(|m| m.slug == slug)
    }

    /// Get a dimension by name
    pub fn get_dimension(&self, name: &str) -> Option<&Dimension> {
        self.dimensions.iter().find(|d| d.name == name)
    }

    /// Export as 2D matrix for visualization
    pub fn as_matrix(&self) -> Vec<Vec<f32>> {
        self.minds.iter().map(|m| m.embedding.clone()).collect()
    }
}

/// Cosine similarity between two vectors
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a > 0.0 && norm_b > 0.0 {
        dot / (norm_a * norm_b)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_matrix() {
        let matrix = GeniusMatrix::new_heuristic();
        assert_eq!(matrix.dimensions.len(), NUM_DIMENSIONS);
        assert_eq!(matrix.minds.len(), 64);
    }

    #[test]
    fn test_query_feynman() {
        let matrix = GeniusMatrix::new_heuristic();

        // Query for visual, first-principles, teaching
        let mut query = HashMap::new();
        query.insert("visual_spatial".to_string(), 0.9);
        query.insert("first_principles".to_string(), 0.9);
        query.insert("teaching".to_string(), 0.9);
        query.insert("clarity".to_string(), 0.9);

        let results = matrix.query_by_names(&query, 5);

        // Feynman should be in top results
        let feynman_in_top = results.iter().any(|(_, _, m)| m.slug == "richard-feynman");
        assert!(feynman_in_top, "Feynman should appear for visual/teaching query");
    }

    #[test]
    fn test_query_mathematician() {
        let matrix = GeniusMatrix::new_heuristic();

        // Query for pure mathematics
        let mut query = HashMap::new();
        query.insert("mathematical_rigor".to_string(), 1.0);
        query.insert("formal_proof".to_string(), 1.0);
        query.insert("mathematics_depth".to_string(), 1.0);

        let results = matrix.query_by_names(&query, 5);

        // Should get mathematicians
        println!("Top mathematicians: {:?}", results.iter().map(|(_, s, m)| (&m.name, s)).collect::<Vec<_>>());
    }
}
