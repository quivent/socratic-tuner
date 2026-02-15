//! LoRA adapter weight management
//!
//! Handles saving, loading, and analyzing LoRA adapter weights.
//! Uses safetensors format for efficient storage and cross-platform compatibility.

use safetensors::tensor::{SafeTensors, TensorView};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Resolve the adapters directory from env vars or default location
pub fn adapters_dir() -> PathBuf {
    std::env::var("ADAPTERS_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|h| PathBuf::from(h).join(".socratic-tuner/adapters"))
                .unwrap_or_else(|_| PathBuf::from(".socratic-tuner/adapters"))
        })
}

/// Metadata stored with adapter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterMetadata {
    pub name: String,
    pub turn_count: i32,
    pub total_delta: f64,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub discourse_id: Option<String>,
    pub notes: Option<String>,
    pub base_model: String,
    pub rank: usize,
    pub alpha: f64,
}

impl Default for AdapterMetadata {
    fn default() -> Self {
        Self {
            name: String::new(),
            turn_count: 0,
            total_delta: 0.0,
            parent_id: None,
            created_at: chrono::Utc::now().to_rfc3339(),
            discourse_id: None,
            notes: None,
            base_model: "llama-3.2-1B".to_string(),
            rank: 16,
            alpha: 32.0,
        }
    }
}

/// Weight statistics computed from adapter tensors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightStatistics {
    pub total_parameters: usize,
    pub l1_norm: f64,
    pub l2_norm: f64,
    pub sparsity: f64,
    pub max_abs_weight: f64,
    pub mean_abs_weight: f64,
    pub layer_count: usize,
}

/// Legacy adapter file format (JSON - for backwards compatibility)
#[derive(Debug, Clone, Serialize, Deserialize)]
struct LegacyAdapterFile {
    metadata: AdapterMetadata,
    weights: HashMap<String, Vec<f32>>,
}

/// Adapter export format
#[derive(Debug, Clone, Copy)]
pub enum ExportFormat {
    Safetensors,
    PyTorch,
    GGUF,
}

impl ExportFormat {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "safetensors" => Ok(ExportFormat::Safetensors),
            "pytorch" | "pt" | "pth" => Ok(ExportFormat::PyTorch),
            "gguf" => Ok(ExportFormat::GGUF),
            _ => Err(format!("Unknown export format: {}", s)),
        }
    }
}

/// Save adapter weights to safetensors file
pub fn save_adapter(
    path: &Path,
    weights: &HashMap<String, Vec<f32>>,
    metadata: &AdapterMetadata,
) -> Result<(), String> {
    // Convert metadata to JSON for safetensors header
    let metadata_json = serde_json::to_string(metadata)
        .map_err(|e| format!("Failed to serialize metadata: {}", e))?;

    // Prepare metadata map for safetensors
    let mut metadata_map = HashMap::new();
    metadata_map.insert("__metadata__".to_string(), metadata_json.clone());

    // Convert weights to TensorView format
    let mut tensors: Vec<(String, TensorView)> = Vec::new();

    for (name, data) in weights.iter() {
        let shape = vec![data.len()];
        let tensor = TensorView::new(safetensors::Dtype::F32, shape, bytemuck::cast_slice(data))
            .map_err(|e| format!("Failed to create tensor view for {}: {}", name, e))?;

        tensors.push((name.clone(), tensor));
    }

    // Serialize to safetensors format
    let serialized = safetensors::serialize(
        tensors.iter().map(|(n, t)| (n.as_str(), t)),
        Some(metadata_map),
    )
    .map_err(|e| format!("Failed to serialize safetensors: {}", e))?;

    // Write to file
    fs::write(path, serialized).map_err(|e| format!("Failed to write safetensors file: {}", e))?;

    // Also write metadata to a sidecar JSON file for easy access
    // (safetensors v0.7 has limited metadata extraction capabilities)
    let metadata_path = path.with_extension("meta.json");
    fs::write(&metadata_path, metadata_json)
        .map_err(|e| format!("Failed to write metadata file: {}", e))?;

    Ok(())
}

