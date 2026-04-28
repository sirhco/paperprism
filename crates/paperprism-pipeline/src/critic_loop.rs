use std::time::Instant;

use paperprism_core::{
    Agent, CriticLoopConfig, CriticVerdict, EventSink, PipelineError, PipelineEvent, RunContext,
};

pub struct CriticAgents {
    pub critic: Box<dyn Agent>,
    pub visualizer: Box<dyn Agent>,
}

/// State machine for the (Critique → Visualize → Decide) loop.
///
/// Mirrors PaperBanana's `_run_critic_iterations`. Stop conditions:
/// 1. Critic verdict = `NoChangesNeeded`.
/// 2. `round >= max_rounds`.
/// 3. AutoRefine only: 2 consecutive rounds with no measurable improvement
///    (delegated to caller via `eval` artifact; not implemented in M0).
pub async fn run_critic_loop(
    ctx: &mut RunContext,
    sink: &mut dyn EventSink,
    agents: &CriticAgents,
    cfg: CriticLoopConfig,
) -> Result<(), PipelineError> {
    let mut round = 0u32;
    while round < cfg.max_rounds {
        let critic_name = agents.critic.name().to_string();
        sink.emit(PipelineEvent::AgentStart {
            agent: critic_name.clone(),
        })
        .await;
        let started = Instant::now();
        agents.critic.process(ctx).await?;
        sink.emit(PipelineEvent::AgentEnd {
            agent: critic_name,
            ms: started.elapsed().as_millis() as u64,
        })
        .await;

        let verdict = ctx
            .iterations
            .last()
            .and_then(|it| it.critic_notes.clone())
            .map(parse_verdict)
            .unwrap_or(CriticVerdict::NoChangesNeeded);

        sink.emit(PipelineEvent::CriticVerdict {
            round,
            verdict: verdict.clone(),
        })
        .await;

        match verdict {
            CriticVerdict::NoChangesNeeded => break,
            CriticVerdict::Refine { suggestions: _ } => {
                let viz_name = agents.visualizer.name().to_string();
                sink.emit(PipelineEvent::AgentStart {
                    agent: viz_name.clone(),
                })
                .await;
                let v_started = Instant::now();
                let res = agents.visualizer.process(ctx).await;
                sink.emit(PipelineEvent::AgentEnd {
                    agent: viz_name,
                    ms: v_started.elapsed().as_millis() as u64,
                })
                .await;

                if let Err(e) = res {
                    // Visualizer failed: keep the previous best image, log, exit.
                    sink.emit(PipelineEvent::LogLine {
                        message: format!("visualizer failed at round {round}: {e}"),
                    })
                    .await;
                    break;
                }
            }
        }

        round += 1;
    }
    let _ = cfg.auto_refine; // M0: AutoRefine plateau detection not yet implemented.
    Ok(())
}

fn parse_verdict(notes: String) -> CriticVerdict {
    if notes.trim().eq_ignore_ascii_case("no changes needed.")
        || notes.trim().eq_ignore_ascii_case("no changes needed")
    {
        CriticVerdict::NoChangesNeeded
    } else {
        CriticVerdict::Refine { suggestions: notes }
    }
}
