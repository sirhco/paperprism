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
        <h1>"PaperPrism Studio"</h1>
        <p class="lede">"Turn methodology sections into NeurIPS-quality diagrams and plots, automatically. PaperPrism runs a planner → visualizer → critic → stylist agent loop and lets you watch every iteration."</p>

        <div class="callout">
            <strong>"How it works"</strong>
            <ol class="step-list">
                <li>"You provide a methodology paragraph, a caption, or a description of the visual you want."</li>
                <li>"The "<strong>"Planner"</strong>" agent (a VLM) drafts a structured diagram description; the "<strong>"Visualizer"</strong>" renders it as an image (mflux locally, Gemini in the cloud, or matplotlib for plots)."</li>
                <li>"The "<strong>"Critic"</strong>" agent scores the result against a NeurIPS 2025 style rubric and proposes fixes; the "<strong>"Stylist"</strong>" applies them. Loop until the score plateaus or hits your max round count."</li>
            </ol>
        </div>

        <h2>"Pick a workflow"</h2>
        <ul class="quicklinks">
            <li><a href="/diagram">
                <span class="ql-title">"Generate diagram"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Paste a methodology section, get back a diagram. Best for: architecture figures, system overviews, training pipelines."</span>
            </a></li>
            <li><a href="/plot">
                <span class="ql-title">"Generate plot"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Describe the chart in plain English, or paste matplotlib. Best for: ablations, scaling curves, results tables."</span>
            </a></li>
            <li><a href="/batch">
                <span class="ql-title">"Batch run"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"YAML manifest fans out across many items. Best for: regenerating every figure in a paper after a methodology rewrite."</span>
            </a></li>
            <li><a href="/polish">
                <span class="ql-title">"Polish existing"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Already have a diagram? The Stylist + Critic critique it against the NeurIPS guide and suggest revisions."</span>
            </a></li>
            <li><a href="/runs">
                <span class="ql-title">"Browse runs"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Every run is saved with all iterations, critic scores, and final artifacts. Compare side-by-side."</span>
            </a></li>
            <li><a href="/examples">
                <span class="ql-title">"Reference pool"<span class="ql-arrow">"→"</span></span>
                <span class="ql-desc">"Cached PaperBananaBench items used as in-context examples to ground the agents."</span>
            </a></li>
        </ul>

        <h2>"Glossary"</h2>
        <div class="card">
            <p class="muted">"Terms you'll see across the forms:"</p>
            <dl class="glossary">
                <dt>"VLM"</dt>
                <dd>"Vision-Language Model. Plans the diagram and critiques renders. e.g. Claude Sonnet 4, Gemini 2.5, Qwen2.5-VL via Ollama."</dd>
                <dt>"Image-gen"</dt>
                <dd>"The model that actually paints pixels. Gemini Direct (cloud), mflux (local Apple Silicon), or matplotlib (plots)."</dd>
                <dt>"Caption"</dt>
                <dd>"The figure caption that will appear in the paper. The Planner uses it as the primary intent signal."</dd>
                <dt>"Reference IDs"</dt>
                <dd>"Comma-separated PaperBananaBench item ids (e.g. "<code class="kbd">"ref_25"</code>") used as in-context examples for grounding."</dd>
                <dt>"Critic rounds"</dt>
                <dd>"Max iterations the critic loop runs. 0 = single shot. 2-3 = typical. More rounds = better quality, more cost/time."</dd>
                <dt>"Exp mode"</dt>
                <dd>"Which agents fire. "<code class="kbd">"vanilla"</code>" = single shot, no critique. "<code class="kbd">"dev_full"</code>" = planner+stylist+critic. "<code class="kbd">"auto_refine"</code>" = iterate until score plateaus."</dd>
            </dl>
        </div>

        <h2>"First-time setup"</h2>
        <div class="card">
            <ol class="step-list">
                <li>"Open "<a href="/settings">"Settings"</a>" and pick your VLM + image-gen providers. The page checks what's installed and surfaces install hints for anything missing."</li>
                <li>"Paste API keys for cloud providers (Anthropic / OpenAI / Gemini). Keys are written to the OS keyring, never to disk."</li>
                <li>"Run a smoke test from "<a href="/diagram">"/diagram"</a>" — every form has a "<strong>"Load example"</strong>" button that prefills realistic inputs."</li>
            </ol>
        </div>

        <h2 style="margin-top:36px">"Hydration sanity check"</h2>
        <div class="card">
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

const DIAGRAM_EXAMPLE_METHOD: &str = "We propose Sparse Mixture-of-Experts Attention (SMoE-A), a drop-in replacement for the standard multi-head attention block. Each query token routes through a top-k gating network to one of E expert attention heads (E=64, k=2). Experts share key/value projections but specialize the query projection. A load-balancing auxiliary loss (coefficient 0.01) prevents expert collapse. We train on 300B tokens of CommonCrawl with a 4096-token context window using AdamW (lr=3e-4, beta2=0.95).";

const DIAGRAM_EXAMPLE_CAPTION: &str = "SMoE-A architecture: queries route through a top-k gate to expert attention heads with shared K/V and specialized Q.";

