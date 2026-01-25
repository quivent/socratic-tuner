//! Mind-Matrix Parameter Definitions
//!
//! 32-dimensional parameter space for routing queries to appropriate minds.
//!
//! Dimensions 0-4: Cognitive style parameters
//! Dimensions 5-31: Domain embeddings
//!
//! All values are in range [-1, 1]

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
    ParamDimension {
        name: "domain_physics",
        description: "Physics and physical sciences",
        low_label: "Not physics",
        high_label: "Core physics",
    },
    ParamDimension {
        name: "domain_mathematics",
        description: "Mathematics and formal systems",
        low_label: "Not math",
        high_label: "Core math",
    },
    ParamDimension {
        name: "domain_computer_science",
        description: "Computer science theory",
        low_label: "Not CS",
        high_label: "Core CS",
    },
    ParamDimension {
        name: "domain_ai_ml",
        description: "AI and machine learning",
        low_label: "Not AI/ML",
        high_label: "Core AI/ML",
    },
    ParamDimension {
        name: "domain_neuroscience",
        description: "Neuroscience and brain science",
        low_label: "Not neuro",
        high_label: "Core neuro",
    },
    ParamDimension {
        name: "domain_psychology",
        description: "Psychology and cognitive science",
        low_label: "Not psych",
        high_label: "Core psych",
    },
    ParamDimension {
        name: "domain_philosophy",
        description: "Philosophy and epistemology",
        low_label: "Not philosophy",
        high_label: "Core philosophy",
    },
    ParamDimension {
        name: "domain_engineering",
        description: "Engineering and applied science",
        low_label: "Not engineering",
        high_label: "Core engineering",
    },
    ParamDimension {
        name: "domain_systems",
        description: "Systems programming and OS",
        low_label: "Not systems",
        high_label: "Core systems",
    },
    ParamDimension {
        name: "domain_programming_languages",
        description: "Programming languages and compilers",
        low_label: "Not PL",
        high_label: "Core PL",
    },
    ParamDimension {
        name: "domain_graphics",
        description: "3D graphics and visualization",
        low_label: "Not graphics",
        high_label: "Core graphics",
    },
    ParamDimension {
        name: "domain_performance",
        description: "Performance engineering and optimization",
        low_label: "Not perf",
        high_label: "Core perf",
    },
    ParamDimension {
        name: "domain_education",
        description: "Education and pedagogy",
        low_label: "Not education",
        high_label: "Core education",
    },
    ParamDimension {
        name: "domain_information_theory",
        description: "Information theory and communication",
        low_label: "Not info theory",
        high_label: "Core info theory",
    },
    ParamDimension {
        name: "domain_game_theory",
        description: "Game theory and economics",
        low_label: "Not game theory",
        high_label: "Core game theory",
    },
    ParamDimension {
        name: "domain_biology",
        description: "Biology and life sciences",
        low_label: "Not biology",
        high_label: "Core biology",
    },
    ParamDimension {
        name: "domain_chemistry",
        description: "Chemistry and materials",
        low_label: "Not chemistry",
        high_label: "Core chemistry",
    },
    ParamDimension {
        name: "domain_design",
        description: "Design and architecture",
        low_label: "Not design",
        high_label: "Core design",
    },
    ParamDimension {
        name: "domain_business",
        description: "Business and entrepreneurship",
        low_label: "Not business",
        high_label: "Core business",
    },
    ParamDimension {
        name: "domain_open_source",
        description: "Open source and community",
        low_label: "Not open source",
        high_label: "Core open source",
    },
    ParamDimension {
        name: "domain_cybernetics",
        description: "Cybernetics and control systems",
        low_label: "Not cybernetics",
        high_label: "Core cybernetics",
    },
    ParamDimension {
        name: "domain_logic",
        description: "Logic and formal reasoning",
        low_label: "Not logic",
        high_label: "Core logic",
    },
    ParamDimension {
        name: "domain_linguistics",
        description: "Linguistics and language",
        low_label: "Not linguistics",
        high_label: "Core linguistics",
    },
    ParamDimension {
        name: "domain_art",
        description: "Art and creativity",
        low_label: "Not art",
        high_label: "Core art",
    },
    ParamDimension {
        name: "domain_vision",
        description: "Computer vision and perception",
        low_label: "Not vision",
        high_label: "Core vision",
    },
    ParamDimension {
        name: "domain_nlp",
        description: "Natural language processing",
        low_label: "Not NLP",
        high_label: "Core NLP",
    },
    ParamDimension {
        name: "domain_hardware",
        description: "Hardware and architecture",
        low_label: "Not hardware",
        high_label: "Core hardware",
    },
];

