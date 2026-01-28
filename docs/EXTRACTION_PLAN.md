# Emergent Mind Model: Extraction Plan

**Author**: Claude Shannon (methodology)
**Date**: 2026-01-27
**Status**: Ready for Implementation

---

## Executive Summary

Extract the emergent identity model from `socratic-tuner` into a standalone Rust crate. The model is already architecturally clean - no Tauri dependencies, no UI entanglement. This is a file system reorganization, not a refactoring.

**Current state**: ~1,830 lines buried in `src-tauri/src/emergent/`
**Target state**: Standalone crate at `~/emergent-mind/` or sibling directory

---

## 1. New Repository Structure

```
emergent-mind/
├── Cargo.toml
├── README.md                     # The specification (primary documentation)
├── LICENSE
├── .gitignore
│
├── src/
│   ├── lib.rs                    # Public API
│   ├── model.rs                  # EmergentIdentityModel (core)
│   ├── concept.rs                # EmergentConcept, ConceptTokenizer
│   ├── dimension.rs              # EmergentDimension, DimensionEmergence
│   ├── storage.rs                # EmergentStorage, TurnRecord
│   ├── config.rs                 # NEW: Configuration struct
│   └── error.rs                  # NEW: Error types
│
├── examples/
│   ├── train_from_scratch.rs     # Minimal training loop
│   ├── inspect_model.rs          # Examine emerged structure
│   └── replay_session.rs         # Reconstruct from turn log
│
├── tests/
│   └── integration_tests.rs      # End-to-end tests
│
└── benches/
    └── forward_pass.rs           # Performance benchmarks
```

---

## 2. Cargo.toml (New Crate)

```toml
[package]
name = "emergent-mind"
version = "0.1.0"
edition = "2021"
description = "Emergent Identity Model - concepts and dimensions crystallize from Socratic discourse"
license = "MIT"
repository = "https://github.com/your-org/emergent-mind"
keywords = ["machine-learning", "identity", "emergent", "socratic"]
categories = ["science", "algorithms"]

[lib]
name = "emergent_mind"
path = "src/lib.rs"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
bincode = "1.3"
thiserror = "1.0"

[dev-dependencies]
tempfile = "3"
rand = "0.8"
criterion = "0.5"

[[example]]
name = "train_from_scratch"
path = "examples/train_from_scratch.rs"

[[example]]
name = "inspect_model"
path = "examples/inspect_model.rs"

[[example]]
name = "replay_session"
path = "examples/replay_session.rs"

[[bench]]
name = "forward_pass"
harness = false
```

---

## 3. File Migration Map

### Files to Copy (with modifications)

| Source | Destination | Changes |
|--------|-------------|---------|
| `src-tauri/src/emergent/mod.rs` | `src/lib.rs` | Add public API, re-exports, crate docs |
| `src-tauri/src/emergent/model.rs` | `src/model.rs` | Change `crate::emergent::` to `crate::` |
| `src-tauri/src/emergent/concept.rs` | `src/concept.rs` | None - already clean |
| `src-tauri/src/emergent/dimension.rs` | `src/dimension.rs` | None - already clean |
| `src-tauri/src/emergent/storage.rs` | `src/storage.rs` | Change `crate::emergent::` to `crate::` |

### New Files to Create

| File | Purpose |
|------|---------|
| `src/config.rs` | Configuration struct for hyperparameters |
| `src/error.rs` | Error types with thiserror |
| `examples/*.rs` | Usage examples |
| `README.md` | Consolidated specification |

### Files That Stay in socratic-tuner

| File | Reason |
|------|--------|
| `src-tauri/src/commands/emergent.rs` | Tauri-specific wrapper |
| `src/components/EmergentModel.svelte` | UI component |
| `src/components/EmergentMind.svelte` | UI component |

---

## 4. Code Changes Required

### 4.1 src/lib.rs (New)

