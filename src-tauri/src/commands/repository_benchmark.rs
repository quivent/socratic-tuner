//! Repository Benchmarking Commands
//!
//! Tauri commands for repository portfolio analysis and benchmarking.

use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

use crate::repository_benchmark::{
    BuildComplexity, BuildMetrics, CodeShape, DimensionScore, DocumentationMetrics,
    EvaluationStatus, ForesightIndicator, GitHealthMetrics, InnovationBenchmark,
    LanguageStats, LocMetrics, OrganizationMetrics, PortfolioOverview,
    PortfolioPositionBenchmark, RepoStatus, RepositoryBenchmark,
    RepositoryBenchmarkWeights, SimilarRepo, SimilarityComponents,
    TechnicalHealthBenchmark, TestMetrics, TimelinePhase,
};

/// State for repository benchmarking
pub struct RepositoryBenchmarkState {
    pub benchmarks: Mutex<HashMap<String, RepositoryBenchmark>>,
    pub weights: Mutex<RepositoryBenchmarkWeights>,
    pub portfolio_overview: Mutex<Option<PortfolioOverview>>,
}

impl RepositoryBenchmarkState {
    pub fn new() -> Self {
        Self {
            benchmarks: Mutex::new(HashMap::new()),
            weights: Mutex::new(RepositoryBenchmarkWeights::default()),
            portfolio_overview: Mutex::new(None),
        }
    }
}

