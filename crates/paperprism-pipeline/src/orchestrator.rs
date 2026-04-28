use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use paperprism_agents::{Critic, InputOptimizer, Planner, Retriever, Stylist, Visualizer};
use paperprism_core::{
    Agent, AgentKind, EventSink, ExpMode, ImageGenProvider, PipelineError, PipelineEvent,
    RunContext, VlmProvider,
};

use crate::critic_loop::{run_critic_loop, CriticAgents};

#[async_trait]
pub trait Pipeline: Send + Sync {
    async fn run(
        &self,
        ctx: RunContext,
        sink: &mut dyn EventSink,
    ) -> Result<RunContext, PipelineError>;
}

pub struct TwoPhasePipeline<V: VlmProvider, I: ImageGenProvider> {
    exp_mode: ExpMode,
    max_critic_rounds: u32,
    vlm: Arc<V>,
    image_gen: Arc<I>,
}

pub struct TwoPhasePipelineBuilder<V: VlmProvider, I: ImageGenProvider> {
    exp_mode: ExpMode,
    max_critic_rounds: u32,
    vlm: Arc<V>,
    image_gen: Arc<I>,
}

impl<V: VlmProvider + 'static, I: ImageGenProvider + 'static> TwoPhasePipelineBuilder<V, I> {
    pub fn new(vlm: Arc<V>, image_gen: Arc<I>) -> Self {
        Self {
            exp_mode: ExpMode::DevFull,
            max_critic_rounds: 3,
            vlm,
            image_gen,
        }
    }

    pub fn exp_mode(mut self, m: ExpMode) -> Self {
        self.exp_mode = m;
        self
    }

    pub fn max_critic_rounds(mut self, n: u32) -> Self {
        self.max_critic_rounds = n;
        self
    }

    pub fn build(self) -> TwoPhasePipeline<V, I> {
        TwoPhasePipeline {
            exp_mode: self.exp_mode,
            max_critic_rounds: self.max_critic_rounds,
            vlm: self.vlm,
            image_gen: self.image_gen,
        }
    }
}

impl<V: VlmProvider + 'static, I: ImageGenProvider + 'static> TwoPhasePipeline<V, I> {
    fn agent_for(&self, kind: AgentKind) -> Box<dyn Agent> {
        match kind {
            AgentKind::InputOptimizer => Box::new(InputOptimizer {
                vlm: self.vlm.clone(),
            }),
            AgentKind::Retriever => Box::new(Retriever),
            AgentKind::Planner => Box::new(Planner {
                vlm: self.vlm.clone(),
            }),
            AgentKind::Stylist => Box::new(Stylist {
                vlm: self.vlm.clone(),
            }),
            AgentKind::Visualizer => Box::new(Visualizer {
                image_gen: self.image_gen.clone(),
            }),
            AgentKind::Critic => Box::new(Critic {
                vlm: self.vlm.clone(),
            }),
        }
    }
}

#[async_trait]
impl<V: VlmProvider + 'static, I: ImageGenProvider + 'static> Pipeline for TwoPhasePipeline<V, I> {
    async fn run(
        &self,
        mut ctx: RunContext,
        sink: &mut dyn EventSink,
    ) -> Result<RunContext, PipelineError> {
        for kind in self.exp_mode.phase1() {
            let agent = self.agent_for(*kind);
            let name = agent.name().to_string();
            sink.emit(PipelineEvent::AgentStart {
                agent: name.clone(),
            })
            .await;
            let started = Instant::now();
            agent.process(&mut ctx).await?;
            sink.emit(PipelineEvent::AgentEnd {
                agent: name,
                ms: started.elapsed().as_millis() as u64,
            })
            .await;
        }

        if let Some(cfg) = self.exp_mode.phase2(self.max_critic_rounds) {
            let agents = CriticAgents {
                critic: Box::new(Critic {
                    vlm: self.vlm.clone(),
                }),
                visualizer: Box::new(Visualizer {
                    image_gen: self.image_gen.clone(),
                }),
            };
            run_critic_loop(&mut ctx, sink, &agents, cfg).await?;
        }

        Ok(ctx)
    }
}
