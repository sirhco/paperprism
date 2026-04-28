use serde::{Deserialize, Serialize};

use crate::agent::AgentKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpMode {
    Vanilla,
    DevPlanner,
    DevPlannerStylist,
    DevPlannerCritic,
    DevFull,
    DemoFull,
    AutoRefine,
}

#[derive(Debug, Clone, Copy)]
pub struct CriticLoopConfig {
    pub max_rounds: u32,
    pub auto_refine: bool,
}

impl ExpMode {
    /// Phase 1 agents in execution order.
    pub fn phase1(self) -> &'static [AgentKind] {
        use AgentKind::*;
        match self {
            ExpMode::Vanilla => &[Visualizer],
            ExpMode::DevPlanner => &[InputOptimizer, Retriever, Planner, Visualizer],
            ExpMode::DevPlannerStylist => {
                &[InputOptimizer, Retriever, Planner, Stylist, Visualizer]
            }
            ExpMode::DevPlannerCritic => &[InputOptimizer, Retriever, Planner, Visualizer],
            ExpMode::DevFull | ExpMode::DemoFull | ExpMode::AutoRefine => {
                &[InputOptimizer, Retriever, Planner, Stylist, Visualizer]
            }
        }
    }

    /// Phase 2 (critic refinement) configuration, if any.
    pub fn phase2(self, max_rounds: u32) -> Option<CriticLoopConfig> {
        match self {
            ExpMode::Vanilla | ExpMode::DevPlanner | ExpMode::DevPlannerStylist => None,
            ExpMode::DevPlannerCritic | ExpMode::DevFull | ExpMode::DemoFull => {
                Some(CriticLoopConfig {
                    max_rounds,
                    auto_refine: false,
                })
            }
            ExpMode::AutoRefine => Some(CriticLoopConfig {
                max_rounds,
                auto_refine: true,
            }),
        }
    }
}
