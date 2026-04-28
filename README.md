# PaperPrism

Multi-agent framework for generating publication-quality academic diagrams and
statistical plots from text descriptions. Rust port of
[PaperBanana](https://github.com/dwzhu-pku/PaperBanana) with local-first model
providers, a Leptos web UI, and an MCP server for IDE integration.

> Status: pre-0.1.0. M0 scaffold in progress. See
> `~/.claude/plans/i-would-like-to-zazzy-platypus.md` for the full plan.

## Crates

| Crate | Purpose |
|---|---|
| `paperprism-core` | Types, traits, RunContext, manifest schema |
| `paperprism-providers` | VLM + ImageGen provider impls (feature-gated) |
| `paperprism-agents` | Optimizer, Retriever, Planner, Stylist, Visualizer, Critic |
| `paperprism-pipeline` | Orchestrator, two-phase + critic loop, batch runner |
| `paperprism-plot` | Pure-Rust plot rendering via `plotters` |
| `paperprism-pdf` | PDF text + figure extraction |
| `paperprism-persist` | Run filesystem layout, resume |
| `paperprism-cli` | `paperprism` binary |
| `paperprism-mcp` | `paperprism-mcp` stdio MCP server |
| `paperprism-studio` | Leptos SSR app |
| `paperprism-skill` | Claude Code skill shim |

## Build

```sh
cargo build --workspace
cargo test  --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## License

MIT — see `LICENSE`.
