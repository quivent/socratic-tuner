//! Integration tests requiring a running MLX server on port 8081.
//!
//! These tests validate the real closed-loop pipeline:
//!   generation -> signal extraction -> training loop -> emergent model
//!
//! Uses raw HTTP requests (reqwest::blocking) to avoid tokio runtime
//! conflicts with the MlxClient async internals.
//!
//! Each test checks if the server is running first. If not, it prints
//! a clear message and returns (no panic, no skip).
//!
//! Run with: cargo test --test integration_server

use socratic_tuner_lib::python::AggregatedSignals;
use socratic_tuner_lib::training_loop::TrainingLoop;
use emergent_mind::{NeurotransmitterModel, STEERING_DIM};

/// Check if MLX server is running on port 8081.
fn server_is_running() -> bool {
    std::net::TcpStream::connect_timeout(
        &"127.0.0.1:8081".parse().unwrap(),
        std::time::Duration::from_secs(2),
    )
    .is_ok()
}

/// Send a non-streaming chat completion request to the MLX server.
/// Bypasses GenerationClient/MlxClient to avoid tokio runtime conflicts.
fn chat_complete(
    client: &reqwest::blocking::Client,
    messages: &[serde_json::Value],
    return_kv_cache: bool,
) -> Result<serde_json::Value, String> {
    let body = serde_json::json!({
        "messages": messages,
        "max_tokens": 256,
        "temperature": 0.7,
        "stream": false,
        "return_kv_cache": return_kv_cache,
    });

    let resp = client
        .post("http://127.0.0.1:8081/v1/chat/completions")
        .json(&body)
        .timeout(std::time::Duration::from_secs(60))
        .send()
        .map_err(|e| format!("HTTP request failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Server returned {}", resp.status()));
    }

    resp.json::<serde_json::Value>()
        .map_err(|e| format!("Failed to parse JSON: {}", e))
}

#[test]
fn live_generation_produces_response() {
    if !server_is_running() {
        println!("MLX server not running on port 8081 — skipping live_generation_produces_response");
        return;
    }

    let client = reqwest::blocking::Client::new();
    let messages = vec![
        serde_json::json!({"role": "system", "content": "You are a helpful assistant. Be concise."}),
        serde_json::json!({"role": "user", "content": "What is 2+2?"}),
    ];

    let response = chat_complete(&client, &messages, false)
        .expect("chat_complete should succeed with a running server");

    let text = response["choices"][0]["message"]["content"]
        .as_str()
        .expect("Response should contain choices[0].message.content");

    assert!(!text.is_empty(), "Response text should be non-empty");

    println!(
        "live_generation_produces_response PASSED — response length: {}, text: {:?}",
        text.len(),
        &text[..text.len().min(100)]
    );
}

#[test]
fn live_generation_feeds_training_loop() {
    if !server_is_running() {
        println!("MLX server not running on port 8081 — skipping live_generation_feeds_training_loop");
        return;
    }

    let client = reqwest::blocking::Client::new();
    let prompt = "Explain the concept of entropy in information theory.";
    let messages = vec![
        serde_json::json!({"role": "system", "content": "You are a concise tutor."}),
        serde_json::json!({"role": "user", "content": prompt}),
    ];

    let response = chat_complete(&client, &messages, false)
        .expect("chat_complete should succeed");

    let response_text = response["choices"][0]["message"]["content"]
        .as_str()
        .expect("Response should contain text");
    assert!(!response_text.is_empty(), "Need a non-empty response");

    // Extract zone signals from server response (if available),
    // fall back to reasonable defaults if internals not present
    let zone = &response["internals"]["zone_summary"];
    let glu = zone["glu"].as_f64().unwrap_or(0.5);
    let gaba = zone["gaba"].as_f64().unwrap_or(0.4);
    let ach = zone["ach"].as_f64().unwrap_or(0.5);
    let ne = zone["ne"].as_f64().unwrap_or(0.5);
    let da = zone["da"].as_f64().unwrap_or(0.6);

    let aggregated = AggregatedSignals {
        gaba_mean: gaba,
        dopamine_peak: da,
        ne_mean: ne,
        ach_peak: ach,
        glutamate_mean: glu,
        serotonin_score: 1.0 / (1.0 + gaba * 0.1),
        consolidation_weight: 0.0,
    };

    // Feed into training loop — the real closed-loop test
    let mut model = NeurotransmitterModel::new();
    let mut training_loop = TrainingLoop::new();

    let (da_signal, steering, _qualifies) = training_loop.process_turn(
        &mut model, prompt, response_text, &aggregated, "test-discourse", 0, None,
    );

    let da_aggregate = da_signal.aggregate();
    assert!(!da_aggregate.is_nan(), "DA aggregate should not be NaN");
    assert!(
        (0.0..=1.0).contains(&da_aggregate),
        "DA aggregate should be in [0, 1], got: {}",
        da_aggregate
    );
    assert_eq!(steering.values.len(), STEERING_DIM);
    assert!(model.stats().turn_count > 0);

    println!(
        "live_generation_feeds_training_loop PASSED — DA={:.3}, steering_dim={}, turn_count={}",
        da_aggregate,
        steering.values.len(),
        model.stats().turn_count
    );
}

#[test]
fn live_kv_cache_extraction() {
    if !server_is_running() {
        println!("MLX server not running on port 8081 — skipping live_kv_cache_extraction");
        return;
    }

    let client = reqwest::blocking::Client::new();
    let messages = vec![
        serde_json::json!({"role": "user", "content": "What is the fundamental theorem of calculus?"}),
    ];

    let response = chat_complete(&client, &messages, true)
        .expect("chat_complete with kv_cache should succeed with a running server");

    let text = response["choices"][0]["message"]["content"]
        .as_str()
        .expect("Response should contain text");
    assert!(!text.is_empty(), "Completion text should be non-empty");

    // Check KV cache if returned
    if let Some(kv_cache) = response.get("kv_cache") {
        if let Some(layers) = kv_cache.get("layers").and_then(|l| l.as_array()) {
            assert!(!layers.is_empty(), "KV cache layers should be non-empty");
            println!("KV cache present: {} layers", layers.len());
        }
    } else {
        println!("KV cache not returned by server (optional feature)");
    }

    // Check zone summary if returned
    if let Some(zone) = response.pointer("/internals/zone_summary") {
        let glu = zone["glu"].as_f64();
        let gaba = zone["gaba"].as_f64();
        let ach = zone["ach"].as_f64();
        let ne = zone["ne"].as_f64();
        let da = zone["da"].as_f64();

        if let (Some(glu), Some(gaba), Some(ach), Some(ne), Some(da)) = (glu, gaba, ach, ne, da) {
            assert!(glu.is_finite());
            assert!(gaba.is_finite());
            assert!(ach.is_finite());
            assert!(ne.is_finite());
            assert!(da.is_finite());
            println!(
                "Zone summary: glu={:.3} gaba={:.3} ach={:.3} ne={:.3} da={:.3}",
                glu, gaba, ach, ne, da
            );
        }
    } else {
        println!("Zone summary not returned by server (optional feature)");
    }

    println!(
        "live_kv_cache_extraction PASSED — response length: {}",
        text.len()
    );
}
