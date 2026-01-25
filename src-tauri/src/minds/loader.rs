//! Mind identity loader for the Socratic Tuner
//!
//! This module handles loading mind identity files from the filesystem
//! and caching them to avoid repeated file reads.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, RwLock};

/// Global cache for mind identities
static MIND_CACHE: LazyLock<RwLock<HashMap<String, String>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Error type for mind loading operations
#[derive(Debug)]
pub enum MindError {
    NotFound(String),
    IoError(std::io::Error),
    CacheLockError,
}

impl std::fmt::Display for MindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MindError::NotFound(id) => write!(f, "Mind '{}' not found", id),
            MindError::IoError(e) => write!(f, "IO error loading mind: {}", e),
            MindError::CacheLockError => write!(f, "Failed to acquire cache lock"),
        }
    }
}

impl std::error::Error for MindError {}

impl From<std::io::Error> for MindError {
    fn from(e: std::io::Error) -> Self {
        MindError::IoError(e)
    }
}

/// Get the base path for minds directory
fn get_minds_base_path() -> PathBuf {
    // Check for custom path via environment variable
    if let Ok(custom_path) = std::env::var("SOCRATIC_MINDS_PATH") {
        return PathBuf::from(custom_path);
    }

    // Default to ~/socratic-tuner/minds
    if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join("socratic-tuner").join("minds")
    } else {
        PathBuf::from("minds")
    }
}

/// Load the identity content for a mind
///
/// This function reads the IDENTITY.md file from ~/socratic-tuner/minds/{mind_id}/IDENTITY.md
/// and caches the result for subsequent calls.
///
/// # Arguments
/// * `mind_id` - The identifier for the mind (e.g., "claude-shannon")
///
/// # Returns
/// * `Ok(String)` - The content of the identity file
/// * `Err(MindError)` - If the mind or file doesn't exist
///
/// # Example
/// ```ignore
/// let identity = load_mind_identity("claude-shannon")?;
/// ```
pub fn load_mind_identity(mind_id: &str) -> Result<String, MindError> {
    // Check cache first
    {
        let cache = MIND_CACHE.read().map_err(|_| MindError::CacheLockError)?;
        if let Some(content) = cache.get(mind_id) {
            return Ok(content.clone());
        }
    }

    // Not in cache, load from filesystem
    let base_path = get_minds_base_path();
    let identity_path = base_path.join(mind_id).join("IDENTITY.md");

    if !identity_path.exists() {
        return Err(MindError::NotFound(mind_id.to_string()));
    }

    let content = std::fs::read_to_string(&identity_path)?;

    // Cache the content
    {
        let mut cache = MIND_CACHE.write().map_err(|_| MindError::CacheLockError)?;
        cache.insert(mind_id.to_string(), content.clone());
    }

    Ok(content)
}

/// Load mind identity, returning None if the mind doesn't exist or mind_id is None
///
/// This is a convenience wrapper that handles the common case of optional mind IDs.
///
/// # Arguments
/// * `mind_id` - Optional mind identifier
///
/// # Returns
/// * `Ok(Some(String))` - The identity content if mind exists
/// * `Ok(None)` - If mind_id is None or mind doesn't exist
/// * `Err(MindError)` - Only for critical errors (IO failures, cache lock issues)
pub fn load_mind_identity_optional(mind_id: Option<&str>) -> Result<Option<String>, MindError> {
    match mind_id {
        None => Ok(None),
        Some(id) => match load_mind_identity(id) {
            Ok(content) => Ok(Some(content)),
            Err(MindError::NotFound(_)) => Ok(None),
            Err(e) => Err(e),
        },
    }
}

/// Clear the mind cache
///
/// Useful for testing or when mind files have been updated.
pub fn clear_mind_cache() -> Result<(), MindError> {
    let mut cache = MIND_CACHE.write().map_err(|_| MindError::CacheLockError)?;
    cache.clear();
    Ok(())
}

/// Get statistics about the mind cache
pub fn get_cache_stats() -> Result<usize, MindError> {
    let cache = MIND_CACHE.read().map_err(|_| MindError::CacheLockError)?;
    Ok(cache.len())
}

/// List all available minds by scanning the minds directory
pub fn list_available_minds() -> Result<Vec<String>, MindError> {
    let base_path = get_minds_base_path();

    if !base_path.exists() {
        return Ok(Vec::new());
    }

    let mut minds = Vec::new();
    for entry in std::fs::read_dir(&base_path)? {
        let entry = entry?;
        let path = entry.path();

        // Check if it's a directory with an IDENTITY.md file
        if path.is_dir() {
            let identity_path = path.join("IDENTITY.md");
            if identity_path.exists() {
                if let Some(name) = path.file_name() {
                    if let Some(name_str) = name.to_str() {
                        minds.push(name_str.to_string());
                    }
                }
            }
        }
    }

    minds.sort();
    Ok(minds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minds_base_path() {
        let path = get_minds_base_path();
        assert!(path.to_string_lossy().contains("minds"));
    }

    #[test]
    fn test_load_mind_identity_optional_none() {
        let result = load_mind_identity_optional(None);
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_cache_stats() {
        let stats = get_cache_stats();
        assert!(stats.is_ok());
    }
}
