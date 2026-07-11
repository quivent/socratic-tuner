//! KV Cache Memory Manager for Multi-Mind Systems
//!
//! Provides tiered memory management for KV caches across 64 minds:
//! - Hot tier: 25 minds in unified memory (60 GB budget)
//! - Cold tier: Remaining minds on NVMe disk (~0.5s swap time)
//!
//! Architecture:
//! - 128 GB unified memory Mac
//! - Gemma 3.3 70B (40 GB model weights)
//! - int8 quantized KV caches (15K tokens per mind)
//!
//! Memory budget: 60 GB for hot mind pools
//! - 25 minds @ ~2.4 GB each in memory
//! - LRU eviction when budget exceeded

pub mod manager;
pub mod pool;
pub mod router;

pub use manager::{MemoryManager, MemoryStats, KVCacheError};
pub use pool::{MindPool, MindPoolInfo};
pub use router::{RouterCache, RouterCacheInfo};

/// Default memory budget: 60 GB
pub const DEFAULT_BUDGET_BYTES: usize = 60 * 1024 * 1024 * 1024;

/// Default max hot minds
pub const DEFAULT_MAX_HOT_MINDS: usize = 25;

/// Default tokens per mind
pub const DEFAULT_TOKENS_PER_MIND: usize = 15_000;

/// Estimated swap time from NVMe in seconds
pub const ESTIMATED_SWAP_TIME_SECS: f64 = 0.5;
