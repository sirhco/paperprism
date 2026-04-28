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
        <a class="skip" href="#main">"Skip to content"</a>
        <Nav/>
        <main id="main">{children()}</main>
        <Footer/>
    }
}

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <nav>
            <a class="brand" href="/" aria-label="PaperPrism home">
                <span class="logo" aria-hidden="true"></span>
                "PaperPrism"
            </a>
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
pub fn Footer() -> impl IntoView {
    view! {
        <footer>
            <span>"PaperPrism Studio"</span>
            <span class="spacer"></span>
            <a href="https://github.com/chrisolson/paperprism" rel="noopener">"Source"</a>
            <a href="https://github.com/chrisolson/paperprism/blob/main/PROVIDERS.md" rel="noopener">"Providers"</a>
            <a href="https://github.com/chrisolson/paperprism/blob/main/LICENSE" rel="noopener">"License"</a>
        </footer>
    }
}

#[component]
pub fn Dashboard() -> impl IntoView {
    let (counter, set_counter) = signal(0i32);
    view! {
        <h1>"Dashboard"</h1>
        <p class="lede">"Generate, polish, and compare paper-ready diagrams and plots through a planner-critic-stylist agent loop."</p>

        <h2>"Quick links"</h2>
        <ul class="quicklinks">
            <li><a href="/diagram">
                <span class="ql-title">"Generate diagram"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Run the planner-critic loop on a methodology section."</span>
            </a></li>
            <li><a href="/plot">
                <span class="ql-title">"Generate plot"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Bypass the VLM with raw matplotlib, or compose visually."</span>
            </a></li>
            <li><a href="/batch">
                <span class="ql-title">"Batch run"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Drop a YAML manifest to fan out across items."</span>
            </a></li>
            <li><a href="/polish">
                <span class="ql-title">"Polish existing"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Stylist + Critic on a diagram you already have."</span>
            </a></li>
            <li><a href="/runs">
                <span class="ql-title">"Browse runs"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Inspect iterations, scores, and saved artifacts."</span>
            </a></li>
            <li><a href="/examples">
                <span class="ql-title">"Reference pool"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Browse cached PaperBananaBench items for in-context examples."</span>
            </a></li>
        </ul>

        <h2>"Hydration"</h2>
        <div class="card">
            <h3>"Client check"</h3>
            <p class="muted">
                "Counter proves the wasm bundle hydrated and reactivity is live: "
                <strong>{move || counter.get()}</strong>
            </p>
            <button on:click=move |_| set_counter.update(|n| *n += 1)>
                "Increment"
            </button>
        </div>
    }
}

#[component]
pub fn DiagramForm() -> impl IntoView {
    view! {
        <h1>"Generate diagram"</h1>
        <p class="lede">"Drop in a methodology section. The planner drafts, the critic scores, and the visualizer renders — iterating until the diagram clears the bar."</p>
        <div class="card">
            <form id="f">
                <div>
                    <label for="method_text">"Method text"</label>
                    <textarea id="method_text" name="method_text" placeholder="Paste methodology section…"></textarea>
                </div>
                <div>
                    <label for="caption">"Caption"</label>
                    <input id="caption" name="caption" placeholder="Multi-head attention with relative bias"/>
                </div>
                <div class="row">
                    <div>
                        <label for="exp_mode">"Exp mode"</label>
                        <select id="exp_mode" name="exp_mode">
                            <option>"dev_full"</option>
                            <option>"dev_planner"</option>
                            <option>"dev_planner_critic"</option>
                            <option>"auto_refine"</option>
                            <option>"vanilla"</option>
                        </select>
                    </div>
                    <div>
                        <label for="max_critic_rounds">"Max critic rounds"</label>
                        <input id="max_critic_rounds" name="max_critic_rounds" type="number" value="2" min="0" max="8"/>
                    </div>
                </div>
                <div>
                    <label for="reference_ids">"Reference IDs (comma-separated)"</label>
                    <input id="reference_ids" name="reference_ids" placeholder="ref_1, ref_25"/>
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
        <p class="lede">"Describe the visual intent, or drop in raw matplotlib to bypass the VLM and exercise just the stylist + critic."</p>
        <div class="card">
            <form id="f">
                <div>
                    <label for="visual_intent">"Visual intent"</label>
                    <textarea id="visual_intent" name="visual_intent" placeholder="Grouped bar chart of accuracy across 3 datasets…"></textarea>
                </div>
                <div class="row">
                    <div>
                        <label for="exp_mode">"Exp mode"</label>
                        <select id="exp_mode" name="exp_mode">
                            <option>"dev_planner_stylist"</option>
                            <option>"dev_full"</option>
                            <option>"auto_refine"</option>
                        </select>
                    </div>
                    <div>
                        <label for="max_critic_rounds">"Max critic rounds"</label>
                        <input id="max_critic_rounds" name="max_critic_rounds" type="number" value="1" min="0" max="8"/>
                    </div>
                </div>
                <div>
                    <label for="plot_code">"Plot code (matplotlib Python — bypasses VLM)"</label>
                    <textarea id="plot_code" name="plot_code" placeholder="import matplotlib.pyplot as plt&#10;# ..."></textarea>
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
        <p class="lede">"Fan out across items defined in a manifest. YAML or JSON — drop a file or paste below."</p>
        <div class="card">
            <div id="dz" class="dropzone">"Drop a manifest YAML or JSON file here, or paste below."</div>
            <form id="bf" style="margin-top:14px">
                <textarea id="manifest" name="manifest" placeholder="defaults:&#10;  task: diagram&#10;  exp_mode: dev_planner_critic&#10;items:&#10;  - id: item_1&#10;    method_text: …"></textarea>
                <button type="submit">"Run batch"</button>
            </form>
        </div>
    }
}

