use super::{PathValue, cors, get, limit, not_found, ordering::valid};
use crate::{
    config::Config,
    db::{Database, DbFailure},
    ordering::{Settings, credential},
    restaurants,
};
use axum::{
    Extension, Json, Router,
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::post,
};
use chrono::SecondsFormat;
use serde_json::json;
use std::sync::Arc;

pub(super) const START: &str = "/api/v1/o/{code}/sessions";
pub(super) const READ: &str = "/api/v1/o/{code}/session";

struct Policy {
    own: String,
    settings: Settings,
    body_limit: usize,
}

pub(super) fn routes(cfg: &Config) -> Router<Database> {
    let policy = Arc::new(Policy {
        own: cfg.own_origin.clone(),
        settings: cfg.sessions.clone(),
        body_limit: cfg.request_body_max_bytes,
    });
    Router::new()
        .route(START, post(serve))
        .route(READ, get(serve))
        .method_not_allowed_fallback(not_found)
        .layer(Extension(policy.clone()))
        .layer(middleware::from_fn_with_state(policy, guard))
        .layer(middleware::from_fn(cors::preflight))
        .layer(middleware::from_fn_with_state(
            Arc::new(limit::Limit::sessions(cfg)),
            limit::check,
        ))
}

fn trusted(headers: &HeaderMap, own: &str, allowed: bool) -> bool {
    let mut origins = headers.get_all(header::ORIGIN).iter();
    origins.next().is_some_and(|o| allowed || o == own) && origins.next().is_none()
}

async fn guard(State(policy): State<Arc<Policy>>, req: Request, next: Next) -> Response {
    if matches!(
        *req.method(),
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    ) && (!trusted(req.headers(), &policy.own, cors::allowed(&req))
        || !req.headers().get_all("x-ls-request").iter().eq(["1"]))
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(req).await
}

// Distinguish absence from a malformed or ambiguous value, including across fields.
fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut found = None;
    for field in headers.get_all(header::COOKIE) {
        for pair in field.as_bytes().split(|&b| b == b';') {
            let mut parts = pair.trim_ascii().splitn(2, |&b| b == b'=');
            if parts.next() == Some(name.as_bytes()) {
                if found.is_some() {
                    return Some("");
                }
                found =
                    Some(std::str::from_utf8(parts.next().unwrap_or_default()).unwrap_or_default());
            }
        }
    }
    found
}

fn set_cookie(response: &mut Response, name: &str, value: &str, age: i64) {
    let text = format!("{name}={value}; Path=/; Max-Age={age}; Secure; HttpOnly; SameSite=Strict");
    response.headers_mut().insert(
        header::SET_COOKIE,
        text.parse().expect("validated code and base64"),
    );
}

async fn serve(
    State(db): State<Database>,
    Extension(policy): Extension<Arc<Policy>>,
    PathValue(code): PathValue,
    req: Request,
) -> Result<Response, DbFailure> {
    let missing = || StatusCode::NOT_FOUND.into_response();
    if !valid(&code) {
        return Ok(missing());
    }
    let (parts, body) = req.into_parts();
    // Resolve the location before reporting a body error, but never wait for input with a connection.
    let rejected = axum::body::to_bytes(body, policy.body_limit).await.is_err();
    let Some(ids) = db.location_by_code(&code).await?.filter(|l| l.active) else {
        return Ok(missing());
    };
    let mut tx = db.begin(ids.restaurant_id, Some(ids.location_id)).await?;
    if !restaurants::restaurant(&mut tx)
        .await?
        .is_some_and(|r| r.status == "active")
        || !restaurants::locations(&mut tx)
            .await?
            .iter()
            .any(|l| l.status == "active" && l.public_code == code)
    {
        return Ok(missing());
    }
    if rejected {
        return Ok(super::validation_failed(vec![super::Field {
            field: "body".into(),
            problem: "too_large".into(),
        }]));
    }
    let name = format!("__Host-ls-o-{code}");
    let presented = cookie(&parts.headers, &name);
    let hash = presented.and_then(|v| credential(&code, v));
    let Some(session) = policy
        .settings
        .session(&mut tx, &code, hash, parts.method == Method::POST)
        .await?
    else {
        let mut r = StatusCode::UNAUTHORIZED.into_response();
        r.headers_mut().insert(
            header::WWW_AUTHENTICATE,
            header::HeaderValue::from_static(r#"LS-Session realm="ordering""#),
        );
        if presented.is_some() {
            set_cookie(&mut r, &name, "", 0)
        }
        return Ok(r);
    };
    tx.commit().await?;
    let mut response = Json(json!({
        "private_link":session.link,
        "session":{"expires_at":session.expires.to_rfc3339_opts(SecondsFormat::Secs,true)},
        "quote":null,"problems":[],"last_outcome":null,"notices":[]
    }))
    .into_response();
    if let Some(value) = session.issued {
        *response.status_mut() = StatusCode::CREATED;
        set_cookie(&mut response, &name, &value, policy.settings.max);
    }
    Ok(response)
}

#[test]
fn host_and_cookie_fields() {
    let mut h = HeaderMap::new();
    let own = "http://127.0.0.1:8080";
    assert!(!trusted(&h, own, false));
    h.append(header::ORIGIN, own.parse().unwrap());
    assert!(trusted(&h, own, false));
    assert!(!trusted(&h, "http://localhost:8080", false));
    h.append(header::ORIGIN, own.parse().unwrap());
    assert!(!trusted(&h, own, true));
    assert_eq!(cookie(&h, "a"), None);
    h.append(header::COOKIE, "ab=x; a=one".parse().unwrap());
    assert_eq!(cookie(&h, "a"), Some("one"));
    h.append(header::COOKIE, "a=two".parse().unwrap());
    assert_eq!(cookie(&h, "a"), Some(""));
}
