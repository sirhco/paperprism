use std::sync::Arc;

use paperprism_core::{EventSink, ExpMode, PipelineEvent, RunContext, SourceInputs, TaskKind};
use paperprism_pipeline::{Pipeline, TwoPhasePipelineBuilder};
use paperprism_providers::{FakeImageGenProvider, FakeVlmProvider};
use tokio::sync::Mutex;

#[derive(Default, Clone)]
struct CountingSink(Arc<Mutex<Vec<PipelineEvent>>>);

#[async_trait::async_trait]
impl EventSink for CountingSink {
    async fn emit(&mut self, event: PipelineEvent) {
        self.0.lock().await.push(event);
    }
}

fn tmpdir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pp-pipe-{}", ulid::Ulid::new()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[tokio::test]
async fn dev_full_pipeline_produces_iteration() {
    let tmp = tmpdir();
    let pipeline = TwoPhasePipelineBuilder::new(
        Arc::new(FakeVlmProvider::default()),
        Arc::new(FakeImageGenProvider),
    )
    .exp_mode(ExpMode::DevFull)
    .max_critic_rounds(1)
    .run_dir(&tmp)
    .build();

    let ctx = RunContext::new(
        TaskKind::Diagram,
        SourceInputs {
            method_text: Some("transformer self-attention".into()),
            caption: Some("multi-head attention".into()),
            ..Default::default()
        },
        "test-item",
    );

    let mut sink = CountingSink::default();
    let result = pipeline.run(ctx, &mut sink).await.expect("pipeline runs");

    assert!(
        !result.iterations.is_empty(),
        "should produce at least one iteration"
    );
    assert!(
        result.iterations.iter().any(|i| i.succeeded),
        "should have a successful iteration"
    );
    assert!(result.plan.is_some());
    assert!(result.style.is_some());
    assert!(result.optimized_input.is_some());

    // Image bytes were persisted.
    let img = result
        .last_successful()
        .and_then(|i| i.image_path.as_ref())
        .expect("image_path");
    assert!(img.exists(), "image file should exist");

    let events = sink.0.lock().await;
    let starts = events
        .iter()
        .filter(|e| matches!(e, PipelineEvent::AgentStart { .. }))
        .count();
    assert!(starts >= 5, "expected ≥5 agent starts, got {starts}");
}

#[tokio::test]
async fn vanilla_mode_skips_planning() {
    let tmp = tmpdir();
    let pipeline = TwoPhasePipelineBuilder::new(
        Arc::new(FakeVlmProvider::default()),
        Arc::new(FakeImageGenProvider),
    )
    .exp_mode(ExpMode::Vanilla)
    .max_critic_rounds(0)
    .run_dir(&tmp)
    .build();

    let ctx = RunContext::new(
        TaskKind::Diagram,
        SourceInputs {
            caption: Some("x".into()),
            ..Default::default()
        },
        "v",
    );

    let mut sink = paperprism_core::NoopEventSink;
    let result = pipeline.run(ctx, &mut sink).await.expect("runs");
    assert!(result.plan.is_none());
    assert!(result.style.is_none());
    assert_eq!(result.iterations.len(), 1);
}

#[tokio::test]
async fn batch_runner_processes_all_items() {
    let tmp = tmpdir();
    let pipeline = Arc::new(
        TwoPhasePipelineBuilder::new(
            Arc::new(FakeVlmProvider::default()),
            Arc::new(FakeImageGenProvider),
        )
        .exp_mode(ExpMode::DevPlanner)
        .max_critic_rounds(0)
        .run_dir(&tmp)
        .build(),
    );
    let runner = paperprism_pipeline::BatchRunner::new(pipeline, 4);

    let items: Vec<RunContext> = (0..5)
        .map(|i| {
            RunContext::new(
                TaskKind::Diagram,
                SourceInputs {
                    caption: Some(format!("item {i}")),
                    ..Default::default()
                },
                format!("item-{i}"),
            )
        })
        .collect();

    let results = runner.run_all(items).await;
    assert_eq!(results.len(), 5);
    for r in results {
        let ctx = r.expect("each item runs");
        assert!(ctx.plan.is_some());
    }
}
