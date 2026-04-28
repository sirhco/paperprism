//! Studio — Leptos SSR + hydrate.

pub mod components;
pub mod dto;

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
pub mod web_fetch;

#[cfg(feature = "ssr")]
pub mod api;
#[cfg(feature = "ssr")]
pub mod app_state;
#[cfg(feature = "ssr")]
pub mod broadcast_sink;
#[cfg(feature = "ssr")]
pub mod runner;
#[cfg(feature = "ssr")]
pub mod runs_index;
#[cfg(feature = "ssr")]
pub mod system_probe;
#[cfg(feature = "ssr")]
pub mod ui;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::components::*;
    use leptos::mount::hydrate_body;
    use leptos::prelude::*;
    console_error_panic_hook::set_once();
    let path = web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_else(|| "/".into());
    match path.as_str() {
        "/settings" => hydrate_body(|| view! { <Layout><Settings/></Layout> }),
        "/diagram" => hydrate_body(|| view! { <Layout><DiagramForm/></Layout> }),
        "/plot" => hydrate_body(|| view! { <Layout><PlotForm/></Layout> }),
        "/batch" => hydrate_body(|| view! { <Layout><BatchForm/></Layout> }),
        "/polish" => hydrate_body(|| view! { <Layout><PolishForm/></Layout> }),
        "/runs" => hydrate_body(|| view! { <Layout><RunsIndex/></Layout> }),
        "/examples" => hydrate_body(|| view! { <Layout><ExamplesPage/></Layout> }),
        _ => hydrate_body(App),
    }
}

#[cfg(feature = "ssr")]
mod ssr_bindings {
    use std::net::SocketAddr;
    use std::sync::Arc;

    use axum::Router;
    use axum::routing::{get, post};
    use tower_http::cors::CorsLayer;
    use tower_http::trace::TraceLayer;

    pub use crate::app_state::{AppState, AppStateInner};
    use crate::{api, ui};

    pub fn router(state: AppState) -> Router {
        Router::new()
            .route("/", get(ui::dashboard))
            .route("/diagram", get(ui::diagram_form))
            .route("/plot", get(ui::plot_form))
            .route("/batch", get(ui::batch_form))
            .route("/runs", get(ui::runs_index_page))
            .route("/runs/{run_id}", get(ui::run_detail))
            .route("/examples", get(ui::examples_page))
            .route("/polish", get(ui::polish_form))
            .route("/settings", get(ui::settings))
            .route("/api/run", post(api::start_run))
            .route("/api/batch", post(api::start_batch))
            .route("/api/polish", post(api::start_polish))
            .route("/api/examples/{task}", get(api::list_examples))
            .route("/api/config", get(api::config_get).post(api::config_set))
            .route("/api/keys", get(api::keys_list))
            .route(
                "/api/keys/{provider}",
                post(api::keys_set).delete(api::keys_unset),
            )
            .route("/api/mflux/variants", get(api::mflux_variants))
            .route("/api/system", get(api::system_info))
            .route("/api/runs", get(api::list_runs))
            .route("/api/runs/{run_id}", get(api::get_run))
            .route("/api/runs/{run_id}/events", get(api::stream_events))
            .route("/api/runs/{run_id}/continue", post(api::continue_run))
            .route(
                "/api/iteration/{run_id}/{item_id}/{round}",
                get(api::iteration_image),
            )
            .route("/pkg/paperprism_studio.js", get(api::serve_hydrate_js))
            .route(
                "/pkg/paperprism_studio.wasm",
                get(api::serve_hydrate_wasm),
            )
            .layer(TraceLayer::new_for_http())
            .layer(CorsLayer::permissive())
            .with_state(state)
    }

    pub async fn serve(state: AppState, addr: SocketAddr) -> anyhow::Result<()> {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        tracing::info!("paperprism-studio listening on http://{addr}");
        axum::serve(listener, router(state)).await?;
        Ok(())
    }

    pub fn make_state() -> AppState {
        Arc::new(AppStateInner::new())
    }
}

#[cfg(feature = "ssr")]
pub use ssr_bindings::{AppState, AppStateInner, make_state, router, serve};
