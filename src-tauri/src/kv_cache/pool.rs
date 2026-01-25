//! Mind Pool - Individual mind KV cache storage
//!
//! Each MindPool represents a single mind's KV cache state,
//! which can be either:
//! - Hot (in memory): kv_cache contains the int8 serialized cache
//! - Cold (on disk): kv_cache is None, data stored at disk_path

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Instant;

/// A mind's KV cache pool
///
/// Tracks both the cached data (when hot) and metadata about access patterns
/// for LRU eviction decisions.
#[derive(Debug)]
pub struct MindPool {
    /// Unique identifier for this mind (e.g., "claude-shannon")
    pub id: String,

    /// Human-readable name
    pub name: String,

    /// The KV cache data when hot (in memory)
    /// None when cold (evicted to disk)
    /// int8 quantized, serialized format
    pub kv_cache: Option<Vec<u8>>,

    /// Path to disk storage for cold cache
    pub disk_path: PathBuf,

    /// Number of tokens in this cache
    pub token_count: usize,

    /// Last time this mind was accessed
    pub last_accessed: Instant,

    /// Total number of times this mind has been accessed
    pub access_count: u64,

    /// Size in bytes when loaded
    pub byte_size: usize,

    /// Whether this mind is currently being loaded (prevents double-load)
    pub loading: bool,
}

impl MindPool {
    /// Create a new MindPool for a mind
    ///
    /// # Arguments
    /// * `id` - Unique identifier
    /// * `name` - Human-readable name
    /// * `disk_path` - Path for cold storage
    pub fn new(id: String, name: String, disk_path: PathBuf) -> Self {
        Self {
            id,
            name,
            kv_cache: None,
            disk_path,
            token_count: 0,
            last_accessed: Instant::now(),
            access_count: 0,
            byte_size: 0,
            loading: false,
        }
    }

    /// Create a new hot MindPool with data
    ///
    /// # Arguments
    /// * `id` - Unique identifier
    /// * `name` - Human-readable name
    /// * `kv_data` - The KV cache data (int8 serialized)
    /// * `token_count` - Number of tokens
    /// * `disk_path` - Path for cold storage when evicted
    pub fn new_hot(
        id: String,
        name: String,
        kv_data: Vec<u8>,
        token_count: usize,
        disk_path: PathBuf,
    ) -> Self {
        let byte_size = kv_data.len();
        Self {
            id,
            name,
            kv_cache: Some(kv_data),
            disk_path,
            token_count,
            last_accessed: Instant::now(),
            access_count: 1,
            byte_size,
            loading: false,
        }
    }

    /// Check if this mind is hot (in memory)
    pub fn is_hot(&self) -> bool {
        self.kv_cache.is_some()
    }

    /// Check if this mind is cold (on disk only)
    pub fn is_cold(&self) -> bool {
        self.kv_cache.is_none()
    }

    /// Record an access, updating last_accessed and access_count
    pub fn record_access(&mut self) {
        self.last_accessed = Instant::now();
        self.access_count += 1;
    }

    /// Get time since last access in seconds
    pub fn idle_time_secs(&self) -> f64 {
        self.last_accessed.elapsed().as_secs_f64()
    }

