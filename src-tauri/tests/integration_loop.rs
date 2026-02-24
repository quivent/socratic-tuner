//! Integration tests 7-9: Multi-step and end-to-end behaviors
//!
//! These tests stitch together multiple subsystems of the Socratic Tuner
//! to verify that the full pipeline — routing, signals, training, and
//! emergent identity — works as an integrated whole.

use std::collections::HashMap;
use tempfile::TempDir;

use emergent_mind::NeurotransmitterModel;

use socratic_tuner_lib::minds::router::create_router;
use socratic_tuner_lib::minds::interaction::{
    apply_interaction_effects, compute_interaction_energy, DOMAIN_GROUPS,
};
use socratic_tuner_lib::minds::params::MindId;
use socratic_tuner_lib::python::AggregatedSignals;
use socratic_tuner_lib::signals::computation::{compute_layer_signals_flat, compute_zone_signals};
use socratic_tuner_lib::signals::kv_cache::KVCacheFlat;
use socratic_tuner_lib::signals::layer_signals::LayerSignalsSoA;
use socratic_tuner_lib::signals::zones::LayerMapping;
use socratic_tuner_lib::training_loop::{TrainingLoop, extract_da_from_signals};

use socratic_tuner_lib::kv_cache::manager::MemoryManager;

// ---------------------------------------------------------------------------
// Test 7: Full loop WITHOUT inference
// ---------------------------------------------------------------------------
// The most important integration test. Stitches together everything that can
// run without a live LLM server:
//   route query -> synthetic KV cache -> extract signals -> zone signals ->
//   DA extraction -> process_turn -> NeurotransmitterModel -> steering vector
// ---------------------------------------------------------------------------

