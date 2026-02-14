//! Training Loop - Connects signals to emergent model and collects training data
//!
//! This module bridges the gap between:
//! - KV cache signal extraction (signals.rs, generation.rs)
//! - Emergent identity model (TensorModel from emergent-mind crate)
//! - LoRA training via MLX
//!
//! The closed loop:
//!   prompt → steering → generation → DA extraction → emergent update → training data → LoRA
//!
//! ## Flow
//! 1. User runs discourse (send_prompt)
//! 2. KV cache signals extracted → DA signal computed
//! 3. DA signal converted to f32 feedback (0.0-1.0)
//! 4. model.process_turn(prompt, feedback) called on TensorModel
//! 5. Turn logged to TurnLog for persistence
//! 6. When enough turns accumulated, LoRA can be generated from steering vectors

use emergent_mind::{TensorModel, TensorSteering, TurnLog};
use crate::mlx::{SocraticTrainingRequest, TrainingTurn, TrainingConfig, SignalsJson, TrainingResult, ProjectionConfig};
use crate::python::AggregatedSignals;
use log::{info, debug, warn};
use rusqlite;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

/// DA Signal extracted from KV cache
/// Maps neurotransmitter-like signals to feedback components
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DaSignal {
    pub quality: f32,
    pub novelty: f32,
    pub coherence: f32,
}

impl DaSignal {
    pub fn new(quality: f32, novelty: f32, coherence: f32) -> Self {
        Self {
            quality: quality.clamp(0.0, 1.0),
            novelty: novelty.clamp(0.0, 1.0),
            coherence: coherence.clamp(0.0, 1.0),
        }
    }

    /// Aggregate to single feedback value for emergent model
    pub fn aggregate(&self) -> f32 {
        // Weighted: quality=0.5, novelty=0.25, coherence=0.25
        (self.quality * 0.5 + self.novelty * 0.25 + self.coherence * 0.25).clamp(0.0, 1.0)
    }
}

/// A discourse turn with its extracted signals - candidate for training
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingCandidate {
    /// The prompt that was sent
    pub prompt: String,
    /// The model's response
    pub response: String,
    /// DA signal extracted from KV cache
    pub da_signal: DaSignalRecord,
    /// Steering vector from TensorModel (STEERING_DIM = 256)
    pub steering: Option<Vec<f32>>,
    /// Turn index in discourse
    pub turn_idx: i32,
    /// Discourse ID
    pub discourse_id: String,
    /// Timestamp
    pub timestamp: u64,
    /// Whether this has been used for training
    pub trained: bool,
    /// TensorModel confidence for this turn
    #[serde(default)]
    pub confidence: f32,
    /// Number of active concepts in the steering computation
    #[serde(default)]
    pub active_concepts: usize,
    /// Number of active dimensions in the steering computation
    #[serde(default)]
    pub active_dimensions: usize,
}

/// Serializable DA signal record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaSignalRecord {
    pub quality: f32,
    pub novelty: f32,
    pub coherence: f32,
    pub aggregate: f32,
}

impl From<&DaSignal> for DaSignalRecord {
    fn from(da: &DaSignal) -> Self {
        Self {
            quality: da.quality,
            novelty: da.novelty,
            coherence: da.coherence,
            aggregate: da.aggregate(),
        }
    }
}

/// Training data collector and manager
pub struct TrainingLoop {
    /// Queue of candidates awaiting training
    candidates: VecDeque<TrainingCandidate>,
    /// Minimum weight floor — no turn is fully erased (0.0-1.0, default 0.05)
    min_weight_floor: f32,
    /// Maximum candidates to hold
    max_candidates: usize,
    /// Training batch size
    batch_size: usize,
    /// Total turns processed
    turns_processed: u64,
    /// Total candidates collected
    candidates_collected: u64,
    /// Total batches trained
    batches_trained: u64,
    /// Projection configuration (Jeff Dean's safe parameters)
    projection_config: ProjectionConfig,
    /// Current session ID for TurnLog
    session_id: String,
    /// Variance factor for frontier-zone weighting (default 0.5)
    /// Higher values give more training attention to high-variance specialties
    variance_factor: f64,
}

/// Metrics for training progress monitoring
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingMetrics {
    /// Average DA signal over recent turns
    pub avg_da: f32,
    /// Average confidence from TensorModel
    pub avg_confidence: f32,
    /// Total concepts emerged in model
    pub total_concepts: usize,
    /// Total dimensions emerged in model
    pub total_dimensions: usize,
    /// Turns per minute (throughput)
    pub turns_per_minute: f64,
    /// Average signal-modulated weight across recent turns
    pub avg_modulated_weight: f64,
}