#[component]
pub fn DiagramForm() -> impl IntoView {
    let example_method = RwSignal::new(String::new());
    let example_caption = RwSignal::new(String::new());
    let load_example = move |_| {
        example_method.set(DIAGRAM_EXAMPLE_METHOD.into());
        example_caption.set(DIAGRAM_EXAMPLE_CAPTION.into());
    };
    view! {
        <h1>"Generate diagram"</h1>
        <p class="lede">"Drop in a methodology section. The Planner drafts, the Visualizer renders, the Critic scores, the Stylist polishes — iterating until the diagram clears the bar."</p>

        <div class="callout">
            <strong>"How a diagram run works"</strong>
            <ol class="step-list">
                <li>"You paste a methodology paragraph and a one-sentence caption describing the figure you want."</li>
                <li>"Optionally add reference IDs from "<a href="/examples">"the example pool"</a>" — these get embedded in the prompt as in-context grounding so the diagram looks like papers in that family."</li>
                <li>"PaperPrism plans the diagram, renders, scores against the NeurIPS rubric (clarity, layout, typography, color, hierarchy), and re-renders until it stops improving."</li>
            </ol>
        </div>

        <div class="card">
            <form id="f">
                <div>
                    <label for="method_text">"Methodology section"</label>
                    <span class="field-help">"The full methodology paragraph from the paper. The Planner extracts entities, flow, and structure from this. ~150-400 words is the sweet spot."</span>
                    <textarea id="method_text" name="method_text"
                        placeholder="We propose a transformer variant where each attention head learns…"
                        on:input=move |ev| example_method.set(event_target_value(&ev))
                        prop:value=move || example_method.get()
                    ></textarea>
                </div>
                <div>
                    <label for="caption">"Figure caption"</label>
                    <span class="field-help">"One-sentence caption that will appear in the paper. The Planner uses this as the primary intent signal."</span>
                    <input id="caption" name="caption"
                        placeholder="Architecture overview: top-k expert routing with shared K/V projections."
                        on:input=move |ev| example_caption.set(event_target_value(&ev))
                        prop:value=move || example_caption.get()
                    />
                </div>
                <div class="row">
                    <div>
                        <label for="exp_mode">"Agent stack"</label>
                        <span class="field-help">"Which agents fire. Use "<strong>"dev_full"</strong>" for normal runs."</span>
                        <select id="exp_mode" name="exp_mode">
                            <option value="dev_full">"Full stack — Planner + Visualizer + Critic + Stylist (recommended)"</option>
                            <option value="dev_planner_critic">"Planner + Critic — no Stylist polish pass"</option>
                            <option value="dev_planner">"Planner only — diagram description, no rendering"</option>
                            <option value="auto_refine">"Auto-refine — iterate until score plateaus"</option>
                            <option value="vanilla">"Vanilla — single-shot, no critique loop"</option>
                        </select>
                    </div>
                    <div>
                        <label for="max_critic_rounds">"Max critic rounds"</label>
                        <span class="field-help">"0 = single shot. 2-3 = typical. Higher = better quality at higher cost."</span>
                        <input id="max_critic_rounds" name="max_critic_rounds" type="number" value="2" min="0" max="8"/>
                    </div>
                </div>
                <div>
                    <label for="reference_ids">"Reference IDs (optional)"</label>
                    <span class="field-help">
                        "Comma-separated PaperBananaBench item ids to use as in-context examples. "
                        <a href="/examples">"Browse the pool"</a>" to find relevant references. Example: "
                        <code class="kbd">"ref_25, ref_88"</code>"."
                    </span>
                    <input id="reference_ids" name="reference_ids" placeholder="ref_25, ref_88"/>
                </div>
                <div>
                    <button type="submit">"Run"</button>
                    <button type="button" class="ghost example-btn" on:click=load_example>"Load example"</button>
                </div>
            </form>
        </div>
        <div class="card" id="status" style="display:none">
            <h2>"Run progress"</h2>
            <div id="run-id" class="muted"></div>
            <div id="events"></div>
        </div>
    }
}

const PLOT_EXAMPLE_INTENT: &str = "Grouped bar chart comparing top-1 accuracy of three model sizes (small / medium / large) across four datasets (ImageNet, COCO, ADE20K, Cityscapes). Y axis 0-100, error bars from 3 seeds, color-coded by model size with a legend in the upper right.";

const PLOT_EXAMPLE_CODE: &str = "import matplotlib.pyplot as plt\nimport numpy as np\n\ndatasets = ['ImageNet', 'COCO', 'ADE20K', 'Cityscapes']\nsmall = [72.4, 41.2, 47.8, 78.1]\nmedium = [78.9, 47.5, 53.2, 81.4]\nlarge = [82.7, 52.1, 57.6, 83.9]\nx = np.arange(len(datasets))\nw = 0.27\nfig, ax = plt.subplots(figsize=(7, 4))\nax.bar(x - w, small, w, label='Small (110M)')\nax.bar(x,     medium, w, label='Medium (340M)')\nax.bar(x + w, large, w, label='Large (1.3B)')\nax.set_xticks(x); ax.set_xticklabels(datasets)\nax.set_ylabel('Top-1 accuracy (%)'); ax.set_ylim(0, 100)\nax.legend(loc='upper right'); ax.spines[['top','right']].set_visible(False)\nplt.tight_layout()";

