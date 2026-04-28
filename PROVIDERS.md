# PaperPrism Provider Setup Guide

Comprehensive per-provider setup, configuration, and troubleshooting.
Pairs with [TESTING.md](TESTING.md) (test commands) and
[README.md](README.md) (overview).

PaperPrism splits providers into two roles:

- **VLM (Vision-Language Model)** — used by InputOptimizer, Planner,
  Stylist, Critic agents. Reads text + optionally images. Required.
- **ImageGen** — used by Visualizer for diagrams. Plot rendering uses
  the pure-Rust `plotters` backend or the Python sidecar (`plot_code`
  upload), so ImageGen is only required for diagrams.

---

## Provider matrix

| Provider | VLM | ImageGen | Auth | Local? | Status |
|---|---|---|---|---|---|
| **Fake** | yes | yes | none | local | testing only |
| **Ollama** | yes | no | none | local | recommended local default |
| **Shimmy** | yes | no | none | local (Rust server) | OpenAI-compat |
| **mflux** | — | yes | none | local (Apple Silicon) | MLX-based |
| **Gemini Direct** | yes | yes | API key | cloud | nanobanana-pro routes here |
| **Gemini Vertex** | yes | yes | ADC | cloud | enterprise GCP |
| **OpenAI** | yes | yes | API key | cloud | gpt-4o, dall-e-3 |
| **OpenRouter** | yes | — | API key | cloud | model marketplace |
| **Anthropic** | yes | — | API key | cloud | claude-sonnet/opus |
| **Plotters** | — | yes (plots) | none | local | pure Rust |
| **Python** | — | yes (plots, user code) | none | local | matplotlib sidecar |

---

## Common config (`~/.paperprism/config.toml`)

`paperprism init` writes this:

```toml
[defaults]
task = "diagram"
exp_mode = "dev_full"
max_critic_rounds = 3

[vlm]
provider = "ollama"
model = "qwen2.5-vl:7b"

[image_gen]
provider = "fake"
model = "fake"

[providers.ollama]
base_url = "http://localhost:11434"

[plot]
backend = "plotters"
```

Edit by hand or via Studio `/settings` (web UI form).

API keys are **never** in this file. They live in the OS keyring (macOS
Keychain / Windows Credential Manager / Linux Secret Service via
`paperprism keys set <provider>`) or in environment variables (fallback).

Resolution order: keyring → env var → fail with clear message.

---

## 1. Fake (testing only)

No setup. Use when running tests or smoke-checking the pipeline without
network or local models.

```toml
[vlm]
provider = "fake"
model = "fake"

[image_gen]
provider = "fake"
model = "fake"
```

`FakeVlmProvider` returns the canned string `"fake-vlm-response"`.
`FakeImageGenProvider` returns a 1×1 transparent PNG. Critic loop runs
but no real intelligence — useful only for end-to-end plumbing tests.

---

## 2. Ollama (recommended local default)

### Install + start

```sh
# macOS / Linux / Windows: see ollama.com/download
brew install ollama        # macOS
ollama serve &             # leave running, listens on :11434
```

### Pull a vision model

```sh
ollama pull qwen2.5-vl:3b   # ~2.5GB, 8GB RAM minimum
ollama pull qwen2.5-vl:7b   # ~5GB, 16GB+ RAM (better quality)
ollama pull llama3.2-vision # alternative
ollama pull llava           # smaller, older
```

### Verify

```sh
curl -s http://localhost:11434/api/tags | jq '.models[].name'
ollama run qwen2.5-vl:3b "Hello" --keepalive 0
```

### Config

```toml
[vlm]
provider = "ollama"
model = "qwen2.5-vl:7b"

[providers.ollama]
base_url = "http://localhost:11434"
```

For remote Ollama (different host):

```toml
[providers.ollama]
base_url = "http://10.0.0.5:11434"
```

### Smoke