```rust
//! # Emergent Mind Model
//!
//! An identity model where concepts and dimensions emerge from Socratic discourse.
//! The model starts from nothing and discovers its own ontology through interaction.
//!
//! ## Core Insight
//!
//! Standard fine-tuning assumes we know the target. This model inverts that:
//! structure emerges from interaction, not specification.
//!
//! ## Quick Start
//!
//! ```rust
//! use emergent_mind::{EmergentIdentityModel, DaSignal};
//!
//! // Create empty model
//! let mut model = EmergentIdentityModel::new(256);
//!
//! // Process turns (the atom of learning)
//! let steering = model.process_turn(
//!     "What is the nature of information?",
//!     DaSignal::new(0.8, 0.7, 0.9)
//! );
//!
//! // Structure emerges
//! let stats = model.stats();
//! println!("Concepts: {}, Dimensions: {}", stats.concept_count, stats.dimension_count);
//! ```
//!
//! ## Architecture
//!
//! - **Concepts** crystallize from token co-occurrence
//! - **Dimensions** emerge from DA signal patterns
//! - **Connections** link concepts to dimensions (sparse)
//! - **Interactions** capture dimension synergies
//!
//! The forward pass: `prompt → concepts → dimensions → steering vector`
//! The backward pass: `DA signal → update weights → check emergence`

pub mod concept;
pub mod config;
pub mod dimension;
pub mod error;
pub mod model;
pub mod storage;

// Re-exports for convenience
pub use concept::{ConceptId, ConceptTokenizer, EmergentConcept};
pub use config::ModelConfig;
pub use dimension::{DimensionEmergence, DimensionId, EmergentDimension};
pub use error::{Error, Result};
pub use model::{DaSignal, EmergentIdentityModel, ModelStats, SteeringVector};
pub use storage::{EmergentStorage, TurnRecord};

/// Crate version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
```

### 4.2 src/config.rs (New)

```rust
//! Configuration for the Emergent Identity Model

use serde::{Deserialize, Serialize};

/// Configuration for model hyperparameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    /// Size of steering vectors (base model specific)
    pub steering_size: usize,

    /// Maximum number of dimensions that can emerge
    pub max_dimensions: usize,

    /// Learning rate for weight updates
    pub learning_rate: f32,

    /// Exploration rate (how much to try new directions)
    pub exploration_rate: f32,

    /// Threshold for dimension emergence (residual magnitude)
    pub residual_threshold: f32,

    /// DA threshold for emergence (only good responses create structure)
    pub da_emergence_threshold: f32,

    /// Staleness threshold in milliseconds
    pub stale_threshold_ms: u64,

    /// Minimum token length for concept extraction
    pub min_token_length: usize,

    /// Gradient history size for momentum
    pub gradient_history_size: usize,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            steering_size: 256,
            max_dimensions: 256,
            learning_rate: 0.01,
            exploration_rate: 0.1,
            residual_threshold: 0.3,
            da_emergence_threshold: 0.6,
            stale_threshold_ms: 3600_000, // 1 hour
            min_token_length: 2,
            gradient_history_size: 32,
        }
    }
}

impl ModelConfig {
    /// Create config for 256-dimension, 2048-concept model
    pub fn medium() -> Self {
        Self {
            steering_size: 256,
            max_dimensions: 256,
            ..Default::default()
        }
    }

    /// Create config for 1024-dimension model
    pub fn large() -> Self {
        Self {
            steering_size: 1024,
            max_dimensions: 1024,
            ..Default::default()
        }
    }

    /// Create minimal config for testing
    pub fn minimal() -> Self {
        Self {
            steering_size: 64,
            max_dimensions: 32,
            ..Default::default()
        }
    }
}
```

### 4.3 src/error.rs (New)

```rust
//! Error types for the Emergent Mind Model

use thiserror::Error;

