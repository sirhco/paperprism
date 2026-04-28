# Testing PaperPrism Locally

Step-by-step guide to verify every surface works on your machine. Assumes
macOS or Linux. Windows-equivalent commands noted where relevant.

Working directory: `/Users/chrisolson/development/github/paperprism` (or
wherever you cloned the repo).

---

## 0. Prerequisites

```sh
# Rust toolchain (stable, ≥1.85)
rustc --version          # should report 1.85+
cargo --version

# Optional but useful
brew install ollama       # local VLM (cross-platform: see ollama.com)
brew install just         # not used; included for context
```

If `rustc` is below 1.85, run:

```sh
rustup update stable
```

---

## 1. Build the workspace

```sh
cargo build --workspace
```

Expected: 13 crates compile in ~10–60s on a warm cache.

**Troubleshooting**

- `error: rust-version 1.85` — toolchain too old. Run `rustup update stable`.
- `failed to download` — network blocked; check proxy / DNS.
- linker errors on Linux — install `build-essential` (`sudo apt install build-essential`).

---

## 2. Run unit + integration tests

```sh
cargo test --workspace
```

Expected: **35 tests passing**, none ignored without setup.

Skip-summary by crate:
- `paperprism-bench` — 1 (keyword retrieval)
- `paperprism-mcp` — 2 (in-process MCP duplex test)
- `paperprism-pdf` — 3 (extraction + excerpt scoring)
- `paperprism-persist` — 2 (paths + atomic writes)
- `paperprism-pipeline` — 7 (3 plateau, 3 e2e, 1 manifest)
- `paperprism-plot` — 6 (chart types)
- `paperprism-providers` — 9 (ollama-stub, anthropic, gemini, openai-compat, retry)
- `paperprism-studio` — 5 (HTTP smoke)

**Run a single test:**

```sh
cargo test -p paperprism-pipeline batch_diagram_manifest_persists_run_dir
```

**Verbose output:**

```sh
cargo test --workspace -- --nocapture
```

---

## 3. Lint + format (matches CI)

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

Both should report no errors.

---

## 4. CLI smoke flows

### 4.1 First-time init

```sh
target/debug/paperprism init
```

Expected: `wrote /Users/<you>/.paperprism/config.toml`. (If it already
exists, prints `config exists: ...`.)

Inspect:

```sh
cat ~/.paperprism/config.toml
```

Default config sets VLM = Ollama, image_gen = Fake, plot backend = plotters.

### 4.2 Single run with Fake providers

Edit config so both providers are `fake`, **or** pass through a manifest.
Easier: run via manifest which overrides config.

```sh
target/debug/paperprism batch examples/manifests/diagram.yaml --max-concurrent 2
```

Expected output:

```
batch done: 2 ok, 0 failed. run dir: /Users/<you>/.paperprism/runs/<ULID>
```

### 4.3 Inspect the run directory

```sh
RUN=$(target/debug/paperprism runs list | head -1)
target/debug/paperprism runs show "$RUN"
ls -R ~/.paperprism/runs/$RUN
```

Expected tree:

```
manifest.json
run.json
events.ndjson
items/
  fig1_attention/
    ctx.json
    iterations/
      0.png
      1.png
  fig2_pipeline/
    ctx.json
    iterations/
      0.png
      1.png
```

Open one PNG to confirm valid image (placeholder 1×1 PNG from FakeImageGen
when using Fake providers; real PNG when using Gemini Direct or mflux).

### 4.4 Plot manifest (uses plotters renderer)

```sh
target/debug/paperprism batch examples/manifests/plot.yaml
```

Note: with Fake VLM the visualizer can't emit a valid PlotSpec, so the plot
items will fail. Expected with Fake providers — confirms error path works.
For real plot rendering, use Ollama or a cloud VLM (see section 6).

### 4.5 Run pruning

```sh
target/debug/paperprism runs prune --older-than 0h --dry-run    # preview only
target/debug/paperprism runs prune --older-than 0h              # actually delete
```

Expected: lists each run dir + sizes, no actual deletion in dry-run mode.

### 4.6 Bench dataset (network required)

```sh
target/debug/paperprism bench fetch       # ~1MB of JSON from HuggingFace
target/debug/paperprism bench status
```

Expected:

```
diagram: 200 items
plot:    100 items
```

(Counts may vary as the dataset evolves.)

### 4.7 Keyring round-trip (no actual API call)

```sh
target/debug/paperprism keys list                # all show "—"
target/debug/paperprism keys set openai          # prompts for key, hidden input
target/debug/paperprism keys list                # openai now shows "set"
target/debug/paperprism keys unset openai
```