```sh
RUN_LIVE_TESTS=1 PP_LIVE_VLM_MODEL=qwen2.5-vl:3b \
  cargo test -p paperprism-providers --test live_ollama -- --nocapture
```

### Troubleshooting

- **"connection refused"** — `ollama serve` not running.
- **"model not found"** — run `ollama pull <model>` first.
- **First-call slow** — Ollama loads model on first request; subsequent
  calls reuse the loaded weights for ~5min.
- **Empty PlotSpec error** — qwen2.5-vl:3b is too small to reliably emit
  PlotSpec JSON. Bump to 7b or use a cloud VLM for plots.
- **Limitation**: Ollama has no image-gen path. Pair with mflux (local)
  or Gemini Direct (cloud) for diagram image generation.

---

## 3. Shimmy (local OpenAI-compat Rust server)

Shimmy serves any GGUF model via an OpenAI `chat/completions`-compatible
HTTP endpoint. No setup beyond running the server; PaperPrism speaks to
it as if it were OpenAI.

### Install

See https://github.com/Michael-A-Kuykendall/shimmy.

### Config

```toml
[vlm]
provider = "shimmy"
model = "<your-loaded-model-id>"

[providers.shimmy]
base_url = "http://localhost:11435"
```

### Notes

- No auth headers sent.
- Vision support depends on the loaded model.
- Image generation: not supported.

---

## 4. mflux (local, Apple Silicon image gen)

MLX-based image generation. Apple Silicon only. mflux ships a family of
console_scripts — paperprism dispatches to the right binary per variant.

### Install

```sh
pip install mflux
```

Verify any one binary:

```sh
mflux-generate --model schnell --prompt "test" --steps 2 --output /tmp/test.png
```

### Variant catalog

Pick the variant via Studio → Settings → MFlux, or set
`providers.mflux.variant` in `config.toml`.

| Slug                  | Binary                          | Task        | Default steps | Approx size |
|-----------------------|---------------------------------|-------------|---------------|-------------|
| `flux1`               | `mflux-generate`                | t2i         | 14            | ~24 GB      |
| `z-image`             | `mflux-generate-z-image`        | t2i         | 50            | ~12 GB      |
| `z-image-turbo`       | `mflux-generate-z-image-turbo`  | t2i         | 9             | ~12 GB      |
| `flux2-klein-4b`      | `mflux-generate-flux2`          | t2i         | 4             | ~15 GB      |
| `flux2-klein-9b`      | `mflux-generate-flux2`          | t2i         | 4             | ~32 GB      |
| `flux2-klein-base-4b` | `mflux-generate-flux2`          | t2i         | 50            | ~15 GB      |
| `flux2-klein-base-9b` | `mflux-generate-flux2`          | t2i         | 50            | ~32 GB      |
| `flux2-edit`          | `mflux-generate-flux2-edit`     | edit        | 4             | ~15 GB      |
| `fibo`                | `mflux-generate-fibo`           | t2i         | 50            | ~32 GB      |
| `fibo-lite`           | `mflux-generate-fibo`           | t2i         | 8             | ~32 GB      |
| `fibo-edit`           | `mflux-generate-fibo-edit`      | edit        | 50            | ~32 GB      |
| `fibo-edit-rmbg`      | `mflux-generate-fibo-edit`      | bg removal  | 10            | ~32 GB      |
| `qwen`                | `mflux-generate-qwen`           | t2i         | 30            | ~58 GB      |
| `qwen-edit`           | `mflux-generate-qwen-edit`      | edit        | 30            | ~58 GB      |
| `seedvr2-3b`          | `mflux-generate-seedvr2`        | upscale     | 1             | ~6 GB       |
| `seedvr2-7b`          | `mflux-generate-seedvr2`        | upscale     | 1             | ~14 GB      |
| `depth-pro`           | `mflux-save-depth`              | depth map   | —             | ~2 GB       |