#[component]
pub fn PlotForm() -> impl IntoView {
    let intent = RwSignal::new(String::new());
    let code = RwSignal::new(String::new());
    let load_example = move |_| {
        intent.set(PLOT_EXAMPLE_INTENT.into());
        code.set(PLOT_EXAMPLE_CODE.into());
    };
    view! {
        <h1>"Generate plot"</h1>
        <p class="lede">"Describe the chart in plain English (planner draws it), or paste matplotlib code directly (Stylist + Critic polish it). Either way, you get a NeurIPS-ready figure."</p>

        <div class="callout">
            <strong>"Two paths"</strong>
            <ol class="step-list">
                <li><strong>"Visual intent only"</strong>": describe the plot in words. Best when you have raw numbers and want the agent to pick the right chart type, axes, colors, layout."</li>
                <li><strong>"Paste matplotlib code"</strong>": you already have working code, just want a Stylist + Critic polish pass against the NeurIPS guide. Faster, deterministic, no VLM calls."</li>
                <li>"You can combine: paste code "<em>"and"</em>" describe intent — the Stylist will use the description to guide its restyling."</li>
            </ol>
        </div>

        <div class="card">
            <form id="f">
                <div>
                    <label for="visual_intent">"Visual intent"</label>
                    <span class="field-help">"Describe the chart you want. Mention chart type, axes, units, color logic, legend position, and any annotations. Required unless you paste plot code."</span>
                    <textarea id="visual_intent" name="visual_intent"
                        placeholder="Line chart of validation loss vs training step, log-x axis, three runs (seed 0/1/2) with shaded standard error band, x range 0-100k steps."
                        on:input=move |ev| intent.set(event_target_value(&ev))
                        prop:value=move || intent.get()
                    ></textarea>
                </div>
                <div class="row">
                    <div>
                        <label for="exp_mode">"Agent stack"</label>
                        <span class="field-help">"For pasted code use "<strong>"dev_planner_stylist"</strong>" (skip planning)."</span>
                        <select id="exp_mode" name="exp_mode">
                            <option value="dev_planner_stylist">"Planner + Stylist — recommended for plots"</option>
                            <option value="dev_full">"Full stack — Planner + Stylist + Critic"</option>
                            <option value="auto_refine">"Auto-refine — iterate until score plateaus"</option>
                        </select>
                    </div>
                    <div>
                        <label for="max_critic_rounds">"Max critic rounds"</label>
                        <span class="field-help">"Plots usually converge in 1-2 rounds."</span>
                        <input id="max_critic_rounds" name="max_critic_rounds" type="number" value="1" min="0" max="8"/>
                    </div>
                </div>
                <div>
                    <label for="plot_code">"Plot code (optional)"</label>
                    <span class="field-help">"Paste matplotlib Python here to bypass the VLM and run only the Stylist + Critic pass. The current Python interpreter on PATH executes the code; "<code class="kbd">"plt.show()"</code>" is intercepted, output is captured."</span>
                    <textarea id="plot_code" name="plot_code"
                        placeholder="import matplotlib.pyplot as plt&#10;fig, ax = plt.subplots()&#10;ax.plot([1,2,3], [4,5,6])"
                        on:input=move |ev| code.set(event_target_value(&ev))
                        prop:value=move || code.get()
                        style="min-height:200px"
                    ></textarea>
                </div>
                <div>
                    <button type="submit">"Run"</button>
                    <button type="button" class="ghost example-btn" on:click=load_example>"Load example"</button>
                </div>
            </form>
        </div>
    }
}

const BATCH_EXAMPLE_MANIFEST: &str = r#"# Manifest example: regenerate three figures from one paper.
# `defaults` apply to every item unless overridden.

defaults:
  task: diagram                # diagram | plot
  exp_mode: dev_full           # full agent stack
  max_critic_rounds: 2
  vlm:
    provider: anthropic        # anthropic | openai | gemini_direct | ollama | shimmy | openrouter
    model: claude-sonnet-4-6
  image_gen:
    provider: gemini_direct    # gemini_direct | mflux | gemini_vertex | fake
    model: imagen-4

items:
  - id: figure_1_architecture
    caption: "SMoE-A architecture: top-k expert routing with shared K/V."
    method_text_path: ./paper/sec_method.md   # or method_text: "..." inline

  - id: figure_2_training_curve
    task: plot
    caption: "Training loss across three model sizes."
    visual_intent: "Three-line plot, log-x training step vs. validation loss, color-coded by model size."

  - id: figure_3_ablation
    task: plot
    caption: "Effect of expert count E on top-1 accuracy."
    csv_path: ./data/ablation.csv
    visual_intent: "Bar chart with error bars, x = E (8/16/32/64), y = top-1 accuracy."
"#;

#[component]
pub fn BatchForm() -> impl IntoView {
    let manifest = RwSignal::new(String::new());
    let load_example = move |_| {
        manifest.set(BATCH_EXAMPLE_MANIFEST.into());
    };
    view! {
        <h1>"Batch run"</h1>
        <p class="lede">"Fan out across many figures from a single YAML manifest. Common case: regenerate every diagram + plot in a paper after the methodology rewrites."</p>

        <div class="callout">
            <strong>"Manifest schema"</strong>
            <ol class="step-list">
                <li><code class="kbd">"defaults"</code>": providers, models, exp_mode, critic rounds — applied to every item that doesn't override them."</li>
                <li><code class="kbd">"items[]"</code>": one entry per figure. Each needs an "<code class="kbd">"id"</code>" (used as the run sub-folder) and a "<code class="kbd">"caption"</code>". Add "<code class="kbd">"method_text"</code>" or "<code class="kbd">"method_text_path"</code>" for diagrams; "<code class="kbd">"visual_intent"</code>" or "<code class="kbd">"plot_code"</code>" for plots; "<code class="kbd">"csv_path"</code>" for plots backed by data."</li>
                <li>"Items run in parallel (concurrency 4 by default). Each writes to "<code class="kbd">"~/.paperprism/runs/&lt;run-id&gt;/items/&lt;item-id&gt;/"</code>"."</li>
            </ol>
        </div>

        <div class="card">
            <div id="dz" class="dropzone">"Drop a manifest YAML or JSON file here, or paste below."</div>
            <form id="bf" style="margin-top:14px">
                <label for="manifest">"Manifest"</label>
                <span class="field-help">"YAML or JSON. Click "<strong>"Load example"</strong>" for a fully-filled manifest you can edit."</span>
                <textarea id="manifest" name="manifest"
                    placeholder="defaults:&#10;  task: diagram&#10;  exp_mode: dev_full&#10;items:&#10;  - id: figure_1&#10;    caption: …&#10;    method_text: …"
                    style="min-height:240px"
                    on:input=move |ev| manifest.set(event_target_value(&ev))
                    prop:value=move || manifest.get()
                ></textarea>
                <div>
                    <button type="submit">"Run batch"</button>
                    <button type="button" class="ghost example-btn" on:click=load_example>"Load example"</button>
                </div>
            </form>
        </div>
    }
}

