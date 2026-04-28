use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::context::RunContext;
use crate::error::AgentError;

/// One step of the pipeline. Agents mutate the shared `RunContext`.
#[async_trait]
pub trait Agent: Send + Sync {
    fn name(&self) -> &'static str;
    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError>;
}

/// Identity tag for the well-known agents in the default pipeline.
///
/// `ExpMode` references these to declare phase membership without holding
/// trait objects, so `phase1()` can be a `&'static [AgentKind]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    InputOptimizer,
    Retriever,
    Planner,
    Stylist,
    Visualizer,
    Critic,
}

impl AgentKind {
    pub fn name(self) -> &'static str {
        match self {
            AgentKind::InputOptimizer => "input_optimizer",
            AgentKind::Retriever => "retriever",
            AgentKind::Planner => "planner",
            AgentKind::Stylist => "stylist",
            AgentKind::Visualizer => "visualizer",
            AgentKind::Critic => "critic",
        }
    }
}