The Studio Settings page reads the same catalog and shows only the flags
each variant accepts (steps / guidance / quantize / negative-prompt /
LoRA / dimensions / resolution / softness / low-ram / mlx-cache-limit /
prompt-file / metadata / mask-path).

### Config

```toml
[image_gen]
provider = "mflux"
model = "schnell"  # ignored when providers.mflux.variant is set

[providers.mflux]
variant = "flux2-klein-4b"   # see catalog above
bin_dir = "/opt/homebrew/bin" # optional; falls back to PATH
steps = 4
guidance = 1.0
width = 1024
height = 560
quantize = 8
# variant-specific knobs:
# negative_prompt = "..."     # z-image, flux1, qwen
# lora_paths = ["a.safetensors"]
# lora_scales = [0.5]
# resolution = "2x"           # seedvr2 only
# softness = 0.0              # seedvr2 only
# low_ram = true              # seedvr2 only
# mlx_cache_limit_gb = 16     # seedvr2 only
# prompt_file = "p.json"      # fibo / fibo-lite
# metadata = true             # fibo / fibo-edit
# mask_path = "/path/mask.png" # fibo-edit
```

Edit / upscale / depth variants need a reference image — paperprism maps
`ImageGenRequest.reference_images` to `--image-paths` (or `--image-path`
for single-input variants). They're only useful in flows like Polish
where the pipeline already has a candidate image.

### Modes

paperprism's mflux provider has two execution modes:

- **Shell** (default for every variant) — spawns the variant binary per
  call. Reliable, simple, but pays MLX model load (~3s) on every
  invocation.
- **Sidecar** — long-lived `mflux-generate --serve` subprocess with
  newline-delimited JSON over stdin/stdout. Reuses loaded model across
  calls. ~10× faster for batch runs. Restricted to the legacy `flux1`
  variant — none of the per-model binaries support `--serve`.

```rust
let provider = MfluxProvider::default().with_mode(MfluxMode::Sidecar);
```

### Troubleshooting

- **"spawn mflux-...: No such file or directory"** — that variant's
  binary isn't on PATH. Run `pip install mflux` in the active Python env;
  or set `providers.mflux.bin_dir` to the dir containing the binaries.
- **"mflux (variant) exit Some(1)"** — usually OOM. Drop `quantize` to 4,
  pick a smaller variant (`flux2-klein-4b` over `qwen`), or fewer steps.
- **"requires reference images"** — the chosen variant is edit/upscale/
  depth and the run didn't supply any. Switch to a t2i variant or use a
  flow (Polish) that produces a candidate first.
- **Limitation**: Apple Silicon only. On Intel Mac / Linux / Windows,
  fall back to Gemini Direct or skip diagram generation.

---

## 5. Gemini Direct (cloud, free tier available)

Google AI Studio's free-tier API. Simplest cloud path to working
diagrams.

### Get a key

https://aistudio.google.com/apikey

### Store in keyring

```sh
paperprism keys set google
# paste key when prompted (hidden input)
```

Or via env var:

```sh
export GOOGLE_API_KEY=...
```

(Keyring takes precedence if both set.)

### Config

```toml
[vlm]
provider = "gemini_direct"
model = "gemini-2.5-flash"          # fast, cheap
# or "gemini-2.5-pro" for higher quality

[image_gen]
provider = "gemini_direct"
model = "gemini-2.5-flash-image-preview"   # aka "nanobanana"
# or whatever the current image-capable model is
```

### nanobanana-pro

`nanobanana` is Google's nickname for Gemini's image-gen model variants
(currently `gemini-2.5-flash-image-preview`). PaperPrism doesn't have a
separate provider — just use `gemini_direct` and set `model` to the
image-capable Gemini variant. The provider auto-requests
`responseModalities: ["IMAGE", "TEXT"]` for image-gen calls.

### Smoke

