use anyhow::{anyhow, Context};
use async_trait::async_trait;
use eventsource_stream::Eventsource;
use futures::stream::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::traits::{CompletionRequest, CompletionStream, ModelClient, ModelInfo, Provider, StreamChunk};

pub struct AnthropicClient {
    client: Client,
    api_key: String,
    model: String,
}

#[derive(Serialize)]
struct ApiRequest {
    model: String,
    max_tokens: u32,
    stream: bool,
    messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    temperature: f32,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum SseEvent {
    #[serde(rename = "content_block_delta")]
    ContentBlockDelta { delta: Delta },
    #[serde(rename = "message_delta")]
    MessageDelta { usage: Option<Usage> },
    #[serde(rename = "message_stop")]
    MessageStop,
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Delta {
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(default)]
    output_tokens: u32,
}

impl AnthropicClient {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model,
        }
    }

    pub fn from_env() -> anyhow::Result<Self> {
        let api_key = std::env::var("ANTHROPIC_API_KEY")
            .context("ANTHROPIC_API_KEY not set")?;
        Ok(Self::new(api_key, "claude-opus-4-6".to_string()))
    }
}

#[async_trait]
impl ModelClient for AnthropicClient {
    async fn complete(&self, request: CompletionRequest) -> anyhow::Result<CompletionStream> {
        let api_req = ApiRequest {
            model: self.model.clone(),
            max_tokens: request.max_tokens,
            stream: true,
            messages: vec![Message {
                role: "user".to_string(),
                content: request.prompt,
            }],
            system: request.system,
            temperature: request.temperature,
        };

        let response = self.client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&api_req)
            .send()
            .await
            .context("anthropic request failed")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow!("anthropic API error {status}: {body}"));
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
                    return None;
                }

                let parsed: SseEvent = match serde_json::from_str(&event.data) {
                    Ok(p) => p,
                    Err(_) => return None,
                };

                match parsed {
                    SseEvent::ContentBlockDelta { delta } => Some(Ok(StreamChunk {
                        text: delta.text,
                        done: false,
                        model: model.clone(),
                        tokens_in: None,
                        tokens_out: None,
                    })),
                    SseEvent::MessageDelta { usage } => Some(Ok(StreamChunk {
                        text: String::new(),
                        done: false,
                        model: model.clone(),
                        tokens_in: None,
                        tokens_out: usage.map(|u| u.output_tokens),
                    })),
                    SseEvent::MessageStop => Some(Ok(StreamChunk {
                        text: String::new(),
                        done: true,
                        model: model.clone(),
                        tokens_in: None,
                        tokens_out: None,
                    })),
                    SseEvent::Other => None,
                }
            }
        });

        Ok(Box::pin(stream))
    }

    fn info(&self) -> ModelInfo {
        ModelInfo {
            id: self.model.clone(),
            name: "Claude Opus".to_string(),
            provider: Provider::Anthropic,
            available: true,
            cost_per_1k_input: 0.015,
            cost_per_1k_output: 0.075,
        }
    }

    async fn health_check(&self) -> bool {
        self.client
            .get("https://api.anthropic.com/v1/models")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .send()
            .await
            .is_ok_and(|r| r.status().is_success())
    }
}
