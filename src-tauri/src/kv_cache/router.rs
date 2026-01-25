//! Router Cache - Always-resident routing KV cache
//!
//! The Router is a special mind that decides which specialist mind to route
//! conversations to. Its KV cache is always kept in memory for instant response.
//!
//! Unlike regular mind pools that can be evicted, the Router cache is pinned
//! in memory to ensure minimal latency for routing decisions.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Instant;

/// Router cache - always resident in memory
///
/// The Router mind handles:
/// - Initial conversation analysis
/// - Mind selection/routing
/// - Context switching decisions
/// - Multi-mind orchestration
#[derive(Debug)]
pub struct RouterCache {
    /// The KV cache data (int8 quantized)
    kv_cache: Vec<u8>,

    /// Number of tokens in the cache
    token_count: usize,

    /// Last access time
    last_accessed: Instant,

    /// Total access count
    access_count: u64,

    /// Backup path on disk (for persistence across restarts)
    backup_path: PathBuf,

    /// Whether the cache has unsaved changes
    dirty: bool,

    /// Maximum token capacity before truncation
    max_tokens: usize,
}

impl RouterCache {
    /// Create a new RouterCache
    ///
    /// # Arguments
    /// * `backup_path` - Path for persistent backup
    /// * `max_tokens` - Maximum token capacity (default 8K)
    pub fn new(backup_path: PathBuf, max_tokens: Option<usize>) -> Self {
        Self {
            kv_cache: Vec::new(),
            token_count: 0,
            last_accessed: Instant::now(),
            access_count: 0,
            backup_path,
            dirty: false,
            max_tokens: max_tokens.unwrap_or(8192),
        }
    }

    /// Load router cache from disk backup
    pub fn load_from_backup(&mut self) -> Result<(), std::io::Error> {
        if self.backup_path.exists() {
            let data = std::fs::read(&self.backup_path)?;

            // Parse metadata header if present (first 16 bytes)
            if data.len() >= 16 {
                let token_count = u64::from_le_bytes(data[0..8].try_into().unwrap()) as usize;
                let access_count = u64::from_le_bytes(data[8..16].try_into().unwrap());

                self.token_count = token_count;
                self.access_count = access_count;
                self.kv_cache = data[16..].to_vec();
            } else {
                self.kv_cache = data;
                self.token_count = 0;
            }

            self.last_accessed = Instant::now();
            self.dirty = false;
        }
        Ok(())
    }

    /// Save router cache to disk backup
    pub fn save_to_backup(&mut self) -> Result<(), std::io::Error> {
        if let Some(parent) = self.backup_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Write with metadata header
        let mut data = Vec::with_capacity(16 + self.kv_cache.len());
        data.extend_from_slice(&(self.token_count as u64).to_le_bytes());
        data.extend_from_slice(&self.access_count.to_le_bytes());
        data.extend_from_slice(&self.kv_cache);

        std::fs::write(&self.backup_path, data)?;
        self.dirty = false;

        Ok(())
    }

    /// Update the router cache with new data
    ///
    /// # Arguments
    /// * `kv_data` - New KV cache data
    /// * `token_count` - Number of tokens
    pub fn update(&mut self, kv_data: Vec<u8>, token_count: usize) {
        self.kv_cache = kv_data;
        self.token_count = token_count;
        self.last_accessed = Instant::now();
        self.access_count += 1;
        self.dirty = true;
    }

    /// Append to the router cache
    ///
    /// Used for incremental updates during conversation.
    ///
    /// # Arguments
    /// * `kv_delta` - Additional KV cache data
    /// * `new_tokens` - Number of new tokens
    pub fn append(&mut self, kv_delta: Vec<u8>, new_tokens: usize) {
        self.kv_cache.extend(kv_delta);
        self.token_count += new_tokens;
        self.last_accessed = Instant::now();
        self.access_count += 1;
        self.dirty = true;

        // Check if we need to truncate
        if self.token_count > self.max_tokens {
            self.truncate_to_fit();
        }
    }

    /// Truncate cache to fit within max_tokens
    ///
    /// Removes oldest tokens (from the beginning) to make room.
    fn truncate_to_fit(&mut self) {
        if self.token_count <= self.max_tokens {
            return;
        }

        // Estimate bytes per token (rough approximation for int8 KV)
        // For Llama 3.3 70B: ~160 bytes per token per layer, 80 layers
        // But int8 quantized reduces this
        let bytes_per_token = if self.token_count > 0 && !self.kv_cache.is_empty() {
            self.kv_cache.len() / self.token_count
        } else {
            1280 // Rough estimate for int8 quantized
        };

        let tokens_to_remove = self.token_count - self.max_tokens;
        let bytes_to_remove = tokens_to_remove * bytes_per_token;

        if bytes_to_remove < self.kv_cache.len() {
            self.kv_cache = self.kv_cache[bytes_to_remove..].to_vec();
            self.token_count = self.max_tokens;
            self.dirty = true;
        }
    }

