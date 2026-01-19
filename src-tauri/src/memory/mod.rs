//! Episodic Memory System
//!
//! Provides cross-session memory via vector search for instant recall.
//! Complements parametric learning (LoRA) with episodic recall (RAG).
//!
//! Three memory systems (biological parallel):
//! - Working Memory: KV Cache (single session, 8k tokens)
//! - Episodic Memory: Vector DB (cross-session, unlimited) ← THIS MODULE
//! - Parametric Memory: LoRA Weights (permanent identity)

pub mod embeddings;
pub mod episodic;
pub mod retrieval;

pub use embeddings::EmbeddingClient;
pub use episodic::{EpisodicMemory, RetrievedTurn, MemoryStats};
pub use retrieval::MemoryRetriever;
