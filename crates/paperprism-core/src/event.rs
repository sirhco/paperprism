use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::context::EvalDim;

pub type ImageId = String;

/// Critic's verdict for a generated iteration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum CriticVerdict {
    NoChangesNeeded,
    Refine { suggestions: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PipelineEvent {
    AgentStart { agent: String },
    AgentEnd { agent: String, ms: u64 },
    IterationImage { round: u32, image_id: ImageId },
    CriticVerdict { round: u32, verdict: CriticVerdict },
    Eval { dim: EvalDim, score: f32 },
    LogLine { message: String },
}

/// Streaming sink for pipeline events. Implementations: ndjson writer (for
/// `runs/<id>/events.ndjson`), broadcast channel (Studio SSE), MCP progress
/// notification, plain stderr in CLI.
#[async_trait]
pub trait EventSink: Send {
    async fn emit(&mut self, event: PipelineEvent);
}

/// No-op sink. Useful in tests or when callers don't care about events.
pub struct NoopEventSink;

#[async_trait]
impl EventSink for NoopEventSink {
    async fn emit(&mut self, _event: PipelineEvent) {}
}
