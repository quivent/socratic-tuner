//! Socratic Tuner - Desktop application for Socratic finetuning
//!
//! This crate provides the Tauri backend for the Socratic Tuner application.

pub mod adapter;
pub mod arena;
pub mod commands;
pub mod db;
pub mod emergent;
pub mod generation;
pub mod kv_cache;
pub mod memory;
pub mod minds;
pub mod mlx;
pub mod python;
pub mod signal_tracker;
pub mod signals;
pub mod signals_competition;
pub mod speculative;
pub mod tokenizer;
pub mod training_loop;

use commands::AppState;
use commands::competition::CompetitionState;
use commands::emergent::EmergentState;
use commands::kv_cache::KVCacheState;
use db::Database;
use mlx::MLXManager;
use python::PythonManager;
use signal_tracker::SignalTracker;
use training_loop::TrainingLoopState;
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

    // Initialize KV cache manager for multi-mind system
    // Budget: 60 GB for hot pools, 25 minds max in memory
    let kv_cache_state = KVCacheState::new(&data_dir);

    // Initialize signal competition state
    // 5 predictors: biological, information, thermodynamic, topological, architectural
    let competition_state = CompetitionState::new();

    // Initialize emergent identity model state
    // Concepts and dimensions emerge from Socratic discourse
    let emergent_state = EmergentState::new(&data_dir);

    // Initialize training loop state with persistence
    // Connects KV cache signals → emergent model → training data
    let training_loop_state = TrainingLoopState::with_persistence(&data_dir);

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
        .manage(kv_cache_state)
        .manage(competition_state)
        .manage(emergent_state)
        .manage(training_loop_state)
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
            commands::set_inference_backend,
            commands::set_speculative_settings,
            commands::start_inference_server_with_options,
            commands::get_available_backends,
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
            commands::get_steering_status,
            // Episodic memory commands
            commands::store_turn_memory,
            commands::retrieve_memories,
            commands::get_memory_stats,
            commands::format_memory_context,
            commands::check_embedding_server,
            // Generic database commands (for experiment runs API)
            commands::db_execute,
            commands::db_query,
            commands::db_query_one,
            // KV cache memory management commands
            commands::kv_load_mind,
            commands::kv_evict_mind,
            commands::kv_save_snapshot,
            commands::kv_get_stats,
            commands::kv_list_hot,
            commands::kv_list_warm,
            commands::kv_get_mind_info,
            commands::kv_is_hot,
            commands::kv_register_mind,
            commands::kv_clear_all,
            commands::kv_set_budget,
            commands::kv_set_max_hot,
            commands::kv_router_info,
            commands::kv_router_update,
            commands::kv_router_save,
            commands::kv_router_clear,
            commands::kv_system_status,
            // Signal competition commands
            commands::competition_create,
            commands::competition_record,
            commands::competition_evaluate,
            commands::competition_report,
            commands::competition_best,
            commands::competition_clear,
            commands::competition_status,
            // Emergent identity model commands
            commands::emergent_steer,
            commands::emergent_turn,
            commands::emergent_turn_binary,
            commands::emergent_turn_rated,
            commands::emergent_stats,
            commands::emergent_save,
            commands::emergent_replay,
            commands::emergent_reset,
            commands::emergent_prune,
            commands::emergent_orthogonalize,
            commands::emergent_set_learning_rate,
            commands::emergent_set_exploration_rate,
            commands::emergent_new_session,
            commands::emergent_session_id,
            commands::emergent_list_sessions,
            commands::emergent_turn_count,
            commands::emergent_list_concepts,
            commands::emergent_list_dimensions,
            // Training loop commands (closed-loop DA → training)
            commands::training_loop_stats,
            commands::training_loop_set_threshold,
            commands::training_loop_set_batch_size,
            commands::training_loop_has_batch,
            commands::training_loop_get_batch,
            commands::training_loop_export,
            commands::training_loop_clear,
            commands::training_loop_train_lora,
            commands::training_loop_readiness,
            commands::training_loop_apply_steering,
            commands::training_loop_remove_steering,
            commands::training_loop_status,
            // Minds commands
            commands::list_available_minds,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
