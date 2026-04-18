pub mod commands;
pub mod db;
pub mod models;
pub mod orchestrator;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = db::init(&handle).await {
                    tracing::error!("database init failed: {e}");
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::submit_task,
            commands::list_models,
            commands::get_session_history,
            commands::get_token_usage,
        ])
        .run(tauri::generate_context!())
        .expect("error running conductor");
}
