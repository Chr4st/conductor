use std::sync::{Arc, OnceLock};

use crate::config::{AppConfig, BackendMode};
use crate::models::cli_claude::ClaudeCliClient;
use crate::models::cli_codex::CodexCliClient;
use crate::models::anthropic::AnthropicClient;
use crate::models::ollama::OllamaClient;
use crate::models::openai::OpenAIClient;
use crate::models::{ModelClient, Provider};

static STATE: OnceLock<Arc<AppState>> = OnceLock::new();

pub struct AppState {
    pub config: AppConfig,
    pub claude: Option<Arc<dyn ModelClient>>,
    pub gemma: Option<Arc<dyn ModelClient>>,
    pub codex: Option<Arc<dyn ModelClient>>,
}

impl AppState {
    pub fn init(config: AppConfig) -> Arc<Self> {
        let claude: Option<Arc<dyn ModelClient>> = match config.claude_backend {
            BackendMode::Cli => config
                .claude_cli_path
                .as_ref()
                .map(|p| Arc::new(ClaudeCliClient::new(p.clone())) as _),
            BackendMode::Api => config
                .anthropic_api_key
                .as_ref()
                .map(|key| {
                    Arc::new(AnthropicClient::new(
                        key.clone(),
                        "claude-opus-4-6".into(),
                    )) as _
                }),
        };

        let gemma: Option<Arc<dyn ModelClient>> = Some(Arc::new(OllamaClient::new(
            config.ollama_base_url.clone(),
            config.ollama_model.clone(),
        )));

        let codex: Option<Arc<dyn ModelClient>> = match config.codex_backend {
            BackendMode::Cli => config
                .codex_cli_path
                .as_ref()
                .map(|p| Arc::new(CodexCliClient::new(p.clone())) as _),
            BackendMode::Api => config
                .openai_api_key
                .as_ref()
                .map(|key| Arc::new(OpenAIClient::new(key.clone(), "gpt-4o".into())) as _),
        };

        let state = Arc::new(Self {
            config,
            claude,
            gemma,
            codex,
        });

        if STATE.set(state.clone()).is_err() {
            panic!("AppState already initialized");
        }
        state
    }

    pub fn get() -> &'static Arc<Self> {
        STATE.get().expect("AppState not initialized")
    }

    pub fn client(&self, provider: Provider) -> Option<&Arc<dyn ModelClient>> {
        match provider {
            Provider::Anthropic => self.claude.as_ref(),
            Provider::Ollama => self.gemma.as_ref(),
            Provider::OpenAI => self.codex.as_ref(),
        }
    }
}
