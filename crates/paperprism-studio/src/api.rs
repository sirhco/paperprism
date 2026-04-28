use std::convert::Infallible;
use std::time::Duration;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use futures::Stream;
use paperprism_core::{Manifest, MfluxVariant, ProviderId};
use paperprism_persist::default_root;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::app_state::AppState;
use crate::runner::{ContinueRunRequest, StartRunRequest, StartRunResponse};
use crate::runs_index;

pub async fn start_run(
    State(state): State<AppState>,
    Json(req): Json<StartRunRequest>,
) -> Result<Json<StartRunResponse>, ApiError> {
    let resp = crate::runner::start_single_run(state, req)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(resp))
}

pub async fn list_runs() -> Json<Vec<runs_index::RunSummary>> {
    Json(runs_index::list_runs(&default_root()))
}

pub async fn get_run(Path(run_id): Path<String>) -> Result<Json<RunDetail>, ApiError> {
    let root = default_root();
    let items = runs_index::list_items(&root, &run_id);
    let mut item_data = Vec::with_capacity(items.len());
    for item_id in &items {
        if let Some(ctx) = runs_index::read_item_ctx(&root, &run_id, item_id) {
            item_data.push(ItemEntry {
                item_id: item_id.clone(),
                ctx,
            });
        }
    }
    Ok(Json(RunDetail {
        run_id,
        items: item_data,
    }))
}

#[derive(serde::Serialize)]
pub struct RunDetail {
    pub run_id: String,
    pub items: Vec<ItemEntry>,
}

#[derive(serde::Serialize)]
pub struct ItemEntry {
    pub item_id: String,
    pub ctx: serde_json::Value,
}

pub async fn stream_events(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let rx = state
        .subscribe(&run_id)
        .await
        .ok_or_else(|| ApiError::NotFound(format!("run {run_id}")))?;
    let stream = BroadcastStream::new(rx).filter_map(|res| {
        let evt = res.ok()?;
        let json = serde_json::to_string(&evt).ok()?;
        Some(Ok(Event::default().event("pipeline").data(json)))
    });
    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15))))
}

pub async fn continue_run(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(req): Json<ContinueRunRequest>,
) -> Result<Json<StartRunResponse>, ApiError> {
    let resp = crate::runner::continue_run(state, run_id, req)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(resp))
}

pub async fn start_batch(
    State(state): State<AppState>,
    body: String,
) -> Result<Json<crate::runner::BatchResponse>, ApiError> {
    let m: Manifest = if body.trim_start().starts_with('{') {
        serde_json::from_str(&body)
            .map_err(|e| ApiError::Internal(format!("manifest parse: {e}")))?
    } else {
        serde_yaml::from_str(&body)
            .map_err(|e| ApiError::Internal(format!("manifest parse: {e}")))?
    };
    let resp = crate::runner::start_batch(state, m).await?;
    Ok(Json(resp))
}

pub async fn start_polish(
    State(state): State<AppState>,
    Json(req): Json<crate::runner::PolishRequest>,
) -> Result<Json<crate::runner::StartRunResponse>, ApiError> {
    let resp = crate::runner::start_polish(state, req)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(resp))
}

pub async fn list_examples(
    Path(task): Path<String>,
) -> Result<Json<Vec<paperprism_bench::BenchItem>>, ApiError> {
    let root = paperprism_persist::default_root();
    let items = match task.as_str() {
        "diagram" => paperprism_bench::load_diagram(&root),
        "plot" => paperprism_bench::load_plot(&root),
        _ => return Err(ApiError::NotFound(format!("unknown task {task}"))),
    }
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if items.is_empty() {
        return Err(ApiError::NotFound(
            "no cached items; run `paperprism bench fetch`".into(),
        ));
    }
    Ok(Json(items))
}

pub async fn config_get() -> Result<Json<paperprism_config::CliConfig>, ApiError> {
    let conf =
        paperprism_config::load_or_default().map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(conf))
}