/// All 69 mind IDs
pub const MIND_IDS: [MindId; 69] = [
    "ada-lovelace",
    "alan-kay",
    "alan-turing",
    "albert-einstein",
    "andrej-karpathy",
    "andrew-ng",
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
    "hugo-touvron",
    "ilya-sutskever",
    "ivan-pavlov",
    "j-robert-oppenheimer",
    "james-gosling",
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
    "llama-collective",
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
    "the-assembler",
    "thomas-kuhn",
    "warren-mcculloch",
    "yann-lecun",
    "yoshua-bengio",
];

/// 32-dimensional vectors for all 69 minds.
///
/// Format: [
///   empirical_theoretical, concrete_abstract, questioning_declarative,
///   reductionist_holistic, builder_theorist,
///   physics, math, cs, ai_ml, neuro, psych, philosophy, engineering,
///   systems, pl, graphics, performance, education, info_theory, game_theory,
///   biology, chemistry, design, business, open_source, cybernetics, logic,
///   linguistics, art, vision, nlp, hardware
/// ]
pub const MIND_VECTORS: [(MindId, MindVector); 69] = [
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

    ("andrew-ng", [
        0.3, 0.6, 0.0, 0.2, 0.5,
        0.0, 0.5, 0.5, 0.9, 0.1, 0.2, 0.0, 0.4,
        0.1, 0.3, 0.0, 0.0, 0.95, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.7, 0.5, 0.0, 0.1,
        0.0, 0.0, 0.4, 0.3, 0.2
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

    ("hugo-touvron", [
        0.6, 0.6, -0.2, -0.1, 0.7,
        0.0, 0.4, 0.5, 0.95, 0.0, 0.0, 0.0, 0.4,
        0.0, 0.2, 0.0, 0.5, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.2, 0.7, 0.0, 0.1,
        0.0, 0.0, 0.2, 0.5, 0.0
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

    ("james-gosling", [
        0.4, 0.8, -0.3, -0.1, 0.9,
        0.0, 0.2, 0.8, 0.1, 0.0, 0.0, 0.0, 0.6,
        0.4, 0.95, 0.0, 0.4, 0.3, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.3, 0.3, 0.0, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.0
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

    ("llama-collective", [
        0.5, 0.5, 0.0, 0.3, 0.7,
        0.0, 0.4, 0.5, 0.95, 0.1, 0.1, 0.1, 0.4,
        0.1, 0.2, 0.0, 0.4, 0.4, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.2, 0.8, 0.0, 0.1,
        0.0, 0.0, 0.2, 0.6, 0.0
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

    ("the-assembler", [
        0.0, 0.0, 0.3, 0.9, 0.1,
        0.1, 0.2, 0.3, 0.4, 0.3, 0.3, 0.5, 0.2,
        0.2, 0.2, 0.1, 0.1, 0.4, 0.2, 0.2,
        0.2, 0.1, 0.3, 0.2, 0.3, 0.2, 0.3,
        0.2, 0.1, 0.2, 0.3, 0.1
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

/// Compute cosine similarity between two vectors
#[inline]
pub fn cosine_similarity(a: &[f32; 32], b: &[f32; 32]) -> f32 {
    let mut dot = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;

    for i in 0..32 {
        dot += a[i] * b[i];
        norm_a += a[i] * a[i];
        norm_b += b[i] * b[i];
    }

    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom == 0.0 { 0.0 } else { dot / denom }
}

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
        assert_eq!(MIND_IDS.len(), 69);
        assert_eq!(MIND_VECTORS.len(), 69);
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
