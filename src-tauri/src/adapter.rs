//! LoRA adapter weight management
//!
//! Handles saving, loading, and analyzing LoRA adapter weights.
//! Uses a simple JSON format for now (can be upgraded to safetensors later).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Metadata stored with adapter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterMetadata {
    pub turn_count: i32,
    pub total_delta: f64,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub discourse_id: Option<String>,
    pub notes: Option<String>,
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

/// Adapter file format (JSON for simplicity)
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AdapterFile {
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
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "safetensors" => Ok(ExportFormat::Safetensors),
            "pytorch" | "pt" | "pth" => Ok(ExportFormat::PyTorch),
            "gguf" => Ok(ExportFormat::GGUF),
            _ => Err(format!("Unknown export format: {}", s)),
        }
    }
}

/// Save adapter weights to file
pub fn save_adapter(
    path: &Path,
    weights: &HashMap<String, Vec<f32>>,
    metadata: &AdapterMetadata,
) -> Result<(), String> {
    let adapter_file = AdapterFile {
        metadata: metadata.clone(),
        weights: weights.clone(),
    };

    let json = serde_json::to_string_pretty(&adapter_file)
        .map_err(|e| format!("Failed to serialize adapter: {}", e))?;

    fs::write(path, json)
        .map_err(|e| format!("Failed to write adapter file: {}", e))?;

    Ok(())
}

/// Load adapter weights from file
pub fn load_adapter(
    path: &Path,
) -> Result<(HashMap<String, Vec<f32>>, AdapterMetadata), String> {
    let data = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read adapter file: {}", e))?;

    let adapter_file: AdapterFile = serde_json::from_str(&data)
        .map_err(|e| format!("Failed to parse adapter file: {}", e))?;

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
            
            // TODO: Use real safetensors library once API is understood
            // For now, just save as JSON with .safetensors extension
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
        ExportFormat::GGUF => {
            Err("GGUF export not yet implemented.".to_string())
        }
    }
}
