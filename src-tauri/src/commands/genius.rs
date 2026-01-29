//! Tauri commands for the Genius Matrix

use crate::db::{MindCategory, MindSubSpecialty, MindSpecialtyScore, EmergentState};
use crate::genius_matrix::{GeniusMatrix, GeniusMind, Dimension, NUM_DIMENSIONS, NUM_MINDS};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

use super::AppState;

/// State for the genius matrix
pub struct GeniusState {
    pub matrix: Mutex<GeniusMatrix>,
}

impl GeniusState {
    pub fn new() -> Self {
        Self {
            matrix: Mutex::new(GeniusMatrix::new_heuristic()),
        }
    }
}

/// Response for matrix stats
#[derive(Debug, Serialize)]
pub struct GeniusMatrixStats {
    pub num_minds: usize,
    pub num_dimensions: usize,
    pub version: u32,
    pub notes: Vec<String>,
}

/// Response for a mind query result
#[derive(Debug, Clone, Serialize)]
pub struct MindQueryResult {
    pub id: usize,
    pub slug: String,
    pub name: String,
    pub era: String,
    pub domain: Vec<String>,
    pub similarity: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub embedding: Vec<f32>,
}

/// Lightweight mind info (no embedding)
#[derive(Debug, Clone, Serialize)]
pub struct MindInfo {
    pub id: usize,
    pub slug: String,
    pub name: String,
    pub era: String,
    pub domain: Vec<String>,
}

/// Response for dimension info
#[derive(Debug, Serialize)]
pub struct DimensionInfo {
    pub id: usize,
    pub name: String,
    pub description: String,
    pub opposite: Option<String>,
}

/// Get matrix statistics
#[tauri::command]
pub fn genius_stats(state: tauri::State<GeniusState>) -> Result<GeniusMatrixStats, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;
    Ok(GeniusMatrixStats {
        num_minds: matrix.minds.len(),
        num_dimensions: matrix.dimensions.len(),
        version: matrix.version,
        notes: matrix.notes.clone(),
    })
}

/// Get all dimensions
#[tauri::command]
pub fn genius_get_dimensions(state: tauri::State<GeniusState>) -> Result<Vec<DimensionInfo>, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;
    Ok(matrix.dimensions.iter().map(|d| DimensionInfo {
        id: d.id,
        name: d.name.clone(),
        description: d.description.clone(),
        opposite: d.opposite.clone(),
    }).collect())
}

/// Get all minds (lightweight - no embeddings for faster loading)
#[tauri::command]
pub fn genius_get_minds(state: tauri::State<GeniusState>) -> Result<Vec<MindInfo>, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;
    Ok(matrix.minds.iter().map(|m| MindInfo {
        id: m.id,
        slug: m.slug.clone(),
        name: m.name.clone(),
        era: m.era.clone(),
        domain: m.domain.clone(),
    }).collect())
}

/// Get the full matrix as a 2D array (minds × dimensions)
#[tauri::command]
pub fn genius_get_matrix(state: tauri::State<GeniusState>) -> Result<Vec<Vec<f32>>, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;
    Ok(matrix.as_matrix())
}

/// Query the matrix with dimension weights
#[tauri::command]
pub fn genius_query(
    state: tauri::State<GeniusState>,
    weights: HashMap<String, f32>,
    top_k: Option<usize>,
) -> Result<Vec<MindQueryResult>, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;
    let results = matrix.query_by_names(&weights, top_k.unwrap_or(5));

    Ok(results.into_iter().map(|(_, similarity, mind)| MindQueryResult {
        id: mind.id,
        slug: mind.slug.clone(),
        name: mind.name.clone(),
        era: mind.era.clone(),
        domain: mind.domain.clone(),
        similarity,
        embedding: mind.embedding.clone(),
    }).collect())
}

/// Query with a raw vector (for visualization interactions)
#[tauri::command]
pub fn genius_query_vector(
    state: tauri::State<GeniusState>,
    query: Vec<f32>,
    top_k: Option<usize>,
) -> Result<Vec<MindQueryResult>, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;
    let results = matrix.query(&query, top_k.unwrap_or(5));

    Ok(results.into_iter().map(|(_, similarity, mind)| MindQueryResult {
        id: mind.id,
        slug: mind.slug.clone(),
        name: mind.name.clone(),
        era: mind.era.clone(),
        domain: mind.domain.clone(),
        similarity,
        embedding: mind.embedding.clone(),
    }).collect())
}

