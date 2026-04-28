//! Stub agent implementations for M0. Real prompt-tuned versions land in M1.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use paperprism_core::{
    Agent, AgentError, ImageGenProvider, IterationArtifact, OptimizedInput, PlanArtifact,
    RunContext, StyleArtifact, VlmProvider,
};

pub struct InputOptimizer<V: VlmProvider> {
    pub vlm: Arc<V>,
}

#[async_trait]
impl<V: VlmProvider + 'static> Agent for InputOptimizer<V> {
    fn name(&self) -> &'static str {
        "input_optimizer"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let intent = ctx
            .source
            .visual_intent
            .clone()
            .or_else(|| ctx.source.caption.clone())
            .unwrap_or_default();
        ctx.optimized_input = Some(OptimizedInput {
            clarified_intent: intent,
            derived_caption: ctx.source.caption.clone(),
            pdf_excerpts: Vec::new(),
        });
        Ok(())
    }
}

pub struct Retriever;

#[async_trait]
impl Agent for Retriever {
    fn name(&self) -> &'static str {
        "retriever"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        ctx.extras
            .insert("retriever".into(), serde_json::json!({ "stub": true }));
        Ok(())
    }
}

pub struct Planner<V: VlmProvider> {
    pub vlm: Arc<V>,
}

#[async_trait]
impl<V: VlmProvider + 'static> Agent for Planner<V> {
    fn name(&self) -> &'static str {
        "planner"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let base = ctx
            .optimized_input
            .as_ref()
            .map(|o| o.clarified_intent.clone())
            .or_else(|| ctx.source.caption.clone())
            .unwrap_or_default();
        ctx.plan = Some(PlanArtifact {
            description: format!("plan: {}", base),
            references: Vec::new(),
        });
        Ok(())
    }
}

pub struct Stylist<V: VlmProvider> {
    pub vlm: Arc<V>,
}

#[async_trait]
impl<V: VlmProvider + 'static> Agent for Stylist<V> {
    fn name(&self) -> &'static str {
        "stylist"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let plan_desc = ctx
            .plan
            .as_ref()
            .map(|p| p.description.clone())
            .unwrap_or_default();
        ctx.style = Some(StyleArtifact {
            styled_description: format!("styled: {}", plan_desc),
            style_guide_id: "neurips2025".into(),
        });
        Ok(())
    }
}

pub struct Visualizer<I: ImageGenProvider> {
    pub image_gen: Arc<I>,
}

#[async_trait]
impl<I: ImageGenProvider + 'static> Agent for Visualizer<I> {
    fn name(&self) -> &'static str {
        "visualizer"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let prompt = ctx
            .style
            .as_ref()
            .map(|s| s.styled_description.clone())
            .or_else(|| ctx.plan.as_ref().map(|p| p.description.clone()))
            .or_else(|| ctx.source.caption.clone())
            .unwrap_or_default();

        let req = paperprism_core::ImageGenRequest {
            model: "fake".into(),
            prompt: prompt.clone(),
            reference_images: Vec::new(),
            aspect_ratio: None,
            seed: None,
        };
        let _resp = self.image_gen.generate(req).await?;

        let round = ctx.iterations.len() as u32;
        ctx.iterations.push(IterationArtifact {
            round,
            description_used: prompt,
            image_path: None,
            succeeded: true,
            critic_notes: None,
            timestamp: Utc::now(),
        });
        Ok(())
    }
}

pub struct Critic<V: VlmProvider> {
    pub vlm: Arc<V>,
}

#[async_trait]
impl<V: VlmProvider + 'static> Agent for Critic<V> {
    fn name(&self) -> &'static str {
        "critic"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        if let Some(last) = ctx.iterations.last_mut() {
            last.critic_notes = Some("No changes needed.".into());
        }
        Ok(())
    }
}
