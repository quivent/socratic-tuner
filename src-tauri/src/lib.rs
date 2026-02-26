//! Socratic Tuner - Desktop application for Socratic finetuning
//!
//! This crate provides the Tauri backend for the Socratic Tuner application.

pub mod adapter;
pub mod benchmarking;
pub mod calibrated_benchmark;
pub mod metacognition;
pub mod memory_watchdog;
pub mod arena;
pub mod commands;
pub mod db;
// emergent module extracted to external crate: emergent-mind
pub mod generation;
pub mod genius_matrix;
pub mod inference_engine;
pub mod instrumented_llama;
pub mod kv_cache;
pub mod kv_extraction;
pub mod math;
pub mod memory;
pub mod minds;
pub mod mlx;
pub mod python;
pub mod repository_benchmark;
pub mod signal_tracker;
pub mod signals;
pub mod signals_competition;
pub mod speculative;
pub mod tokenizer;
pub mod torch_tuner;
pub mod training_loop;

use commands::AppState;
use commands::benchmarking::BenchmarkState;
use commands::calibrated_benchmark::{CalibratedBenchmarkState, MultiClassBenchmarkState};
use commands::competition::CompetitionState;
use commands::emergent::EmergentState;
use commands::kv_cache::KVCacheState;
use commands::repository_benchmark::RepositoryBenchmarkState;
use db::Database;
use inference_engine::InferenceEngineState;
use mlx::MLXManager;
use python::PythonManager;
use signal_tracker::SignalTracker;
use torch_tuner::TorchTunerState;
use training_loop::TrainingLoopState;
use std::sync::{Arc, Mutex};
use tauri::Manager;

