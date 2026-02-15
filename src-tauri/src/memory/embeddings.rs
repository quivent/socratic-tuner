//! Embedding Client for MLX Server Integration
//!
//! Fetches embeddings from the MLX server's /v1/embeddings endpoint.

use crate::mlx::{SOCRATIC_SERVER_PORT, MLX_SERVER_HOST};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const MLX_SERVER_PORT: u16 = SOCRATIC_SERVER_PORT;

/// Request to get embeddings
#[derive(Debug, Clone, Serialize)]
struct EmbeddingRequest {
    text: String,
    layer: i32,
}

/// Response from embeddings endpoint
#[derive(Debug, Clone, Deserialize)]
struct EmbeddingResponse {
    embedding: Vec<f32>,
    /// Dimension is part of the API response but not used directly (embedding.len() suffices)
    #[allow(dead_code)]
    dimension: usize,
}

/// Client for fetching embeddings from MLX server
pub struct EmbeddingClient {
    http_client: reqwest::Client,
    base_url: String,
}

impl EmbeddingClient {
    /// Create a new embedding client
    pub fn new() -> Self {
        Self {
            http_client: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .expect("Failed to create HTTP client"),
            base_url: format!("http://{}:{}", MLX_SERVER_HOST, MLX_SERVER_PORT),
        }
    }

    /// Get embedding for text from a specific layer
    ///
    /// Layer 40 is used by default for semantic content (mid-network).
    pub async fn get_embedding(&self, text: &str, layer: i32) -> Result<Vec<f32>, String> {
        let url = format!("{}/v1/embeddings", self.base_url);

        let request = EmbeddingRequest {
            text: text.to_string(),
            layer,
        };

        let response = self
            .http_client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("Failed to send request: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Server returned error: {}", response.status()));
        }

        let embedding_response: EmbeddingResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        Ok(embedding_response.embedding)
    }

    /// Get embedding from layer 40 (default semantic layer)
    pub async fn get_semantic_embedding(&self, text: &str) -> Result<Vec<f32>, String> {
        self.get_embedding(text, 40).await
    }

    /// Check if the MLX server is available
    pub async fn check_availability(&self) -> bool {
        let url = format!("{}/v1/models", self.base_url);
        match self.http_client.get(&url).send().await {
            Ok(response) => response.status().is_success(),
            Err(_) => false,
        }
    }
}

impl Default for EmbeddingClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires running MLX server
    async fn test_get_embedding() {
        let client = EmbeddingClient::new();
        let text = "Hello, world!";

        match client.get_semantic_embedding(text).await {
            Ok(embedding) => {
                assert_eq!(embedding.len(), 4096); // Expected dimension
            }
            Err(e) => {
                println!("Test skipped (server not running): {}", e);
            }
        }
    }
}
