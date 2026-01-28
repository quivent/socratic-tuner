//! Repository Benchmarking System
//!
//! Sophisticated statistical validation for repository portfolios.
//! Combines technical health metrics with innovation scoring.
//!
//! Based on portfolio-analysis framework:
//! - Technical: 12-metric analysis (LoC, docs, tests, organization)
//! - Innovation: 10-dimension scoring (foresight, AI depth, paradigm)
//! - Portfolio: Similarity, cross-references, trajectory

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// =============================================================================
// TECHNICAL HEALTH METRICS
// =============================================================================

/// Lines of code breakdown by language
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocMetrics {
    pub total_loc: u64,
    pub total_files: u32,
    pub primary_language: String,
    pub distribution: HashMap<String, LanguageStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LanguageStats {
    pub loc: u64,
    pub files: u32,
    pub pct: f32,
}

/// Documentation quality assessment (0-100)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentationMetrics {
    pub score: f32,
    pub has_readme: bool,
    pub readme_size: u64,
    pub has_claude_md: bool,
    pub has_docs_dir: bool,
    pub doc_file_count: u32,
    pub has_license: bool,
    pub docstring_ratio: f32,
}

/// Repository organizational structure
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrganizationMetrics {
    pub max_depth: u32,
    pub dir_count: u32,
    pub file_count: u32,
    pub top_level_dirs: Vec<String>,
    pub organization_score: f32,
}

/// Git repository health
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitHealthMetrics {
    pub is_git: bool,
    pub commits: u32,
    pub first_commit: Option<String>,
    pub last_commit: Option<String>,
    pub age_days: u32,
    pub contributors: u32,
    pub health_score: f32,
}

/// Test presence and quality
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TestMetrics {
    pub test_dirs: Vec<String>,
    pub test_file_count: u32,
    pub test_score: f32,
}