#[test]
fn full_loop_without_inference() {
    // --- Step 1: Route a query ---
    let router = create_router();
    let activated = router.route("What is the nature of consciousness?", 5);

    assert!(!activated.is_empty(), "Router should activate at least one mind");
    assert_eq!(activated.len(), 5, "Asked for top_k=5, should get 5 minds");

    // Weights should be normalized and positive
    let total_weight: f32 = activated.iter().map(|a| a.weight).sum();
    assert!(
        (total_weight - 1.0).abs() < 0.01,
        "Activated weights should sum to ~1.0, got {}",
        total_weight
    );

    // --- Step 2: Create synthetic KVCacheFlat ---
    // Simulate what inference would produce: 32 layers, 32 heads, 128 head_dim, 64 seq_len
    let num_layers = 32;
    let num_heads = 32;
    let head_dim = 128;
    let seq_len = 64;

    let mut kv = KVCacheFlat::with_capacity(num_layers, num_heads, head_dim, seq_len);

    // Fill with non-trivial synthetic data (gradient across layers)
    let layer_stride = seq_len * num_heads * head_dim;
    for layer_idx in 0..num_layers {
        let layer_position = layer_idx as f32 / num_layers as f32;
        let keys = kv.layer_keys_mut(layer_idx);
        for i in 0..layer_stride {
            // Simulate increasing activation in deeper layers
            let token_pos = (i % seq_len) as f32 / seq_len as f32;
            keys[i] = 0.1 + layer_position * 0.5 + token_pos * 0.2;
        }
        let values = kv.layer_values_mut(layer_idx);
        for i in 0..layer_stride {
            let token_pos = (i % seq_len) as f32 / seq_len as f32;
            values[i] = 0.15 + layer_position * 0.4 + token_pos * 0.15;
        }
    }

    // --- Step 3: Extract signals from KV cache ---
    let layer_signals = compute_layer_signals_flat(&kv);
    assert_eq!(
        layer_signals.len(),
        num_layers,
        "Should have one signal set per layer"
    );

    // All layer signals should be non-zero (we filled with non-trivial data)
    for ls in &layer_signals {
        assert!(ls.mean_abs_k > 0.0, "Layer {} mean_abs_k should be > 0", ls.layer_idx);
        assert!(ls.mean_abs_v > 0.0, "Layer {} mean_abs_v should be > 0", ls.layer_idx);
    }

    // --- Step 4: Compute zone signals via LayerSignalsSoA ---
    let soa = LayerSignalsSoA::from_aos(&layer_signals);
    let mapping = LayerMapping::from_layer_count(num_layers);
    let zone_signals = soa.compute_zone_signals(&mapping);

    // GLU (encoding) should be positive because we filled with non-zero data
    assert!(zone_signals.glu > 0.0, "GLU zone should be positive, got {}", zone_signals.glu);
    // NE (peak activation) should be positive
    assert!(zone_signals.ne > 0.0, "NE zone should be positive, got {}", zone_signals.ne);

    // Also verify compute_zone_signals (the function-based path)
    let zone_signals_fn = compute_zone_signals(&layer_signals, None);
    assert!(zone_signals_fn.glu > 0.0, "Function-based GLU should also be positive");

    // --- Step 5: Extract DA signal ---
    // Construct AggregatedSignals from zone signals.
    // dopamine_peak and serotonin_score are set high enough to produce
    // DA aggregate > 0.6, which is the threshold for dimension emergence
    // in NeurotransmitterModel. The zone-derived DA delta is typically small,
    // so we combine measured zone values with elevated biological signals.
    let aggregated = AggregatedSignals {
        gaba_mean: zone_signals.gaba.abs().min(1.0),
        dopamine_peak: 0.85, // High dopamine: strong learning signal
        ne_mean: zone_signals.ne.min(1.0),
        ach_peak: zone_signals.ach.clamp(0.0, 1.0),
        glutamate_mean: zone_signals.glu.min(1.0),
        serotonin_score: 0.8, // High serotonin: strong coherence
        consolidation_weight: 0.0,
    };

    let da = extract_da_from_signals(&aggregated);
    let da_aggregate = da.aggregate();

    assert!(da.quality >= 0.0 && da.quality <= 1.0, "DA quality out of range: {}", da.quality);
    assert!(da.novelty >= 0.0 && da.novelty <= 1.0, "DA novelty out of range: {}", da.novelty);
    assert!(da.coherence >= 0.0 && da.coherence <= 1.0, "DA coherence out of range: {}", da.coherence);
    assert!(da_aggregate >= 0.0 && da_aggregate <= 1.0, "DA aggregate out of range: {}", da_aggregate);

    // --- Step 6: Process turn through training loop + NeurotransmitterModel ---
    let mut training_loop = TrainingLoop::new();
    let mut model = NeurotransmitterModel::new();

    let (da_result, steering, qualifies) = training_loop.process_turn(
        &mut model,
        "What is the nature of consciousness?",
        "Consciousness is an emergent property of complex information processing systems.",
        &aggregated,
        "integration_test_discourse",
        0,
        None,
    );

    // In the continuous model, all turns qualify
    assert!(qualifies, "All turns should qualify in the continuous model");

    // DA result should match our extraction
    assert!(
        (da_result.aggregate() - da_aggregate).abs() < 0.01,
        "process_turn DA should match extract_da_from_signals"
    );

    // --- Step 7: Verify steering vector ---
    assert_eq!(
        steering.values.len(),
        emergent_mind::STEERING_DIM,
        "Steering vector should be STEERING_DIM ({}) elements",
        emergent_mind::STEERING_DIM
    );

    // After processing a turn, model should have created some concepts
    let stats = model.stats();
    assert!(stats.concept_count > 0, "Model should create concepts from the turn");
    assert_eq!(stats.turn_count, 1, "Should have processed exactly 1 turn");

    // Process more turns to build up the model.
    // Use varied prompts to create diverse concepts and strengthen connections.
    let prompts = [
        "How does information emerge from neural dynamics?",
        "What role does entropy play in conscious experience?",
        "Can computation give rise to subjective awareness?",
        "How do feedback loops create emergent properties?",
        "What is the relationship between complexity and consciousness?",
        "How does attention modulate information processing?",
        "What are the thermodynamic constraints on cognition?",
        "How do neural oscillations encode information?",
        "What is the minimum complexity for consciousness?",
        "How does learning reshape the structure of knowledge?",
        "What is the nature of recursive self-awareness?",
        "How do distributed representations give rise to meaning?",
        "What is the connection between entropy and understanding?",
        "How does the brain integrate information across modules?",
        "What role does prediction play in perception?",
        "How does novelty drive learning and exploration?",
        "What are the mathematical foundations of awareness?",
        "How do attractor dynamics shape cognitive states?",
        "What is the relationship between information compression and insight?",
    ];

    for (i, prompt) in prompts.iter().enumerate() {
        training_loop.process_turn(
            &mut model,
            prompt,
            "A thoughtful response exploring the deep connections between information, consciousness, and emergence.",
            &aggregated,
            "integration_test_discourse",
            (i + 1) as i32,
            None,
        );
    }

    // After many turns with high DA, the model should have dimensions
    let stats_mid = model.stats();
    assert!(
        stats_mid.dimension_count > 0,
        "Model should have created dimensions after {} turns with high DA (feedback > 0.6). Stats: {:?}",
        prompts.len() + 1,
        stats_mid
    );

    // Now the forward pass should produce a non-trivial steering vector
    let (_, final_steering, _) = training_loop.process_turn(
        &mut model,
        "What is the relationship between consciousness and information?",
        "Integrated Information Theory suggests consciousness is information integration.",
        &aggregated,
        "integration_test_discourse",
        (prompts.len() + 1) as i32,
        None,
    );

    let steering_norm: f32 = final_steering
        .values
        .iter()
        .map(|x| x * x)
        .sum::<f32>()
        .sqrt();

    // After 20+ turns with high DA, the model should produce a non-trivial steering vector.
    // The forward pass uses concepts, dimensions, and connections built up during backward passes.
    assert!(
        steering_norm > 0.0,
        "After {} turns with high DA, steering vector should be non-trivial (norm={}). \
         Model stats: concept_count={}, dimension_count={}, connection_count={}",
        prompts.len() + 2,
        steering_norm,
        model.stats().concept_count,
        model.stats().dimension_count,
        model.stats().connection_count,
    );

    // Verify training stats (1 initial + 19 varied + 1 final = 21 turns)
    let loop_stats = training_loop.stats();
    let expected_turns = 1 + prompts.len() as u64 + 1;
    assert_eq!(loop_stats.turns_processed, expected_turns);
    assert_eq!(loop_stats.candidates_collected, expected_turns);
}

