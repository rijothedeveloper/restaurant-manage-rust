use crate::db::Database;
use axum::{
    Json, Router,
    extract::{MatchedPath, Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use serde_json::json;
use std::time::Instant;
use tracing_subscriber::fmt::{
    format::Writer,
    time::{FormatTime, SystemTime},
};
use tracing_subscriber::{filter::filter_fn, fmt::MakeWriter, layer::SubscriberExt};
use uuid::Uuid;

pub fn log_subscriber(
    writer: impl for<'a> MakeWriter<'a> + Send + Sync + 'static,
    level: tracing::Level,
) -> impl tracing::Subscriber + Send + Sync {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(writer)
                .json()
                .flatten_event(true)
                .without_time()
                .with_level(false)
                .with_target(false),
        )
        // Reject SQLx's enabled-only probes globally so a per-layer rejection
        // cannot carry over to the next application event on this thread.
        .with(filter_fn(move |m| {
            m.target() == "logicshades" && *m.level() <= level
        }))
}

pub async fn listen(cfg: &crate::config::Config) -> std::io::Result<tokio::net::TcpListener> {
    let listener = tokio::net::TcpListener::bind(cfg.address()).await?;
    let port = listener.local_addr()?.port();
    tracing::info!(target: "logicshades", time = %utc_now(), level = "info", event = "started", port);
    Ok(listener)
}

pub fn utc_now() -> String {
    let mut time = String::new();
    SystemTime.format_time(&mut Writer::new(&mut time)).unwrap();
    time
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'static str,
    message: &'static str,
    fields: [(); 0],
    request_id: &'a str,
}

fn error(status: StatusCode, id: &str) -> Response {
    let (code, message) = match status {
        StatusCode::NOT_FOUND => ("not_found", "Not found."),
        StatusCode::SERVICE_UNAVAILABLE => ("unavailable", "Service unavailable."),
        _ => ("internal", "Internal error."),
    };
    (
        status,
        Json(json!({"error":ErrorBody{code,message,fields:[],request_id:id}})),
    )
        .into_response()
}

async fn health(State(db): State<Database>) -> Response {
    match db.health().await {
        Ok(()) => Json(json!({"status":"ok"})).into_response(),
        Err(reason) => {
            let mut response = StatusCode::SERVICE_UNAVAILABLE.into_response();
            response.extensions_mut().insert(reason);
            response
        }
    }
}

async fn request(req: Request, next: Next) -> Response {
    let start = Instant::now();
    let id = Uuid::now_v7().to_string();
    let route = req.extensions().get::<MatchedPath>().cloned();
    let method = match req.method().as_str() {
        m @ ("GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "OPTIONS" | "DELETE" | "TRACE"
        | "CONNECT") => m.to_owned(),
        _ => "OTHER".to_owned(),
    };
    let mut response = tokio::spawn(next.run(req))
        .await
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    let status = match response.status() {
        StatusCode::METHOD_NOT_ALLOWED => StatusCode::NOT_FOUND,
        status => status,
    };
    if status == StatusCode::SERVICE_UNAVAILABLE
        && let Some(reason) = response.extensions().get::<crate::db::Failure>()
    {
        tracing::warn!(target: "logicshades", time = %utc_now(), level = "warn",
            event = "health_failed", request_id = %id, reason = %reason);
    }
    if status.is_client_error() || status.is_server_error() {
        response = error(status, &id);
    }
    response
        .headers_mut()
        .insert("x-request-id", id.parse().unwrap());
    tracing::info!(target: "logicshades", time = %utc_now(), level = "info",
        event = "request", request_id = %id, method,
        route = route.as_ref().map_or("unmatched", MatchedPath::as_str),
        status = status.as_u16(), duration_ms = start.elapsed().as_millis() as u64);
    response
}

pub fn router(db: Database, extra: Router) -> Router {
    Router::new()
        // Axum otherwise runs the GET handler for HEAD as well.
        .route(
            "/health",
            get(health).head(|| async { StatusCode::NOT_FOUND }),
        )
        .with_state(db)
        .merge(extra)
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(middleware::from_fn(request))
}

#[test]
fn error_serialization() {
    let value = serde_json::to_value(ErrorBody {
        code: "internal",
        message: "Internal error.",
        fields: [],
        request_id: "test",
    })
    .unwrap();
    assert_eq!(
        value,
        json!({"code":"internal","message":"Internal error.","fields":[],"request_id":"test"})
    );
}
