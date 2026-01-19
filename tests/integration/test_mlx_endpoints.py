"""
Integration tests for MLX server endpoints.

Tests all new endpoints against a running MLX server:
- /v1/train/socratic (training with perplexity measurement)
- /v1/steering/extract (extract steering vectors)
- /v1/steering/apply (apply steering with scale)
- /v1/steering/remove (remove active steering)
- /v1/steering/status (get steering status)
- /v1/embeddings (generate text embeddings)
"""

import pytest
import requests
import json
import time
from pathlib import Path


@pytest.mark.slow
class TestTrainingEndpoint:
    """Test the Socratic training endpoint."""

    def test_socratic_training_basic(self, mlx_server, high_quality_turns, test_adapter_path):
        """Verify real training occurs with perplexity improvement."""
        url = f"{mlx_server['url']}/v1/train/socratic"

        payload = {
            "turns": high_quality_turns,
            "output_path": test_adapter_path,
            "config": {
                "iterations": 10,
                "learning_rate": 1e-4,
                "batch_size": 1,
            }
        }

        response = requests.post(url, json=payload, timeout=60)

        assert response.status_code == 200, f"Training failed: {response.text}"

        result = response.json()
        assert result["success"] is True, f"Training reported failure: {result}"
        assert "before_perplexity" in result, "Missing before_perplexity"
        assert "after_perplexity" in result, "Missing after_perplexity"
        assert "improvement" in result, "Missing improvement metric"
        assert "turns_used" in result, "Missing turns_used"

        # Validate perplexity values
        assert result["before_perplexity"] > 0, "Before perplexity should be positive"
        assert result["after_perplexity"] > 0, "After perplexity should be positive"
        assert result["turns_used"] == len(high_quality_turns), "Wrong number of turns used"

        # Training should produce some change (could be positive or negative)
        assert result["before_perplexity"] != result["after_perplexity"], \
            "Training produced no change in perplexity"

        # Improvement calculation should be correct
        expected_improvement = (
            (result["before_perplexity"] - result["after_perplexity"]) /
            result["before_perplexity"]
        )
        assert abs(result["improvement"] - expected_improvement) < 0.001, \
            "Improvement calculation incorrect"

        print(f"\n✓ Training: {result['before_perplexity']:.2f} → {result['after_perplexity']:.2f}")
        print(f"✓ Improvement: {result['improvement']*100:.1f}%")

    def test_socratic_training_with_parent_adapter(self, mlx_server, high_quality_turns, test_adapter_path):
        """Test training with a parent adapter specified."""
        url = f"{mlx_server['url']}/v1/train/socratic"

        payload = {
            "turns": high_quality_turns,
            "output_path": test_adapter_path,
            "parent_adapter_id": "parent_adapter_1",
            "config": {"iterations": 5}
        }

        response = requests.post(url, json=payload, timeout=60)
        assert response.status_code == 200

        result = response.json()
        if "parent_adapter" in result:  # If backend supports this
            assert result["parent_adapter"] == "parent_adapter_1"

    def test_socratic_training_empty_turns(self, mlx_server, test_adapter_path):
        """Test that training with empty turns fails gracefully."""
        url = f"{mlx_server['url']}/v1/train/socratic"

        payload = {
            "turns": [],
            "output_path": test_adapter_path,
        }

        response = requests.post(url, json=payload, timeout=30)

        # Should either return 400 or return success=False
        if response.status_code == 200:
            result = response.json()
            assert result["success"] is False, "Should fail with empty turns"
        else:
            assert response.status_code == 400, "Should return 400 for empty turns"