// ---------------------------------------------------------------------------
// Test 8: Mind switching preserves KV state
// ---------------------------------------------------------------------------
// Tests LRU eviction and data preservation when cycling through minds
// with a limited number of hot slots.
// ---------------------------------------------------------------------------

#[test]
fn mind_switching_preserves_kv_state() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");

    // Create manager with a generous budget but only 3 hot mind slots
    let mut manager = MemoryManager::new(
        temp_dir.path().to_path_buf(),
        Some(1024 * 1024), // 1 MB budget (plenty for test data)
        Some(3),           // Only 3 hot slots — forces eviction on 4th load
    );

    // Register 4 minds
    let minds = ["shannon", "feynman", "turing", "lovelace"];
    for &mind_id in &minds {
        manager.register_mind(mind_id, mind_id);
    }

    // --- Load mind "shannon" — save snapshot with recognizable data ---
    let shannon_data: Vec<u8> = (0..256).map(|i| (i % 256) as u8).collect();
    let shannon_info = manager
        .save_snapshot("shannon", shannon_data.clone(), 100)
        .expect("Failed to save shannon snapshot");
    assert!(shannon_info.is_hot, "Shannon should be hot after save");
    assert_eq!(shannon_info.byte_size, 256);

    // Small sleep to ensure LRU ordering is deterministic
    std::thread::sleep(std::time::Duration::from_millis(10));

    // --- Load mind "feynman" ---
    let feynman_data: Vec<u8> = (0..512).map(|i| ((i * 3) % 256) as u8).collect();
    let feynman_info = manager
        .save_snapshot("feynman", feynman_data.clone(), 200)
        .expect("Failed to save feynman snapshot");
    assert!(feynman_info.is_hot, "Feynman should be hot");

    std::thread::sleep(std::time::Duration::from_millis(10));

    // --- Load mind "turing" ---
    let turing_data: Vec<u8> = (0..128).map(|i| ((i * 7) % 256) as u8).collect();
    let turing_info = manager
        .save_snapshot("turing", turing_data.clone(), 50)
        .expect("Failed to save turing snapshot");
    assert!(turing_info.is_hot, "Turing should be hot");

    // At this point we have 3 hot minds (at capacity)
    let stats = manager.get_stats();
    assert_eq!(stats.hot_minds, 3, "Should have exactly 3 hot minds");

    std::thread::sleep(std::time::Duration::from_millis(10));

    // --- Load mind "lovelace" — this MUST trigger LRU eviction ---
    let lovelace_data: Vec<u8> = (0..384).map(|i| ((i * 11) % 256) as u8).collect();
    let lovelace_info = manager
        .save_snapshot("lovelace", lovelace_data.clone(), 150)
        .expect("Failed to save lovelace snapshot");
    assert!(lovelace_info.is_hot, "Lovelace should be hot");

    // Still only 3 hot minds
    let stats = manager.get_stats();
    assert_eq!(stats.hot_minds, 3, "Should still have exactly 3 hot minds after eviction");

    // Lovelace is definitely hot
    assert!(manager.is_hot("lovelace"), "Lovelace should be hot");

    // Shannon should have been evicted (it was the least recently used)
    assert!(
        !manager.is_hot("shannon"),
        "Shannon should have been evicted (LRU)"
    );

    // The other two should still be hot
    assert!(manager.is_hot("feynman"), "Feynman should still be hot");
    assert!(manager.is_hot("turing"), "Turing should still be hot");

    // Verify eviction count
    assert!(
        stats.eviction_count >= 1,
        "At least one eviction should have occurred"
    );

    // --- Load the evicted mind back — data should be preserved from disk ---
    let shannon_reloaded = manager
        .load_mind("shannon")
        .expect("Failed to reload shannon from disk");
    assert!(shannon_reloaded.is_hot, "Shannon should be hot after reload");
    assert_eq!(
        shannon_reloaded.byte_size, 256,
        "Shannon data size should be preserved after disk roundtrip"
    );

    // Verify the actual data was preserved
    let cache_data = manager.get_cache("shannon");
    assert!(cache_data.is_some(), "Shannon cache data should be accessible");
    let cache_data = cache_data.unwrap();
    assert_eq!(cache_data.len(), 256, "Cache data length should match original");
    assert_eq!(
        cache_data, &shannon_data[..],
        "Cache data content should match original after eviction+reload"
    );
}

