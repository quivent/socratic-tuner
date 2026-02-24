//! Mind-Matrix Parameter Definitions
//!
//! 32-dimensional parameter space for routing queries to appropriate minds.
//!
//! Dimensions 0-4: Cognitive style parameters
//! Dimensions 5-31: Domain embeddings
//!
//! All values are in range [-1, 1]

pub use crate::math::cosine_similarity;
use std::collections::HashMap;

/// Type alias for mind identifiers
pub type MindId = &'static str;

/// 32-dimensional vector for a mind's embedding
pub type MindVector = [f32; 32];

/// Parameter dimension metadata
#[derive(Debug, Clone)]
pub struct ParamDimension {
    pub name: &'static str,
    pub description: &'static str,
    pub low_label: &'static str,
    pub high_label: &'static str,
}

macro_rules! domain_dim {
    ($name:literal, $desc:literal, $short:literal) => {
        ParamDimension {
            name: concat!("domain_", $name),
            description: $desc,
            low_label: concat!("Not ", $short),
            high_label: concat!("Core ", $short),
        }
    };
}

/// All 32 parameter dimensions
pub const PARAM_DIMENSIONS: [ParamDimension; 32] = [
    // === Cognitive Style Parameters (0-4) ===
    ParamDimension {
        name: "empirical_theoretical",
        description: "Preference for empirical observation vs theoretical framework",
        low_label: "Theoretical/Abstract",
        high_label: "Empirical/Experimental",
    },
    ParamDimension {
        name: "concrete_abstract",
        description: "Concrete implementation focus vs abstract conceptualization",
        low_label: "Abstract/Conceptual",
        high_label: "Concrete/Practical",
    },
    ParamDimension {
        name: "questioning_declarative",
        description: "Teaching through questions vs declarative explanation",
        low_label: "Declarative/Didactic",
        high_label: "Questioning/Socratic",
    },
    ParamDimension {
        name: "reductionist_holistic",
        description: "Breaking down to parts vs seeing whole systems",
        low_label: "Reductionist",
        high_label: "Holistic/Systems",
    },
    ParamDimension {
        name: "builder_theorist",
        description: "Preference for building/creating vs theorizing",
        low_label: "Theorist/Analyst",
        high_label: "Builder/Creator",
    },
    // === Domain Embeddings (5-31) ===
    domain_dim!("physics", "Physics and physical sciences", "physics"),
    domain_dim!("mathematics", "Mathematics and formal systems", "math"),
    domain_dim!("computer_science", "Computer science theory", "CS"),
    domain_dim!("ai_ml", "AI and machine learning", "AI/ML"),
    domain_dim!("neuroscience", "Neuroscience and brain science", "neuro"),
    domain_dim!("psychology", "Psychology and cognitive science", "psych"),
    domain_dim!("philosophy", "Philosophy and epistemology", "philosophy"),
    domain_dim!("engineering", "Engineering and applied science", "engineering"),
    domain_dim!("systems", "Systems programming and OS", "systems"),
    domain_dim!("programming_languages", "Programming languages and compilers", "PL"),
    domain_dim!("graphics", "3D graphics and visualization", "graphics"),
    domain_dim!("performance", "Performance engineering and optimization", "perf"),
    domain_dim!("education", "Education and pedagogy", "education"),
    domain_dim!("information_theory", "Information theory and communication", "info theory"),
    domain_dim!("game_theory", "Game theory and economics", "game theory"),
    domain_dim!("biology", "Biology and life sciences", "biology"),
    domain_dim!("chemistry", "Chemistry and materials", "chemistry"),
    domain_dim!("design", "Design and architecture", "design"),
    domain_dim!("business", "Business and entrepreneurship", "business"),
    domain_dim!("open_source", "Open source and community", "open source"),
    domain_dim!("cybernetics", "Cybernetics and control systems", "cybernetics"),
    domain_dim!("logic", "Logic and formal reasoning", "logic"),
    domain_dim!("linguistics", "Linguistics and language", "linguistics"),
    domain_dim!("art", "Art and creativity", "art"),
    domain_dim!("vision", "Computer vision and perception", "vision"),
    domain_dim!("nlp", "Natural language processing", "NLP"),
    domain_dim!("hardware", "Hardware and architecture", "hardware"),
];

