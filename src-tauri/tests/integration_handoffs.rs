//! Integration tests for handoff points between Socratic Tuner subprojects.
//!
//! These tests verify that data flows correctly across module boundaries:
//!   1. Discourse -> Minds (router selects relevant experts)
//!   2. Inference -> Signals (KV cache produces extractable layer signals)
//!   3. Signals -> Minds (high DA signals produce training candidates)

// ============================================================================
// TEST 1: Discourse routes to correct minds
// ============================================================================

#[test]
fn discourse_routes_to_correct_minds() {
    use socratic_tuner_lib::minds::router::{create_router, route_question};

    let router = create_router();

    // --- Information entropy should route to Shannon ---
    let results = router.route("What is information entropy?", 5);
    assert_eq!(results.len(), 5, "Router should return exactly 5 minds");

    let top3_ids: Vec<&str> = results.iter().take(3).map(|r| r.mind_id).collect();
    assert!(
        top3_ids.contains(&"claude-shannon"),
        "Shannon should appear in top 3 for information entropy query, got: {:?}",
        top3_ids
    );

    // --- Ethics of AI should route to a philosophy/AI mind ---
    let ethics_results = router.route("What are the ethical implications of AI?", 5);
    let ethics_ids: Vec<&str> = ethics_results.iter().map(|r| r.mind_id).collect();
    let philosophy_ai_minds = [
        "socrates", "daniel-dennett", "douglas-hofstadter", "herbert-simon",
        "marvin-minsky", "geoffrey-hinton", "ilya-sutskever", "demis-hassabis",
        "andrej-karpathy", "yann-lecun", "yoshua-bengio",
    ];
    assert!(
        philosophy_ai_minds.iter().any(|m| ethics_ids.contains(m)),
        "A philosophy or AI mind should appear for ethics-of-AI query, got: {:?}",
        ethics_ids
    );

    // --- Neurons forming memories should route to a neuroscience mind ---
    let neuro_results = router.route("How do neurons form memories?", 5);
    let neuro_ids: Vec<&str> = neuro_results.iter().map(|r| r.mind_id).collect();
    let neuroscience_minds = [
        "eric-kandel", "santiago-ramon-y-cajal", "donald-hebb",
        "terrence-sejnowski", "michael-hasselmo", "karl-friston",
    ];
    assert!(
        neuroscience_minds.iter().any(|m| neuro_ids.contains(m)),
        "A neuroscience mind should appear for neuron/memory query, got: {:?}",
        neuro_ids
    );

    // --- Verify scores are sorted descending and all positive ---
    for result_set in [&results, &ethics_results, &neuro_results] {
        for window in result_set.windows(2) {
            assert!(
                window[0].weight >= window[1].weight,
                "Weights must be sorted descending: {} >= {}",
                window[0].weight, window[1].weight
            );
        }
        for activated in result_set {
            assert!(
                activated.weight > 0.0,
                "All weights must be positive, got {} for {}",
                activated.weight, activated.mind_id
            );
        }
    }

    // --- Also verify the convenience function works ---
    let quick = route_question("What is information entropy?", 3);
    assert_eq!(quick.len(), 3);
    assert!(quick.iter().any(|r| r.mind_id == "claude-shannon"));
}

// ============================================================================
// TEST 2: Inference produces extractable KV cache signals
// ============================================================================

