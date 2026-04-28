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
/// 3. AutoRefine only: 2 consecutive rounds with note-length plateau
///    (delta < `PLATEAU_DELTA` chars).
const PLATEAU_DELTA: i32 = 64;

pub async fn run_critic_loop(
    ctx: &mut RunContext,
    sink: &mut dyn EventSink,
    agents: &CriticAgents,
    cfg: CriticLoopConfig,
) -> Result<(), PipelineError> {
    let mut round = 0u32;
    let mut history: Vec<usize> = Vec::new();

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

        let notes = ctx
            .iterations
            .last()
            .and_then(|it| it.critic_notes.clone())
            .unwrap_or_default();
        history.push(notes.len());

        let verdict = parse_verdict(notes.clone());
        sink.emit(PipelineEvent::CriticVerdict {
            round,
            verdict: verdict.clone(),
        })
        .await;

        match verdict {
            CriticVerdict::NoChangesNeeded => break,
            CriticVerdict::Refine { suggestions: _ } => {
                if cfg.auto_refine && plateau_reached(&history) {
                    sink.emit(PipelineEvent::LogLine {
                        message: format!("auto_refine: plateau detected at round {round}"),
                    })
                    .await;
                    break;
                }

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
    Ok(())
}

fn plateau_reached(history: &[usize]) -> bool {
    if history.len() < 3 {
        return false;
    }
    let n = history.len();
    let d1 = (history[n - 1] as i32 - history[n - 2] as i32).abs();
    let d2 = (history[n - 2] as i32 - history[n - 3] as i32).abs();
    d1 < PLATEAU_DELTA && d2 < PLATEAU_DELTA
}

fn parse_verdict(notes: String) -> CriticVerdict {
    let t = notes.trim();
    if t.eq_ignore_ascii_case("no changes needed.") || t.eq_ignore_ascii_case("no changes needed") {
        CriticVerdict::NoChangesNeeded
    } else {
        CriticVerdict::Refine { suggestions: notes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plateau_needs_three_samples() {
        assert!(!plateau_reached(&[]));
        assert!(!plateau_reached(&[100]));
        assert!(!plateau_reached(&[100, 90]));
    }

    #[test]
    fn plateau_detects_stable_lengths() {
        assert!(plateau_reached(&[400, 410, 420]));
        assert!(plateau_reached(&[400, 380, 360]));
    }

    #[test]
    fn plateau_rejects_volatile() {
        assert!(!plateau_reached(&[400, 100, 410]));
        assert!(!plateau_reached(&[400, 410, 100]));
    }
}