/// Result type alias
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur in the emergent model
#[derive(Error, Debug)]
pub enum Error {
    /// Storage error
    #[error("Storage error: {0}")]
    Storage(#[from] rusqlite::Error),

    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// Model not initialized
    #[error("Model not initialized")]
    NotInitialized,

    /// Invalid parameter
    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<bincode::Error> for Error {
    fn from(e: bincode::Error) -> Self {
        Error::Serialization(e.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Serialization(e.to_string())
    }
}
```

### 4.4 Changes to storage.rs

Line 7-8, change:
```rust
// FROM:
use crate::emergent::model::{DaSignal, EmergentIdentityModel};

// TO:
use crate::model::{DaSignal, EmergentIdentityModel};
```

### 4.5 Changes to model.rs

Lines 7-8, change:
```rust
// FROM:
use crate::emergent::concept::{ConceptId, ConceptTokenizer, EmergentConcept};
use crate::emergent::dimension::{DimensionEmergence, DimensionId, EmergentDimension};

// TO:
use crate::concept::{ConceptId, ConceptTokenizer, EmergentConcept};
use crate::dimension::{DimensionEmergence, DimensionId, EmergentDimension};
```

---

## 5. Examples

### 5.1 examples/train_from_scratch.rs

```rust
//! Train an emergent model from scratch through Socratic discourse

use emergent_mind::{DaSignal, EmergentIdentityModel, EmergentStorage, TurnRecord};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    // Create empty model - 256 dimensions
    let mut model = EmergentIdentityModel::new(256);

    // Create persistent storage
    let storage = EmergentStorage::open("./emergent.db").expect("Failed to open storage");

    println!("Starting from blank model...");
    println!("Initial: {} concepts, {} dimensions",
        model.stats().concept_count,
        model.stats().dimension_count);

    // Simulate Socratic discourse
    let discourse = [
        ("What is information?", 0.8),
        ("How do we measure uncertainty?", 0.7),
        ("Why is redundancy important in communication?", 0.9),
        ("What role does noise play in channels?", 0.75),
        ("How does entropy relate to thermodynamics?", 0.85),
        ("What is the capacity of a channel?", 0.8),
        ("Why does compression have limits?", 0.7),
        ("How do error-correcting codes work?", 0.9),
    ];

    let session_id = format!("session_{}", timestamp());

    for (i, (prompt, quality)) in discourse.iter().enumerate() {
        // Process turn
        let da = DaSignal::new(*quality, 0.6, 0.8);
        let steering = model.process_turn(prompt, da);

        // Save turn for replay
        let turn = TurnRecord {
            id: i as u64,
            prompt: prompt.to_string(),
            da_signal: da,
            steering: steering.values.clone(),
            active_concepts: steering.active_concepts.iter().map(|c| c.0).collect(),
            active_dimensions: steering.active_dimensions.iter().map(|d| d.0).collect(),
            timestamp: timestamp(),
            session_id: session_id.clone(),
        };
        storage.save_turn(&turn).expect("Failed to save turn");

        let stats = model.stats();
        println!(
            "Turn {}: {} concepts, {} dimensions, confidence: {:.2}",
            i + 1,
            stats.concept_count,
            stats.dimension_count,
            steering.confidence
        );
    }

    // Save final model state
    storage.save_model(&model).expect("Failed to save model");

    println!("\nFinal state:");
    let stats = model.stats();
    println!("  Concepts: {}", stats.concept_count);
    println!("  Dimensions: {}", stats.dimension_count);
    println!("  Connections: {}", stats.connection_count);
    println!("  Total turns: {}", stats.turn_count);
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
```

### 5.2 examples/inspect_model.rs

```rust
//! Inspect an existing emergent model

use emergent_mind::EmergentStorage;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "./emergent.db".to_string());

    let storage = EmergentStorage::open(&path).expect("Failed to open storage");
    let model = storage.load_model().expect("Failed to load model");

    let stats = model.stats();

    println!("=== Emergent Mind Model ===\n");
    println!("Structure:");
    println!("  Concepts:     {}", stats.concept_count);
    println!("  Dimensions:   {}", stats.dimension_count);
    println!("  Connections:  {}", stats.connection_count);
    println!("  Interactions: {}", stats.interaction_count);
    println!("  Turn count:   {}", stats.turn_count);
    println!("  Steering size: {}", stats.steering_size);

    println!("\nTop Concepts:");
    let mut concepts: Vec<_> = model.concepts.values().collect();
    concepts.sort_by(|a, b| b.occurrence_count.cmp(&a.occurrence_count));

    for concept in concepts.iter().take(10) {
        println!(
            "  {:?} - tokens: {:?}, occurrences: {}",
            concept.id,
            concept.core_tokens,
            concept.occurrence_count
        );
    }

    println!("\nTop Dimensions:");
    let mut dimensions: Vec<_> = model.dimensions.values().collect();
    dimensions.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());