#[test]
fn inference_produces_extractable_kv_cache() {
    use socratic_tuner_lib::signals::{
        KVCacheFlat, compute_layer_signals_flat, LayerMapping, LayerSignalsSoA,
    };

    let num_layers: usize = 32;
    let num_heads: usize = 32;
    let head_dim: usize = 128;
    let seq_len: usize = 64;
    let layer_stride = seq_len * num_heads * head_dim;
    let total_elements = num_layers * layer_stride;

    // Build synthetic KV cache with sine-wave patterns per layer.
    // Each layer gets a different frequency so signals vary across layers.
    let mut keys_data = Vec::with_capacity(total_elements);
    let mut values_data = Vec::with_capacity(total_elements);

    for layer in 0..num_layers {
        let freq = 0.1 + (layer as f32) * 0.05; // increasing frequency per layer
        let amplitude = 0.5 + (layer as f32) * 0.02; // slight amplitude growth
        for elem in 0..layer_stride {
            let t = elem as f32;
            keys_data.push(amplitude * (freq * t).sin());
            values_data.push(amplitude * (freq * t + 1.0).cos());
        }
    }

    let kv = KVCacheFlat {
        keys: keys_data.into_boxed_slice(),
        values: values_data.into_boxed_slice(),
        num_layers,
        num_heads,
        head_dim,
        seq_len,
    };

    // --- Extract per-layer signals ---
    let signals = compute_layer_signals_flat(&kv);
    assert_eq!(
        signals.len(),
        num_layers,
        "Should produce one signal per layer"
    );

    for (i, layer_sig) in signals.iter().enumerate() {
        assert_eq!(layer_sig.layer_idx, i, "Layer index mismatch");
        assert!(
            !layer_sig.mean_abs_k.is_nan(),
            "mean_abs_k must not be NaN at layer {}", i
        );
        assert!(
            !layer_sig.mean_abs_v.is_nan(),
            "mean_abs_v must not be NaN at layer {}", i
        );
        assert!(
            !layer_sig.std_dev.is_nan(),
            "std_dev must not be NaN at layer {}", i
        );
        // With sine waves, mean_abs should be > 0
        assert!(
            layer_sig.mean_abs_k > 0.0,
            "mean_abs_k should be positive at layer {}, got {}",
            i, layer_sig.mean_abs_k
        );
        assert!(
            layer_sig.mean_abs_v > 0.0,
            "mean_abs_v should be positive at layer {}, got {}",
            i, layer_sig.mean_abs_v
        );
    }

    // --- Convert to SoA and compute zone signals ---
    let soa = LayerSignalsSoA::from_aos(&signals);
    let mapping = LayerMapping::from_layer_count(num_layers);
    let zones = soa.compute_zone_signals(&mapping);

    // ZoneSignals has 5 fields: glu, gaba, ach, ne, da
    // Verify each is finite (not NaN/Inf)
    assert!(!zones.glu.is_nan() && zones.glu.is_finite(), "GLU zone must be finite");
    assert!(!zones.gaba.is_nan() && zones.gaba.is_finite(), "GABA zone must be finite");
    assert!(!zones.ach.is_nan() && zones.ach.is_finite(), "ACh zone must be finite");
    assert!(!zones.ne.is_nan() && zones.ne.is_finite(), "NE zone must be finite");
    assert!(!zones.da.is_nan() && zones.da.is_finite(), "DA zone must be finite");

    // DA aggregate formula: 0.5*quality + 0.25*novelty + 0.25*coherence
    // mapped from zone signals. The DA zone value itself is a raw delta,
    // but the aggregate from DaSignal is always clamped to [0.0, 1.0].
    // Here we just verify the zone signals were computed (non-degenerate).
    // GLU should be positive (sum of mean_abs_v in encoding zone)
    assert!(zones.glu > 0.0, "GLU (encoding strength) should be positive with non-zero data");
    // NE should be positive (max activation in amplification zone)
    assert!(zones.ne > 0.0, "NE (max activation) should be positive with sine wave data");
}

// ============================================================================
// TEST 3: Signals produce training candidate
// ============================================================================

