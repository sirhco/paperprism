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
:root {
  color-scheme: dark;
  --bg: #0e0d10;
  --bg-2: #131216;
  --panel: #18171c;
  --panel-2: #1d1c22;
  --line: #26242c;
  --line-strong: #34323b;
  --fg: #ece9e3;
  --fg-2: #c5c1ba;
  --mute: #807a72;
  --accent: #c8a3ff;
  --accent-ink: #1a1626;
  --accent-2: #e8b86a;
  --ok: #84cc8c;
  --warn: #e8b86a;
  --err: #ef7d6e;
  --radius: 10px;
  --radius-sm: 6px;
  --radius-lg: 14px;
  --shadow-sm: 0 1px 0 rgba(255,255,255,0.03) inset, 0 1px 2px rgba(0,0,0,0.3);
  --shadow-md: 0 1px 0 rgba(255,255,255,0.04) inset, 0 6px 24px -8px rgba(20,15,30,0.6);
  --ease: cubic-bezier(0.2, 0.8, 0.2, 1);
}
* { box-sizing: border-box; }
html, body { background: var(--bg); }
body {
  margin: 0;
  font-family: "Geist", "Inter", -apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif;
  font-feature-settings: "ss01", "cv11";
  font-size: 14px;
  line-height: 1.55;
  color: var(--fg);
  background:
    radial-gradient(1200px 600px at 82% -10%, rgba(200,163,255,0.07), transparent 60%),
    radial-gradient(900px 500px at -10% 110%, rgba(232,184,106,0.04), transparent 60%),
    var(--bg);
  background-attachment: fixed;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}
