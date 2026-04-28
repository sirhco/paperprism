//! Tiny browser fetch helpers shared by hydrated components.
//!
//! Hydrate-only — guarded by `cfg(all(feature = "hydrate", target_arch = "wasm32"))`
//! at the module mount in `lib.rs`.

use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, Request, RequestInit, Response};

async fn fetch(req: Request) -> Result<Response, String> {
    let win = web_sys::window().ok_or_else(|| "no window".to_string())?;
    let promise = win.fetch_with_request(&req);
    let resp = JsFuture::from(promise)
        .await
        .map_err(|e| format!("fetch: {e:?}"))?;
    resp.dyn_into::<Response>()
        .map_err(|_| "not a Response".to_string())
}

async fn read_text(resp: &Response) -> Result<String, String> {
    let promise = resp.text().map_err(|e| format!("text(): {e:?}"))?;
    let val = JsFuture::from(promise)
        .await
        .map_err(|e| format!("text await: {e:?}"))?;
    val.as_string().ok_or_else(|| "non-string body".into())
}

fn check_status(resp: &Response) -> Result<(), u16> {
    if resp.ok() {
        Ok(())
    } else {
        Err(resp.status())
    }
}

pub async fn get_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let opts = RequestInit::new();
    opts.set_method("GET");
    let req = Request::new_with_str_and_init(url, &opts).map_err(|e| format!("req: {e:?}"))?;
    let resp = fetch(req).await?;
    let text = read_text(&resp).await?;
    if let Err(s) = check_status(&resp) {
        return Err(format!("HTTP {s}: {text}"));
    }
    serde_json::from_str(&text).map_err(|e| format!("json parse: {e}"))
}

pub async fn send_json<B: Serialize, T: DeserializeOwned>(
    method: &str,
    url: &str,
    body: Option<&B>,
) -> Result<T, String> {
    let opts = RequestInit::new();
    opts.set_method(method);
    let headers = Headers::new().map_err(|e| format!("headers: {e:?}"))?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|e| format!("headers set: {e:?}"))?;
    opts.set_headers(&headers);
    if let Some(b) = body {
        let s = serde_json::to_string(b).map_err(|e| format!("body serialize: {e}"))?;
        opts.set_body(&wasm_bindgen::JsValue::from_str(&s));
    }
    let req = Request::new_with_str_and_init(url, &opts).map_err(|e| format!("req: {e:?}"))?;
    let resp = fetch(req).await?;
    let text = read_text(&resp).await?;
    if let Err(s) = check_status(&resp) {
        return Err(format!("HTTP {s}: {text}"));
    }
    if text.is_empty() {
        serde_json::from_str("null").map_err(|e| format!("json parse: {e}"))
    } else {
        serde_json::from_str(&text).map_err(|e| format!("json parse: {e}"))
    }
}

pub async fn delete_url(url: &str) -> Result<(), String> {
    let opts = RequestInit::new();
    opts.set_method("DELETE");
    let req = Request::new_with_str_and_init(url, &opts).map_err(|e| format!("req: {e:?}"))?;
    let resp = fetch(req).await?;
    if let Err(s) = check_status(&resp) {
        let text = read_text(&resp).await.unwrap_or_default();
        return Err(format!("HTTP {s}: {text}"));
    }
    Ok(())
}
