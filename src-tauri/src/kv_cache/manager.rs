//! Memory Manager - Tiered KV cache management with LRU eviction
//!
//! Manages the hot (in-memory) and warm (on-disk) tiers for mind KV caches.
//! Implements LRU eviction when memory budget is exceeded.
//!
//! Memory constraints:
//! - 128 GB unified memory Mac
//! - 40 GB model weights (Llama 3.3 70B)
//! - 60 GB budget for hot mind pools
//! - 25 minds @ ~2.4 GB each in memory
//! - Remaining 44 minds on NVMe (~0.5s swap time)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use super::pool::{MindPool, MindPoolInfo};
use super::{DEFAULT_BUDGET_BYTES, DEFAULT_MAX_HOT_MINDS};

/// Errors that can occur in KV cache operations
#[derive(Debug, Error)]
pub enum KVCacheError {
    #[error("Mind not found: {0}")]
    MindNotFound(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Memory budget exceeded: used {used} of {budget} bytes")]
    BudgetExceeded { used: usize, budget: usize },

    #[error("Mind already loading: {0}")]
    AlreadyLoading(String),

    #[error("Lock error: {0}")]
    LockError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),
}

impl From<KVCacheError> for String {
    fn from(e: KVCacheError) -> Self {
        e.to_string()
    }
}

/// Memory usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
    /// Total memory budget in bytes
    pub budget_bytes: usize,

    /// Currently used memory in bytes
    pub used_bytes: usize,

    /// Number of minds currently hot (in memory)
    pub hot_minds: usize,

    /// Number of minds currently warm (on disk)
    pub warm_minds: usize,

    /// Total number of registered minds
    pub total_minds: usize,

    /// Average memory per hot mind
    pub avg_bytes_per_mind: usize,

    /// Memory utilization percentage
    pub utilization_percent: f64,

    /// Total access count across all minds
    pub total_accesses: u64,

    /// Number of evictions performed
    pub eviction_count: u64,

    /// Number of loads performed
    pub load_count: u64,
}

/// The main memory manager for KV caches
///
/// Handles tiered storage with automatic LRU eviction when memory budget
/// is exceeded.
pub struct MemoryManager {
    /// Hot pools: minds currently in memory
    hot_pools: HashMap<String, MindPool>,

    /// Warm paths: disk locations for cold minds
    warm_paths: HashMap<String, PathBuf>,

    /// Memory budget in bytes (default 60 GB)
    budget_bytes: usize,

    /// Currently used bytes
    used_bytes: usize,

    /// Maximum number of hot minds
    max_hot_minds: usize,

    /// Base directory for disk storage
    storage_dir: PathBuf,

    /// Statistics tracking
    eviction_count: u64,
    load_count: u64,
}

impl MemoryManager {
    /// Create a new MemoryManager
    ///
    /// # Arguments
    /// * `storage_dir` - Base directory for disk storage of cold caches
    /// * `budget_bytes` - Memory budget (default 60 GB)
    /// * `max_hot_minds` - Maximum minds to keep hot (default 25)
    pub fn new(storage_dir: PathBuf, budget_bytes: Option<usize>, max_hot_minds: Option<usize>) -> Self {
        let budget = budget_bytes.unwrap_or(DEFAULT_BUDGET_BYTES);
        let max_hot = max_hot_minds.unwrap_or(DEFAULT_MAX_HOT_MINDS);

        // Ensure storage directory exists
        if let Err(e) = std::fs::create_dir_all(&storage_dir) {
            eprintln!("Warning: Could not create storage dir {:?}: {}", storage_dir, e);
        }

        Self {
            hot_pools: HashMap::new(),
            warm_paths: HashMap::new(),
            budget_bytes: budget,
            used_bytes: 0,
            max_hot_minds: max_hot,
            storage_dir,
            eviction_count: 0,
            load_count: 0,
        }
    }

