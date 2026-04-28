use std::sync::Arc;

use paperprism_core::{ExpMode, Manifest, RunContext, SourceInputs};
use paperprism_persist::{write_item_ctx, NdjsonEventSink, RunPaths};
use paperprism_pipeline::{BatchRunner, TwoPhasePipelineBuilder};
use paperprism_providers::{FakeImageGenProvider, FakeVlmProvider};

fn tmpdir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pp-mf-{}", ulid::Ulid::new()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[tokio::test]
async fn batch_diagram_manifest_persists_run_dir() {
    // Build manifest inline so the test isn't sensitive to repo layout.
    let yaml = r#"
version: 1
defaults:
  task: diagram
  exp_mode: dev_planner
  vlm:        { provider: fake, model: f }
  image_gen:  { provider: fake, model: f }
  max_critic_rounds: 0
items:
  - id: a
    method_text: "A: encoder-decoder"
    caption: "fig A"
  - id: b
    method_text: "B: pipeline"
    caption: "fig B"
"#;
    let tmp = tmpdir();
    let manifest_path = tmp.join("m.yaml");
    std::fs::write(&manifest_path, yaml).unwrap();
    let m = Manifest::from_path(&manifest_path).expect("manifest parse");
    assert_eq!(m.items.len(), 2);

    let run_id = ulid::Ulid::new().to_string();
    let paths = RunPaths::new(&tmp, &run_id);
    paths.ensure_run_dir().unwrap();

    let pipeline = Arc::new(
        TwoPhasePipelineBuilder::new(
            Arc::new(FakeVlmProvider::default()),
            Arc::new(FakeImageGenProvider),
        )
        .exp_mode(ExpMode::DevPlanner)
        .max_critic_rounds(0)
        .run_dir(paths.run_dir())
        .build(),
    );

    let _sink = NdjsonEventSink::create(&paths).await.unwrap();

    let ctxs: Vec<RunContext> = m
        .items
        .iter()
        .map(|item| {
            let mut ctx = RunContext::new(
                m.defaults.task,
                SourceInputs {
                    method_text: item.method_text.clone(),
                    caption: item.caption.clone(),
                    ..Default::default()
                },
                item.id.clone(),
            );
            ctx.run_meta.run_id = run_id.clone();
            ctx
        })
        .collect();

    let results = BatchRunner::new(pipeline, 4).run_all(ctxs).await;
    assert_eq!(results.len(), 2);
    for r in results {
        let ctx = r.expect("ok");
        write_item_ctx(&paths, &ctx).unwrap();
    }

    assert!(paths.run_dir().exists());
    assert!(paths.item_ctx("a").exists());
    assert!(paths.item_ctx("b").exists());
    assert!(paths.iteration("a", 0, "png").exists());
    assert!(paths.iteration("b", 0, "png").exists());
}
