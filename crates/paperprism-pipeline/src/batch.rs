use std::sync::Arc;

use futures::stream::{FuturesUnordered, StreamExt};
use paperprism_core::{NoopEventSink, PipelineError, RunContext};
use tokio::sync::Semaphore;

use crate::orchestrator::Pipeline;

pub struct BatchRunner<P: Pipeline> {
    pipeline: Arc<P>,
    max_concurrent: usize,
}

impl<P: Pipeline + 'static> BatchRunner<P> {
    pub fn new(pipeline: Arc<P>, max_concurrent: usize) -> Self {
        Self {
            pipeline,
            max_concurrent: max_concurrent.max(1),
        }
    }

    /// Runs all items concurrently, capped by `max_concurrent`.
    /// Returns results in submission order.
    pub async fn run_all(&self, items: Vec<RunContext>) -> Vec<Result<RunContext, PipelineError>> {
        let sem = Arc::new(Semaphore::new(self.max_concurrent));
        let mut futs = FuturesUnordered::new();

        for (idx, ctx) in items.into_iter().enumerate() {
            let sem = sem.clone();
            let pipeline = self.pipeline.clone();
            futs.push(async move {
                let _permit = sem.acquire_owned().await.expect("semaphore closed");
                let mut sink = NoopEventSink;
                let res = pipeline.run(ctx, &mut sink).await;
                (idx, res)
            });
        }

        let mut out: Vec<Option<Result<RunContext, PipelineError>>> =
            (0..futs.len()).map(|_| None).collect();
        while let Some((idx, res)) = futs.next().await {
            out[idx] = Some(res);
        }
        out.into_iter()
            .map(|o| o.expect("all slots filled"))
            .collect()
    }
}
