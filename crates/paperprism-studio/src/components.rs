//! Leptos components (SSR-only for now).
//!
//! Full hydration with cargo-leptos is documented in HYDRATION.md.
//! Components here render to HTML strings on the server. Migrating an
//! existing `pub async fn foo() -> Html<String>` from `ui.rs` is mechanical:
//! write `#[component] pub fn Foo() -> impl IntoView`, then call
//! `Foo().to_html()` in the axum handler.

use leptos::prelude::*;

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