    /// Register a mind with the manager
    ///
    /// This doesn't load the mind, just makes it known to the system.
    /// The name parameter is reserved for future use in mind metadata.
    pub fn register_mind(&mut self, id: &str, _name: &str) {
        let disk_path = self.get_disk_path(id);
        self.warm_paths.insert(id.to_string(), disk_path);
    }

    /// Get the disk path for a mind's KV cache
    fn get_disk_path(&self, mind_id: &str) -> PathBuf {
        self.storage_dir.join(format!("{}.kv", mind_id))
    }

    /// Load a mind into hot tier
    ///
    /// If memory budget would be exceeded, performs LRU eviction first.
    ///
    /// # Arguments
    /// * `id` - The mind identifier to load
    ///
    /// # Returns
    /// The loaded MindPoolInfo or an error
    pub fn load_mind(&mut self, id: &str) -> Result<MindPoolInfo, KVCacheError> {
        // Check if already hot
        if let Some(pool) = self.hot_pools.get_mut(id) {
            pool.record_access();
            self.load_count += 1;
            return Ok(MindPoolInfo::from(pool as &MindPool));
        }

        // Check if we know about this mind
        let disk_path = self
            .warm_paths
            .get(id)
            .cloned()
            .unwrap_or_else(|| self.get_disk_path(id));

        // Create a new pool and try to load from disk
        let mut pool = MindPool::new(id.to_string(), id.to_string(), disk_path.clone());

        // If disk file exists, load it
        if disk_path.exists() {
            let loaded_size = pool.load_from_disk()?;

            // Check if we need to evict
            while self.used_bytes + loaded_size > self.budget_bytes
                || self.hot_pools.len() >= self.max_hot_minds
            {
                if self.hot_pools.is_empty() {
                    return Err(KVCacheError::BudgetExceeded {
                        used: self.used_bytes + loaded_size,
                        budget: self.budget_bytes,
                    });
                }
                self.evict_lru()?;
            }

            self.used_bytes += loaded_size;
        }

        // Update tracking
        self.warm_paths.remove(id);
        let info = MindPoolInfo::from(&pool);
        self.hot_pools.insert(id.to_string(), pool);
        self.load_count += 1;

        Ok(info)
    }

    /// Evict the least recently used mind to disk
    ///
    /// Returns the ID of the evicted mind
    pub fn evict_lru(&mut self) -> Result<String, KVCacheError> {
        // Find the LRU mind (oldest last_accessed)
        let lru_id = self
            .hot_pools
            .iter()
            .min_by(|a, b| a.1.last_accessed.cmp(&b.1.last_accessed))
            .map(|(id, _)| id.clone())
            .ok_or_else(|| KVCacheError::MindNotFound("No minds to evict".to_string()))?;

        self.evict_mind(&lru_id)
    }

    /// Evict a specific mind to disk
    ///
    /// # Arguments
    /// * `id` - The mind identifier to evict
    pub fn evict_mind(&mut self, id: &str) -> Result<String, KVCacheError> {
        let mut pool = self
            .hot_pools
            .remove(id)
            .ok_or_else(|| KVCacheError::MindNotFound(id.to_string()))?;

        let freed = pool.evict_to_disk()?;
        self.used_bytes = self.used_bytes.saturating_sub(freed);

        // Track as warm
        self.warm_paths.insert(id.to_string(), pool.disk_path.clone());
        self.eviction_count += 1;

        Ok(id.to_string())
    }

