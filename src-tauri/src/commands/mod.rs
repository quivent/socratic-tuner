//! Tauri commands for frontend communication
//!
//! All commands exposed to the Svelte frontend.

use std::sync::Mutex;

use crate::db::Database;
use crate::mlx::MLXManager;
use crate::python::PythonManager;

mod adapters;
pub mod benchmarking;
pub mod calibrated_benchmark;
pub mod competition;
/// Emergent identity model commands — re-exported from `emergent_app` crate.
pub mod emergent {
    #[allow(ambiguous_glob_reexports)]
    pub use emergent_app::commands::*;
    pub use emergent_app::state::*;
    pub use emergent_app::EmergentState;
}
mod experiments;
pub mod genius;
mod generation;
mod inference;
pub mod kv_cache;
pub mod metacognition;
pub(crate) mod misc;
pub mod repository_benchmark;
mod signals_integration;
mod training;
pub mod training_loop;
pub mod candle_inference;
pub mod tools;
pub mod torch_tuner;
pub mod deploy;
pub mod neural;
pub mod vmmap;
pub mod vmmap_surgery;

// Re-export all commands.
// DimensionInfo and MindInfo are defined in multiple command modules as module-specific
// Tauri response types. Each command returns its own module's type directly via IPC,
// so the glob shadowing is harmless.
#[allow(ambiguous_glob_reexports, ambiguous_glob_imports)]
mod _reexports {
    pub use super::adapters::*;
    pub use super::benchmarking::*;
    pub use super::calibrated_benchmark::*;
    pub use super::competition::*;
    pub use super::emergent::*;
    pub use super::experiments::*;
    pub use super::genius::*;
    pub use super::generation::*;
    pub use super::inference::*;
    pub use super::kv_cache::*;
    pub use super::metacognition::*;
    pub use super::misc::*;
    pub use super::repository_benchmark::*;
    pub use super::signals_integration::*;
    pub use super::training::*;
    pub use super::training_loop::*;
    pub use super::candle_inference::*;
    pub use super::tools::*;
    pub use super::torch_tuner::*;
    pub use super::deploy::*;
    pub use super::neural::*;
    pub use super::vmmap::*;
    pub use super::vmmap_surgery::*;
}
pub use _reexports::*;

/// Application state shared across commands
pub struct AppState {
    pub db: Mutex<Database>,
    pub python: Mutex<PythonManager>,
    pub mlx: Mutex<MLXManager>,
    pub signal_tracker: Mutex<crate::signal_tracker::SignalTracker>,
}