/// All 64 mind IDs
pub const MIND_IDS: [MindId; 64] = [
    "ada-lovelace",
    "alan-kay",
    "alan-turing",
    "albert-einstein",
    "andrej-karpathy",

    "bf-skinner",
    "bjarne-stroustrup",
    "brendan-gregg",
    "buckminster-fuller",
    "casey-muratori",
    "chris-lattner",
    "christopher-alexander",
    "claude-shannon",
    "daniel-dennett",
    "dave-ferrucci",
    "david-marr",
    "demis-hassabis",
    "dennis-ritchie",
    "donald-hebb",
    "donald-knuth",
    "douglas-hofstadter",
    "edward-hu",
    "elon-musk",
    "eric-kandel",
    "fabrice-bellard",
    "fei-fei-li",
    "geoffrey-hinton",
    "george-hotz",
    "grace-hopper",
    "guido-van-rossum",
    "herbert-simon",

    "ilya-sutskever",
    "ivan-pavlov",
    "j-robert-oppenheimer",

    "jeff-dean",
    "jensen-huang",
    "john-carmack",
    "john-mccarthy",
    "john-nash",
    "john-von-neumann",
    "karl-friston",
    "ken-thompson",
    "kurt-godel",
    "leonardo-da-vinci",
    "linus-torvalds",

    "marie-curie",
    "martin-thompson",
    "marvin-minsky",
    "michael-hasselmo",
    "mike-acton",
    "mikhail-bakhtin",
    "nikola-tesla",
    "norbert-wiener",
    "paulo-freire",
    "richard-feynman",
    "santiago-ramon-y-cajal",
    "seymour-cray",
    "socrates",
    "steve-jobs",
    "terrence-sejnowski",

    "thomas-kuhn",
    "warren-mcculloch",
    "yann-lecun",
    "yoshua-bengio",
];