#[component]
pub fn PolishForm() -> impl IntoView {
    view! {
        <h1>"Polish existing diagram"</h1>
        <p class="lede">"Already have a figure? The Stylist + Critic critique it against the NeurIPS 2025 style guide and emit a revised description plus suggested fixes — without re-rendering from scratch."</p>

        <div class="callout">
            <strong>"When to use Polish vs. Diagram"</strong>
            <ol class="step-list">
                <li><strong>"Polish"</strong>": you have a hand-drawn or previously-generated diagram and want feedback. Output: a critique report + revised description (no new image)."</li>
                <li><strong>"Diagram"</strong>": you want a brand-new image from scratch. Output: an image plus the iteration log."</li>
                <li>"Polish is cheaper (no image-gen calls) and useful for "<em>"tightening"</em>" an existing figure before submission."</li>
            </ol>
        </div>

        <div class="card">
            <form id="pf">
                <div>
                    <label for="image_path">"Image path"</label>
                    <span class="field-help">"Absolute path to a local PNG or JPG on the machine running paperprism. PaperPrism reads the bytes directly — file stays on disk."</span>
                    <input id="image_path" name="image_path" placeholder="/Users/you/figures/architecture.png"/>
                </div>
                <div>
                    <label for="method_text">"Methodology / context"</label>
                    <span class="field-help">"What the figure illustrates. Helps the Critic judge whether the diagram actually communicates the claim."</span>
                    <textarea id="method_text" name="method_text" placeholder="The figure shows the routing path of a top-k expert gate where queries…"></textarea>
                </div>
                <div>
                    <label for="caption">"Caption"</label>
                    <span class="field-help">"The caption as it will appear in the paper."</span>
                    <input id="caption" name="caption" placeholder="Architecture overview: top-k expert routing with shared K/V projections."/>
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
        <p class="lede">"PaperBananaBench is a cached collection of methodology+caption+figure triples from real papers. Pick a few that look like the figure you're trying to make — paperprism passes them as in-context examples to the Planner."</p>

        <div class="callout">
            <strong>"How references shape the output"</strong>
            <ol class="step-list">
                <li>"Filter the pool by keyword (e.g. "<code class="kbd">"attention"</code>", "<code class="kbd">"ablation"</code>") to find figures with a similar visual style."</li>
                <li>"Click items to add their IDs to the picked list. 2-4 references is the sweet spot — more than that overflows the prompt budget."</li>
                <li>"Copy the picked IDs and paste them into the "<a href="/diagram">"Diagram"</a>" or "<a href="/plot">"Plot"</a>" form's "<strong>"Reference IDs"</strong>" field."</li>
            </ol>
        </div>

        <div class="card">
            <div class="row" style="margin-bottom:14px">
                <button class="ghost" type="button">"Diagram pool"</button>
                <button class="ghost" type="button">"Plot pool"</button>
            </div>
            <div>
                <label for="filter">"Filter by keyword"</label>
                <span class="field-help">"Substring match against the cached methodology + caption text."</span>
                <input id="filter" placeholder="attention, mixture-of-experts, ablation…"/>
            </div>
            <div id="picked" class="muted" style="margin-top:10px">"Picked: 0"</div>
            <div style="margin-top:10px">
                <label for="picked-ids">"Picked IDs (copy into the Diagram or Plot form)"</label>
                <textarea id="picked-ids" readonly placeholder="ref_25, ref_88"></textarea>
            </div>
            <div id="examples" class="iters"></div>
        </div>

        <div class="card">
            <h3>"No items yet?"</h3>
            <p class="muted">"Cache the bench locally with the CLI:"</p>
            <pre class="tag" style="display:block;padding:10px 12px;white-space:pre-wrap">"paperprism bench fetch"</pre>
            <p class="muted" style="margin-top:8px">"Default destination: "<code class="kbd">"~/.paperprism/bench/"</code>". Re-run after a fresh install."</p>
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
    let mflux = RwSignal::<paperprism_core::MfluxOptions>::new(Default::default());

    let (keys, set_keys) = signal::<Vec<(String, bool)>>(vec![]);
    let (status, set_status) = signal::<Option<(bool, String)>>(None);
    let system = RwSignal::<Option<crate::dto::SystemInfo>>::new(None);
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
                        mflux,
                    );
                    set_raw_config.set(cfg);
                }
                if let Ok(ks) =
                    crate::web_fetch::get_json::<Vec<crate::dto::KeyEntry>>("/api/keys").await
                {
                    set_keys.set(ks.into_iter().map(|k| (k.provider, k.present)).collect());
                }
                if let Ok(sys) =
                    crate::web_fetch::get_json::<crate::dto::SystemInfo>("/api/system").await
                {
                    system.set(Some(sys));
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
                &mflux.get_untracked(),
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
            mflux,
        );
        let _ = (set_status, set_raw_config);
    };

    view! {
        <h1>"Settings"</h1>
        <p class="lede">"Configure providers, models, and API keys. Config is written to ~/.paperprism/config.toml. Keys are stored in the OS keyring — never in the config file."</p>

        <div class="callout">
            <strong>"PaperPrism uses two models per run"</strong>
            <ol class="step-list">
                <li><strong>"VLM"</strong>" (vision-language model): plans the diagram and critiques renders. Needs vision + text. Examples: Claude Sonnet 4.6, Gemini 2.5 Pro, GPT-4o, Qwen2.5-VL via Ollama."</li>
                <li><strong>"Image-gen"</strong>": paints the actual pixels. Examples: Gemini Direct (cloud, fast), mflux (local, Apple Silicon), or "<code class="kbd">"fake"</code>" (dev/test only)."</li>
                <li>"Pick whichever combo matches your budget + privacy needs. Local-only path: Ollama + mflux. Cloud-only: Anthropic + Gemini Direct. Mix freely."</li>
            </ol>
        </div>

        {move || status.get().map(|(ok, msg)| view! {
            <div class=move || if ok { "status-ok" } else { "status-err" }>{msg}</div>
        })}

        <h2>"Models"</h2>
        <div class="card">
            <p class="muted" style="margin-bottom:14px">"Disabled options are providers that aren't installed or reachable. The "<a href="#" onclick="location.reload(); return false;">"reload after start"</a>" of Ollama / Shimmy to refresh availability."</p>
            <div class="row">
                <div>
                    <label for="vlm_provider">"VLM provider"</label>
                    <span class="field-help">"Plans + critiques. Greyed-out providers aren't installed or aren't reachable on this machine."</span>
                    <select id="vlm_provider"
                        on:change=move |ev| set_vlm_provider.set(event_target_value(&ev))
                        prop:value=move || vlm_provider.get()
                    >
                        {render_provider_options(vlm_provider, Role::Vlm, system)}
                    </select>
                </div>
                <div>
                    <label for="vlm_model">"VLM model"</label>
                    <span class="field-help">"For Ollama/Shimmy, autocomplete suggests models you have installed. For cloud providers, type the model id (e.g. "<code class="kbd">"claude-sonnet-4-6"</code>", "<code class="kbd">"gemini-2.5-pro"</code>")."</span>
                    <input id="vlm_model" type="text" list="vlm_model_list"
                        on:input=move |ev| set_vlm_model.set(event_target_value(&ev))
                        prop:value=vlm_model
                    />
                    <datalist id="vlm_model_list">
                        {move || render_model_datalist(vlm_provider.get(), system)}
                    </datalist>
                </div>
            </div>
            <div class="row">
                <div>
                    <label for="img_provider">"Image-gen provider"</label>
                    <span class="field-help">"Renders the diagram. MFlux is image-only, so its 'model' field is the variant — picked below."</span>
                    <select id="img_provider"
                        on:change=move |ev| set_img_provider.set(event_target_value(&ev))
                        prop:value=move || img_provider.get()
                    >
                        {render_provider_options(img_provider, Role::Image, system)}
                    </select>
                </div>
                <div class:hidden=move || img_provider.get() == "mflux">
                    <label for="img_model">"Image model"</label>
                    <span class="field-help">"e.g. "<code class="kbd">"imagen-4"</code>" (Gemini Direct). Hidden when MFlux is picked — the variant slug below acts as the model."</span>
                    <input id="img_model" type="text" list="img_model_list"
                        on:input=move |ev| set_img_model.set(event_target_value(&ev))
                        prop:value=img_model
                    />
                    <datalist id="img_model_list">
                        {move || render_model_datalist(img_provider.get(), system)}
                    </datalist>
                </div>
            </div>
            {move || render_install_hint(vlm_provider.get(), system)}
            {move || render_install_hint(img_provider.get(), system)}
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

            {render_mflux_block(mflux, img_provider, system)}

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

#[derive(Clone, Copy)]
enum Role {
    Vlm,
    Image,
}

/// Populate a `<datalist>` of installed model ids for ollama / shimmy from
/// the system probe. Returns empty for providers we don't enumerate.
fn render_model_datalist(
    provider: String,
    system: RwSignal<Option<crate::dto::SystemInfo>>,
) -> impl IntoView {
    let probe = system
        .get()
        .as_ref()
        .and_then(|s| s.providers.iter().find(|p| p.provider == provider).cloned());
    let models: Vec<String> = match probe {
        Some(p) if matches!(p.provider.as_str(), "ollama" | "shimmy") => p.models,
        _ => Vec::new(),
    };
    models
        .into_iter()
        .map(|m| view! { <option value=m></option> })
        .collect_view()
}

/// Render an inline help banner for the active provider when it isn't
/// available, or when there's an install hint worth surfacing.
fn render_install_hint(
    provider: String,
    system: RwSignal<Option<crate::dto::SystemInfo>>,
) -> impl IntoView {
    let probe = system
        .get()
        .as_ref()
        .and_then(|s| s.providers.iter().find(|p| p.provider == provider).cloned());
    let Some(p) = probe else {
        return view! { <span></span> }.into_any();
    };
    if p.available && !p.models.is_empty() && matches!(p.provider.as_str(), "ollama" | "shimmy") {
        let count = p.models.len();
        return view! {
            <p class="muted" style="margin-top:8px">
                {format!("✓ {provider} reachable — {count} model(s) available.")}
            </p>
        }
        .into_any();
    }
    if !p.available {
        return view! {
            <div class="status-err" style="margin-top:10px">
                <strong>{format!("{provider} not available")}</strong>
                {p.reason.map(|r| view! { <div>{r}</div> })}
                {p.install_hint.map(|h| view! { <div class="muted" style="margin-top:6px">{h}</div> })}
            </div>
        }
        .into_any();
    }
    view! { <span></span> }.into_any()
}

/// Render the MFlux endpoint block: variant `<select>` + per-variant
/// conditional fields driven by `MfluxVariant::caps()`. Hidden as a whole
/// when image-gen isn't MFlux.
fn render_mflux_block(
    mflux: RwSignal<paperprism_core::MfluxOptions>,
    img_provider: ReadSignal<String>,
    system: RwSignal<Option<crate::dto::SystemInfo>>,
) -> impl IntoView {
    use paperprism_core::MfluxVariant;

    // Set of mflux variant slugs whose binary is on PATH (from system probe).
    let installed_variants = move || -> std::collections::HashSet<String> {
        system
            .get()
            .as_ref()
            .and_then(|s| s.providers.iter().find(|p| p.provider == "mflux"))
            .map(|p| p.models.iter().cloned().collect())
            .unwrap_or_default()
    };

    let current_variant = move || {
        mflux
            .get()
            .variant
            .as_deref()
            .and_then(|s| s.parse::<MfluxVariant>().ok())
            .unwrap_or_default()
    };
    let caps = move || current_variant().caps();

    // Helpers that bind <input> to a single MfluxOptions field.
    let set_str_field =
        |get_field: fn(&paperprism_core::MfluxOptions) -> String,
         set_field: fn(&mut paperprism_core::MfluxOptions, String)| {
            let _ = (get_field, set_field);
        };
    let _ = set_str_field;

    view! {
        <div class="endpoint-block"
            class:hidden=move || img_provider.get() != "mflux"
        >
            <h3>"MFlux"</h3>
            <p class="muted">
                "Apple Silicon only. Each variant ships its own console_script — install with "
                <code class="tag">"pip install mflux"</code>" and ensure the binaries are on PATH "
                "(or set a binary directory below)."
            </p>

            <div class="row">
                <div>
                    <label for="mflux_variant">"Variant"</label>
                    <select id="mflux_variant"
                        on:change=move |ev| {
                            let s = event_target_value(&ev);
                            mflux.update(|m| {
                                m.variant = Some(s.clone());
                                // Reset variant-specific fields whose caps drop to false.
                                let new_v: MfluxVariant = s.parse().unwrap_or_default();
                                let c = new_v.caps();
                                if !c.takes_negative_prompt { m.negative_prompt = None; }
                                if !c.takes_lora { m.lora_paths.clear(); m.lora_scales.clear(); }
                                if !c.takes_resolution { m.resolution = None; }
                                if !c.takes_softness { m.softness = None; }
                                if !c.takes_low_ram { m.low_ram = None; }
                                if !c.takes_mlx_cache_limit { m.mlx_cache_limit_gb = None; }
                                if !c.takes_prompt_file { m.prompt_file = None; }
                                if !c.takes_metadata { m.metadata = None; }
                                if !c.takes_mask { m.mask_path = None; }
                                if !c.takes_dimensions { m.width = None; m.height = None; }
                                if !c.takes_steps { m.steps = None; }
                                if !c.takes_guidance { m.guidance = None; }
                                if !c.takes_quantize { m.quantize = None; }
                            });
                        }
                        prop:value=move || mflux.get().variant.unwrap_or_else(|| MfluxVariant::default().slug().into())
                    >
                        {MfluxVariant::ALL.iter().copied().map(|v| {
                            let slug = v.slug();
                            let label = v.label();
                            let size = v.caps().approx_size_gb;
                            let is_sel = move || {
                                mflux.get().variant.as_deref().unwrap_or("flux1") == slug
                            };
                            let dyn_disabled = move || {
                                let inst = installed_variants();
                                !inst.is_empty() && !inst.contains(slug)
                            };
                            let dyn_label = move || {
                                let inst = installed_variants();
                                let installed = inst.is_empty() || inst.contains(slug);
                                let suffix = if installed { "" } else { " — not installed" };
                                match size {
                                    Some(gb) => format!("{label} (~{gb} GB){suffix}"),
                                    None => format!("{label}{suffix}"),
                                }
                            };
                            view! { <option value=slug selected=is_sel disabled=dyn_disabled>{dyn_label}</option> }
                        }).collect_view()}
                    </select>
                </div>
                <div>
                    <label for="mflux_bin_dir">"Binary directory (optional)"</label>
                    <input id="mflux_bin_dir" type="text"
                        placeholder="leave blank to use PATH"
                        on:input=move |ev| {
                            let v = event_target_value(&ev);
                            mflux.update(|m| m.bin_dir = if v.is_empty() { None } else { Some(v) });
                        }
                        prop:value=move || mflux.get().bin_dir.unwrap_or_default()
                    />
                </div>
            </div>

            <p class="muted" style="margin:10px 0 4px">
                "Resolved binary: "<code class="tag">{move || {
                    let opts = mflux.get();
                    let v = current_variant();
                    let bin = v.caps().binary;
                    match opts.bin_dir.as_deref() {
                        Some(d) if !d.is_empty() => format!("{d}/{bin}"),
                        _ => bin.to_string(),
                    }
                }}</code>
            </p>

            // Sampling block — steps / guidance / quantize / negative-prompt
            <div class:hidden=move || {
                let c = caps();
                !(c.takes_steps || c.takes_guidance || c.takes_quantize || c.takes_negative_prompt)
            }>
                <div class="row" style="margin-top:10px">
                    <div class:hidden=move || !caps().takes_steps>
                        <label for="mflux_steps">{move || format!("Steps (default {})", caps().default_steps.unwrap_or(0))}</label>
                        <input id="mflux_steps" type="number" min="1" max="200"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.steps = v.parse().ok());
                            }
                            prop:value=move || mflux.get().steps.map(|s| s.to_string()).unwrap_or_default()
                        />
                    </div>
                    <div class:hidden=move || !caps().takes_guidance>
                        <label for="mflux_guidance">{move || format!("Guidance (default {:?})", caps().default_guidance)}</label>
                        <input id="mflux_guidance" type="number" step="0.1"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.guidance = v.parse().ok());
                            }
                            prop:value=move || mflux.get().guidance.map(|g| g.to_string()).unwrap_or_default()
                        />
                    </div>
                    <div class:hidden=move || !caps().takes_quantize>
                        <label for="mflux_quantize">"Quantize (4 or 8)"</label>
                        <input id="mflux_quantize" type="number" min="2" max="8"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.quantize = v.parse().ok());
                            }
                            prop:value=move || mflux.get().quantize.map(|q| q.to_string()).unwrap_or_default()
                        />
                    </div>
                </div>
                <div class:hidden=move || !caps().takes_negative_prompt>
                    <label for="mflux_neg">"Negative prompt"</label>
                    <input id="mflux_neg" type="text"
                        on:input=move |ev| {
                            let v = event_target_value(&ev);
                            mflux.update(|m| m.negative_prompt = if v.is_empty() { None } else { Some(v) });
                        }
                        prop:value=move || mflux.get().negative_prompt.unwrap_or_default()
                    />
                </div>
            </div>

            // Dimensions block
            <div class:hidden=move || !caps().takes_dimensions>
                <div class="row" style="margin-top:10px">
                    <div>
                        <label for="mflux_width">"Width"</label>
                        <input id="mflux_width" type="number" min="64" max="4096"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.width = v.parse().ok());
                            }
                            prop:value=move || mflux.get().width.map(|w| w.to_string()).unwrap_or_default()
                        />
                    </div>
                    <div>
                        <label for="mflux_height">"Height"</label>
                        <input id="mflux_height" type="number" min="64" max="4096"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.height = v.parse().ok());
                            }
                            prop:value=move || mflux.get().height.map(|h| h.to_string()).unwrap_or_default()
                        />
                    </div>
                </div>
            </div>

            // LoRA block — single textarea, "path scale" per line
            <div class:hidden=move || !caps().takes_lora>
                <label for="mflux_lora">"LoRA adapters (one per line: path scale)"</label>
                <textarea id="mflux_lora" rows="3" placeholder="path/to/adapter.safetensors 0.5"
                    on:input=move |ev| {
                        let v = event_target_value(&ev);
                        let mut paths = Vec::new();
                        let mut scales = Vec::new();
                        for line in v.lines() {
                            let line = line.trim();
                            if line.is_empty() { continue; }
                            let mut it = line.split_whitespace();
                            if let Some(p) = it.next() {
                                paths.push(p.to_string());
                                let s = it.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.5);
                                scales.push(s);
                            }
                        }
                        mflux.update(|m| { m.lora_paths = paths; m.lora_scales = scales; });
                    }
                    prop:value=move || {
                        let m = mflux.get();
                        let mut s = String::new();
                        for (i, p) in m.lora_paths.iter().enumerate() {
                            if i > 0 { s.push('\n'); }
                            s.push_str(p);
                            if let Some(scale) = m.lora_scales.get(i) {
                                s.push(' ');
                                s.push_str(&scale.to_string());
                            }
                        }
                        s
                    }
                ></textarea>
            </div>

            // Upscale-specific block (seedvr2)
            <div class:hidden=move || !caps().takes_resolution>
                <div class="row" style="margin-top:10px">
                    <div>
                        <label for="mflux_res">"Resolution (e.g. 2x or 1080)"</label>
                        <input id="mflux_res" type="text"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.resolution = if v.is_empty() { None } else { Some(v) });
                            }
                            prop:value=move || mflux.get().resolution.unwrap_or_default()
                        />
                    </div>
                    <div class:hidden=move || !caps().takes_softness>
                        <label for="mflux_softness">"Softness (0.0–1.0)"</label>
                        <input id="mflux_softness" type="number" step="0.1" min="0" max="1"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.softness = v.parse().ok());
                            }
                            prop:value=move || mflux.get().softness.map(|s| s.to_string()).unwrap_or_default()
                        />
                    </div>
                    <div class:hidden=move || !caps().takes_mlx_cache_limit>
                        <label for="mflux_cache">"MLX cache limit (GB)"</label>
                        <input id="mflux_cache" type="number" min="1"
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                mflux.update(|m| m.mlx_cache_limit_gb = v.parse().ok());
                            }
                            prop:value=move || mflux.get().mlx_cache_limit_gb.map(|c| c.to_string()).unwrap_or_default()
                        />
                    </div>
                </div>
                <label class:hidden=move || !caps().takes_low_ram style="margin-top:10px;display:flex;align-items:center;gap:8px">
                    <input type="checkbox"
                        on:change=move |ev| {
                            let checked = event_target_checked(&ev);
                            mflux.update(|m| m.low_ram = if checked { Some(true) } else { None });
                        }
                        prop:checked=move || mflux.get().low_ram.unwrap_or(false)
                        style="width:auto"
                    />
                    "Low-RAM mode"
                </label>
            </div>

            // FIBO-specific block (prompt-file + metadata)
            <div class:hidden=move || !(caps().takes_prompt_file || caps().takes_metadata)>
                <div class:hidden=move || !caps().takes_prompt_file style="margin-top:10px">
                    <label for="mflux_pfile">"Prompt file (JSON)"</label>
                    <input id="mflux_pfile" type="text"
                        on:input=move |ev| {
                            let v = event_target_value(&ev);
                            mflux.update(|m| m.prompt_file = if v.is_empty() { None } else { Some(v) });
                        }
                        prop:value=move || mflux.get().prompt_file.unwrap_or_default()
                    />
                </div>
                <label class:hidden=move || !caps().takes_metadata style="margin-top:10px;display:flex;align-items:center;gap:8px">
                    <input type="checkbox"
                        on:change=move |ev| {
                            let checked = event_target_checked(&ev);
                            mflux.update(|m| m.metadata = if checked { Some(true) } else { None });
                        }
                        prop:checked=move || mflux.get().metadata.unwrap_or(false)
                        style="width:auto"
                    />
                    "Save metadata.json alongside output"
                </label>
            </div>

            // Edit-mask path (fibo-edit)
            <div class:hidden=move || !caps().takes_mask style="margin-top:10px">
                <label for="mflux_mask">"Mask image path (localized edit)"</label>
                <input id="mflux_mask" type="text"
                    on:input=move |ev| {
                        let v = event_target_value(&ev);
                        mflux.update(|m| m.mask_path = if v.is_empty() { None } else { Some(v) });
                    }
                    prop:value=move || mflux.get().mask_path.unwrap_or_default()
                />
            </div>

            <div class:hidden=move || !caps().takes_refs style="margin-top:10px">
                <p class="muted">"This variant takes input image(s). Reference images come from the run, not from settings."</p>
            </div>
        </div>
    }
}

