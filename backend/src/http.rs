use crate::db::Database;
use axum::{
    Json, Router,
    extract::{FromRequestParts, Path},
    extract::{MatchedPath, Request, State},
    handler::Handler,
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::MethodRouter,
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

// LOG_LEVEL applies only to diagnostics. The target is metadata, not a JSON field.
pub(crate) const OPERATIONAL: &str = "logicshades::operational";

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
            m.target() == OPERATIONAL || (m.target() == "logicshades" && *m.level() <= level)
        }))
}

pub async fn listen(cfg: &crate::config::Config) -> std::io::Result<tokio::net::TcpListener> {
    let listener = tokio::net::TcpListener::bind(cfg.address()).await?;
    let port = listener.local_addr()?.port();
    tracing::info!(target: OPERATIONAL, time = %utc_now(), level = "info", event = "started", port);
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
    fields: Vec<Field>,
    request_id: &'a str,
}

#[derive(Clone, Serialize)]
struct Field {
    field: String,
    problem: String,
}

fn validation_failed(fields: Vec<Field>) -> Response {
    (StatusCode::BAD_REQUEST, axum::Extension(fields), ()).into_response()
}

fn error_row(status: StatusCode) -> Option<(&'static str, &'static str)> {
    Some(match status {
        StatusCode::BAD_REQUEST => ("validation_failed", "The request could not be read."),
        StatusCode::UNAUTHORIZED => ("unauthorized", "Authentication is required."),
        StatusCode::FORBIDDEN => ("forbidden", "This request is not allowed."),
        StatusCode::NOT_FOUND => ("not_found", "Not found."),
        StatusCode::SERVICE_UNAVAILABLE => ("unavailable", "Service unavailable."),
        StatusCode::TOO_MANY_REQUESTS => ("rate_limited", "Too many requests."),
        StatusCode::INTERNAL_SERVER_ERROR => ("internal", "Internal error."),
        _ => return None,
    })
}

fn error(status: StatusCode, id: &str, fields: Vec<Field>) -> Response {
    let (code, message) = error_row(status).unwrap();
    (
        status,
        Json(json!({"error":ErrorBody{code,message,fields,request_id:id}})),
    )
        .into_response()
}

use crate::jobs::Runner;

async fn tick(
    sweep: Arc<crate::ordering::recovery::Sweep>,
    runner: Arc<Runner>,
    secret: Option<[u8; 64]>,
    headers: axum::http::HeaderMap,
) -> Response {
    use hmac::digest::CtOutput;
    let mut values = headers.get_all("x-ls-tick-secret").iter();
    let presented = values
        .next()
        .filter(|_| values.next().is_none())
        .and_then(|h| <[u8; 64]>::try_from(h.as_bytes()).ok());
    // Compare the exact ASCII bytes, including case, with no prefix match.
    let tag = |bytes: [u8; 64]| CtOutput::<sha2::Sha512>::new(bytes.into());
    if !secret.zip(presented).is_some_and(|(a, b)| tag(a) == tag(b)) {
        return (
            StatusCode::UNAUTHORIZED,
            [(
                axum::http::header::WWW_AUTHENTICATE,
                "LS-Tick realm=\"internal\"",
            )],
        )
            .into_response();
    }
    let pass = runner.tick().await;
    let result = if runner.registered(crate::ordering::recovery::KIND)
        && !pass.as_ref().is_err_and(|e| e.unavailable())
    {
        tokio::select! {
            biased;
            _=runner.stopped()=>Ok(true),
            result=sweep.run()=>result,
        }
    } else {
        Ok(true)
    };
    match pass.and(result) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        Err(e) => e.into_response(),
    }
}

