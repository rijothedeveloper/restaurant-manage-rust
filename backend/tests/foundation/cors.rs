use super::*;
use menu_fixture::with_menu;
use reqwest::header::HeaderMap;

const ORIGIN: &str = "http://127.0.0.1:5173";
const OTHER: &str = "http://127.0.0.1:5174";
const PROFILE: &str = "/api/v1/o/all-hours";
const MENU: &str = "/api/v1/o/all-hours/menu";
const REQUEST_METHOD: &str = "access-control-request-method";

fn start(db: &CopyDb, origins: &str, limit: &str) -> Process {
    Process::new(start_program(
        binary(),
        &db.url("DATABASE_URL"),
        &[
            ("CORS_ALLOWED_ORIGINS", origins),
            ("PUBLIC_RATE_LIMIT_REQUESTS", limit),
            ("FRONTEND_DIR", "tests/support/site"),
        ],
    ))
}

fn policy(headers: &HeaderMap, applies: bool, allowed: Option<&str>, preflight: bool) {
    assert!(!headers.contains_key("allow"));
    let mut actual: Vec<_> = headers
        .iter()
        .filter(|(name, _)| name.as_str().starts_with("access-control-"))
        .map(|(k, v)| (k.as_str(), v.to_str().unwrap()))
        .collect();
    let mut expected = Vec::new();
    if let Some(origin) = allowed {
        expected.push(("access-control-allow-origin", origin));
    }
    let mut vary: Vec<_> = headers
        .get_all("vary")
        .iter()
        .flat_map(|v| v.to_str().unwrap().split(','))
        .map(str::trim)
        .collect();
    let mut names = Vec::new();
    if applies {
        names.push("Origin");
    }
    if preflight {
        expected.extend([
            ("access-control-allow-methods", "GET"),
            ("access-control-max-age", "600"),
        ]);
        names.extend([
            "Access-Control-Request-Method",
            "Access-Control-Request-Headers",
        ]);
    }
    actual.sort();
    expected.sort();
    vary.sort();
    names.sort();
    assert_eq!(actual, expected);
    assert_eq!(vary, names);
}

async fn check(
    request: reqwest::RequestBuilder,
    status: u16,
    applies: bool,
    allowed: Option<&str>,
) -> String {
    let response = request.send().await.unwrap();
    assert_eq!(response.status().as_u16(), status, "{}", response.url());
    policy(response.headers(), applies, allowed, status == 204);
    let id = response.headers()["x-request-id"]
        .to_str()
        .unwrap()
        .to_owned();
    let body = response.bytes().await.unwrap();
    match status {
        204 => assert!(body.is_empty()),
        200 => assert!(!body.is_empty()),
        _ => {
            let (code, message) = match status {
                404 => ("not_found", "Not found."),
                429 => ("rate_limited", "Too many requests."),
                500 => ("internal", "Internal error."),
                503 => ("unavailable", "Service unavailable."),
                _ => panic!(),
            };
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                json!({"error":{"code":code,"message":message,"request_id":id,"fields":[]}})
            );
        }
    }
    id
}

#[tokio::test]
async fn exact_origins_only() {
    let db = with_menu().await;
    let p = start(&db, ORIGIN, "100");
    let c = client();
    let get = || c.get(format!("{}{PROFILE}", p.base));
    check(get().header("origin", ORIGIN), 200, true, Some(ORIGIN)).await;
    check(get(), 200, true, None).await;
    for bad in [
        "http://localhost:5173",
        OTHER,
        "http://127.0.0.1:51730",
        "https://127.0.0.1:5173",
        "http://127.0.0.1:5173.example.com",
        "http://x127.0.0.1:5173",
        "http://127.0.0.1:5173/",
        "HTTP://127.0.0.1:5173",
        "null",
        "invalid",
        "*",
    ] {
        check(get().header("origin", bad), 200, true, None).await;
    }
    for second in [ORIGIN, OTHER] {
        check(
            get().header("origin", ORIGIN).header("origin", second),
            200,
            true,
            None,
        )
        .await;
    }
    p.finish();
}

