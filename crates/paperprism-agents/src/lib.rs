//! Agent implementations. Prompts ported from PaperBanana.

pub mod prompts;

use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use paperprism_core::{
    Agent, AgentError, ContentPart, ImageGenProvider, ImageGenRequest, IterationArtifact,
    OptimizedInput, PlanArtifact, RunContext, StyleArtifact, TaskKind, VlmProvider, VlmRequest,
};
use serde::Deserialize;

pub type DynVlm = Arc<dyn VlmProvider>;
pub type DynImageGen = Arc<dyn ImageGenProvider>;

fn build_vlm_req(model: &str, system: &str, user_text: String) -> VlmRequest {
    VlmRequest {
        model: model.to_string(),
        system: Some(system.to_string()),
        parts: vec![ContentPart::Text(user_text)],
        temperature: Some(0.4),
        max_output_tokens: Some(4096),
    }
}

fn last_image_for_critic(ctx: &RunContext) -> Vec<ContentPart> {
    ctx.last_successful()
        .and_then(|it| it.image_path.as_ref())
        .and_then(|p| std::fs::read(p).ok())
        .map(|bytes| {
            vec![ContentPart::Image(paperprism_core::ImageData::new(
                bytes,
                "image/png",
            ))]
        })
        .unwrap_or_default()
}

pub struct InputOptimizer {
    pub vlm: DynVlm,
    pub model: String,
}

#[async_trait]
impl Agent for InputOptimizer {
    fn name(&self) -> &'static str {
        "input_optimizer"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let original = ctx
            .source
            .visual_intent
            .clone()
            .or_else(|| ctx.source.caption.clone())
            .unwrap_or_default();
        let method = ctx.source.method_text.clone().unwrap_or_default();

        // Pull relevant excerpts from any attached PDFs, scored against intent.
        let mut pdf_text = String::new();
        for path in &ctx.source.pdf_paths {
            match paperprism_pdf::extract(path) {
                Ok(doc) => {
                    let excerpts = paperprism_pdf::relevant_excerpts(&doc.text, &original, 3);
                    for e in excerpts {
                        if !pdf_text.is_empty() {
                            pdf_text.push_str("\n---\n");
                        }
                        pdf_text.push_str(&e);
                    }
                }
                Err(e) => {
                    tracing::warn!("pdf extract {:?}: {}", path, e);
                }
            }
        }
        let pdf_section = if pdf_text.is_empty() {
            "(none attached)".to_string()
        } else {
            pdf_text.clone()
        };

        let user = format!(
            "## Original Caption / Intent\n{original}\n\n## Method Text\n{method}\n\n## PDF Excerpts\n{pdf_section}\n"
        );
        let req = build_vlm_req(&self.model, prompts::INPUT_OPTIMIZER, user);
        let resp = self.vlm.complete(req).await?;

        let parsed: Result<OptimizerOutput, _> = serde_json::from_str(extract_json(&resp.text));
        let pre_excerpts: Vec<String> = if pdf_text.is_empty() {
            Vec::new()
        } else {
            pdf_text.split("\n---\n").map(|s| s.to_string()).collect()
        };
        let opt = match parsed {
            Ok(o) => OptimizedInput {
                clarified_intent: o.clarified_intent,
                derived_caption: o.derived_caption,
                pdf_excerpts: o.pdf_excerpts.unwrap_or(pre_excerpts),
            },
            Err(_) => OptimizedInput {
                clarified_intent: original.clone(),
                derived_caption: ctx.source.caption.clone(),
                pdf_excerpts: pre_excerpts,
            },
        };
        ctx.optimized_input = Some(opt);
        Ok(())
    }
}

#[derive(Deserialize)]
struct OptimizerOutput {
    clarified_intent: String,
    derived_caption: Option<String>,
    pdf_excerpts: Option<Vec<String>>,
}

/// Retriever loads the cached PaperBananaBench candidate pool and selects
/// top-k references via keyword-overlap scoring. If the bench isn't cached
/// (run `paperprism bench fetch`), it skips silently.
pub struct Retriever {
    pub root: std::path::PathBuf,
    pub k: usize,
}

