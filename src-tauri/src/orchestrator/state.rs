use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Idle,
    Planning,
    Implementing,
    Reviewing,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrchestratorState {
    pub phase: Phase,
    pub task_id: Option<String>,
    pub retry_count: u32,
    pub max_retries: u32,
}

impl Default for OrchestratorState {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            task_id: None,
            retry_count: 0,
            max_retries: 3,
        }
    }
}

impl OrchestratorState {
    pub fn start_task(&mut self, task_id: String) {
        self.phase = Phase::Planning;
        self.task_id = Some(task_id);
        self.retry_count = 0;
    }

    pub fn advance(&mut self) {
        self.phase = match self.phase {
            Phase::Idle => Phase::Planning,
            Phase::Planning => Phase::Implementing,
            Phase::Implementing => Phase::Reviewing,
            Phase::Reviewing => Phase::Done,
            Phase::Done | Phase::Failed => Phase::Idle,
        };
    }

    pub fn request_revision(&mut self) -> bool {
        if self.retry_count < self.max_retries {
            self.retry_count += 1;
            self.phase = Phase::Implementing;
            true
        } else {
            self.phase = Phase::Failed;
            false
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
