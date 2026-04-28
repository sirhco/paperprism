# PaperPrism

Multi-agent framework for generating publication-quality academic diagrams and
statistical plots from text descriptions. Rust port of
[PaperBanana](https://github.com/dwzhu-pku/PaperBanana) with local-first model
providers, a web UI, and an MCP server for IDE integration.

> ⚠️ **Alpha Software — Use With Caution**
>
> PaperPrism is in active alpha development. APIs, configuration formats, and CLI interfaces may change without notice between releases. Data loss, crashes, and breaking changes are possible. Not recommended for production use. Feedback and bug reports welcome via [GitHub Issues](https://github.com/chrisolson/paperprism/issues).

## Install

### macOS / Linux (Homebrew)

```sh
brew tap chrisolson/paperprism
brew install paperprism
```

### Windows (Chocolatey)

```powershell
choco install paperprism
```

### From source (any platform)

```sh
cargo install --path crates/paperprism-cli
cargo install --path crates/paperprism-mcp
cargo install --path crates/paperprism-studio
```

### Pre-built binary

Grab a tarball/zip for your platform from
[Releases](https://github.com/chrisolson/paperprism/releases) and put the
three binaries (`paperprism`, `paperprism-mcp`, `paperprism-studio`) on your
`PATH`.

## Quick start

```sh
paperprism init                     # writes ~/.paperprism/config.toml
paperprism run --caption "..."      # single figure
paperprism batch manifest.yaml      # many figures concurrently
paperprism-studio --port 8721       # web UI at http://127.0.0.1:8721
```

### Reference example workflows

PaperPrism supports three new flows beyond plain text → figure:

- **Manual reference selection.** Browse cached PaperBananaBench items at
  `/examples` (or curl `/api/examples/{diagram|plot}`). Tick boxes, copy
  the comma-separated `reference_ids` into the diagram/plot form. The
  Retriever skips its scoring and uses your picks directly.
- **Upload plot code.** Plot form has a "Plot code" textarea. Paste
  matplotlib Python; the `python` plot backend (`pip install matplotlib`)
  runs your code in a `python3 -` subprocess and reads the PNG back.
  Bypasses VLM PlotSpec emission entirely.
- **Polish existing diagrams.** `paperprism polish --image draft.png
  --caption "..."` runs the Stylist + Critic against the NeurIPS style
  guide on a user-supplied figure. Emits a revised description; pair with
  `generate_diagram` to re-render. Studio page at `/polish`. MCP tool
  `polish_diagram`.

### MCP integration (Claude Code, Cursor, Zed)

Add to your MCP client config:

```json
{ "mcpServers": { "paperprism": { "command": "paperprism-mcp" } } }
```

Six tools become available: `generate_diagram`, `generate_plot`,
`evaluate_diagram`, `batch_generate`, `get_run`, `continue_run`.

### Claude Code skills

Skill markdown files in `skills/` define `/generate-diagram`,
`/generate-plot`, `/evaluate-diagram`. Drop them into your skills directory.

## Providers

| Provider | VLM | ImageGen | Notes |
|---|---|---|---|
| Ollama (local) | yes | — | Default. `ollama serve` on :11434. |
| Plotters (local) | — | yes (plots) | Pure-Rust, no Python dep. |
| mflux (local, MLX) | — | yes (diagrams) | Apple Silicon only. `pip install mflux`. |
| Gemini Direct | yes | yes | API key via `paperprism keys set google`. |
| Gemini Vertex | yes | yes | ADC auth, opt-in feature flag. |
| OpenAI | yes | yes | `keys set openai`. |
| Anthropic | yes | — | `keys set anthropic`. |
| OpenRouter | yes | — | `keys set openrouter`. |
| Shimmy (local, Rust) | yes | — | OpenAI-compat HTTP. |

API keys are stored in the OS keyring (Keychain / Credential Manager /
Secret Service), never in plain files.

For per-provider setup, model selection, troubleshooting, and cost
guidance, see [PROVIDERS.md](PROVIDERS.md). For local testing flows
see [TESTING.md](TESTING.md).

## Crates

| Crate | Purpose |
|---|---|
| `paperprism-core` | Types, traits, RunContext, manifest schema |
| `paperprism-providers` | VLM + ImageGen provider impls (feature-gated) |
| `paperprism-agents` | Optimizer, Retriever, Planner, Stylist, Visualizer, Critic |
| `paperprism-pipeline` | Orchestrator, two-phase + critic loop, batch runner |
| `paperprism-plot` | Pure-Rust plot rendering via `plotters` |
| `paperprism-pdf` | PDF text extraction |
| `paperprism-persist` | Run filesystem layout, resume |
| `paperprism-cli` | `paperprism` binary |
| `paperprism-mcp` | `paperprism-mcp` stdio MCP server |
| `paperprism-studio` | Web UI + Axum API |
| `paperprism-skill` | Claude Code skill shim |

## Development

```sh
cargo build --workspace
cargo test  --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check

# release build for current host
scripts/build-release.sh

# explicit target
scripts/build-release.sh aarch64-apple-darwin
```

Cutting a release:

```sh
git tag v0.1.0 && git push --tags         # CI builds & publishes artifacts
scripts/update-homebrew-shas.sh v0.1.0    # refresh formula sha256s
scripts/update-chocolatey-sha.sh v0.1.0   # refresh choco package sha256
```

Edition 2024, MSRV 1.85.

## License

Apache 2.0 — see `LICENSE`.
