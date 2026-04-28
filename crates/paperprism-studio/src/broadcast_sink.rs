use async_trait::async_trait;
use paperprism_core::{EventSink, PipelineEvent};
use tokio::sync::broadcast;

/// EventSink that fans events into a per-run broadcast channel and also
/// chains to a secondary sink (e.g. NdjsonEventSink for disk persistence).
pub struct BroadcastEventSink {
    tx: broadcast::Sender<PipelineEvent>,
    inner: Box<dyn EventSink>,
}

impl BroadcastEventSink {
    pub fn new(tx: broadcast::Sender<PipelineEvent>, inner: Box<dyn EventSink>) -> Self {
        Self { tx, inner }
    }
}

#[async_trait]
impl EventSink for BroadcastEventSink {
    async fn emit(&mut self, event: PipelineEvent) {
        let _ = self.tx.send(event.clone());
        self.inner.emit(event).await;
    }
}