// ---------------------------------------------------------------------------
// Test 9: Multi-mind blend IS the 65th Mind
// ---------------------------------------------------------------------------
// The 65th Mind is not a separate entity — it IS the blend of activated minds
// with their interaction-modified scores. This test verifies that routing
// produces a diverse, multi-domain blend that differs from any single mind.
// ---------------------------------------------------------------------------

#[test]
fn multi_mind_blend_is_65th_mind() {
    let router = create_router();

    // Route a query that touches multiple domains:
    // consciousness spans philosophy, neuroscience, psychology, AI, physics
    let activated = router.route(
        "How does consciousness emerge from neural computation and what are the philosophical implications?",
        5,
    );
    assert_eq!(activated.len(), 5, "Should get 5 activated minds");

    // --- Verify diversity: at least 2 different domain categories ---
    let activated_ids: Vec<&str> = activated.iter().map(|a| a.mind_id).collect();

    let mut domain_categories_represented: Vec<&str> = Vec::new();
    for (domain_name, members) in DOMAIN_GROUPS {
        if activated_ids.iter().any(|id| members.contains(id)) {
            domain_categories_represented.push(domain_name);
        }
    }

    assert!(
        domain_categories_represented.len() >= 2,
        "Activated minds should span at least 2 domain categories, got {}: {:?} from minds {:?}",
        domain_categories_represented.len(),
        domain_categories_represented,
        activated_ids
    );

    // --- Apply interaction effects to get modified scores ---
    let activations: HashMap<MindId, f32> = activated
        .iter()
        .map(|a| (a.mind_id, a.weight))
        .collect();

    let modified_activations = apply_interaction_effects(&activations, 0.3);

    // Modified activations should have the same keys
    assert_eq!(
        modified_activations.len(),
        activations.len(),
        "Interaction effects should preserve the number of minds"
    );

    // At least some weights should have changed due to interactions
    let mut any_changed = false;
    for (id, &original_weight) in &activations {
        if let Some(&modified_weight) = modified_activations.get(id) {
            if (original_weight - modified_weight).abs() > 1e-6 {
                any_changed = true;
                break;
            }
        }
    }
    assert!(
        any_changed,
        "Interaction effects should modify at least one weight"
    );

    // --- Compute interaction energy for the activated set ---
    let mind_ids_for_energy: Vec<&str> = activated_ids.clone();
    let energy = compute_interaction_energy(&mind_ids_for_energy);

    // With diverse minds, energy should be non-zero (positive or negative)
    // (Zero would mean no interactions at all, which is unlikely with 5 minds)
    // Energy is normalized by pairs, so it is typically a moderate value
    // We just verify it is computed and finite
    assert!(
        energy.is_finite(),
        "Interaction energy should be finite, got {}",
        energy
    );

    // --- Verify the blend differs from any single mind ---
    // The "65th Mind" is the BLEND. Each single mind has weight 1.0 for itself.
    // The blend distributes weight across multiple minds.
    // No single mind should have weight >= 1.0
    for a in &activated {
        assert!(
            a.weight < 1.0,
            "In a blend, no single mind should have weight >= 1.0, but {} has {}",
            a.mind_id,
            a.weight
        );
    }

    // The blend is a probability distribution — multiple minds with fractional weights
    let max_weight = activated
        .iter()
        .map(|a| a.weight)
        .fold(0.0f32, f32::max);
    let min_weight = activated
        .iter()
        .map(|a| a.weight)
        .fold(1.0f32, f32::min);

    // There should be meaningful variation in the weights (not all equal)
    // With interaction effects and diversity bonuses, weights should differ
    assert!(
        max_weight > min_weight,
        "Blend weights should not be perfectly uniform: max={}, min={}",
        max_weight,
        min_weight
    );

    // The top mind should not dominate completely (blend, not single expert)
    assert!(
        max_weight < 0.8,
        "Top mind should not dominate the blend (weight < 0.8), got {}",
        max_weight
    );

    // All weights should be positive
    for a in &activated {
        assert!(
            a.weight > 0.0,
            "All blend weights should be positive, but {} has {}",
            a.mind_id,
            a.weight
        );
    }
}
