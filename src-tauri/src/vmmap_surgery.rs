//! VMMap Model Surgery Suite — legacy module path, kept for backward
//! compatibility with anything still referencing `crate::vmmap_surgery::*`.
//!
//! The actual implementation has moved to the standalone `model-surgery`
//! crate (crates/model-surgery) so it can never be broken by unrelated
//! changes elsewhere in this workspace. This file is now just a re-export.
//! It is intentionally NOT deleted — kept as a safe fallback per project
//! convention of not removing existing files during refactors.

pub use model_surgery::*;
