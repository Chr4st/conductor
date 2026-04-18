use futures::StreamExt;
use tauri::{AppHandle, Emitter};

use crate::models::{CompletionRequest, ModelClient, Provider};
use crate::db;

use std::sync::Arc;

pub async fn run_stream(
    app: &AppHandle,
    client: &Arc<dyn ModelClient>,
    provider: Provider,
    task_id: &str,
    request: CompletionRequest,
) {
    let event_name = match provider {
        Provider::Anthropic => "stream-anthropic",
        Provider::Ollama => "stream-ollama",
        Provider::OpenAI => "stream-openai",
    };

    let mut stream = match client.complete(request).await {
        Ok(s) => s,
        Err(e) => {
            let _ = app.emit(
                event_name,
                serde_json::json!({
                    "task_id": task_id,
                    "text": "",
                    "done": true,
                    "error": e.to_string(),
                }),
            );
            return;
        }
    };

    let mut total_text = String::new();

    while let Some(chunk) = stream.next().await {
        match chunk {
            Ok(c) => {
                total_text.push_str(&c.text);
                let _ = app.emit(
                    event_name,
                    serde_json::json!({
                        "task_id": task_id,
                        "text": c.text,
                        "done": c.done,
                        "model": c.model,
                    }),
                );
            }
            Err(e) => {
                let _ = app.emit(
                    event_name,
                    serde_json::json!({
                        "task_id": task_id,
                        "text": "",
                        "done": true,
                        "error": e.to_string(),
                    }),
                );
                return;
            }
        }
    }

    if let Err(e) = persist_completion(provider, &total_text).await {
        tracing::warn!("failed to persist completion: {e}");
    }
}

async fn persist_completion(provider: Provider, _text: &str) -> anyhow::Result<()> {
    let model = match provider {
        Provider::Anthropic => "claude",
        Provider::Ollama => "gemma",
        Provider::OpenAI => "codex",
    };

    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();

    sqlx::query(
        "INSERT INTO token_usage (model, date, tokens_in, tokens_out, cost_usd)
         VALUES (?1, ?2, 0, 0, 0.0)
         ON CONFLICT(model, date) DO UPDATE SET tokens_out = tokens_out + 1",
    )
    .bind(model)
    .bind(&today)
    .execute(db::pool())
    .await?;

    Ok(())
}
