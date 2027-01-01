use super::*;
use reqwest::header::{CONTENT_TYPE, HeaderMap, LAST_MODIFIED};

const SITE: &str = "tests/support/site";
const PAGE: &str = "/o/{code}";
const ASSET: &str = "/assets/{*path}";
const HTML: &[u8] = include_bytes!("../support/site/index.html");

struct Site {
    process: Process,
    client: reqwest::Client,
    answers: Vec<(Answer, &'static str)>,
}

impl Site {
    fn start(db: &CopyDb, dir: &str, limit: &str) -> Self {
        Self {
            process: Process::new(start_program(
                binary(),
                &db.url("DATABASE_URL"),
                &[("FRONTEND_DIR", dir), ("PUBLIC_RATE_LIMIT_REQUESTS", limit)],
            )),
            client: reqwest::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap(),
            answers: vec![],
        }
    }

    async fn check(
        &mut self,
        method: Method,
        path: &str,
        route: &'static str,
        status: u16,
        header: Option<(&str, &str)>,
    ) -> HeaderMap {
        let mut request = self
            .client
            .request(method.clone(), format!("{}{path}", self.process.base));
        if let Some((key, value)) = header {
            request = request.header(key, value);
        }
        let start = Instant::now();
        let response = request.send().await.unwrap();
        assert_eq!(response.status().as_u16(), status, "{method} {path}");
        let headers = response.headers().clone();
        assert!(!headers.contains_key("allow") && !headers.contains_key("location"));
        let id = headers["x-request-id"].to_str().unwrap().to_owned();
        assert_eq!(uuid::Uuid::parse_str(&id).unwrap().get_version_num(), 7);
        assert!(self.answers.iter().all(|(a, _)| a.id != id));
        let body = response.bytes().await.unwrap();
        if method == Method::HEAD || status == 304 {
            assert!(body.is_empty());
        } else if status == 404 {
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                json!({"error":{"code":"not_found","message":"Not found.","fields":[],"request_id":id}})
            );
        } else if status == 200 && matches!(route, PAGE | ASSET) {
            for (key, expected) in [
                (
                    "content-security-policy",
                    "default-src 'self'; frame-ancestors 'none'",
                ),
                ("x-frame-options", "DENY"),
            ] {
                assert_eq!(headers.get_all(key).iter().collect::<Vec<_>>(), [expected]);
            }
            assert!(!headers.contains_key("cache-control"));
            let (mime, bytes): (&str, &[u8]) = match path {
                "/assets/site.js" => (
                    "text/javascript",
                    include_bytes!("../support/site/assets/site.js"),
                ),
                "/assets/site.css" => (
                    "text/css",
                    include_bytes!("../support/site/assets/site.css"),
                ),
                _ => ("text/html; charset=utf-8", HTML),
            };
            assert_eq!(headers[CONTENT_TYPE], mime);
            assert_eq!(body.as_ref(), bytes);
        } else if status == 200 && route == "/health" {
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                json!({"status":"ok"})
            );
        }
        self.answers.push((
            Answer {
                id,
                method,
                status,
                elapsed: start.elapsed(),
            },
            route,
        ));
        headers
    }

    async fn get(&mut self, path: &str, route: &'static str, status: u16) -> HeaderMap {
        self.check(Method::GET, path, route, status, None).await
    }

    fn finish(self) {
        let lines = self.process.finish();
        count_events(&lines, self.answers.len(), 0, 0);
        for (answer, route) in self.answers {
            answer.check(&lines, route, None);
        }
        for private in [
            SITE,
            "missing-build",
            "site.js",
            "site.css",
            "index.html",
            "no-such-place",
            "absent.js",
            "Bad",
        ] {
            assert!(
                !lines.iter().any(|line| line.to_string().contains(private)),
                "private value logged"
            );
        }
    }
}

