use std::time::{Duration, Instant};

use axum::{
    extract::Request,
    http::{HeaderMap, HeaderValue, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use store::RequestContext;
use uuid::Uuid;

use crate::{ApiError, error::Problem};

const TIMEOUT: Duration = Duration::from_secs(30);
const REQUEST_ID: &str = "x-request-id";
/// Set by the Next.js server, which is the only client of this API.
const CLIENT_IP: &str = "x-client-ip";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProblemBody {
    #[serde(flatten)]
    problem: Problem,
    request_id: Uuid,
}

/// Gives every request an id and a time limit, logs it, and writes error bodies.
///
/// The log has the path but not the query string, which can hold a person's name.
pub(crate) async fn track(mut request: Request, next: Next) -> Response {
    let context = context(request.headers());
    let request_id = context.request_id;
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    request.extensions_mut().insert(context);

    let started = Instant::now();
    let mut response = tokio::time::timeout(TIMEOUT, next.run(request)).await.unwrap_or_else(|_| ApiError::Timeout.into_response());
    tracing::info!(%request_id, %method, path, status = response.status().as_u16(), ms = started.elapsed().as_millis() as u64, "request");

    if let Some(problem) = response.extensions_mut().remove::<Problem>() {
        let status = response.status();
        response = (status, axum::Json(ProblemBody { problem, request_id })).into_response();
        response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/problem+json"));
    }
    if let Ok(value) = HeaderValue::from_str(&request_id.to_string()) {
        response.headers_mut().insert(REQUEST_ID, value);
    }
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn context(headers: &HeaderMap) -> RequestContext {
    let text = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    RequestContext {
        request_id: text(REQUEST_ID).and_then(|value| value.parse().ok()).unwrap_or_else(Uuid::now_v7),
        ip: text(CLIENT_IP).and_then(|value| value.parse().ok()),
        user_agent: text("user-agent").map(|value| value.chars().take(300).collect()),
        ..RequestContext::default()
    }
}
