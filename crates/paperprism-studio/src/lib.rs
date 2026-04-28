pub mod api;
pub mod app_state;
pub mod broadcast_sink;
pub mod components;
pub mod runner;
pub mod runs_index;
pub mod ui;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

pub use app_state::{AppState, AppStateInner};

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
        .route("/api/runs", get(api::list_runs))
        .route("/api/runs/{run_id}", get(api::get_run))
        .route("/api/runs/{run_id}/events", get(api::stream_events))
        .route("/api/runs/{run_id}/continue", post(api::continue_run))
        .route(
            "/api/iteration/{run_id}/{item_id}/{round}",
            get(api::iteration_image),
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