impl Default for Retriever {
    fn default() -> Self {
        Self {
            root: std::env::var_os("HOME")
                .map(|h| std::path::PathBuf::from(h).join(".paperprism"))
                .unwrap_or_else(|| std::path::PathBuf::from(".paperprism")),
            k: 10,
        }
    }
}

#[async_trait]
impl Agent for Retriever {
    fn name(&self) -> &'static str {
        "retriever"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let items = match ctx.task {
            TaskKind::Diagram => paperprism_bench::load_diagram(&self.root),
            TaskKind::Plot => paperprism_bench::load_plot(&self.root),
        };
        let items = match items {
            Ok(v) if !v.is_empty() => v,
            _ => {
                ctx.extras
                    .insert("retriever_skipped".into(), serde_json::json!(true));
                return Ok(());
            }
        };

        // Manual selection: user picked specific reference IDs. Look them up;
        // missing IDs are silently dropped with a warning.
        let top = if !ctx.source.reference_ids.is_empty() {
            let mut picked = Vec::new();
            for id in &ctx.source.reference_ids {
                match items.iter().find(|i| &i.id == id) {
                    Some(item) => picked.push(item.clone()),
                    None => tracing::warn!("manual reference id not in bench: {id}"),
                }
            }
            ctx.extras.insert(
                "retriever_mode".into(),
                serde_json::Value::String("manual".into()),
            );
            picked
        } else {
            let query = ctx
                .optimized_input
                .as_ref()
                .map(|o| o.clarified_intent.clone())
                .or_else(|| ctx.source.caption.clone())
                .or_else(|| ctx.source.visual_intent.clone())
                .unwrap_or_default();
            ctx.extras.insert(
                "retriever_mode".into(),
                serde_json::Value::String("auto".into()),
            );
            paperprism_bench::retrieve_top_k(&items, &query, self.k)
        };

        let ids: Vec<String> = top.iter().map(|i| i.id.clone()).collect();
        ctx.extras.insert(
            "retrieved_refs".into(),
            serde_json::to_value(&ids).unwrap_or(serde_json::Value::Null),
        );
        ctx.extras.insert(
            "retrieved_items".into(),
            serde_json::to_value(&top).unwrap_or(serde_json::Value::Null),
        );
        Ok(())
    }
}

pub struct Planner {
    pub vlm: DynVlm,
    pub model: String,
}

#[async_trait]
impl Agent for Planner {
    fn name(&self) -> &'static str {
        "planner"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let system = match ctx.task {
            TaskKind::Diagram => prompts::DIAGRAM_PLANNER,
            TaskKind::Plot => prompts::PLOT_PLANNER,
        };
        let intent = ctx
            .optimized_input
            .as_ref()
            .map(|o| o.clarified_intent.clone())
            .or_else(|| ctx.source.caption.clone())
            .or_else(|| ctx.source.visual_intent.clone())
            .unwrap_or_default();
        let method = ctx.source.method_text.clone().unwrap_or_default();
        let raw_data = ctx
            .source
            .data_inline
            .as_ref()
            .map(|v| v.to_string())
            .or_else(|| {
                ctx.source
                    .csv_path
                    .as_ref()
                    .and_then(|p| std::fs::read_to_string(p).ok())
            })
            .unwrap_or_default();

        let user = match ctx.task {
            TaskKind::Diagram => {
                format!("## Methodology Section\n{method}\n\n## Caption / Intent\n{intent}\n")
            }
            TaskKind::Plot => format!("## Raw Data\n{raw_data}\n\n## Visual Intent\n{intent}\n"),
        };
        let resp = self
            .vlm
            .complete(build_vlm_req(&self.model, system, user))
            .await?;
        ctx.plan = Some(PlanArtifact {
            description: resp.text,
            references: Vec::new(),
        });
        Ok(())
    }
}