    /// Load cache from disk into memory
    ///
    /// Returns the loaded byte size or an error
    pub fn load_from_disk(&mut self) -> Result<usize, std::io::Error> {
        if self.is_hot() {
            return Ok(self.byte_size);
        }

        if !self.disk_path.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("KV cache file not found: {:?}", self.disk_path),
            ));
        }

        let data = std::fs::read(&self.disk_path)?;
        self.byte_size = data.len();
        self.kv_cache = Some(data);
        self.record_access();

        Ok(self.byte_size)
    }

    /// Evict cache to disk, freeing memory
    ///
    /// Returns the freed byte size
    pub fn evict_to_disk(&mut self) -> Result<usize, std::io::Error> {
        if let Some(ref data) = self.kv_cache {
            // Ensure parent directory exists
            if let Some(parent) = self.disk_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            std::fs::write(&self.disk_path, data)?;
            let freed = self.byte_size;
            self.kv_cache = None;
            // Keep byte_size for tracking
            Ok(freed)
        } else {
            Ok(0) // Already cold
        }
    }

    /// Update the KV cache data (used after inference)
    ///
    /// # Arguments
    /// * `kv_data` - New KV cache data
    /// * `token_count` - Updated token count
    pub fn update_cache(&mut self, kv_data: Vec<u8>, token_count: usize) {
        self.byte_size = kv_data.len();
        self.token_count = token_count;
        self.kv_cache = Some(kv_data);
        self.record_access();
    }

    /// Get the current cache data if hot
    pub fn get_cache(&self) -> Option<&[u8]> {
        self.kv_cache.as_deref()
    }

    /// Clear the cache completely (both memory and disk)
    pub fn clear(&mut self) -> Result<(), std::io::Error> {
        self.kv_cache = None;
        self.byte_size = 0;
        self.token_count = 0;

        if self.disk_path.exists() {
            std::fs::remove_file(&self.disk_path)?;
        }

        Ok(())
    }
}

/// Serializable info about a MindPool for frontend display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindPoolInfo {
    pub id: String,
    pub name: String,
    pub is_hot: bool,
    pub token_count: usize,
    pub byte_size: usize,
    pub access_count: u64,
    pub idle_time_secs: f64,
    pub disk_path: String,
}

impl From<&MindPool> for MindPoolInfo {
    fn from(pool: &MindPool) -> Self {
        Self {
            id: pool.id.clone(),
            name: pool.name.clone(),
            is_hot: pool.is_hot(),
            token_count: pool.token_count,
            byte_size: pool.byte_size,
            access_count: pool.access_count,
            idle_time_secs: pool.idle_time_secs(),
            disk_path: pool.disk_path.to_string_lossy().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_new_mind_pool() {
        let pool = MindPool::new(
            "test-mind".to_string(),
            "Test Mind".to_string(),
            PathBuf::from("/tmp/test-mind.kv"),
        );

        assert_eq!(pool.id, "test-mind");
        assert!(pool.is_cold());
        assert!(!pool.is_hot());
        assert_eq!(pool.access_count, 0);
    }

    #[test]
    fn test_new_hot_mind_pool() {
        let data = vec![0u8; 1024];
        let pool = MindPool::new_hot(
            "test-mind".to_string(),
            "Test Mind".to_string(),
            data,
            100,
            PathBuf::from("/tmp/test-mind.kv"),
        );

        assert!(pool.is_hot());
        assert!(!pool.is_cold());
        assert_eq!(pool.token_count, 100);
        assert_eq!(pool.byte_size, 1024);
        assert_eq!(pool.access_count, 1);
    }

    #[test]
    fn test_record_access() {
        let mut pool = MindPool::new(
            "test-mind".to_string(),
            "Test Mind".to_string(),
            PathBuf::from("/tmp/test-mind.kv"),
        );

        let initial_access = pool.last_accessed;
        std::thread::sleep(Duration::from_millis(10));

        pool.record_access();

        assert!(pool.last_accessed > initial_access);
        assert_eq!(pool.access_count, 1);
    }

    #[test]
    fn test_mind_pool_info_conversion() {
        let data = vec![0u8; 2048];
        let pool = MindPool::new_hot(
            "shannon".to_string(),
            "Claude Shannon".to_string(),
            data,
            500,
            PathBuf::from("/tmp/shannon.kv"),
        );

        let info: MindPoolInfo = (&pool).into();

        assert_eq!(info.id, "shannon");
        assert_eq!(info.name, "Claude Shannon");
        assert!(info.is_hot);
        assert_eq!(info.token_count, 500);
        assert_eq!(info.byte_size, 2048);
    }
}
