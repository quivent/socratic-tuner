//! Signal extraction from KV cache states
//!
//! This module provides:
//! - `KVCache` / `KVCacheFlat`: KV cache data structures
//! - `LayerSignals` / `LayerSignalsSoA`: Per-layer statistics
//! - `ZoneSignals`: Aggregated neurotransmitter zone signals
//! - `compute_*`: Signal computation functions
//!
//! ## Module Structure (New - split files)
//!
//! - `kv_cache`: KV cache types (nested and flat layouts)
//! - `layer_signals`: Per-layer signal types (AoS and SoA)
//! - `zones`: Zone mapping and zone-level signals
//! - `computation`: Signal computation functions
//!
//! ## Legacy Re-exports
//!
//! For backward compatibility, all types from the original signals.rs
//! are re-exported here.

// New split modules
pub mod kv_cache;
pub mod layer_signals;
pub mod zones;
pub mod computation;

// Legacy module (original signals.rs content)
#[path = "../signals_legacy.rs"]
mod legacy;

// Re-export everything from legacy for backward compatibility
pub use legacy::*;
