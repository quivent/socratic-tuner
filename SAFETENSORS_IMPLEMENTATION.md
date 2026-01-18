# Safetensors Implementation and Adapter Lineage Tracking

## Overview
This document describes the implementation of safetensors format for adapter storage and the adapter lineage tracking system in the socratic-tuner Rust backend.

## Changes Summary

### 1. Safetensors Format Implementation
**File:** `src-tauri/src/adapter.rs`

#### Key Changes:
- Replaced JSON serialization with safetensors format for efficient binary storage
- Added metadata storage using safetensors header + sidecar JSON file (for v0.7 API compatibility)
- Implemented backwards compatibility for reading legacy JSON adapters
- Added migration utilities for converting JSON adapters to safetensors

#### Adapter Metadata Structure:
```rust
pub struct AdapterMetadata {
    pub name: String,
    pub turn_count: i32,
    pub total_delta: f64,
    pub parent_id: Option<String>,      // NEW: Parent adapter ID for lineage
    pub created_at: String,
    pub discourse_id: Option<String>,
    pub notes: Option<String>,
    pub base_model: String,             // NEW: Base model name
    pub rank: usize,                    // NEW: LoRA rank
    pub alpha: f64,                     // NEW: LoRA alpha
}
```

#### Functions Implemented:
- `save_adapter()` - Saves weights in safetensors format with metadata sidecar
- `load_adapter()` - Loads from safetensors or falls back to JSON
- `load_safetensors()` - Internal: Parse safetensors binary format
- `load_legacy_json()` - Internal: Parse old JSON format
- `migrate_to_safetensors()` - Convert JSON adapter to safetensors

### 2. Adapter Lineage Tracking
**File:** `src-tauri/src/db/mod.rs`

#### Database Schema Updates:
- Added indexes for efficient lineage queries (v2 migration)
- `idx_adapters_parent` - Index on `parent_id` for lineage traversal
- `idx_adapters_discourse` - Index for discourse-adapter queries
- `idx_adapters_created_at` - Index for chronological sorting

#### New Database Methods:
- `get_adapter_by_id(id)` - Retrieve single adapter by ID
- `get_adapter_lineage(adapter_id)` - Get full lineage chain (child → parent → grandparent → ...)
- `set_adapter_parent(adapter_id, parent_id)` - Update parent relationship
- `get_discourse_adapters(discourse_id)` - Get all adapters for a discourse
- `get_child_adapters(parent_id)` - Get all child adapters of a parent

### 3. Updated Commands
**File:** `src-tauri/src/commands/mod.rs`

#### Modified Commands:
- `save_adapter()` - Now accepts:
  - `parent_id: Option<String>` - ID of parent adapter
  - `base_model: Option<String>` - Base model name (default: "llama-3.2-1B")
  - `rank: Option<usize>` - LoRA rank (default: 16)
  - `alpha: Option<f64>` - LoRA alpha (default: 32.0)

- `trigger_consolidation()` - Automatically tracks previous adapter as parent

#### New Commands:
- `get_adapter_lineage(adapter_id)` - Returns Vec<Adapter> from newest to oldest
- `set_adapter_parent(adapter_id, parent_id)` - Manual lineage correction
- `migrate_adapter_to_safetensors(json_path, safetensors_path)` - Single file migration
- `batch_migrate_adapters(adapters_dir)` - Batch convert all JSON files in directory

### 4. Command Registration
**File:** `src-tauri/src/lib.rs`

Added new commands to the Tauri invoke handler:
```rust
commands::get_adapter_lineage,
commands::set_adapter_parent,
commands::migrate_adapter_to_safetensors,
commands::batch_migrate_adapters,
```

## File Format

### Safetensors File Structure:
```
adapter_v3.safetensors          # Binary weights
adapter_v3.safetensors.meta.json  # Metadata sidecar (for easy extraction)
```

### Metadata Storage:
- Primary: Embedded in safetensors header as `__metadata__` key
- Sidecar: `*.safetensors.meta.json` file for easier access (workaround for safetensors v0.7 API limitations)

### Backwards Compatibility:
- Existing JSON adapters can still be loaded
- Migration tools provided for conversion
- Fallback to legacy JSON format if safetensors parsing fails

## Usage Examples

### Frontend (TypeScript):
```typescript
// Save adapter with parent tracking
await invoke('save_adapter', {
  name: 'experiment_v2',
  discourseId: discourse.id,
  parentId: previousAdapter.id,  // Track lineage
  turnCount: 25,
  totalDelta: 1.42,
  notes: 'Improved version with better convergence',
  baseModel: 'llama-3.2-1B',
  rank: 16,
  alpha: 32.0
});

// Get lineage chain
const lineage = await invoke('get_adapter_lineage', {
  adapterId: currentAdapter.id
});
// Returns: [current, parent, grandparent, ...]

// Migrate old JSON adapters
const migrated = await invoke('batch_migrate_adapters', {
  adaptersDir: '$MODELS_DIR/eigen/adapters'
});
console.log(`Migrated ${migrated.length} adapters`);
```

### Rust (Backend):
```rust
// Lineage is automatically tracked during consolidation
// The most recent discourse adapter becomes the parent

// Manual lineage correction
db.set_adapter_parent(&adapter_id, Some(&parent_id))?;

// Query lineage
let lineage = db.get_adapter_lineage(&adapter_id)?;
for (i, adapter) in lineage.iter().enumerate() {
    println!("Generation {}: {} (created: {})", i, adapter.name, adapter.created_at);
}
```

## Benefits

### Safetensors Format:
1. **Efficiency** - Binary format is faster to read/write than JSON
2. **Cross-platform** - Standard format used by HuggingFace, PyTorch
3. **Safety** - No code execution risk (unlike pickle)
4. **Compatibility** - Can be loaded directly by Python ML frameworks

### Lineage Tracking:
1. **Experiment Tracking** - See how adapters evolve over time
2. **Reproducibility** - Trace back to original base adapter
3. **Analysis** - Compare performance across lineage
4. **Debugging** - Identify when/where issues were introduced

## Migration Path

1. **Existing JSON Adapters:** Continue to work (backwards compatible)
2. **New Adapters:** Automatically saved in safetensors format
3. **Migration:** Use `batch_migrate_adapters()` to convert existing files
4. **Cleanup:** Old JSON files can be safely deleted after migration

## Database Schema v2

The database now includes optimized indexes for lineage queries:

```sql
-- Adapter lineage traversal
CREATE INDEX idx_adapters_parent ON adapters(parent_id) WHERE parent_id IS NOT NULL;

-- Discourse-adapter correlation
CREATE INDEX idx_adapters_discourse ON adapters(discourse_id);

-- Chronological ordering
CREATE INDEX idx_adapters_created_at ON adapters(created_at DESC);
```

## Testing

Build verification:
```bash
cd src-tauri
cargo check  # Verifies compilation
cargo test   # Run test suite
```

## Future Enhancements

1. **Lineage Visualization** - Graph visualization in frontend
2. **Diff Tool** - Compare weights between parent and child
3. **Automatic Migration** - Background task to convert old JSON files
4. **Compression** - Optional compression for safetensors files
5. **Metadata Extraction** - Direct safetensors metadata reading when API improves