fn render_provider_options(
    selected: ReadSignal<String>,
    role: Role,
    system: RwSignal<Option<crate::dto::SystemInfo>>,
) -> impl IntoView {
    PROVIDERS
        .iter()
        .map(|(name, label)| {
            let name_s: &'static str = name;
            let label_s: &'static str = label;
            let role_disabled = match role {
                Role::Vlm => !supports_vlm(name_s),
                Role::Image => !supports_image(name_s),
            };
            let is_selected = move || selected.get() == name_s;
            // Reactive label/disabled based on /api/system availability.
            let dyn_disabled = move || {
                role_disabled
                    || system
                        .get()
                        .as_ref()
                        .and_then(|s| s.providers.iter().find(|p| p.provider == name_s))
                        .map(|p| !p.available)
                        .unwrap_or(false)
            };
            let dyn_label = move || {
                if role_disabled {
                    return label_s.to_string();
                }
                match system
                    .get()
                    .as_ref()
                    .and_then(|s| s.providers.iter().find(|p| p.provider == name_s).cloned())
                {
                    Some(p) if !p.available => format!("{label_s} — not available"),
                    _ => label_s.to_string(),
                }
            };
            view! {
                <option value=name_s disabled=dyn_disabled selected=is_selected>
                    {dyn_label}
                </option>
            }
        })
        .collect_view()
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
    mflux: leptos::prelude::RwSignal<paperprism_core::MfluxOptions>,
) {
    use leptos::prelude::{Set, Update};
    let s = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
    if let Some(v) = cfg.pointer("/vlm/provider") {
        set_vlm_provider.set(s(v));
    }
    if let Some(v) = cfg.pointer("/vlm/model") {
        set_vlm_model.set(s(v));
    }
    if let Some(v) = cfg.pointer("/image_gen/provider") {
        set_img_provider.set(s(v));
    }
    if let Some(v) = cfg.pointer("/image_gen/model") {
        set_img_model.set(s(v));
    }
    if let Some(v) = cfg.pointer("/providers/ollama/base_url") {
        set_ollama_url.set(s(v));
    }
    if let Some(v) = cfg.pointer("/providers/shimmy/base_url") {
        set_shimmy_url.set(s(v));
    }
    if let Some(v) = cfg.pointer("/providers/gemini_vertex/project") {
        set_vertex_project.set(s(v));
    }
    if let Some(v) = cfg.pointer("/providers/gemini_vertex/location") {
        set_vertex_location.set(s(v));
    }
    if let Some(m) = cfg.pointer("/providers/mflux") {
        if let Ok(opts) = serde_json::from_value::<paperprism_core::MfluxOptions>(m.clone()) {
            mflux.update(|m| *m = opts);
        }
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
    mflux_opts: &paperprism_core::MfluxOptions,
) {
    use serde_json::{Value, json};
    let obj = payload.as_object_mut().expect("object");
    obj.insert(
        "vlm".into(),
        json!({ "provider": vlm_provider, "model": vlm_model }),
    );
    // For mflux, the variant slug *is* the model — auto-substitute so the
    // user doesn't need to keep two fields in sync.
    let effective_img_model = if img_provider == "mflux" {
        mflux_opts
            .variant
            .clone()
            .unwrap_or_else(|| "flux1".to_string())
    } else {
        img_model.to_string()
    };
    obj.insert(
        "image_gen".into(),
        json!({ "provider": img_provider, "model": effective_img_model }),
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
        if let Ok(v) = serde_json::to_value(mflux_opts) {
            providers.insert("mflux".into(), v);
        }
    }
}

#[cfg_attr(
    not(all(feature = "hydrate", target_arch = "wasm32")),
    allow(unused_variables)
)]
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

