//! Server-rendered HTML pages.
//!
//! Pages are concatenated `String`s wrapped in a shared layout. JS for SSE
//! lives inline. Full Leptos hydration is deferred to M3.5; the routing here
//! is structured so swapping in Leptos components later is mechanical.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use paperprism_persist::default_root;

use crate::app_state::AppState;
use crate::runs_index;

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
.ok { color:var(--ok); }
.warn { color:var(--warn); }
.err { color:var(--err); }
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

fn layout(title: &str, body: &str) -> String {
    format!(
        r#"<!doctype html>
<html><head><meta charset="utf-8"><title>{title} · PaperPrism Studio</title>
<style>{STYLE}</style></head>
<body>
<nav>
  <span class="brand">PaperPrism</span>
  <a href="/">Dashboard</a>
  <a href="/diagram">Diagram</a>
  <a href="/plot">Plot</a>
  <a href="/batch">Batch</a>
  <a href="/runs">Runs</a>
  <a href="/polish">Polish</a>
  <a href="/examples">Examples</a>
  <a href="/settings">Settings</a>
</nav>
<main>{body}</main>
</body></html>"#
    )
}

pub async fn dashboard(State(_state): State<AppState>) -> Html<String> {
    let runs = runs_index::list_runs(&default_root());
    let recent: String = runs
        .iter()
        .take(6)
        .map(|r| {
            format!(
                r#"<div class="run-card"><a href="/runs/{id}"><div class="id">{id}</div>
                <div class="muted">{mode} · {n} item(s)</div></a></div>"#,
                id = r.run_id,
                mode = r.exp_mode.as_deref().unwrap_or("?"),
                n = r.item_count
            )
        })
        .collect();
    let recent_block = if runs.is_empty() {
        r#"<div class="muted">No runs yet — try generating a diagram.</div>"#.to_string()
    } else {
        format!(r#"<div class="run-list">{recent}</div>"#)
    };
    let body = format!(
        r#"<h1>Dashboard</h1>
<h2>Recent runs</h2>
{recent_block}"#
    );
    Html(layout("Dashboard", &body))
}

pub async fn diagram_form() -> Html<String> {
    let body = format!(
        r##"<h1>Generate diagram</h1>
<div class="card">
<form id="f" onsubmit="return go(event)">
  <div><label>Method text</label><textarea name="method_text" placeholder="Paste methodology section…"></textarea></div>
  <div><label>Caption</label><input name="caption" placeholder="Multi-head attention with relative bias"/></div>
  <div class="row">
    <div><label>Exp mode</label><select name="exp_mode">
      <option>dev_full</option><option>dev_planner</option><option>dev_planner_critic</option>
      <option>auto_refine</option><option>vanilla</option>
    </select></div>
    <div><label>Max critic rounds</label><input name="max_critic_rounds" type="number" value="2"/></div>
  </div>
  <div><label>Reference IDs (comma-separated, optional — see <a href="/examples">examples</a>)</label>
    <input name="reference_ids" placeholder="ref_1, ref_25, ref_100"/></div>
  <button type="submit">Run</button>
</form>
</div>
<div class="card" id="status" style="display:none">
  <h2>Run progress</h2>
  <div id="run-id" class="muted"></div>
  <div id="events"></div>
</div>
{script}
"##,
        script = run_form_script("diagram")
    );
    Html(layout("Diagram", &body))
}

pub async fn plot_form() -> Html<String> {
    let body = format!(
        r##"<h1>Generate plot</h1>
<div class="card">
<form id="f" onsubmit="return go(event)">
  <div><label>Visual intent</label><textarea name="visual_intent" placeholder="grouped bar chart of accuracy across 3 datasets"></textarea></div>
  <div class="row">
    <div><label>Exp mode</label><select name="exp_mode">
      <option>dev_planner_stylist</option><option>dev_full</option><option>auto_refine</option>
    </select></div>
    <div><label>Max critic rounds</label><input name="max_critic_rounds" type="number" value="1"/></div>
  </div>
  <div><label>Reference IDs (optional)</label>
    <input name="reference_ids" placeholder="ref_1, ref_25"/></div>
  <div><label>Plot code (optional matplotlib Python — bypasses VLM PlotSpec)</label>
    <textarea name="plot_code" placeholder="import matplotlib.pyplot as plt&#10;fig, ax = plt.subplots()&#10;ax.plot([1,2,3],[1,4,2])&#10;plt.savefig('out.png')" style="font-family:ui-monospace, monospace;"></textarea></div>
  <button type="submit">Run</button>
</form>
</div>
<div class="card" id="status" style="display:none">
  <h2>Run progress</h2>
  <div id="run-id" class="muted"></div>
  <div id="events"></div>
</div>
{script}
"##,
        script = run_form_script("plot")
    );
    Html(layout("Plot", &body))
}

fn run_form_script(task: &str) -> String {
    format!(
        r#"<script>
async function go(ev) {{
  ev.preventDefault();
  const form = document.getElementById('f');
  const fd = new FormData(form);
  const body = {{ task: "{task}", exp_mode: fd.get("exp_mode"), max_critic_rounds: Number(fd.get("max_critic_rounds")) }};
  if (fd.get("method_text")) body.method_text = fd.get("method_text");
  if (fd.get("caption")) body.caption = fd.get("caption");
  if (fd.get("visual_intent")) body.visual_intent = fd.get("visual_intent");
  if (fd.get("plot_code")) body.plot_code = fd.get("plot_code");
  const refs = fd.get("reference_ids");
  if (refs) body.reference_ids = refs.split(',').map(s => s.trim()).filter(Boolean);
  const resp = await fetch('/api/run', {{ method:'POST', headers:{{'content-type':'application/json'}}, body: JSON.stringify(body) }});
  if (!resp.ok) {{ document.getElementById('events').innerHTML = '<div class="err ev">' + (await resp.text()) + '</div>'; return false; }}
  const j = await resp.json();
  document.getElementById('status').style.display = 'block';
  document.getElementById('run-id').textContent = 'run_id ' + j.run_id;
  const es = new EventSource('/api/runs/' + j.run_id + '/events');
  const out = document.getElementById('events');
  es.addEventListener('pipeline', e => {{
    const div = document.createElement('div'); div.className = 'ev';
    const evt = JSON.parse(e.data);
    div.textContent = JSON.stringify(evt);
    out.appendChild(div); out.scrollTop = out.scrollHeight;
  }});
  return false;
}}
</script>"#
    )
}

pub async fn batch_form() -> Html<String> {
    let body = r##"<h1>Batch run</h1>
<div class="card">
<div id="dz" class="dropzone">Drop a manifest YAML/JSON here, or paste below.</div>
<form id="bf" onsubmit="return submitBatch(event)" style="margin-top:12px">
  <textarea id="manifest" name="manifest" placeholder="version: 1
defaults:
  task: diagram
  exp_mode: dev_full
  ..."></textarea>
  <button type="submit">Run batch</button>
</form>
</div>
<div class="card" id="bstatus" style="display:none">
  <h2>Batch progress</h2>
  <div id="brun-id" class="muted"></div>
  <div id="bevents"></div>
</div>
<script>
const dz = document.getElementById('dz');
const ta = document.getElementById('manifest');
['dragover','dragenter'].forEach(ev => dz.addEventListener(ev, e => { e.preventDefault(); dz.classList.add('over'); }));
['dragleave','drop'].forEach(ev => dz.addEventListener(ev, e => { e.preventDefault(); dz.classList.remove('over'); }));
dz.addEventListener('drop', async e => {
  const file = e.dataTransfer.files[0];
  if (!file) return;
  ta.value = await file.text();
});
async function submitBatch(ev) {
  ev.preventDefault();
  const body = ta.value;
  const r = await fetch('/api/batch', { method:'POST', headers:{'content-type':'text/plain'}, body });
  if (!r.ok) {
    document.getElementById('bevents').innerHTML = '<div class="ev err">' + (await r.text()) + '</div>';
    document.getElementById('bstatus').style.display='block';
    return false;
  }
  const j = await r.json();
  document.getElementById('bstatus').style.display='block';
  document.getElementById('brun-id').textContent = 'run_id ' + j.run_id + ' · ' + j.item_count + ' items';
  const out = document.getElementById('bevents');
  const es = new EventSource('/api/runs/' + j.run_id + '/events');
  es.addEventListener('pipeline', e => {
    const d = document.createElement('div'); d.className='ev';
    d.textContent = e.data; out.appendChild(d); out.scrollTop = out.scrollHeight;
  });
  return false;
}
</script>"##;
    Html(layout("Batch", body))
}

pub async fn runs_index_page() -> Html<String> {
    let runs = runs_index::list_runs(&default_root());
    let cards: String = runs
        .iter()
        .map(|r| {
            format!(
                r#"<div class="run-card"><a href="/runs/{id}">
<div class="id">{id}</div>
<div class="muted">{mode}</div>
<div class="muted">{n} item(s) · vlm:{vlm} · img:{img}</div>
</a></div>"#,
                id = r.run_id,
                mode = r.exp_mode.as_deref().unwrap_or("?"),
                n = r.item_count,
                vlm = r.vlm_provider.as_deref().unwrap_or("?"),
                img = r.image_provider.as_deref().unwrap_or("?"),
            )
        })
        .collect();
    let body = if runs.is_empty() {
        r#"<h1>Runs</h1><div class="muted">No runs yet.</div>"#.to_string()
    } else {
        format!(r#"<h1>Runs</h1><div class="run-list">{cards}</div>"#)
    };
    Html(layout("Runs", &body))
}

pub async fn run_detail(Path(run_id): Path<String>) -> Result<Response, StatusCode> {
    let root = default_root();
    let items = runs_index::list_items(&root, &run_id);
    if items.is_empty() && !root.join("runs").join(&run_id).exists() {
        return Err(StatusCode::NOT_FOUND);
    }
    let mut body = format!(r#"<h1>Run <span class="tag">{run_id}</span></h1>"#);
    for item_id in &items {
        let ctx = runs_index::read_item_ctx(&root, &run_id, item_id);
        let iter_count = ctx
            .as_ref()
            .and_then(|c| c.get("iterations").and_then(|i| i.as_array()))
            .map(|a| a.len())
            .unwrap_or(0);
        let images: String = (0..iter_count)
            .map(|round| {
                format!(
                    r#"<figure class="iter"><img src="/api/iteration/{run_id}/{item_id}/{round}" alt="round {round}" loading="lazy"/><figcaption>round {round}</figcaption></figure>"#
                )
            })
            .collect::<Vec<_>>()
            .join("");
        let scores_block = ctx
            .as_ref()
            .and_then(|c| c.get("eval"))
            .and_then(|e| e.get("scores"))
            .and_then(|s| s.as_object())
            .map(|m| {
                let cells: String = m
                    .iter()
                    .map(|(k, v)| {
                        format!(
                            r#"<span class="score"><span class="score-k">{k}</span><span class="score-v">{}</span></span>"#,
                            v.as_f64()
                                .map(|f| format!("{f:.2}"))
                                .unwrap_or_else(|| "?".into())
                        )
                    })
                    .collect();
                format!(r#"<div class="scores">{cells}</div>"#)
            })
            .unwrap_or_default();
        body.push_str(&format!(
            r##"<div class="card"><h2>{item_id}</h2>
<div class="muted">{iter_count} iteration(s)</div>
{scores_block}
<div class="iters">{images}</div>
<form onsubmit="return continueRun(event, '{run_id}', '{item_id}')">
  <label>User feedback (markdown)</label>
  <textarea name="feedback" placeholder="Make the labels larger; use a warmer palette."></textarea>
  <button type="submit">Continue with feedback</button>
</form>
</div>"##
        ));
    }
    body.push_str(
        r#"<div class="card" id="cstatus" style="display:none"><h2>Continuation</h2>
<div id="crun-id" class="muted"></div><div id="cevents"></div></div>
<script>
async function continueRun(ev, runId, itemId) {
  ev.preventDefault();
  const fb = ev.target.querySelector('textarea').value;
  const r = await fetch('/api/runs/' + runId + '/continue', {method:'POST', headers:{'content-type':'application/json'}, body: JSON.stringify({item_id:itemId, feedback:fb})});
  const j = await r.json();
  document.getElementById('cstatus').style.display='block';
  document.getElementById('crun-id').textContent = 'continuing run ' + j.run_id;
  const es = new EventSource('/api/runs/' + j.run_id + '/events');
  const out = document.getElementById('cevents');
  es.addEventListener('pipeline', e => {
    const d = document.createElement('div'); d.className='ev';
    d.textContent = e.data; out.appendChild(d);
  });
  return false;
}
</script>"#,
    );
    Ok(Html(layout("Run detail", &body)).into_response())
}

pub async fn examples_page() -> Html<String> {
    let body = r##"<h1>Reference examples</h1>
<div class="card">
<p class="muted">Browse cached PaperBananaBench items. Tick boxes to copy IDs into a comma-separated list, then paste into a Diagram or Plot run with <code>reference_ids</code>.</p>
<div class="row">
  <button onclick="loadExamples('diagram')">Diagram pool</button>
  <button onclick="loadExamples('plot')">Plot pool</button>
</div>
<input id="filter" placeholder="Filter by keyword…" oninput="renderItems()" style="margin-top:12px"/>
<div id="picked" class="muted" style="margin:12px 0">picked: 0</div>
<textarea id="picked-ids" readonly style="min-height:60px; font-family:ui-monospace, monospace; font-size:12px;"></textarea>
<div id="examples" class="iters" style="margin-top:14px"></div>
</div>
<script>
let allItems = [];
const picked = new Set();
async function loadExamples(task) {
  const r = await fetch('/api/examples/' + task);
  if (!r.ok) {
    document.getElementById('examples').innerHTML = '<div class="muted">no cache; run <code>paperprism bench fetch</code></div>';
    return;
  }
  allItems = await r.json();
  renderItems();
}
function renderItems() {
  const f = document.getElementById('filter').value.toLowerCase();
  const out = document.getElementById('examples');
  out.innerHTML = '';
  for (const item of allItems) {
    const hay = (item.content || '') + ' ' + (item.visual_intent || '');
    if (f && !hay.toLowerCase().includes(f)) continue;
    const div = document.createElement('div');
    div.className = 'card';
    const checked = picked.has(item.id) ? 'checked' : '';
    div.innerHTML = `<label><input type="checkbox" data-id="${item.id}" ${checked}/> <strong>${item.id}</strong></label>
<div class="muted" style="margin-top:6px">${(item.content || item.visual_intent || '').slice(0, 200)}</div>`;
    div.querySelector('input').addEventListener('change', e => {
      if (e.target.checked) picked.add(item.id); else picked.delete(item.id);
      updatePicked();
    });
    out.appendChild(div);
  }
}
function updatePicked() {
  document.getElementById('picked').textContent = `picked: ${picked.size}`;
  document.getElementById('picked-ids').value = Array.from(picked).join(',');
}
loadExamples('diagram');
</script>"##;
    Html(layout("Examples", body))
}

pub async fn polish_form() -> Html<String> {
    let body = r##"<h1>Polish existing diagram</h1>
<div class="card">
<p class="muted">Upload an existing diagram. The Stylist + Critic agents will critique it against the NeurIPS 2025 style guide and emit a revised description.</p>
<form id="pf" onsubmit="return polish(event)">
  <div><label>Existing image path (local)</label><input name="image_path" placeholder="/path/to/figure.png"/></div>
  <div><label>Original methodology / context</label><textarea name="method_text"></textarea></div>
  <div><label>Caption</label><input name="caption"/></div>
  <button type="submit">Polish</button>
</form>
</div>
<div class="card" id="pstatus" style="display:none">
  <h2>Polish progress</h2>
  <div id="prun-id" class="muted"></div>
  <div id="pevents"></div>
</div>
<script>
async function polish(ev) {
  ev.preventDefault();
  const fd = new FormData(document.getElementById('pf'));
  const body = {
    image_path: fd.get('image_path'),
    method_text: fd.get('method_text') || null,
    caption: fd.get('caption') || null,
  };
  const r = await fetch('/api/polish', { method:'POST', headers:{'content-type':'application/json'}, body: JSON.stringify(body) });
  if (!r.ok) {
    document.getElementById('pevents').innerHTML = '<div class="ev err">' + (await r.text()) + '</div>';
    document.getElementById('pstatus').style.display = 'block';
    return false;
  }
  const j = await r.json();
  document.getElementById('pstatus').style.display = 'block';
  document.getElementById('prun-id').textContent = 'run_id ' + j.run_id;
  const out = document.getElementById('pevents');
  const es = new EventSource('/api/runs/' + j.run_id + '/events');
  es.addEventListener('pipeline', e => {
    const d = document.createElement('div'); d.className='ev';
    d.textContent = e.data; out.appendChild(d);
  });
  return false;
}
</script>"##;
    Html(layout("Polish", body))
}

pub async fn settings() -> Html<String> {
    let conf = paperprism_config::load_or_default().unwrap_or_default();
    let toml_repr = toml::to_string_pretty(&conf).unwrap_or_default();
    let body = format!(
        r##"<h1>Settings</h1>
<div class="card">
<p class="muted">Edit <code>~/.paperprism/config.toml</code>. API keys live in the OS keyring (<code>paperprism keys set &lt;provider&gt;</code>) — never edited here.</p>
<form id="cf" onsubmit="return saveCfg(event)">
  <label>config.toml</label>
  <textarea name="cfg" style="min-height:280px; font-family:ui-monospace, monospace; font-size:12px;">{toml_repr}</textarea>
  <button type="submit">Save</button>
  <span id="cfg-status" class="muted"></span>
</form>
</div>
<script>
async function saveCfg(ev) {{
  ev.preventDefault();
  const txt = document.querySelector('#cf textarea').value;
  // Parse TOML on the client is heavy; round-trip via the API and let the
  // server enforce schema.
  const r = await fetch('/api/config', {{
    method:'POST', headers:{{'content-type':'application/json'}},
    body: JSON.stringify(parseToml(txt))
  }});
  document.getElementById('cfg-status').textContent = r.ok ? 'saved.' : 'error: ' + (await r.text());
  return false;
}}
// Minimal TOML parser sufficient for the shape we emit. The server-side
// CliConfig::Deserialize is the source of truth for validation.
function parseToml(text) {{
  // Use built-in JSON if user pasted JSON instead of TOML.
  try {{ return JSON.parse(text); }} catch (_) {{}}
  const out = {{}};
  let section = out;
  for (const raw of text.split('\n')) {{
    const line = raw.trim();
    if (!line || line.startsWith('#')) continue;
    const sec = line.match(/^\[([\w.]+)\]$/);
    if (sec) {{
      section = sec[1].split('.').reduce((a, k) => (a[k] = a[k] || {{}}), out);
      continue;
    }}
    const m = line.match(/^([\w_]+)\s*=\s*(.+)$/);
    if (!m) continue;
    let v = m[2].trim();
    if (v.startsWith('"') && v.endsWith('"')) v = v.slice(1, -1);
    else if (!isNaN(Number(v))) v = Number(v);
    section[m[1]] = v;
  }}
  return out;
}}
</script>"##
    );
    Html(layout("Settings", &body))
}
