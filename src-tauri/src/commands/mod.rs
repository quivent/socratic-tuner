//! Tauri commands for frontend communication
//!
//! All commands exposed to the Svelte frontend.

use std::sync::Mutex;

use crate::db::Database;
use crate::mlx::MLXManager;
use crate::python::PythonManager;

mod adapters;
pub mod competition;
pub mod emergent;
mod experiments;
mod generation;
mod inference;
pub mod kv_cache;
mod misc;
mod signals_integration;
mod training;
pub mod training_loop;

// Re-export all commands
pub use adapters::*;
pub use competition::*;
pub use emergent::*;
pub use experiments::*;
pub use generation::*;
pub use inference::*;
pub use kv_cache::*;
pub use misc::*;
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
