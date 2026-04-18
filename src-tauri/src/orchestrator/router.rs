use crate::models::Provider;

pub struct TaskRouter;

#[derive(Debug, Clone)]
pub struct RoutingDecision {
    pub provider: Provider,
    pub reason: String,
    pub complexity: f32,
}

impl TaskRouter {
    pub fn route(prompt: &str) -> RoutingDecision {
        let complexity = Self::score_complexity(prompt);

        if complexity > 0.7 {
            RoutingDecision {
                provider: Provider::Anthropic,
                reason: "Complex reasoning task — routed to Claude Opus".into(),
                complexity,
            }
        } else if complexity < 0.3 {
            RoutingDecision {
                provider: Provider::Ollama,
                reason: "Mechanical coding task — routed to Gemma (local)".into(),
                complexity,
            }
        } else {
            RoutingDecision {
                provider: Provider::Anthropic,
                reason: "Medium complexity — defaulting to Claude".into(),
                complexity,
            }
        }
    }

    fn score_complexity(prompt: &str) -> f32 {
        let lower = prompt.to_lowercase();
        let mut score: f32 = 0.5;

        let complex_signals = [
            "architect", "design", "plan", "strategy", "trade-off",
            "debug", "why", "explain", "refactor", "review",
            "security", "performance", "optimize", "migration",
        ];
        let simple_signals = [
            "write", "implement", "add", "create", "generate",
            "rename", "move", "copy", "format", "lint",
            "boilerplate", "scaffold", "template",
        ];

        for signal in &complex_signals {
            if lower.contains(signal) {
                score += 0.1;
            }
        }
        for signal in &simple_signals {
            if lower.contains(signal) {
                score -= 0.08;
            }
        }

        // Long prompts with multiple questions tend to be complex
        let question_count = lower.matches('?').count();
        score += (question_count as f32) * 0.05;

        score.clamp(0.0, 1.0)
    }

    pub fn force_provider(provider: Provider) -> RoutingDecision {
        let reason = match provider {
            Provider::Anthropic => "User forced: Claude".into(),
            Provider::Ollama => "User forced: Gemma (local)".into(),
            Provider::OpenAI => "User forced: Codex (review)".into(),
        };
        RoutingDecision {
            provider,
            reason,
            complexity: -1.0,
        }
    }
}