impl Default for TrainingLoop {
    fn default() -> Self {
        Self::new()
    }
}

impl TrainingLoop {
    pub fn new() -> Self {
        let session_id = format!(
            "session_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        );

        Self {
            candidates: VecDeque::new(),
            min_weight_floor: 0.05, // Every turn contributes — minimum weight
            max_candidates: 1000,
            batch_size: 8,
            turns_processed: 0,
            candidates_collected: 0,
            batches_trained: 0,
            projection_config: ProjectionConfig::default(),
            session_id,
            variance_factor: 0.5, // Default: moderate frontier-zone boost
        }
    }

    /// Create with a specific session ID
    pub fn with_session(session_id: &str) -> Self {
        Self {
            session_id: session_id.to_string(),
            ..Self::new()
        }
    }

    /// Get current session ID
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Start a new session
    pub fn new_session(&mut self) -> String {
        self.session_id = format!(
            "session_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        );
        self.session_id.clone()
    }

    /// Get the projection configuration
    pub fn projection_config(&self) -> &ProjectionConfig {
        &self.projection_config
    }

    /// Update projection configuration
    pub fn set_projection_config(&mut self, config: ProjectionConfig) {
        self.projection_config = config;
    }

    /// Update individual projection parameters
    pub fn set_clip_updates(&mut self, clip: f64) {
        self.projection_config.clip_updates = clip.clamp(0.01, 1.0);
    }

    pub fn set_normalize_updates(&mut self, normalize: bool) {
        self.projection_config.normalize_updates = normalize;
    }

    pub fn set_learning_rate(&mut self, lr: f64) {
        self.projection_config.learning_rate = lr.clamp(1e-6, 1e-2);
    }

    pub fn set_use_zone_scaling(&mut self, use_zones: bool) {
        self.projection_config.use_zone_scaling = use_zones;
    }

    pub fn set_lora_rank(&mut self, rank: i32) {
        self.projection_config.rank = rank.clamp(4, 64);
    }

    /// Set the minimum weight floor for signal modulation
    /// Higher floor = more uniform training; lower = more signal-driven selection
    pub fn set_min_weight_floor(&mut self, floor: f32) {
        self.min_weight_floor = floor.clamp(0.0, 1.0);
    }

    /// Legacy: set_da_threshold now sets the weight floor
    pub fn set_da_threshold(&mut self, threshold: f32) {
        // Map old threshold semantics: high threshold → low floor (selective)
        // low threshold → high floor (inclusive)
        self.min_weight_floor = (1.0 - threshold).clamp(0.01, 0.5);
    }

    /// Set the variance factor for frontier-zone weighting
    /// Higher values (e.g. 1.0) give much more attention to high-variance specialties
    /// Lower values (e.g. 0.1) produce nearly uniform weights
    pub fn set_variance_factor(&mut self, factor: f64) {
        self.variance_factor = factor.clamp(0.0, 5.0);
    }

    /// Get the current variance factor
    pub fn variance_factor(&self) -> f64 {
        self.variance_factor
    }

    /// Variance-weighted multiplier: weight = 1.0 + variance_factor * variance
    fn variance_weight(&self, variance: f64) -> f64 {
        1.0 + self.variance_factor * variance
    }

    /// Compute variance-weighted training weights per specialty.
    /// Returns a map from specialty_id -> weight multiplier.
    pub fn compute_specialty_weights(
        &self,
        specialty_variances: &[(String, f64)],
    ) -> HashMap<String, f64> {
        specialty_variances
            .iter()
            .map(|(id, v)| (id.clone(), self.variance_weight(*v)))
            .collect()
    }

    /// Get all specialty weights as a sorted Vec for UI display.
    pub fn get_training_weights_from_variances(
        &self,
        specialty_variances: &[(String, f64)],
    ) -> Vec<(String, f64)> {
        let mut weights: Vec<(String, f64)> = specialty_variances
            .iter()
            .map(|(id, v)| (id.clone(), self.variance_weight(*v)))
            .collect();
        weights.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        weights
    }

    /// Set the batch size for training
    pub fn set_batch_size(&mut self, size: usize) {
        self.batch_size = size.max(1);
    }

    /// Extract DA signal from aggregated signals
    /// Maps KV cache signals to emergent model's DaSignal format
    pub fn extract_da_from_signals(signals: &AggregatedSignals) -> DaSignal {
        // DA zone (layers 70-80) maps to quality
        // Dopamine peak is our primary quality metric
        let quality = (signals.dopamine_peak as f32).clamp(0.0, 1.0);

        // Novelty from attention entropy (high ACh = novel attention patterns)
        let novelty = (signals.ach_peak as f32 * 0.5).clamp(0.0, 1.0);

        // Coherence from serotonin (stability) and low GABA variance
        let coherence = signals.serotonin_score as f32;

        DaSignal::new(quality, novelty, coherence)
    }

    /// Process a generation turn - extract signals and update TensorModel
    /// Returns the DA signal, TensorSteering, and whether it qualifies for training
    ///
    /// This is the core of the closed-loop training:
    /// 1. Extract DA signal from KV cache signals
    /// 2. Convert to f32 feedback (0.0-1.0)
    /// 3. Call model.process_turn() which does forward + backward pass
    /// 4. Collect steering vector for potential LoRA generation
    /// 5. Log turn to TurnLog for persistence
    pub fn process_turn(
        &mut self,
        model: &mut TensorModel,
        prompt: &str,
        response: &str,
        signals: &AggregatedSignals,
        discourse_id: &str,
        turn_idx: i32,
        turn_log: Option<&mut TurnLog>,
    ) -> (DaSignal, TensorSteering, bool) {
        self.turns_processed += 1;

        // Extract DA from KV cache signals
        let da = Self::extract_da_from_signals(signals);
        let feedback = da.aggregate();

        // Process turn through TensorModel (forward + backward pass)
        // This updates the model's concepts, dimensions, and connections
        let steering = model.process_turn(prompt, feedback);

        // Compute signal-modulated weight — continuous landscape, no dead zone
        // DA (quality) drives reward, coherence adds stability, novelty adds salience
        // The floor ensures every turn contributes something
        let modulated_weight = feedback.max(self.min_weight_floor);

        // Log metrics
        info!(
            "[Training] Turn {}: DA={:.3} weight={:.3} confidence={:.3} concepts={} dims={}",
            turn_idx,
            feedback,
            modulated_weight,
            steering.confidence,
            steering.active_concepts.len(),
            steering.active_dimensions.len()
        );

        // Every turn becomes a candidate — weighted by signal intensity
        let qualifies = true; // No binary gate; weight modulates learning intensity

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;

        let candidate = TrainingCandidate {
            prompt: prompt.to_string(),
            response: response.to_string(),
            da_signal: (&da).into(),
            steering: Some(steering.values.to_vec()),
            turn_idx,
            discourse_id: discourse_id.to_string(),
            timestamp,
            trained: false,
            confidence: steering.confidence,
            active_concepts: steering.active_concepts.len(),
            active_dimensions: steering.active_dimensions.len(),
        };

        self.candidates.push_back(candidate);
        self.candidates_collected += 1;

        self.evict_lowest_signal_candidates();

        // Log to TurnLog for persistence/replay
        if let Some(log) = turn_log {
            if let Err(e) = log.append(prompt, feedback, Some(&self.session_id)) {
                warn!("[Training] Failed to append to TurnLog: {}", e);
            }
        }

        (da, steering, qualifies)
    }

    /// Evict lowest-signal candidates when over capacity
    fn evict_lowest_signal_candidates(&mut self) {
        while self.candidates.len() > self.max_candidates {
            if let Some(min_idx) = self.candidates.iter().enumerate()
                .min_by(|(_, a), (_, b)| {
                    a.da_signal.aggregate.partial_cmp(&b.da_signal.aggregate)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i)
            {
                if let Some(e) = self.candidates.remove(min_idx) {
                    debug!("[Training] Evicted lowest-signal candidate from turn {}", e.turn_idx);
                }
            }
        }
    }

    /// Compute training metrics from recent candidates
    pub fn compute_metrics(&self, model: &TensorModel) -> TrainingMetrics {
        let recent: Vec<_> = self.candidates.iter().rev().take(100).collect();

        let avg_da = if recent.is_empty() {
            0.0
        } else {
            recent.iter().map(|c| c.da_signal.aggregate).sum::<f32>() / recent.len() as f32
        };

        let avg_confidence = if recent.is_empty() {
            0.0
        } else {
            recent.iter().map(|c| c.confidence).sum::<f32>() / recent.len() as f32
        };

        let model_stats = model.stats();

        // Calculate average modulated weight across recent candidates
        // Uses DA aggregate as proxy since all turns now contribute with continuous weights
        let avg_modulated_weight = if recent.is_empty() {
            0.0
        } else {
            recent.iter().map(|c| c.da_signal.aggregate as f64).sum::<f64>() / recent.len() as f64
        };

        // Estimate throughput (rough, based on timestamps)
        let turns_per_minute = if recent.len() >= 2 {
            let first_ts = recent.last().map(|c| c.timestamp).unwrap_or(0);
            let last_ts = recent.first().map(|c| c.timestamp).unwrap_or(0);
            let duration_ns = last_ts.saturating_sub(first_ts);
            if duration_ns > 0 {
                (recent.len() as f64 * 60_000_000_000.0) / duration_ns as f64
            } else {
                0.0
            }
        } else {
            0.0
        };

        TrainingMetrics {
            avg_da,
            avg_confidence,
            total_concepts: model_stats.concept_count,
            total_dimensions: model_stats.dimension_count,
            turns_per_minute,
            avg_modulated_weight,
        }
    }

    /// Get candidates ready for training (not yet trained, meeting threshold)
    pub fn get_training_batch(&mut self) -> Vec<TrainingCandidate> {
        let batch: Vec<TrainingCandidate> = self
            .candidates
            .iter()
            .filter(|c| !c.trained)
            .take(self.batch_size)
            .cloned()
            .collect();

        // Mark as trained
        for candidate in self.candidates.iter_mut() {
            if batch.iter().any(|b| b.timestamp == candidate.timestamp) {
                candidate.trained = true;
            }
        }

        if !batch.is_empty() {
            self.batches_trained += 1;
        }

        batch
    }

    /// Check if we have enough candidates for a training batch
    pub fn has_training_batch(&self) -> bool {
        self.candidates.iter().filter(|c| !c.trained).count() >= self.batch_size
    }

    /// Get training loop statistics
    pub fn stats(&self) -> TrainingLoopStats {
        let untrained = self.candidates.iter().filter(|c| !c.trained).count();

        TrainingLoopStats {
            turns_processed: self.turns_processed,
            candidates_collected: self.candidates_collected,
            candidates_pending: untrained as u64,
            batches_trained: self.batches_trained,
            da_threshold: self.min_weight_floor,
            batch_size: self.batch_size,
            variance_factor: self.variance_factor,
        }
    }

    /// Clear all candidates
    pub fn clear(&mut self) {
        self.candidates.clear();
    }

    /// Export candidates for external training
    pub fn export_candidates(&self) -> Vec<TrainingCandidate> {
        self.candidates.iter().cloned().collect()
    }

    /// Convert training candidates to MLX training format
    /// Uses Jeff Dean's safe parameters from projection_config.
    ///
    /// If `specialty_weights` and `mind_specialties` are provided, each candidate's
    /// training weight is boosted by its mind's primary specialty variance:
    ///   weight = da_aggregate * specialty_weight
    /// where specialty_weight = 1.0 + variance_factor * variance.
    ///
    /// Falls back to DA-only weights if no variance data is available.
    pub fn to_training_request(
        &self,
        candidates: &[TrainingCandidate],
        output_path: &str,
        base_adapter: Option<String>,
    ) -> SocraticTrainingRequest {
        self.to_training_request_weighted(candidates, output_path, base_adapter, None, None)
    }

    /// Convert training candidates to MLX training format with variance weighting.
    ///
    /// `specialty_weights`: map from specialty_id -> weight multiplier (from compute_specialty_weights)
    /// `mind_specialties`: map from mind_slug -> primary specialty_id (from DB)
    pub fn to_training_request_weighted(
        &self,
        candidates: &[TrainingCandidate],
        output_path: &str,
        base_adapter: Option<String>,
        specialty_weights: Option<&HashMap<String, f64>>,
        mind_specialties: Option<&HashMap<String, String>>,
    ) -> SocraticTrainingRequest {
        let turns: Vec<TrainingTurn> = candidates
            .iter()
            .map(|c| {
                let base_weight = c.da_signal.aggregate as f64;

                // Apply variance-weighted boost if we have the data
                let variance_multiplier = self.lookup_variance_multiplier(
                    c,
                    specialty_weights,
                    mind_specialties,
                );

                let final_weight = base_weight * variance_multiplier;

                debug!(
                    "[Training] Candidate turn {}: base_weight={:.3} variance_mult={:.3} final={:.3}",
                    c.turn_idx, base_weight, variance_multiplier, final_weight
                );

                TrainingTurn {
                    prompt: c.prompt.clone(),
                    response: c.response.clone(),
                    signals: SignalsJson {
                        dopamine_peak: c.da_signal.quality as f64,
                        gaba_mean: 0.5, // Not stored in candidate, use neutral
                        ne_mean: c.da_signal.novelty as f64,
                        total_delta: c.da_signal.aggregate as f64,
                    },
                    weight: final_weight,
                }
            })
            .collect();

        SocraticTrainingRequest {
            turns,
            base_adapter,
            output_path: output_path.to_string(),
            // Use safe defaults from projection config (Jeff Dean's parameters)
            config: TrainingConfig {
                learning_rate: self.projection_config.learning_rate,
                iterations: 100,
                lora_rank: self.projection_config.rank,
            },
        }
    }

    /// Look up the variance multiplier for a training candidate.
    /// Maps candidate -> mind -> primary specialty -> variance weight.
    /// Returns 1.0 (neutral) if any link in the chain is missing.
    fn lookup_variance_multiplier(
        &self,
        candidate: &TrainingCandidate,
        specialty_weights: Option<&HashMap<String, f64>>,
        mind_specialties: Option<&HashMap<String, String>>,
    ) -> f64 {
        let (Some(sw), Some(ms)) = (specialty_weights, mind_specialties) else {
            return 1.0; // No variance data — uniform weights
        };

        // Candidate's discourse_id may encode the mind slug,
        // or we look it up via the mind_specialties map.
        // The discourse_id format is typically the mind's slug or an identifier.
        // Try the discourse_id as a mind slug first.
        if let Some(specialty_id) = ms.get(&candidate.discourse_id) {
            if let Some(&weight) = sw.get(specialty_id) {
                return weight;
            }
        }

        1.0 // Fallback: no specialty match, uniform weight
    }

    /// Get current projection config for serialization
    pub fn get_projection_config_json(&self) -> serde_json::Value {
        serde_json::json!({
            "rank": self.projection_config.rank,
            "alpha": self.projection_config.alpha,
            "learning_rate": self.projection_config.learning_rate,
            "normalize_updates": self.projection_config.normalize_updates,
            "clip_updates": self.projection_config.clip_updates,
            "min_delta_norm": self.projection_config.min_delta_norm,
            "min_singular_value_ratio": self.projection_config.min_singular_value_ratio,
            "momentum": self.projection_config.momentum,
            // Ebbinghaus decay (recency weighting)
            "use_ebbinghaus_decay": self.projection_config.use_ebbinghaus_decay,
            "decay_stability": self.projection_config.decay_stability,
            // LTP weight decay
            "weight_decay": self.projection_config.weight_decay,
            // SVD scale
            "svd_scale": self.projection_config.svd_scale,
            // Zone scaling
            "use_zone_scaling": self.projection_config.use_zone_scaling,
            "zone_scales": {
                "glu": self.projection_config.zone_scale_glu,
                "gaba": self.projection_config.zone_scale_gaba,
                "ach": self.projection_config.zone_scale_ach,
                "ne": self.projection_config.zone_scale_ne,
                "da": self.projection_config.zone_scale_da,
            },
            // Variance-weighted frontier training
            "variance_factor": self.variance_factor,
        })
    }

    /// Execute LoRA training on collected candidates
    /// Returns the path to the new adapter.
    /// Optionally accepts variance data for frontier-zone weighting.
    pub async fn train_lora(
        &mut self,
        output_path: &str,
        base_adapter: Option<String>,
    ) -> Result<TrainingResult, String> {
        self.train_lora_weighted(output_path, base_adapter, None, None).await
    }

    /// Execute LoRA training with optional variance-weighted frontier-zone boosting.
    pub async fn train_lora_weighted(
        &mut self,
        output_path: &str,
        base_adapter: Option<String>,
        specialty_weights: Option<&HashMap<String, f64>>,
        mind_specialties: Option<&HashMap<String, String>>,
    ) -> Result<TrainingResult, String> {
        let batch = self.get_training_batch();
        if batch.is_empty() {
            return Err("No training candidates available".to_string());
        }

        let request = self.to_training_request_weighted(
            &batch,
            output_path,
            base_adapter,
            specialty_weights,
            mind_specialties,
        );

        // Call MLX training endpoint
        crate::mlx::train_socratic(request).await
    }
}

/// Statistics about the training loop
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingLoopStats {
    pub turns_processed: u64,
    pub candidates_collected: u64,
    pub candidates_pending: u64,
    pub batches_trained: u64,
    pub da_threshold: f32,
    pub batch_size: usize,
    pub variance_factor: f64,
}

/// Thread-safe training loop state with optional persistence
pub struct TrainingLoopState {
    pub loop_: Mutex<TrainingLoop>,
    pub db_path: Mutex<Option<String>>,
}

impl TrainingLoopState {
    pub fn new() -> Self {
        Self {
            loop_: Mutex::new(TrainingLoop::new()),
            db_path: Mutex::new(None),
        }
    }

    /// Create with database persistence
    pub fn with_persistence(data_dir: &str) -> Self {
        let db_path = format!("{}/training_candidates.db", data_dir);

        // Initialize database
        if let Ok(conn) = rusqlite::Connection::open(&db_path) {
            let _ = conn.execute(
                "CREATE TABLE IF NOT EXISTS training_candidates (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    prompt TEXT NOT NULL,
                    response TEXT NOT NULL,
                    da_quality REAL NOT NULL,
                    da_novelty REAL NOT NULL,
                    da_coherence REAL NOT NULL,
                    da_aggregate REAL NOT NULL,
                    steering TEXT,
                    turn_idx INTEGER NOT NULL,
                    discourse_id TEXT NOT NULL,
                    timestamp INTEGER NOT NULL,
                    trained INTEGER DEFAULT 0
                )",
                [],
            );
        }

        // Load existing candidates
        let mut loop_ = TrainingLoop::new();
        if let Ok(conn) = rusqlite::Connection::open(&db_path) {
            if let Ok(mut stmt) = conn.prepare(
                "SELECT prompt, response, da_quality, da_novelty, da_coherence, da_aggregate,
                        steering, turn_idx, discourse_id, timestamp, trained
                 FROM training_candidates ORDER BY timestamp DESC LIMIT 1000"
            ) {
                let candidates = stmt.query_map([], |row| {
                    let steering_json: Option<String> = row.get(6)?;
                    let steering = steering_json.and_then(|s| serde_json::from_str(&s).ok());

                    Ok(TrainingCandidate {
                        prompt: row.get(0)?,
                        response: row.get(1)?,
                        da_signal: DaSignalRecord {
                            quality: row.get(2)?,
                            novelty: row.get(3)?,
                            coherence: row.get(4)?,
                            aggregate: row.get(5)?,
                        },
                        steering,
                        turn_idx: row.get(7)?,
                        discourse_id: row.get(8)?,
                        timestamp: row.get(9)?,
                        trained: row.get::<_, i32>(10)? != 0,
                        // Default values for TensorModel fields (backward compat with old DB)
                        confidence: 0.0,
                        active_concepts: 0,
                        active_dimensions: 0,
                    })
                });

                if let Ok(candidates) = candidates {
                    for candidate in candidates.flatten() {
                        loop_.candidates.push_back(candidate);
                    }
                }
            }
        }

        Self {
            loop_: Mutex::new(loop_),
            db_path: Mutex::new(Some(db_path)),
        }
    }

    /// Save a candidate to the database
    pub fn persist_candidate(&self, candidate: &TrainingCandidate) -> Result<(), String> {
        let db_path = self.db_path.lock().map_err(|e| e.to_string())?;
        let db_path = match db_path.as_ref() {
            Some(p) => p,
            None => return Ok(()), // No persistence configured
        };

        let conn = rusqlite::Connection::open(db_path).map_err(|e| e.to_string())?;
        let steering_json = candidate.steering.as_ref().map(|s| serde_json::to_string(s).unwrap_or_default());

        conn.execute(
            "INSERT INTO training_candidates
             (prompt, response, da_quality, da_novelty, da_coherence, da_aggregate,
              steering, turn_idx, discourse_id, timestamp, trained)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![
                candidate.prompt,
                candidate.response,
                candidate.da_signal.quality,
                candidate.da_signal.novelty,
                candidate.da_signal.coherence,
                candidate.da_signal.aggregate,
                steering_json,
                candidate.turn_idx,
                candidate.discourse_id,
                candidate.timestamp,
                if candidate.trained { 1 } else { 0 }
            ],
        ).map_err(|e| e.to_string())?;

        Ok(())
    }
}

impl Default for TrainingLoopState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emergent_mind::STEERING_DIM;

    fn mock_signals(dopamine: f64) -> AggregatedSignals {
        AggregatedSignals {
            gaba_mean: 0.5,
            dopamine_peak: dopamine,
            ne_mean: 0.5,
            ach_peak: 0.5,
            glutamate_mean: 0.5,
            serotonin_score: 0.8,
            consolidation_weight: 0.0,
        }
    }

    #[test]
    fn test_da_extraction() {
        let signals = mock_signals(0.8);
        let da = TrainingLoop::extract_da_from_signals(&signals);

        assert!(da.quality >= 0.7); // High dopamine = high quality
        assert!(da.aggregate() > 0.5);
    }

    #[test]
    fn test_continuous_signal_modulation() {
        let mut loop_ = TrainingLoop::new();

        let mut model = TensorModel::new();

        // High DA — always qualifies (continuous model: all turns qualify)
        let high_signals = mock_signals(0.9);
        let (da, steering, qualifies) = loop_.process_turn(
            &mut model,
            "Test prompt with multiple words",
            "Test response",
            &high_signals,
            "test_discourse",
            0,
            None,
        );
        assert!(qualifies, "All turns qualify in continuous model");
        assert_eq!(steering.values.len(), STEERING_DIM);
        assert!(da.aggregate() > 0.5, "High DA should produce high aggregate");

        // Low DA — still qualifies, but with lower weight
        let low_signals = mock_signals(0.2);
        let (da_low, _steering, qualifies) = loop_.process_turn(
            &mut model,
            "Bad prompt",
            "Bad response",
            &low_signals,
            "test_discourse",
            1,
            None,
        );
        assert!(qualifies, "Low DA still qualifies — no dead zone");
        assert!(da_low.aggregate() < da.aggregate(), "Low DA should produce lower aggregate weight");

        // Both turns should be candidates
        assert_eq!(loop_.stats().candidates_collected, 2);
    }

    #[test]
    fn test_batch_collection_with_tensor_model() {
        let mut loop_ = TrainingLoop::new();
        loop_.set_batch_size(2);

        let mut model = TensorModel::new();
        let signals = mock_signals(0.8);

        // Add 3 qualifying turns
        for i in 0..3 {
            loop_.process_turn(
                &mut model,
                &format!("Prompt {} with some text", i),
                &format!("Response {}", i),
                &signals,
                "test",
                i,
                None,
            );
        }

        assert!(loop_.has_training_batch());

        let batch = loop_.get_training_batch();
        assert_eq!(batch.len(), 2);

        // Verify steering vectors are captured
        for candidate in &batch {
            assert!(candidate.steering.is_some());
            assert_eq!(candidate.steering.as_ref().unwrap().len(), STEERING_DIM);
        }

        let stats = loop_.stats();
        assert_eq!(stats.candidates_pending, 1); // One left after batch
    }

    #[test]
    fn test_tensor_model_emergence() {
        let mut loop_ = TrainingLoop::new();
        loop_.set_da_threshold(0.5);

        let mut model = TensorModel::new();
        let signals = mock_signals(0.85);

        // Process multiple turns - concepts and dimensions should emerge
        for i in 0..10 {
            let (_da, steering, _qualifies) = loop_.process_turn(
                &mut model,
                "What is the nature of entropy and information theory?",
                "Response about entropy",
                &signals,
                "emergence_test",
                i,
                None,
            );

            // After several turns, we should see emergence
            if i > 5 {
                let stats = model.stats();
                assert!(stats.concept_count > 0, "Concepts should emerge");
            }

            // Confidence should increase as model learns
            if i > 0 {
                // Steering vector should be non-zero
                let norm: f32 = steering.values.iter().map(|x| x * x).sum::<f32>().sqrt();
                // May be zero initially but should become non-zero as model learns
                debug!("Turn {} steering norm: {}", i, norm);
            }
        }

        // Verify metrics
        let metrics = loop_.compute_metrics(&model);
        assert!(metrics.avg_da > 0.0);
        assert!(metrics.total_concepts > 0);
        assert!(metrics.avg_modulated_weight > 0.0);
    }

    #[test]
    fn test_steering_for_lora() {
        let mut loop_ = TrainingLoop::new();
        let mut model = TensorModel::new();

        // Train model first
        for _ in 0..5 {
            model.process_turn("What is information theory?", 0.9);
        }

        // Get steering
        let token_indices = model.tokenize("What is entropy?");
        let steering = model.forward(&token_indices);

        // Get steering for LoRA
        let lora_steering = steering.values.to_vec();
        assert_eq!(lora_steering.len(), STEERING_DIM);
    }

    #[test]
    fn test_session_management() {
        let mut loop_ = TrainingLoop::new();

        // Should have auto-generated session
        assert!(loop_.session_id().starts_with("session_"));

        // Can create new session
        let new_session = loop_.new_session();
        assert!(new_session.starts_with("session_"));
        assert_eq!(loop_.session_id(), &new_session);
    }

    #[test]
    fn test_variance_weighted_training() {
        let mut loop_ = TrainingLoop::new();
        loop_.set_variance_factor(0.5);
        assert!((loop_.variance_factor() - 0.5).abs() < 1e-10);

        // Compute weights with sample variance data
        let variances = vec![
            ("neural-arch".to_string(), 0.8),       // high variance
            ("learning-theory".to_string(), 0.2),    // low variance
            ("symbolic-ai".to_string(), 0.0),        // zero variance
        ];

        let weights = loop_.compute_specialty_weights(&variances);
        assert_eq!(weights.len(), 3);

        // High variance specialty should have highest weight
        let neural_w = weights.get("neural-arch").unwrap();
        let learning_w = weights.get("learning-theory").unwrap();
        let symbolic_w = weights.get("symbolic-ai").unwrap();

        // weight = 1.0 * (1.0 + 0.5 * variance)
        assert!((neural_w - 1.4).abs() < 1e-10, "neural-arch: expected 1.4, got {}", neural_w);
        assert!((learning_w - 1.1).abs() < 1e-10, "learning-theory: expected 1.1, got {}", learning_w);
        assert!((symbolic_w - 1.0).abs() < 1e-10, "symbolic-ai: expected 1.0, got {}", symbolic_w);
        assert!(neural_w > learning_w);
        assert!(learning_w > symbolic_w);

        // Zero variance factor should produce uniform weights
        loop_.set_variance_factor(0.0);
        let uniform = loop_.compute_specialty_weights(&variances);
        assert!((uniform.get("neural-arch").unwrap() - 1.0).abs() < 1e-10);
        assert!((uniform.get("symbolic-ai").unwrap() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_variance_weighted_training_request() {
        let mut loop_ = TrainingLoop::new();
        loop_.set_batch_size(2);
        loop_.set_variance_factor(1.0); // aggressive factor for clear testing

        let mut model = TensorModel::new();
        let signals = mock_signals(0.8);

        // Add candidates with discourse_id matching mind slugs
        for i in 0..2 {
            let discourse_id = if i == 0 { "shannon" } else { "turing" };
            loop_.process_turn(
                &mut model,
                &format!("Prompt {} about information theory", i),
                &format!("Response {}", i),
                &signals,
                discourse_id,
                i,
                None,
            );
        }

        let batch = loop_.get_training_batch();
        assert_eq!(batch.len(), 2);

        // Build specialty weights and mind mappings
        let mut specialty_weights = HashMap::new();
        specialty_weights.insert("info-theory".to_string(), 1.8);  // high-variance specialty
        specialty_weights.insert("computation".to_string(), 1.1);  // low-variance specialty

        let mut mind_specialties = HashMap::new();
        mind_specialties.insert("shannon".to_string(), "info-theory".to_string());
        mind_specialties.insert("turing".to_string(), "computation".to_string());

        // Create weighted request
        let request = loop_.to_training_request_weighted(
            &batch,
            "/tmp/test_adapter",
            None,
            Some(&specialty_weights),
            Some(&mind_specialties),
        );

        // Shannon's candidate should have higher weight due to info-theory variance
        let shannon_turn = request.turns.iter().find(|t| t.prompt.contains("Prompt 0")).unwrap();
        let turing_turn = request.turns.iter().find(|t| t.prompt.contains("Prompt 1")).unwrap();

        assert!(shannon_turn.weight > turing_turn.weight,
            "Shannon (info-theory, mult=1.8) should have higher weight than Turing (computation, mult=1.1). Got: {} vs {}",
            shannon_turn.weight, turing_turn.weight);

        // Without variance data, should fall back to DA-only weights (equal since same signals)
        let uniform_request = loop_.to_training_request_weighted(
            &batch,
            "/tmp/test_adapter",
            None,
            None,
            None,
        );
        let w0 = uniform_request.turns[0].weight;
        let w1 = uniform_request.turns[1].weight;
        assert!((w0 - w1).abs() < 0.01, "Without variance data, weights should be nearly equal");
    }

    #[test]
    fn test_variance_factor_clamping() {
        let mut loop_ = TrainingLoop::new();

        loop_.set_variance_factor(-1.0);
        assert!((loop_.variance_factor() - 0.0).abs() < 1e-10, "Should clamp to 0.0");

        loop_.set_variance_factor(10.0);
        assert!((loop_.variance_factor() - 5.0).abs() < 1e-10, "Should clamp to 5.0");

        loop_.set_variance_factor(2.5);
        assert!((loop_.variance_factor() - 2.5).abs() < 1e-10, "Should accept valid value");
    }

    #[test]
    fn test_training_weights_sorted_output() {
        let loop_ = TrainingLoop::new(); // default variance_factor = 0.5

        let variances = vec![
            ("low-var".to_string(), 0.1),
            ("high-var".to_string(), 0.9),
            ("mid-var".to_string(), 0.5),
        ];

        let weights = loop_.get_training_weights_from_variances(&variances);

        // Should be sorted by weight descending
        assert_eq!(weights[0].0, "high-var");
        assert_eq!(weights[1].0, "mid-var");
        assert_eq!(weights[2].0, "low-var");
    }
}