/// Create and configure the Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .init();

    // Start memory watchdog (circuit breaker for runaway ML processes)
    // Monitors at 5s intervals, auto-kills at 96% memory
    log::info!("Starting memory watchdog...");
    memory_watchdog::start_global_watchdog();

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

    // Initialize benchmark state for sophisticated metrics
    // Statistical validation, uncertainty tracking, grade system
    let benchmark_state = BenchmarkState::new();

    // Initialize repository benchmark state for portfolio analysis
    // Technical health, innovation scoring, portfolio positioning
    let repository_benchmark_state = RepositoryBenchmarkState::new();

    // Initialize calibrated benchmark state (Ferrucci/Shannon design)
    // Honest measurement with outcome tracking and mutual information
    let calibrated_benchmark_state = CalibratedBenchmarkState::new();

    // Initialize multi-class benchmark state
    // For outcomes with more than 2 classes (e.g., grade A/B/C/D/F)
    let multiclass_benchmark_state = MultiClassBenchmarkState::new();

    // Initialize genius matrix state (64 minds × 64 dimensions)
    // Pre-built semantic index of famous minds
    let genius_state = commands::genius::GeniusState::new();

    // Initialize Rust-native inference engine (candle + Metal)
    let inference_engine_state = InferenceEngineState::new()
        .expect("Failed to initialize inference engine");

    // Initialize Torch Tuner session state
    let torch_tuner_state = TorchTunerState::new();

    // Create shared state
    let state = AppState {
        db: Mutex::new(db),
        python: Mutex::new(python),
        mlx: Mutex::new(mlx),
        signal_tracker: Mutex::new(signal_tracker),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // Focus the main window when a second instance is launched
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }))
        .manage(state)
        .manage(kv_cache_state)
        .manage(competition_state)
        .manage(emergent_state)
        .manage(training_loop_state)
        .manage(benchmark_state)
        .manage(repository_benchmark_state)
        .manage(calibrated_benchmark_state)
        .manage(multiclass_benchmark_state)
        .manage(genius_state)
        .manage(inference_engine_state)
        .manage(torch_tuner_state)
        .manage(Arc::new(llm_tools::ToolRegistry::default()))
        .setup(|app| {
            #[cfg(debug_assertions)]
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.eval(r#"
                    (function() {
                        const T = window.__TAURI_INTERNALS__;
                        if (!T) return;
                        ['log','warn','error','debug','info'].forEach(level => {
                            const orig = console[level].bind(console);
                            console[level] = function(...args) {
                                orig(...args);
                                const msg = args.map(a => {
                                    if (typeof a === 'string') return a;
                                    try { return JSON.stringify(a); } catch { return String(a); }
                                }).join(' ');
                                T.invoke('webview_log', { level, message: msg }).catch(() => {});
                            };
                        });
                    })();
                "#);
            }
            Ok(())
        })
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
            commands::unload_adapter,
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
            // Memory commands from macos-memory-monitor package
            macos_memory_monitor::tauri_commands::get_system_memory_stats,
            macos_memory_monitor::tauri_commands::analyze_wired_memory,
            macos_memory_monitor::tauri_commands::analyze_active_memory,
            macos_memory_monitor::tauri_commands::analyze_ml_memory,
            macos_memory_monitor::tauri_commands::analyze_compressed_memory,
            macos_memory_monitor::tauri_commands::analyze_reclaimable_memory,
            macos_memory_monitor::tauri_commands::analyze_free_memory,
            macos_memory_monitor::tauri_commands::terminate_process,
            commands::set_watchdog_enabled,
            commands::get_watchdog_status,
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
            // Emergent identity model commands (NeurotransmitterModel-based)
            commands::emergent_steer,
            commands::emergent_turn,
            commands::emergent_turn_binary,
            commands::emergent_turn_rated,
            commands::emergent_stats,
            commands::get_emergent_tensor_stats,
            commands::emergent_save,
            commands::emergent_replay,
            commands::emergent_reset,
            commands::emergent_seed,
            commands::emergent_set_learning_rate,
            commands::emergent_set_temperature,
            commands::emergent_new_session,
            commands::emergent_session_id,
            commands::emergent_list_sessions,
            commands::emergent_turn_count,
            commands::emergent_list_concepts,
            commands::emergent_list_dimensions,
            commands::emergent_get_hyperparameters,
            commands::emergent_vocab_info,
            commands::emergent_forward_tokens,
            commands::emergent_get_concept_embeddings,
            commands::emergent_get_dimension_vectors,
            commands::emergent_get_connection_weights,
            commands::emergent_get_steering_vector,
            commands::read_genotype_json,
            // Genius Matrix commands (64 minds × 64 dimensions semantic index)
            commands::genius_stats,
            commands::genius_get_dimensions,
            commands::genius_get_minds,
            commands::genius_get_matrix,
            commands::genius_query,
            commands::genius_query_vector,
            commands::genius_get_mind,
            commands::genius_update_mind,
            commands::genius_update_dimension,
            commands::genius_get_matrix_transposed,
            commands::genius_get_categories,
            commands::genius_get_emergent_state,
            // Epistemological Tensions commands (cross-evaluation & frontier detection)
            commands::get_tensions,
            commands::get_frontier_zones,
            commands::seed_cross_evaluations,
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
            // Projection config commands (Jeff Dean's safe parameters)
            commands::training_loop_get_projection_config,
            commands::training_loop_set_projection_config,
            commands::training_loop_set_clip_updates,
            commands::training_loop_set_normalize,
            commands::training_loop_set_learning_rate,
            commands::training_loop_set_zone_scaling,
            commands::training_loop_set_lora_rank,
            // Training loop metrics commands (NeurotransmitterModel integration)
            commands::training_loop_metrics,
            commands::training_loop_save_model,
            commands::training_loop_new_session,
            commands::training_loop_session_id,
            commands::training_loop_get_steering,
            // Variance-weighted frontier-zone training commands
            commands::get_training_weights,
            commands::training_loop_set_variance_factor,
            commands::training_loop_get_variance_factor,
            // Minds commands
            commands::list_available_minds,
            // Shell commands (for process introspection)
            commands::run_shell_command,
            // Metacognition commands
            commands::metacog_evaluate,
            commands::metacog_evaluate_batch,
            commands::metacog_get_probes,
            commands::metacog_get_all_probes,
            commands::metacog_run_probes,
            commands::metacog_level_color,
            commands::metacog_category_icon,
            commands::empirical_init_session,
            commands::empirical_get_status,
            commands::empirical_add_turn,
            commands::empirical_compare_turns,
            commands::empirical_get_turn,
            commands::empirical_clear_session,
            commands::empirical_export_session,
            // Benchmarking commands (sophisticated statistical analysis)
            commands::benchmark_create,
            commands::benchmark_update_inference,
            commands::benchmark_update_learning,
            commands::benchmark_update_steering,
            commands::benchmark_update_memory,
            commands::benchmark_set_weights,
            commands::benchmark_finalize,
            commands::benchmark_get,
            commands::benchmark_list,
            commands::benchmark_set_baseline,
            commands::benchmark_compare,
            commands::benchmark_stats,
            commands::benchmark_calculate_percentiles,
            commands::benchmark_detect_outliers,
            commands::benchmark_delete,
            commands::benchmark_clear,
            commands::benchmark_export,
            commands::benchmark_import,
            // Repository benchmarking commands (portfolio analysis)
            commands::repo_benchmark_create,
            commands::repo_benchmark_get,
            commands::repo_benchmark_list,
            commands::repo_benchmark_delete,
            commands::repo_benchmark_clear,
            commands::repo_benchmark_update_loc,
            commands::repo_benchmark_update_docs,
            commands::repo_benchmark_update_organization,
            commands::repo_benchmark_update_git,
            commands::repo_benchmark_update_tests,
            commands::repo_benchmark_update_build,
            commands::repo_benchmark_set_code_shape,
            commands::repo_benchmark_update_innovation,
            commands::repo_benchmark_set_innovation_signals,
            commands::repo_benchmark_update_portfolio,
            commands::repo_benchmark_finalize,
            commands::repo_benchmark_set_evaluation,
            commands::repo_benchmark_get_actions,
            commands::repo_benchmark_portfolio_overview,
            commands::repo_benchmark_get_overview,
            commands::repo_benchmark_get_weights,
            commands::repo_benchmark_set_weights,
            commands::repo_benchmark_export,
            commands::repo_benchmark_import,
            commands::repo_benchmark_stats,
            // Calibrated benchmark commands (Ferrucci/Shannon honest measurement)
            commands::cal_contract_record,
            commands::cal_contract_predict,
            commands::cal_contract_status,
            commands::cal_contract_precision,
            commands::cal_contract_recall,
            commands::cal_contract_f1,
            commands::cal_contract_optimal_threshold,
            commands::cal_contract_roc_auc,
            commands::cal_contract_ece,
            commands::cal_learning_record,
            commands::cal_learning_predict,
            commands::cal_learning_status,
            commands::cal_learning_correlation,
            commands::cal_learning_mae,
            commands::cal_domain_create,
            commands::cal_domain_record,
            commands::cal_domain_predict,
            commands::cal_domain_status,
            commands::cal_domain_list,
            commands::cal_domain_set_decay,
            commands::cal_domain_set_max_history,
            commands::cal_all_summaries,
            commands::cal_export,
            commands::cal_any_usable,
            commands::cal_readiness_report,
            // Persistence commands
            commands::cal_save,
            commands::cal_load,
            // Bootstrap confidence interval commands
            commands::cal_contract_brier_ci,
            commands::cal_contract_ece_ci,
            commands::cal_domain_brier_ci,
            commands::cal_domain_ece_ci,
            // Multi-class benchmark commands
            commands::cal_multiclass_create,
            commands::cal_multiclass_record,
            commands::cal_multiclass_predict,
            commands::cal_multiclass_status,
            commands::cal_multiclass_list,
            commands::cal_multiclass_log_loss,
            commands::cal_multiclass_accuracy,
            // Candle inference engine commands (Rust-native, no Python)
            commands::candle_status,
            commands::candle_load_model,
            commands::candle_load_model_by_id,
            commands::candle_unload_model,
            commands::candle_generate,
            commands::candle_generate_stream,
            commands::candle_list_models,
            commands::candle_generate_with_signals,
            commands::candle_generate_stream_with_signals,
            commands::candle_get_zones,
            commands::candle_load_adapter,
            commands::candle_unload_adapter,
            // LLM tool commands (18 hardened tools via llm-tools registry)
            commands::execute_tool,
            commands::list_tool_schemas,
            commands::get_tool_system_prompt,
            commands::suggest_tool_schemas,
            commands::classify_tool_result,
            // Torch Tuner commands (GUI equivalent of torch-tuner session REPL)
            commands::tt_connect,
            commands::tt_ask,
            commands::tt_get_signals,
            commands::tt_get_layers,
            commands::tt_get_status,
            commands::tt_train,
            commands::tt_steer,
            commands::tt_load_adapter,
            commands::tt_save_session,
            commands::tt_set_threshold,
            commands::tt_set_server_url,
            commands::tt_get_server_url,
            commands::tt_import_conduct_deployment,
            commands::tt_get_training_config,
            commands::tt_set_training_config,
            commands::tt_set_auto_train,
            commands::tt_get_auto_train,
            commands::tt_get_adapter,
            commands::tt_unload_adapter,
            commands::tt_merge_adapter,
            commands::tt_steering_status,
            commands::tt_remove_steering,
            commands::tt_list_sessions,
            commands::tt_clear_session,
            commands::tt_embeddings,
            commands::tt_generation_internals,
            commands::tt_reset,
            // DA config commands
            commands::tt_get_da_config,
            commands::tt_set_da_config,
            commands::tt_preview_da,
            commands::tt_recompute_da,
            // Zone configuration commands
            commands::tt_get_zones,
            commands::tt_set_zones,
            // Signal extraction config
            commands::tt_get_signal_config,
            commands::tt_set_signal_config,
            commands::tt_set_signal_level,
            // Extraction depth (cascade depth axis)
            commands::tt_set_extraction_depth,
            commands::tt_get_extraction_depth,
            // Saved session management
            commands::tt_list_saved_sessions,
            commands::tt_load_saved_session,
            commands::tt_get_all_turns,
            commands::tt_delete_saved_session,
            // Signal packet commands (lossless raw response storage)
            commands::tt_list_packets,
            commands::tt_load_packet,
            commands::tt_list_packet_sessions,
            // WebView console capture
            commands::webview_log,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