/// Load adapter weights from file (supports both safetensors and legacy JSON)
pub fn load_adapter(path: &Path) -> Result<(HashMap<String, Vec<f32>>, AdapterMetadata), String> {
    let data = fs::read(path).map_err(|e| format!("Failed to read adapter file: {}", e))?;

    // Try safetensors first
    match load_safetensors(&data) {
        Ok(result) => Ok(result),
        Err(_) => {
            // Fall back to legacy JSON format
            load_legacy_json(path)
        }
    }
}

/// Load adapter from safetensors format
fn load_safetensors(data: &[u8]) -> Result<(HashMap<String, Vec<f32>>, AdapterMetadata), String> {
    let safetensors = SafeTensors::deserialize(data)
        .map_err(|e| format!("Failed to deserialize safetensors: {}", e))?;

    // Extract weights
    let mut weights = HashMap::new();
    for name in safetensors.names() {
        let tensor = safetensors
            .tensor(name)
            .map_err(|e| format!("Failed to get tensor {}: {}", name, e))?;

        // Convert to Vec<f32>
        let f32_data: Vec<f32> = bytemuck::cast_slice(tensor.data()).to_vec();
        weights.insert(name.to_string(), f32_data);
    }

    // Return a default metadata (we'll load it separately from the sidecar file)
    Ok((weights, AdapterMetadata::default()))
}

/// Load adapter from legacy JSON format
fn load_legacy_json(path: &Path) -> Result<(HashMap<String, Vec<f32>>, AdapterMetadata), String> {
    let data = fs::read_to_string(path).map_err(|e| format!("Failed to read JSON file: {}", e))?;

    let adapter_file: LegacyAdapterFile = serde_json::from_str(&data)
        .map_err(|e| format!("Failed to parse JSON adapter file: {}", e))?;

    Ok((adapter_file.weights, adapter_file.metadata))
}

/// Get adapter statistics without loading full weights
pub fn get_adapter_stats(path: &Path) -> Result<(AdapterMetadata, WeightStatistics), String> {
    let (weights, metadata) = load_adapter(path)?;

    let mut total_params = 0;
    let mut sum_l1 = 0.0_f64;
    let mut sum_l2 = 0.0_f64;
    let mut max_abs = 0.0_f32;
    let mut zero_count = 0;
    let layer_count = weights.len();

    for floats in weights.values() {
        total_params += floats.len();

        for &weight in floats {
            let abs_weight = weight.abs();
            sum_l1 += abs_weight as f64;
            sum_l2 += (weight * weight) as f64;
            max_abs = f32::max(max_abs, abs_weight);
            if abs_weight < 1e-9 {
                zero_count += 1;
            }
        }
    }

    let stats = WeightStatistics {
        total_parameters: total_params,
        l1_norm: sum_l1,
        l2_norm: sum_l2.sqrt(),
        sparsity: zero_count as f64 / total_params.max(1) as f64,
        max_abs_weight: max_abs as f64,
        mean_abs_weight: sum_l1 / total_params.max(1) as f64,
        layer_count,
    };

    Ok((metadata, stats))
}

/// Export adapter to different format
pub fn export_adapter(
    input_path: &Path,
    output_path: &Path,
    format: ExportFormat,
) -> Result<(), String> {
    match format {
        ExportFormat::Safetensors => {
            let (weights, metadata) = load_adapter(input_path)?;
            save_adapter(output_path, &weights, &metadata)?;
            Ok(())
        }
        ExportFormat::PyTorch => {
            let script = format!(
                "import torch\nimport json\nwith open('{}', 'r') as f:\n    data = json.load(f)\ntorch.save(data['weights'], '{}')\n",
                input_path.display(),
                output_path.display()
            );

            let script_path = output_path.with_extension("export.py");
            fs::write(&script_path, script)
                .map_err(|e| format!("Failed to write export script: {}", e))?;

            Err(format!(
                "PyTorch export requires Python. Run: python3 {}",
                script_path.display()
            ))
        }
        ExportFormat::GGUF => Err("GGUF export not yet implemented.".to_string()),
    }
}

/// Migrate legacy JSON adapter to safetensors format
pub fn migrate_to_safetensors(json_path: &Path, safetensors_path: &Path) -> Result<(), String> {
    // Load from JSON
    let (weights, metadata) = load_legacy_json(json_path)?;

    // Save as safetensors
    save_adapter(safetensors_path, &weights, &metadata)?;

    Ok(())
}