    /// Save a KV cache snapshot for a mind
    ///
    /// Creates or updates the mind's KV cache with new data.
    ///
    /// # Arguments
    /// * `id` - The mind identifier
    /// * `kv_data` - The KV cache data (int8 serialized)
    /// * `token_count` - Number of tokens in the cache
    pub fn save_snapshot(
        &mut self,
        id: &str,
        kv_data: Vec<u8>,
        token_count: usize,
    ) -> Result<MindPoolInfo, KVCacheError> {
        let new_size = kv_data.len();

        if let Some(pool) = self.hot_pools.get_mut(id) {
            // Update existing hot pool
            let old_size = pool.byte_size;
            pool.update_cache(kv_data, token_count);

            // Adjust used bytes
            self.used_bytes = self.used_bytes.saturating_sub(old_size) + new_size;

            return Ok(MindPoolInfo::from(pool as &MindPool));
        }

        // Need to create new hot pool
        // Check budget first
        while self.used_bytes + new_size > self.budget_bytes
            || self.hot_pools.len() >= self.max_hot_minds
        {
            if self.hot_pools.is_empty() {
                // Can't evict anything, just save to disk directly
                let disk_path = self.get_disk_path(id);
                if let Some(parent) = disk_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&disk_path, &kv_data)?;
                self.warm_paths.insert(id.to_string(), disk_path.clone());

                return Ok(MindPoolInfo {
                    id: id.to_string(),
                    name: id.to_string(),
                    is_hot: false,
                    token_count,
                    byte_size: new_size,
                    access_count: 1,
                    idle_time_secs: 0.0,
                    disk_path: disk_path.to_string_lossy().to_string(),
                });
            }
            self.evict_lru()?;
        }

        // Create new hot pool
        let disk_path = self
            .warm_paths
            .remove(id)
            .unwrap_or_else(|| self.get_disk_path(id));

        let pool = MindPool::new_hot(
            id.to_string(),
            id.to_string(),
            kv_data,
            token_count,
            disk_path,
        );

        self.used_bytes += new_size;
        let info = MindPoolInfo::from(&pool);
        self.hot_pools.insert(id.to_string(), pool);

        Ok(info)
    }

    /// Get list of currently hot (in-memory) minds
    pub fn get_hot_minds(&self) -> Vec<MindPoolInfo> {
        self.hot_pools.values().map(MindPoolInfo::from).collect()
    }

    /// Get list of warm (on-disk) minds
    pub fn get_warm_minds(&self) -> Vec<String> {
        self.warm_paths.keys().cloned().collect()
    }

    /// Get memory usage statistics
    pub fn get_stats(&self) -> MemoryStats {
        let hot_minds = self.hot_pools.len();
        let warm_minds = self.warm_paths.len();
        let total_minds = hot_minds + warm_minds;

        let avg_bytes = if hot_minds > 0 {
            self.used_bytes / hot_minds
        } else {
            0
        };

        let utilization = if self.budget_bytes > 0 {
            (self.used_bytes as f64 / self.budget_bytes as f64) * 100.0
        } else {
            0.0
        };

        let total_accesses: u64 = self.hot_pools.values().map(|p| p.access_count).sum();

        MemoryStats {
            budget_bytes: self.budget_bytes,
            used_bytes: self.used_bytes,
            hot_minds,
            warm_minds,
            total_minds,
            avg_bytes_per_mind: avg_bytes,
            utilization_percent: utilization,
            total_accesses,
            eviction_count: self.eviction_count,
            load_count: self.load_count,
        }
    }

    /// Get info for a specific mind
    pub fn get_mind_info(&self, id: &str) -> Option<MindPoolInfo> {
        self.hot_pools.get(id).map(MindPoolInfo::from)
    }

    /// Check if a mind is currently hot
    pub fn is_hot(&self, id: &str) -> bool {
        self.hot_pools.contains_key(id)
    }

    /// Get the KV cache data for a hot mind
    ///
    /// Records an access and returns the data.
    pub fn get_cache(&mut self, id: &str) -> Option<&[u8]> {
        if let Some(pool) = self.hot_pools.get_mut(id) {
            pool.record_access();
            pool.get_cache()
        } else {
            None
        }
    }

    /// Clear all caches (both hot and warm)
    pub fn clear_all(&mut self) -> Result<(), KVCacheError> {
        // Clear hot pools
        for (_, mut pool) in self.hot_pools.drain() {
            pool.clear()?;
        }

        // Clear warm paths
        for (_, path) in self.warm_paths.drain() {
            if path.exists() {
                std::fs::remove_file(&path)?;
            }
        }

        self.used_bytes = 0;
        Ok(())
    }

    /// Set the memory budget
    pub fn set_budget(&mut self, budget_bytes: usize) {
        self.budget_bytes = budget_bytes;
    }

    /// Set the maximum number of hot minds
    pub fn set_max_hot_minds(&mut self, max: usize) {
        self.max_hot_minds = max;
    }
}

