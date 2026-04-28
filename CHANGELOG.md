# Changelog

All notable changes to PaperPrism. Format follows [Keep a Changelog](https://keepachangelog.com).

## [Unreleased]

## [0.1.0] — 2026-04-28

Initial public release.

### Pipeline

- Two-phase multi-agent pipeline ported from PaperBanana: Input Optimizer,
  Retriever (stub), Planner, Stylist, Visualizer, Critic.
- Typed `RunContext` replacing PaperBanana's `Dict[str, Any]`.
- Critic loop state machine with rollback on visualizer failure.
- AutoRefine mode with note-length plateau detection.
- Batch runner with `tokio::Semaphore` concurrency cap.

### Providers

- Ollama (local VLM) via `POST /api/chat`.
- Pure-Rust plot rendering via `plotters` (line, bar, grouped_bar, scatter,
  histogram).
- Gemini Direct (VLM + ImageGen).
- Gemini Vertex (VLM + ImageGen, ADC auth, opt-in feature).
- OpenAI / OpenRouter / Shimmy via shared OpenAI-compat client.
- Anthropic Messages API (text + image blocks).
- mflux ImageGen sidecar (Apple Silicon).
- `RetryProvider` decorator with capped exponential backoff.
- Blanket impls so `Arc<dyn VlmProvider>` stacks through decorators.

### Persistence

- Run filesystem layout `~/.paperprism/runs/<ulid>/`.
- Atomic JSON writes for `run.json` / `ctx.json`.
- `NdjsonEventSink` for append-only event log.
- OS keyring secrets (Keychain / Credential Manager / Secret Service).

### Surfaces

- `paperprism` CLI: `init`, `run`, `batch`, `keys {set,unset,list}`,
  `studio`.
- `paperprism-studio` web UI (Axum + server-rendered HTML, SSE event
  streaming, run browser, run continuation).
- `paperprism-mcp` stdio MCP server with 6 tools (`generate_diagram`,
  `generate_plot`, `evaluate_diagram`, `batch_generate`, `get_run`,
  `continue_run`).
- Claude Code skill markdown files for `/generate-diagram`,
  `/generate-plot`, `/evaluate-diagram`.

### Inputs

- PDF text extraction via `pdf-extract` with keyword-scored excerpt
  selection wired into Input Optimizer.
- Manifest format (YAML/JSON) with `garde` validation.

### Distribution

- GitHub Actions release workflow building macOS aarch64+x86_64,
  Linux musl x86_64+aarch64, Windows MSVC.
- Ad-hoc codesigning on macOS.
- Homebrew formula + tap.
- Chocolatey nuspec + install/uninstall scripts.
- Helper scripts for sha256 refresh post-release.
