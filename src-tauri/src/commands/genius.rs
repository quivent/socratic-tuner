//! Tauri commands for the Genius Matrix

use crate::db::{CrossEvaluation, FrontierZone, MindCategory, MindSubSpecialty, MindSpecialtyScore, SpecialtyVariance, EmergentState};
use crate::genius_matrix::{GeniusMatrix, NUM_DIMENSIONS};
use serde::Serialize;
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

// ============================================================================
// Epistemological Tensions: Cross-evaluation and frontier detection
// ============================================================================

/// Get all specialty variances (epistemological tensions).
/// Returns specialties ordered by variance descending — highest disagreement first.
#[tauri::command]
pub fn get_tensions(app_state: tauri::State<AppState>) -> Result<Vec<SpecialtyVariance>, String> {
    let db = app_state.db.lock().map_err(|e| e.to_string())?;
    db.get_specialty_variances().map_err(|e| e.to_string())
}

/// Get frontier zones: specialties where minds disagree most.
/// Each zone includes the top evaluators who deviate furthest from the mean.
/// `min_variance` defaults to 0.05 if not provided.
#[tauri::command]
pub fn get_frontier_zones(
    app_state: tauri::State<AppState>,
    min_variance: Option<f64>,
) -> Result<Vec<FrontierZone>, String> {
    let db = app_state.db.lock().map_err(|e| e.to_string())?;
    let threshold = min_variance.unwrap_or(0.05);
    db.get_frontier_zones(threshold).map_err(|e| e.to_string())
}

/// Seed cross-evaluations from the Genius Matrix.
///
/// For each pair of minds, computes cosine similarity of their 64-dimensional
/// embeddings. Each mind "evaluates" every other mind on each sub-specialty
/// by scaling the cosine similarity with the evaluator's own specialty score.
///
/// The intuition: a mind with high expertise in a specialty (e.g., Feynman on
/// quantum formalism) will give a score to another mind that reflects how
/// similar that other mind's overall profile is, weighted by the evaluator's
/// confidence in that domain.
///
/// After seeding, recomputes all specialty variances.
#[tauri::command]
pub fn seed_cross_evaluations(
    app_state: tauri::State<AppState>,
    genius_state: tauri::State<GeniusState>,
) -> Result<SeedResult, String> {
    let db = app_state.db.lock().map_err(|e| e.to_string())?;
    let matrix = genius_state.matrix.lock().map_err(|e| e.to_string())?;

    // Get all sub-specialties from the database
    let specialties = db.get_all_sub_specialties().map_err(|e| e.to_string())?;
    let all_scores = db.get_all_specialty_scores().map_err(|e| e.to_string())?;

    // Build a lookup: (mind_slug, specialty_id) -> score
    let mut score_map: HashMap<(String, String), f64> = HashMap::new();
    for s in &all_scores {
        score_map.insert((s.mind_slug.clone(), s.specialty_id.clone()), s.score);
    }

    // Build slug -> embedding lookup from the genius matrix
    let mut embedding_map: HashMap<String, &Vec<f32>> = HashMap::new();
    for mind in &matrix.minds {
        embedding_map.insert(mind.slug.clone(), &mind.embedding);
    }

    // Get all mind slugs that have both embeddings and specialty scores
    let mind_slugs: Vec<String> = matrix.minds.iter().map(|m| m.slug.clone()).collect();

    let mut eval_count = 0u64;

    // For each specialty, for each pair of minds, compute cross-evaluation
    for specialty in &specialties {
        for evaluator_slug in &mind_slugs {
            // The evaluator's own score on this specialty determines confidence
            let evaluator_score = score_map
                .get(&(evaluator_slug.clone(), specialty.id.clone()))
                .copied()
                .unwrap_or(0.0);

            // Skip minds with negligible expertise in this specialty
            if evaluator_score < 0.1 {
                continue;
            }

            let evaluator_embedding = match embedding_map.get(evaluator_slug.as_str()) {
                Some(e) => *e,
                None => continue,
            };

            for evaluated_slug in &mind_slugs {
                if evaluator_slug == evaluated_slug {
                    continue;
                }

                let evaluated_embedding = match embedding_map.get(evaluated_slug.as_str()) {
                    Some(e) => *e,
                    None => continue,
                };

                // Cosine similarity between the two minds' embeddings
                let similarity = cosine_similarity(evaluator_embedding, evaluated_embedding);

                // The cross-evaluation score: how the evaluator rates the evaluated mind
                // on this specialty, based on embedding similarity scaled by the evaluator's
                // own expertise. This produces meaningful variance because minds with
                // different profiles will give different scores.
                let score = (similarity as f64) * evaluator_score;

                let eval = CrossEvaluation {
                    evaluator_slug: evaluator_slug.clone(),
                    evaluated_slug: evaluated_slug.clone(),
                    specialty_id: specialty.id.clone(),
                    score,
                    confidence: evaluator_score, // Higher expertise = higher confidence
                };

                db.upsert_cross_evaluation(&eval).map_err(|e| e.to_string())?;
                eval_count += 1;
            }
        }
    }

    // Recompute all specialty variances from the fresh cross-evaluations
    db.recompute_specialty_variances().map_err(|e| e.to_string())?;

    let variances = db.get_specialty_variances().map_err(|e| e.to_string())?;
    let frontier_count = variances.iter().filter(|v| v.variance >= 0.05).count();

    Ok(SeedResult {
        evaluations_created: eval_count,
        specialties_covered: specialties.len(),
        frontier_zones: frontier_count,
    })
}

/// Result of seeding cross-evaluations
#[derive(Debug, Serialize)]
pub struct SeedResult {
    pub evaluations_created: u64,
    pub specialties_covered: usize,
    pub frontier_zones: usize,
}

/// Cosine similarity between two vectors
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a < 1e-8 || norm_b < 1e-8 {
        return 0.0;
    }

    (dot / (norm_a * norm_b)).clamp(-1.0, 1.0)
}