```sh
paperprism keys set google
echo '[defaults]
task = "diagram"
exp_mode = "dev_planner"
max_critic_rounds = 0

[vlm]
provider = "gemini_direct"
model = "gemini-2.5-flash"

[image_gen]
provider = "gemini_direct"
model = "gemini-2.5-flash-image-preview"

[plot]
backend = "plotters"
' > ~/.paperprism/config.toml

paperprism run --caption "transformer self-attention" --task diagram
```

Inspect `~/.paperprism/runs/<id>/items/single/iterations/0.png`.

### Troubleshooting

- **"401 Unauthorized"** — invalid key. Re-run `paperprism keys set google`.
- **"429 Too Many Requests"** — free tier rate-limited. RetryProvider
  backs off automatically; if persistent, wait or upgrade.
- **"no inline_data in response"** — model returned text-only. Either
  the model isn't image-capable (use `gemini-2.5-flash-image-preview`,
  not `gemini-2.5-flash`) or the prompt was rejected.
- **Quota concerns**: free tier has daily limits per project. Check
  https://aistudio.google.com/apikey for current numbers.

---

## 6. Gemini Vertex (cloud, enterprise GCP)

Same payload as Gemini Direct but via Vertex AI's per-project endpoint
with ADC auth. Use this if your org requires GCP IAM control.

### Build with feature flag

Vertex pulls heavy `gcp_auth` deps and is opt-in:

```sh
cargo build --release -p paperprism-cli \
  --features paperprism-providers/gemini_vertex
```

### Auth via ADC

```sh
gcloud auth application-default login
```

### Config

```toml
[vlm]
provider = "gemini_vertex"
model = "gemini-2.5-flash"

[image_gen]
provider = "gemini_vertex"
model = "gemini-2.5-flash-image-preview"

[providers.gemini_vertex]
project = "your-gcp-project-id"
location = "us-central1"
```

### Note

Currently the factory marks `gemini_vertex` as needing async init and
returns an error — Vertex provider is built but not yet wired into the
factory. Track in #M2.5. Plain Gemini Direct is the recommended path
for individual users.

---

## 7. OpenAI (cloud)

### Get a key

https://platform.openai.com/api-keys

```sh
paperprism keys set openai
```

### Config

```toml
[vlm]
provider = "openai"
model = "gpt-4o"
# or "gpt-4o-mini" (cheaper)

[image_gen]
provider = "openai"
model = "dall-e-3"      # currently routed via OpenAI compat client
```

### Note

OpenAI image generation uses a different endpoint
(`/v1/images/generations`) than chat. The current OpenAI provider in
PaperPrism only implements the chat endpoint. For OpenAI image gen
support, track in M2.5 — fall back to Gemini Direct for diagrams in the
meantime.

### Vision

GPT-4o supports image inputs (sent as `data:image/png;base64,...` URLs
in the `image_url` content block). The Critic agent uses this when
inspecting iteration images.

---

## 8. OpenRouter (cloud, model marketplace)

Single API key gets access to dozens of models (Claude, Gemini, Llama,
Mistral, etc.).

### Get a key

https://openrouter.ai/keys

```sh
paperprism keys set openrouter
```

### Config

```toml
[vlm]
provider = "openrouter"
model = "anthropic/claude-3.5-sonnet"
# or "google/gemini-2.5-pro"
# or "openai/gpt-4o"
# or any OpenRouter-listed slug
```

### Note

OpenRouter doesn't currently expose image-generation endpoints. Use
OpenRouter for VLM, pair with mflux/Gemini Direct for image gen.

---

## 9. Anthropic (cloud)

### Get a key

https://console.anthropic.com/settings/keys

```sh
paperprism keys set anthropic
```

### Config

```toml
[vlm]
provider = "anthropic"
model = "claude-sonnet-4-6"
# or "claude-opus-4-7"
# or "claude-haiku-4-5"
```

### Vision

Claude supports image inputs via the Messages API's `image` content
block (base64 + media_type). PaperPrism's Anthropic provider sends them
correctly.

