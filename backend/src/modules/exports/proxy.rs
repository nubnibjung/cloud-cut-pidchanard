//! Export routes on the core API when exports run in the separate export service.
//!
//! The frontend keeps a single base URL: the core API answers the export paths by
//! forwarding each request (method, path, query, auth header, body) to the export
//! service and passing its response back unchanged. The export service checks the
//! token and permissions itself, so nothing is decided here.
use std::{sync::OnceLock, time::Duration};

use axum::{
    body::{to_bytes, Body},
    extract::{Request, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::any,
    Json, Router,
};
use serde_json::json;

use crate::app::AppState;

/// Export requests are small JSON documents; this caps what is buffered per request.
const MAX_BODY: usize = 4 * 1024 * 1024;
/// Headers passed through in each direction. Hop-by-hop headers stay behind.
const FORWARD_REQUEST: [header::HeaderName; 3] = [header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT];
const REQUEST_ID: &str = "x-request-id";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/projects/:id/exports", any(forward))
        .route("/exports/:id", any(forward))
}

fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("HTTP client")
    })
}

async fn forward(State(state): State<AppState>, request: Request) -> Response {
    let Some(base) = state.config.export_service_url.as_deref() else {
        return unavailable("Export service is not configured");
    };
    let (parts, body) = request.into_parts();
    let path_and_query = parts.uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("/");
    let Ok(body) = to_bytes(body, MAX_BODY).await else {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Request body too large").into_response();
    };

    let mut upstream = client().request(parts.method, format!("{base}{path_and_query}")).body(body);
    for name in FORWARD_REQUEST.iter() {
        if let Some(value) = parts.headers.get(name) {
            upstream = upstream.header(name, value);
        }
    }
    if let Some(value) = parts.headers.get(REQUEST_ID) {
        upstream = upstream.header(REQUEST_ID, value);
    }

    let response = match upstream.send().await {
        Ok(response) => response,
        Err(err) => {
            tracing::error!(error = %err, "Export service unreachable");
            return unavailable("Export service is unavailable. Try again in a moment.");
        }
    };

    let status = response.status();
    let content_type = response.headers().get(header::CONTENT_TYPE).cloned();
    match response.bytes().await {
        Ok(bytes) => {
            let mut out = Response::new(Body::from(bytes));
            *out.status_mut() = status;
            if let Some(content_type) = content_type {
                out.headers_mut().insert(header::CONTENT_TYPE, content_type);
            }
            out
        }
        Err(err) => {
            tracing::error!(error = %err, "Export service response was cut off");
            unavailable("Export service is unavailable. Try again in a moment.")
        }
    }
}

/// 502 in the same shape as every other API error.
fn unavailable(message: &str) -> Response {
    let mut response = (
        StatusCode::BAD_GATEWAY,
        Json(json!({ "statusCode": 502, "error": "BadGateway", "message": message, "requestId": "req_unavailable" })),
    )
        .into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
