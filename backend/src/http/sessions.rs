use super::{PathValue, changes, cors, get, limit, not_found, ordering::valid};
use crate::{
    config::Config,
    db::{Database, DbFailure},
    ordering::{
        Settings,
        acceptance::{self, Outcome},
        cart, credential, details,
    },
    restaurants,
};
use axum::{
    Extension, Json, Router,
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{post, put},
};
use chrono::SecondsFormat;
use serde_json::json;
use std::sync::Arc;

pub(super) const START: &str = "/api/v1/o/{code}/sessions";
pub(super) const READ: &str = "/api/v1/o/{code}/session";
pub(super) const CONFIRM: &str = "/api/v1/o/{code}/session/confirmation";
pub(super) const CART: &str = "/api/v1/o/{code}/session/cart";
pub(super) const DETAILS: &str = "/api/v1/o/{code}/session/details";

struct Policy {
    budget: std::time::Duration,
    grace: std::time::Duration,
    retry: u32,
    rules: acceptance::Rules,
    confirmations: limit::Limit,
    max_lines: usize,
    max_quantity: i64,
    own: String,
    settings: Settings,
    body_limit: usize,
}

pub(super) fn routes(cfg: &Config) -> Router<Database> {
    let policy = Arc::new(Policy {
        rules: acceptance::Rules::from(cfg),
        budget: cfg.confirmation_budget,
        grace: cfg.confirmation_grace,
        retry: cfg.confirmation_retry_seconds,
        confirmations: limit::Limit::confirmations(cfg),
        max_lines: cfg.cart_max_lines,
        max_quantity: cfg.cart_line_max_quantity,
        own: cfg.own_origin.clone(),
        settings: cfg.sessions.clone(),
        body_limit: cfg.request_body_max_bytes,
    });
    Router::new()
        .route(START, post(serve))
        .route(CONFIRM, post(confirm))
        .route(READ, get(serve))
        .route(CART, put(serve))
        .route(DETAILS, put(serve))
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

fn reject(error: acceptance::Error) -> Result<Response, DbFailure> {
    use acceptance::Error::*;
    Ok(match error {
        Inactive => StatusCode::NOT_FOUND,
        Limited => StatusCode::TOO_MANY_REQUESTS,
        Internal => StatusCode::INTERNAL_SERVER_ERROR,
        Database(e) => return Err(e.into()),
        Storage(e) => return Err(e),
    }
    .into_response())
}
fn summary(o: acceptance::Order) -> serde_json::Value {
    json!({"number":format!("{:03}",o.number),"total_cents":o.total,"total_text":super::ordering::money(o.total,false),"pickup_estimate_minutes":o.minutes,"payment":"pay_at_pickup"})
}
fn answer(result: Outcome, retry: u32) -> serde_json::Value {
    match result {
        Outcome::Expired => json!({"outcome":"expired"}),
        Outcome::Processing => json!({"outcome":"processing","retry_after_seconds":retry}),
        Outcome::Accepted(o) => json!({"outcome":"accepted","order":summary(o)}),
        Outcome::Refused(k, r) => json!({"outcome":k,"reason":r}),
        Outcome::Incomplete(m) => json!({"outcome":"incomplete","missing":m}),
        Outcome::Reconfirm(c, q, d) => {
            let (quote, problems) = changes::quote(Some(*q));
            json!({"outcome":"reconfirm","changed":c,"quote":quote,"problems":problems,"details":changes::details(&d)})
        }
    }
}

fn unauthorized(name: &str, presented: bool) -> Response {
    let mut r = StatusCode::UNAUTHORIZED.into_response();
    r.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static(r#"LS-Session realm="ordering""#),
    );
    if presented {
        set_cookie(&mut r, name, "", 0)
    }
    r
}

async fn confirm(
    State(db): State<Database>,
    Extension(policy): Extension<Arc<Policy>>,
    PathValue(code): PathValue,
    req: Request,
) -> Result<Response, DbFailure> {
    use crate::ordering::confirmation::{Confirmation, Failure};
    use tokio::time::{Instant, timeout_at};
    let deadline = req
        .extensions()
        .get::<Instant>()
        .copied()
        .unwrap_or_else(Instant::now)
        + policy.budget;
    if !valid(&code) {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let (parts, body) = req.into_parts();
    let Ok((bytes, location)) = timeout_at(deadline, async {
        let bytes = axum::body::to_bytes(body, policy.body_limit).await;
        (bytes, db.location_by_code(&code).await)
    })
    .await
    else {
        return Ok(StatusCode::SERVICE_UNAVAILABLE.into_response());
    };
    let Some(location) = location?.filter(|v| v.active) else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let parsed = match &bytes {
        Err(_) => Err(super::Field {
            field: "body".into(),
            problem: "too_large".into(),
        }),
        Ok(bytes) => changes::confirmation(&parts.headers, bytes).map(|request| {
            let changes::Request::Confirm(rev, v) = request else {
                unreachable!()
            };
            (rev, v)
        }),
    };
    let name = format!("__Host-ls-o-{code}");
    let presented = cookie(&parts.headers, &name);
    let request = Confirmation {
        location,
        code: &code,
        digest: presented.and_then(|v| credential(&code, v)),
        input: parsed.as_ref().ok().copied(),
        sessions: &policy.settings,
        rules: &policy.rules,
        deadline,
        grace: policy.grace,
    };
    let take = || {
        let peer = parts
            .extensions
            .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
            .ok_or(acceptance::Error::Internal)?;
        policy
            .confirmations
            .take(peer.ip(), std::time::Instant::now)
            .ok_or(acceptance::Error::Limited)
    };
    match request
        .confirm(&db, take, |ticket, error| match error {
            None => policy
                .confirmations
                .refund(ticket, std::time::Instant::now()),
            Some(e) => policy.confirmations.failed_commit(
                ticket,
                e.as_database_error().and_then(|d| d.code()).as_deref(),
            ),
        })
        .await
    {
        Ok(outcome) => Ok(Json(answer(outcome, policy.retry)).into_response()),
        Err(Failure::Invalid) => Ok(super::validation_failed(vec![
            parsed.expect_err("invalid input"),
        ])),
        Err(Failure::Deadline) => Ok(StatusCode::SERVICE_UNAVAILABLE.into_response()),
        Err(Failure::Unauthorized) => Ok(unauthorized(&name, presented.is_some())),
        Err(Failure::Database(e)) => Err(e),
        Err(Failure::Decision(e)) => reject(e),
    }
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
    let bytes = axum::body::to_bytes(body, policy.body_limit).await;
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
    let Ok(bytes) = bytes else {
        return Ok(super::validation_failed(vec![super::Field {
            field: "body".into(),
            problem: "too_large".into(),
        }]));
    };
    let route = parts
        .extensions
        .get::<axum::extract::MatchedPath>()
        .map(|p| p.as_str());
    let change = if parts.method == Method::PUT {
        let parsed = changes::parse(
            &parts.headers,
            &bytes,
            route == Some(CART),
            policy.max_lines,
        );
        match parsed {
            Ok(value) => Some(value),
            Err(field) => return Ok(super::validation_failed(vec![field])),
        }
    } else {
        None
    };
    let name = format!("__Host-ls-o-{code}");
    let presented = cookie(&parts.headers, &name);
    let hash = presented.and_then(|v| credential(&code, v));
    let Some(session) = policy
        .settings
        .access(
            &mut tx,
            &code,
            hash,
            route == Some(START),
            parts.method == Method::PUT,
        )
        .await?
    else {
        return Ok(unauthorized(&name, presented.is_some()));
    };
    let body = match change {
        Some(changes::Request::Confirm(..)) => unreachable!("confirmation has its own route"),
        Some(changes::Request::Cart(input)) => {
            let (outcome, revision) =
                match cart::replace(&mut tx, session.id, input, policy.max_quantity).await {
                    Ok(value) => value,
                    Err(cart::Error::Inactive) => return Ok(missing()),
                    Err(cart::Error::Database(e)) => return Err(e.into()),
                    Err(cart::Error::Pricing(crate::pricing::Error::Malformed {
                        field,
                        reason,
                    })) => {
                        return Ok(super::validation_failed(vec![super::Field {
                            field,
                            problem: reason.into(),
                        }]));
                    }
                    Err(cart::Error::Pricing(crate::pricing::Error::CannotPrice { .. })) => {
                        return Ok(StatusCode::INTERNAL_SERVER_ERROR.into_response());
                    }
                };
            let (quote, problems) = changes::quote(revision);
            let mut data = json!({"outcome":outcome,"quote":quote,"problems":problems});
            if outcome == "locked" {
                data["reason"] = json!("order_accepted")
            }
            data
        }
        Some(changes::Request::Details(input)) => {
            match acceptance::late(&mut tx, session.id, input.allergy.as_deref()).await {
                Ok(Some(alert)) => {
                    json!({"outcome":"locked","reason":"order_accepted","details":changes::details(&details::read(&mut tx,session.id).await?),"allergy_alert":alert})
                }
                Ok(None) => {
                    let (outcome, d) = details::save(&mut tx, session.id, input).await?;
                    json!({"outcome":outcome,"details":changes::details(&d)})
                }
                Err(e) => return reject(e),
            }
        }
        None => {
            let latest = cart::latest(&mut tx, session.id).await?;
            let mut notices = vec![];
            let mut last = serde_json::Value::Null;
            if let Some(q) = &latest
                && let Some(outcome) = &q.outcome
            {
                let mut order = serde_json::Value::Null;
                if outcome == "accepted" {
                    order = match acceptance::order(&mut tx, q).await {
                        Ok(o) => summary(o),
                        Err(e) => return reject(e),
                    };
                    match acceptance::alerted(&mut tx,session.id).await{
                        Ok(true)=>notices.push(json!({"kind":"allergy_alert","text":"Your order was already placed and has not been changed. The restaurant has been shown your allergy answer. It has not confirmed that it can accommodate it. Please call the restaurant before you collect."})),
                        Ok(false)=>(),Err(e)=>return reject(e)
                    }
                } else if outcome == "expired" {
                    notices.push(json!({"kind":"staff_callback","text":"Simulated: staff would be asked to call the customer. Nothing was created."}))
                } else if outcome == "needs_staff" {
                    notices.push(json!({"kind":"call_restaurant","text":"No order was placed. Please call the restaurant to place this order."}))
                }
                last = json!({"outcome":outcome,"reason":q.reason,"revision":q.revision,"order":order});
            }
            let pending = if let Some(q) = &latest {
                sqlx::query!(r#"SELECT first_confirmed_at AS "first!", clock_timestamp() AS "now!"
                   FROM quote WHERE restaurant_id=$1 AND location_id=$2 AND ordering_session_id=$3
                   AND id=$4 AND status='current' AND outcome IS NULL AND first_confirmed_at IS NOT NULL"#,
                   tx.restaurant_id(),tx.location_id(),session.id,q.id)
                .fetch_optional(tx.connection()).await?
                .map(|p| json!({
                    "revision": q.revision,
                    "first_confirmed_at": super::ordering::instant(p.first),
                    "as_of": super::ordering::instant(p.now)
                }))
            } else {
                None
            };
            let (quote, problems) = changes::quote(latest);
            let details = changes::details(&details::read(&mut tx, session.id).await?);
            json!({"pending_confirmation":pending,"private_link":session.link,"session":{"expires_at":session.expires.to_rfc3339_opts(SecondsFormat::Secs,true)},
            "quote":quote,"problems":problems,"details":details,"last_outcome":last,"notices":notices})
        }
    };
    tx.commit().await?;
    let mut response = Json(body).into_response();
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
