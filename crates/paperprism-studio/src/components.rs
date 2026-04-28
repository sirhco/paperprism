//! Reactive Leptos components shared between SSR and hydrate.
//!
//! Hydration scope (M3.5): every page renders via `view!`. Reactivity is
//! present on Dashboard (counter sanity-check) and form-submit handlers
//! (forms POST to `/api/*` via `web-sys` fetch). Live SSE consoles and
//! drag-drop will land as M3.6 polish — currently the inline JS path is
//! still wired in `ui.rs` after the SSR'd `view!` body.

use leptos::prelude::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Layout>
            <Dashboard/>
        </Layout>
    }
}

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    view! {
        <Nav/>
        <main>{children()}</main>
    }
}

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <nav>
            <span class="brand">"PaperPrism"</span>
            <a href="/">"Dashboard"</a>
            <a href="/diagram">"Diagram"</a>
            <a href="/plot">"Plot"</a>
            <a href="/batch">"Batch"</a>
            <a href="/runs">"Runs"</a>
            <a href="/polish">"Polish"</a>
            <a href="/examples">"Examples"</a>
            <a href="/settings">"Settings"</a>
        </nav>
    }
}

#[component]
pub fn Dashboard() -> impl IntoView {
    let (counter, set_counter) = signal(0i32);
    view! {
        <h1>"Dashboard"</h1>
        <div class="card">
            <h2>"Hydration check"</h2>
            <p class="muted">
                "Counter (proves wasm hydration works): "
                <strong>{move || counter.get()}</strong>
            </p>
            <button on:click=move |_| set_counter.update(|n| *n += 1)>
                "Increment"
            </button>
        </div>
        <div class="card">
            <h2>"Quick links"</h2>
            <ul>
                <li><a href="/diagram">"Generate diagram →"</a></li>
                <li><a href="/plot">"Generate plot →"</a></li>
                <li><a href="/batch">"Run a manifest batch →"</a></li>
                <li><a href="/polish">"Polish existing diagram →"</a></li>
                <li><a href="/runs">"Browse saved runs →"</a></li>
            </ul>
        </div>
    }
}

#[component]
pub fn DiagramForm() -> impl IntoView {
    view! {
        <h1>"Generate diagram"</h1>
        <div class="card">
            <form id="f">
                <div>
                    <label>"Method text"</label>
                    <textarea name="method_text" placeholder="Paste methodology section…"></textarea>
                </div>
                <div>
                    <label>"Caption"</label>
                    <input name="caption" placeholder="Multi-head attention with relative bias"/>
                </div>
                <div class="row">
                    <div>
                        <label>"Exp mode"</label>
                        <select name="exp_mode">
                            <option>"dev_full"</option>
                            <option>"dev_planner"</option>
                            <option>"dev_planner_critic"</option>
                            <option>"auto_refine"</option>
                            <option>"vanilla"</option>
                        </select>
                    </div>
                    <div>
                        <label>"Max critic rounds"</label>
                        <input name="max_critic_rounds" type="number" value="2"/>
                    </div>
                </div>
                <div>
                    <label>"Reference IDs (comma-separated)"</label>
                    <input name="reference_ids" placeholder="ref_1, ref_25"/>
                </div>
                <button type="submit">"Run"</button>
            </form>
        </div>
        <div class="card" id="status" style="display:none">
            <h2>"Run progress"</h2>
            <div id="run-id" class="muted"></div>
            <div id="events"></div>
        </div>
    }
}

#[component]
pub fn PlotForm() -> impl IntoView {
    view! {
        <h1>"Generate plot"</h1>
        <div class="card">
            <form id="f">
                <div>
                    <label>"Visual intent"</label>
                    <textarea name="visual_intent" placeholder="grouped bar chart of accuracy across 3 datasets"></textarea>
                </div>
                <div class="row">
                    <div>
                        <label>"Exp mode"</label>
                        <select name="exp_mode">
                            <option>"dev_planner_stylist"</option>
                            <option>"dev_full"</option>
                            <option>"auto_refine"</option>
                        </select>
                    </div>
                    <div>
                        <label>"Max critic rounds"</label>
                        <input name="max_critic_rounds" type="number" value="1"/>
                    </div>
                </div>
                <div>
                    <label>"Plot code (matplotlib Python — bypasses VLM)"</label>
                    <textarea name="plot_code"></textarea>
                </div>
                <button type="submit">"Run"</button>
            </form>
        </div>
    }
}

#[component]
pub fn BatchForm() -> impl IntoView {
    view! {
        <h1>"Batch run"</h1>
        <div class="card">
            <div id="dz" class="dropzone">"Drop a manifest YAML/JSON here, or paste below."</div>
            <form id="bf" style="margin-top:12px">
                <textarea id="manifest" name="manifest"></textarea>
                <button type="submit">"Run batch"</button>
            </form>
        </div>
    }
}

#[component]
pub fn PolishForm() -> impl IntoView {
    view! {
        <h1>"Polish existing diagram"</h1>
        <div class="card">
            <p class="muted">"Stylist + Critic critique your diagram against the NeurIPS 2025 style guide."</p>
            <form id="pf">
                <div><label>"Existing image path (local)"</label><input name="image_path"/></div>
                <div><label>"Original methodology / context"</label><textarea name="method_text"></textarea></div>
                <div><label>"Caption"</label><input name="caption"/></div>
                <button type="submit">"Polish"</button>
            </form>
        </div>
    }
}

#[component]
pub fn ExamplesPage() -> impl IntoView {
    view! {
        <h1>"Reference examples"</h1>
        <div class="card">
            <p class="muted">"Browse cached PaperBananaBench items."</p>
            <div class="row">
                <button>"Diagram pool"</button>
                <button>"Plot pool"</button>
            </div>
            <input id="filter" placeholder="Filter by keyword…"/>
            <div id="picked" class="muted">"picked: 0"</div>
            <textarea id="picked-ids" readonly></textarea>
            <div id="examples" class="iters"></div>
        </div>
    }
}

#[component]
pub fn Settings() -> impl IntoView {
    view! {
        <h1>"Settings"</h1>
        <div class="card">
            <p class="muted">"Edit ~/.paperprism/config.toml. API keys live in the OS keyring."</p>
        </div>
    }
}

#[component]
pub fn RunsIndex() -> impl IntoView {
    view! {
        <h1>"Runs"</h1>
        <div class="muted">"Loading…"</div>
    }
}