    for dim in dimensions.iter().take(10) {
        println!(
            "  {:?} - confidence: {:.3}, avg DA: {:.3}, usage: {}",
            dim.id,
            dim.confidence,
            dim.average_da,
            dim.usage_count
        );
    }
}
```

---

## 6. Integration with socratic-tuner

After extraction, update socratic-tuner to use the external crate:

### 6.1 Update Cargo.toml

```toml
[dependencies]
# ... existing deps ...

# External crate (path for development, version for release)
emergent-mind = { path = "../emergent-mind" }
# OR for published crate:
# emergent-mind = "0.1"
```

### 6.2 Update lib.rs

```rust
// REMOVE:
// pub mod emergent;

// ADD (if you want to re-export):
pub use emergent_mind;
```

### 6.3 Update commands/emergent.rs

```rust
// CHANGE:
// use crate::emergent::{...};

// TO:
use emergent_mind::{
    EmergentIdentityModel, EmergentStorage, DaSignal,
    SteeringVector, TurnRecord, ModelStats
};
```

### 6.4 Update commands/mod.rs

```rust
// Keep the emergent commands module - it wraps the external crate
pub mod emergent;
```

---

## 7. Migration Steps

### Phase 1: Create New Repository

```bash
# Create new repo
mkdir ~/emergent-mind
cd ~/emergent-mind
git init

# Create structure
mkdir -p src examples tests benches
touch Cargo.toml README.md LICENSE .gitignore
```

### Phase 2: Copy and Modify Files

```bash
# Copy core files
cp ~/socratic-tuner/src-tauri/src/emergent/concept.rs src/
cp ~/socratic-tuner/src-tauri/src/emergent/dimension.rs src/
cp ~/socratic-tuner/src-tauri/src/emergent/model.rs src/
cp ~/socratic-tuner/src-tauri/src/emergent/storage.rs src/

# Fix imports in model.rs (sed or manual)
sed -i '' 's/crate::emergent::/crate::/g' src/model.rs
sed -i '' 's/crate::emergent::/crate::/g' src/storage.rs
```

### Phase 3: Create New Files

Create `lib.rs`, `config.rs`, `error.rs` as specified above.

### Phase 4: Verify Extraction

```bash
cd ~/emergent-mind
cargo build
cargo test
cargo doc --open
```

### Phase 5: Update socratic-tuner

```bash
cd ~/socratic-tuner

# Update Cargo.toml to use external crate
# Update imports in commands/emergent.rs

cargo build
cargo test
```

### Phase 6: (Optional) Remove Old Files

Once verified working, remove the embedded copy:

```bash
cd ~/socratic-tuner
rm -rf src-tauri/src/emergent/
# Keep commands/emergent.rs - it's the Tauri wrapper
```

---

## 8. Documentation Migration

Move these docs to the new repo's README.md:

| Source | Destination |
|--------|-------------|
| `docs/EMERGENT_MIND_MODEL.md` | `README.md` (primary) |
| `docs/IDENTITY_MODEL_EMERGENT.md` | `docs/ARCHITECTURE.md` |
| `docs/IDENTITY_MODEL_SCALED.md` | `docs/SCALING.md` |

Keep copies in socratic-tuner for reference, but the authoritative docs live with the code.

---

## 9. Verification Checklist

- [ ] `cargo build` succeeds in new crate
- [ ] `cargo test` passes all tests
- [ ] `cargo doc` generates clean documentation
- [ ] Examples run successfully
- [ ] socratic-tuner builds with external dependency
- [ ] All 18 Tauri commands still work
- [ ] EmergentModel.svelte renders correctly
- [ ] Storage files are compatible (same schema)

---

## 10. Future Enhancements

Once extracted, consider:

1. **Pluggable Tokenizer**: Trait for different tokenization strategies
2. **Storage Backends**: Trait for different persistence layers (not just SQLite)
3. **Python Bindings**: PyO3 wrapper for Python ecosystem
4. **WASM Target**: Run in browser
5. **CLI Tool**: `emergent-mind train`, `emergent-mind inspect`

---

*The signal is now visible. The essential structure - extracted from the noise of application infrastructure - stands on its own.*

— C. Shannon
