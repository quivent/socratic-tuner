//! Zone mapping and zone-level signals
//!
//! Defines the mapping from transformer layers to neurotransmitter zones
//! and the aggregated zone signals.

use serde::{Deserialize, Serialize};

/// Layer ranges for signal extraction (configurable per model size)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerMapping {
    pub total_layers: usize,

    // Biological frame zones
    pub glu_start: usize,    pub glu_end: usize,    // Glutamate
    pub gaba_start: usize,   pub gaba_end: usize,   // GABA
    pub ach_start: usize,    pub ach_end: usize,    // Acetylcholine
    pub ne_start: usize,     pub ne_end: usize,     // Norepinephrine
    pub da_start: usize,     pub da_end: usize,     // Dopamine

    // Thermodynamic frame zones
    pub hot_start: usize,    pub hot_end: usize,    // Heat input zone
    pub warm_start: usize,   pub warm_end: usize,   // Cooling zone
    pub cool_start: usize,   pub cool_end: usize,   // Work output zone

    // Topological frame zones
    pub expand_start: usize, pub expand_end: usize, // Expansion zone
    pub contract_start: usize, pub contract_end: usize, // Contraction zone
}

impl LayerMapping {
    /// Create layer mapping for Llama 3.3 70B (80 layers)
    pub fn llama_70b() -> Self {
        Self {
            total_layers: 80,
            glu_start: 0,    glu_end: 10,
            gaba_start: 10,  gaba_end: 20,
            ach_start: 20,   ach_end: 50,
            ne_start: 50,    ne_end: 70,
            da_start: 70,    da_end: 80,
            hot_start: 0,    hot_end: 20,
            warm_start: 20,  warm_end: 60,
            cool_start: 60,  cool_end: 80,
            expand_start: 0,     expand_end: 27,
            contract_start: 53,  contract_end: 80,
        }
    }

    /// Create layer mapping for Llama 3.2 8B (32 layers)
    pub fn llama_8b() -> Self {
        Self {
            total_layers: 32,
            glu_start: 0,    glu_end: 4,
            gaba_start: 4,   gaba_end: 8,
            ach_start: 8,    ach_end: 20,
            ne_start: 20,    ne_end: 28,
            da_start: 28,    da_end: 32,
            hot_start: 0,    hot_end: 8,
            warm_start: 8,   warm_end: 24,
            cool_start: 24,  cool_end: 32,
            expand_start: 0,     expand_end: 11,
            contract_start: 21,  contract_end: 32,
        }
    }

    /// Create layer mapping for any model size using proportional scaling
    pub fn from_layer_count(n: usize) -> Self {
        Self {
            total_layers: n,
            glu_start: 0,                    glu_end: n / 8,
            gaba_start: n / 8,               gaba_end: n / 4,
            ach_start: n / 4,                ach_end: (5 * n) / 8,
            ne_start: (5 * n) / 8,           ne_end: (7 * n) / 8,
            da_start: (7 * n) / 8,           da_end: n,
            hot_start: 0,                    hot_end: n / 4,
            warm_start: n / 4,               warm_end: (3 * n) / 4,
            cool_start: (3 * n) / 4,         cool_end: n,
            expand_start: 0,                 expand_end: n / 3,
            contract_start: (2 * n) / 3,     contract_end: n,
        }
    }

    /// Print layer mapping as a table
    pub fn to_table(&self) -> String {
        format!(
            r#"Layer Mapping ({} layers)
=====================================
BIOLOGICAL FRAME (Neurotransmitter):
  GLU  (Glutamate):     {:>3}-{:<3}
  GABA (Inhibition):    {:>3}-{:<3}
  ACh  (Acetylcholine): {:>3}-{:<3}
  NE   (Norepinephrine):{:>3}-{:<3}
  DA   (Dopamine):      {:>3}-{:<3}

THERMODYNAMIC FRAME (Energy):
  HOT  (Heat input):    {:>3}-{:<3}
  WARM (Cooling):       {:>3}-{:<3}
  COOL (Work output):   {:>3}-{:<3}

TOPOLOGICAL FRAME (Manifold):
  EXPAND   (Spreading):   {:>3}-{:<3}
  CONTRACT (Reduction):   {:>3}-{:<3}
"#,
            self.total_layers,
            self.glu_start, self.glu_end,
            self.gaba_start, self.gaba_end,
            self.ach_start, self.ach_end,
            self.ne_start, self.ne_end,
            self.da_start, self.da_end,
            self.hot_start, self.hot_end,
            self.warm_start, self.warm_end,
            self.cool_start, self.cool_end,
            self.expand_start, self.expand_end,
            self.contract_start, self.contract_end,
        )
    }
}

/// Neurotransmitter zone signals (V8 mapping) - BIOLOGICAL FRAME
///
/// Layer mapping (80-layer model):
/// - glu:  Layers 0-9    (Glutamate - encoding/activation)
/// - gaba: Layers 10-19  (GABA - inhibition/consolidation gate)
/// - ach:  Layers 20-49  (Acetylcholine - attention/focus)
/// - ne:   Layers 50-69  (Norepinephrine - amplification)
/// - da:   Layers 70-79  (Dopamine - reward/improvement)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneSignals {
    /// Glutamate: encoding/activation - sum of mean_abs
    pub glu: f64,
    /// GABA: inhibition - delta (negative = consolidation)
    pub gaba: f64,
    /// Acetylcholine: attention - inverse sparsity
    pub ach: f64,
    /// Norepinephrine: amplification - peak activation
    pub ne: f64,
    /// Dopamine: reward - delta (positive = improvement)
    pub da: f64,
}
