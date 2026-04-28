# Studio: Leptos Hydration

Status: **wasm32 hydrate compiles + SSR serves Leptos-rendered HTML**.
cargo-leptos toolchain integration verified locally.

## Architecture

- `paperprism-studio` is a dual-feature crate.
- `default = ["ssr"]` builds the Axum binary that server-renders Leptos
  components to HTML strings.
- `--no-default-features --features hydrate --target wasm32-unknown-unknown`
  builds the cdylib that takes over the rendered DOM client-side.
- `cargo-leptos` orchestrates both: bin with `ssr`, lib with `hydrate`.

## Components

`src/components.rs` — every Studio page is a `#[component]`:
`Dashboard`, `DiagramForm`, `PlotForm`, `BatchForm`, `PolishForm`,
`ExamplesPage`, `Settings`, `RunsIndex`. Plus `Layout` / `Nav`.

The `Dashboard` includes a counter to prove hydration is wired:
clicking "Increment" should update the value reactively after the wasm
loads.

## SSR pipeline

`src/ui.rs` axum handlers call the same components + render via
`tachys::view::RenderHtml::to_html`. The HTML shell injects the wasm
loader:

```html
<script type="module">
  import init, { hydrate } from '/pkg/paperprism_studio.js';
  init('/pkg/paperprism_studio_bg.wasm').then(() => hydrate());
</script>
```

The bin serves the wasm bundle at `/pkg/paperprism_studio.js` +
`/pkg/paperprism_studio_bg.wasm` (paths configurable via
`LEPTOS_SITE_ROOT` env var).

## Build with cargo-leptos

```sh
cargo install --locked cargo-leptos
rustup target add wasm32-unknown-unknown
cargo leptos build --release --project paperprism-studio
```

Output:
- `target/release/paperprism-studio` — server binary
- `target/site/pkg/paperprism_studio.js` — wasm-bindgen JS shim
- `target/site/pkg/paperprism_studio_bg.wasm` — wasm bundle

Run:

```sh
LEPTOS_SITE_ROOT=target/site target/release/paperprism-studio
```

Open http://127.0.0.1:8721 — counter on Dashboard should be reactive.

## Watch / dev

```sh
cargo leptos watch --project paperprism-studio
```

Auto-reloads on Rust + CSS changes via the reload-port (3001 by default).

## Without cargo-leptos (SSR only)

If the wasm toolchain isn't available, the server still works — it
just won't load the `pkg/` assets, so pages render but stay static.
The 404 for `/pkg/paperprism_studio.js` is silently ignored by the
browser's module loader.

```sh
cargo build --release -p paperprism-studio --features ssr
target/release/paperprism-studio
```

## CI

`.github/workflows/ci.yml` has a `wasm` job that:

1. Adds the `wasm32-unknown-unknown` target.
2. `cargo check --no-default-features --features hydrate
   --target wasm32-unknown-unknown` (fast, catches regressions).
3. Installs cargo-leptos + does a full `cargo leptos build --release`
   (best-effort; flagged `continue-on-error` until the bundle path is
   stable).

## Workspace tokio caveat

To make `paperprism-core` wasm-buildable, it has its own `tokio` dep
with `default-features = false, features = ["sync"]` rather than
inheriting the workspace dep. The workspace dep stays
`default-features = false` with the heavy native features
(`rt-multi-thread`, `process`, `fs`, `io-util`, `time`, `macros`,
`sync`); each consumer crate that needs `net` adds it explicitly.

## Open follow-ups

The hydration scaffolding works. Reactive enrichment is incremental:

- **DiagramForm / PlotForm / BatchForm / PolishForm** — currently
  static `view!` markup. Add `signal()`-backed state + on:submit
  handlers that POST via `web_sys::fetch` and stream `EventSource`
  results into a reactive list.
- **RunsIndex** — fetch `/api/runs` on mount, render with `For`.
- **ExamplesPage** — load `/api/examples/{task}` on button click,
  filterable list with reactive checkboxes.
- **Settings** — bidirectional binding of TOML config fields with
  per-field validation.
- **Server functions** — replace ad-hoc `/api/*` POSTs with
  `#[server]` functions for type-safe RPC.

Each of those is a 30-100 LOC migration — pick them up incrementally.
