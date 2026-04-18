use anyhow::{anyhow, Context};
use async_trait::async_trait;
use futures::stream::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::traits::{CompletionRequest, CompletionStream, ModelClient, ModelInfo, Provider, StreamChunk};

pub struct OllamaClient {
    client: Client,
    base_url: String,
    model: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    options: Options,
}

#[derive(Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct Options {
    temperature: f32,
    num_predict: u32,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: Option<ResponseMessage>,
    done: bool,
    #[serde(default)]
    prompt_eval_count: Option<u32>,
    #[serde(default)]
    eval_count: Option<u32>,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

#[derive(Deserialize)]
struct TagsResponse {
    models: Vec<TagModel>,
}

#[derive(Deserialize)]
struct TagModel {
    name: String,
}

impl OllamaClient {
    pub fn new(base_url: String, model: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            model,
        }
    }

    pub fn default_gemma() -> Self {
        Self::new(
            "http://localhost:11434".to_string(),
            "gemma3:27b".to_string(),
        )
    }

    pub async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        let resp: TagsResponse = self.client
            .get(format!("{}/api/tags", self.base_url))
            .send()
            .await
            .context("ollama not reachable")?
            .json()
            .await
            .context("failed to parse ollama tags")?;

        Ok(resp.models.into_iter().map(|m| m.name).collect())
    }
}

#[async_trait]
impl ModelClient for OllamaClient {
    async fn complete(&self, request: CompletionRequest) -> anyhow::Result<CompletionStream> {
        let mut messages = Vec::new();
        if let Some(system) = request.system {
            messages.push(ChatMessage {
                role: "system".to_string(),
                content: system,
            });
        }
        messages.push(ChatMessage {
            role: "user".to_string(),
            content: request.prompt,
        });

        let chat_req = ChatRequest {
            model: self.model.clone(),
            messages,
            stream: true,
            options: Options {
                temperature: request.temperature,
                num_predict: request.max_tokens,
            },
        };

        let response = self.client
            .post(format!("{}/api/chat", self.base_url))
            .json(&chat_req)
            .send()
            .await
            .context("ollama request failed")?;

        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("ollama error: {body}"));
        }

        let model = self.model.clone();
        let stream = response
            .bytes_stream()
            .filter_map(move |chunk| {
                let model = model.clone();
                async move {
                    let bytes = match chunk {
                        Ok(b) => b,
                        Err(e) => return Some(Err(anyhow!("stream error: {e}"))),
                    };

                    let parsed: ChatResponse = match serde_json::from_slice(&bytes) {
                        Ok(p) => p,
                        Err(_) => return None,
                    };

                    let text = parsed
                        .message
                        .map(|m| m.content)
                        .unwrap_or_default();

                    Some(Ok(StreamChunk {
                        text,
                        done: parsed.done,
                        model: model.clone(),
                        tokens_in: parsed.prompt_eval_count,
                        tokens_out: parsed.eval_count,
                    }))
                }
            });

        Ok(Box::pin(stream))
    }

    fn info(&self) -> ModelInfo {
        ModelInfo {
            id: self.model.clone(),
            name: "Gemma (Ollama)".to_string(),
            provider: Provider::Ollama,
            available: true,
            cost_per_1k_input: 0.0,
            cost_per_1k_output: 0.0,
        }
    }

    async fn health_check(&self) -> bool {
        self.client
            .get(format!("{}/api/tags", self.base_url))
            .send()
            .await
            .is_ok_and(|r| r.status().is_success())
    }
}