#[component]
pub fn PolishForm() -> impl IntoView {
    view! {
        <h1>"Polish existing diagram"</h1>
        <p class="lede">"Stylist and critic critique an image you already have, scored against the NeurIPS 2025 style guide."</p>
        <div class="card">
            <form id="pf">
                <div>
                    <label for="image_path">"Existing image path (local)"</label>
                    <input id="image_path" name="image_path" placeholder="/path/to/diagram.png"/>
                </div>
                <div>
                    <label for="method_text">"Original methodology / context"</label>
                    <textarea id="method_text" name="method_text" placeholder="What does this diagram illustrate?"></textarea>
                </div>
                <div>
                    <label for="caption">"Caption"</label>
                    <input id="caption" name="caption"/>
                </div>
                <button type="submit">"Polish"</button>
            </form>
        </div>
    }
}

#[component]
pub fn ExamplesPage() -> impl IntoView {
    view! {
        <h1>"Reference examples"</h1>
        <p class="lede">"Browse cached PaperBananaBench items. Pick references for in-context grounding."</p>
        <div class="card">
            <div class="row" style="margin-bottom:14px">
                <button class="ghost" type="button">"Diagram pool"</button>
                <button class="ghost" type="button">"Plot pool"</button>
            </div>
            <div>
                <label for="filter">"Filter"</label>
                <input id="filter" placeholder="Filter by keyword…"/>
            </div>
            <div id="picked" class="muted" style="margin-top:10px">"Picked: 0"</div>
            <div style="margin-top:10px">
                <label for="picked-ids">"Picked IDs"</label>
                <textarea id="picked-ids" readonly></textarea>
            </div>
            <div id="examples" class="iters"></div>
        </div>
    }
}

/// Provider list rendered in `<select>` elements. Order matches the
/// canonical `ProviderId::ALL` slice in paperprism-core.
const PROVIDERS: &[(&str, &str)] = &[
    ("fake", "Fake (testing)"),
    ("ollama", "Ollama (local)"),
    ("shimmy", "Shimmy (local OpenAI-compat)"),
    ("mflux", "MFlux (Apple Silicon, image-gen only)"),
    ("gemini_direct", "Gemini Direct"),
    ("gemini_vertex", "Gemini Vertex"),
    ("openai", "OpenAI"),
    ("anthropic", "Anthropic"),
    ("openrouter", "OpenRouter"),
];

const KEY_PROVIDERS: &[(&str, &str)] = &[
    ("anthropic", "Anthropic"),
    ("openai", "OpenAI"),
    ("gemini_direct", "Gemini Direct"),
    ("openrouter", "OpenRouter"),
];

