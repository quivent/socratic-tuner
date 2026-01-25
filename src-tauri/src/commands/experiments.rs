//! Experiment and Discourse commands

use serde::Serialize;
use tauri::State;

use crate::db::{Discourse, Experiment, Turn};
use super::AppState;

/// List of available V7/V8 experiments
#[derive(Debug, Clone, Serialize)]
pub struct ExperimentDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub signals: Vec<String>,
}

#[tauri::command]
pub fn get_experiment_definitions() -> Vec<ExperimentDefinition> {
    vec![
        // V8 Concept-Boundary Experiments
        ExperimentDefinition {
            id: "V8_EXP_1".into(),
            name: "Concept Detection Validation".into(),
            description:
                "Validate concept boundary detection from attention patterns (>80% F1 score)".into(),
            category: "v8-concept".into(),
            signals: vec!["attention".into(), "concept_boundary".into()],
        },
        ExperimentDefinition {
            id: "V8_EXP_2".into(),
            name: "Per-Head vs Per-Layer Comparison".into(),
            description:
                "Compare 5120 per-head signals to V7 80 per-layer signals for credit assignment"
                    .into(),
            category: "v8-concept".into(),
            signals: vec!["per_head_firing".into()],
        },
        ExperimentDefinition {
            id: "V8_EXP_3".into(),
            name: "GABA Gate Validation".into(),
            description:
                "Test negative GABA delta as consolidation gate (2x retention for passed concepts)"
                    .into(),
            category: "v8-concept".into(),
            signals: vec!["gaba".into(), "concept_boundary".into()],
        },
        ExperimentDefinition {
            id: "V8_EXP_4".into(),
            name: "Full Hebbian + Neuromodulation Stack".into(),
            description: "Complete DA × NE × activation with GABA gating at concept boundaries"
                .into(),
            category: "v8-concept".into(),
            signals: vec![
                "dopamine".into(),
                "ne".into(),
                "gaba".into(),
                "hebbian".into(),
            ],
        },
        // V7 Neurotransmitter Experiments (1-10)
        ExperimentDefinition {
            id: "V7_EXP_1".into(),
            name: "Baseline Comparison".into(),
            description: "Establish baseline metrics with V6 10x adapter".into(),
            category: "neurotransmitter".into(),
            signals: vec!["glutamate".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_2".into(),
            name: "GABA Saturation".into(),
            description: "Diminishing returns for high-activity parameters".into(),
            category: "neurotransmitter".into(),
            signals: vec!["gaba".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_3".into(),
            name: "Dopamine Novelty".into(),
            description: "Weight turns by novelty/surprise".into(),
            category: "neurotransmitter".into(),
            signals: vec!["dopamine".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_5".into(),
            name: "Acetylcholine Attention".into(),
            description: "Use attention patterns for connectivity".into(),
            category: "neurotransmitter".into(),
            signals: vec!["ach".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_6".into(),
            name: "Norepinephrine Noise Filter".into(),
            description: "Adaptive threshold for signal clarity".into(),
            category: "neurotransmitter".into(),
            signals: vec!["ne".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_10".into(),
            name: "Full Neurotransmitter Stack".into(),
            description: "All systems working together".into(),
            category: "neurotransmitter".into(),
            signals: vec![
                "glutamate".into(),
                "gaba".into(),
                "dopamine".into(),
                "ne".into(),
                "ach".into(),
                "serotonin".into(),
            ],
        },
        // Thermal Experiments (11-20)
        ExperimentDefinition {
            id: "V7_EXP_11".into(),
            name: "Hot-Cool Phase Separation".into(),
            description: "Separate encoding and consolidation phases".into(),
            category: "thermal".into(),
            signals: vec!["glutamate".into(), "gaba".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_12".into(),
            name: "DA Derivative + NE Amplitude".into(),
            description: "Combine improvement rate with signal strength".into(),
            category: "thermal".into(),
            signals: vec!["dopamine".into(), "ne".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_17".into(),
            name: "Full Thermal Cycle".into(),
            description: "Complete hot->cool cycle with all signals".into(),
            category: "thermal".into(),
            signals: vec![
                "glutamate".into(),
                "gaba".into(),
                "dopamine".into(),
                "ne".into(),
                "ach".into(),
                "serotonin".into(),
            ],
        },
        ExperimentDefinition {
            id: "V7_EXP_18".into(),
            name: "Interference Test".into(),
            description: "Test memory persistence against interference".into(),
            category: "thermal".into(),
            signals: vec!["gaba".into(), "serotonin".into()],
        },
        // Phase-Separated Experiments (21-28)
        ExperimentDefinition {
            id: "V7_EXP_21".into(),
            name: "Three-Phase Learning".into(),
            description: "Encoding -> Evaluation -> Consolidation".into(),
            category: "phase-separated".into(),
            signals: vec!["glutamate".into(), "dopamine".into(), "gaba".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_22".into(),
            name: "Dopamine-Weighted Consolidation".into(),
            description: "Weight by improvement trajectory".into(),
            category: "phase-separated".into(),
            signals: vec!["dopamine".into()],
        },
        ExperimentDefinition {
            id: "V7_EXP_26".into(),
            name: "Full Signal Integration".into(),
            description: "Complete model with phase separation".into(),
            category: "phase-separated".into(),
            signals: vec![
                "glutamate".into(),
                "gaba".into(),
                "dopamine".into(),
                "ne".into(),
                "ach".into(),
                "serotonin".into(),
            ],
        },
        ExperimentDefinition {
            id: "V7_EXP_28".into(),
            name: "Dopamine Prediction Error".into(),
            description: "Weight by surprise (actual - expected)".into(),
            category: "phase-separated".into(),
            signals: vec!["dopamine".into()],
        },
    ]
}

#[tauri::command]
pub fn create_experiment(
    state: State<AppState>,
    name: String,
    description: String,
    experiment_type: String,
    config: String,
) -> Result<Experiment, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_experiment(&name, &description, &experiment_type, &config)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_experiments(state: State<AppState>) -> Result<Vec<Experiment>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_experiments().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_experiment(
    state: State<AppState>,
    id: String,
    status: String,
    results: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_experiment_status(&id, &status, results.as_deref())
        .map_err(|e| e.to_string())
}

// Discourse commands

#[tauri::command]
pub fn create_discourse(
    state: State<AppState>,
    name: String,
    experiment_id: Option<String>,
) -> Result<Discourse, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_discourse(&name, experiment_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_discourses(state: State<AppState>) -> Result<Vec<Discourse>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_discourses().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_discourse_turns(
    state: State<AppState>,
    discourse_id: String,
) -> Result<Vec<Turn>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_turns(&discourse_id).map_err(|e| e.to_string())
}
