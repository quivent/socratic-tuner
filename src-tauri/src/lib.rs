//! Socratic Tuner - Desktop application for Socratic finetuning
//!
//! This crate provides the Tauri backend for the Socratic Tuner application.

pub mod adapter;
pub mod commands;
pub mod db;
pub mod generation;
pub mod memory;
pub mod mlx;
pub mod python;
pub mod signal_tracker;
pub mod signals;
pub mod speculative;

use commands::AppState;
use db::Database;
use mlx::MLXManager;
use python::PythonManager;
use signal_tracker::SignalTracker;
use std::sync::Mutex;

/// Create and configure the Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Determine data directory for app storage
    // Uses SOCRATIC_DATA_PATH env var, or defaults to ~/.socratic-tuner
    let data_dir = std::env::var("SOCRATIC_DATA_PATH").unwrap_or_else(|_| {
        std::env::var("HOME")
            .map(|h| format!("{}/.socratic-tuner", h))
            .unwrap_or_else(|_| ".socratic-tuner".to_string())
    });

    // Initialize database
    std::fs::create_dir_all(&data_dir).expect("Failed to create data directory");
    let db_path = format!("{}/socratic_tuner.db", data_dir);
    let db = Database::new(&db_path).expect("Failed to initialize database");

    // Initialize Python manager
    let python = PythonManager::new();

    // Initialize MLX manager
    let mlx = MLXManager::new();

    // Initialize signal tracker
    let signal_tracker = SignalTracker::new();

    // Create shared state
    let state = AppState {
        db: Mutex::new(db),
        python: Mutex::new(python),
        mlx: Mutex::new(mlx),
        signal_tracker: Mutex::new(signal_tracker),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            // Experiment commands
            commands::get_experiment_definitions,
            commands::create_experiment,
            commands::list_experiments,
            commands::update_experiment,
            // Discourse commands
            commands::create_discourse,
            commands::list_discourses,
            commands::get_discourse_turns,
            // Generation commands
            commands::send_prompt,
            // Adapter commands
            commands::list_adapters,
            commands::save_adapter,
            commands::load_adapter,
            commands::get_adapter_stats,
            commands::export_adapter,
            commands::get_adapter_lineage,
            commands::set_adapter_parent,
            commands::migrate_adapter_to_safetensors,
            commands::batch_migrate_adapters,
            // Document commands
            commands::list_research_docs,
            commands::read_document,
            // Python commands
            commands::get_python_status,
            commands::start_python_backend,
            commands::stop_python_backend,
            // Inference engine commands
            commands::get_inference_status,
            commands::start_inference_server,
            commands::stop_inference_server,
            commands::load_model,
            commands::unload_model,
            // Speculative decoding commands
            commands::enable_speculative_decoding,
            commands::disable_speculative_decoding,
            commands::get_speculative_config,
            commands::get_speculative_stats,
            commands::get_speculative_signals,
            commands::set_speculation_length,
            commands::set_kl_as_dopamine,
            // Training / Consolidation commands
            commands::get_training_config,
            commands::set_training_config,
            commands::set_nt_weights,
            commands::set_consolidation_mode,
            commands::set_learning_phase,
            commands::trigger_consolidation,
            commands::is_consolidation_running,
            // Steering vector commands
            commands::extract_steering_vector,
            commands::apply_steering_vector,
            commands::remove_steering_vector,
            // Episodic memory commands
            commands::store_turn_memory,
            commands::retrieve_memories,
            commands::get_memory_stats,
            commands::format_memory_context,
            commands::check_embedding_server,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
