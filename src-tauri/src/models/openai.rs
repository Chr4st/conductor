use anyhow::{anyhow, Context};
use async_trait::async_trait;
use eventsource_stream::Eventsource;
use futures::stream::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::traits::{CompletionRequest, CompletionStream, ModelClient, ModelInfo, Provider, StreamChunk};

pub struct OpenAIClient {
    client: Client,
    api_key: String,
    model: String,
}

#[derive(Serialize)]
struct ChatCompletionRequest {
    model: String,
    messages: Vec<ChatMessage>,
    max_tokens: u32,
    temperature: f32,
    stream: bool,
}

#[derive(Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatCompletionChunk {
    choices: Vec<ChunkChoice>,
    #[serde(default)]
    usage: Option<ChunkUsage>,
}

#[derive(Deserialize)]
struct ChunkChoice {
    delta: ChunkDelta,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct ChunkDelta {
    #[serde(default)]
    content: Option<String>,
}

#[derive(Deserialize)]
struct ChunkUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
}

impl OpenAIClient {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model,
        }
    }

    pub fn from_env() -> anyhow::Result<Self> {
        let api_key = std::env::var("OPENAI_API_KEY")
            .context("OPENAI_API_KEY not set")?;
        Ok(Self::new(api_key, "gpt-4o".to_string()))
    }
}

#[async_trait]
impl ModelClient for OpenAIClient {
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

        let api_req = ChatCompletionRequest {
            model: self.model.clone(),
            messages,
            max_tokens: request.max_tokens,
            temperature: request.temperature,
            stream: true,
        };

        let response = self.client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&api_req)
            .send()
            .await
            .context("openai request failed")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("openai API error {status}: {body}"));
        }

        let model = self.model.clone();
        let byte_stream = response.bytes_stream();
        let chunk_stream = byte_stream.eventsource();

        let stream = chunk_stream.filter_map(move |event| {
            let model = model.clone();
            async move {
                let event = match event {
                    Ok(e) => e,
                    Err(e) => return Some(Err(anyhow!("SSE error: {e}"))),
                };

                if event.data == "[DONE]" {
                    return Some(Ok(StreamChunk {
                        text: String::new(),
                        done: true,
                        model: model.clone(),
                        tokens_in: None,
                        tokens_out: None,
                    }));
                }

                let parsed: ChatCompletionChunk = match serde_json::from_str(&event.data) {
                    Ok(p) => p,
                    Err(_) => return None,
                };

                let choice = parsed.choices.first()?;
                let text = choice.delta.content.clone().unwrap_or_default();
                let done = choice.finish_reason.is_some();

                Some(Ok(StreamChunk {
                    text,
                    done,
                    model: model.clone(),
                    tokens_in: parsed.usage.as_ref().map(|u| u.prompt_tokens),
                    tokens_out: parsed.usage.as_ref().map(|u| u.completion_tokens),
                }))
            }
        });

        Ok(Box::pin(stream))
    }

    fn info(&self) -> ModelInfo {
        ModelInfo {
            id: self.model.clone(),
            name: "Codex (OpenAI)".to_string(),
            provider: Provider::OpenAI,
            available: true,
            cost_per_1k_input: 0.005,
            cost_per_1k_output: 0.015,
        }
    }

    async fn health_check(&self) -> bool {
        self.client
            .get("https://api.openai.com/v1/models")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .is_ok_and(|r| r.status().is_success())
    }
}
