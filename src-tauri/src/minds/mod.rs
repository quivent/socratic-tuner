//! Mind-Matrix Routing Layer
//!
//! Rust port of the JavaScript Mind-Matrix system for routing queries
//! to appropriate AI minds based on semantic relevance and interactions.
//!
//! This module provides:
//! - 32-dimensional parameter space for mind embeddings
//! - 69 pre-defined mind vectors (historical figures, researchers, etc.)
//! - Interaction matrix for mind synergies and tensions
//! - Router for selecting optimal minds for a given query
//! - Mind identity file loader (from filesystem)

pub mod params;
pub mod interaction;
pub mod router;
pub mod loader;

// Re-export routing layer types
pub use params::{
    MindId, MindVector, PARAM_DIMENSIONS, MIND_VECTORS, MIND_IDS,
    get_dimension_index, get_mind_vector, get_cognitive_style, get_domain_embedding,
    cosine_similarity, find_similar_minds,
};

pub use interaction::{
    DOMAIN_GROUPS, NOTABLE_INTERACTIONS, InteractionMatrix,
    compute_base_interaction, get_strongest_allies, get_productive_tensions,
    compute_interaction_energy,
};

pub use router::{
    MindRouter, ActivatedMind, ActivatedMindWithReasons, RouterConfig,
    route_question, create_router,
};

// Re-export loader types (from original minds.rs)
pub use loader::{
    MindError, load_mind_identity, load_mind_identity_optional,
    clear_mind_cache, get_cache_stats, list_available_minds,
};