pub async fn config_set(
    Json(conf): Json<paperprism_config::CliConfig>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !conf.vlm.provider.supports_vlm() {
        return Err(ApiError::BadRequest(format!(
            "{} cannot be used as a VLM",
            conf.vlm.provider.name()
        )));
    }
    if !conf.image_gen.provider.supports_image() {
        return Err(ApiError::BadRequest(format!(
            "{} cannot be used as image-gen",
            conf.image_gen.provider.name()
        )));
    }
    let path = paperprism_config::config_path();
    paperprism_config::write(&path, &conf).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

use crate::dto::{KeyEntry, KeySetReq};

pub async fn keys_list() -> Json<Vec<KeyEntry>> {
    let xs = paperprism_config::list_secrets()
        .into_iter()
        .map(|(p, present)| KeyEntry {
            provider: p.name().into(),
            present,
        })
        .collect();
    Json(xs)
}

pub async fn keys_set(
    Path(provider): Path<String>,
    Json(req): Json<KeySetReq>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let p: ProviderId = provider.parse().map_err(ApiError::NotFound)?;
    if paperprism_config::spec_for(p).is_none() {
        return Err(ApiError::BadRequest(format!(
            "{} does not use a stored API key",
            p.name()
        )));
    }
    let key = req.key.trim();
    if key.is_empty() {
        return Err(ApiError::BadRequest("empty key".into()));
    }
    paperprism_config::set_secret(p, key).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn system_info() -> Result<Json<crate::dto::SystemInfo>, ApiError> {
    let cfg = paperprism_config::load_or_default()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(crate::system_probe::probe(&cfg).await))
}

pub async fn mflux_variants() -> Json<Vec<crate::dto::MfluxVariantSpec>> {
    let xs = MfluxVariant::ALL
        .iter()
        .map(|v| crate::dto::MfluxVariantSpec::from_variant(*v))
        .collect();
    Json(xs)
}

pub async fn keys_unset(
    Path(provider): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let p: ProviderId = provider.parse().map_err(ApiError::NotFound)?;
    if paperprism_config::spec_for(p).is_none() {
        return Err(ApiError::BadRequest(format!(
            "{} does not use a stored API key",
            p.name()
        )));
    }
    paperprism_config::unset_secret(p).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn serve_hydrate_js() -> Result<Response, ApiError> {
    let path = std::env::var("LEPTOS_SITE_ROOT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("target/site"))
        .join("pkg/paperprism_studio.js");
    let bytes = tokio::fs::read(&path).await.map_err(|_| {
        ApiError::NotFound(format!(
            "{} (run `cargo leptos build` first)",
            path.display()
        ))
    })?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        "application/javascript".parse().unwrap(),
    );
    Ok((StatusCode::OK, headers, Body::from(bytes)).into_response())
}

pub async fn serve_hydrate_wasm() -> Result<Response, ApiError> {
    let path = std::env::var("LEPTOS_SITE_ROOT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("target/site"))
        .join("pkg/paperprism_studio.wasm");
    let bytes = tokio::fs::read(&path).await.map_err(|_| {
        ApiError::NotFound(format!(
            "{} (run `cargo leptos build` first)",
            path.display()
        ))
    })?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/wasm".parse().unwrap());
    Ok((StatusCode::OK, headers, Body::from(bytes)).into_response())
}

pub async fn iteration_image(
    Path((run_id, item_id, round)): Path<(String, String, u32)>,
) -> Result<Response, ApiError> {
    let path = default_root()
        .join("runs")
        .join(&run_id)
        .join("items")
        .join(&item_id)
        .join("iterations")
        .join(format!("{round}.png"));
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::NotFound(format!("iteration {round} for {item_id}")))?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "image/png".parse().unwrap());
    Ok((StatusCode::OK, headers, Body::from(bytes)).into_response())
}

#[derive(Debug)]
pub enum ApiError {
    NotFound(String),
    BadRequest(String),
    Internal(String),
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        ApiError::Internal(e.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            ApiError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
        };
        (status, body).into_response()
    }
}
