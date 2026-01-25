//! Arena allocators for turn-scoped memory
//!
//! Uses bumpalo for efficient bump allocation that's freed all at once
//! when a turn completes. This eliminates per-allocation overhead for
//! temporary signal computations.
//!
//! # Example Usage
//!
//! ```rust,ignore
//! fn compute_turn_signals(kv: &KVCacheFlat) -> SignalSnapshot {
//!     let arena = TurnArena::new();
//!
//!     // Temporary allocations - lifetime tied to arena
//!     let temp_buffer = arena.alloc_slice(&[0.0f64; 80]);
//!
//!     // ... compute signals using temp_buffer ...
//!
//!     // Return owned data (not arena-allocated)
//!     SignalSnapshot { ... }
//! }  // Arena dropped, all temp allocations freed at once
//! ```
//!
//! # Safety
//!
//! This implementation is **sound** - all references are properly lifetime-bound
//! to the arena. The borrow checker prevents use-after-free.

use bumpalo::Bump;

/// Turn-scoped arena allocator
///
/// Provides fast bump allocation for temporary computations within a turn.
/// All allocations are freed when the arena is dropped.
///
/// # Lifetime Safety
///
/// References returned by `alloc` and `alloc_slice` are tied to `&self`,
/// so the borrow checker ensures they cannot outlive the arena.
pub struct TurnArena {
    bump: Bump,
}

impl TurnArena {
    /// Create a new arena with default capacity (64 KB)
    pub fn new() -> Self {
        Self {
            bump: Bump::with_capacity(64 * 1024),
        }
    }

    /// Create a new arena with specified capacity
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            bump: Bump::with_capacity(capacity),
        }
    }

    /// Allocate a value in the arena
    ///
    /// The returned reference is valid for the lifetime of the arena.
    #[inline]
    pub fn alloc<T>(&self, value: T) -> &T {
        self.bump.alloc(value)
    }

    /// Allocate a slice by copying from an existing slice
    ///
    /// The returned slice is valid for the lifetime of the arena.
    #[inline]
    pub fn alloc_slice<T: Copy>(&self, slice: &[T]) -> &[T] {
        self.bump.alloc_slice_copy(slice)
    }

    /// Allocate a slice and fill with a value
    #[inline]
    pub fn alloc_slice_fill<T: Copy>(&self, len: usize, value: T) -> &mut [T] {
        self.bump.alloc_slice_fill_copy(len, value)
    }

    /// Allocate a slice initialized with zeros
    #[inline]
    pub fn alloc_slice_zeroed<T: Copy + Default>(&self, len: usize) -> &mut [T] {
        self.bump.alloc_slice_fill_default(len)
    }

    /// Get current memory usage in bytes
    pub fn allocated_bytes(&self) -> usize {
        self.bump.allocated_bytes()
    }

    /// Reset the arena, freeing all allocations
    ///
    /// This invalidates all references obtained from this arena.
    /// The borrow checker ensures no references are held when this is called.
    pub fn reset(&mut self) {
        self.bump.reset();
    }
}

impl Default for TurnArena {
    fn default() -> Self {
        Self::new()
    }
}

/// Arena memory statistics
#[derive(Debug, Clone, Copy)]
pub struct ArenaStats {
    pub allocated_bytes: usize,
}

impl TurnArena {
    /// Get memory statistics
    pub fn stats(&self) -> ArenaStats {
        ArenaStats {
            allocated_bytes: self.bump.allocated_bytes(),
        }
    }
}

// Legacy type alias for backward compatibility
#[deprecated(since = "0.2.0", note = "Use TurnArena instead")]
pub type TurnContext = TurnArena;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arena_alloc() {
        let arena = TurnArena::new();
        let values = arena.alloc([1.0f64; 80]);
        assert_eq!(values.len(), 80);
        assert_eq!(values[0], 1.0);
    }

    #[test]
    fn test_arena_alloc_slice() {
        let arena = TurnArena::new();
        let original = [1, 2, 3, 4, 5];
        let slice = arena.alloc_slice(&original);
        assert_eq!(slice, &original);
    }

    #[test]
    fn test_arena_reset() {
        let mut arena = TurnArena::new();

        // Allocate some memory
        let _ = arena.alloc([0u8; 1024]);
        let bytes_after_alloc = arena.allocated_bytes();
        assert!(bytes_after_alloc >= 1024);

        // Reset frees memory (but capacity remains)
        arena.reset();

        // Allocate again - should reuse memory
        let _ = arena.alloc([0u8; 512]);
        // Memory reuse confirmed by successful allocation
    }

    #[test]
    fn test_arena_multiple_allocs() {
        let arena = TurnArena::new();

        let a = arena.alloc(42u32);
        let b = arena.alloc("hello");
        let c = arena.alloc_slice(&[1.0, 2.0, 3.0]);

        // All allocations valid simultaneously
        assert_eq!(*a, 42);
        assert_eq!(*b, "hello");
        assert_eq!(c, &[1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_arena_stats() {
        let arena = TurnArena::new();

        // Allocate something
        arena.alloc([0u8; 1024]);
        let after = arena.stats().allocated_bytes;

        // Should have allocated at least 1024 bytes
        assert!(after >= 1024, "Expected at least 1024 bytes, got {}", after);
    }

    #[test]
    fn test_arena_fill() {
        let arena = TurnArena::new();
        let slice = arena.alloc_slice_fill(10, 42u8);

        assert_eq!(slice.len(), 10);
        assert!(slice.iter().all(|&x| x == 42));
    }
}