body::before {
  content: "";
  position: fixed; inset: 0;
  pointer-events: none; z-index: 100;
  opacity: 0.035;
  background-image: url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='160' height='160'><filter id='n'><feTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='2' stitchTiles='stitch'/><feColorMatrix values='0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0.7 0'/></filter><rect width='100%' height='100%' filter='url(%23n)'/></svg>");
}
a { color: var(--fg); text-decoration: none; transition: color 180ms var(--ease); }
a:hover { color: var(--accent); }
a:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; border-radius: 4px; }
.skip { position: absolute; left: -10000px; top: 0; }
.skip:focus {
  position: fixed; top: 12px; left: 12px; z-index: 1000;
  background: var(--accent); color: var(--accent-ink);
  padding: 8px 14px; border-radius: var(--radius-sm); font-weight: 600;
}
nav {
  display: flex; gap: 2px; align-items: center;
  padding: 16px 32px;
  border-bottom: 1px solid var(--line);
  background: linear-gradient(180deg, rgba(255,255,255,0.02), transparent);
  backdrop-filter: saturate(140%) blur(8px);
  -webkit-backdrop-filter: saturate(140%) blur(8px);
  position: sticky; top: 0; z-index: 10;
}
nav .brand {
  font-weight: 600; font-size: 15px;
  letter-spacing: -0.018em;
  margin-right: 24px;
  display: inline-flex; align-items: center; gap: 9px;
  color: var(--fg);
}
nav .brand:hover { color: var(--fg); }
nav .brand .logo {
  width: 18px; height: 18px;
  border-radius: 5px;
  background: conic-gradient(from 200deg at 50% 50%, #e8b86a, #c8a3ff, #84cc8c, #6cb8ff, #e8b86a);
  box-shadow:
    0 0 0 1px rgba(255,255,255,0.06),
    0 4px 14px -4px rgba(200,163,255,0.55);
}
nav a:not(.brand) {
  color: var(--fg-2);
  padding: 6px 12px;
  border-radius: 999px;
  font-size: 13.5px;
  transition: background 180ms var(--ease), color 180ms var(--ease);
}
nav a:not(.brand):hover { background: var(--panel); color: var(--fg); }
nav a.active { background: rgba(200,163,255,0.12); color: var(--accent); }
main { max-width: 1180px; margin: 0 auto; padding: 56px 32px 80px; }
h1 {
  margin: 0 0 8px;
  font-weight: 600;
  font-size: clamp(28px, 3.4vw, 38px);
  letter-spacing: -0.025em;
  line-height: 1.08;
  text-wrap: balance;
}
.lede {
  color: var(--mute);
  font-size: 15px;
  max-width: 62ch;
  margin: 0 0 36px;
  text-wrap: pretty;
}
h2 {
  font-size: 11px; font-weight: 600;
  margin: 36px 0 14px;
  color: var(--mute);
  text-transform: uppercase;
  letter-spacing: 0.14em;
}
h3 { font-size: 16px; font-weight: 600; margin: 0 0 6px; letter-spacing: -0.01em; }
p { margin: 0 0 12px; }
.muted { color: var(--mute); }
.card {
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  padding: 22px 24px;
  margin-bottom: 16px;
  box-shadow: var(--shadow-sm);
  position: relative;
  transition: border-color 180ms var(--ease);
}
.card::before {
  content: "";
  position: absolute; inset: 0;
  border-radius: inherit;
  pointer-events: none;
  background: linear-gradient(180deg, rgba(255,255,255,0.025), transparent 28%);
}
.row { display: flex; gap: 16px; align-items: flex-end; flex-wrap: wrap; }
.row > * { flex: 1; min-width: 200px; }
form { display: flex; flex-direction: column; gap: 14px; }
label {
  display: block;
  color: var(--fg-2);
  font-size: 12px;
  margin-bottom: 6px;
}
input, textarea, select {
  width: 100%; font: inherit;
  background: var(--bg-2);
  border: 1px solid var(--line);
  border-radius: var(--radius-sm);
  padding: 10px 12px;
  color: var(--fg);
  transition: border-color 180ms var(--ease), background 180ms var(--ease), box-shadow 180ms var(--ease);
}
input::placeholder, textarea::placeholder { color: var(--mute); }
input:hover, textarea:hover, select:hover { border-color: var(--line-strong); }
input:focus-visible, textarea:focus-visible, select:focus-visible {
  outline: none;
  border-color: var(--accent);
  background: var(--bg);
  box-shadow: 0 0 0 3px rgba(200,163,255,0.18);
}
textarea {
  min-height: 130px; resize: vertical; line-height: 1.55;
  font-family: "Geist Mono", ui-monospace, "JetBrains Mono", "SF Mono", Menlo, monospace;
  font-size: 13px;
}
button, .btn {
  font: inherit; font-weight: 550; letter-spacing: -0.005em;
  background: var(--accent); border: 1px solid transparent;
  border-radius: var(--radius-sm);
  padding: 9px 16px;
  color: var(--accent-ink);
  cursor: pointer;
  align-self: flex-start;
  transition: transform 120ms var(--ease), background 180ms var(--ease), border-color 180ms var(--ease), box-shadow 180ms var(--ease);
  box-shadow: 0 1px 0 rgba(255,255,255,0.18) inset, 0 4px 14px -6px rgba(200,163,255,0.5);
}
button:hover, .btn:hover { background: #d8b8ff; }
button:active, .btn:active { transform: translateY(1px) scale(0.99); }
button:focus-visible, .btn:focus-visible {
  outline: none;
  box-shadow: 0 0 0 3px rgba(200,163,255,0.35), 0 1px 0 rgba(255,255,255,0.18) inset;
}
button.ghost, .btn.ghost {
  background: transparent;
  color: var(--fg);
  border-color: var(--line-strong);
  box-shadow: none;
}
button.ghost:hover { background: var(--panel-2); border-color: var(--accent); color: var(--fg); }
button[disabled] { opacity: 0.5; cursor: not-allowed; transform: none; }
.tag {
  display: inline-block; padding: 2px 9px;
  background: var(--panel-2);
  border: 1px solid var(--line);
  border-radius: 4px;
  font-size: 11.5px;
  font-family: "Geist Mono", ui-monospace, monospace;
  letter-spacing: 0.02em;
  color: var(--fg-2);
}
.run-list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: 14px;
}
.run-card {
  background: var(--panel);
  border: 1px solid var(--line);
  border-radius: var(--radius);
  padding: 16px;
  transition: border-color 180ms var(--ease), transform 180ms var(--ease);
  display: flex; flex-direction: column; gap: 6px;
}
.run-card:hover { border-color: var(--line-strong); transform: translateY(-1px); }
.run-card a { display: block; color: var(--fg); }
.run-card .id {
  font-family: "Geist Mono", ui-monospace, monospace;
  font-size: 12px; color: var(--accent);
  font-variant-numeric: tabular-nums;
  letter-spacing: 0.01em;
}
#events {
  font-family: "Geist Mono", ui-monospace, monospace;
  font-size: 12.5px;
  max-height: 420px; overflow-y: auto;
  padding: 14px 16px;
  background: var(--bg-2);
  border-radius: var(--radius-sm);
  border: 1px solid var(--line);
  font-variant-numeric: tabular-nums;
}
#events .ev { padding: 3px 0; border-bottom: 1px solid var(--line); }
#events .ev:last-child { border-bottom: none; }
.iters {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 14px; margin: 18px 0;
}
.iter { margin: 0; }
.iter img {
  width: 100%; display: block;
  border-radius: var(--radius-sm);
  border: 1px solid var(--line);
  background: #fff;
}
.iter figcaption {
  color: var(--mute); font-size: 12px; margin-top: 6px;
  font-variant-numeric: tabular-nums;
}
.scores { display: flex; gap: 8px; margin: 10px 0 14px; flex-wrap: wrap; }
.score {
  background: var(--panel-2);
  border: 1px solid var(--line);
  border-radius: 5px;
  padding: 4px 10px;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}
