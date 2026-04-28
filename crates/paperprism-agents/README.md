# paperprism-agents

Six agent implementations driving the pipeline:

- `InputOptimizer` — disambiguates intent, pulls PDF excerpts
- `Retriever` — selects reference examples (stub; full bench-driven version pending)
- `Planner` — emits detailed figure description
- `Stylist` — refines per NeurIPS 2025 style guide (embedded via `include_str!`)
- `Visualizer` — diagram via ImageGen provider; plot via VLM-emitted PlotSpec → plotters
- `Critic` — emits 5-dim scores + revision suggestions

Prompts ported from PaperBanana, in `src/prompts.rs`.

See [main README](../../README.md).