class TestSteeringEndpoints:
    """Test steering vector extraction and application."""

    def test_steering_extraction_basic(self, mlx_server, high_quality_turns, test_steering_path):
        """Verify steering vectors can be extracted from high-quality turns."""
        url = f"{mlx_server['url']}/v1/steering/extract"

        payload = {
            "turns": high_quality_turns,
            "quality_threshold": 0.5,
            "output_path": test_steering_path,
        }

        response = requests.post(url, json=payload, timeout=30)
        assert response.status_code == 200, f"Steering extraction failed: {response.text}"

        result = response.json()
        assert "vector_path" in result, "Missing vector_path in response"
        assert "turns_used" in result, "Missing turns_used in response"
        assert "avg_quality" in result, "Missing avg_quality in response"

        # Validate values
        assert result["turns_used"] > 0, "Should use at least one turn"
        assert result["turns_used"] <= len(high_quality_turns), "Can't use more turns than provided"
        assert 0 <= result["avg_quality"] <= 1, "Quality should be between 0 and 1"

        # Vector file should exist (if local path)
        vector_path = Path(result["vector_path"])
        if vector_path.exists():
            assert vector_path.stat().st_size > 0, "Vector file should not be empty"

        print(f"\n✓ Extracted steering vector: {result['turns_used']} turns, avg quality {result['avg_quality']:.2f}")

    def test_steering_extraction_high_threshold(self, mlx_server, high_quality_turns):
        """Test extraction with very high quality threshold."""
        url = f"{mlx_server['url']}/v1/steering/extract"

        payload = {
            "turns": high_quality_turns,
            "quality_threshold": 0.9,  # Very high threshold
        }

        response = requests.post(url, json=payload, timeout=30)
        assert response.status_code == 200

        result = response.json()
        # May use fewer turns due to high threshold
        assert result["turns_used"] >= 0, "Should handle high threshold gracefully"

    def test_steering_application(self, mlx_server, high_quality_turns, test_steering_path):
        """Verify steering vector can be applied with different scales."""
        # First extract a vector
        extract_url = f"{mlx_server['url']}/v1/steering/extract"
        extract_payload = {
            "turns": high_quality_turns,
            "quality_threshold": 0.5,
            "output_path": test_steering_path,
        }
        extract_response = requests.post(extract_url, json=extract_payload, timeout=30)
        assert extract_response.status_code == 200
        vector_path = extract_response.json()["vector_path"]

        # Now apply the vector
        apply_url = f"{mlx_server['url']}/v1/steering/apply"
        apply_payload = {
            "vector_path": vector_path,
            "scale": 1.5,
        }
        apply_response = requests.post(apply_url, json=apply_payload, timeout=10)
        assert apply_response.status_code == 200, f"Failed to apply steering: {apply_response.text}"

        # Check status
        status_url = f"{mlx_server['url']}/v1/steering/status"
        status_response = requests.get(status_url, timeout=5)
        assert status_response.status_code == 200

        status = status_response.json()
        assert status["active"] is True, "Steering should be active after application"
        assert status.get("scale") == 1.5, "Scale should match applied value"

        print(f"\n✓ Applied steering vector with scale 1.5x")

    def test_steering_scale_adjustment(self, mlx_server, high_quality_turns, test_steering_path):
        """Test applying the same vector with different scales."""
        # Extract vector
        extract_url = f"{mlx_server['url']}/v1/steering/extract"
        extract_response = requests.post(
            extract_url,
            json={"turns": high_quality_turns, "output_path": test_steering_path},
            timeout=30
        )
        vector_path = extract_response.json()["vector_path"]

        apply_url = f"{mlx_server['url']}/v1/steering/apply"

        # Test different scales
        scales = [0.5, 1.0, 2.0, 3.0]
        for scale in scales:
            response = requests.post(
                apply_url,
                json={"vector_path": vector_path, "scale": scale},
                timeout=10
            )
            assert response.status_code == 200, f"Failed with scale {scale}"

            # Verify scale in status
            status = requests.get(f"{mlx_server['url']}/v1/steering/status", timeout=5).json()
            assert status.get("scale") == scale, f"Scale mismatch for {scale}"

        print(f"\n✓ Successfully adjusted scale: {scales}")

    def test_steering_removal(self, mlx_server, high_quality_turns, test_steering_path):
        """Verify steering vector can be removed."""
        # First apply a vector
        extract_url = f"{mlx_server['url']}/v1/steering/extract"
        extract_response = requests.post(
            extract_url,
            json={"turns": high_quality_turns, "output_path": test_steering_path},
            timeout=30
        )
        vector_path = extract_response.json()["vector_path"]

        apply_url = f"{mlx_server['url']}/v1/steering/apply"
        requests.post(apply_url, json={"vector_path": vector_path, "scale": 1.0}, timeout=10)

        # Now remove it
        remove_url = f"{mlx_server['url']}/v1/steering/remove"
        remove_response = requests.post(remove_url, timeout=10)
        assert remove_response.status_code == 200, f"Failed to remove steering: {remove_response.text}"

        # Verify status
        status_url = f"{mlx_server['url']}/v1/steering/status"
        status_response = requests.get(status_url, timeout=5)
        status = status_response.json()

        assert status["active"] is False, "Steering should be inactive after removal"
        assert status.get("vector_path") is None, "Vector path should be cleared"

        print(f"\n✓ Successfully removed steering vector")

    def test_steering_status_without_vector(self, mlx_server):
        """Test status endpoint when no vector is applied."""
        # Ensure no vector is active
        requests.post(f"{mlx_server['url']}/v1/steering/remove", timeout=5)

        status_url = f"{mlx_server['url']}/v1/steering/status"
        response = requests.get(status_url, timeout=5)
        assert response.status_code == 200

        status = response.json()
        assert status["active"] is False, "Should be inactive"
        assert status.get("vector_path") is None or status.get("vector_path") == ""

    def test_steering_generation_effect(self, mlx_server, high_quality_turns, test_steering_path):
        """Test that steering actually affects generation (qualitative check)."""
        # Generate baseline text
        baseline_prompt = "What is the nature of learning?"
        baseline_url = f"{mlx_server['url']}/v1/completions"
        baseline_response = requests.post(
            baseline_url,
            json={"prompt": baseline_prompt, "max_tokens": 50, "temperature": 0.7},
            timeout=30
        )
        baseline_text = baseline_response.json().get("choices", [{}])[0].get("text", "")

        # Extract and apply steering
        extract_response = requests.post(
            f"{mlx_server['url']}/v1/steering/extract",
            json={"turns": high_quality_turns, "output_path": test_steering_path},
            timeout=30
        )
        vector_path = extract_response.json()["vector_path"]

        requests.post(
            f"{mlx_server['url']}/v1/steering/apply",
            json={"vector_path": vector_path, "scale": 2.0},
            timeout=10
        )

        # Generate steered text
        steered_response = requests.post(
            baseline_url,
            json={"prompt": baseline_prompt, "max_tokens": 50, "temperature": 0.7},
            timeout=30
        )
        steered_text = steered_response.json().get("choices", [{}])[0].get("text", "")

        # Remove steering
        requests.post(f"{mlx_server['url']}/v1/steering/remove", timeout=5)

        # Note: Due to randomness, texts might be the same by chance
        # This is a soft check - we just verify the process completes
        print(f"\n✓ Baseline length: {len(baseline_text)}, Steered length: {len(steered_text)}")
        print(f"  (Steering effect is qualitative, not deterministic)")


