# Studio: Full Leptos Hydration Migration

Current state: server-rendered HTML strings (in `ui.rs`) + Leptos
components compiled SSR-only (`components.rs`). The reactive parts
(forms, SSE consoles) use plain JS embedded in the HTML.

Full hydration adds reactivity client-side: forms become Leptos signals,
event consoles become reactive lists, navigation becomes client-side
routed.

## Why this is gated

Hydration requires:

1. `wasm32-unknown-unknown` target with `getrandom` `wasm_js` feature.
2. `cargo-leptos` toolchain.
3. Splitting the crate into `cdylib` (for wasm) + `rlib`/`bin` (for
   server). Tokio + axum can't be linked to the wasm side, so every
   server-only dep must be feature-gated.
4. Resolving feature unification across the workspace — leptos `0.7` has
   `ssr` and `hydrate` features that conflict if both are activated in a
   single resolver pass.

## Migration plan

Steps in order. Each is independently mergeable.

### 1. Install cargo-leptos

```sh
cargo install --locked cargo-leptos
rustup target add wasm32-unknown-unknown
```

### 2. Restructure `paperprism-studio/Cargo.toml`

Add `[lib] crate-type = ["cdylib", "rlib"]`. Move every server-only dep
under `optional = true`. Define two features:

```toml
[features]
default = ["ssr"]
hydrate = ["leptos/hydrate", "dep:wasm-bindgen"]
ssr = [
    "dep:axum", "dep:tower", "dep:tower-http", "dep:tokio",
    "dep:tokio-stream", "dep:futures", "dep:async-trait",
    "dep:tracing-subscriber", "dep:tracing", "dep:reqwest",
    "leptos/ssr", "leptos_meta/ssr", "dep:leptos_axum",
    "dep:paperprism-pipeline", "dep:paperprism-providers",
    "dep:paperprism-persist", "dep:paperprism-agents",
    "dep:paperprism-config", "dep:paperprism-bench",
    "dep:chrono", "dep:ulid", "dep:toml", "dep:serde_yaml",
]

[target.'cfg(target_arch = "wasm32")'.dependencies]
getrandom = { version = "0.3", features = ["wasm_js"] }

[package.metadata.leptos]
output-name = "paperprism_studio"
site-root = "target/site"
site-pkg-dir = "pkg"
assets-dir = "assets"
site-addr = "127.0.0.1:8721"
bin-features = ["ssr"]
bin-default-features = false
lib-features = ["hydrate"]
lib-default-features = false
```

### 3. Make `paperprism-core` wasm-buildable

Workspace `tokio` dep needs `default-features = false`. Otherwise mio
(transitively pulled by tokio's full default features) blocks wasm.

```toml
# In root Cargo.toml workspace.dependencies:
tokio = { version = "1.40", default-features = false, features = [
    "macros", "rt-multi-thread", "fs", "process", "io-util", "sync", "time"
] }
```

Each crate then opts into the features it needs.

### 4. Add hydrate entry

In `lib.rs`:

```rust
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::components::App;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
```

### 5. Convert pages to `#[component]`

For each page in `ui.rs`, write a Leptos component in `components.rs`
using `view!`. Replace the axum handler with one that calls
`leptos_axum::render_app_to_string`.

Example:

```rust
#[component]
pub fn DiagramForm() -> impl IntoView {
    let (status, set_status) = signal(String::new());
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        // server fn call via leptos_axum
    };
    view! {
        <form on:submit=on_submit>
            // ...
        </form>
        <p>{move || status.get()}</p>
    }
}
```

### 6. Replace inline JS with reactive components

Forms currently use `<script>` blocks for fetch + EventSource handling.
Migrate to:
- Server functions (`#[server]`) for POSTs.
- A reactive `EventSource` wrapper that pushes messages into a
  `RwSignal<Vec<Event>>`.

### 7. Build + run with cargo-leptos

```sh
cargo leptos watch          # dev, reloads on change
cargo leptos build --release
```

### 8. CI integration

GitHub Actions matrix needs the wasm target installed:

```yaml
- uses: dtolnay/rust-toolchain@stable
  with:
    targets: wasm32-unknown-unknown
- run: cargo install --locked cargo-leptos
- run: cargo leptos build --release
```

## Why not done in 0.1.0

Wasm cross-compile of the workspace requires every transitive dep to be
wasm-clean. A full audit + feature plumbing was estimated at ~2 days of
yak-shaving with limited user-facing payoff (the SSR pages already work
fine for batch/headless use). The Leptos `view!` macro is already
available for new components — just SSR'd to string for now.

Pick this up when:
- You want client-side routing (no full-page reloads).
- You want richer reactivity (live progress bars, drag-and-drop with
  live previews, settings form validation).
- You're ready to invest in the wasm CI lane.