.score-k { color: var(--mute); margin-right: 6px; }
.score-v { font-weight: 600; color: var(--accent); }
.dropzone {
  border: 1.5px dashed var(--line-strong);
  border-radius: var(--radius);
  padding: 36px 24px;
  text-align: center;
  color: var(--mute);
  background: var(--bg-2);
  transition: border-color 180ms var(--ease), background 180ms var(--ease), color 180ms var(--ease);
}
.dropzone.over, .dropzone:hover {
  border-color: var(--accent);
  color: var(--fg);
  background: rgba(200,163,255,0.04);
}
.quicklinks {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 12px;
  list-style: none; padding: 0; margin: 0;
}
.quicklinks a {
  display: flex; flex-direction: column; gap: 4px;
  padding: 18px 20px;
  border: 1px solid var(--line);
  border-radius: var(--radius-sm);
  background: var(--panel-2);
  color: var(--fg);
  transition: border-color 180ms var(--ease), background 180ms var(--ease), transform 180ms var(--ease);
}
.quicklinks a:hover {
  border-color: var(--accent);
  background: var(--panel);
  transform: translateY(-1px);
  color: var(--fg);
}
.quicklinks .ql-title { font-weight: 550; letter-spacing: -0.01em; display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.quicklinks .ql-arrow { color: var(--accent); font-family: "Geist Mono", monospace; font-size: 14px; }
.quicklinks .ql-desc { color: var(--mute); font-size: 12.5px; line-height: 1.5; }
.skel {
  height: 14px; width: 60%; border-radius: 4px;
  background: linear-gradient(90deg, var(--panel) 25%, var(--panel-2) 50%, var(--panel) 75%);
  background-size: 200% 100%;
  animation: shimmer 1.4s linear infinite;
}
.skel + .skel { margin-top: 10px; width: 40%; }
@keyframes shimmer { 0% { background-position: 200% 0; } 100% { background-position: -200% 0; } }
footer {
  max-width: 1180px;
  margin: 64px auto 28px;
  padding: 22px 32px 0;
  border-top: 1px solid var(--line);
  display: flex; gap: 18px; flex-wrap: wrap;
  color: var(--mute); font-size: 12.5px;
}
footer a { color: var(--mute); }
footer a:hover { color: var(--fg); }
footer .spacer { flex: 1; }
::-webkit-scrollbar { width: 10px; height: 10px; }
::-webkit-scrollbar-track { background: transparent; }
::-webkit-scrollbar-thumb { background: var(--line); border-radius: 6px; border: 2px solid var(--bg); }
::-webkit-scrollbar-thumb:hover { background: var(--line-strong); }
.hidden { display: none !important; }
.badge-ok, .badge-missing {
  display: inline-block; padding: 2px 9px; border-radius: 999px;
  font-size: 11px; font-family: "Geist Mono", ui-monospace, monospace;
  letter-spacing: 0.04em; vertical-align: middle;
}
.badge-ok { background: rgba(132,204,140,0.12); color: var(--ok); border: 1px solid rgba(132,204,140,0.25); }
.badge-missing { background: rgba(239,125,110,0.10); color: var(--err); border: 1px solid rgba(239,125,110,0.25); }
.status-ok, .status-err {
  padding: 10px 14px; border-radius: var(--radius-sm);
  margin-bottom: 16px; font-size: 13px;
}
.status-ok { background: rgba(132,204,140,0.08); border: 1px solid rgba(132,204,140,0.25); color: var(--ok); }
.status-err { background: rgba(239,125,110,0.08); border: 1px solid rgba(239,125,110,0.25); color: var(--err); }
.endpoint-block {
  padding: 14px 16px; border: 1px solid var(--line);
  border-radius: var(--radius-sm); margin-top: 10px; background: var(--bg-2);
}
.endpoint-block + .endpoint-block { margin-top: 10px; }
.endpoint-block h3 { margin-bottom: 10px; }
.key-row {
  display: grid; grid-template-columns: minmax(180px, 1fr) minmax(220px, 2fr) auto auto;
  gap: 10px; align-items: center;
  padding: 10px 0; border-bottom: 1px solid var(--line);
}
.key-row:last-child { border-bottom: none; }
.key-row input { font-family: "Geist Mono", ui-monospace, monospace; }
.callout {
  display: block;
  padding: 14px 18px 14px 16px;
  margin: 0 0 18px;
  border: 1px solid var(--line);
  border-left: 3px solid var(--accent);
  background: linear-gradient(180deg, rgba(200,163,255,0.04), transparent 80%);
  border-radius: var(--radius-sm);
}
.callout strong { color: var(--fg); letter-spacing: -0.01em; }
.callout .step-list {
  margin: 8px 0 0;
  padding: 0;
  list-style: none;
  counter-reset: step;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.callout .step-list li {
  position: relative;
  padding-left: 28px;
  color: var(--fg-2);
  font-size: 13.5px;
  line-height: 1.5;
}
.callout .step-list li::before {
  counter-increment: step;
  content: counter(step);
  position: absolute;
  left: 0;
  top: 1px;
  width: 18px; height: 18px;
  border-radius: 50%;
  background: rgba(200,163,255,0.14);
  color: var(--accent);
  font-size: 11px;
  font-weight: 600;
  font-family: "Geist Mono", ui-monospace, monospace;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}
.field-help {
  display: block;
  margin: 4px 0 8px;
  color: var(--mute);
  font-size: 12px;
  line-height: 1.5;
}
.kbd {
  display: inline-block;
  padding: 1px 6px;
  font-family: "Geist Mono", ui-monospace, monospace;
  font-size: 11.5px;
  background: var(--panel-2);
  border: 1px solid var(--line);
  border-radius: 4px;
  color: var(--fg);
}
.example-btn { margin-left: 10px; }
.glossary {
  display: grid;
  grid-template-columns: minmax(160px, max-content) 1fr;
  gap: 8px 18px;
  margin: 0;
  font-size: 13px;
}
.glossary dt {
  color: var(--accent);
  font-family: "Geist Mono", ui-monospace, monospace;
  font-size: 12px;
  align-self: start;
  padding-top: 1px;
}
.glossary dd {
  margin: 0;
  color: var(--fg-2);
  line-height: 1.55;
}
.workflow-diagram {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  margin: 14px 0;
  font-family: "Geist Mono", ui-monospace, monospace;
  font-size: 12px;
}
.workflow-diagram .node {
  padding: 8px 14px;
  border: 1px solid var(--line);
  background: var(--panel-2);
  border-radius: var(--radius-sm);
  color: var(--fg);
}
.workflow-diagram .arrow { color: var(--mute); }
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { transition: none !important; animation: none !important; }
}
"#;

fn shell(content_html: String) -> String {
    format!(
        r#"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="description" content="PaperPrism Studio — agentic diagram + plot generation for ML papers.">
<meta name="color-scheme" content="dark">
<title>PaperPrism Studio</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500&display=swap">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0' x2='1' y1='0' y2='1'%3E%3Cstop offset='0' stop-color='%23e8b86a'/%3E%3Cstop offset='0.5' stop-color='%23c8a3ff'/%3E%3Cstop offset='1' stop-color='%2384cc8c'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='32' height='32' rx='7' fill='%230e0d10'/%3E%3Crect x='6' y='6' width='20' height='20' rx='5' fill='url(%23g)'/%3E%3C/svg%3E">
<style>{STYLE}</style>
<link rel="modulepreload" href="/pkg/paperprism_studio.js"/>
</head><body id="root">{content_html}
<script type="module">
import init, {{ hydrate }} from '/pkg/paperprism_studio.js';
init({{ module_or_path: '/pkg/paperprism_studio.wasm' }}).then(() => hydrate());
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
