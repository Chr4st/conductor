#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendMode {
    Cli,
    Api,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub claude_backend: BackendMode,
    pub codex_backend: BackendMode,
    pub claude_cli_path: Option<String>,
    pub codex_cli_path: Option<String>,
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub anthropic_api_key: Option<String>,
    pub openai_api_key: Option<String>,
    pub workspace_dir: Option<String>,
}

impl AppConfig {
    pub fn load() -> Self {
        let _ = dotenvy::dotenv();

        let claude_backend = match std::env::var("CONCERTO_CLAUDE_BACKEND").as_deref() {
            Ok("api") => BackendMode::Api,
            _ => BackendMode::Cli,
        };

        let codex_backend = match std::env::var("CONCERTO_CODEX_BACKEND").as_deref() {
            Ok("api") => BackendMode::Api,
            _ => BackendMode::Cli,
        };

        let claude_cli_path = std::env::var("CONCERTO_CLAUDE_PATH")
            .ok()
            .or_else(|| which_path("claude"));

        let codex_cli_path = std::env::var("CONCERTO_CODEX_PATH")
            .ok()
            .or_else(|| which_path("codex"));

        Self {
            claude_backend,
            codex_backend,
            claude_cli_path,
            codex_cli_path,
            ollama_base_url: std::env::var("CONCERTO_OLLAMA_URL")
                .unwrap_or_else(|_| "http://localhost:11434".into()),
            ollama_model: std::env::var("CONCERTO_OLLAMA_MODEL")
                .unwrap_or_else(|_| "gemma3:27b".into()),
            anthropic_api_key: std::env::var("ANTHROPIC_API_KEY").ok(),
            openai_api_key: std::env::var("OPENAI_API_KEY").ok(),
            workspace_dir: std::env::var("CONCERTO_WORKSPACE").ok(),
        }
    }
}

fn which_path(name: &str) -> Option<String> {
    std::process::Command::new("which")
        .arg(name)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}
