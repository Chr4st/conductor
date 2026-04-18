use anyhow::{anyhow, Context};
use async_trait::async_trait;
use futures::stream::StreamExt;
use tokio::io::AsyncBufReadExt;
use tokio::process::Command;

use super::traits::{
    CompletionRequest, CompletionStream, ModelClient, ModelInfo, Provider, StreamChunk,
};

pub struct ClaudeCliClient {
    cli_path: String,
}

impl ClaudeCliClient {
    pub fn new(cli_path: String) -> Self {
        Self { cli_path }
    }
}

#[async_trait]
impl ModelClient for ClaudeCliClient {
    async fn complete(&self, request: CompletionRequest) -> anyhow::Result<CompletionStream> {
        let mut cmd = Command::new(&self.cli_path);
        cmd.arg("-p")
            .arg("--output-format")
            .arg("stream-json")
            .arg("--bare");

        if let Some(ref system) = request.system {
            cmd.arg("--append-system-prompt").arg(system);
        }

        cmd.arg(&request.prompt);
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::null());

        let mut child = cmd.spawn().context("failed to spawn claude CLI")?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| anyhow!("no stdout from claude process"))?;

        let reader = tokio::io::BufReader::new(stdout);
        let lines = tokio_stream::wrappers::LinesStream::new(reader.lines());

        let stream = lines.filter_map(|line| async move {
            let line = match line {
                Ok(l) => l,
                Err(e) => return Some(Err(anyhow!("read error: {e}"))),
            };

            if line.trim().is_empty() {
                return None;
            }

            let parsed: serde_json::Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => return None,
            };

            let event_type = parsed.get("type").and_then(|t| t.as_str()).unwrap_or("");

            match event_type {
                "content_block_delta" => {
                    let text = parsed
                        .pointer("/delta/text")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string();
                    if text.is_empty() {
                        return None;
                    }
                    Some(Ok(StreamChunk {
                        text,
                        done: false,
                        model: "claude-cli".into(),
                        tokens_in: None,
                        tokens_out: None,
                    }))
                }
                "message_stop" => Some(Ok(StreamChunk {
                    text: String::new(),
                    done: true,
                    model: "claude-cli".into(),
                    tokens_in: None,
                    tokens_out: None,
                })),
                "result" => {
                    let text = parsed
                        .get("result")
                        .and_then(|r| r.as_str())
                        .unwrap_or("")
                        .to_string();
                    Some(Ok(StreamChunk {
                        text,
                        done: true,
                        model: "claude-cli".into(),
                        tokens_in: None,
                        tokens_out: None,
                    }))
                }
                _ => None,
            }
        });

        tokio::spawn(async move {
            let _ = child.wait().await;
        });

        Ok(Box::pin(stream))
    }

    fn info(&self) -> ModelInfo {
        ModelInfo {
            id: "claude-cli".into(),
            name: "Claude (CLI)".into(),
            provider: Provider::Anthropic,
            available: true,
            cost_per_1k_input: 0.0,
            cost_per_1k_output: 0.0,
        }
    }

    async fn health_check(&self) -> bool {
        Command::new(&self.cli_path)
            .arg("--version")
            .output()
            .await
            .is_ok_and(|o| o.status.success())
    }
}