async fn health(State(db): State<Database>, runner: Arc<Runner>) -> Response {
    match db.health().await.and_then(|()| {
        if runner.stalled() {
            Err(crate::db::Failure::RunnerStalled)
        } else {
            Ok(())
        }
    }) {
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
    let slot = Slot::default();
    let result = tokio::spawn(LOCATION.scope(slot.clone(), next.run(req))).await;
    let panicked = result.as_ref().is_err_and(|e| e.is_panic());
    let mut response = result.unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    let original = response.status();
    let status = if (original.is_client_error() || original.is_server_error())
        && error_row(original).is_none()
    {
        StatusCode::INTERNAL_SERVER_ERROR
    } else {
        original
    };
    if status.is_server_error() {
        if panicked {
            failed(&id, "panic", slot.get().map_or("none", String::as_str));
        } else if let Some(cause) = response.extensions().get::<DbFailure>() {
            failed(
                &id,
                if cause.unavailable() {
                    "unavailable"
                } else {
                    "database"
                },
                cause.detail(),
            );
        } else if let Some(reason) = response.extensions().get::<crate::db::Failure>() {
            tracing::warn!(target: OPERATIONAL, time = %utc_now(), level = "warn",
                event = "health_failed", request_id = %id, reason = %reason);
        } else {
            failed(&id, "status", original.as_str());
        }
    }
    if status.is_client_error() || status.is_server_error() {
        let fields = if status == StatusCode::BAD_REQUEST {
            response
                .extensions_mut()
                .remove::<Vec<Field>>()
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut rebuilt = error(status, &id, fields);
        for name in [
            axum::http::header::SET_COOKIE,
            axum::http::header::WWW_AUTHENTICATE,
            axum::http::header::CACHE_CONTROL,
        ] {
            if let Some(value) = response.headers_mut().remove(&name) {
                rebuilt.headers_mut().insert(name, value);
            }
        }
        response = rebuilt;
    }
    if matches!(
        route.as_ref().map(MatchedPath::as_str),
        Some(
            sessions::START
                | sessions::READ
                | sessions::CART
                | sessions::DETAILS
                | sessions::CONFIRM
                | ordering::TRACKING
        )
    ) && status != StatusCode::NO_CONTENT
    {
        response.headers_mut().insert(
            axum::http::header::CACHE_CONTROL,
            axum::http::HeaderValue::from_static("no-store"),
        );
    }
    response
        .headers_mut()
        .insert("x-request-id", id.parse().unwrap());
    tracing::info!(target: OPERATIONAL, time = %utc_now(), level = "info",
        event = "request", request_id = %id, method,
        route = route.as_ref().map_or("unmatched", MatchedPath::as_str),
        status = status.as_u16(), duration_ms = start.elapsed().as_millis() as u64);
    response
}

mod changes;
mod cors;
mod files;
mod limit;
pub mod ordering;
mod sessions;
use crate::{config::Config, db::DbFailure};
use std::sync::{Arc, OnceLock};

pub(crate) type Slot = Arc<OnceLock<String>>;
// The hook runs before unwinding. Each request or job task owns its slot,
// even when several tasks share one worker or a future changes workers.
tokio::task_local!(pub(crate) static LOCATION: Slot);

fn safe_location(file: &str, line: u32) -> Option<String> {
    let path = std::path::Path::new(file);
    if file.is_empty()
        || path.is_absolute()
        || file.contains("..")
        || file.contains(['\\', ':'])
        || file.chars().any(char::is_control)
    {
        return None;
    }
    Some(format!("{file}:{line}"))
}

pub(crate) fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let _ = LOCATION.try_with(|slot| {
            if let Some(l) = info.location()
                && let Some(value) = safe_location(l.file(), l.line())
            {
                let _ = slot.set(value);
            }
        });
    }));
}

fn failed(id: &str, kind: &str, detail: &str) {
    if kind == "unavailable" {
        tracing::warn!(target: OPERATIONAL, time = %utc_now(), level = "warn",
            event = "request_failed", request_id = id, kind, detail);
    } else {
        tracing::error!(target: OPERATIONAL, time = %utc_now(), level = "error",
            event = "request_failed", request_id = id, kind, detail);
    }
}

impl IntoResponse for DbFailure {
    fn into_response(self) -> Response {
        let mut r = if self.unavailable() {
            StatusCode::SERVICE_UNAVAILABLE
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        }
        .into_response();
        r.extensions_mut().insert(self);
        r
    }
}

