//! SSR axum handlers — render Leptos components to HTML strings.
//!
//! Hydration entry point is in `lib.rs::hydrate`. Each `<App/>` page is
//! shipped server-rendered first, then taken over client-side.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use leptos::prelude::*;
use paperprism_persist::default_root;

use crate::app_state::AppState;
use crate::components;

const STYLE: &str = r#"
:root { --bg:#0c0d10; --card:#15171c; --fg:#e6e7ea; --mute:#7d8590; --accent:#3b82f6; --ok:#10b981; --warn:#f59e0b; --err:#ef4444; }
* { box-sizing:border-box; }
body { margin:0; font:14px/1.5 -apple-system, "Inter", sans-serif; background:var(--bg); color:var(--fg); }
nav { display:flex; gap:4px; padding:14px 24px; border-bottom:1px solid #23262d; background:#0f1115; }
nav a { color:var(--fg); text-decoration:none; padding:8px 14px; border-radius:6px; }
nav a:hover { background:#1c1f26; }
nav .brand { font-weight:600; margin-right:auto; color:var(--accent); }
main { max-width:1100px; margin:0 auto; padding:32px 24px; }
h1 { margin:0 0 24px; font-weight:600; font-size:22px; }
h2 { font-size:16px; margin:24px 0 12px; color:var(--mute); text-transform:uppercase; letter-spacing:0.05em; }
.card { background:var(--card); border:1px solid #23262d; border-radius:8px; padding:18px; margin-bottom:14px; }
.row { display:flex; gap:14px; align-items:center; }
.row > * { flex:1; }
form { display:flex; flex-direction:column; gap:12px; }
label { display:block; color:var(--mute); font-size:12px; margin-bottom:4px; }
input, textarea, select, button { font:inherit; background:#0c0d10; border:1px solid #2c3038; border-radius:6px; padding:8px 12px; color:var(--fg); }
textarea { min-height:120px; resize:vertical; }
button { background:var(--accent); border:none; color:white; font-weight:600; cursor:pointer; }
button:hover { filter:brightness(1.1); }
.muted { color:var(--mute); }
.tag { display:inline-block; padding:2px 8px; background:#1c1f26; border-radius:4px; font-size:12px; }
.run-list { display:grid; grid-template-columns:repeat(auto-fill, minmax(240px, 1fr)); gap:12px; }
.run-card { background:var(--card); border:1px solid #23262d; border-radius:8px; padding:14px; }
.run-card a { color:var(--fg); text-decoration:none; display:block; }
.run-card .id { font-family:ui-monospace, monospace; font-size:12px; color:var(--accent); }
#events { font-family:ui-monospace, monospace; font-size:12px; max-height:400px; overflow-y:auto; padding:12px; background:#0c0d10; border-radius:6px; border:1px solid #23262d; }
#events .ev { padding:2px 0; border-bottom:1px solid #1c1f26; }
.iters { display:grid; grid-template-columns:repeat(auto-fill, minmax(300px, 1fr)); gap:12px; margin:14px 0; }
.iter { margin:0; }
.iter img { width:100%; border-radius:6px; border:1px solid #2c3038; background:#fff; }
.iter figcaption { color:var(--mute); font-size:12px; margin-top:4px; }
.scores { display:flex; gap:8px; margin:8px 0 12px; flex-wrap:wrap; }
.score { background:#1c1f26; border-radius:5px; padding:4px 10px; font-size:12px; }
.score-k { color:var(--mute); margin-right:6px; }
.score-v { font-weight:600; color:var(--accent); }
.dropzone { border:2px dashed #2c3038; border-radius:8px; padding:24px; text-align:center; color:var(--mute); }
.dropzone.over { border-color:var(--accent); color:var(--fg); }
"#;

fn shell(content_html: String) -> String {
    format!(
        r#"<!doctype html>
<html><head><meta charset="utf-8"><title>PaperPrism Studio</title>
<style>{STYLE}</style>
<link rel="modulepreload" href="/pkg/paperprism_studio.js"/>
</head><body id="root">{content_html}
<script type="module">
import init, {{ hydrate }} from '/pkg/paperprism_studio.js';
init('/pkg/paperprism_studio_bg.wasm').then(() => hydrate());
</script>
</body></html>"#
    )
}

fn render<F, V>(f: F) -> Html<String>
where
    F: FnOnce() -> V + 'static,
    V: IntoView + 'static,
{
    let owner = leptos::reactive::owner::Owner::new();
    let body = owner.with(|| f().to_html());
    Html(shell(body))
}

pub async fn dashboard(State(_state): State<AppState>) -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::Dashboard/>
            </components::Layout>
        }
    })
}

pub async fn diagram_form() -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::DiagramForm/>
            </components::Layout>
        }
    })
}

pub async fn plot_form() -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::PlotForm/>
            </components::Layout>
        }
    })
}

pub async fn batch_form() -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::BatchForm/>
            </components::Layout>
        }
    })
}

pub async fn examples_page() -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::ExamplesPage/>
            </components::Layout>
        }
    })
}

pub async fn polish_form() -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::PolishForm/>
            </components::Layout>
        }
    })
}

pub async fn settings() -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::Settings/>
            </components::Layout>
        }
    })
}

pub async fn runs_index_page() -> Html<String> {
    render(|| {
        view! {
            <components::Layout>
                <components::RunsIndex/>
            </components::Layout>
        }
    })
}

pub async fn run_detail(Path(run_id): Path<String>) -> Result<Response, StatusCode> {
    let root = default_root();
    if !root.join("runs").join(&run_id).exists() {
        return Err(StatusCode::NOT_FOUND);
    }
    let _ = run_id;
    let html = render(|| {
        view! {
            <components::Layout>
                <h1>"Run detail"</h1>
                <p class="muted">"Hydrating client-side…"</p>
            </components::Layout>
        }
    });
    Ok(html.into_response())
}
