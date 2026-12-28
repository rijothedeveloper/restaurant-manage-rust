use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::sync::Arc;

#[derive(Clone)]
struct Allowed;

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
    let mut response = next.run(req).await;
    let headers = response.headers_mut();
    vary(headers, "Origin");
    if let Some(origin) = allowed {
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_str(origin).expect("validated origin"),
        );
    }
    response
}

pub(super) async fn preflight(req: Request, next: Next) -> Response {
    if req.method() != Method::OPTIONS
        || req.extensions().get::<Allowed>().is_none()
        || !req
            .headers()
            .get_all(header::ACCESS_CONTROL_REQUEST_METHOD)
            .iter()
            .map(HeaderValue::as_bytes)
            .eq([b"GET".as_slice()])
        || req
            .headers()
            .contains_key(header::ACCESS_CONTROL_REQUEST_HEADERS)
    {
        return next.run(req).await;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET"),
    );
    headers.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static("600"),
    );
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