pub struct PathValue(pub String);
impl<S: Send + Sync> FromRequestParts<S> for PathValue {
    type Rejection = StatusCode;
    async fn from_request_parts(
        p: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, StatusCode> {
        Path::<String>::from_request_parts(p, state)
            .await
            .map(|Path(s)| Self(s))
            .map_err(|_| StatusCode::NOT_FOUND)
    }
}

pub fn get<H, T, S>(handler: H) -> MethodRouter<S>
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    axum::routing::get(handler).head(not_found)
}

async fn not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}

pub fn router(
    db: Database,
    runner: Arc<Runner>,
    extra: Router,
    limited: Router<Database>,
    cfg: &Config,
) -> Router {
    let limit = Arc::new(limit::Limit::from(cfg));
    let mut ordering = ordering::routes(cfg).method_not_allowed_fallback(not_found);
    if !cfg.cors_allowed_origins.is_empty() {
        // These routes all take GET. Count OPTIONS before answering it.
        ordering = ordering.layer(middleware::from_fn(cors::preflight));
    }
    let public = limited
        .merge(ordering)
        .method_not_allowed_fallback(not_found)
        .layer(middleware::from_fn_with_state(limit, limit::check));
    let sweep = Arc::new(crate::ordering::recovery::Sweep::new(db.clone(), cfg));
    let secret = cfg.tick_secret;
    let check = runner.clone();
    let app = Router::new()
        .route("/health", get(move |db| health(db, check)))
        .route(
            "/internal/tick",
            axum::routing::post(move |headers| tick(sweep, runner, secret, headers)),
        )
        .merge(public)
        .merge(sessions::routes(cfg))
        .with_state(db)
        .merge(files::routes(cfg.frontend_dir.clone()))
        .merge(extra)
        .fallback(not_found)
        .method_not_allowed_fallback(not_found)
        .layer(middleware::from_fn(request));
    let app = if cfg.cors_allowed_origins.is_empty() {
        app
    } else {
        app.layer(middleware::from_fn_with_state(
            Arc::new(cfg.cors_allowed_origins.clone()),
            cors::headers,
        ))
    };
    // MethodRouter can add Allow after the request layer has returned.
    Router::new()
        .fallback_service(app)
        .layer(middleware::map_request(files::directory))
        .layer(middleware::from_fn(|req: Request, next: Next| async move {
            let mut r = next.run(req).await;
            r.headers_mut().remove(axum::http::header::ALLOW);
            r
        }))
}

#[test]
fn safe_locations() {
    assert_eq!(
        safe_location("examples/test/a.rs", 7).as_deref(),
        Some("examples/test/a.rs:7")
    );
    for path in [
        "/private/tmp/a.rs",
        "src/../a.rs",
        "../a.rs",
        "C:\\a.rs",
        "",
    ] {
        assert_eq!(safe_location(path, 1), None)
    }
}

#[test]
fn error_rows() {
    for (status, code, message) in [
        (404, "not_found", "Not found."),
        (429, "rate_limited", "Too many requests."),
        (500, "internal", "Internal error."),
        (503, "unavailable", "Service unavailable."),
    ] {
        assert_eq!(
            error_row(StatusCode::from_u16(status).unwrap()),
            Some((code, message))
        );
    }
    assert_eq!(error_row(StatusCode::BAD_GATEWAY), None);
}

#[test]
fn error_serialization() {
    let value = serde_json::to_value(ErrorBody {
        code: "internal",
        message: "Internal error.",
        fields: vec![],
        request_id: "test",
    })
    .unwrap();
    assert_eq!(
        value,
        json!({"code":"internal","message":"Internal error.","fields":[],"request_id":"test"})
    );
}

#[tokio::test]
async fn validation_fields_survive_request_layer() {
    let handler = || async {
        let index = 3;
        validation_failed(vec![Field {
            field: format!("lines[{index}].quantity"),
            problem: ["below", "one"].join("_"),
        }])
    };
    let response = handler
        .layer(middleware::from_fn(request))
        .call(Request::default(), ())
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        body["error"]["fields"],
        json!([{"field":"lines[3].quantity","problem":"below_one"}])
    );
}