### Note

Anthropic does **not** offer image generation. VLM only. Pair with
mflux/Gemini for diagram image gen.

---

## 10. Plotters (local, default plot backend)

Pure-Rust statistical plot rendering. No setup. No Python. Used by the
Visualizer when task = `plot` and no `plot_code` is supplied.

### Config

```toml
[plot]
backend = "plotters"
```

### Supported chart types

`line`, `bar`, `grouped_bar`, `scatter`, `histogram`. `box` returns
`PlotError::Unsupported`.

### How it works

Stylist agent emits a styled description. Visualizer asks the VLM to
emit a `PlotSpec` JSON conforming to:

```jsonc
{
  "chart_type": "grouped_bar",
  "title": "Method accuracy across datasets",
  "x_label": "dataset",
  "y_label": "accuracy",
  "series": [
    { "name": "ours",     "xs": [0,1,2], "ys": [0.92, 0.88, 0.91] },
    { "name": "baseline", "xs": [0,1,2], "ys": [0.85, 0.82, 0.84] }
  ]
}
```

Pure-Rust renderer converts to PNG. NeurIPS palette + sans-serif theme
in `crates/paperprism-plot/src/theme.rs`.

### Troubleshooting

- **"PlotSpec parse: ..."** — VLM didn't emit valid JSON. Larger model
  helps (`qwen2.5-vl:7b` over `:3b`, GPT-4o over GPT-4o-mini).
- **"empty series"** — VLM emitted JSON but with no data points.
- **Unsupported chart type** — pick a different chart, or use the Python
  backend (next section).

---

## 11. Python (local, user-uploaded plot code)

Run user-supplied matplotlib code directly. Bypasses VLM PlotSpec
emission entirely.

### Build with feature

The agents crate already enables `paperprism-plot/python` by default,
so any release build supports it.

### Install matplotlib

```sh
pip install matplotlib
```

PaperPrism uses `python3` from PATH by default. Override:

```sh
export PP_PYTHON=/usr/local/bin/python3.12
```

### Use it

Three entry points:

**1. CLI manifest with `plot_code`:**

```yaml
items:
  - id: my_plot
    task: plot
    plot_code: |
      import matplotlib.pyplot as plt
      fig, ax = plt.subplots(figsize=(8, 5))
      ax.bar(["A", "B", "C"], [3, 5, 4])
      ax.set_title("Sample bar chart")
```

Or `plot_code_path: ./my_plot.py` to read from a file.

**2. Studio plot form:**

`/plot` page has a "Plot code" textarea — paste matplotlib code there.

**3. MCP `generate_plot`:**

The current MCP tool schema doesn't yet expose `plot_code` directly.
Track in M2.5 — for now use CLI/Studio.

### Sandboxing

Limited. The wrapper:

- Forces `matplotlib.use("Agg")` (no GUI).
- Saves to a temp PNG path; reads it back; deletes.
- 30s wallclock timeout.

Code runs as the current user with full filesystem access. **Don't
execute untrusted code.** Sandboxing improvements are tracked separately.

### Troubleshooting

- **"spawn python: No such file or directory"** — `python3` not on PATH.
  Set `PP_PYTHON=/path/to/python`.
- **"python timeout"** — code took >30s. Reduce dataset size or check
  for infinite loops.
- **"python exit Some(1): ..."** — runtime error in user code; the
  stderr's first 10 lines are returned.

---

## Switching providers mid-batch (manifest override)

A manifest can pin specific providers regardless of system config:

```yaml
version: 1
defaults:
  task: diagram
  exp_mode: dev_full
  vlm:
    provider: ollama
    model: qwen2.5-vl:7b
  image_gen:
    provider: gemini_direct
    model: gemini-2.5-flash-image-preview
  max_critic_rounds: 2
items:
  - id: fig1
    method_text_path: ./papers/attn.md
    caption: "multi-head attention"
```

