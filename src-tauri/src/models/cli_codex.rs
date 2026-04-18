use anyhow::{anyhow, Context};
use async_trait::async_trait;
use tokio::process::Command;

use super::traits::{
    CompletionRequest, CompletionStream, ModelClient, ModelInfo, Provider, StreamChunk,
};

pub struct CodexCliClient {
    cli_path: String,
}

impl CodexCliClient {
    pub fn new(cli_path: String) -> Self {
        Self { cli_path }
    }
}

#[async_trait]
impl ModelClient for CodexCliClient {
    async fn complete(&self, request: CompletionRequest) -> anyhow::Result<CompletionStream> {
        let mut cmd = Command::new(&self.cli_path);
        cmd.arg("exec").arg("--json");

        cmd.arg(&request.prompt);
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::null());

        let output = cmd.output().await.context("failed to run codex CLI")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("codex exited with {}: {stderr}", output.status));
        }

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();

        let text = match serde_json::from_str::<serde_json::Value>(&stdout) {
            Ok(v) => v
                .get("output")
                .or_else(|| v.get("result"))
                .or_else(|| v.get("text"))
                .and_then(|t| t.as_str())
                .unwrap_or_else(|| stdout.as_str())
                .to_string(),
            Err(_) => stdout,
        };

        let chunk = StreamChunk {
            text,
            done: true,
            model: "codex-cli".into(),
            tokens_in: None,
            tokens_out: None,
        };

        let stream = futures::stream::once(async { Ok(chunk) });
        Ok(Box::pin(stream))
    }

    fn info(&self) -> ModelInfo {
        ModelInfo {
            id: "codex-cli".into(),
            name: "Codex (CLI)".into(),
            provider: Provider::OpenAI,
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