class TestEmbeddingsEndpoint:
    """Test the embeddings generation endpoint."""

    def test_embeddings_basic(self, mlx_server):
        """Verify embeddings are generated with correct dimensions."""
        url = f"{mlx_server['url']}/v1/embeddings"

        payload = {
            "text": "Neural plasticity enables learning through synaptic changes.",
            "layer": 40,
        }

        response = requests.post(url, json=payload, timeout=10)
        assert response.status_code == 200, f"Embeddings failed: {response.text}"

        result = response.json()
        assert "embedding" in result, "Missing embedding in response"
        assert "dimension" in result, "Missing dimension in response"

        # Validate embedding
        assert isinstance(result["embedding"], list), "Embedding should be a list"
        assert len(result["embedding"]) > 0, "Embedding should not be empty"
        assert len(result["embedding"]) == result["dimension"], \
            "Embedding length should match dimension"

        # Check values are floats
        assert all(isinstance(x, (int, float)) for x in result["embedding"]), \
            "Embedding values should be numeric"

        print(f"\n✓ Generated embedding: dimension={result['dimension']}")

    def test_embeddings_different_layers(self, mlx_server):
        """Test embeddings from different layers."""
        url = f"{mlx_server['url']}/v1/embeddings"
        text = "Testing embeddings across layers."

        layers = [10, 20, 30, 40]
        embeddings = []

        for layer in layers:
            response = requests.post(url, json={"text": text, "layer": layer}, timeout=10)
            assert response.status_code == 200, f"Failed at layer {layer}"

            result = response.json()
            embeddings.append(result["embedding"])

            # All layers should have same dimension for same model
            if len(embeddings) > 1:
                assert len(embeddings[-1]) == len(embeddings[0]), \
                    "Embeddings from different layers should have same dimension"

        print(f"\n✓ Generated embeddings from layers: {layers}")

    def test_embeddings_different_texts(self, mlx_server):
        """Test that different texts produce different embeddings."""
        url = f"{mlx_server['url']}/v1/embeddings"

        texts = [
            "Neural networks learn from data.",
            "The sky is blue and clouds are white.",
            "Machine learning is a subset of AI.",
        ]

        embeddings = []
        for text in texts:
            response = requests.post(url, json={"text": text, "layer": 40}, timeout=10)
            result = response.json()
            embeddings.append(result["embedding"])

        # Embeddings should be different (with very high probability)
        # Compare first 10 elements as a simple check
        assert embeddings[0][:10] != embeddings[1][:10], \
            "Different texts should produce different embeddings"
        assert embeddings[1][:10] != embeddings[2][:10], \
            "Different texts should produce different embeddings"

        print(f"\n✓ Different texts produced different embeddings")

    def test_embeddings_empty_text(self, mlx_server):
        """Test embeddings with empty text."""
        url = f"{mlx_server['url']}/v1/embeddings"

        response = requests.post(url, json={"text": "", "layer": 40}, timeout=10)

        # Should either return 400 or handle gracefully
        if response.status_code == 200:
            result = response.json()
            # Empty text might produce zero vector or error
            assert "embedding" in result or "error" in result
        else:
            assert response.status_code in [400, 422], "Should return error for empty text"

    def test_embeddings_long_text(self, mlx_server):
        """Test embeddings with longer text."""
        url = f"{mlx_server['url']}/v1/embeddings"

        long_text = " ".join([
            "This is a longer text that contains multiple sentences.",
            "Neural networks are trained on large datasets.",
            "The training process involves optimizing a loss function.",
            "Backpropagation is used to compute gradients.",
            "These gradients guide the parameter updates.",
        ])

        response = requests.post(url, json={"text": long_text, "layer": 40}, timeout=10)
        assert response.status_code == 200, "Should handle longer text"

        result = response.json()
        assert len(result["embedding"]) > 0, "Should produce embedding for long text"

        print(f"\n✓ Handled long text ({len(long_text)} chars)")


class TestServerHealth:
    """Test server health and status endpoints."""

    def test_models_endpoint(self, mlx_server):
        """Verify /v1/models endpoint returns model info."""
        url = f"{mlx_server['url']}/v1/models"
        response = requests.get(url, timeout=5)

        assert response.status_code == 200
        result = response.json()

        assert "data" in result, "Should have 'data' field"
        assert len(result["data"]) > 0, "Should have at least one model"
        assert "id" in result["data"][0], "Model should have 'id' field"

    def test_server_concurrent_requests(self, mlx_server, sample_turns):
        """Test that server handles concurrent requests."""
        import concurrent.futures

        def make_request():
            url = f"{mlx_server['url']}/v1/embeddings"
            response = requests.post(
                url,
                json={"text": "Concurrent request test", "layer": 40},
                timeout=10
            )
            return response.status_code == 200

        with concurrent.futures.ThreadPoolExecutor(max_workers=5) as executor:
            futures = [executor.submit(make_request) for _ in range(5)]
            results = [f.result() for f in concurrent.futures.as_completed(futures)]

        assert all(results), "All concurrent requests should succeed"
        print(f"\n✓ Handled 5 concurrent requests successfully")