#[cfg_attr(
    not(all(feature = "hydrate", target_arch = "wasm32")),
    allow(unused_variables)
)]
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
        <p class="lede">"Every diagram, plot, batch, and polish run is saved with full provenance — every iteration, every critic score, the manifest, the final artifact. Useful for ablating prompts, comparing providers, or just remembering what you tried last week."</p>

        <div class="callout">
            <strong>"What's stored per run"</strong>
            <ol class="step-list">
                <li><code class="kbd">"~/.paperprism/runs/&lt;run-id&gt;/run.json"</code>": run metadata (provider/model used, exp_mode, started_at)."</li>
                <li><code class="kbd">"items/&lt;item-id&gt;/iterations/0.png, 1.png, …"</code>": every render in the critic loop, in order. The last one is the chosen output."</li>
                <li><code class="kbd">"items/&lt;item-id&gt;/ctx.json"</code>": the full RunContext — plan, critique notes, scores per iteration, source inputs."</li>
                <li><code class="kbd">"events.ndjson"</code>": stream of pipeline events (1 line per agent call). Useful for debugging stalled runs."</li>
            </ol>
        </div>

        <div class="card">
            <h3>"Loading runs…"</h3>
            <div class="skel"></div>
            <div class="skel"></div>
            <div class="skel"></div>
        </div>
    }
}