pub struct Stylist {
    pub vlm: DynVlm,
    pub model: String,
}

#[async_trait]
impl Agent for Stylist {
    fn name(&self) -> &'static str {
        "stylist"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let (system, style_guide) = match ctx.task {
            TaskKind::Diagram => (prompts::DIAGRAM_STYLIST, prompts::DIAGRAM_STYLE_GUIDE),
            TaskKind::Plot => (prompts::PLOT_STYLIST, prompts::PLOT_STYLE_GUIDE),
        };
        let plan_desc = ctx
            .plan
            .as_ref()
            .map(|p| p.description.clone())
            .ok_or(AgentError::MissingInput("plan"))?;

        let user =
            format!("## Detailed Description\n{plan_desc}\n\n## Style Guidelines\n{style_guide}\n");
        let resp = self
            .vlm
            .complete(build_vlm_req(&self.model, system, user))
            .await?;
        ctx.style = Some(StyleArtifact {
            styled_description: resp.text,
            style_guide_id: "neurips2025".into(),
        });
        Ok(())
    }
}

pub struct Visualizer {
    pub vlm: DynVlm,
    pub image_gen: DynImageGen,
    pub vlm_model: String,
    pub image_model: String,
    pub run_dir: Option<std::path::PathBuf>,
}

#[async_trait]
impl Agent for Visualizer {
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

        let round = ctx.iterations.len() as u32;
        let bytes_result = match ctx.task {
            TaskKind::Diagram => self
                .image_gen
                .generate(ImageGenRequest {
                    model: self.image_model.clone(),
                    prompt: prompt.clone(),
                    reference_images: Vec::new(),
                    aspect_ratio: None,
                    seed: None,
                })
                .await
                .map(|r| r.image.bytes)
                .map_err(AgentError::from),
            TaskKind::Plot => match ctx.source.plot_code.as_deref() {
                Some(code) if !code.trim().is_empty() => self.render_plot_from_code(code).await,
                _ => self.render_plot(&prompt).await,
            },
        };

        let (image_path, succeeded) = match bytes_result {
            Ok(bytes) => match self.persist_image(&ctx.run_meta.item_id, round, bytes) {
                Ok(path) => (Some(path), true),
                Err(e) => {
                    tracing::warn!("persist image failed: {e}");
                    (None, false)
                }
            },
            Err(e) => {
                tracing::warn!("visualizer generate failed: {e}");
                (None, false)
            }
        };

        ctx.iterations.push(IterationArtifact {
            round,
            description_used: prompt,
            image_path,
            succeeded,
            critic_notes: None,
            timestamp: Utc::now(),
        });
        Ok(())
    }
}

impl Visualizer {
    async fn render_plot(&self, prompt: &str) -> Result<Vec<u8>, AgentError> {
        let resp = self
            .vlm
            .complete(build_vlm_req(
                &self.vlm_model,
                prompts::PLOT_VISUALIZER,
                format!("## Styled Description\n{prompt}\n"),
            ))
            .await?;
        let spec: paperprism_plot::PlotSpec = serde_json::from_str(extract_json(&resp.text))
            .map_err(|e| AgentError::Failed(format!("PlotSpec parse: {e}")))?;
        paperprism_plot::render(&spec).map_err(|e| AgentError::Failed(format!("plot render: {e}")))
    }

    async fn render_plot_from_code(&self, code: &str) -> Result<Vec<u8>, AgentError> {
        let backend = paperprism_plot::python::PythonBackend::default();
        backend
            .render_code(code)
            .await
            .map_err(|e| AgentError::Failed(format!("python plot render: {e}")))
    }

    fn persist_image(
        &self,
        item_id: &str,
        round: u32,
        bytes: Vec<u8>,
    ) -> Result<std::path::PathBuf, std::io::Error> {
        let Some(root) = self.run_dir.as_ref() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no run_dir configured",
            ));
        };
        let dir = root.join("items").join(item_id).join("iterations");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{round}.png"));
        std::fs::write(&path, bytes)?;
        Ok(path)
    }
}

