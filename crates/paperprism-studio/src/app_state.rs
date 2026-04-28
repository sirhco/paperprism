use std::collections::HashMap;
use std::sync::Arc;

use paperprism_core::PipelineEvent;
use tokio::sync::{Mutex, broadcast};

pub type AppState = Arc<AppStateInner>;

/// Shared server state. The run registry maps run_id → broadcast sender so
/// any HTTP client can subscribe to live events for a running pipeline.
pub struct AppStateInner {
    pub registry: Mutex<HashMap<String, RunChannel>>,
}

#[derive(Clone)]
pub struct RunChannel {
    pub tx: broadcast::Sender<PipelineEvent>,
    pub status: RunStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Running,
    Done,
    Failed,
}

impl AppStateInner {
    pub fn new() -> Self {
        Self {
            registry: Mutex::new(HashMap::new()),
        }
    }

    pub async fn register(&self, run_id: &str) -> broadcast::Sender<PipelineEvent> {
        let (tx, _rx) = broadcast::channel(256);
        self.registry.lock().await.insert(
            run_id.to_string(),
            RunChannel {
                tx: tx.clone(),
                status: RunStatus::Running,
            },
        );
        tx
    }

    pub async fn finish(&self, run_id: &str, success: bool) {
        let mut g = self.registry.lock().await;
        if let Some(ch) = g.get_mut(run_id) {
            ch.status = if success {
                RunStatus::Done
            } else {
                RunStatus::Failed
            };
        }
    }

    pub async fn subscribe(&self, run_id: &str) -> Option<broadcast::Receiver<PipelineEvent>> {
        self.registry
            .lock()
            .await
            .get(run_id)
            .map(|ch| ch.tx.subscribe())
    }

    pub async fn status_of(&self, run_id: &str) -> Option<RunStatus> {
        self.registry.lock().await.get(run_id).map(|ch| ch.status)
    }
}

impl Default for AppStateInner {
    fn default() -> Self {
        Self::new()
    }
}