fn supports_vlm(name: &str) -> bool {
    name != "mflux"
}
fn supports_image(name: &str) -> bool {
    matches!(name, "fake" | "gemini_direct" | "gemini_vertex" | "mflux")
}

#[component]
pub fn Settings() -> impl IntoView {
    let (vlm_provider, set_vlm_provider) = signal::<String>("ollama".into());
    let (vlm_model, set_vlm_model) = signal::<String>("qwen2.5-vl:7b".into());
    let (img_provider, set_img_provider) = signal::<String>("fake".into());
    let (img_model, set_img_model) = signal::<String>("fake".into());

    let (ollama_url, set_ollama_url) = signal::<String>("http://localhost:11434".into());
    let (shimmy_url, set_shimmy_url) = signal::<String>("http://localhost:11435".into());
    let (vertex_project, set_vertex_project) = signal::<String>(String::new());
    let (vertex_location, set_vertex_location) = signal::<String>("us-central1".into());
    let (mflux_bin, set_mflux_bin) = signal::<String>("mflux-generate".into());
    let (mflux_steps, set_mflux_steps) = signal::<u32>(4);

    let (keys, set_keys) = signal::<Vec<(String, bool)>>(vec![]);
    let (status, set_status) = signal::<Option<(bool, String)>>(None);
    let (raw_config, set_raw_config) = signal::<serde_json::Value>(serde_json::json!({}));
    let (key_inputs, set_key_inputs) =
        signal::<std::collections::HashMap<String, String>>(std::collections::HashMap::new());

    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    {
        use leptos::prelude::Effect;
        Effect::new(move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(cfg) =
                    crate::web_fetch::get_json::<serde_json::Value>("/api/config").await
                {
                    apply_config(
                        &cfg,
                        set_vlm_provider,
                        set_vlm_model,
                        set_img_provider,
                        set_img_model,
                        set_ollama_url,
                        set_shimmy_url,
                        set_vertex_project,
                        set_vertex_location,
                        set_mflux_bin,
                        set_mflux_steps,
                    );
                    set_raw_config.set(cfg);
                }
                if let Ok(ks) =
                    crate::web_fetch::get_json::<Vec<crate::dto::KeyEntry>>("/api/keys").await
                {
                    set_keys.set(ks.into_iter().map(|k| (k.provider, k.present)).collect());
                }
            });
        });
    }

    let on_save = move |_ev: leptos::ev::MouseEvent| {
        #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
        {
            let mut payload = raw_config.get_untracked();
            if !payload.is_object() {
                payload = serde_json::json!({
                    "defaults": { "task": "diagram", "exp_mode": "dev_full", "max_critic_rounds": 3 },
                    "vlm": {}, "image_gen": {}, "providers": {}, "plot": { "backend": "plotters" }
                });
            }
            patch_config(
                &mut payload,
                &vlm_provider.get_untracked(),
                &vlm_model.get_untracked(),
                &img_provider.get_untracked(),
                &img_model.get_untracked(),
                &ollama_url.get_untracked(),
                &shimmy_url.get_untracked(),
                &vertex_project.get_untracked(),
                &vertex_location.get_untracked(),
                &mflux_bin.get_untracked(),
                mflux_steps.get_untracked(),
            );
            wasm_bindgen_futures::spawn_local(async move {
                match crate::web_fetch::send_json::<_, serde_json::Value>(
                    "POST",
                    "/api/config",
                    Some(&payload),
                )
                .await
                {
                    Ok(_) => {
                        set_status.set(Some((true, "Saved.".into())));
                        set_raw_config.set(payload);
                    }
                    Err(e) => set_status.set(Some((false, e))),
                }
            });
        }
        let _ = (raw_config, vlm_provider, vlm_model, img_provider, img_model);
        let _ = (
            ollama_url,
            shimmy_url,
            vertex_project,
            vertex_location,
            mflux_bin,
            mflux_steps,
        );
        let _ = (set_status, set_raw_config);
    };

    view! {
        <h1>"Settings"</h1>
        <p class="lede">"Configure providers, models, and API keys. Config is written to ~/.paperprism/config.toml. Keys are stored in the OS keyring — never in the config file."</p>

        {move || status.get().map(|(ok, msg)| view! {
            <div class=move || if ok { "status-ok" } else { "status-err" }>{msg}</div>
        })}

        <h2>"Models"</h2>
        <div class="card">
            <div class="row">
                <div>
                    <label for="vlm_provider">"VLM provider"</label>
                    <select id="vlm_provider"
                        on:change=move |ev| set_vlm_provider.set(event_target_value(&ev))
                        prop:value=vlm_provider
                    >
                        <ProviderOptions selected=vlm_provider role="vlm"/>
                    </select>
                </div>
                <div>
                    <label for="vlm_model">"VLM model"</label>
                    <input id="vlm_model" type="text"
                        on:input=move |ev| set_vlm_model.set(event_target_value(&ev))
                        prop:value=vlm_model
                    />
                </div>
            </div>
            <div class="row">
                <div>
                    <label for="img_provider">"Image-gen provider"</label>
                    <select id="img_provider"
                        on:change=move |ev| set_img_provider.set(event_target_value(&ev))
                        prop:value=img_provider
                    >
                        <ProviderOptions selected=img_provider role="image"/>
                    </select>
                </div>
                <div>
                    <label for="img_model">"Image model"</label>
                    <input id="img_model" type="text"
                        on:input=move |ev| set_img_model.set(event_target_value(&ev))
                        prop:value=img_model
                    />
                </div>
            </div>
        </div>

        <h2>"Endpoints"</h2>
        <div class="card">
            <p class="muted">"Only the cards for currently-selected providers are needed; others are ignored."</p>

            <div class="endpoint-block"
                class:hidden=move || vlm_provider.get() != "ollama" && img_provider.get() != "ollama"
            >
                <h3>"Ollama"</h3>
                <label for="ollama_url">"Base URL"</label>
                <input id="ollama_url" type="text"
                    on:input=move |ev| set_ollama_url.set(event_target_value(&ev))
                    prop:value=ollama_url
                />
            </div>

            <div class="endpoint-block"
                class:hidden=move || vlm_provider.get() != "shimmy" && img_provider.get() != "shimmy"
            >
                <h3>"Shimmy"</h3>
                <label for="shimmy_url">"Base URL"</label>
                <input id="shimmy_url" type="text"
                    on:input=move |ev| set_shimmy_url.set(event_target_value(&ev))
                    prop:value=shimmy_url
                />
            </div>

            <div class="endpoint-block"
                class:hidden=move || vlm_provider.get() != "gemini_vertex" && img_provider.get() != "gemini_vertex"
            >
                <h3>"Gemini Vertex"</h3>
                <p class="muted">"Authenticates via gcloud Application Default Credentials. No API key needed — run "<code class="tag">"gcloud auth application-default login"</code>" once."</p>
                <div class="row">
                    <div>
                        <label for="vertex_project">"GCP project"</label>
                        <input id="vertex_project" type="text"
                            on:input=move |ev| set_vertex_project.set(event_target_value(&ev))
                            prop:value=vertex_project
                        />
                    </div>
                    <div>
                        <label for="vertex_location">"Region"</label>
                        <input id="vertex_location" type="text"
                            on:input=move |ev| set_vertex_location.set(event_target_value(&ev))
                            prop:value=vertex_location
                        />
                    </div>
                </div>
            </div>

            <div class="endpoint-block"
                class:hidden=move || img_provider.get() != "mflux"
            >
                <h3>"MFlux"</h3>
                <p class="muted">"Apple Silicon only. Local image generation via the mflux-generate binary."</p>
                <div class="row">
                    <div>
                        <label for="mflux_bin">"Binary path"</label>
                        <input id="mflux_bin" type="text"
                            on:input=move |ev| set_mflux_bin.set(event_target_value(&ev))
                            prop:value=mflux_bin
                        />
                    </div>
                    <div>
                        <label for="mflux_steps">"Inference steps"</label>
                        <input id="mflux_steps" type="number" min="1" max="50"
                            on:input=move |ev| set_mflux_steps.set(event_target_value(&ev).parse().unwrap_or(4))
                            prop:value=move || mflux_steps.get().to_string()
                        />
                    </div>
                </div>
            </div>

            <button on:click=on_save style="margin-top:14px">"Save config"</button>
        </div>

        <h2>"API keys"</h2>
        <div class="card">
            <p class="muted">"Keys are stored in the OS keyring under service "<code class="tag">"paperprism"</code>". Never written to disk in plaintext."</p>
            {KEY_PROVIDERS.iter().copied().map(|(name, label)| {
                let n_input = name.to_string();
                let n_save = name.to_string();
                let n_remove = name.to_string();
                let badge_class = move || {
                    if keys.get().iter().any(|(p, ok)| p == name && *ok) { "badge-ok" } else { "badge-missing" }
                };
                let badge_text = move || {
                    if keys.get().iter().any(|(p, ok)| p == name && *ok) { "set" } else { "missing" }
                };
                view! {
                    <div class="key-row">
                        <div>
                            <strong>{label}</strong>
                            " "
                            <span class=badge_class>{badge_text}</span>
                        </div>
                        <input
                            type="password"
                            placeholder="paste API key"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                let key = n_input.clone();
                                set_key_inputs.update(|m| { m.insert(key, v); });
                            }
                        />
                        <button
                            type="button"
                            on:click=move |_| {
                                let n = n_save.clone();
                                let key_val = key_inputs.get_untracked().get(&n).cloned().unwrap_or_default();
                                save_key(n, key_val, set_status, set_keys);
                            }
                        >"Save"</button>
                        <button class="ghost" type="button"
                            on:click=move |_| {
                                remove_key(n_remove.clone(), set_status, set_keys);
                            }
                        >"Remove"</button>
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn ProviderOptions(
    selected: ReadSignal<String>,
    #[prop(into)] role: String,
) -> impl IntoView {
    let role = role.clone();
    view! {
        {PROVIDERS.iter().map(|(name, label)| {
            let name_s: &'static str = name;
            let label_s: &'static str = label;
            let disabled = match role.as_str() {
                "vlm" => !supports_vlm(name_s),
                "image" => !supports_image(name_s),
                _ => false,
            };
            let is_selected = move || selected.get() == name_s;
            view! {
                <option value=name_s disabled=disabled selected=is_selected>{label_s}</option>
            }
        }).collect_view()}
    }
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
fn apply_config(
    cfg: &serde_json::Value,
    set_vlm_provider: leptos::prelude::WriteSignal<String>,
    set_vlm_model: leptos::prelude::WriteSignal<String>,
    set_img_provider: leptos::prelude::WriteSignal<String>,
    set_img_model: leptos::prelude::WriteSignal<String>,
    set_ollama_url: leptos::prelude::WriteSignal<String>,
    set_shimmy_url: leptos::prelude::WriteSignal<String>,
    set_vertex_project: leptos::prelude::WriteSignal<String>,
    set_vertex_location: leptos::prelude::WriteSignal<String>,
    set_mflux_bin: leptos::prelude::WriteSignal<String>,
    set_mflux_steps: leptos::prelude::WriteSignal<u32>,
) {
    use leptos::prelude::Set;
    let s = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
    if let Some(v) = cfg.pointer("/vlm/provider") { set_vlm_provider.set(s(v)); }
    if let Some(v) = cfg.pointer("/vlm/model") { set_vlm_model.set(s(v)); }
    if let Some(v) = cfg.pointer("/image_gen/provider") { set_img_provider.set(s(v)); }
    if let Some(v) = cfg.pointer("/image_gen/model") { set_img_model.set(s(v)); }
    if let Some(v) = cfg.pointer("/providers/ollama/base_url") { set_ollama_url.set(s(v)); }
    if let Some(v) = cfg.pointer("/providers/shimmy/base_url") { set_shimmy_url.set(s(v)); }
    if let Some(v) = cfg.pointer("/providers/gemini_vertex/project") { set_vertex_project.set(s(v)); }
    if let Some(v) = cfg.pointer("/providers/gemini_vertex/location") { set_vertex_location.set(s(v)); }
    if let Some(v) = cfg.pointer("/providers/mflux/bin") { set_mflux_bin.set(s(v)); }
    if let Some(v) = cfg.pointer("/providers/mflux/steps").and_then(|x| x.as_u64()) {
        set_mflux_steps.set(v as u32);
    }
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
fn patch_config(
    payload: &mut serde_json::Value,
    vlm_provider: &str,
    vlm_model: &str,
    img_provider: &str,
    img_model: &str,
    ollama_url: &str,
    shimmy_url: &str,
    vertex_project: &str,
    vertex_location: &str,
    mflux_bin: &str,
    mflux_steps: u32,
) {
    use serde_json::{Value, json};
    let obj = payload.as_object_mut().expect("object");
    obj.insert(
        "vlm".into(),
        json!({ "provider": vlm_provider, "model": vlm_model }),
    );
    obj.insert(
        "image_gen".into(),
        json!({ "provider": img_provider, "model": img_model }),
    );
    let providers = obj
        .entry("providers")
        .or_insert_with(|| Value::Object(Default::default()));
    let providers = providers.as_object_mut().expect("providers object");
    if vlm_provider == "ollama" || img_provider == "ollama" {
        providers.insert("ollama".into(), json!({ "base_url": ollama_url }));
    }
    if vlm_provider == "shimmy" || img_provider == "shimmy" {
        providers.insert("shimmy".into(), json!({ "base_url": shimmy_url }));
    }
    if vlm_provider == "gemini_vertex" || img_provider == "gemini_vertex" {
        providers.insert(
            "gemini_vertex".into(),
            json!({ "project": vertex_project, "location": vertex_location }),
        );
    }
    if img_provider == "mflux" {
        let mut m = serde_json::Map::new();
        if !mflux_bin.is_empty() {
            m.insert("bin".into(), json!(mflux_bin));
        }
        m.insert("steps".into(), json!(mflux_steps));
        providers.insert("mflux".into(), Value::Object(m));
    }
}

#[cfg_attr(not(all(feature = "hydrate", target_arch = "wasm32")), allow(unused_variables))]
fn save_key(
    provider: String,
    key: String,
    set_status: leptos::prelude::WriteSignal<Option<(bool, String)>>,
    set_keys: leptos::prelude::WriteSignal<Vec<(String, bool)>>,
) {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    {
        use leptos::prelude::Set;
        wasm_bindgen_futures::spawn_local(async move {
            let url = format!("/api/keys/{provider}");
            let body = crate::dto::KeySetReq { key };
            match crate::web_fetch::send_json::<_, serde_json::Value>("POST", &url, Some(&body))
                .await
            {
                Ok(_) => {
                    set_status.set(Some((true, format!("Saved key for {provider}."))));
                    if let Ok(ks) =
                        crate::web_fetch::get_json::<Vec<crate::dto::KeyEntry>>("/api/keys").await
                    {
                        set_keys.set(ks.into_iter().map(|k| (k.provider, k.present)).collect());
                    }
                }
                Err(e) => set_status.set(Some((false, e))),
            }
        });
    }
}

#[cfg_attr(not(all(feature = "hydrate", target_arch = "wasm32")), allow(unused_variables))]
fn remove_key(
    provider: String,
    set_status: leptos::prelude::WriteSignal<Option<(bool, String)>>,
    set_keys: leptos::prelude::WriteSignal<Vec<(String, bool)>>,
) {
    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    {
        use leptos::prelude::Set;
        wasm_bindgen_futures::spawn_local(async move {
            let url = format!("/api/keys/{provider}");
            match crate::web_fetch::delete_url(&url).await {
                Ok(()) => {
                    set_status.set(Some((true, format!("Removed key for {provider}."))));
                    if let Ok(ks) =
                        crate::web_fetch::get_json::<Vec<crate::dto::KeyEntry>>("/api/keys").await
                    {
                        set_keys.set(ks.into_iter().map(|k| (k.provider, k.present)).collect());
                    }
                }
                Err(e) => set_status.set(Some((false, e))),
            }
        });
    }
}

#[component]
pub fn RunsIndex() -> impl IntoView {
    view! {
        <h1>"Runs"</h1>
        <p class="lede">"Saved runs from the CLI, MCP, and Studio. Click a run to inspect iterations, scores, and artifacts."</p>
        <div class="card">
            <div class="skel"></div>
            <div class="skel"></div>
            <div class="skel"></div>
        </div>
    }
}