/// Build system complexity
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BuildMetrics {
    pub build_systems: Vec<String>,
    pub complexity: BuildComplexity,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum BuildComplexity {
    #[default]
    None,
    Simple,
    Standard,
    Complex,
    Monorepo,
}

/// Aggregated technical health benchmark
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TechnicalHealthBenchmark {
    pub loc: LocMetrics,
    pub documentation: DocumentationMetrics,
    pub organization: OrganizationMetrics,
    pub git_health: GitHealthMetrics,
    pub tests: TestMetrics,
    pub build: BuildMetrics,
    pub code_shape: CodeShape,
    pub frameworks: Vec<String>,
    /// Weighted technical health score (0-100)
    pub aggregate_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum CodeShape {
    #[default]
    Unknown,
    CLI,
    Library,
    DesktopApp,
    WebApp,
    Monorepo,
    Scripts,
    DataConfig,
    LargeSystem,
    Application,
    Module,
}

impl TechnicalHealthBenchmark {
    /// Calculate aggregate technical health score with weights
    pub fn calculate_aggregate(&mut self) {
        // Weights: docs 25%, org 20%, git 25%, tests 20%, build 10%
        let doc_contrib = self.documentation.score * 0.25;
        let org_contrib = self.organization.organization_score * 0.20;
        let git_contrib = self.git_health.health_score * 0.25;
        let test_contrib = self.tests.test_score * 0.20;

        let build_score = match self.build.complexity {
            BuildComplexity::None => 30.0,
            BuildComplexity::Simple => 60.0,
            BuildComplexity::Standard => 80.0,
            BuildComplexity::Complex => 70.0,
            BuildComplexity::Monorepo => 90.0,
        };
        let build_contrib = build_score * 0.10;

        self.aggregate_score = doc_contrib + org_contrib + git_contrib + test_contrib + build_contrib;
    }
}

// =============================================================================
// INNOVATION METRICS (10-Dimension Framework)
// =============================================================================

/// 10-dimension innovation scoring
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InnovationBenchmark {
    /// Foresight (0-15): Built before mainstream adoption
    pub foresight: DimensionScore,
    /// Innovation (0-15): Novel approach vs standard implementation
    pub innovation: DimensionScore,
    /// AI Depth (0-15): 1=API consumer → 5=Paradigm inventor
    pub ai_depth: DimensionScore,
    /// Paradigm Contribution (0-15): Advancing or defining the field
    pub paradigm_contribution: DimensionScore,
    /// Learning Velocity (0-10): Sophistication relative to timeline
    pub learning_velocity: DimensionScore,
    /// Conceptual Substance (0-10): Ideas > implementation
    pub conceptual_substance: DimensionScore,
    /// Architectural Vision (0-8): System design thinking
    pub architectural_vision: DimensionScore,
    /// Tool/Framework Creation (0-6): Enables others to build
    pub tool_creation: DimensionScore,
    /// Trajectory Signal (0-4): Future direction indicator
    pub trajectory_signal: DimensionScore,
    /// Cross-Domain Synthesis (0-2): Connects AI to other fields
    pub cross_domain: DimensionScore,
    /// Total innovation score (0-100)
    pub total_score: f32,
    /// Foresight indicators with months ahead
    pub foresight_indicators: Vec<ForesightIndicator>,
    /// AI sophistication level (0-5)
    pub ai_level: u8,
    /// Detected innovation keywords
    pub key_phrases: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DimensionScore {
    pub score: Option<f32>,
    pub max: f32,
    pub notes: String,
    /// Automated preliminary signal (low/moderate/high)
    pub signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForesightIndicator {
    pub trend: String,
    pub months_ahead: Option<f32>,
    pub keyword: String,
}

impl InnovationBenchmark {
    /// Calculate total from dimension scores
    pub fn calculate_total(&mut self) {
        let dimensions = [
            &self.foresight,
            &self.innovation,
            &self.ai_depth,
            &self.paradigm_contribution,
            &self.learning_velocity,
            &self.conceptual_substance,
            &self.architectural_vision,
            &self.tool_creation,
            &self.trajectory_signal,
            &self.cross_domain,
        ];

        self.total_score = dimensions
            .iter()
            .filter_map(|d| d.score)
            .sum();
    }

    /// Get innovation grade based on score
    pub fn grade(&self) -> InnovationGrade {
        match self.total_score {
            x if x >= 80.0 => InnovationGrade::Paradigm,
            x if x >= 60.0 => InnovationGrade::Groundbreaking,
            x if x >= 45.0 => InnovationGrade::Innovative,
            x if x >= 30.0 => InnovationGrade::Advanced,
            x if x >= 15.0 => InnovationGrade::Standard,
            _ => InnovationGrade::Basic,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InnovationGrade {
    Paradigm,      // 80-100: Defining new fields
    Groundbreaking, // 60-79: Significantly advancing state of art
    Innovative,    // 45-59: Novel approaches
    Advanced,      // 30-44: Above average sophistication
    Standard,      // 15-29: Typical quality work
    Basic,         // 0-14: Simple implementations
}

impl InnovationGrade {
    pub fn color(&self) -> &'static str {
        match self {
            Self::Paradigm => "#FFD700",      // Gold
            Self::Groundbreaking => "#00FF00", // Green
            Self::Innovative => "#00CED1",    // Cyan
            Self::Advanced => "#4169E1",      // Blue
            Self::Standard => "#808080",      // Gray
            Self::Basic => "#696969",         // Dim gray
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Paradigm => "PARADIGM",
            Self::Groundbreaking => "GROUNDBREAKING",
            Self::Innovative => "INNOVATIVE",
            Self::Advanced => "ADVANCED",
            Self::Standard => "STANDARD",
            Self::Basic => "BASIC",
        }
    }
}

// =============================================================================
// PORTFOLIO POSITION METRICS
// =============================================================================

/// Repository's position within the portfolio
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PortfolioPositionBenchmark {
    /// Similar repositories (name, origin, structure)
    pub similar_repos: Vec<SimilarRepo>,
    /// Cross-references to other portfolio repos
    pub cross_references: Vec<String>,
    /// Reference count
    pub reference_count: u32,
    /// Embedded/vendored code indicators
    pub embedding_score: f32,
    pub embedded_sources: Vec<String>,
    /// Timeline position in portfolio
    pub timeline_phase: TimelinePhase,
    pub months_from_portfolio_start: f32,
    /// Repository status
    pub status: RepoStatus,
    /// Uniqueness score (inverse of similarity)
    pub uniqueness_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarRepo {
    pub name: String,
    pub similarity: f32,
    pub components: SimilarityComponents,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SimilarityComponents {
    pub name: f32,
    pub origin: f32,
    pub extensions: f32,
    pub structure: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum TimelinePhase {
    Early,      // 0-2 months: Foundation building
    Developing, // 2-5 months: Rapid expansion
    Maturing,   // 5-8 months: Sophistication increase
    #[default]
    Current,    // 8+ months: Cutting edge work
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum RepoStatus {
    #[default]
    Active,
    Stable,
    Complete,
    Inactive,
    PossiblyAbandoned,
    Abandoned,
}

impl RepoStatus {
    pub fn penalize_inactivity(&self) -> bool {
        matches!(self, Self::Inactive | Self::PossiblyAbandoned | Self::Abandoned)
    }
}

// =============================================================================
// STATISTICAL VALIDATION (from sophisticated benchmarking)
// =============================================================================

/// Statistical validation for benchmark results
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepositoryStatisticalValidation {
    /// Sample size for metrics
    pub sample_size: u32,
    /// Confidence interval (95%)
    pub confidence_interval: (f32, f32),
    /// Coefficient of variation
    pub cv: f32,
    /// Standard deviation of scores
    pub std_dev: f32,
    /// Score consistency across dimensions
    pub consistency_score: f32,
    /// Whether results are statistically significant
    pub significant: bool,
}

/// Uncertainty tracking for repository assessment
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepositoryUncertaintyTracking {
    /// Accumulated uncertainty (0-100%)
    pub accumulated: f32,
    /// Uncertainty factors
    pub factors: Vec<UncertaintyFactor>,
    /// Should block high-stakes decisions?
    pub should_block: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UncertaintyFactor {
    pub source: String,
    pub contribution: f32,
    pub description: String,
}

impl RepositoryUncertaintyTracking {
    pub fn add_factor(&mut self, source: &str, contribution: f32, description: &str) {
        self.factors.push(UncertaintyFactor {
            source: source.to_string(),
            contribution,
            description: description.to_string(),
        });
        self.accumulated += contribution;
        self.should_block = self.accumulated > 25.0; // Block at 25% uncertainty
    }

    /// Check if metrics are missing
    pub fn check_missing_metrics(
        &mut self,
        is_git: bool,
        doc_score: f32,
        ai_level: u8,
        similar_repos_empty: bool,
        cross_refs_empty: bool,
    ) {
        if !is_git {
            self.add_factor("no_git", 10.0, "No git history available");
        }
        if doc_score < 20.0 {
            self.add_factor("poor_docs", 5.0, "Documentation insufficient for assessment");
        }
        if ai_level == 0 {
            self.add_factor("no_ai_signal", 5.0, "No AI-related indicators detected");
        }
        if similar_repos_empty && cross_refs_empty {
            self.add_factor("isolated", 3.0, "No portfolio connections detected");
        }
    }
}

// =============================================================================
// COMPLETE REPOSITORY BENCHMARK
// =============================================================================

/// Complete repository benchmark with all metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryBenchmark {
    /// Repository identifier
    pub id: String,
    pub name: String,
    pub path: String,
    /// Technical health metrics
    pub technical: TechnicalHealthBenchmark,
    /// Innovation scoring
    pub innovation: InnovationBenchmark,
    /// Portfolio position
    pub portfolio: PortfolioPositionBenchmark,
    /// Statistical validation
    pub validation: RepositoryStatisticalValidation,
    /// Uncertainty tracking
    pub uncertainty: RepositoryUncertaintyTracking,
    /// Final grade
    pub grade: RepositoryGrade,
    /// Timestamp
    pub created_at: String,
    pub updated_at: String,
    /// Human evaluation status
    pub evaluation_status: EvaluationStatus,
    pub evaluator_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum EvaluationStatus {
    #[default]
    Pending,
    InProgress,
    Completed,
    NeedsReview,
}

impl Default for RepositoryBenchmark {
    fn default() -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id: String::new(),
            name: String::new(),
            path: String::new(),
            technical: TechnicalHealthBenchmark::default(),
            innovation: InnovationBenchmark::default(),
            portfolio: PortfolioPositionBenchmark::default(),
            validation: RepositoryStatisticalValidation::default(),
            uncertainty: RepositoryUncertaintyTracking::default(),
            grade: RepositoryGrade::default(),
            created_at: now.clone(),
            updated_at: now,
            evaluation_status: EvaluationStatus::Pending,
            evaluator_notes: String::new(),
        }
    }
}

impl RepositoryBenchmark {
    pub fn new(name: &str, path: &str) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        Self {
            id,
            name: name.to_string(),
            path: path.to_string(),
            ..Default::default()
        }
    }

    /// Calculate final grade from all metrics
    pub fn calculate_grade(&mut self) {
        self.technical.calculate_aggregate();
        self.innovation.calculate_total();
        self.uncertainty.check_missing_metrics(
            self.technical.git_health.is_git,
            self.technical.documentation.score,
            self.innovation.ai_level,
            self.portfolio.similar_repos.is_empty(),
            self.portfolio.cross_references.is_empty(),
        );

        // Combined score: 40% technical, 50% innovation, 10% portfolio position
        let tech_contrib = self.technical.aggregate_score * 0.40;
        let innov_contrib = self.innovation.total_score * 0.50;
        let portfolio_contrib = self.portfolio.uniqueness_score * 10.0 * 0.10;

        let combined = tech_contrib + innov_contrib + portfolio_contrib;

        // Apply uncertainty penalty
        let uncertainty_factor = 1.0 - (self.uncertainty.accumulated / 200.0);
        let final_score = combined * uncertainty_factor;

        self.grade = RepositoryGrade::from_score(final_score);
        self.grade.score = final_score;
        self.grade.uncertainty = self.uncertainty.accumulated;
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }

    /// Get action items based on benchmark results
    pub fn get_action_items(&self) -> Vec<String> {
        let mut items = Vec::new();

        // Technical health actions
        if self.technical.documentation.score < 50.0 {
            items.push("Improve documentation (README, API docs, examples)".to_string());
        }
        if self.technical.tests.test_score < 30.0 {
            items.push("Add test coverage".to_string());
        }
        if !self.technical.git_health.is_git {
            items.push("Initialize git repository".to_string());
        }
        if self.technical.organization.organization_score < 40.0 {
            items.push("Restructure project organization".to_string());
        }

        // Innovation actions
        if self.innovation.ai_level < 3 {
            items.push("Consider deeper AI integration or novel approaches".to_string());
        }
        if self.innovation.foresight.signal == "low" {
            items.push("Document foresight value and timeline context".to_string());
        }

        // Portfolio actions
        if !self.portfolio.similar_repos.is_empty() {
            let most_similar = &self.portfolio.similar_repos[0];
            if most_similar.similarity > 0.7 {
                items.push(format!(
                    "Consider consolidating with {} ({}% similar)",
                    most_similar.name,
                    (most_similar.similarity * 100.0) as u32
                ));
            }
        }
        if self.portfolio.status.penalize_inactivity() {
            items.push("Update or archive inactive repository".to_string());
        }

        items
    }
}

// =============================================================================
// REPOSITORY GRADE
// =============================================================================

/// Final repository grade with decision guidance
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepositoryGrade {
    pub grade: GradeLevel,
    pub score: f32,
    pub uncertainty: f32,
    pub decision_guidance: String,
    pub portfolio_recommendation: PortfolioRecommendation,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum GradeLevel {
    APlus,  // 90-100: Flagship portfolio piece
    A,      // 80-89: Strong portfolio contribution
    B,      // 70-79: Solid work
    C,      // 60-69: Acceptable
    D,      // 50-59: Needs improvement
    #[default]
    F,      // <50: Major issues or incomplete
}

impl GradeLevel {
    pub fn color(&self) -> &'static str {
        match self {
            Self::APlus => "#FFD700",
            Self::A => "#00FF00",
            Self::B => "#00CED1",
            Self::C => "#FFA500",
            Self::D => "#FF6347",
            Self::F => "#FF0000",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::APlus => "A+",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::F => "F",
        }
    }
}

impl RepositoryGrade {
    pub fn from_score(score: f32) -> Self {
        let grade = match score {
            x if x >= 90.0 => GradeLevel::APlus,
            x if x >= 80.0 => GradeLevel::A,
            x if x >= 70.0 => GradeLevel::B,
            x if x >= 60.0 => GradeLevel::C,
            x if x >= 50.0 => GradeLevel::D,
            _ => GradeLevel::F,
        };

        let (decision_guidance, portfolio_recommendation) = match &grade {
            GradeLevel::APlus => (
                "Flagship portfolio piece. Feature prominently in presentations.".to_string(),
                PortfolioRecommendation::Feature,
            ),
            GradeLevel::A => (
                "Strong portfolio contribution. Include in portfolio highlights.".to_string(),
                PortfolioRecommendation::Include,
            ),
            GradeLevel::B => (
                "Solid work. Good supporting portfolio piece.".to_string(),
                PortfolioRecommendation::Include,
            ),
            GradeLevel::C => (
                "Acceptable but needs attention. Consider improvements.".to_string(),
                PortfolioRecommendation::Improve,
            ),
            GradeLevel::D => (
                "Needs significant improvement. Review for value.".to_string(),
                PortfolioRecommendation::Review,
            ),
            GradeLevel::F => (
                "Major issues. Consider archiving or major overhaul.".to_string(),
                PortfolioRecommendation::Archive,
            ),
        };

        Self {
            grade,
            score,
            uncertainty: 0.0,
            decision_guidance,
            portfolio_recommendation,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum PortfolioRecommendation {
    Feature,   // Highlight as flagship
    Include,   // Include in portfolio
    #[default]
    Improve,   // Include but improve
    Review,    // Needs human review
    Archive,   // Consider archiving
}

// =============================================================================
// PORTFOLIO OVERVIEW
// =============================================================================

/// Aggregated portfolio statistics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PortfolioOverview {
    pub total_repos: u32,
    pub total_loc: u64,
    pub grade_distribution: HashMap<String, u32>,
    pub language_distribution: HashMap<String, u64>,
    pub code_shape_distribution: HashMap<String, u32>,
    pub innovation_grade_distribution: HashMap<String, u32>,
    pub timeline_phase_distribution: HashMap<String, u32>,
    pub average_technical_score: f32,
    pub average_innovation_score: f32,
    pub average_overall_score: f32,
    pub high_similarity_pairs: Vec<SimilarityPair>,
    pub flagship_repos: Vec<String>,
    pub needs_attention: Vec<String>,
    pub portfolio_health_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarityPair {
    pub repo1: String,
    pub repo2: String,
    pub similarity: f32,
    pub recommendation: String,
}

impl PortfolioOverview {
    pub fn from_benchmarks(benchmarks: &[RepositoryBenchmark]) -> Self {
        let mut overview = Self {
            total_repos: benchmarks.len() as u32,
            ..Default::default()
        };

        let mut tech_scores = Vec::new();
        let mut innov_scores = Vec::new();
        let mut overall_scores = Vec::new();

        for b in benchmarks {
            // Aggregate LoC
            overview.total_loc += b.technical.loc.total_loc;

            // Grade distribution
            *overview.grade_distribution
                .entry(b.grade.grade.label().to_string())
                .or_insert(0) += 1;

            // Language distribution
            for (lang, stats) in &b.technical.loc.distribution {
                *overview.language_distribution
                    .entry(lang.clone())
                    .or_insert(0) += stats.loc;
            }

            // Code shape distribution
            let shape = format!("{:?}", b.technical.code_shape);
            *overview.code_shape_distribution
                .entry(shape)
                .or_insert(0) += 1;

            // Innovation grade distribution
            let innov_grade = b.innovation.grade().label().to_string();
            *overview.innovation_grade_distribution
                .entry(innov_grade)
                .or_insert(0) += 1;

            // Timeline phase distribution
            let phase = format!("{:?}", b.portfolio.timeline_phase);
            *overview.timeline_phase_distribution
                .entry(phase)
                .or_insert(0) += 1;

            // Scores
            tech_scores.push(b.technical.aggregate_score);
            innov_scores.push(b.innovation.total_score);
            overall_scores.push(b.grade.score);

            // Flagship repos
            if matches!(b.grade.grade, GradeLevel::APlus | GradeLevel::A) {
                overview.flagship_repos.push(b.name.clone());
            }

            // Needs attention
            if matches!(b.grade.grade, GradeLevel::D | GradeLevel::F) {
                overview.needs_attention.push(b.name.clone());
            }

            // Check for high similarity pairs
            for similar in &b.portfolio.similar_repos {
                if similar.similarity >= 0.6 {
                    overview.high_similarity_pairs.push(SimilarityPair {
                        repo1: b.name.clone(),
                        repo2: similar.name.clone(),
                        similarity: similar.similarity,
                        recommendation: if similar.similarity > 0.8 {
                            "Consider consolidating".to_string()
                        } else {
                            "Review for duplication".to_string()
                        },
                    });
                }
            }
        }

        // Calculate averages
        if !tech_scores.is_empty() {
            overview.average_technical_score =
                tech_scores.iter().sum::<f32>() / tech_scores.len() as f32;
            overview.average_innovation_score =
                innov_scores.iter().sum::<f32>() / innov_scores.len() as f32;
            overview.average_overall_score =
                overall_scores.iter().sum::<f32>() / overall_scores.len() as f32;
        }

        // Portfolio health score
        let flagship_ratio = overview.flagship_repos.len() as f32 / overview.total_repos as f32;
        let problem_ratio = overview.needs_attention.len() as f32 / overview.total_repos as f32;
        overview.portfolio_health_score =
            (overview.average_overall_score * 0.6) +
            (flagship_ratio * 100.0 * 0.3) -
            (problem_ratio * 50.0 * 0.1);

        // Deduplicate similarity pairs
        overview.high_similarity_pairs.sort_by(|a, b| {
            b.similarity.partial_cmp(&a.similarity).unwrap()
        });
        overview.high_similarity_pairs.dedup_by(|a, b| {
            (a.repo1 == b.repo1 && a.repo2 == b.repo2) ||
            (a.repo1 == b.repo2 && a.repo2 == b.repo1)
        });

        overview
    }
}

// =============================================================================
// WEIGHTS CONFIGURATION
// =============================================================================

/// Configurable weights for repository benchmarking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryBenchmarkWeights {
    // Technical weights (must sum to 1.0)
    pub tech_documentation: f32,
    pub tech_organization: f32,
    pub tech_git_health: f32,
    pub tech_tests: f32,
    pub tech_build: f32,

    // Overall weights (must sum to 1.0)
    pub overall_technical: f32,
    pub overall_innovation: f32,
    pub overall_portfolio: f32,

    // Similarity weights (must sum to 1.0)
    pub sim_name: f32,
    pub sim_origin: f32,
    pub sim_extensions: f32,
    pub sim_structure: f32,
}

impl Default for RepositoryBenchmarkWeights {
    fn default() -> Self {
        Self {
            // Technical weights
            tech_documentation: 0.25,
            tech_organization: 0.20,
            tech_git_health: 0.25,
            tech_tests: 0.20,
            tech_build: 0.10,

            // Overall weights
            overall_technical: 0.40,
            overall_innovation: 0.50,
            overall_portfolio: 0.10,

            // Similarity weights (from compute_matrix.py v3)
            sim_name: 0.15,
            sim_origin: 0.50,
            sim_extensions: 0.20,
            sim_structure: 0.15,
        }
    }
}

impl RepositoryBenchmarkWeights {
    pub fn validate(&self) -> Result<(), String> {
        let tech_sum = self.tech_documentation + self.tech_organization +
            self.tech_git_health + self.tech_tests + self.tech_build;
        if (tech_sum - 1.0).abs() > 0.001 {
            return Err(format!("Technical weights must sum to 1.0, got {}", tech_sum));
        }

        let overall_sum = self.overall_technical + self.overall_innovation + self.overall_portfolio;
        if (overall_sum - 1.0).abs() > 0.001 {
            return Err(format!("Overall weights must sum to 1.0, got {}", overall_sum));
        }

        let sim_sum = self.sim_name + self.sim_origin + self.sim_extensions + self.sim_structure;
        if (sim_sum - 1.0).abs() > 0.001 {
            return Err(format!("Similarity weights must sum to 1.0, got {}", sim_sum));
        }

        Ok(())
    }
}
