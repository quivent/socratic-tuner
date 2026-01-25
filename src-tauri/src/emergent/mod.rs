//! Emergent Identity Model
//!
//! An identity model where concepts and dimensions emerge from discourse,
//! rather than being pre-defined. The model starts from nothing and
//! discovers its own ontology through Socratic interaction.

pub mod concept;
pub mod dimension;
pub mod model;
pub mod storage;

pub use concept::{EmergentConcept, ConceptId};
pub use dimension::{EmergentDimension, DimensionId};
pub use model::{EmergentIdentityModel, SteeringVector, DaSignal};
pub use storage::{EmergentStorage, TurnRecord};
