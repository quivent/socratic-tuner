//! Torch Tuner session state, types, and signal computation.
//!
//! GUI-side port of torch-tuner's `session.rs` — provides the same
//! signal aggregation and DA computation without the REPL.

use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Local;
use serde::{Deserialize, Serialize};

// ── Constants ────────────────────────────────────────────────────────

pub const NUM_LAYERS: usize = 80;

/// V8 zone mapping: (name, start, end, full_name)
pub const ZONES: &[(&str, usize, usize, &str)] = &[
    ("GLU", 0, 10, "glutamate"),
    ("GABA", 10, 20, "gaba"),
    ("ACh", 20, 50, "acetylcholine"),
    ("NE", 50, 70, "norepinephrine"),
    ("DA", 70, 80, "dopamine"),
];

/// A user-configurable zone definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneDef {
    pub name: String,
    pub start: usize,
    pub end: usize,
}

impl ZoneDef {
    pub fn defaults() -> Vec<ZoneDef> {
        ZONES.iter().map(|&(name, start, end, _)| ZoneDef {
            name: name.to_string(), start, end,
        }).collect()
    }
}

pub fn zone_for_layer(layer_idx: usize) -> &'static str {
    for &(name, start, end, _) in ZONES {
        if layer_idx >= start && layer_idx < end {
            return name;
        }
    }
    "?"
}

// ── Serializable types (sent to frontend) ────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtLayerStat {
    pub mean: f64,
    pub max: f64,
    pub zone: String,
    pub head_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_abs_k: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mean_abs_v: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub std_dev: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sparsity: Option<f64>,
    // Forward pass signals
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attn_entropy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub residual_norm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub residual_cosine: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_sparsity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rms_scale: Option<f64>,
    // Q projection signals
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q_proj_norm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q_k_cosine: Option<f64>,
    // Logit lens signals
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logit_confidence: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logit_top_token: Option<i32>,
    // Entropy lens signals
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entropy_lens: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entropy_lens_deriv: Option<f64>,
    // Spectral analysis signals (FFT-based)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spectral_centroid: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spectral_bandwidth: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spectral_rolloff: Option<f64>,
    // Previously-dropped fields (recovered in cascade depth work)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attn_max_entropy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attn_recency: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_activation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_entropy: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtTurnSignals {
    pub zone_summary: HashMap<String, f64>,
    pub quality: f64,
    pub novelty: f64,
    pub coherence: f64,
    pub entropy: f64,
    pub confidence: f64,
    // Forward pass signal aggregates (None if not requested)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attn_entropy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attn_recency: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub residual_drift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gate_sparsity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_depth: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entropy_profile_slope: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spectral_complexity: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtTurnData {
    pub turn_idx: usize,
    pub prompt: String,
    pub response: String,
    pub signals: TtTurnSignals,
    pub layer_stats: HashMap<usize, TtLayerStat>,
    pub da: f64,
    #[serde(default)]
    pub da_z: f64,
    pub timestamp: String,
    pub elapsed: f64,
    pub tokens_per_second: f64,
    /// True only if the server actually returned an `internals` block (KV cache,
    /// attention stats, etc). False means every signal field above is a hardcoded
    /// zero/empty fallback, NOT a real measurement — the connected server does not
    /// support signal extraction (e.g. stock mlx_lm.server rather than the
    /// Socratic-instrumented server from mlx-fork).
    #[serde(default)]
    pub signals_available: bool,
}

// ── Raw response types (MLX server JSON) ─────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct RawResponse {
    pub choices: Vec<RawChoice>,
    pub internals: Option<RawInternals>,
    pub usage: Option<RawUsage>,
    pub speculative: Option<RawSpeculative>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawChoice {
    pub message: RawMessage,
    pub logprobs: Option<RawLogprobsWrapper>,
}

// ── OpenAI-standard logprobs types (used by gemma.cpp and others) ────