impl Default for RepositoryBenchmarkState {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// BENCHMARK CRUD
// =============================================================================

/// Create a new repository benchmark
#[tauri::command]
pub fn repo_benchmark_create(
    name: String,
    path: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let benchmark = RepositoryBenchmark::new(&name, &path);
    let id = benchmark.id.clone();
    benchmarks.insert(id.clone(), benchmark.clone());

    log::info!("Created repository benchmark: {} ({})", name, id);
    Ok(benchmark)
}

/// Get a repository benchmark by ID
#[tauri::command]
pub fn repo_benchmark_get(
    id: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    benchmarks
        .get(&id)
        .cloned()
        .ok_or_else(|| format!("Benchmark not found: {}", id))
}

/// List all repository benchmarks
#[tauri::command]
pub fn repo_benchmark_list(
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<Vec<RepositoryBenchmark>, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let mut list: Vec<_> = benchmarks.values().cloned().collect();
    list.sort_by(|a, b| b.grade.score.partial_cmp(&a.grade.score).unwrap());
    Ok(list)
}

/// Delete a repository benchmark
#[tauri::command]
pub fn repo_benchmark_delete(
    id: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<bool, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    Ok(benchmarks.remove(&id).is_some())
}

/// Clear all repository benchmarks
#[tauri::command]
pub fn repo_benchmark_clear(
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<u32, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let count = benchmarks.len() as u32;
    benchmarks.clear();

    let mut overview = state.portfolio_overview.lock().map_err(|e| e.to_string())?;
    *overview = None;

    Ok(count)
}

// =============================================================================
// TECHNICAL METRICS UPDATE
// =============================================================================

/// Update LoC metrics for a repository benchmark
#[tauri::command]
pub fn repo_benchmark_update_loc(
    id: String,
    total_loc: u64,
    total_files: u32,
    primary_language: String,
    distribution: HashMap<String, LanguageStats>,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.technical.loc = LocMetrics {
        total_loc,
        total_files,
        primary_language,
        distribution,
    };
    benchmark.technical.calculate_aggregate();
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Update documentation metrics
#[tauri::command]
pub fn repo_benchmark_update_docs(
    id: String,
    score: f32,
    has_readme: bool,
    readme_size: u64,
    has_claude_md: bool,
    has_docs_dir: bool,
    doc_file_count: u32,
    has_license: bool,
    docstring_ratio: f32,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.technical.documentation = DocumentationMetrics {
        score,
        has_readme,
        readme_size,
        has_claude_md,
        has_docs_dir,
        doc_file_count,
        has_license,
        docstring_ratio,
    };
    benchmark.technical.calculate_aggregate();
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Update organization metrics
#[tauri::command]
pub fn repo_benchmark_update_organization(
    id: String,
    max_depth: u32,
    dir_count: u32,
    file_count: u32,
    top_level_dirs: Vec<String>,
    organization_score: f32,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.technical.organization = OrganizationMetrics {
        max_depth,
        dir_count,
        file_count,
        top_level_dirs,
        organization_score,
    };
    benchmark.technical.calculate_aggregate();
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Update git health metrics
#[tauri::command]
pub fn repo_benchmark_update_git(
    id: String,
    is_git: bool,
    commits: u32,
    first_commit: Option<String>,
    last_commit: Option<String>,
    age_days: u32,
    contributors: u32,
    health_score: f32,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.technical.git_health = GitHealthMetrics {
        is_git,
        commits,
        first_commit,
        last_commit,
        age_days,
        contributors,
        health_score,
    };
    benchmark.technical.calculate_aggregate();
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Update test metrics
#[tauri::command]
pub fn repo_benchmark_update_tests(
    id: String,
    test_dirs: Vec<String>,
    test_file_count: u32,
    test_score: f32,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.technical.tests = TestMetrics {
        test_dirs,
        test_file_count,
        test_score,
    };
    benchmark.technical.calculate_aggregate();
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Update build metrics
#[tauri::command]
pub fn repo_benchmark_update_build(
    id: String,
    build_systems: Vec<String>,
    complexity: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    let complexity = match complexity.to_lowercase().as_str() {
        "none" => BuildComplexity::None,
        "simple" => BuildComplexity::Simple,
        "standard" => BuildComplexity::Standard,
        "complex" => BuildComplexity::Complex,
        "monorepo" => BuildComplexity::Monorepo,
        _ => BuildComplexity::None,
    };

    benchmark.technical.build = BuildMetrics {
        build_systems,
        complexity,
    };
    benchmark.technical.calculate_aggregate();
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Set code shape and frameworks
#[tauri::command]
pub fn repo_benchmark_set_code_shape(
    id: String,
    code_shape: String,
    frameworks: Vec<String>,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.technical.code_shape = match code_shape.to_lowercase().as_str() {
        "cli" => CodeShape::CLI,
        "library" => CodeShape::Library,
        "desktop app" | "desktopapp" => CodeShape::DesktopApp,
        "web app" | "webapp" => CodeShape::WebApp,
        "monorepo" => CodeShape::Monorepo,
        "scripts" => CodeShape::Scripts,
        "data/config" | "dataconfig" => CodeShape::DataConfig,
        "large system" | "largesystem" => CodeShape::LargeSystem,
        "application" => CodeShape::Application,
        "module" => CodeShape::Module,
        _ => CodeShape::Unknown,
    };
    benchmark.technical.frameworks = frameworks;
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

// =============================================================================
// INNOVATION METRICS UPDATE
// =============================================================================

/// Update innovation dimension scores
#[tauri::command]
pub fn repo_benchmark_update_innovation(
    id: String,
    foresight: Option<f32>,
    innovation: Option<f32>,
    ai_depth: Option<f32>,
    paradigm_contribution: Option<f32>,
    learning_velocity: Option<f32>,
    conceptual_substance: Option<f32>,
    architectural_vision: Option<f32>,
    tool_creation: Option<f32>,
    trajectory_signal: Option<f32>,
    cross_domain: Option<f32>,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    if let Some(v) = foresight {
        benchmark.innovation.foresight.score = Some(v.min(15.0));
    }
    if let Some(v) = innovation {
        benchmark.innovation.innovation.score = Some(v.min(15.0));
    }
    if let Some(v) = ai_depth {
        benchmark.innovation.ai_depth.score = Some(v.min(15.0));
    }
    if let Some(v) = paradigm_contribution {
        benchmark.innovation.paradigm_contribution.score = Some(v.min(15.0));
    }
    if let Some(v) = learning_velocity {
        benchmark.innovation.learning_velocity.score = Some(v.min(10.0));
    }
    if let Some(v) = conceptual_substance {
        benchmark.innovation.conceptual_substance.score = Some(v.min(10.0));
    }
    if let Some(v) = architectural_vision {
        benchmark.innovation.architectural_vision.score = Some(v.min(8.0));
    }
    if let Some(v) = tool_creation {
        benchmark.innovation.tool_creation.score = Some(v.min(6.0));
    }
    if let Some(v) = trajectory_signal {
        benchmark.innovation.trajectory_signal.score = Some(v.min(4.0));
    }
    if let Some(v) = cross_domain {
        benchmark.innovation.cross_domain.score = Some(v.min(2.0));
    }

    benchmark.innovation.calculate_total();
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Set innovation signals (automated preliminary assessment)
#[tauri::command]
pub fn repo_benchmark_set_innovation_signals(
    id: String,
    ai_level: u8,
    foresight_signal: String,
    innovation_signal: String,
    key_phrases: Vec<String>,
    foresight_indicators: Vec<ForesightIndicator>,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.innovation.ai_level = ai_level;
    benchmark.innovation.foresight.signal = foresight_signal;
    benchmark.innovation.innovation.signal = innovation_signal;
    benchmark.innovation.key_phrases = key_phrases;
    benchmark.innovation.foresight_indicators = foresight_indicators;
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

// =============================================================================
// PORTFOLIO POSITION UPDATE
// =============================================================================

/// Update portfolio position metrics
#[tauri::command]
pub fn repo_benchmark_update_portfolio(
    id: String,
    similar_repos: Vec<SimilarRepo>,
    cross_references: Vec<String>,
    embedding_score: f32,
    embedded_sources: Vec<String>,
    timeline_phase: String,
    months_from_start: f32,
    status: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    let timeline = match timeline_phase.to_lowercase().as_str() {
        "early" => TimelinePhase::Early,
        "developing" => TimelinePhase::Developing,
        "maturing" => TimelinePhase::Maturing,
        "current" => TimelinePhase::Current,
        _ => TimelinePhase::Current,
    };

    let repo_status = match status.to_lowercase().as_str() {
        "active" => RepoStatus::Active,
        "stable" => RepoStatus::Stable,
        "complete" => RepoStatus::Complete,
        "inactive" => RepoStatus::Inactive,
        "possibly_abandoned" | "possiblyabandoned" => RepoStatus::PossiblyAbandoned,
        "abandoned" => RepoStatus::Abandoned,
        _ => RepoStatus::Active,
    };

    // Calculate uniqueness (inverse of max similarity)
    let max_similarity = similar_repos
        .iter()
        .map(|s| s.similarity)
        .fold(0.0f32, |a, b| a.max(b));
    let uniqueness = 1.0 - max_similarity;

    benchmark.portfolio = PortfolioPositionBenchmark {
        similar_repos,
        cross_references: cross_references.clone(),
        reference_count: cross_references.len() as u32,
        embedding_score,
        embedded_sources,
        timeline_phase: timeline,
        months_from_portfolio_start: months_from_start,
        status: repo_status,
        uniqueness_score: uniqueness,
    };
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

// =============================================================================
// FINALIZATION
// =============================================================================

/// Finalize benchmark and calculate grade
#[tauri::command]
pub fn repo_benchmark_finalize(
    id: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.calculate_grade();
    benchmark.evaluation_status = EvaluationStatus::Completed;

    log::info!(
        "Finalized repository benchmark: {} - Grade: {} ({:.1})",
        benchmark.name,
        benchmark.grade.grade.label(),
        benchmark.grade.score
    );

    Ok(benchmark.clone())
}

/// Set evaluation status and notes
#[tauri::command]
pub fn repo_benchmark_set_evaluation(
    id: String,
    status: String,
    notes: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmark, String> {
    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get_mut(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    benchmark.evaluation_status = match status.to_lowercase().as_str() {
        "pending" => EvaluationStatus::Pending,
        "in_progress" | "inprogress" => EvaluationStatus::InProgress,
        "completed" => EvaluationStatus::Completed,
        "needs_review" | "needsreview" => EvaluationStatus::NeedsReview,
        _ => EvaluationStatus::Pending,
    };
    benchmark.evaluator_notes = notes;
    benchmark.updated_at = chrono::Utc::now().to_rfc3339();

    Ok(benchmark.clone())
}

/// Get action items for a benchmark
#[tauri::command]
pub fn repo_benchmark_get_actions(
    id: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<Vec<String>, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let benchmark = benchmarks
        .get(&id)
        .ok_or_else(|| format!("Benchmark not found: {}", id))?;

    Ok(benchmark.get_action_items())
}

// =============================================================================
// PORTFOLIO OVERVIEW
// =============================================================================

/// Calculate portfolio overview from all benchmarks
#[tauri::command]
pub fn repo_benchmark_portfolio_overview(
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<PortfolioOverview, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let mut overview_lock = state.portfolio_overview.lock().map_err(|e| e.to_string())?;

    let benchmark_list: Vec<_> = benchmarks.values().cloned().collect();
    let overview = PortfolioOverview::from_benchmarks(&benchmark_list);

    *overview_lock = Some(overview.clone());
    Ok(overview)
}

/// Get cached portfolio overview
#[tauri::command]
pub fn repo_benchmark_get_overview(
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<Option<PortfolioOverview>, String> {
    let overview = state.portfolio_overview.lock().map_err(|e| e.to_string())?;
    Ok(overview.clone())
}

// =============================================================================
// WEIGHTS CONFIGURATION
// =============================================================================

/// Get current benchmark weights
#[tauri::command]
pub fn repo_benchmark_get_weights(
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmarkWeights, String> {
    let weights = state.weights.lock().map_err(|e| e.to_string())?;
    Ok(weights.clone())
}

/// Set benchmark weights
#[tauri::command]
pub fn repo_benchmark_set_weights(
    weights: RepositoryBenchmarkWeights,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<RepositoryBenchmarkWeights, String> {
    weights.validate()?;

    let mut w = state.weights.lock().map_err(|e| e.to_string())?;
    *w = weights.clone();

    log::info!("Updated repository benchmark weights");
    Ok(weights)
}

// =============================================================================
// IMPORT/EXPORT
// =============================================================================

/// Export all benchmarks as JSON
#[tauri::command]
pub fn repo_benchmark_export(
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<String, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;
    let weights = state.weights.lock().map_err(|e| e.to_string())?;
    let overview = state.portfolio_overview.lock().map_err(|e| e.to_string())?;

    let export_data = serde_json::json!({
        "benchmarks": benchmarks.clone(),
        "weights": weights.clone(),
        "overview": overview.clone(),
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "version": "1.0"
    });

    serde_json::to_string_pretty(&export_data).map_err(|e| e.to_string())
}

/// Import benchmarks from JSON
#[tauri::command]
pub fn repo_benchmark_import(
    json_data: String,
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<u32, String> {
    let import: serde_json::Value =
        serde_json::from_str(&json_data).map_err(|e| e.to_string())?;

    let mut benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let imported_benchmarks: HashMap<String, RepositoryBenchmark> = import
        .get("benchmarks")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();

    let count = imported_benchmarks.len() as u32;

    for (id, benchmark) in imported_benchmarks {
        benchmarks.insert(id, benchmark);
    }

    // Import weights if present
    if let Some(weights_val) = import.get("weights") {
        if let Ok(weights) = serde_json::from_value::<RepositoryBenchmarkWeights>(weights_val.clone()) {
            if weights.validate().is_ok() {
                let mut w = state.weights.lock().map_err(|e| e.to_string())?;
                *w = weights;
            }
        }
    }

    log::info!("Imported {} repository benchmarks", count);
    Ok(count)
}

/// Get statistics summary
#[tauri::command]
pub fn repo_benchmark_stats(
    state: State<'_, RepositoryBenchmarkState>,
) -> Result<serde_json::Value, String> {
    let benchmarks = state.benchmarks.lock().map_err(|e| e.to_string())?;

    let total = benchmarks.len();
    let completed = benchmarks
        .values()
        .filter(|b| b.evaluation_status == EvaluationStatus::Completed)
        .count();
    let pending = benchmarks
        .values()
        .filter(|b| b.evaluation_status == EvaluationStatus::Pending)
        .count();

    let avg_score = if total > 0 {
        benchmarks.values().map(|b| b.grade.score).sum::<f32>() / total as f32
    } else {
        0.0
    };

    let avg_technical = if total > 0 {
        benchmarks
            .values()
            .map(|b| b.technical.aggregate_score)
            .sum::<f32>()
            / total as f32
    } else {
        0.0
    };

    let avg_innovation = if total > 0 {
        benchmarks
            .values()
            .map(|b| b.innovation.total_score)
            .sum::<f32>()
            / total as f32
    } else {
        0.0
    };

    Ok(serde_json::json!({
        "total_benchmarks": total,
        "completed": completed,
        "pending": pending,
        "in_progress": total - completed - pending,
        "average_score": avg_score,
        "average_technical_score": avg_technical,
        "average_innovation_score": avg_innovation
    }))
}