macOS pops a Keychain prompt the first time — allow it.

---

## 5. Studio web UI

Launch:

```sh
target/debug/paperprism-studio --port 8721
```

Open `http://127.0.0.1:8721/` in a browser.

**Pages to check:**

- `/` — Dashboard, lists recent runs (cards link to detail).
- `/diagram` — Form: caption + method text + exp_mode dropdown. Click "Run".
  An EventSource console below streams `pipeline` events as the agents fire.
- `/plot` — Plot form, similar.
- `/batch` — Drag a manifest YAML/JSON file onto the dropzone or paste.
  Click "Run batch". Per-item events stream below.
- `/runs` — Card grid, one per run. Click a card.
- `/runs/<id>` — Iteration thumbnails as inline `<img>` (lazy-loaded), 5-dim
  score chips when present, "Continue with feedback" form per item.
- `/settings` — Edit config.toml in-place. "Save" calls `POST /api/config`.

**API smoke (curl):**

```sh
# list runs
curl -s http://127.0.0.1:8721/api/runs | jq .

# start a diagram run
curl -s -X POST http://127.0.0.1:8721/api/run \
  -H 'content-type: application/json' \
  -d '{"task":"diagram","caption":"transformer attention","exp_mode":"dev_planner","max_critic_rounds":0}'

# stream events (replace <RUN_ID>)
curl -N http://127.0.0.1:8721/api/runs/<RUN_ID>/events

# fetch an iteration image
curl -o out.png http://127.0.0.1:8721/api/iteration/<RUN_ID>/single/0
```

**Stop:** Ctrl-C in the terminal.

---

## 6. Real provider end-to-end (Ollama)

```sh
# 1. Install + start ollama
brew install ollama
ollama serve &              # leave running

# 2. Pull a small vision model
ollama pull qwen2.5-vl:3b   # ~3GB. Use 7b for better quality if you have RAM.

# 3. Verify Ollama is reachable
curl -s http://localhost:11434/api/tags | jq '.models[].name'

# 4. Configure paperprism to use it
cat > ~/.paperprism/config.toml <<'EOF'
[defaults]
task = "diagram"
exp_mode = "dev_full"
max_critic_rounds = 1

[vlm]
provider = "ollama"
model = "qwen2.5-vl:3b"

[image_gen]
provider = "fake"           # leave as fake unless you have Gemini/mflux
model = "fake"

[providers.ollama]
base_url = "http://localhost:11434"

[plot]
backend = "plotters"
EOF

# 5. Run a real pipeline
target/debug/paperprism run \
  --caption "Multi-head attention with relative position bias" \
  --task diagram \
  --exp-mode dev_planner_stylist
```

Expected: real LLM output in `~/.paperprism/runs/<id>/events.ndjson`. The
diagram image is the FakeImageGen placeholder PNG until you also wire a
real image-gen provider.

### 6.1 Real plot rendering (Ollama VLM + plotters)

```sh
# config above already has plot backend = "plotters"
target/debug/paperprism run \
  --caption "grouped bar chart of accuracy across 3 datasets" \
  --task plot \
  --exp-mode dev_planner_stylist
```

Inspect `~/.paperprism/runs/<id>/items/single/iterations/0.png`. If the VLM
emitted valid PlotSpec JSON, you'll see a chart. If not, the iteration is
marked `succeeded: false` in `ctx.json` and the visualizer log line shows
the parse error — this is a known prompt-tuning gap.

### 6.2 Live integration test

```sh
RUN_LIVE_TESTS=1 PP_LIVE_VLM_MODEL=qwen2.5-vl:3b \
  cargo test -p paperprism-providers --test live_ollama -- --nocapture
```

Expected: prints `ollama said: <one word>`.

---

## 7. Real cloud providers

### 7.1 Gemini Direct (free tier available)

```sh
# Get a key at https://aistudio.google.com/apikey
target/debug/paperprism keys set google
# paste key when prompted

# Edit config to use Gemini for both VLM + image gen
# (the same key works for both)
sed -i.bak '/^\[vlm\]/,/^$/c\
[vlm]\
provider = "gemini_direct"\
model = "gemini-2.5-flash"\
' ~/.paperprism/config.toml
sed -i.bak '/^\[image_gen\]/,/^$/c\
[image_gen]\
provider = "gemini_direct"\
model = "gemini-2.5-flash-image-preview"\
' ~/.paperprism/config.toml

target/debug/paperprism run --caption "transformer attention" --task diagram
```

### 7.2 OpenAI / Anthropic

Same flow:

```sh
target/debug/paperprism keys set openai       # or `anthropic`
# edit config: provider = "openai", model = "gpt-4o" (etc.)
```

---

## 8. MCP server with Claude Code

### 8.1 Smoke the binary directly over stdio

```sh
(printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'; \
  sleep 1) | target/debug/paperprism-mcp 2>/dev/null | head -3
```

Expected: 2 JSON-RPC responses. Second one lists 6 tools with full schemas.

### 8.2 Wire into Claude Code

Edit your Claude Code MCP config (location varies by client):

```json
{
  "mcpServers": {
    "paperprism": {
      "command": "/Users/chrisolson/development/github/paperprism/target/release/paperprism-mcp"
    }
  }
}
```

Build the release binary first:

```sh
cargo build --release -p paperprism-mcp
```

Restart Claude Code. In a chat, ask:

> "Use the paperprism `generate_diagram` tool to draw multi-head attention."

Claude Code should call the tool and return an `image_path` from
`~/.paperprism/runs/<id>/`.

### 8.3 Skill markdown files

The 3 skills live in `skills/`. Drop them into your skills directory (path
depends on your client) so `/generate-diagram`, `/generate-plot`, and
`/evaluate-diagram` are surfaced.

---

## 9. Release build verification

```sh
scripts/build-release.sh
```

Expected:

```
==> done: dist/paperprism-aarch64-apple-darwin.tar.gz
```

Plus a `.sha256` sidecar. Untar and verify all 3 binaries run:

```sh
tar -tzf dist/paperprism-aarch64-apple-darwin.tar.gz
mkdir -p /tmp/pp-test && tar -xzf dist/paperprism-aarch64-apple-darwin.tar.gz -C /tmp/pp-test
/tmp/pp-test/paperprism-aarch64-apple-darwin/paperprism --version
/tmp/pp-test/paperprism-aarch64-apple-darwin/paperprism-studio --help
```

### 9.1 macOS codesign check

```sh
codesign --verify --verbose /tmp/pp-test/paperprism-aarch64-apple-darwin/paperprism
```

Expected: `valid on disk`, `satisfies its Designated Requirement`.

---

## 10. Performance benchmarks

```sh
cargo bench -p paperprism-pipeline
```

Expected: criterion runs single-item + batch-of-8 benches. Numbers will
look like:

```
pipeline/dev_planner/single                ~700µs
pipeline/dev_planner/batch_8_concurrent_4  ~3ms
```

Compared to PaperBanana Python on the same input, you should see
~10–100× wall-time speedup with Fake providers (real-LLM time dominates
when you swap them in).

---

## 11. cargo-deny check (license + advisories)

```sh
cargo install cargo-deny --locked
cargo deny check --all-features
```

Expected: passes for advisories, licenses, bans, sources.

---

## 12. Common issues

| Symptom | Cause | Fix |
|---|---|---|
| `cargo build` fails on linker | Linux missing build-essential | `sudo apt install build-essential` |
| `keys list` hangs on Linux | Secret Service daemon not running | `sudo apt install libsecret-1-0 gnome-keyring` |
| Ollama 404 | model not pulled | `ollama pull qwen2.5-vl:3b` |
| Studio "address in use" | Port 8721 busy | `paperprism-studio --port 9000` |
| Empty PlotSpec error | VLM didn't emit JSON | Use larger model (qwen2.5-vl:7b) or cloud VLM |
| codesign fails on macOS | Gatekeeper quarantine | `xattr -cr <binary>` then re-sign |
| MCP tool returns image_path that's null | Pipeline succeeded but image-gen failed | Check `events.ndjson` for visualizer error |

---

## 13. Full end-to-end checklist

Tick these to confirm the whole stack works:

- [ ] `cargo test --workspace` — 35 passing
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` — clean
- [ ] `cargo fmt --check` — clean
- [ ] `paperprism init` writes config
- [ ] `paperprism batch examples/manifests/diagram.yaml` produces run dir with iterations/0.png
- [ ] `paperprism runs list` lists the run
- [ ] `paperprism-studio` serves dashboard at 127.0.0.1:8721
- [ ] Studio `/diagram` form runs and streams SSE events
- [ ] `paperprism-mcp` over stdio replies to `tools/list` with 6 tools
- [ ] `scripts/build-release.sh` produces a valid tarball
- [ ] `cargo bench -p paperprism-pipeline` completes
- [ ] (Optional) Ollama integration: real VLM call returns text
- [ ] (Optional) Gemini integration: real image-gen returns PNG bytes

When all green, you're ready to tag `v0.1.0`.