#[derive(Debug, Serialize, Deserialize)]
pub struct RawLogprobsWrapper {
    pub content: Option<Vec<RawLogprobToken>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawLogprobToken {
    pub token: Option<String>,
    pub logprob: Option<f64>,
    pub top_logprobs: Option<Vec<RawLogprobEntry>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawLogprobEntry {
    pub token: Option<String>,
    pub logprob: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawMessage {
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawLayerStat {
    pub layer_idx: usize,
    pub mean_abs_k: f64,
    pub mean_abs_v: f64,
    pub max_abs: f64,
    pub std_dev: f64,
    pub sparsity: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawInternals {
    pub tokens: Option<Vec<RawToken>>,
    pub zone_summary: Option<HashMap<String, f64>>,
    pub layer_stats: Option<Vec<RawLayerStat>>,
    /// Top-level head signals (gemma.cpp format — not nested in per-token data).
    pub head_signals: Option<Vec<RawHeadSignal>>,
    // Forward pass signal sections (from instrumented server)
    #[serde(alias = "attn_stats")]
    pub attention_stats: Option<Vec<RawAttnStat>>,
    pub residual_stats: Option<Vec<RawResidualStat>>,
    pub gate_stats: Option<Vec<RawGateStat>>,
    pub rmsnorm_stats: Option<Vec<RawRmsnormStat>>,
    pub q_proj_stats: Option<Vec<RawQprojStat>>,
    pub logit_lens_stats: Option<Vec<RawLogitLensStat>>,
    pub entropy_lens_stats: Option<Vec<RawEntropyLensStat>>,
    pub spectral_stats: Option<Vec<RawSpectralStat>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawToken {
    pub entropy: Option<f64>,
    pub confidence: Option<f64>,
    pub enhanced: Option<RawEnhanced>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawEnhanced {
    pub head_signals: Option<Vec<RawHeadSignal>>,
    pub zone_signals: Option<HashMap<String, f64>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawHeadSignal {
    pub layer_idx: Option<usize>,
    pub mean_activation: Option<f64>,
    pub max_activation: Option<f64>,
    pub zone: Option<String>,
}

// ── Forward pass signal types (from instrumented server) ────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct RawAttnStat {
    pub layer_idx: Option<usize>,
    pub mean_entropy: Option<f64>,
    pub max_entropy: Option<f64>,
    #[serde(alias = "mean_recency")]
    pub recency_ratio: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawResidualStat {
    pub layer_idx: Option<usize>,
    #[serde(alias = "residual_norm")]
    pub activation_norm: Option<f64>,
    #[serde(alias = "cosine_similarity")]
    pub cosine_sim: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawGateStat {
    pub layer_idx: Option<usize>,
    pub sparsity: Option<f64>,
    pub mean_activation: Option<f64>,
    pub gate_entropy: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawRmsnormStat {
    pub layer_idx: Option<usize>,
    pub rms_pre_attn: Option<f64>,
    pub rms_pre_ffn: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawQprojStat {
    pub layer_idx: Option<usize>,
    pub q_norm: Option<f64>,
    pub q_k_cosine: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawLogitLensStat {
    pub layer_idx: Option<usize>,
    pub top_token: Option<i32>,
    pub top_confidence: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawEntropyLensStat {
    pub layer_idx: Option<usize>,
    pub entropy: Option<f64>,        // Shannon entropy of softmax(h @ W_u)
    pub entropy_derivative: Option<f64>, // H(l) - H(l-1), negative = narrowing
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawSpectralStat {
    pub layer_idx: Option<usize>,
    pub centroid: Option<f64>,    // spectral centroid (center of mass of frequency spectrum)
    pub bandwidth: Option<f64>,   // spectral bandwidth (spread around centroid)
    pub rolloff: Option<f64>,     // frequency below which 85% of energy concentrated
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawUsage {
    pub completion_tokens: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RawSpeculative {
    pub tokens_per_second: Option<f64>,
}

// ── Signal computation (exact port from session.rs) ──────────────────

/// Aggregate head_signals across all tokens into per-layer mean/max.
pub fn aggregate_head_signals(tokens: &[RawToken]) -> HashMap<usize, TtLayerStat> {
    let mut layer_accum: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut layer_max: HashMap<usize, f64> = HashMap::new();
    let mut layer_zone: HashMap<usize, String> = HashMap::new();

    for tok in tokens {
        if let Some(enh) = &tok.enhanced {
            if let Some(head_signals) = &enh.head_signals {
                for hs in head_signals {
                    let li = match hs.layer_idx {
                        Some(idx) => idx,
                        None => continue,
                    };
                    layer_accum
                        .entry(li)
                        .or_default()
                        .push(hs.mean_activation.unwrap_or(0.0));
                    let entry = layer_max.entry(li).or_insert(0.0);
                    *entry = entry.max(hs.max_activation.unwrap_or(0.0));
                    layer_zone
                        .entry(li)
                        .or_insert_with(|| hs.zone.clone().unwrap_or_else(|| "?".into()));
                }
            }
        }
    }

    let mut result = HashMap::new();
    for (li, vals) in &layer_accum {
        result.insert(
            *li,
            TtLayerStat {
                mean: vals.iter().sum::<f64>() / vals.len() as f64,
                max: *layer_max.get(li).unwrap_or(&0.0),
                zone: layer_zone.get(li).cloned().unwrap_or_else(|| "?".into()),
                head_count: vals.len(),
                mean_abs_k: None,
                mean_abs_v: None,
                std_dev: None,
                sparsity: None,
                attn_entropy: None,
                residual_norm: None,
                residual_cosine: None,
                gate_sparsity: None,
                rms_scale: None,
                q_proj_norm: None,
                q_k_cosine: None,
                logit_confidence: None,
                logit_top_token: None,
                entropy_lens: None,
                entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            },
        );
    }
    result
}

/// Compute novelty from per-token entropy (coefficient of variation).
/// CV = sigma / mu — passthrough, no clamping (Rule #7).
pub fn compute_novelty(tokens: &[RawToken]) -> f64 {
    let entropies: Vec<f64> = tokens.iter().map(|t| t.entropy.unwrap_or(0.0)).collect();
    if entropies.is_empty() {
        return 0.0;
    }
    let n = entropies.len() as f64;
    let mean = entropies.iter().sum::<f64>() / n;
    if mean < 1e-10 {
        return 0.0;
    }
    let variance = entropies.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / n;
    variance.sqrt() / mean
}

/// Build per-layer TtLayerStat map from raw server layer_stats (zones mode fallback).
pub fn build_layer_stats_from_raw(raw: &[RawLayerStat]) -> HashMap<usize, TtLayerStat> {
    let mut result = HashMap::new();
    for ls in raw {
        let mean = (ls.mean_abs_k + ls.mean_abs_v) / 2.0;
        result.insert(ls.layer_idx, TtLayerStat {
            mean,
            max: ls.max_abs,
            zone: zone_for_layer(ls.layer_idx).to_string(),
            head_count: 1, // from aggregate, not per-head
            mean_abs_k: Some(ls.mean_abs_k),
            mean_abs_v: Some(ls.mean_abs_v),
            std_dev: Some(ls.std_dev),
            sparsity: Some(ls.sparsity),
            attn_entropy: None,
            residual_norm: None,
            residual_cosine: None,
            gate_sparsity: None,
            rms_scale: None,
            q_proj_norm: None,
            q_k_cosine: None,
            logit_confidence: None,
            logit_top_token: None,
            entropy_lens: None,
            entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
            attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
        });
    }
    result
}

/// Synthesize RawToken vec from OpenAI-standard logprobs data.
/// Computes per-token entropy and confidence from log-probabilities.
pub fn tokens_from_logprobs(logprobs: &[RawLogprobToken]) -> Vec<RawToken> {
    logprobs
        .iter()
        .map(|lp| {
            // Confidence = probability of the chosen token
            let confidence = lp.logprob.map(|v| v.exp());

            // Entropy = -sum(p * ln(p)) from top_logprobs candidates
            let entropy = lp.top_logprobs.as_ref().map(|tops| {
                tops.iter()
                    .filter_map(|entry| entry.logprob)
                    .map(|lp| {
                        let p = lp.exp();
                        if p > 0.0 { -p * lp } else { 0.0 }
                    })
                    .sum::<f64>()
            });

            RawToken {
                entropy,
                confidence,
                enhanced: None,
            }
        })
        .collect()
}

/// Compute zone_summary from per-layer TtLayerStat (for servers that don't provide it).
pub fn zone_summary_from_layers(layer_stats: &HashMap<usize, TtLayerStat>) -> HashMap<String, f64> {
    ZONES
        .iter()
        .map(|&(name, start, end, _)| {
            (name.to_string(), zone_mean_from_layers(layer_stats, start, end))
        })
        .collect()
}

/// Merge raw layer_stats with top-level head_signals (gemma.cpp path).
/// layer_stats gives KV cache metrics; head_signals gives per-head activation data.
pub fn merge_layer_and_head_signals(
    raw_layers: &[RawLayerStat],
    head_signals: &[RawHeadSignal],
) -> HashMap<usize, TtLayerStat> {
    let mut result = build_layer_stats_from_raw(raw_layers);

    // Group head signals by layer
    let mut heads_per_layer: HashMap<usize, Vec<f64>> = HashMap::new();
    let mut head_max_per_layer: HashMap<usize, f64> = HashMap::new();

    for hs in head_signals {
        let li = match hs.layer_idx {
            Some(idx) => idx,
            None => continue,
        };
        heads_per_layer
            .entry(li)
            .or_default()
            .push(hs.mean_activation.unwrap_or(0.0));
        let entry = head_max_per_layer.entry(li).or_insert(0.0);
        *entry = entry.max(hs.max_activation.unwrap_or(0.0));
    }

    // Overlay head counts onto existing layer stats
    for (li, vals) in &heads_per_layer {
        if let Some(ls) = result.get_mut(li) {
            ls.head_count = vals.len();
        } else {
            result.insert(
                *li,
                TtLayerStat {
                    mean: vals.iter().sum::<f64>() / vals.len() as f64,
                    max: *head_max_per_layer.get(li).unwrap_or(&0.0),
                    zone: zone_for_layer(*li).to_string(),
                    head_count: vals.len(),
                    mean_abs_k: None,
                    mean_abs_v: None,
                    std_dev: None,
                    sparsity: None,
                    attn_entropy: None,
                    residual_norm: None,
                    residual_cosine: None,
                    gate_sparsity: None,
                    rms_scale: None,
                    q_proj_norm: None,
                    q_k_cosine: None,
                    logit_confidence: None,
                    logit_top_token: None,
                    entropy_lens: None,
                    entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                    attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
                },
            );
        }
    }

    result
}

// ── DA configuration (raw zone signals + statistical thresholding) ───

/// Named DA formula variants.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DaFormula {
    /// Raw zone mean (layers 70-80) — original formula
    Raw,
    /// Enhanced: blends raw DA with forward pass signals
    Enhanced,
    /// Full: all forward pass signals + novelty
    Full,
    /// Custom weights (user-specified)
    Custom,
}

impl Default for DaFormula {
    fn default() -> Self {
        DaFormula::Raw
    }
}

/// Weights for the enhanced DA formula.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaWeights {
    pub da_raw: f64,
    pub attn_entropy: f64,
    pub residual_drift: f64,
    pub gate_sparsity: f64,
    pub novelty: f64,
}

impl Default for DaWeights {
    fn default() -> Self {
        Self { da_raw: 0.3, attn_entropy: 0.2, residual_drift: 0.2, gate_sparsity: 0.15, novelty: 0.15 }
    }
}

// ── Transfer entropy types ────────────────────────────────────────────

/// Transfer entropy between neurotransmitter zones.
/// Measures directed information flow: how much knowing zone X at turn t
/// reduces uncertainty about zone Y at turn t+1.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneTransferEntropy {
    pub source: String,
    pub target: String,
    pub te: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferEntropyResult {
    pub matrix: Vec<ZoneTransferEntropy>,
    pub turn_count: usize,
    pub dominant_flow: Option<String>,  // e.g. "DA->GLU"
    pub flow_asymmetry: f64,            // max(TE) - min(TE), 0 = uniform
}

/// DA detection config: train when DA zone z-score exceeds k_factor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaConfig {
    pub k_factor: f64,    // stddevs above mean for training (default: 1.5)
    pub min_turns: usize, // minimum turns before training eligible (default: 3)
    #[serde(default)]
    pub formula: DaFormula,
    #[serde(default)]
    pub weights: DaWeights,
}

impl Default for DaConfig {
    fn default() -> Self {
        Self {
            k_factor: 1.5,
            min_turns: 3,
            formula: DaFormula::default(),
            weights: DaWeights::default(),
        }
    }
}

/// Running statistics using Welford's online algorithm.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStats {
    pub count: usize,
    pub mean: f64,
    m2: f64,
}

impl SessionStats {
    pub fn new() -> Self {
        Self { count: 0, mean: 0.0, m2: 0.0 }
    }

    /// Update running stats with a new value (Welford's algorithm).
    pub fn update(&mut self, value: f64) {
        self.count += 1;
        let delta = value - self.mean;
        self.mean += delta / self.count as f64;
        let delta2 = value - self.mean;
        self.m2 += delta * delta2;
    }

    pub fn variance(&self) -> f64 {
        if self.count < 2 { return 0.0; }
        self.m2 / (self.count - 1) as f64
    }

    pub fn stddev(&self) -> f64 {
        self.variance().sqrt()
    }

    /// How many stddevs above the mean is this value?
    pub fn z_score(&self, value: f64) -> f64 {
        let sd = self.stddev();
        if sd < 1e-15 { return 0.0; }
        (value - self.mean) / sd
    }
}

/// Compute raw DA zone mean from layer_stats (layers 70-80).
pub fn compute_da_raw(layer_stats: &HashMap<usize, TtLayerStat>) -> f64 {
    zone_mean_from_layers(layer_stats, 70, 80)
}

/// Compute raw zone mean from layer_stats for a given range.
pub fn zone_mean_from_layers(
    layer_stats: &HashMap<usize, TtLayerStat>,
    start: usize,
    end: usize,
) -> f64 {
    let mut sum = 0.0;
    let mut count = 0usize;
    for i in start..end {
        if let Some(ls) = layer_stats.get(&i) {
            sum += ls.mean;
            count += 1;
        }
    }
    if count > 0 { sum / count as f64 } else { 0.0 }
}

/// Merge forward pass signal data into existing layer_stats map.
/// Called after layer_stats are built from KV cache data.
pub fn merge_forward_pass_signals(
    layer_stats: &mut HashMap<usize, TtLayerStat>,
    internals: &RawInternals,
) {
    // Attention stats
    if let Some(ref attn) = internals.attention_stats {
        for s in attn {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            ls.attn_entropy = s.mean_entropy;
            ls.attn_max_entropy = s.max_entropy;
            ls.attn_recency = s.recency_ratio;
        }
    }
    // Residual stats
    if let Some(ref resid) = internals.residual_stats {
        for s in resid {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            ls.residual_norm = s.activation_norm;
            ls.residual_cosine = s.cosine_sim;
        }
    }
    // Gate stats
    if let Some(ref gates) = internals.gate_stats {
        for s in gates {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            ls.gate_sparsity = s.sparsity;
            ls.gate_activation = s.mean_activation;
            ls.gate_entropy = s.gate_entropy;
        }
    }
    // RMSNorm stats — store average of pre_attn and pre_ffn
    if let Some(ref norms) = internals.rmsnorm_stats {
        for s in norms {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            let pre_attn = s.rms_pre_attn.unwrap_or(0.0);
            let pre_ffn = s.rms_pre_ffn.unwrap_or(0.0);
            ls.rms_scale = Some((pre_attn + pre_ffn) / 2.0);
        }
    }
    // Q projection stats
    if let Some(ref qp) = internals.q_proj_stats {
        for s in qp {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            ls.q_proj_norm = s.q_norm;
            ls.q_k_cosine = s.q_k_cosine;
        }
    }
    // Logit lens stats
    if let Some(ref ll) = internals.logit_lens_stats {
        for s in ll {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            ls.logit_confidence = s.top_confidence;
            ls.logit_top_token = s.top_token;
        }
    }
    // Entropy lens stats
    if let Some(ref el) = internals.entropy_lens_stats {
        for s in el {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            ls.entropy_lens = s.entropy;
            ls.entropy_lens_deriv = s.entropy_derivative;
        }
    }
    // Spectral stats
    if let Some(ref sp) = internals.spectral_stats {
        for s in sp {
            let li = match s.layer_idx { Some(i) => i, None => continue };
            let ls = layer_stats.entry(li).or_insert_with(|| TtLayerStat {
                mean: 0.0, max: 0.0, zone: zone_for_layer(li).to_string(),
                head_count: 0, mean_abs_k: None, mean_abs_v: None,
                std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
            ls.spectral_centroid = s.centroid;
            ls.spectral_bandwidth = s.bandwidth;
            ls.spectral_rolloff = s.rolloff;
        }
    }
}

/// Compute per-turn forward-pass signal aggregates from layer_stats.
/// Returns (attn_entropy, attn_recency, residual_drift, gate_sparsity, decision_depth, entropy_profile_slope).
pub fn aggregate_forward_pass(layer_stats: &HashMap<usize, TtLayerStat>) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    // Attention entropy: mean across layers that have it
    let attn_vals: Vec<f64> = layer_stats.values().filter_map(|s| s.attn_entropy).collect();
    let attn_entropy = if attn_vals.is_empty() { None } else {
        Some(attn_vals.iter().sum::<f64>() / attn_vals.len() as f64)
    };

    // Residual drift: 1.0 - mean(cosine_sim) across layers
    let cos_vals: Vec<f64> = layer_stats.values().filter_map(|s| s.residual_cosine).collect();
    let residual_drift = if cos_vals.is_empty() { None } else {
        Some(1.0 - cos_vals.iter().sum::<f64>() / cos_vals.len() as f64)
    };

    // Gate sparsity: mean across layers
    let gate_vals: Vec<f64> = layer_stats.values().filter_map(|s| s.gate_sparsity).collect();
    let gate_sparsity = if gate_vals.is_empty() { None } else {
        Some(gate_vals.iter().sum::<f64>() / gate_vals.len() as f64)
    };

    // Attn recency: mean recency_ratio across layers (now recovered from attn_stats)
    let recency_vals: Vec<f64> = layer_stats.values().filter_map(|s| s.attn_recency).collect();
    let attn_recency = if recency_vals.is_empty() { None } else {
        Some(recency_vals.iter().sum::<f64>() / recency_vals.len() as f64)
    };

    // Decision depth: earliest layer where logit confidence exceeds 0.5
    // Normalized to [0, 1] where 0 = decided early (recall), 1 = decided late (reasoning)
    let decision_depth = {
        let mut ll_layers: Vec<(usize, f64)> = layer_stats.iter()
            .filter_map(|(&li, s)| s.logit_confidence.map(|c| (li, c)))
            .collect();
        if ll_layers.is_empty() {
            None
        } else {
            ll_layers.sort_by_key(|(li, _)| *li);
            let max_layer = ll_layers.last().map(|(li, _)| *li).unwrap_or(80) as f64;
            let first_confident = ll_layers.iter().find(|(_, c)| *c > 0.5);
            match first_confident {
                Some((li, _)) => Some(*li as f64 / max_layer),
                None => Some(1.0), // never confident = maximum depth
            }
        }
    };

    // Entropy profile slope: linear regression of entropy_lens across layers
    // Steep negative = retrieval (model narrows early), near-zero = reasoning (deliberates throughout)
    let entropy_profile_slope = {
        let mut el_layers: Vec<(f64, f64)> = layer_stats.iter()
            .filter_map(|(&li, s)| s.entropy_lens.map(|e| (li as f64, e)))
            .collect();
        if el_layers.len() < 2 {
            None
        } else {
            el_layers.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            let n = el_layers.len() as f64;
            let sx: f64 = el_layers.iter().map(|(x, _)| x).sum();
            let sy: f64 = el_layers.iter().map(|(_, y)| y).sum();
            let sxy: f64 = el_layers.iter().map(|(x, y)| x * y).sum();
            let sx2: f64 = el_layers.iter().map(|(x, _)| x * x).sum();
            let denom = n * sx2 - sx * sx;
            if denom.abs() < 1e-12 {
                None
            } else {
                Some((n * sxy - sx * sy) / denom)
            }
        }
    };

    // Spectral complexity: mean(centroid * bandwidth) across layers
    let spectral_vals: Vec<f64> = layer_stats.values()
        .filter_map(|s| match (s.spectral_centroid, s.spectral_bandwidth) {
            (Some(c), Some(b)) => Some(c * b),
            _ => None,
        })
        .collect();
    let spectral_complexity = if spectral_vals.is_empty() { None } else {
        Some(spectral_vals.iter().sum::<f64>() / spectral_vals.len() as f64)
    };

    (attn_entropy, attn_recency, residual_drift, gate_sparsity, decision_depth, entropy_profile_slope, spectral_complexity)
}

/// Compute enhanced DA using forward pass signals.
/// Falls back to da_raw if no forward pass data is available.
pub fn compute_da_enhanced(
    da_raw: f64,
    signals: &TtTurnSignals,
    weights: &DaWeights,
) -> f64 {
    let mut total_weight = weights.da_raw;
    let mut weighted_sum = da_raw * weights.da_raw;

    if let Some(ae) = signals.attn_entropy {
        // Normalize attention entropy: typical range 0-5 nats → 0-1
        let norm = (ae / 5.0).clamp(0.0, 1.0);
        weighted_sum += norm * weights.attn_entropy;
        total_weight += weights.attn_entropy;
    }

    if let Some(rd) = signals.residual_drift {
        // Already 0-1 range (1 - cosine_sim)
        weighted_sum += rd.clamp(0.0, 1.0) * weights.residual_drift;
        total_weight += weights.residual_drift;
    }

    if let Some(gs) = signals.gate_sparsity {
        // Gate sparsity typically 0.5-0.9, normalize to 0-1
        let norm = ((gs - 0.5) / 0.4).clamp(0.0, 1.0);
        weighted_sum += norm * weights.gate_sparsity;
        total_weight += weights.gate_sparsity;
    }

    // Novelty is always available
    weighted_sum += signals.novelty * weights.novelty;
    total_weight += weights.novelty;

    if total_weight > 0.0 { weighted_sum / total_weight } else { da_raw }
}

/// Extract zone summary from token-level zone_signals, averaging across tokens.
pub fn extract_zone_summary(tokens: &[RawToken], internals: Option<&RawInternals>) -> HashMap<String, f64> {
    let mut zone_summary: HashMap<String, f64> = HashMap::new();

    if !tokens.is_empty() {
        let mut zone_accum: HashMap<String, Vec<f64>> = HashMap::new();
        for tok in tokens {
            if let Some(enh) = &tok.enhanced {
                if let Some(zs) = &enh.zone_signals {
                    for (zname, zval) in zs {
                        zone_accum.entry(zname.clone()).or_default().push(*zval);
                    }
                }
            }
        }
        for (zname, vals) in &zone_accum {
            zone_summary.insert(
                zname.clone(),
                vals.iter().sum::<f64>() / vals.len() as f64,
            );
        }
    }

    // Fallback to top-level zone_summary
    if zone_summary.is_empty() {
        if let Some(int) = internals {
            if let Some(zs) = &int.zone_summary {
                zone_summary = zs.clone();
            }
        }
    }

    zone_summary
}

/// Build a TtTurnData from a server response, unifying MLX and gemma.cpp signal sources.
///
/// Signal source priority:
/// 1. `internals.tokens` (MLX per-token data) — highest fidelity
/// 2. `choices[0].logprobs` (OpenAI standard) — synthesize per-token entropy/confidence
/// 3. `internals.layer_stats` + `internals.head_signals` — KV cache data (gemma.cpp fork)
/// 4. `internals.zone_summary` — pre-aggregated zone means
///
/// All sources are merged: per-token data feeds novelty/entropy/confidence,
/// layer data feeds DA/quality/coherence, zone_summary is computed if missing.
pub fn build_turn_data(
    turn_idx: usize,
    prompt: &str,
    resp: &RawResponse,
    elapsed: f64,
) -> TtTurnData {
    let text = resp
        .choices
        .first()
        .map(|c| c.message.content.clone())
        .unwrap_or_default();

    let internals = resp.internals.as_ref();

    // ── Per-token data: prefer internals.tokens, fall back to logprobs ──
    let tokens_data = internals.and_then(|i| i.tokens.as_ref());
    let has_internal_tokens = tokens_data.map_or(false, |t| !t.is_empty());

    let synthesized;
    let tokens_slice: &[RawToken] = if has_internal_tokens {
        tokens_data.unwrap().as_slice()
    } else if let Some(choice) = resp.choices.first() {
        if let Some(ref lp_wrapper) = choice.logprobs {
            if let Some(ref content) = lp_wrapper.content {
                if !content.is_empty() {
                    synthesized = tokens_from_logprobs(content);
                    synthesized.as_slice()
                } else {
                    &[]
                }
            } else {
                &[]
            }
        } else {
            &[]
        }
    } else {
        &[]
    };

    // ── Zone summary: per-token zone_signals > top-level > computed ──
    let mut zone_summary = extract_zone_summary(tokens_slice, internals);

    // ── Layer stats: per-token heads > merged layer+heads > raw layers ──
    let mut layer_stats = aggregate_head_signals(tokens_slice);

    if layer_stats.is_empty() {
        if let Some(int) = internals {
            // Merge raw layer_stats with top-level head_signals (gemma.cpp path)
            match (&int.layer_stats, &int.head_signals) {
                (Some(raw_layers), Some(head_sigs)) if !head_sigs.is_empty() => {
                    layer_stats = merge_layer_and_head_signals(raw_layers, head_sigs);
                }
                (Some(raw_layers), _) => {
                    layer_stats = build_layer_stats_from_raw(raw_layers);
                }
                _ => {}
            }
        }
    }

    // Merge forward pass signal data into layer_stats
    if let Some(int) = internals {
        merge_forward_pass_signals(&mut layer_stats, int);
    }

    // Capture before layer_stats is moved into the returned struct — this is the
    // ground truth for whether the server actually returned any usable signal
    // data at all (vs. a stock server that returns no `internals` block).
    let layer_stats_is_empty = layer_stats.is_empty();

    // Compute zone_summary from layer_stats if not provided by server
    if zone_summary.is_empty() && !layer_stats.is_empty() {
        zone_summary = zone_summary_from_layers(&layer_stats);
    }

    let novelty = compute_novelty(tokens_slice);

    // Forward pass signal aggregates
    let (attn_entropy, attn_recency, residual_drift, gate_sparsity, decision_depth, entropy_profile_slope, spectral_complexity) =
        aggregate_forward_pass(&layer_stats);

    // Raw zone signals — no sigmoid, no weighted sum
    let da = compute_da_raw(&layer_stats);
    let quality = da;
    let coherence = zone_mean_from_layers(&layer_stats, 20, 50);

    let (avg_entropy, avg_confidence) = if !tokens_slice.is_empty() {
        let n = tokens_slice.len() as f64;
        (
            tokens_slice.iter().map(|t| t.entropy.unwrap_or(0.0)).sum::<f64>() / n,
            tokens_slice.iter().map(|t| t.confidence.unwrap_or(0.0)).sum::<f64>() / n,
        )
    } else {
        (0.0, 0.0)
    };

    let mut tps = resp
        .speculative
        .as_ref()
        .and_then(|s| s.tokens_per_second)
        .unwrap_or(0.0);
    if tps == 0.0 {
        let comp_tokens = resp
            .usage
            .as_ref()
            .and_then(|u| u.completion_tokens)
            .unwrap_or(0);
        tps = if elapsed > 0.0 {
            comp_tokens as f64 / elapsed
        } else {
            0.0
        };
    }

    TtTurnData {
        turn_idx,
        prompt: prompt.to_string(),
        response: text,
        signals: TtTurnSignals {
            zone_summary,
            quality,
            novelty,
            coherence,
            entropy: avg_entropy,
            confidence: avg_confidence,
            attn_entropy,
            attn_recency,
            residual_drift,
            gate_sparsity,
            decision_depth,
            entropy_profile_slope,
            spectral_complexity,
        },
        layer_stats,
        da,
        da_z: 0.0, // Computed by caller with session stats
        timestamp: Local::now().to_rfc3339(),
        elapsed: (elapsed * 100.0).round() / 100.0,
        tokens_per_second: (tps * 10.0).round() / 10.0,
        // Honest flag: true only if the server actually returned usable per-layer
        // signal data. If layer_stats ended up empty, every number above (da,
        // quality, coherence, zone_summary) is a hardcoded fallback, not a
        // measurement — do not let the UI present it as real.
        signals_available: !layer_stats_is_empty,
    }
}

// ── Session state ────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Configurable LoRA training parameters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingConfig {
    pub learning_rate: f64,
    pub iterations: u32,
    pub batch_size: u32,
    pub lora_rank: u32,
    pub lora_alpha: f64,
    pub lora_dropout: f64,
    pub lora_layers: u32,
    pub max_seq_length: u32,
    pub weight_decay: f64,
    #[serde(default)]
    pub use_zone_scaling: bool,
    #[serde(default)]
    pub zone_scales: Option<ZoneScales>,
    #[serde(default)]
    pub base_adapter: Option<String>,
}

/// Per-zone weight scaling factors for training.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneScales {
    #[serde(default = "default_scale")]
    pub glu: f64,
    #[serde(default = "default_scale")]
    pub gaba: f64,
    #[serde(default = "default_scale")]
    pub ach: f64,
    #[serde(default = "default_scale")]
    pub ne: f64,
    #[serde(default = "default_scale")]
    pub da: f64,
}

fn default_scale() -> f64 { 1.0 }

impl Default for ZoneScales {
    fn default() -> Self {
        Self { glu: 1.0, gaba: 1.0, ach: 1.0, ne: 1.0, da: 1.0 }
    }
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            learning_rate: 1e-4,
            iterations: 100,
            batch_size: 4,
            lora_rank: 16,
            lora_alpha: 32.0,
            lora_dropout: 0.0,
            lora_layers: 16,
            max_seq_length: 2048,
            weight_decay: 0.9,
            use_zone_scaling: false,
            zone_scales: None,
            base_adapter: None,
        }
    }
}

// ── Signal extraction configuration ──────────────────────────────────

/// Granular control over what signal data is extracted per turn.
/// Each field maps to a request parameter sent to the inference server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalConfig {
    /// Extract KV cache signals at all (gates everything below).
    pub kv_cache: bool,
    /// Server-side granularity: "zones" (layer-level) or "heads" (per-head).
    pub signal_mode: String,
    /// Request per-token logprobs for entropy/confidence computation.
    pub logprobs: bool,
    /// Number of top logprob candidates per token (1-20). More = finer entropy.
    pub top_logprobs: u8,
    /// Sample every Nth layer (1 = all, 2 = every other, 4 = every 4th).
    /// Sent as `kv_layer_step` to gemma.cpp fork. MLX ignores it.
    pub layer_step: u8,
    /// Max floats to dequantize per tensor (0 = server default, e.g. 512K).
    /// Sent as `kv_sample_cap` to gemma.cpp fork. MLX ignores it.
    pub tensor_cap: u32,
    // Forward pass signal extraction flags
    #[serde(default)]
    pub attention: bool,
    #[serde(default)]
    pub residual: bool,
    #[serde(default)]
    pub gate: bool,
    #[serde(default)]
    pub rmsnorm: bool,
    #[serde(default)]
    pub q_proj: bool,
    #[serde(default)]
    pub logit_lens: bool,
    #[serde(default)]
    pub entropy_lens: bool,
    #[serde(default)]
    pub spectral: bool,
    /// How much data per signal (depth axis). Orthogonal to breadth (which signals).
    #[serde(default)]
    pub depth: ExtractionDepth,
}

impl Default for SignalConfig {
    fn default() -> Self {
        Self::standard()
    }
}

/// Preset names for convenience in the frontend.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SignalLevel {
    Minimal,
    Light,
    Standard,
    Full,
    Research,
    Custom,
}

impl Default for SignalLevel {
    fn default() -> Self {
        SignalLevel::Standard
    }
}

/// Controls how much data per signal is extracted (depth axis).
/// Orthogonal to SignalLevel (breadth axis — which signals).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ExtractionDepth {
    /// Zone aggregates only (~180 scalars)
    Zones,
    /// Per-layer summary stats (~1,920 scalars) — current default
    Summary,
    /// Per-layer + per-head (~5,120 scalars) — requires server support
    Heads,
    /// Summary + sampled raw values (~20K-80K values) — requires server support
    Sampled,
    /// Full raw tensor dump (~1M-28M values) — requires server support
    Raw,
}

impl Default for ExtractionDepth {
    fn default() -> Self {
        ExtractionDepth::Summary
    }
}

impl SignalConfig {
    const NO_FWD: (bool, bool, bool, bool, bool, bool, bool, bool) = (false, false, false, false, false, false, false, false);

    pub fn minimal() -> Self {
        Self {
            kv_cache: false,
            signal_mode: "zones".into(),
            logprobs: false,
            top_logprobs: 0,
            layer_step: 1,
            tensor_cap: 0,
            attention: false, residual: false, gate: false,
            rmsnorm: false, q_proj: false, logit_lens: false,
            entropy_lens: false, spectral: false,
            depth: ExtractionDepth::default(),
        }
    }

    pub fn light() -> Self {
        Self {
            kv_cache: true,
            signal_mode: "zones".into(),
            logprobs: false,
            top_logprobs: 0,
            layer_step: 1,
            tensor_cap: 0,
            attention: false, residual: false, gate: false,
            rmsnorm: false, q_proj: false, logit_lens: false,
            entropy_lens: false, spectral: false,
            depth: ExtractionDepth::default(),
        }
    }

    pub fn standard() -> Self {
        Self {
            kv_cache: true,
            signal_mode: "zones".into(),
            logprobs: true,
            top_logprobs: 5,
            layer_step: 1,
            tensor_cap: 0,
            attention: true, residual: true, gate: false,
            rmsnorm: false, q_proj: false, logit_lens: false,
            entropy_lens: true, spectral: false,
            depth: ExtractionDepth::default(),
        }
    }

    pub fn full() -> Self {
        Self {
            kv_cache: true,
            signal_mode: "heads".into(),
            logprobs: true,
            top_logprobs: 10,
            layer_step: 1,
            tensor_cap: 0,
            attention: true, residual: true, gate: true,
            rmsnorm: true, q_proj: true, logit_lens: false,
            entropy_lens: true, spectral: true,
            depth: ExtractionDepth::default(),
        }
    }

    pub fn research() -> Self {
        Self {
            kv_cache: true,
            signal_mode: "heads".into(),
            logprobs: true,
            top_logprobs: 10,
            layer_step: 1,
            tensor_cap: 0,
            attention: true, residual: true, gate: true,
            rmsnorm: true, q_proj: true, logit_lens: true,
            entropy_lens: true, spectral: true,
            depth: ExtractionDepth::default(),
        }
    }

    pub fn from_preset(level: &SignalLevel) -> Self {
        match level {
            SignalLevel::Minimal => Self::minimal(),
            SignalLevel::Light => Self::light(),
            SignalLevel::Standard => Self::standard(),
            SignalLevel::Full => Self::full(),
            SignalLevel::Research => Self::research(),
            SignalLevel::Custom => Self::standard(),
        }
    }

    fn fwd_tuple(&self) -> (bool, bool, bool, bool, bool, bool, bool, bool) {
        (self.attention, self.residual, self.gate, self.rmsnorm, self.q_proj, self.logit_lens, self.entropy_lens, self.spectral)
    }

    /// Which preset does this config match, if any?
    pub fn matching_preset(&self) -> SignalLevel {
        if !self.kv_cache && !self.logprobs && self.fwd_tuple() == Self::NO_FWD {
            return SignalLevel::Minimal;
        }
        if self.kv_cache && !self.logprobs && self.signal_mode == "zones"
            && self.fwd_tuple() == Self::NO_FWD
        {
            return SignalLevel::Light;
        }
        if self.kv_cache
            && self.logprobs
            && self.top_logprobs == 5
            && self.signal_mode == "zones"
            && self.layer_step == 1
            && self.tensor_cap == 0
            && self.fwd_tuple() == (true, true, false, false, false, false, true, false)
        {
            return SignalLevel::Standard;
        }
        if self.kv_cache
            && self.logprobs
            && self.top_logprobs == 10
            && self.signal_mode == "heads"
            && self.layer_step == 1
            && self.tensor_cap == 0
            && self.fwd_tuple() == (true, true, true, true, true, false, true, true)
        {
            return SignalLevel::Full;
        }
        if self.kv_cache
            && self.logprobs
            && self.top_logprobs == 10
            && self.signal_mode == "heads"
            && self.layer_step == 1
            && self.tensor_cap == 0
            && self.fwd_tuple() == (true, true, true, true, true, true, true, true)
        {
            return SignalLevel::Research;
        }
        SignalLevel::Custom
    }
}

pub struct TorchTunerSession {
    pub session_id: String,
    pub threshold: f64,
    pub turns: Vec<TtTurnData>,
    pub messages: Vec<ChatMessage>,
    pub model_name: Option<String>,
    pub trained: bool,
    pub connected: bool,
    pub server_url: String,
    pub training_config: TrainingConfig,
    pub auto_train: bool,
    pub auto_train_threshold: usize, // auto-train after N high-DA turns
    pub da_config: DaConfig,
    pub da_stats: SessionStats,
    pub zones: Vec<ZoneDef>,
    pub signal_config: SignalConfig,
}

impl TorchTunerSession {
    pub fn new() -> Self {
        let session_id = format!("socratic-{}", &uuid::Uuid::new_v4().to_string()[..12]);
        Self {
            session_id,
            threshold: 0.10,
            turns: Vec::new(),
            messages: Vec::new(),
            model_name: None,
            trained: false,
            connected: false,
            server_url: format!("http://{}:{}", crate::mlx::MLX_SERVER_HOST, crate::mlx::SOCRATIC_SERVER_PORT),
            training_config: TrainingConfig::default(),
            auto_train: false,
            auto_train_threshold: 5,
            da_config: DaConfig::default(),
            da_stats: SessionStats::new(),
            zones: ZoneDef::defaults(),
            signal_config: SignalConfig::default(),
        }
    }
}

pub struct TorchTunerState {
    pub session: Mutex<TorchTunerSession>,
}

impl TorchTunerState {
    pub fn new() -> Self {
        Self {
            session: Mutex::new(TorchTunerSession::new()),
        }
    }
}

// ── Tests ────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_stats_welford() {
        let mut stats = SessionStats::new();
        stats.update(0.05);
        stats.update(0.03);
        stats.update(0.07);
        assert_eq!(stats.count, 3);
        assert!((stats.mean - 0.05).abs() < 1e-10);
        assert!(stats.stddev() > 0.0);
        // z-score of the mean should be ~0
        assert!(stats.z_score(0.05).abs() < 1e-10);
        // z-score of a high value should be positive
        assert!(stats.z_score(0.10) > 0.0);
    }

    #[test]
    fn test_session_stats_single_value() {
        let mut stats = SessionStats::new();
        stats.update(0.05);
        // With 1 sample, stddev is 0, z-score should be 0
        assert_eq!(stats.z_score(0.10), 0.0);
    }

    #[test]
    fn test_compute_da_raw() {
        let mut layer_stats = HashMap::new();
        for i in 70..80 {
            layer_stats.insert(i, TtLayerStat {
                mean: 0.05,
                max: 0.1,
                zone: "DA".into(),
                head_count: 1,
                mean_abs_k: Some(0.05),
                mean_abs_v: Some(0.05),
                std_dev: None,
                sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
        }
        let da = compute_da_raw(&layer_stats);
        assert!((da - 0.05).abs() < 1e-10);
    }

    #[test]
    fn test_zone_mean_from_layers() {
        let mut layer_stats = HashMap::new();
        for i in 20..50 {
            layer_stats.insert(i, TtLayerStat {
                mean: 0.03,
                max: 0.06,
                zone: "ACh".into(),
                head_count: 1,
                mean_abs_k: Some(0.03),
                mean_abs_v: Some(0.03),
                std_dev: None,
                sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
        }
        let ach = zone_mean_from_layers(&layer_stats, 20, 50);
        assert!((ach - 0.03).abs() < 1e-10);
    }

    #[test]
    fn test_compute_novelty_empty() {
        assert_eq!(compute_novelty(&[]), 0.0);
    }

    #[test]
    fn test_compute_novelty_uniform() {
        // All same entropy → variance=0 → novelty=0
        let tokens: Vec<RawToken> = (0..5)
            .map(|_| RawToken {
                entropy: Some(0.5),
                confidence: None,
                enhanced: None,
            })
            .collect();
        assert_eq!(compute_novelty(&tokens), 0.0);
    }

    #[test]
    fn test_compute_novelty_varied() {
        let tokens = vec![
            RawToken { entropy: Some(0.1), confidence: None, enhanced: None },
            RawToken { entropy: Some(0.9), confidence: None, enhanced: None },
        ];
        let nov = compute_novelty(&tokens);
        // CV(0.1, 0.9) = 0.4/0.5 = 0.8 — passthrough, no clamp
        assert!(nov > 0.0);
    }

    #[test]
    fn test_aggregate_head_signals_empty() {
        let result = aggregate_head_signals(&[]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_aggregate_head_signals_basic() {
        let tokens = vec![RawToken {
            entropy: None,
            confidence: None,
            enhanced: Some(RawEnhanced {
                head_signals: Some(vec![
                    RawHeadSignal {
                        layer_idx: Some(0),
                        mean_activation: Some(0.5),
                        max_activation: Some(0.8),
                        zone: Some("GLU".into()),
                    },
                    RawHeadSignal {
                        layer_idx: Some(0),
                        mean_activation: Some(0.3),
                        max_activation: Some(0.6),
                        zone: Some("GLU".into()),
                    },
                ]),
                zone_signals: None,
            }),
        }];
        let result = aggregate_head_signals(&tokens);
        let layer0 = result.get(&0).unwrap();
        assert!((layer0.mean - 0.4).abs() < 1e-10);
        assert!((layer0.max - 0.8).abs() < 1e-10);
        assert_eq!(layer0.zone, "GLU");
        assert_eq!(layer0.head_count, 2);
    }

    #[test]
    fn test_build_layer_stats_from_raw() {
        let raw = vec![
            RawLayerStat { layer_idx: 0, mean_abs_k: 0.04, mean_abs_v: 0.06, max_abs: 0.12, std_dev: 0.02, sparsity: 0.3 },
            RawLayerStat { layer_idx: 75, mean_abs_k: 0.08, mean_abs_v: 0.10, max_abs: 0.20, std_dev: 0.05, sparsity: 0.1 },
        ];
        let result = build_layer_stats_from_raw(&raw);
        assert_eq!(result.len(), 2);
        let l0 = result.get(&0).unwrap();
        assert!((l0.mean - 0.05).abs() < 1e-10); // (0.04 + 0.06) / 2
        assert_eq!(l0.zone, "GLU");
        assert!(l0.mean_abs_k.is_some());
        let l75 = result.get(&75).unwrap();
        assert!((l75.mean - 0.09).abs() < 1e-10); // (0.08 + 0.10) / 2
        assert_eq!(l75.zone, "DA");
    }

    #[test]
    fn test_zone_for_layer() {
        assert_eq!(zone_for_layer(0), "GLU");
        assert_eq!(zone_for_layer(9), "GLU");
        assert_eq!(zone_for_layer(10), "GABA");
        assert_eq!(zone_for_layer(25), "ACh");
        assert_eq!(zone_for_layer(55), "NE");
        assert_eq!(zone_for_layer(75), "DA");
        assert_eq!(zone_for_layer(80), "?");
    }

    #[test]
    fn test_tokens_from_logprobs_entropy_confidence() {
        let logprobs = vec![
            RawLogprobToken {
                token: Some("hello".into()),
                logprob: Some(-0.1), // confidence = exp(-0.1) ≈ 0.905
                top_logprobs: Some(vec![
                    RawLogprobEntry { token: Some("hello".into()), logprob: Some(-0.1) },
                    RawLogprobEntry { token: Some("hi".into()), logprob: Some(-2.3) },
                    RawLogprobEntry { token: Some("hey".into()), logprob: Some(-3.5) },
                ]),
            },
            RawLogprobToken {
                token: Some("world".into()),
                logprob: Some(-0.5), // confidence = exp(-0.5) ≈ 0.607
                top_logprobs: Some(vec![
                    RawLogprobEntry { token: Some("world".into()), logprob: Some(-0.5) },
                    RawLogprobEntry { token: Some("there".into()), logprob: Some(-1.2) },
                ]),
            },
        ];

        let tokens = tokens_from_logprobs(&logprobs);
        assert_eq!(tokens.len(), 2);

        // Token 0: confidence ≈ exp(-0.1)
        let c0 = tokens[0].confidence.unwrap();
        assert!((c0 - (-0.1f64).exp()).abs() < 1e-6);
        // Token 0: entropy > 0
        let e0 = tokens[0].entropy.unwrap();
        assert!(e0 > 0.0);

        // Token 1: confidence ≈ exp(-0.5)
        let c1 = tokens[1].confidence.unwrap();
        assert!((c1 - (-0.5f64).exp()).abs() < 1e-6);

        // Both tokens should have positive entropy
        let e1 = tokens[1].entropy.unwrap();
        assert!(e1 > 0.0);
    }

    #[test]
    fn test_tokens_from_logprobs_empty() {
        let tokens = tokens_from_logprobs(&[]);
        assert!(tokens.is_empty());
    }

    #[test]
    fn test_zone_summary_from_layers() {
        let mut layer_stats = HashMap::new();
        for i in 0..80 {
            layer_stats.insert(i, TtLayerStat {
                mean: (i as f64 + 1.0) * 0.001,
                max: 0.1,
                zone: zone_for_layer(i).to_string(),
                head_count: 1,
                mean_abs_k: None,
                mean_abs_v: None,
                std_dev: None,
                sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
        }
        let summary = zone_summary_from_layers(&layer_stats);
        assert_eq!(summary.len(), 5);
        assert!(summary.contains_key("GLU"));
        assert!(summary.contains_key("GABA"));
        assert!(summary.contains_key("ACh"));
        assert!(summary.contains_key("NE"));
        assert!(summary.contains_key("DA"));
        // DA zone (70-80) should have higher values than GLU (0-10)
        assert!(summary["DA"] > summary["GLU"]);
    }

    #[test]
    fn test_merge_layer_and_head_signals() {
        let raw_layers = vec![
            RawLayerStat { layer_idx: 0, mean_abs_k: 0.04, mean_abs_v: 0.06, max_abs: 0.12, std_dev: 0.02, sparsity: 0.3 },
            RawLayerStat { layer_idx: 1, mean_abs_k: 0.05, mean_abs_v: 0.07, max_abs: 0.15, std_dev: 0.03, sparsity: 0.2 },
        ];
        let head_signals = vec![
            RawHeadSignal { layer_idx: Some(0), mean_activation: Some(0.03), max_activation: Some(0.08), zone: Some("GLU".into()) },
            RawHeadSignal { layer_idx: Some(0), mean_activation: Some(0.05), max_activation: Some(0.10), zone: Some("GLU".into()) },
            RawHeadSignal { layer_idx: Some(0), mean_activation: Some(0.04), max_activation: Some(0.09), zone: Some("GLU".into()) },
            RawHeadSignal { layer_idx: Some(1), mean_activation: Some(0.06), max_activation: Some(0.12), zone: Some("GLU".into()) },
        ];

        let result = merge_layer_and_head_signals(&raw_layers, &head_signals);
        assert_eq!(result.len(), 2);

        // Layer 0: should have KV stats from raw + head_count from head_signals
        let l0 = result.get(&0).unwrap();
        assert_eq!(l0.head_count, 3);
        assert!(l0.mean_abs_k.is_some());
        assert!((l0.mean_abs_k.unwrap() - 0.04).abs() < 1e-10);

        // Layer 1: 1 head signal
        let l1 = result.get(&1).unwrap();
        assert_eq!(l1.head_count, 1);
    }

    #[test]
    fn test_build_turn_data_logprobs_fallback() {
        // Simulate gemma.cpp response: no internals.tokens, but has logprobs + layer_stats
        let resp = RawResponse {
            choices: vec![RawChoice {
                message: RawMessage { content: "Hello world".into() },
                logprobs: Some(RawLogprobsWrapper {
                    content: Some(vec![
                        RawLogprobToken {
                            token: Some("Hello".into()),
                            logprob: Some(-0.2),
                            top_logprobs: Some(vec![
                                RawLogprobEntry { token: Some("Hello".into()), logprob: Some(-0.2) },
                                RawLogprobEntry { token: Some("Hi".into()), logprob: Some(-1.8) },
                            ]),
                        },
                        RawLogprobToken {
                            token: Some(" world".into()),
                            logprob: Some(-0.5),
                            top_logprobs: Some(vec![
                                RawLogprobEntry { token: Some(" world".into()), logprob: Some(-0.5) },
                                RawLogprobEntry { token: Some(" there".into()), logprob: Some(-1.1) },
                            ]),
                        },
                    ]),
                }),
            }],
            internals: Some(RawInternals {
                tokens: None,
                zone_summary: None,
                layer_stats: Some((0..16).map(|i| RawLayerStat {
                    layer_idx: i * 5,
                    mean_abs_k: 0.04,
                    mean_abs_v: 0.06,
                    max_abs: 0.12,
                    std_dev: 0.02,
                    sparsity: 0.3,
                }).collect()),
                head_signals: None,
                attention_stats: None,
                residual_stats: None,
                gate_stats: None,
                rmsnorm_stats: None,
                q_proj_stats: None,
                logit_lens_stats: None,
                entropy_lens_stats: None,
                spectral_stats: None,
            }),
            usage: Some(RawUsage { completion_tokens: Some(2) }),
            speculative: None,
        };

        let turn = build_turn_data(0, "test", &resp, 1.0);

        // Should have entropy/confidence from logprobs
        assert!(turn.signals.entropy > 0.0, "entropy should be > 0 from logprobs");
        assert!(turn.signals.confidence > 0.0, "confidence should be > 0 from logprobs");
        // Should have novelty from synthesized tokens
        assert!(turn.signals.novelty >= 0.0);
        // Should have zone_summary computed from layer_stats
        assert!(!turn.signals.zone_summary.is_empty(), "zone_summary should be computed from layer_stats");
        // Should have layer_stats
        assert!(!turn.layer_stats.is_empty());
    }

    #[test]
    fn test_merge_forward_pass_signals() {
        let mut layer_stats = HashMap::new();
        for i in 0..5 {
            layer_stats.insert(i, TtLayerStat {
                mean: 0.05, max: 0.1, zone: "GLU".into(), head_count: 1,
                mean_abs_k: None, mean_abs_v: None, std_dev: None, sparsity: None,
                attn_entropy: None, residual_norm: None, residual_cosine: None,
                gate_sparsity: None, rms_scale: None,
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
        }
        let internals = RawInternals {
            tokens: None, zone_summary: None, layer_stats: None, head_signals: None,
            attention_stats: Some(vec![
                RawAttnStat { layer_idx: Some(0), mean_entropy: Some(2.5), max_entropy: Some(4.0), recency_ratio: Some(0.3) },
                RawAttnStat { layer_idx: Some(1), mean_entropy: Some(1.8), max_entropy: Some(3.0), recency_ratio: Some(0.4) },
            ]),
            residual_stats: Some(vec![
                RawResidualStat { layer_idx: Some(0), activation_norm: Some(12.3), cosine_sim: Some(0.95) },
                RawResidualStat { layer_idx: Some(1), activation_norm: Some(11.8), cosine_sim: Some(0.92) },
            ]),
            gate_stats: Some(vec![
                RawGateStat { layer_idx: Some(0), sparsity: Some(0.72), mean_activation: Some(0.03), gate_entropy: Some(1.1) },
            ]),
            rmsnorm_stats: Some(vec![
                RawRmsnormStat { layer_idx: Some(0), rms_pre_attn: Some(12.0), rms_pre_ffn: Some(11.0) },
            ]),
            q_proj_stats: None,
            logit_lens_stats: None,
            entropy_lens_stats: None,
            spectral_stats: None,
        };

        merge_forward_pass_signals(&mut layer_stats, &internals);

        // Layer 0 should have all forward pass signals
        let l0 = layer_stats.get(&0).unwrap();
        assert!((l0.attn_entropy.unwrap() - 2.5).abs() < 1e-10);
        assert!((l0.residual_norm.unwrap() - 12.3).abs() < 1e-10);
        assert!((l0.residual_cosine.unwrap() - 0.95).abs() < 1e-10);
        assert!((l0.gate_sparsity.unwrap() - 0.72).abs() < 1e-10);
        assert!((l0.rms_scale.unwrap() - 11.5).abs() < 1e-10); // (12+11)/2

        // Layer 1 should have attn + residual but not gate/rmsnorm
        let l1 = layer_stats.get(&1).unwrap();
        assert!((l1.attn_entropy.unwrap() - 1.8).abs() < 1e-10);
        assert!((l1.residual_cosine.unwrap() - 0.92).abs() < 1e-10);
        assert!(l1.gate_sparsity.is_none());
        assert!(l1.rms_scale.is_none());

        // Layer 2 should have no forward pass signals
        let l2 = layer_stats.get(&2).unwrap();
        assert!(l2.attn_entropy.is_none());
    }

    #[test]
    fn test_aggregate_forward_pass() {
        let mut layer_stats = HashMap::new();
        for i in 0..3 {
            layer_stats.insert(i, TtLayerStat {
                mean: 0.05, max: 0.1, zone: "GLU".into(), head_count: 1,
                mean_abs_k: None, mean_abs_v: None, std_dev: None, sparsity: None,
                attn_entropy: Some(2.0 + i as f64), // 2, 3, 4
                residual_norm: Some(10.0),
                residual_cosine: Some(0.9),          // drift = 1 - 0.9 = 0.1
                gate_sparsity: Some(0.7),
                rms_scale: Some(11.0),
                q_proj_norm: None, q_k_cosine: None, logit_confidence: None, logit_top_token: None,
                entropy_lens: None, entropy_lens_deriv: None, spectral_centroid: None, spectral_bandwidth: None, spectral_rolloff: None,
                attn_max_entropy: None, attn_recency: None, gate_activation: None, gate_entropy: None,
            });
        }
        let (ae, _ar, rd, gs, _dd, _eps, _sc) = aggregate_forward_pass(&layer_stats);
        assert!((ae.unwrap() - 3.0).abs() < 1e-10); // mean(2,3,4) = 3
        assert!((rd.unwrap() - 0.1).abs() < 1e-10); // 1 - 0.9
        assert!((gs.unwrap() - 0.7).abs() < 1e-10);
    }

    #[test]
    fn test_compute_da_enhanced() {
        let signals = TtTurnSignals {
            zone_summary: HashMap::new(),
            quality: 0.05, novelty: 0.5, coherence: 0.03,
            entropy: 1.0, confidence: 0.8,
            attn_entropy: Some(2.5),     // normalized: 2.5/5 = 0.5
            attn_recency: None,
            residual_drift: Some(0.1),   // already 0-1
            gate_sparsity: Some(0.7),    // normalized: (0.7-0.5)/0.4 = 0.5
            decision_depth: None,
            entropy_profile_slope: None,
            spectral_complexity: None,
        };
        let weights = DaWeights::default();
        let da_raw = 0.05;
        let da_enh = compute_da_enhanced(da_raw, &signals, &weights);
        // All signals present, so all weights count
        // weighted = 0.05*0.3 + 0.5*0.2 + 0.1*0.2 + 0.5*0.15 + 0.5*0.15 = 0.015 + 0.1 + 0.02 + 0.075 + 0.075 = 0.285
        // total_weight = 0.3 + 0.2 + 0.2 + 0.15 + 0.15 = 1.0
        assert!((da_enh - 0.285).abs() < 1e-6);
    }

    #[test]
    fn test_compute_da_enhanced_missing_signals() {
        let signals = TtTurnSignals {
            zone_summary: HashMap::new(),
            quality: 0.05, novelty: 0.3, coherence: 0.03,
            entropy: 1.0, confidence: 0.8,
            attn_entropy: None, attn_recency: None,
            residual_drift: None, gate_sparsity: None,
            decision_depth: None,
            entropy_profile_slope: None,
            spectral_complexity: None,
        };
        let weights = DaWeights::default();
        let da_raw = 0.05;
        let da_enh = compute_da_enhanced(da_raw, &signals, &weights);
        // Only da_raw (0.3) and novelty (0.15) weights apply
        // weighted = 0.05*0.3 + 0.3*0.15 = 0.015 + 0.045 = 0.06
        // total_weight = 0.3 + 0.15 = 0.45
        let expected = 0.06 / 0.45;
        assert!((da_enh - expected).abs() < 1e-6);
    }

    #[test]
    fn test_signal_preset_research() {
        let config = SignalConfig::research();
        assert!(config.attention);
        assert!(config.residual);
        assert!(config.gate);
        assert!(config.rmsnorm);
        assert!(config.q_proj);
        assert!(config.logit_lens);
        assert_eq!(config.matching_preset(), SignalLevel::Research);
    }

    #[test]
    fn test_signal_preset_standard_has_attn_residual() {
        let config = SignalConfig::standard();
        assert!(config.attention);
        assert!(config.residual);
        assert!(!config.gate);
        assert!(!config.rmsnorm);
        assert!(!config.q_proj);
        assert!(!config.logit_lens);
        assert_eq!(config.matching_preset(), SignalLevel::Standard);
    }

    #[test]
    fn test_signal_preset_full_has_no_logit_lens() {
        let config = SignalConfig::full();
        assert!(config.attention);
        assert!(config.residual);
        assert!(config.gate);
        assert!(config.rmsnorm);
        assert!(config.q_proj);
        assert!(!config.logit_lens);
        assert_eq!(config.matching_preset(), SignalLevel::Full);
    }

    #[test]
    fn test_da_formula_default_is_raw() {
        let config = DaConfig::default();
        assert_eq!(config.formula, DaFormula::Raw);
    }

    #[test]
    fn test_build_turn_data_with_forward_pass() {
        // Response with both layer_stats and forward pass signals
        let resp = RawResponse {
            choices: vec![RawChoice {
                message: RawMessage { content: "test".into() },
                logprobs: None,
            }],
            internals: Some(RawInternals {
                tokens: None,
                zone_summary: None,
                layer_stats: Some((0..80).map(|i| RawLayerStat {
                    layer_idx: i,
                    mean_abs_k: 0.04,
                    mean_abs_v: 0.06,
                    max_abs: 0.12,
                    std_dev: 0.02,
                    sparsity: 0.3,
                }).collect()),
                head_signals: None,
                attention_stats: Some(vec![
                    RawAttnStat { layer_idx: Some(0), mean_entropy: Some(3.0), max_entropy: None, recency_ratio: None },
                    RawAttnStat { layer_idx: Some(40), mean_entropy: Some(2.0), max_entropy: None, recency_ratio: None },
                ]),
                residual_stats: Some(vec![
                    RawResidualStat { layer_idx: Some(0), activation_norm: Some(10.0), cosine_sim: Some(0.85) },
                ]),
                gate_stats: Some(vec![
                    RawGateStat { layer_idx: Some(0), sparsity: Some(0.75), mean_activation: None, gate_entropy: None },
                ]),
                rmsnorm_stats: None,
                q_proj_stats: None,
                logit_lens_stats: None,
                entropy_lens_stats: None,
                spectral_stats: None,
            }),
            usage: None,
            speculative: None,
        };

        let turn = build_turn_data(0, "test", &resp, 1.0);

        // Forward pass aggregates should be present
        assert!(turn.signals.attn_entropy.is_some(), "attn_entropy should be computed");
        assert!((turn.signals.attn_entropy.unwrap() - 2.5).abs() < 1e-10); // mean(3, 2)
        assert!(turn.signals.residual_drift.is_some(), "residual_drift should be computed");
        assert!((turn.signals.residual_drift.unwrap() - 0.15).abs() < 1e-10); // 1 - 0.85
        assert!(turn.signals.gate_sparsity.is_some(), "gate_sparsity should be computed");

        // Layer-level forward pass data should be merged
        let l0 = turn.layer_stats.get(&0).unwrap();
        assert!(l0.attn_entropy.is_some());
        assert!(l0.residual_cosine.is_some());
        assert!(l0.gate_sparsity.is_some());
    }
}
