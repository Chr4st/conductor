pub mod anthropic;
pub mod cli_claude;
pub mod cli_codex;
pub mod ollama;
pub mod openai;
pub mod traits;

pub use traits::{CompletionRequest, CompletionStream, ModelClient, ModelInfo, Provider, StreamChunk};