    /// Get the current cache data
    pub fn get_cache(&self) -> &[u8] {
        &self.kv_cache
    }

    /// Get current token count
    pub fn token_count(&self) -> usize {
        self.token_count
    }

    /// Get cache size in bytes
    pub fn byte_size(&self) -> usize {
        self.kv_cache.len()
    }

    /// Check if cache has unsaved changes
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Clear the router cache
    pub fn clear(&mut self) {
        self.kv_cache.clear();
        self.token_count = 0;
        self.dirty = true;
    }

    /// Record an access without modifying data
    pub fn record_access(&mut self) {
        self.last_accessed = Instant::now();
        self.access_count += 1;
    }

    /// Get access count
    pub fn access_count(&self) -> u64 {
        self.access_count
    }

    /// Get time since last access
    pub fn idle_time_secs(&self) -> f64 {
        self.last_accessed.elapsed().as_secs_f64()
    }

    /// Get info about the router cache
    pub fn get_info(&self) -> RouterCacheInfo {
        RouterCacheInfo {
            token_count: self.token_count,
            byte_size: self.kv_cache.len(),
            access_count: self.access_count,
            idle_time_secs: self.idle_time_secs(),
            max_tokens: self.max_tokens,
            utilization_percent: if self.max_tokens > 0 {
                (self.token_count as f64 / self.max_tokens as f64) * 100.0
            } else {
                0.0
            },
            is_dirty: self.dirty,
            backup_path: self.backup_path.to_string_lossy().to_string(),
        }
    }
}

/// Serializable info about the router cache
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouterCacheInfo {
    pub token_count: usize,
    pub byte_size: usize,
    pub access_count: u64,
    pub idle_time_secs: f64,
    pub max_tokens: usize,
    pub utilization_percent: f64,
    pub is_dirty: bool,
    pub backup_path: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_new_router_cache() {
        let temp_dir = TempDir::new().unwrap();
        let backup_path = temp_dir.path().join("router.kv");

        let cache = RouterCache::new(backup_path, Some(4096));

        assert_eq!(cache.token_count(), 0);
        assert_eq!(cache.byte_size(), 0);
        assert_eq!(cache.access_count(), 0);
        assert_eq!(cache.max_tokens, 4096);
    }

    #[test]
    fn test_update_router_cache() {
        let temp_dir = TempDir::new().unwrap();
        let backup_path = temp_dir.path().join("router.kv");

        let mut cache = RouterCache::new(backup_path, None);

        let data = vec![1u8; 1024];
        cache.update(data.clone(), 100);

        assert_eq!(cache.token_count(), 100);
        assert_eq!(cache.byte_size(), 1024);
        assert_eq!(cache.access_count(), 1);
        assert!(cache.is_dirty());
    }

    #[test]
    fn test_append_router_cache() {
        let temp_dir = TempDir::new().unwrap();
        let backup_path = temp_dir.path().join("router.kv");

        let mut cache = RouterCache::new(backup_path, None);

        cache.update(vec![1u8; 512], 50);
        cache.append(vec![2u8; 512], 50);

        assert_eq!(cache.token_count(), 100);
        assert_eq!(cache.byte_size(), 1024);
        assert_eq!(cache.access_count(), 2);
    }

    #[test]
    fn test_save_and_load_backup() {
        let temp_dir = TempDir::new().unwrap();
        let backup_path = temp_dir.path().join("router.kv");

        // Create and save
        {
            let mut cache = RouterCache::new(backup_path.clone(), None);
            cache.update(vec![42u8; 256], 20);
            cache.save_to_backup().unwrap();
        }

        // Load into new instance
        {
            let mut cache = RouterCache::new(backup_path, None);
            cache.load_from_backup().unwrap();

            assert_eq!(cache.token_count(), 20);
            assert_eq!(cache.byte_size(), 256);
            assert_eq!(cache.get_cache(), &[42u8; 256]);
        }
    }

    #[test]
    fn test_truncate_to_fit() {
        let temp_dir = TempDir::new().unwrap();
        let backup_path = temp_dir.path().join("router.kv");

        let mut cache = RouterCache::new(backup_path, Some(100));

        // Add data that exceeds max_tokens
        let data = vec![0u8; 15360]; // 12 bytes per token * 1280 bytes estimate
        cache.update(data, 150); // Over the 100 token limit

        // Manually trigger truncation
        cache.truncate_to_fit();

        // Should be truncated to max_tokens
        assert!(cache.token_count() <= 100);
    }

    #[test]
    fn test_router_cache_info() {
        let temp_dir = TempDir::new().unwrap();
        let backup_path = temp_dir.path().join("router.kv");

        let mut cache = RouterCache::new(backup_path, Some(1000));
        cache.update(vec![1u8; 512], 100);

        let info = cache.get_info();

        assert_eq!(info.token_count, 100);
        assert_eq!(info.byte_size, 512);
        assert_eq!(info.max_tokens, 1000);
        assert!((info.utilization_percent - 10.0).abs() < 0.01);
    }
}
