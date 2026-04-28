//! Throughput baseline for the orchestrator with Fake providers. Compare to
//! PaperBanana wall time + memory by running both on identical inputs.

use std::sync::Arc;

use criterion::{Criterion, criterion_group, criterion_main};
use paperprism_core::{ExpMode, NoopEventSink, RunContext, SourceInputs, TaskKind};
use paperprism_pipeline::{BatchRunner, Pipeline, TwoPhasePipelineBuilder};
use paperprism_providers::{FakeImageGenProvider, FakeVlmProvider};
use tokio::runtime::Runtime;

fn make_pipeline() -> paperprism_pipeline::TwoPhasePipeline {
    TwoPhasePipelineBuilder::new(
        Arc::new(FakeVlmProvider::default()),
        Arc::new(FakeImageGenProvider),
    )
    .exp_mode(ExpMode::DevPlanner)
    .max_critic_rounds(0)
    .run_dir(std::env::temp_dir().join("pp-bench"))
    .build()
}

fn ctx(id: &str) -> RunContext {
    RunContext::new(
        TaskKind::Diagram,
        SourceInputs {
            method_text: Some("transformer self-attention".into()),
            caption: Some("multi-head attention".into()),
            ..Default::default()
        },
        id,
    )
}

fn single_pipeline(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let pipeline = make_pipeline();
    c.bench_function("pipeline/dev_planner/single", |b| {
        b.to_async(&rt).iter(|| async {
            let mut sink = NoopEventSink;
            pipeline.run(ctx("bench"), &mut sink).await.unwrap()
        });
    });
}

fn batch_8(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let pipeline = Arc::new(make_pipeline());
    c.bench_function("pipeline/dev_planner/batch_8_concurrent_4", |b| {
        b.to_async(&rt).iter(|| async {
            let runner = BatchRunner::new(pipeline.clone(), 4);
            let items: Vec<RunContext> = (0..8).map(|i| ctx(&format!("b{i}"))).collect();
            runner.run_all(items).await
        });
    });
}

criterion_group!(benches, single_pipeline, batch_8);
criterion_main!(benches);