#[tokio::test]
async fn routes_and_preflights() {
    let db = with_menu().await;
    let c = client();
    for enabled in [false, true] {
        let p = start(&db, if enabled { ORIGIN } else { "" }, "100");
        let allowed = enabled.then_some(ORIGIN);
        let options = |path: &str| c.request(Method::OPTIONS, format!("{}{path}", p.base));
        for path in [PROFILE, MENU] {
            check(
                c.get(format!("{}{path}", p.base)).header("origin", ORIGIN),
                200,
                enabled,
                allowed,
            )
            .await;
            let ask = || options(path).header("origin", ORIGIN);
            check(
                ask().header(REQUEST_METHOD, "GET"),
                if enabled { 204 } else { 404 },
                enabled,
                allowed,
            )
            .await;
            check(ask(), 404, enabled, allowed).await;
            check(
                options(path).header(REQUEST_METHOD, "GET"),
                404,
                enabled,
                None,
            )
            .await;
            check(
                options(path)
                    .header("origin", OTHER)
                    .header(REQUEST_METHOD, "GET"),
                404,
                enabled,
                None,
            )
            .await;
            check(
                ask().header("origin", OTHER).header(REQUEST_METHOD, "GET"),
                404,
                enabled,
                None,
            )
            .await;
            for method in ["POST", "HEAD", "get", "GET, POST"] {
                check(ask().header(REQUEST_METHOD, method), 404, enabled, allowed).await;
            }
            check(
                ask()
                    .header(REQUEST_METHOD, "GET")
                    .header(REQUEST_METHOD, "GET"),
                404,
                enabled,
                allowed,
            )
            .await;
            check(
                ask()
                    .header(REQUEST_METHOD, "GET")
                    .header("access-control-request-headers", "X-Probe"),
                404,
                enabled,
                allowed,
            )
            .await;
        }
        for path in [
            "/health",
            "/o/all-hours",
            "/assets/site.js",
            "/assets/missing",
            "/api",
            "/apix",
            "/api/unknown",
        ] {
            let applies = enabled && path.starts_with("/api/");
            check(
                options(path)
                    .header("origin", ORIGIN)
                    .header(REQUEST_METHOD, "GET"),
                404,
                applies,
                applies.then_some(ORIGIN),
            )
            .await;
            check(
                c.get(format!("{}{path}", p.base)).header("origin", ORIGIN),
                if matches!(path, "/health" | "/o/all-hours" | "/assets/site.js") {
                    200
                } else {
                    404
                },
                applies,
                applies.then_some(ORIGIN),
            )
            .await;
        }
        p.finish();
    }
}

#[tokio::test]
async fn counted_and_logged() {
    let db = with_menu().await;
    let p = start(&db, ORIGIN, "1");
    let ask = || {
        client()
            .request(Method::OPTIONS, format!("{}{PROFILE}", p.base))
            .header("origin", ORIGIN)
            .header(REQUEST_METHOD, "GET")
    };
    let first = check(ask(), 204, true, Some(ORIGIN)).await;
    let second = check(ask(), 429, true, Some(ORIGIN)).await;
    check(
        client()
            .get(format!("{}{MENU}", p.base))
            .header("origin", ORIGIN),
        429,
        true,
        Some(ORIGIN),
    )
    .await;
    check(
        client()
            .get(format!("{}{MENU}", p.base))
            .header("origin", OTHER),
        429,
        true,
        None,
    )
    .await;
    let lines = p.finish();
    count_events(&lines, 4, 0, 0);
    for (id, status) in [(first, 204), (second, 429)] {
        let matching: Vec<_> = lines.iter().filter(|e| e["request_id"] == id).collect();
        assert_eq!(matching.len(), 1);
        let line = matching[0];
        assert_eq!(line["event"], "request");
        assert_eq!(line["route"], "/api/v1/o/{code}");
        assert_eq!(line["method"], "OPTIONS");
        assert_eq!(line["status"], status);
    }
}

#[tokio::test]
async fn errors_keep_policy() {
    let db = with_menu().await;
    let p = start(&db, &format!("{ORIGIN},{OTHER}"), "100");
    let errors = async |path: &str, status| {
        for origin in [ORIGIN, OTHER, "null"] {
            check(
                client()
                    .get(format!("{}{path}", p.base))
                    .header("origin", origin),
                status,
                true,
                (origin != "null").then_some(origin),
            )
            .await;
        }
    };
    errors("/api/v1/o/unknown", 404).await;
    errors("/api/unknown", 404).await;
    db.control("disable");
    errors(MENU, 503).await;
    db.control("enable");
    db.fixture("REVOKE SELECT ON menu_item FROM ls_app").await;
    errors(MENU, 500).await;
    p.finish();
}
