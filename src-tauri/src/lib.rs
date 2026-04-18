pub mod commands;
pub mod config;
pub mod db;
pub mod git;
pub mod github;
pub mod models;
pub mod orchestrator;
pub mod skills;
pub mod state;
pub mod streaming;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt::init();

    let cfg = config::AppConfig::load();
    tracing::info!(
        claude_backend = ?cfg.claude_backend,
        codex_backend = ?cfg.codex_backend,
        claude_cli = ?cfg.claude_cli_path,
        codex_cli = ?cfg.codex_cli_path,
        "config loaded"
    );
    let app_state = state::AppState::init(cfg);

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(move |app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = db::init(&handle).await {
                    tracing::error!("database init failed: {e}");
                }
            });

            let st = app_state.clone();
            tauri::async_runtime::spawn(async move {
                let labels = [
                    ("claude", st.claude.as_ref()),
                    ("gemma", st.gemma.as_ref()),
                    ("codex", st.codex.as_ref()),
                ];
                for (name, client) in labels {
                    match client {
                        Some(c) => {
                            let ok = c.health_check().await;
                            tracing::info!("{name} health: {ok}");
                        }
                        None => tracing::warn!("{name}: no client configured"),
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::submit_task,
            commands::list_models,
            commands::list_skills,
            commands::check_model_health,
            commands::get_session_history,
            commands::get_token_usage,
            commands::clone_repo,
            commands::get_repo_files,
            commands::git_status,
            commands::git_diff,
            commands::create_branch,
            commands::commit_changes,
            commands::push_branch,
            commands::create_pr,
            commands::list_repos,
        ])
        .run(tauri::generate_context!())
        .expect("error running concerto");
}