/// Get a specific mind by slug
#[tauri::command]
pub fn genius_get_mind(
    state: tauri::State<GeniusState>,
    slug: String,
) -> Result<Option<MindQueryResult>, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;

    Ok(matrix.get_mind(&slug).map(|mind| MindQueryResult {
        id: mind.id,
        slug: mind.slug.clone(),
        name: mind.name.clone(),
        era: mind.era.clone(),
        domain: mind.domain.clone(),
        similarity: 1.0,
        embedding: mind.embedding.clone(),
    }))
}

/// Update a mind's embedding (for calibration)
#[tauri::command]
pub fn genius_update_mind(
    state: tauri::State<GeniusState>,
    slug: String,
    embedding: Vec<f32>,
) -> Result<(), String> {
    let mut matrix = state.matrix.lock().map_err(|e| e.to_string())?;

    if embedding.len() != NUM_DIMENSIONS {
        return Err(format!("Embedding must have {} dimensions", NUM_DIMENSIONS));
    }

    if let Some(mind) = matrix.minds.iter_mut().find(|m| m.slug == slug) {
        mind.embedding = embedding;
        matrix.version += 1;
        matrix.notes.push(format!("Updated embedding for {}", slug));
        Ok(())
    } else {
        Err(format!("Mind not found: {}", slug))
    }
}

/// Update a dimension's description (for calibration)
#[tauri::command]
pub fn genius_update_dimension(
    state: tauri::State<GeniusState>,
    id: usize,
    name: Option<String>,
    description: Option<String>,
    opposite: Option<String>,
) -> Result<(), String> {
    let mut matrix = state.matrix.lock().map_err(|e| e.to_string())?;

    if let Some(dim) = matrix.dimensions.get_mut(id) {
        if let Some(n) = name {
            dim.name = n;
        }
        if let Some(d) = description {
            dim.description = d;
        }
        dim.opposite = opposite;
        matrix.version += 1;
        matrix.notes.push(format!("Updated dimension {}", id));
        Ok(())
    } else {
        Err(format!("Dimension not found: {}", id))
    }
}

/// Export matrix for visualization (transposed format for different views)
#[tauri::command]
pub fn genius_get_matrix_transposed(state: tauri::State<GeniusState>) -> Result<Vec<Vec<f32>>, String> {
    let matrix = state.matrix.lock().map_err(|e| e.to_string())?;
    let base = matrix.as_matrix();

    // Transpose: dimensions × minds
    let mut transposed = vec![vec![0.0f32; matrix.minds.len()]; matrix.dimensions.len()];
    for (i, row) in base.iter().enumerate() {
        for (j, val) in row.iter().enumerate() {
            transposed[j][i] = *val;
        }
    }

    Ok(transposed)
}

/// Response for mind categories with assignments and sub-specialties
#[derive(Debug, Serialize)]
pub struct CategoriesResponse {
    pub categories: Vec<MindCategory>,
    pub assignments: HashMap<String, String>,
    pub specialties: Vec<MindSubSpecialty>,
    pub scores: Vec<MindSpecialtyScore>,
}

/// Get mind categories, assignments, sub-specialties and scores from the database
#[tauri::command]
pub fn genius_get_categories(app_state: tauri::State<AppState>) -> Result<CategoriesResponse, String> {
    let db = app_state.db.lock().map_err(|e| e.to_string())?;
    let categories = db.get_mind_categories().map_err(|e| e.to_string())?;
    let assignments = db.get_mind_category_map().map_err(|e| e.to_string())?;
    let specialties = db.get_all_sub_specialties().map_err(|e| e.to_string())?;
    let scores = db.get_all_specialty_scores().map_err(|e| e.to_string())?;
    Ok(CategoriesResponse { categories, assignments, specialties, scores })
}

/// Get the emergent identity state for Strange Loops visualization
#[tauri::command]
pub fn genius_get_emergent_state(app_state: tauri::State<AppState>) -> Result<EmergentState, String> {
    let db = app_state.db.lock().map_err(|e| e.to_string())?;
    db.get_emergent_state().map_err(|e| e.to_string())
}