/// Thread-safe wrapper for MemoryManager
pub type SharedMemoryManager = Arc<RwLock<MemoryManager>>;

/// Create a new shared memory manager
pub fn create_shared_manager(
    storage_dir: PathBuf,
    budget_bytes: Option<usize>,
    max_hot_minds: Option<usize>,
) -> SharedMemoryManager {
    Arc::new(RwLock::new(MemoryManager::new(
        storage_dir,
        budget_bytes,
        max_hot_minds,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_manager() -> (MemoryManager, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let manager = MemoryManager::new(
            temp_dir.path().to_path_buf(),
            Some(10 * 1024), // 10 KB budget
            Some(3),         // Max 3 hot minds
        );
        (manager, temp_dir)
    }

    #[test]
    fn test_new_manager() {
        let (manager, _temp_dir) = create_test_manager();

        assert_eq!(manager.budget_bytes, 10 * 1024);
        assert_eq!(manager.max_hot_minds, 3);
        assert_eq!(manager.used_bytes, 0);
        assert!(manager.hot_pools.is_empty());
    }

    #[test]
    fn test_register_and_save() {
        let (mut manager, _temp_dir) = create_test_manager();

        manager.register_mind("test-mind", "Test Mind");

        let data = vec![0u8; 1024];
        let result = manager.save_snapshot("test-mind", data, 100);

        assert!(result.is_ok());
        let info = result.unwrap();
        assert_eq!(info.id, "test-mind");
        assert!(info.is_hot);
        assert_eq!(info.byte_size, 1024);
    }

    #[test]
    fn test_lru_eviction() {
        let (mut manager, _temp_dir) = create_test_manager();

        // Add 3 minds (at max capacity)
        for i in 0..3 {
            let data = vec![0u8; 1024];
            manager
                .save_snapshot(&format!("mind-{}", i), data, 100)
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        assert_eq!(manager.hot_pools.len(), 3);

        // Add a 4th mind, should evict mind-0 (oldest)
        let data = vec![0u8; 1024];
        manager.save_snapshot("mind-3", data, 100).unwrap();

        assert_eq!(manager.hot_pools.len(), 3);
        assert!(!manager.is_hot("mind-0"));
        assert!(manager.is_hot("mind-3"));
    }

    #[test]
    fn test_get_stats() {
        let (mut manager, _temp_dir) = create_test_manager();

        let data = vec![0u8; 1024];
        manager.save_snapshot("test-mind", data, 100).unwrap();

        let stats = manager.get_stats();

        assert_eq!(stats.hot_minds, 1);
        assert_eq!(stats.used_bytes, 1024);
        assert!(stats.utilization_percent > 0.0);
    }

    #[test]
    fn test_evict_and_load() {
        let (mut manager, _temp_dir) = create_test_manager();

        // Save a mind
        let data = vec![42u8; 1024];
        manager.save_snapshot("test-mind", data.clone(), 100).unwrap();

        // Evict it
        manager.evict_mind("test-mind").unwrap();
        assert!(!manager.is_hot("test-mind"));

        // Load it back
        let info = manager.load_mind("test-mind").unwrap();
        assert!(info.is_hot);
        assert_eq!(info.byte_size, 1024);
    }
}
