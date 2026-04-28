# paperprism-pipeline

Two-phase orchestrator + critic refinement loop + concurrent batch runner.

- `TwoPhasePipeline` walks `ExpMode::phase1()` then optional `phase2()` critic loop.
- `CriticLoopState` machine: `Critique → Visualize → Decide`. Stops on
  `NoChangesNeeded`, `max_rounds`, or AutoRefine plateau (note-length delta < 64 chars
  for 2 consecutive rounds).
- `BatchRunner<P: Pipeline>` uses `tokio::Semaphore` + `FuturesUnordered` to cap concurrency.

See [main README](../../README.md).