This lets a single batch run pull free local VLM (Ollama) for cheap
agent work + paid cloud (Gemini) only for the final image render.

---

## Provider precedence + retry behavior

All providers are wrapped in `RetryProvider` in the factory. Defaults:

- 5 attempts max
- 500ms base delay
- 30s max delay (capped exponential backoff: `min(500ms × 2^attempt, 30s)`)
- Retried errors: `RateLimited`, `Transport`, `Unavailable`
- Not retried: `Auth`, `Malformed`, `Unsupported`

Tune in `paperprism-providers/src/retry.rs` (not currently exposed via
config — track in M2.5).

---

## Verifying a provider works

Generic recipe for any provider:

```sh
# 1. Configure
$EDITOR ~/.paperprism/config.toml

# 2. Set keys (cloud only)
paperprism keys set <provider>

# 3. Smoke
paperprism run --caption "test" --task diagram --exp-mode dev_planner

# 4. Inspect
RUN=$(paperprism runs list | head -1)
paperprism runs show "$RUN"
ls ~/.paperprism/runs/$RUN/items/single/iterations/
cat ~/.paperprism/runs/$RUN/events.ndjson | head
```

If `events.ndjson` shows `AgentStart` for each agent and a final image
in `iterations/0.png` larger than ~1KB, the provider works.

---

## Cost guidance

Rough per-run cost (Phase 1: 4 agents × 1 prompt each, ~2k tokens
total; no critic loop):

| Provider | Model | ~Cost / run | Notes |
|---|---|---|---|
| Ollama | qwen2.5-vl:7b | $0 | local |
| mflux | schnell | $0 | local, Apple Silicon |
| Gemini Direct | gemini-2.5-flash | <$0.001 | free tier covers ~1.5k/day |
| Gemini Direct | gemini-2.5-flash-image-preview | ~$0.04 / image | image gen tier |
| OpenAI | gpt-4o | ~$0.01 | text only |
| OpenAI | dall-e-3 | ~$0.04 / image | not yet wired |
| Anthropic | claude-sonnet-4-6 | ~$0.01 | text only |
| OpenRouter | varies | varies | check openrouter.ai pricing |

Critic loop multiplies these by `(max_critic_rounds + 1)` since each
round runs Critic + Visualizer.

---

## Adding a new provider

If you want to support a provider not on this list:

1. Add the wire-format adapter in
   `crates/paperprism-providers/src/<name>.rs`. Implement `VlmProvider`
   and/or `ImageGenProvider`.
2. Add a `ProviderId` variant in `crates/paperprism-core/src/provider.rs`.
3. Wire the constructor into `paperprism-config/src/lib.rs`'s
   `build_vlm_from` / `build_image_gen_from`.
4. Add a feature flag in
   `crates/paperprism-providers/Cargo.toml` so heavy SDKs are opt-in.
5. Add tests in `crates/paperprism-providers/tests/<name>.rs` using
   `mockito` for HTTP mocking.

The Anthropic and OpenAI-compat providers are good templates.

---

## Quick reference: change provider in 30 seconds

```sh
# Local-only (Ollama VLM, fake image gen)
sed -i.bak 's/^provider = .*/provider = "ollama"/'   ~/.paperprism/config.toml

# Cloud (Gemini for both)
paperprism keys set google
cat > ~/.paperprism/config.toml <<'EOF'
[defaults]
task = "diagram"
exp_mode = "dev_full"
max_critic_rounds = 1
[vlm]
provider = "gemini_direct"
model    = "gemini-2.5-flash"
[image_gen]
provider = "gemini_direct"
model    = "gemini-2.5-flash-image-preview"
[plot]
backend = "plotters"
EOF

# Hybrid (Anthropic VLM, mflux image gen)
paperprism keys set anthropic
# edit config: vlm = anthropic, image_gen = mflux
```
