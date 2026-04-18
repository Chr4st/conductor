use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use std::path::PathBuf;

use crate::db;
use crate::git;
use crate::github;
use crate::models::{CompletionRequest, Provider};
use crate::orchestrator::TaskRouter;
use crate::skills;
use crate::state::AppState;
use crate::streaming;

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
    pub context_files: Option<Vec<String>>,
    pub repo_path: Option<String>,
}

#[tauri::command]
pub async fn submit_task(
    app: AppHandle,
    input: SubmitTaskInput,
) -> Result<TaskSubmission, String> {
    let is_skill = input.prompt.starts_with('/');

    let decision = if is_skill {
        TaskRouter::force_provider(Provider::Anthropic)
    } else {
        match &input.force_provider {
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
        }
    };

    let task_id = uuid::Uuid::new_v4().to_string();

    let _ = app.emit(
        "task-routed",
        serde_json::json!({
            "task_id": task_id,
            "provider": decision.provider,
            "reason": decision.reason,
            "prompt": input.prompt,
        }),
    );

    let state = AppState::get();
    let client = state
        .client(decision.provider)
        .ok_or_else(|| format!("{:?} not configured", decision.provider))?
        .clone();

    let system = match decision.provider {
        Provider::Anthropic => Some(
            "You are an expert software architect. Reason carefully, \
             plan before implementing, and explain trade-offs."
                .to_string(),
        ),
        Provider::Ollama => Some(
            "You are a fast, precise code implementer. \
             Write clean, minimal code that solves the task."
                .to_string(),
        ),
        Provider::OpenAI => Some(
            "You are an adversarial code reviewer. \
             Find bugs, security issues, and suggest improvements."
                .to_string(),
        ),
    };

    let full_prompt = build_prompt_with_context(
        &input.prompt,
        input.context_files.as_deref(),
        input.repo_path.as_deref(),
    );

    let request = CompletionRequest::new(full_prompt).with_system(
        system.unwrap_or_default(),
    );

    let app_clone = app.clone();
    let tid = task_id.clone();
    let provider = decision.provider;

    tauri::async_runtime::spawn(async move {
        streaming::run_stream(&app_clone, &client, provider, &tid, request).await;
    });

    Ok(TaskSubmission {
        task_id,
        routed_to: format!("{:?}", decision.provider).to_lowercase(),
        reason: decision.reason,
        complexity: decision.complexity,
    })
}

const MAX_CONTEXT_BYTES: usize = 50_000;

fn build_prompt_with_context(
    prompt: &str,
    context_files: Option<&[String]>,
    repo_path: Option<&str>,
) -> String {
    let files = match (context_files, repo_path) {
        (Some(files), Some(repo)) if !files.is_empty() => {
            let repo = PathBuf::from(repo);
            let mut ctx = String::new();
            let mut total = 0usize;

            for rel in files {
                let full = repo.join(rel);
                if let Ok(content) = std::fs::read_to_string(&full) {
                    if total + content.len() > MAX_CONTEXT_BYTES {
                        break;
                    }
                    ctx.push_str(&format!("--- {rel} ---\n{content}\n\n"));
                    total += content.len();
                }
            }
            Some(ctx)
        }
        _ => None,
    };

    match files {
        Some(ctx) => format!(
            "Context files:\n{ctx}\n---\n\nTask: {prompt}"
        ),
        None => prompt.to_string(),
    }
}

#[tauri::command]
pub async fn list_models() -> Result<Vec<serde_json::Value>, String> {
    let state = AppState::get();
    let mut models = Vec::new();

    if let Some(c) = &state.claude {
        let info = c.info();
        models.push(serde_json::json!({
            "id": info.id,
            "name": info.name,
            "provider": "anthropic",
            "role": "Reasoning & Planning",
            "available": info.available,
            "cost_per_1k_input": info.cost_per_1k_input,
        }));
    }

    if let Some(c) = &state.gemma {
        let info = c.info();
        models.push(serde_json::json!({
            "id": info.id,
            "name": info.name,
            "provider": "ollama",
            "role": "Implementation",
            "available": info.available,
            "cost_per_1k_input": info.cost_per_1k_input,
        }));
    }

    if let Some(c) = &state.codex {
        let info = c.info();
        models.push(serde_json::json!({
            "id": info.id,
            "name": info.name,
            "provider": "openai",
            "role": "Adversarial Review",
            "available": info.available,
            "cost_per_1k_input": info.cost_per_1k_input,
        }));
    }

    Ok(models)
}

#[tauri::command]
pub async fn check_model_health() -> Result<serde_json::Value, String> {
    let state = AppState::get();
    let claude_ok = match &state.claude {
        Some(c) => c.health_check().await,
        None => false,
    };
    let gemma_ok = match &state.gemma {
        Some(c) => c.health_check().await,
        None => false,
    };
    let codex_ok = match &state.codex {
        Some(c) => c.health_check().await,
        None => false,
    };
    Ok(serde_json::json!({
        "claude": claude_ok,
        "gemma": gemma_ok,
        "codex": codex_ok,
    }))
}

#[tauri::command]
pub fn list_skills() -> Vec<skills::SkillInfo> {
    skills::discover_all()
}

#[tauri::command]
pub async fn get_session_history() -> Result<Vec<db::models::Session>, String> {
    let sessions = sqlx::query_as::<_, db::models::Session>(
        "SELECT id, created_at, title, status FROM sessions ORDER BY created_at DESC LIMIT 50",
    )
    .fetch_all(db::pool())
    .await
    .map_err(|e| format!("db error: {e}"))?;

    Ok(sessions)
}

#[tauri::command]
pub async fn get_token_usage() -> Result<Vec<db::models::TokenUsage>, String> {
    let usage = sqlx::query_as::<_, db::models::TokenUsage>(
        "SELECT model, date, tokens_in, tokens_out, cost_usd FROM token_usage ORDER BY date DESC LIMIT 30",
    )
    .fetch_all(db::pool())
    .await
    .map_err(|e| format!("db error: {e}"))?;

    Ok(usage)
}

#[tauri::command]
pub async fn clone_repo(url: String, dest: String) -> Result<String, String> {
    let dest_path = PathBuf::from(&dest);
    let result = git::clone_repo(&url, &dest_path)
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.display().to_string())
}

#[tauri::command]
pub async fn get_repo_files(repo_path: String) -> Result<Vec<git::FileEntry>, String> {
    git::list_files(&PathBuf::from(&repo_path), 3)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_status(repo_path: String) -> Result<git::GitInfo, String> {
    git::status(&PathBuf::from(&repo_path))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn git_diff(repo_path: String) -> Result<String, String> {
    git::diff(&PathBuf::from(&repo_path))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_branch(repo_path: String, name: String) -> Result<(), String> {
    git::create_branch(&PathBuf::from(&repo_path), &name)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn commit_changes(repo_path: String, message: String) -> Result<String, String> {
    git::commit(&PathBuf::from(&repo_path), &message)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn push_branch(repo_path: String) -> Result<String, String> {
    git::push(&PathBuf::from(&repo_path))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_pr(
    repo_path: String,
    title: String,
    body: String,
) -> Result<github::PrResult, String> {
    github::create_pr(&PathBuf::from(&repo_path), &title, &body)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_repos() -> Result<Vec<github::RepoInfo>, String> {
    github::list_repos()
        .await
        .map_err(|e| e.to_string())
}