#[test]
fn signals_produce_training_candidate() {
    use socratic_tuner_lib::training_loop::{TrainingLoop, DaSignal, extract_da_from_signals};
    use socratic_tuner_lib::python::AggregatedSignals;
    use emergent_mind::NeurotransmitterModel;

    // --- Verify DaSignal aggregate formula ---
    let da = DaSignal::new(0.9, 0.8, 0.7);
    let expected_aggregate = 0.9 * 0.5 + 0.8 * 0.25 + 0.7 * 0.25; // = 0.45 + 0.20 + 0.175 = 0.825
    let actual_aggregate = da.aggregate();
    assert!(
        (actual_aggregate - expected_aggregate).abs() < 1e-5,
        "DA aggregate should be {}, got {}",
        expected_aggregate, actual_aggregate
    );
    assert!(
        actual_aggregate > 0.5,
        "DA aggregate {} should exceed 0.5 threshold",
        actual_aggregate
    );

    // --- Create training loop and emergent model ---
    let mut training_loop = TrainingLoop::new();
    training_loop.set_da_threshold(0.5);

    let mut model = NeurotransmitterModel::new();

    // Create AggregatedSignals with high dopamine to trigger candidate collection.
    // extract_da_from_signals maps:
    //   quality = dopamine_peak.clamp(0, 1)
    //   novelty = (ach_peak * 0.5).clamp(0, 1)
    //   coherence = serotonin_score
    let high_signals = AggregatedSignals {
        gaba_mean: 0.5,
        dopamine_peak: 0.9,      // -> quality = 0.9
        ne_mean: 0.6,
        ach_peak: 1.6,           // -> novelty = 0.8
        glutamate_mean: 0.5,
        serotonin_score: 0.7,    // -> coherence = 0.7
        consolidation_weight: 0.0,
    };

    // Verify DA extraction matches our expected values
    let extracted_da = extract_da_from_signals(&high_signals);
    assert!(
        (extracted_da.quality - 0.9).abs() < 1e-5,
        "Extracted quality should be 0.9, got {}",
        extracted_da.quality
    );
    assert!(
        (extracted_da.novelty - 0.8).abs() < 1e-5,
        "Extracted novelty should be 0.8, got {}",
        extracted_da.novelty
    );
    assert!(
        (extracted_da.coherence - 0.7).abs() < 1e-5,
        "Extracted coherence should be 0.7, got {}",
        extracted_da.coherence
    );

    // --- Process a turn: signals -> DA -> model -> candidate ---
    let (da_result, steering, qualifies) = training_loop.process_turn(
        &mut model,
        "What is the nature of entropy and information theory?",
        "Entropy measures the average surprise in a message...",
        &high_signals,
        "integration_test_discourse",
        0,
        None,
    );

    // Verify DA result
    assert!(
        da_result.aggregate() > 0.5,
        "DA aggregate {} should exceed threshold",
        da_result.aggregate()
    );

    // All turns qualify in the continuous model
    assert!(qualifies, "Turn should qualify as training candidate");

    // Steering vector should be produced (STEERING_DIM = 256)
    assert_eq!(
        steering.values.len(),
        emergent_mind::STEERING_DIM,
        "Steering vector should have STEERING_DIM={} elements",
        emergent_mind::STEERING_DIM
    );

    // Verify the candidate batch grew
    let stats = training_loop.stats();
    assert_eq!(
        stats.candidates_collected, 1,
        "One candidate should be collected after one turn"
    );
    assert_eq!(
        stats.turns_processed, 1,
        "One turn should be processed"
    );

    // Export candidates and verify steering vector is captured
    let candidates = training_loop.export_candidates();
    assert_eq!(candidates.len(), 1, "Should have exactly one candidate");
    let candidate = &candidates[0];
    assert!(
        candidate.steering.is_some(),
        "Candidate should have a steering vector"
    );
    assert_eq!(
        candidate.steering.as_ref().unwrap().len(),
        emergent_mind::STEERING_DIM,
        "Candidate steering vector should be STEERING_DIM long"
    );
    assert_eq!(candidate.discourse_id, "integration_test_discourse");
    assert_eq!(candidate.turn_idx, 0);
    assert!(!candidate.trained, "Candidate should not be marked as trained yet");

    // Process a second turn to verify accumulation
    let (_da2, _steering2, _) = training_loop.process_turn(
        &mut model,
        "How does Shannon entropy relate to compression?",
        "The entropy rate gives the fundamental limit of lossless compression...",
        &high_signals,
        "integration_test_discourse",
        1,
        None,
    );

    let stats2 = training_loop.stats();
    assert_eq!(
        stats2.candidates_collected, 2,
        "Two candidates should be collected after two turns"
    );
}
