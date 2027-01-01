use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::sync::Arc;

#[derive(Clone)]
struct Allowed;

pub(super) fn allowed(req: &Request) -> bool {
    req.extensions().get::<Allowed>().is_some()
}

fn route(req: &Request) -> Option<&str> {
    req.extensions()
        .get::<axum::extract::MatchedPath>()
        .map(|p| p.as_str())
}

fn vary(headers: &mut HeaderMap, name: &'static str) {
    let present = headers
        .get_all(header::VARY)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|field| field.trim().eq_ignore_ascii_case(name));
    if !present {
        headers.append(header::VARY, HeaderValue::from_static(name));
    }
}

pub(super) async fn headers(
    State(origins): State<Arc<Vec<String>>>,
    mut req: Request,
    next: Next,
) -> Response {
    if !req.uri().path().starts_with("/api/") {
        return next.run(req).await;
    }
    let mut values = req.headers().get_all(header::ORIGIN).iter();
    let allowed = values
        .next()
        .filter(|_| values.next().is_none())
        .and_then(|value| {
            origins
                .iter()
                .find(|origin| value.as_bytes() == origin.as_bytes())
        });
    if allowed.is_some() {
        req.extensions_mut().insert(Allowed);
    }
    let session = matches!(
        route(&req),
        Some(
            super::sessions::START
                | super::sessions::CONFIRM
                | super::sessions::READ
                | super::sessions::CART
                | super::sessions::DETAILS
        )
    );
    let mut response = next.run(req).await;
    let headers = response.headers_mut();
    vary(headers, "Origin");
    if let Some(origin) = allowed {
        if session {
            headers.insert(
                header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
                HeaderValue::from_static("true"),
            );
        }
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_str(origin).expect("validated origin"),
        );
    }
    response
}

pub(super) async fn preflight(req: Request, next: Next) -> Response {
    let tracking = route(&req) == Some(super::ordering::TRACKING);
    let confirm = route(&req) == Some(super::sessions::CONFIRM);
    let start = confirm || route(&req) == Some(super::sessions::START);
    let put = matches!(
        route(&req),
        Some(super::sessions::CART | super::sessions::DETAILS)
    );
    let method = if put {
        "PUT"
    } else if start {
        "POST"
    } else {
        "GET"
    };
    let requested = req
        .headers()
        .get_all(header::ACCESS_CONTROL_REQUEST_HEADERS);
    let has_headers = requested.iter().next().is_some();
    let invalid_headers = if tracking {
        let mut values = requested.iter();
        !values
            .next()
            .is_some_and(|v| v.as_bytes().trim_ascii().eq_ignore_ascii_case(b"x-ls-link"))
            || values.next().is_some()
    } else {
        !requested.iter().all(|v| {
            (start || put)
                && v.as_bytes().split(|b| *b == b',').all(|name| {
                    name.trim_ascii().eq_ignore_ascii_case(b"x-ls-request")
                        || (put || confirm)
                            && name.trim_ascii().eq_ignore_ascii_case(b"content-type")
                })
        })
    };
    if req.method() != Method::OPTIONS
        || !allowed(&req)
        || !req
            .headers()
            .get_all(header::ACCESS_CONTROL_REQUEST_METHOD)
            .iter()
            .eq([method])
        || invalid_headers
    {
        return next.run(req).await;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static(method),
    );
    headers.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static("600"),
    );
    if has_headers {
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static(if tracking {
                "x-ls-link"
            } else if put || confirm {
                "content-type, x-ls-request"
            } else {
                "x-ls-request"
            }),
        );
    }
    vary(headers, "Access-Control-Request-Method");
    vary(headers, "Access-Control-Request-Headers");
    response
}

#[test]
fn vary_preserves_all_fields_and_avoids_duplicates() {
    let mut headers = HeaderMap::new();
    headers.append(
        header::VARY,
        HeaderValue::from_static("Accept, Accept-Encoding"),
    );
    headers.append(header::VARY, HeaderValue::from_static("Accept-Language"));
    vary(&mut headers, "Origin");
    vary(&mut headers, "origin");
    assert!(headers.get_all(header::VARY).iter().eq([
        "Accept, Accept-Encoding",
        "Accept-Language",
        "Origin"
    ]));
    headers.insert(header::VARY, HeaderValue::from_static("Accept, ORIGIN"));
    vary(&mut headers, "Origin");
    assert_eq!(headers.len(), 1);
}