#[tokio::test]
async fn page_assets_headers_methods_and_conditionals() {
    let db = CopyDb::new();
    let mut site = Site::start(&db, SITE, "120");
    for (path, route) in [
        ("/o/all-hours", PAGE),
        ("/assets/site.js", ASSET),
        ("/assets/site.css", ASSET),
    ] {
        let headers = site.get(path, route, 200).await;
        site.check(Method::GET, path, route, 200, Some(("Range", "bytes=0-2")))
            .await;
        site.check(
            Method::GET,
            path,
            route,
            304,
            Some((
                "If-Modified-Since",
                headers[LAST_MODIFIED].to_str().unwrap(),
            )),
        )
        .await;
        for method in [Method::HEAD, Method::POST] {
            site.check(method, path, route, 404, None).await;
        }
    }
    site.get("/o/no-such-place", PAGE, 200).await;
    db.control("disable");
    site.get("/o/all-hours", PAGE, 200).await;
    site.get("/assets/site.js", ASSET, 200).await;
    db.control("enable");
    site.finish();
}

#[tokio::test]
async fn code_form_and_file_boundaries() {
    let db = CopyDb::new();
    let mut site = Site::start(&db, SITE, "120");
    site.get("/o/all-hours", PAGE, 200).await;
    site.get("/assets/site.js", ASSET, 200).await;
    for path in ["/o/Bad", "/o/%00", "/o/%FF"] {
        site.get(path, PAGE, 404).await;
    }
    // Encode the separator too so the client's URL parser cannot remove the traversal.
    for path in [
        "/assets/absent.js",
        "/assets/",
        "/assets/%2e%2e%2findex.html",
        "/assets/%FF",
        "/assets/%00",
        "/assets/site.js/",
    ] {
        site.get(path, ASSET, 404).await;
    }
    for path in [
        "/",
        "/index.html",
        "/o",
        "/o/all-hours/",
        "/assets",
        "/favicon.ico",
    ] {
        site.get(path, "unmatched", 404).await;
    }
    site.finish();
}

#[tokio::test]
async fn missing_build_still_healthy() {
    let db = CopyDb::new();
    let mut site = Site::start(&db, "tests/support/missing-build", "120");
    site.get("/health", "/health", 200).await;
    site.get("/o/all-hours", PAGE, 404).await;
    site.get("/assets/site.js", ASSET, 404).await;
    site.finish();
}

#[tokio::test]
async fn files_do_not_spend_the_public_limit() {
    let db = populated().await;
    let mut site = Site::start(&db, SITE, "1");
    for _ in 0..2 {
        site.get("/o/all-hours", PAGE, 200).await;
        site.get("/assets/site.css", ASSET, 200).await;
    }
    for status in [200, 429] {
        site.get("/api/v1/o/all-hours", "/api/v1/o/{code}", status)
            .await;
    }
    site.finish();
}

#[test]
fn directory_is_private_on_configuration_error() {
    let out = binary()
        .env("FRONTEND_DIR", SITE)
        .env("APP_ENV", "local")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty() && out.stderr == b"Missing or invalid setting: DATABASE_URL\n");
}

#[tokio::test]
async fn tracking_page_has_the_same_file_headers_and_no_limit() {
    let db = populated().await;
    let mut site = Site::start(&db, SITE, "1");
    for path in ["/o/all-hours/order", "/o/not-known/order"] {
        site.get(path, PAGE, 200).await;
    }
    for path in [
        "/o/INVALID/order",
        "/o/all-hours/order/",
        "/o/all-hours/order/more",
    ] {
        site.get(path, PAGE, 404).await;
    }
    site.get("/api/v1/o/all-hours", "/api/v1/o/{code}", 200)
        .await;
    site.process.finish();
    let mut missing = Site::start(&db, "tests/support/missing-build", "1");
    missing.get("/o/all-hours/order", PAGE, 404).await;
    missing.get("/health", "/health", 200).await;
    missing.process.finish();
}