/// 32-dimensional vectors for all 64 minds.
///
/// Format: [
///   empirical_theoretical, concrete_abstract, questioning_declarative,
///   reductionist_holistic, builder_theorist,
///   physics, math, cs, ai_ml, neuro, psych, philosophy, engineering,
///   systems, pl, graphics, performance, education, info_theory, game_theory,
///   biology, chemistry, design, business, open_source, cybernetics, logic,
///   linguistics, art, vision, nlp, hardware
/// ]
pub const MIND_VECTORS: [(MindId, MindVector); 64] = [
    // === Information Theory & Computing Pioneers ===
    ("ada-lovelace", [
        -0.3, -0.4, -0.2, 0.2, 0.3,  // cognitive
        0.0, 0.7, 0.8, 0.2, 0.0, 0.0, 0.4, 0.3,  // domains
        0.0, 0.2, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.4,
        0.3, 0.0, 0.0, 0.0, 0.0
    ]),

    ("alan-kay", [
        -0.4, -0.2, 0.5, 0.5, 0.7,
        0.0, 0.3, 0.9, 0.3, 0.0, 0.3, 0.3, 0.4,
        0.3, 0.8, 0.0, 0.0, 0.8, 0.0, 0.0,
        0.0, 0.0, 0.6, 0.2, 0.2, 0.0, 0.2,
        0.0, 0.2, 0.0, 0.0, 0.0
    ]),

    ("alan-turing", [
        -0.5, -0.6, 0.1, -0.3, 0.2,
        0.0, 0.9, 0.9, 0.5, 0.1, 0.2, 0.4, 0.2,
        0.0, 0.2, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.1, 0.0, 0.0, 0.0, 0.0, 0.2, 0.9,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("albert-einstein", [
        -0.3, -0.8, 0.3, 0.6, -0.2,
        0.95, 0.7, 0.0, 0.0, 0.0, 0.0, 0.8, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3,
        0.0, 0.2, 0.0, 0.0, 0.0
    ]),

    ("andrej-karpathy", [
        0.4, 0.7, 0.2, -0.1, 0.8,
        0.0, 0.4, 0.6, 0.95, 0.4, 0.1, 0.0, 0.5,
        0.2, 0.5, 0.0, 0.3, 0.9, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.4, 0.6, 0.0, 0.2,
        0.0, 0.0, 0.8, 0.5, 0.3
    ]),

    ("bf-skinner", [
        0.9, 0.5, -0.3, -0.6, 0.2,
        0.0, 0.1, 0.0, 0.3, 0.3, 0.95, 0.2, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.6, 0.0, 0.0,
        0.2, 0.0, 0.0, 0.0, 0.0, 0.1, 0.1,
        0.3, 0.0, 0.0, 0.0, 0.0
    ]),

    ("bjarne-stroustrup", [
        0.2, 0.7, -0.3, -0.2, 0.9,
        0.0, 0.3, 0.8, 0.0, 0.0, 0.0, 0.1, 0.6,
        0.6, 0.95, 0.0, 0.5, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.2, 0.1, 0.2, 0.0, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("brendan-gregg", [
        0.9, 0.9, 0.1, -0.4, 0.7,
        0.0, 0.1, 0.5, 0.0, 0.0, 0.0, 0.0, 0.7,
        0.95, 0.2, 0.0, 0.95, 0.5, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0,
        0.0, 0.0, 0.3, 0.0, 0.2
    ]),

    ("buckminster-fuller", [
        0.1, -0.5, 0.3, 0.95, 0.8,
        0.4, 0.5, 0.0, 0.0, 0.0, 0.1, 0.4, 0.8,
        0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.9, 0.3, 0.0, 0.3, 0.1,
        0.0, 0.5, 0.0, 0.0, 0.0
    ]),

    ("casey-muratori", [
        0.8, 0.95, -0.2, -0.5, 0.95,
        0.0, 0.1, 0.6, 0.0, 0.0, 0.0, 0.0, 0.7,
        0.5, 0.4, 0.9, 0.95, 0.6, 0.0, 0.0,
        0.0, 0.0, 0.2, 0.0, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.2
    ]),

    ("chris-lattner", [
        0.2, 0.6, -0.1, -0.1, 0.95,
        0.0, 0.3, 0.8, 0.5, 0.0, 0.0, 0.0, 0.7,
        0.3, 0.95, 0.0, 0.6, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.2, 0.3, 0.6, 0.0, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.3
    ]),

    ("christopher-alexander", [
        0.3, -0.3, 0.4, 0.9, 0.6,
        0.0, 0.3, 0.3, 0.0, 0.0, 0.3, 0.5, 0.3,
        0.0, 0.3, 0.0, 0.0, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.95, 0.0, 0.1, 0.2, 0.2,
        0.3, 0.6, 0.0, 0.0, 0.0
    ]),

    ("claude-shannon", [
        0.4, 0.0, -0.4, -0.2, 0.5,
        0.1, 0.9, 0.7, 0.2, 0.0, 0.0, 0.1, 0.7,
        0.0, 0.1, 0.0, 0.0, 0.1, 0.95, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.6,
        0.2, 0.0, 0.0, 0.0, 0.0
    ]),

    ("daniel-dennett", [
        -0.4, -0.6, 0.6, 0.3, -0.5,
        0.0, 0.1, 0.3, 0.5, 0.5, 0.6, 0.95, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.3, 0.0, 0.0, 0.0, 0.0, 0.1, 0.5,
        0.5, 0.0, 0.0, 0.2, 0.0
    ]),

    ("dave-ferrucci", [
        0.5, 0.5, 0.2, 0.4, 0.7,
        0.0, 0.2, 0.6, 0.9, 0.1, 0.3, 0.2, 0.5,
        0.1, 0.2, 0.0, 0.2, 0.3, 0.1, 0.0,
        0.0, 0.0, 0.1, 0.4, 0.0, 0.1, 0.4,
        0.3, 0.0, 0.0, 0.9, 0.0
    ]),

    ("david-marr", [
        0.0, -0.4, -0.1, -0.1, -0.2,
        0.2, 0.5, 0.6, 0.4, 0.9, 0.6, 0.3, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0,
        0.1, 0.0, 0.0, 0.0, 0.0, 0.2, 0.3,
        0.0, 0.0, 0.9, 0.0, 0.0
    ]),

    ("demis-hassabis", [
        0.3, 0.3, 0.1, 0.5, 0.7,
        0.1, 0.4, 0.6, 0.95, 0.6, 0.4, 0.2, 0.4,
        0.0, 0.2, 0.0, 0.2, 0.3, 0.3, 0.0,
        0.3, 0.0, 0.2, 0.6, 0.2, 0.1, 0.2,
        0.0, 0.0, 0.3, 0.2, 0.0
    ]),

    ("dennis-ritchie", [
        0.4, 0.8, -0.4, -0.3, 0.95,
        0.0, 0.2, 0.8, 0.0, 0.0, 0.0, 0.0, 0.7,
        0.95, 0.9, 0.0, 0.3, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("donald-hebb", [
        0.8, 0.3, -0.2, -0.2, 0.1,
        0.0, 0.2, 0.1, 0.4, 0.95, 0.7, 0.2, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.5, 0.0, 0.0, 0.0, 0.0, 0.2, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("donald-knuth", [
        0.1, 0.4, -0.5, -0.6, 0.5,
        0.0, 0.95, 0.95, 0.1, 0.0, 0.0, 0.1, 0.3,
        0.1, 0.5, 0.0, 0.3, 0.6, 0.0, 0.0,
        0.0, 0.0, 0.4, 0.0, 0.0, 0.0, 0.6,
        0.3, 0.3, 0.0, 0.0, 0.0
    ]),

    ("douglas-hofstadter", [
        -0.5, -0.7, 0.5, 0.6, -0.4,
        0.0, 0.5, 0.5, 0.6, 0.2, 0.7, 0.8, 0.0,
        0.0, 0.2, 0.0, 0.0, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.7,
        0.5, 0.6, 0.0, 0.1, 0.0
    ]),

    ("edward-hu", [
        0.5, 0.6, -0.2, -0.3, 0.6,
        0.0, 0.5, 0.5, 0.95, 0.0, 0.0, 0.0, 0.4,
        0.0, 0.2, 0.0, 0.4, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.2, 0.4, 0.0, 0.1,
        0.0, 0.0, 0.2, 0.3, 0.0
    ]),

    ("elon-musk", [
        0.3, 0.7, 0.2, 0.4, 0.95,
        0.4, 0.2, 0.3, 0.5, 0.0, 0.0, 0.1, 0.8,
        0.2, 0.1, 0.0, 0.3, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.5, 0.95, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.5
    ]),

    ("eric-kandel", [
        0.95, 0.6, -0.2, -0.5, 0.2,
        0.0, 0.1, 0.0, 0.1, 0.95, 0.5, 0.1, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.7, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("fabrice-bellard", [
        0.6, 0.95, -0.5, -0.5, 0.95,
        0.0, 0.3, 0.7, 0.2, 0.0, 0.0, 0.0, 0.8,
        0.9, 0.4, 0.3, 0.8, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.1,
        0.0, 0.0, 0.2, 0.0, 0.2
    ]),

    ("fei-fei-li", [
        0.6, 0.5, 0.2, 0.3, 0.6,
        0.0, 0.3, 0.5, 0.9, 0.2, 0.3, 0.3, 0.3,
        0.0, 0.1, 0.0, 0.1, 0.7, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.3, 0.3, 0.0, 0.1,
        0.0, 0.0, 0.95, 0.2, 0.0
    ]),

    ("geoffrey-hinton", [
        0.4, 0.2, 0.2, 0.1, 0.5,
        0.1, 0.5, 0.5, 0.95, 0.5, 0.4, 0.2, 0.3,
        0.0, 0.1, 0.0, 0.2, 0.5, 0.0, 0.0,
        0.3, 0.0, 0.0, 0.2, 0.3, 0.1, 0.2,
        0.0, 0.0, 0.5, 0.3, 0.0
    ]),

    ("george-hotz", [
        0.7, 0.95, 0.3, -0.4, 0.95,
        0.0, 0.2, 0.7, 0.7, 0.0, 0.0, 0.0, 0.6,
        0.6, 0.4, 0.2, 0.9, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.1, 0.4, 0.8, 0.0, 0.1,
        0.0, 0.0, 0.5, 0.0, 0.3
    ]),

    ("grace-hopper", [
        0.5, 0.7, 0.1, -0.2, 0.9,
        0.0, 0.4, 0.8, 0.1, 0.0, 0.0, 0.1, 0.6,
        0.3, 0.9, 0.0, 0.2, 0.5, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.3, 0.1, 0.0, 0.2,
        0.3, 0.0, 0.0, 0.2, 0.0
    ]),

    ("guido-van-rossum", [
        0.3, 0.8, -0.2, -0.1, 0.9,
        0.0, 0.2, 0.8, 0.2, 0.0, 0.0, 0.1, 0.5,
        0.3, 0.95, 0.0, 0.2, 0.5, 0.0, 0.0,
        0.0, 0.0, 0.3, 0.1, 0.7, 0.0, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("herbert-simon", [
        0.2, -0.2, 0.2, 0.4, 0.2,
        0.0, 0.4, 0.6, 0.7, 0.1, 0.7, 0.4, 0.2,
        0.0, 0.1, 0.0, 0.0, 0.5, 0.1, 0.5,
        0.0, 0.0, 0.0, 0.4, 0.0, 0.1, 0.4,
        0.0, 0.0, 0.0, 0.2, 0.0
    ]),

    ("ilya-sutskever", [
        0.3, 0.3, 0.1, 0.2, 0.5,
        0.0, 0.6, 0.5, 0.95, 0.2, 0.2, 0.2, 0.3,
        0.0, 0.1, 0.0, 0.3, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.4, 0.3, 0.0, 0.2,
        0.0, 0.0, 0.3, 0.6, 0.0
    ]),

    ("ivan-pavlov", [
        0.95, 0.6, -0.5, -0.7, 0.3,
        0.0, 0.1, 0.0, 0.1, 0.4, 0.8, 0.1, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("j-robert-oppenheimer", [
        0.2, -0.3, 0.2, 0.6, 0.3,
        0.9, 0.5, 0.0, 0.0, 0.0, 0.2, 0.5, 0.4,
        0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.1,
        0.0, 0.0, 0.0, 0.4, 0.0, 0.0, 0.2,
        0.4, 0.3, 0.0, 0.0, 0.0
    ]),

    ("jeff-dean", [
        0.5, 0.7, -0.2, 0.3, 0.9,
        0.0, 0.3, 0.8, 0.7, 0.0, 0.0, 0.0, 0.8,
        0.8, 0.2, 0.0, 0.8, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.5, 0.4, 0.0, 0.1,
        0.0, 0.0, 0.2, 0.2, 0.3
    ]),

    ("jensen-huang", [
        0.4, 0.6, -0.1, 0.4, 0.8,
        0.2, 0.2, 0.5, 0.7, 0.0, 0.0, 0.1, 0.7,
        0.3, 0.1, 0.5, 0.7, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.2, 0.95, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.3, 0.0, 0.9
    ]),

    ("john-carmack", [
        0.7, 0.95, 0.2, -0.4, 0.95,
        0.3, 0.4, 0.7, 0.3, 0.0, 0.0, 0.0, 0.8,
        0.3, 0.3, 0.95, 0.95, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.4, 0.4, 0.0, 0.1,
        0.0, 0.0, 0.3, 0.0, 0.3
    ]),

    ("john-mccarthy", [
        -0.3, -0.4, 0.1, 0.2, 0.6,
        0.0, 0.7, 0.9, 0.9, 0.0, 0.2, 0.4, 0.2,
        0.2, 0.8, 0.0, 0.0, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.1, 0.2, 0.1, 0.7,
        0.3, 0.0, 0.0, 0.2, 0.0
    ]),

    ("john-nash", [
        -0.4, -0.7, -0.3, -0.3, -0.2,
        0.0, 0.95, 0.1, 0.0, 0.0, 0.1, 0.1, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.1, 0.1, 0.95,
        0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.5,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("john-von-neumann", [
        -0.2, -0.5, -0.3, 0.2, 0.4,
        0.6, 0.95, 0.8, 0.3, 0.0, 0.0, 0.2, 0.5,
        0.2, 0.2, 0.0, 0.2, 0.2, 0.2, 0.8,
        0.0, 0.0, 0.0, 0.2, 0.0, 0.1, 0.8,
        0.0, 0.0, 0.0, 0.0, 0.3
    ]),

    ("karl-friston", [
        -0.2, -0.6, -0.1, 0.8, -0.2,
        0.3, 0.5, 0.3, 0.5, 0.9, 0.4, 0.5, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.2, 0.5, 0.0,
        0.4, 0.0, 0.0, 0.0, 0.0, 0.6, 0.2,
        0.0, 0.0, 0.1, 0.0, 0.0
    ]),

    ("ken-thompson", [
        0.5, 0.9, -0.4, -0.4, 0.95,
        0.0, 0.2, 0.8, 0.0, 0.0, 0.0, 0.0, 0.7,
        0.95, 0.7, 0.0, 0.4, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.6, 0.0, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("kurt-godel", [
        -0.8, -0.95, -0.3, -0.6, -0.7,
        0.0, 0.95, 0.4, 0.0, 0.0, 0.0, 0.8, 0.0,
        0.0, 0.1, 0.0, 0.0, 0.1, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.95,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("leonardo-da-vinci", [
        0.5, 0.4, 0.3, 0.9, 0.95,
        0.5, 0.4, 0.0, 0.0, 0.3, 0.2, 0.3, 0.9,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.4, 0.2, 0.9, 0.0, 0.0, 0.0, 0.1,
        0.0, 0.95, 0.5, 0.0, 0.0
    ]),

    ("linus-torvalds", [
        0.6, 0.9, 0.3, -0.3, 0.95,
        0.0, 0.1, 0.7, 0.0, 0.0, 0.0, 0.0, 0.7,
        0.95, 0.4, 0.0, 0.4, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.1, 0.2, 0.95, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.1
    ]),

    ("marie-curie", [
        0.95, 0.8, -0.3, -0.5, 0.7,
        0.7, 0.3, 0.0, 0.0, 0.0, 0.0, 0.1, 0.3,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.2, 0.9, 0.0, 0.0, 0.0, 0.0, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("martin-thompson", [
        0.8, 0.9, -0.1, -0.4, 0.8,
        0.1, 0.2, 0.6, 0.1, 0.0, 0.0, 0.0, 0.7,
        0.7, 0.2, 0.0, 0.95, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.3, 0.4, 0.0, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.3
    ]),

    ("marvin-minsky", [
        -0.3, -0.4, 0.3, 0.5, 0.4,
        0.0, 0.4, 0.7, 0.9, 0.3, 0.6, 0.4, 0.2,
        0.0, 0.2, 0.0, 0.0, 0.5, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.1, 0.1, 0.3, 0.3,
        0.2, 0.2, 0.2, 0.2, 0.0
    ]),

    ("michael-hasselmo", [
        0.8, 0.5, -0.2, 0.2, 0.3,
        0.0, 0.3, 0.2, 0.3, 0.95, 0.4, 0.1, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.4, 0.1, 0.0, 0.0, 0.0, 0.1, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("mike-acton", [
        0.9, 0.95, 0.3, -0.6, 0.95,
        0.0, 0.1, 0.5, 0.0, 0.0, 0.0, 0.0, 0.6,
        0.4, 0.2, 0.6, 0.95, 0.5, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.1, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.1, 0.0, 0.4
    ]),

    ("mikhail-bakhtin", [
        -0.5, -0.7, 0.5, 0.6, -0.6,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.8, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.2,
        0.9, 0.4, 0.0, 0.3, 0.0
    ]),

    ("nikola-tesla", [
        0.6, 0.5, -0.2, 0.3, 0.95,
        0.9, 0.4, 0.0, 0.0, 0.0, 0.0, 0.1, 0.95,
        0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.2, 0.3, 0.0, 0.2, 0.1,
        0.0, 0.2, 0.0, 0.0, 0.5
    ]),

    ("norbert-wiener", [
        -0.1, -0.4, -0.1, 0.8, 0.1,
        0.3, 0.7, 0.4, 0.4, 0.3, 0.2, 0.4, 0.5,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.5, 0.0,
        0.0, 0.0, 0.0, 0.1, 0.0, 0.95, 0.3,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("paulo-freire", [
        0.2, 0.3, 0.8, 0.6, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.7, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.95, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1,
        0.4, 0.0, 0.0, 0.0, 0.0
    ]),

    ("richard-feynman", [
        0.6, 0.5, 0.8, -0.2, 0.4,
        0.95, 0.7, 0.2, 0.0, 0.0, 0.0, 0.3, 0.3,
        0.0, 0.0, 0.0, 0.0, 0.9, 0.2, 0.0,
        0.3, 0.1, 0.0, 0.0, 0.0, 0.0, 0.2,
        0.0, 0.1, 0.0, 0.0, 0.0
    ]),

    ("santiago-ramon-y-cajal", [
        0.95, 0.7, -0.3, -0.4, 0.4,
        0.0, 0.1, 0.0, 0.0, 0.95, 0.2, 0.1, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.5, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.6, 0.5, 0.0, 0.0
    ]),

    ("seymour-cray", [
        0.7, 0.9, -0.4, -0.3, 0.95,
        0.4, 0.3, 0.7, 0.0, 0.0, 0.0, 0.0, 0.9,
        0.3, 0.1, 0.0, 0.95, 0.1, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.95
    ]),

    ("socrates", [
        -0.8, -0.7, 0.95, -0.5, -0.8,
        0.0, 0.1, 0.0, 0.0, 0.0, 0.3, 0.95, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.6,
        0.2, 0.0, 0.0, 0.0, 0.0
    ]),

    ("steve-jobs", [
        0.3, 0.7, 0.4, 0.5, 0.9,
        0.0, 0.0, 0.3, 0.1, 0.0, 0.2, 0.1, 0.4,
        0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0,
        0.0, 0.0, 0.95, 0.95, 0.0, 0.0, 0.0,
        0.0, 0.3, 0.0, 0.0, 0.3
    ]),

    ("terrence-sejnowski", [
        0.4, 0.2, 0.1, 0.5, 0.4,
        0.1, 0.4, 0.4, 0.8, 0.9, 0.4, 0.2, 0.2,
        0.0, 0.0, 0.0, 0.1, 0.4, 0.0, 0.0,
        0.3, 0.0, 0.0, 0.0, 0.2, 0.2, 0.2,
        0.0, 0.0, 0.3, 0.0, 0.0
    ]),

    ("thomas-kuhn", [
        -0.4, -0.6, 0.4, 0.5, -0.6,
        0.3, 0.1, 0.1, 0.0, 0.0, 0.3, 0.9, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3,
        0.2, 0.0, 0.0, 0.0, 0.0
    ]),

    ("warren-mcculloch", [
        0.1, -0.4, -0.2, 0.3, 0.3,
        0.0, 0.5, 0.5, 0.5, 0.8, 0.3, 0.4, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.2, 0.3, 0.0,
        0.2, 0.0, 0.0, 0.0, 0.0, 0.7, 0.7,
        0.0, 0.0, 0.0, 0.0, 0.0
    ]),

    ("yann-lecun", [
        0.5, 0.5, 0.2, 0.1, 0.7,
        0.1, 0.5, 0.5, 0.95, 0.3, 0.2, 0.1, 0.5,
        0.0, 0.2, 0.0, 0.3, 0.4, 0.0, 0.0,
        0.1, 0.0, 0.0, 0.3, 0.4, 0.0, 0.2,
        0.0, 0.0, 0.9, 0.2, 0.0
    ]),

    ("yoshua-bengio", [
        0.2, 0.1, 0.1, 0.3, 0.5,
        0.0, 0.6, 0.5, 0.95, 0.2, 0.2, 0.2, 0.3,
        0.0, 0.1, 0.0, 0.2, 0.5, 0.1, 0.0,
        0.0, 0.0, 0.0, 0.2, 0.5, 0.0, 0.3,
        0.0, 0.0, 0.3, 0.6, 0.0
    ]),
];

/// Get dimension index by name
pub fn get_dimension_index(name: &str) -> Option<usize> {
    PARAM_DIMENSIONS.iter().position(|d| d.name == name)
}

/// Get the vector for a specific mind
pub fn get_mind_vector(mind_id: &str) -> Option<&'static MindVector> {
    MIND_VECTORS.iter()
        .find(|(id, _)| *id == mind_id)
        .map(|(_, vec)| vec)
}

/// Get cognitive style parameters (first 5) for a mind
pub fn get_cognitive_style(mind_id: &str) -> Option<CognitiveStyle> {
    get_mind_vector(mind_id).map(|v| CognitiveStyle {
        empirical_theoretical: v[0],
        concrete_abstract: v[1],
        questioning_declarative: v[2],
        reductionist_holistic: v[3],
        builder_theorist: v[4],
    })
}

/// Cognitive style struct
#[derive(Debug, Clone, Copy)]
pub struct CognitiveStyle {
    pub empirical_theoretical: f32,
    pub concrete_abstract: f32,
    pub questioning_declarative: f32,
    pub reductionist_holistic: f32,
    pub builder_theorist: f32,
}

/// Get domain embedding (dimensions 5-31) for a mind
pub fn get_domain_embedding(mind_id: &str) -> Option<HashMap<&'static str, f32>> {
    get_mind_vector(mind_id).map(|v| {
        let mut domains = HashMap::new();
        for i in 5..32 {
            let name = PARAM_DIMENSIONS[i].name.strip_prefix("domain_").unwrap_or(PARAM_DIMENSIONS[i].name);
            domains.insert(name, v[i]);
        }
        domains
    })
}

// cosine_similarity imported from crate::math

/// Compute dot product between two vectors
#[inline]
pub fn dot_product(a: &[f32; 32], b: &[f32; 32]) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..32 {
        sum += a[i] * b[i];
    }
    sum
}

/// Find minds most similar to a given vector
pub fn find_similar_minds(target: &[f32; 32], top_k: usize) -> Vec<(MindId, f32)> {
    let mut similarities: Vec<(MindId, f32)> = MIND_VECTORS
        .iter()
        .map(|(id, vec)| (*id, cosine_similarity(target, vec)))
        .collect();

    similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    similarities.truncate(top_k);
    similarities
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mind_count() {
        assert_eq!(MIND_IDS.len(), 64);
        assert_eq!(MIND_VECTORS.len(), 64);
    }

    #[test]
    fn test_dimension_count() {
        assert_eq!(PARAM_DIMENSIONS.len(), 32);
    }

    #[test]
    fn test_get_mind_vector() {
        let vec = get_mind_vector("richard-feynman").unwrap();
        assert_eq!(vec.len(), 32);
        // Feynman: very questioning (0.8)
        assert!(vec[2] > 0.7);
    }

    #[test]
    fn test_get_dimension_index() {
        assert_eq!(get_dimension_index("empirical_theoretical"), Some(0));
        assert_eq!(get_dimension_index("domain_physics"), Some(5));
        assert_eq!(get_dimension_index("domain_hardware"), Some(31));
        assert_eq!(get_dimension_index("nonexistent"), None);
    }

    #[test]
    fn test_cosine_similarity() {
        let a = [1.0; 32];
        let b = [1.0; 32];
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 0.001);

        let c = [-1.0; 32];
        assert!((cosine_similarity(&a, &c) + 1.0).abs() < 0.001);
    }

    #[test]
    fn test_find_similar_minds() {
        // Physics question should find physics minds
        let mut query = [0.0f32; 32];
        query[5] = 0.9; // domain_physics

        let similar = find_similar_minds(&query, 5);
        assert!(!similar.is_empty());

        // Einstein, Feynman should be high
        let top_ids: Vec<_> = similar.iter().map(|(id, _)| *id).collect();
        assert!(top_ids.contains(&"albert-einstein") || top_ids.contains(&"richard-feynman"));
    }
}
