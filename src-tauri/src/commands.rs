use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::db;
use crate::models::Provider;
use crate::orchestrator::TaskRouter;

#[derive(Debug, Serialize)]
pub struct TaskSubmission {
    pub task_id: String,
    pub routed_to: String,
    pub reason: String,
    pub complexity: f32,
}

#[derive(Debug, Deserialize)]
pub struct SubmitTaskInput {
    pub prompt: String,
    pub force_provider: Option<String>,
}

#[tauri::command]
pub async fn submit_task(
    app: AppHandle,
    input: SubmitTaskInput,
) -> Result<TaskSubmission, String> {
    let decision = match &input.force_provider {
        Some(p) => {
            let provider = match p.as_str() {
                "anthropic" | "claude" => Provider::Anthropic,
                "ollama" | "gemma" => Provider::Ollama,
                "openai" | "codex" => Provider::OpenAI,
                _ => return Err(format!("unknown provider: {p}")),
            };
            TaskRouter::force_provider(provider)
        }
        None => TaskRouter::route(&input.prompt),
    };

    let task_id = uuid::Uuid::new_v4().to_string();

    // Emit routing event to frontend
    let _ = app.emit("task-routed", serde_json::json!({
        "task_id": task_id,
        "provider": decision.provider,
        "reason": decision.reason,
        "prompt": input.prompt,
    }));

    Ok(TaskSubmission {
        task_id,
        routed_to: format!("{:?}", decision.provider).to_lowercase(),
        reason: decision.reason,
        complexity: decision.complexity,
    })
}

#[tauri::command]
pub async fn list_models() -> Result<Vec<serde_json::Value>, String> {
    Ok(vec![
        serde_json::json!({
            "id": "claude-opus-4-6",
            "name": "Claude Opus",
            "provider": "anthropic",
            "role": "Reasoning & Planning",
            "cost": "$$$",
        }),
        serde_json::json!({
            "id": "gemma3:27b",
            "name": "Gemma (Local)",
            "provider": "ollama",
            "role": "Implementation",
            "cost": "Free",
        }),
        serde_json::json!({
            "id": "gpt-4o",
            "name": "Codex (OpenAI)",
            "provider": "openai",
            "role": "Adversarial Review",
            "cost": "$$",
        }),
    ])
}

#[tauri::command]
pub async fn get_session_history() -> Result<Vec<db::models::Session>, String> {
    let sessions = sqlx::query_as::<_, db::models::Session>(
        "SELECT id, created_at, title, status FROM sessions ORDER BY created_at DESC LIMIT 50"
    )
    .fetch_all(db::pool())
    .await
    .map_err(|e| format!("db error: {e}"))?;

    Ok(sessions)
}

#[tauri::command]
pub async fn get_token_usage() -> Result<Vec<db::models::TokenUsage>, String> {
    let usage = sqlx::query_as::<_, db::models::TokenUsage>(
        "SELECT model, date, tokens_in, tokens_out, cost_usd FROM token_usage ORDER BY date DESC LIMIT 30"
    )
    .fetch_all(db::pool())
    .await
    .map_err(|e| format!("db error: {e}"))?;

    Ok(usage)
}