fn extract_json(text: &str) -> &str {
    let trimmed = text.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        return rest.trim_start().trim_end_matches("```").trim();
    }
    if let Some(rest) = trimmed.strip_prefix("```") {
        return rest.trim_start().trim_end_matches("```").trim();
    }
    trimmed
}

pub struct Critic {
    pub vlm: DynVlm,
    pub model: String,
}

#[async_trait]
impl Agent for Critic {
    fn name(&self) -> &'static str {
        "critic"
    }

    async fn process(&self, ctx: &mut RunContext) -> Result<(), AgentError> {
        let system = match ctx.task {
            TaskKind::Diagram => prompts::DIAGRAM_CRITIC,
            TaskKind::Plot => prompts::PLOT_CRITIC,
        };

        let desc = ctx
            .iterations
            .last()
            .map(|i| i.description_used.clone())
            .unwrap_or_default();
        let method = ctx.source.method_text.clone().unwrap_or_default();
        let caption = ctx.source.caption.clone().unwrap_or_default();
        let intent = ctx.source.visual_intent.clone().unwrap_or_default();

        let mut parts: Vec<ContentPart> = last_image_for_critic(ctx);
        let user_text = match ctx.task {
            TaskKind::Diagram => format!(
                "## Detailed Description\n{desc}\n\n## Methodology Section\n{method}\n\n## Figure Caption\n{caption}\n"
            ),
            TaskKind::Plot => {
                format!("## Detailed Description\n{desc}\n\n## Visual Intent\n{intent}\n")
            }
        };
        parts.push(ContentPart::Text(user_text));

        let req = VlmRequest {
            model: self.model.clone(),
            system: Some(system.to_string()),
            parts,
            temperature: Some(0.3),
            max_output_tokens: Some(2048),
        };
        let resp = self.vlm.complete(req).await?;

        let parsed = parse_critic_response(&resp.text);
        if let Some(last) = ctx.iterations.last_mut() {
            last.critic_notes = Some(parsed.suggestions.clone());
        }
        if let Some(scores) = parsed.scores {
            ctx.eval = Some(paperprism_core::EvalArtifact {
                scores: scores.into_map(),
                commentary: Some(parsed.suggestions),
            });
        }
        Ok(())
    }
}

#[derive(Default)]
struct ParsedCritic {
    suggestions: String,
    scores: Option<Scores>,
}

#[derive(Deserialize, Clone, Copy)]
struct Scores {
    #[serde(default)]
    faithfulness: Option<f32>,
    #[serde(default)]
    conciseness: Option<f32>,
    #[serde(default)]
    readability: Option<f32>,
    #[serde(default)]
    aesthetics: Option<f32>,
    #[serde(default)]
    overall: Option<f32>,
}

impl Scores {
    fn into_map(self) -> std::collections::BTreeMap<paperprism_core::EvalDim, f32> {
        use paperprism_core::EvalDim::*;
        let mut m = std::collections::BTreeMap::new();
        if let Some(v) = self.faithfulness {
            m.insert(Faithfulness, v);
        }
        if let Some(v) = self.conciseness {
            m.insert(Conciseness, v);
        }
        if let Some(v) = self.readability {
            m.insert(Readability, v);
        }
        if let Some(v) = self.aesthetics {
            m.insert(Aesthetics, v);
        }
        if let Some(v) = self.overall {
            m.insert(Overall, v);
        }
        m
    }
}

fn parse_critic_response(raw: &str) -> ParsedCritic {
    #[derive(Deserialize)]
    struct Out {
        critic_suggestions: String,
        #[serde(default)]
        scores: Option<Scores>,
    }
    let body = extract_json(raw);
    match serde_json::from_str::<Out>(body) {
        Ok(o) => ParsedCritic {
            suggestions: o.critic_suggestions,
            scores: o.scores,
        },
        Err(_) => ParsedCritic {
            suggestions: raw.trim().to_string(),
            scores: None,
        },
    }
}
