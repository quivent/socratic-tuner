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
pub mod emergent;
mod experiments;
pub mod genius;
mod generation;
mod inference;
pub mod kv_cache;
pub mod metacognition;
mod misc;
pub mod repository_benchmark;
mod signals_integration;
mod training;
pub mod training_loop;

// Re-export all commands
pub use adapters::*;
pub use benchmarking::*;
pub use calibrated_benchmark::*;
pub use competition::*;
pub use emergent::*;
pub use experiments::*;
pub use genius::*;
pub use generation::*;
pub use inference::*;
pub use kv_cache::*;
pub use metacognition::*;
pub use misc::*;
pub use repository_benchmark::*;
pub use signals_integration::*;
pub use training::*;
pub use training_loop::*;

/// Application state shared across commands
pub struct AppState {
    pub db: Mutex<Database>,
    pub python: Mutex<PythonManager>,
    pub mlx: Mutex<MLXManager>,
    pub signal_tracker: Mutex<crate::signal_tracker::SignalTracker>,
}
