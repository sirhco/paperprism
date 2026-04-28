use std::path::PathBuf;
use std::time::Instant;

use async_trait::async_trait;
use paperprism_agents::{
    Critic, DynImageGen, DynVlm, InputOptimizer, Planner, Retriever, Stylist, Visualizer,
};
use paperprism_core::{
    Agent, AgentKind, EventSink, ExpMode, PipelineError, PipelineEvent, RunContext,
};

use crate::critic_loop::{CriticAgents, run_critic_loop};

#[async_trait]
pub trait Pipeline: Send + Sync {
    async fn run(
        &self,
        ctx: RunContext,
        sink: &mut dyn EventSink,
    ) -> Result<RunContext, PipelineError>;
}

pub struct TwoPhasePipeline {
    exp_mode: ExpMode,
    max_critic_rounds: u32,
    vlm: DynVlm,
    image_gen: DynImageGen,
    vlm_model: String,
    image_model: String,
    run_dir: Option<PathBuf>,
}

pub struct TwoPhasePipelineBuilder {
    exp_mode: ExpMode,
    max_critic_rounds: u32,
    vlm: DynVlm,
    image_gen: DynImageGen,
    vlm_model: String,
    image_model: String,
    run_dir: Option<PathBuf>,
}

impl TwoPhasePipelineBuilder {
    pub fn new(vlm: DynVlm, image_gen: DynImageGen) -> Self {
        Self {
            exp_mode: ExpMode::DevFull,
            max_critic_rounds: 3,
            vlm,
            image_gen,
            vlm_model: "default".into(),
            image_model: "default".into(),
            run_dir: None,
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

    pub fn vlm_model(mut self, m: impl Into<String>) -> Self {
        self.vlm_model = m.into();
        self
    }

    pub fn image_model(mut self, m: impl Into<String>) -> Self {
        self.image_model = m.into();
        self
    }

    pub fn run_dir(mut self, p: impl Into<PathBuf>) -> Self {
        self.run_dir = Some(p.into());
        self
    }

    pub fn build(self) -> TwoPhasePipeline {
        TwoPhasePipeline {
            exp_mode: self.exp_mode,
            max_critic_rounds: self.max_critic_rounds,
            vlm: self.vlm,
            image_gen: self.image_gen,
            vlm_model: self.vlm_model,
            image_model: self.image_model,
            run_dir: self.run_dir,
        }
    }
}

impl TwoPhasePipeline {
    fn make_visualizer(&self) -> Visualizer {
        Visualizer {
            vlm: self.vlm.clone(),
            image_gen: self.image_gen.clone(),
            vlm_model: self.vlm_model.clone(),
            image_model: self.image_model.clone(),
            run_dir: self.run_dir.clone(),
        }
    }

    fn agent_for(&self, kind: AgentKind) -> Box<dyn Agent> {
        match kind {
            AgentKind::InputOptimizer => Box::new(InputOptimizer {
                vlm: self.vlm.clone(),
                model: self.vlm_model.clone(),
            }),
            AgentKind::Retriever => Box::new(Retriever::default()),
            AgentKind::Planner => Box::new(Planner {
                vlm: self.vlm.clone(),
                model: self.vlm_model.clone(),
            }),
            AgentKind::Stylist => Box::new(Stylist {
                vlm: self.vlm.clone(),
                model: self.vlm_model.clone(),
            }),
            AgentKind::Visualizer => Box::new(self.make_visualizer()),
            AgentKind::Critic => Box::new(Critic {
                vlm: self.vlm.clone(),
                model: self.vlm_model.clone(),
            }),
        }
    }

    pub fn vlm(&self) -> &DynVlm {
        &self.vlm
    }
    pub fn image_gen(&self) -> &DynImageGen {
        &self.image_gen
    }
}

#[async_trait]
impl Pipeline for TwoPhasePipeline {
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
                    model: self.vlm_model.clone(),
                }),
                visualizer: Box::new(self.make_visualizer()),
            };
            run_critic_loop(&mut ctx, sink, &agents, cfg).await?;
        }

        Ok(ctx)
    }
}
