mod support;
use axum::{Router, routing::get};
use reqwest::Method;
use std::time::{Duration, Instant};
use support::{CopyDb, Logs, Server};
use tokio::net::TcpListener;

#[tokio::test]
async fn real_migrations_and_loopback_only() {
    let db = CopyDb::new();
    let server = Server::start(db.config(), logicshades::db::MIGRATIONS, Router::new()).await;
    assert_ne!(server.health(200).await, server.health(200).await);
    db.fixture(
        "DELETE FROM schema_migrations WHERE version=(SELECT max(version) FROM schema_migrations)",
    )
    .await;
    server.health(503).await;
    db.fixture("DROP TABLE schema_migrations").await;
    let empty = Server::start(db.config(), &[], Router::new()).await;
    empty.health(200).await;
}

#[tokio::test]
async fn unavailable_at_start() {
    let logs = Logs::default();
    let _guard = logs.capture();
    let db = CopyDb::new();
    db.control("disable");
    let server = Server::start(db.config(), &[], Router::new()).await;
    logs.assert_reason(server.health(503).await, "database_unreachable");
    db.control("enable");
    server.health(200).await;
}

#[tokio::test]
async fn pooled_connection_outage_and_recovery() {
    let logs = Logs::default();
    let _guard = logs.capture();
    let db = CopyDb::new();
    let server = Server::start(db.config(), &[], Router::new()).await;
    server.health(200).await;
    let mut observer = db.app().await;
    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT usename FROM pg_stat_activity
         WHERE datname = current_database() AND pid <> pg_backend_pid()
           AND backend_type = 'client backend'",
    )
    .fetch_all(&mut observer)
    .await
    .unwrap();
    assert_eq!(roles, ["ls_app"]);
    db.control("disable");
    logs.assert_reason(server.health(503).await, "database_unreachable");
    db.control("enable");
    server.health(200).await;
}

#[tokio::test]
async fn absent_unreadable_missing_and_newer_migrations() {
    let logs = Logs::default();
    let _guard = logs.capture();
    let db = CopyDb::new();
    let server = Server::start(db.config(), logicshades::db::MIGRATIONS, Router::new()).await;
    db.fixture("ALTER TABLE schema_migrations RENAME TO saved_migrations")
        .await;
    logs.assert_reason(server.health(503).await, "migration_missing");
    db.fixture("ALTER TABLE saved_migrations RENAME TO schema_migrations; REVOKE SELECT ON schema_migrations FROM ls_app").await;
    logs.assert_reason(server.health(503).await, "migration_missing");
    db.fixture(
        "GRANT SELECT ON schema_migrations TO ls_app;
        CREATE TABLE latest AS SELECT max(version) AS version FROM schema_migrations;
        DELETE FROM schema_migrations WHERE version=(SELECT version FROM latest);
        INSERT INTO schema_migrations VALUES ('99999999999999')",
    )
    .await;
    logs.assert_reason(server.health(503).await, "migration_missing");
    db.fixture("INSERT INTO schema_migrations SELECT version FROM latest")
        .await;
    server.health(200).await;
}

// Use longer, distinct limits so a short scheduling stall is a small fraction
// of the budget. Even the upper bound is below a doubled or default timeout.
fn assert_health_deadline(elapsed: Duration, limit: Duration) {
    assert!(
        (limit..limit + limit / 5).contains(&elapsed),
        "health took {elapsed:?} for a {limit:?} limit"
    );
}

#[tokio::test]
async fn silent_listener_is_bounded_by_health_deadline() {
    let db = CopyDb::new();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut config = db.config();
    config.database = config.database.port(listener.local_addr().unwrap().port());
    let limit = Duration::from_millis(1250);
    config.health_timeout = limit;
    let server = Server::start(config, &[], Router::new()).await;
    let start = Instant::now();
    let (result, _) = tokio::join!(
        tokio::time::timeout(Duration::from_secs(4), listener.accept()),
        server.health(503)
    );
    let _socket = result.unwrap().unwrap();
    assert_health_deadline(start.elapsed(), limit);
}

#[tokio::test]
async fn errors_are_sanitized() {
    let db = CopyDb::new();
    let extra = Router::new().route("/fail", get(|| async { panic!("test handler failure") }));
    let server = Server::start(db.config(), &[], extra).await;
    server.expect(Method::GET, "/healthz", 404).await;
    server.expect(Method::GET, "/missing", 404).await;
    server.expect(Method::POST, "/health", 404).await;
    server.expect(Method::POST, "/fail", 404).await;
    let head = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap()
        .head(format!("{}/health", server.base))
        .send()
        .await
        .unwrap();
    assert_eq!(head.status(), 404);
    server.expect(Method::GET, "/fail", 500).await;
}

#[tokio::test]
async fn role_ownership_and_insufficient_privileges() {
    let db = CopyDb::new();
    let mut conn = db.app().await;
    let restricted: bool = sqlx::query_scalar(
        "SELECT current_user='ls_app' AND rolcanlogin
        AND NOT (rolsuper OR rolbypassrls OR rolcreatedb OR rolcreaterole)
        AND NOT EXISTS (SELECT FROM pg_database WHERE datdba=r.oid)
        AND NOT EXISTS (SELECT FROM pg_namespace WHERE nspowner=r.oid)
        AND NOT EXISTS (SELECT FROM pg_class WHERE relowner=r.oid)
        FROM pg_roles r WHERE rolname=current_user",
    )
    .fetch_one(&mut conn)
    .await
    .unwrap();
    assert!(restricted);
    for sql in [
        "CREATE TABLE public.forbidden(id int)",
        "CREATE TEMP TABLE forbidden(id int)",
        "CREATE SCHEMA forbidden",
        "CREATE DATABASE forbidden",
        "CREATE ROLE forbidden",
    ] {
        let err = sqlx::query(sql).execute(&mut conn).await.unwrap_err();
        assert_eq!(
            err.as_database_error().and_then(|e| e.code()).as_deref(),
            Some("42501"),
            "{sql}"
        );
    }
}

async fn isolated_write(db: &CopyDb, id: i32, barrier: &tokio::sync::Barrier) {
    db.fixture("CREATE TABLE fixture(id int); GRANT SELECT,INSERT ON fixture TO ls_app")
        .await;
    let mut conn = db.app().await;
    barrier.wait().await;
    sqlx::query("INSERT INTO fixture VALUES ($1)")
        .bind(id)
        .execute(&mut conn)
        .await
        .unwrap();
    barrier.wait().await;
    let ids: Vec<i32> = sqlx::query_scalar("SELECT id FROM fixture")
        .fetch_all(&mut conn)
        .await
        .unwrap();
    assert_eq!(ids, [id]);
}

#[tokio::test]
async fn concurrent_copies_are_isolated() {
    for _ in 0..3 {
        let (a, b) = (CopyDb::new(), CopyDb::new());
        let barrier = tokio::sync::Barrier::new(2);
        tokio::join!(
            isolated_write(&a, 1, &barrier),
            isolated_write(&b, 2, &barrier)
        );
    }
}

fn binary() -> std::process::Command {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_logicshades"));
    cmd.env_clear().env("PRIVATE_LINK_KEY", "0".repeat(64));
    cmd
}

#[test]
fn rejected_settings_never_echo_values() {
    let db = CopyDb::new();
    for app in [None, Some(""), Some("unsupported-marker")] {
        let mut cmd = binary();
        cmd.env("DATABASE_URL", db.url("DATABASE_URL"));
        if let Some(v) = app {
            cmd.env("APP_ENV", v);
        }
        let out = cmd.output().unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty() && out.stderr == b"Missing or invalid setting: APP_ENV\n");
    }
    for url in [None, Some("invalid-marker")] {
        let mut cmd = binary();
        cmd.env("APP_ENV", "local");
        if let Some(v) = url {
            cmd.env("DATABASE_URL", v);
        }
        let out = cmd.output().unwrap();
        assert!(!out.status.success());
        assert!(
            out.stdout.is_empty() && out.stderr == b"Missing or invalid setting: DATABASE_URL\n"
        );
    }
}

#[tokio::test]
async fn log_allowlist_and_marker_password() {
    use serde_json::Value;
    let db = CopyDb::new();
    let logs = Logs::default();
    let _guard = logs.capture();
    let marker = uuid::Uuid::now_v7().simple().to_string();
    let url = format!(
        "postgres://ls_app:{marker}@{}",
        db.url("DATABASE_URL").split_once('@').unwrap().1
    );
    let config = logicshades::config::Config::parse(|name| {
        Ok(match name {
            "APP_ENV" => Some("local".into()),
            "PRIVATE_LINK_KEY" => {
                Some("0000000000000000000000000000000000000000000000000000000000000000".into())
            }
            "DATABASE_URL" => Some(url.clone()),
            "HEALTH_TIMEOUT_MS" => Some("250".into()),
            _ => None,
        })
    })
    .unwrap();
    let server = Server::start(config, &[], Router::new()).await;
    let base = &server.base;
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    let health = client
        .get(format!("{base}/health?{marker}"))
        .header("X-Request-Id", &marker)
        .send()
        .await
        .map_err(|_| ())
        .expect("health request failed");
    let unknown = client
        .post(format!("{base}/{marker}"))
        .body(marker.clone())
        .send()
        .await
        .map_err(|_| ())
        .expect("unknown route request failed");
    assert_eq!(health.status(), 503);
    assert_eq!(unknown.status(), 404);
    let id = health.headers()["x-request-id"]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(!health.text().await.unwrap().contains(&marker));
    let logs = logs.text();
    assert!(!logs.contains(&marker) && !logs.contains("postgres://"));
    let lines: Vec<Value> = logs
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 4);
    for line in &lines {
        assert!(line["time"].as_str().unwrap().ends_with('Z'));
        assert!(line["level"].is_string());
        let fields: &[&str] = match line["event"].as_str().unwrap() {
            "started" => &["port"],
            "health_failed" => &["request_id", "reason"],
            "request" => &["request_id", "method", "route", "status", "duration_ms"],
            _ => panic!("unexpected log event"),
        };
        assert_eq!(line.as_object().unwrap().len(), fields.len() + 3);
        assert!(fields.iter().all(|key| line.get(*key).is_some()));
    }
    assert_eq!(
        lines[0]["port"],
        reqwest::Url::parse(base).unwrap().port().unwrap()
    );
    assert_eq!(lines[1]["reason"], "database_unreachable");
    assert_eq!(lines[1]["request_id"], id);
    assert_eq!(lines[2]["request_id"], id);
    assert_eq!(lines[2]["route"], "/health");
    assert_eq!(lines[2]["status"], 503);
    assert_eq!(lines[3]["route"], "unmatched");
    assert_eq!(lines[3]["status"], 404);
}

#[tokio::test]
async fn blocked_migration_read_and_pool_wait_share_one_limit() {
    use sqlx::{Connection, PgConnection};
    let db = CopyDb::new();
    let mut cfg = db.config();
    cfg.pool_max = 1;
    let limit = Duration::from_millis(1500);
    cfg.health_timeout = limit;
    let server = Server::start(cfg, logicshades::db::MIGRATIONS, Router::new()).await;
    server.health(200).await;
    let mut owner = PgConnection::connect(&db.url("MIGRATION_DATABASE_URL"))
        .await
        .unwrap();
    let mut lock = owner.begin().await.unwrap();
    sqlx::query("LOCK TABLE schema_migrations IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .unwrap();
    let mut observer = db.app().await;
    let blocked = async {
        loop {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT FROM pg_locks
                WHERE relation='schema_migrations'::regclass AND NOT granted
                AND database=(SELECT oid FROM pg_database WHERE datname=current_database()))",
            )
            .fetch_one(&mut observer)
            .await
            .unwrap();
            if waiting {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let start = Instant::now();
        server.health(503).await;
        assert_health_deadline(start.elapsed(), limit);
    };
    let first = async {
        let start = Instant::now();
        server.health(503).await;
        assert_health_deadline(start.elapsed(), limit);
    };
    tokio::time::timeout(Duration::from_secs(6), async {
        tokio::join!(first, blocked);
    })
    .await
    .unwrap();
    lock.rollback().await.unwrap();
    server.health(200).await;
}

struct Backend(std::process::Child);

impl Drop for Backend {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start_backend(url: &str) -> (Backend, u16, std::thread::JoinHandle<String>) {
    start_program(binary(), url, &[])
}

fn start_program(
    mut program: std::process::Command,
    url: &str,
    settings: &[(&str, &str)],
) -> (Backend, u16, std::thread::JoinHandle<String>) {
    use std::io::{BufRead, BufReader, Read};
    use std::process::Stdio;

    // Wait for this child's startup event before sending any requests. Retry
    // if another process took the chosen port before the binary could bind.
    (0..5)
        .find_map(|_| {
            let port = std::net::TcpListener::bind("127.0.0.1:0")
                .unwrap()
                .local_addr()
                .unwrap()
                .port();
            let mut child = Backend(
                program
                    .env("APP_ENV", "local")
                    .env("DATABASE_URL", url)
                    .env("PORT", port.to_string())
                    .env("TOKIO_WORKER_THREADS", "1")
                    .envs(settings.iter().copied())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap(),
            );
            let stdout = child.0.stdout.take().unwrap();
            let (send, ready) = std::sync::mpsc::channel();
            let reader = std::thread::spawn(move || {
                let mut lines = BufReader::new(stdout);
                let mut text = String::new();
                lines.read_line(&mut text).unwrap();
                send.send(!text.is_empty()).unwrap();
                lines.read_to_string(&mut text).unwrap();
                text
            });
            if ready.recv_timeout(Duration::from_secs(5)).unwrap() {
                return Some((child, port, reader));
            }
            let error = std::io::read_to_string(child.0.stderr.take().unwrap()).unwrap();
            assert!(
                error.trim() == "Cannot listen on PORT",
                "backend startup failed"
            );
            None
        })
        .expect("no available loopback port")
}

#[tokio::test]
async fn binary_logs_each_migrated_health_request() {
    use serde_json::{Value, json};

    let db = CopyDb::new();
    let url = db.url("DATABASE_URL");
    let marker = uuid::Uuid::now_v7().simple().to_string();
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();

    let (mut child, port, reader) = start_backend(&url);
    let mut expected = vec![json!({"event":"started","level":"info","port":port})];
    let mut ids = std::collections::HashSet::new();
    for (path, status, count) in [
        ("/health", 200, 4),
        ("/healthz", 404, 2),
        ("/health", 503, 3),
    ] {
        if status == 503 {
            db.fixture("DELETE FROM schema_migrations WHERE version=(SELECT max(version) FROM schema_migrations)").await;
        }
        for _ in 0..count {
            let response = client
                .get(format!("http://127.0.0.1:{port}{path}?{marker}"))
                .header("X-Request-Id", &marker)
                .send()
                .await
                .map_err(|_| ())
                .expect("binary request failed");
            assert_eq!(response.status(), status);
            let id = response.headers()["x-request-id"]
                .to_str()
                .unwrap()
                .to_owned();
            assert!(ids.insert(uuid::Uuid::parse_str(&id).unwrap()));
            let body = response.json::<Value>().await.unwrap();
            if status == 503 {
                assert!(body["error"]["request_id"] == id);
                expected.push(json!({
                    "level": "warn", "event": "health_failed",
                    "request_id": id, "reason": "migration_missing"
                }));
            }
            let route = if status == 404 {
                "unmatched"
            } else {
                "/health"
            };
            expected.push(json!({
                "level": "info", "event": "request", "request_id": id,
                "method": "GET", "route": route, "status": status
            }));
        }
    }

    // Middleware logs before returning each response. Drain to EOF to catch duplicates.
    let stderr = child.0.stderr.take().unwrap();
    drop(child);
    assert!(std::io::read_to_string(stderr).unwrap().is_empty());
    let text = reader.join().unwrap();
    let parsed = reqwest::Url::parse(&url).unwrap();
    for forbidden in [
        marker.as_str(),
        parsed.password().unwrap(),
        "postgres://",
        "postgresql://",
        "schema_migrations",
        "sqlx::",
        "SELECT ",
    ] {
        assert!(!text.contains(forbidden), "unexpected data in backend logs");
    }
    let mut actual = Vec::new();
    for line in text.lines() {
        let mut event: Value = serde_json::from_str(line).unwrap();
        let fields = event.as_object_mut().unwrap();
        let time = fields.remove("time").unwrap();
        assert!(time.as_str().unwrap().ends_with('Z'));
        if fields["event"] == "request" {
            assert!(fields.remove("duration_ms").unwrap().is_u64());
        }
        actual.push(event);
    }
    // Report counts only, never raw subprocess output.
    for status in [200, 404, 503] {
        let requests = actual.iter().filter(|e| e["status"] == status).count();
        println!("HTTP {status} request events: {requests}");
    }
    let failures = actual
        .iter()
        .filter(|e| e["event"] == "health_failed")
        .count();
    println!("health_failed events: {failures}");
    assert_eq!(actual.len(), expected.len());
    assert!(
        actual == expected,
        "incorrect or miscorrelated backend log events"
    );
}

use logicshades::{db::MIGRATIONS, http};
use serde_json::{Value, json};
use support::routes;

fn example() -> std::process::Command {
    let path = std::path::Path::new(env!("CARGO_BIN_EXE_logicshades"))
        .with_file_name("examples")
        .join("probe");
    let mut cmd = std::process::Command::new(path);
    cmd.env_clear().env("PRIVATE_LINK_KEY", "0".repeat(64));
    cmd
}

async fn populated() -> CopyDb {
    let db = CopyDb::new();
    db.fixture(include_str!("../../dev/restaurants.sql")).await;
    db.fixture(include_str!("../../dev/locations.sql")).await;
    db
}

struct Process {
    child: Backend,
    base: String,
    reader: std::thread::JoinHandle<String>,
}

impl Process {
    fn probe(url: &str, settings: &[(&str, &str)]) -> Self {
        Self::new(start_program(example(), url, settings))
    }
    fn new((child, port, reader): (Backend, u16, std::thread::JoinHandle<String>)) -> Self {
        Self {
            child,
            base: format!("http://127.0.0.1:{port}"),
            reader,
        }
    }
    fn finish(mut self) -> Vec<Value> {
        assert!(self.child.0.try_wait().unwrap().is_none());
        self.collect_events()
    }

    fn collect_events(mut self) -> Vec<Value> {
        let stderr = self.child.0.stderr.take().unwrap();
        drop(self.child);
        let err = std::io::read_to_string(stderr).unwrap();
        assert!(err.is_empty(), "unexpected stderr");
        events(&self.reader.join().unwrap())
    }
}

fn events(text: &str) -> Vec<Value> {
    for forbidden in [
        routes::MARKER,
        "postgres:",
        "postgresql:",
        "SELECT ",
        "restaurant",
        "all-hours",
        "annex",
        "unknown-marker",
        "%FF",
        "permission denied",
        "schema_migrations",
        "ls_app",
    ] {
        assert!(!text.contains(forbidden), "unexpected log content");
    }
    text.lines()
        .map(|line| serde_json::from_str(line).expect("structured event"))
        .collect()
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(6))
        .build()
        .unwrap()
}

struct Answer {
    id: String,
    method: Method,
    status: u16,
    elapsed: Duration,
}

async fn call(base: &str, method: Method, path: &str, status: u16) -> Answer {
    let client = client();
    let start = Instant::now();
    let (actual, headers, body) = support::send(&client, base, method.clone(), path).await;
    let elapsed = start.elapsed();
    assert_eq!(actual, status);
    let id = headers["x-request-id"].to_str().unwrap().to_owned();
    if method == Method::HEAD {
        assert!(body.is_empty())
    } else {
        let expected = match status {
            200 if path == "/health" => json!({"status":"ok"}),
            200 if path == "/probe/panic/background" => json!({"panicked":true}),
            200 => json!({"ok":true}),
            _ => {
                let (code, message) = match status {
                    404 => ("not_found", "Not found."),
                    429 => ("rate_limited", "Too many requests."),
                    500 => ("internal", "Internal error."),
                    503 => ("unavailable", "Service unavailable."),
                    _ => panic!(),
                };
                json!({"error":{"code":code,"message":message,"fields":[],"request_id":id}})
            }
        };
        assert!(
            serde_json::from_slice::<Value>(&body).unwrap() == expected,
            "incorrect response body"
        );
        println!("HTTP {status} X-Request-Id {id} {expected}");
    }
    Answer {
        id,
        method,
        status,
        elapsed,
    }
}

fn count_events(lines: &[Value], requests: usize, failed: usize, health: usize) {
    for (event, count) in [
        ("request", requests),
        ("request_failed", failed),
        ("health_failed", health),
    ] {
        assert_eq!(
            lines.iter().filter(|l| l["event"] == event).count(),
            count,
            "{event}"
        );
    }
    assert!(lines.iter().all(|l| matches!(
        l["event"].as_str(),
        Some("started" | "request" | "request_failed" | "health_failed")
    ) || l.get("cleanup").is_some()));
}

impl Answer {
    fn check(&self, events: &[Value], route: &str, failure: Option<(&str, &str)>) {
        let lines: Vec<_> = events
            .iter()
            .filter(|v| v["request_id"] == self.id)
            .collect();
        assert_eq!(lines.len(), 1 + usize::from(failure.is_some()));
        for line in &lines {
            assert!(line["time"].as_str().is_some_and(|s| s.ends_with('Z')))
        }
        if let Some((kind, detail)) = failure {
            let l = lines[0];
            let expected = if kind == "health" {
                json!({"event":"health_failed","reason":detail,"time":l["time"],"request_id":self.id,"level":"warn"})
            } else {
                let level = if kind == "unavailable" {
                    "warn"
                } else {
                    "error"
                };
                json!({"event":"request_failed","kind":kind,"detail":detail,"level":level,"time":l["time"],"request_id":self.id})
            };
            assert!(*l == expected, "wrong failure event for {route}");
            println!("{l}");
        }
        let l = lines.last().unwrap();
        assert!(l["duration_ms"].is_u64());
        assert!(
            **l == json!({
                "event":"request","level":"info","time":l["time"],"request_id":self.id,
                "duration_ms":l["duration_ms"],"route":route,
                "method":self.method.as_str(),"status":self.status
            })
        );
        println!("{l}");
    }
}

const LOOKUP: &str = "/probe/all-hours";
const PATTERN: &str = "/probe/{code}";
const PANIC: &str = "/probe/panic";

fn location(name: &str) -> String {
    let line = include_str!("../examples/probe/routes.rs")
        .lines()
        .position(|l| l.contains(&format!("// panic:{name}")))
        .unwrap()
        + 1;
    format!("examples/probe/routes.rs:{line}")
}

#[tokio::test]
async fn methods_paths_and_health() {
    let db = populated().await;
    let logs = Logs::default();
    let _guard = logs.capture();
    let raw = Router::new().route("/direct", get(|| async { "ok" }));
    let s = Server::serve(db.config(), MIGRATIONS, raw, routes::routes(), true).await;
    for p in ["/health", LOOKUP, "/direct"] {
        call(&s.base, Method::POST, p, 404).await;
    }
    for p in ["/health", LOOKUP] {
        call(&s.base, Method::HEAD, p, 404).await;
    }
    for (p, status) in [
        (LOOKUP, 200),
        ("/probe/%FF", 404),
        ("/probe/annex", 404),
        ("/probe/unknown-marker", 404),
    ] {
        call(&s.base, Method::GET, p, status)
            .await
            .check(&events(&logs.text()), PATTERN, None);
    }
    let panic = call(&s.base, Method::GET, PANIC, 500).await;
    db.control("disable");
    let failed = call(&s.base, Method::GET, "/health", 503).await;
    db.control("enable");
    let lines = events(&logs.text());
    count_events(&lines, 11, 1, 1);
    panic.check(&lines, PANIC, Some(("panic", "none")));
    failed.check(&lines, "/health", Some(("health", "database_unreachable")));
}

async fn statuses(base: &str) -> Vec<(Answer, String, String)> {
    let mut out = vec![];
    for status in [418, 502, 500, 503] {
        let route = format!("/probe/status/{status}");
        let r = call(
            base,
            Method::GET,
            &route,
            if status == 503 { 503 } else { 500 },
        )
        .await;
        out.push((r, route, status.to_string()));
    }
    out
}
fn check_statuses(answers: Vec<(Answer, String, String)>, lines: Vec<Value>) {
    count_events(&lines, 4, 4, 0);
    for (a, path, status) in answers {
        a.check(&lines, &path, Some(("status", &status)))
    }
}

#[tokio::test]
async fn bare_statuses() {
    let db = CopyDb::new();
    let logs = Logs::default();
    let _guard = logs.capture();
    let s = Server::serve(
        db.config(),
        MIGRATIONS,
        Router::new(),
        routes::routes(),
        true,
    )
    .await;
    check_statuses(statuses(&s.base).await, events(&logs.text()));
    let p = Process::probe(&db.url("DATABASE_URL"), &[]);
    check_statuses(statuses(&p.base).await, p.finish());
}

#[tokio::test]
async fn binary_health_and_methods() {
    let db = CopyDb::new();
    let p = Process::new(start_backend(&db.url("DATABASE_URL")));
    let ok = call(&p.base, Method::GET, "/health", 200).await;
    let post = call(&p.base, Method::POST, "/health", 404).await;
    let bad = call(&p.base, Method::GET, "/%FF", 404).await;
    db.control("disable");
    let fail = call(&p.base, Method::GET, "/health", 503).await;
    db.control("enable");
    let recovered = call(&p.base, Method::GET, "/health", 200).await;
    let lines = p.finish();
    count_events(&lines, 5, 0, 1);
    for r in [ok, post, recovered] {
        r.check(&lines, "/health", None)
    }
    bad.check(&lines, "unmatched", None);
    fail.check(&lines, "/health", Some(("health", "database_unreachable")));
}

#[tokio::test]
async fn unavailable_ports() {
    let db = populated().await;
    let control = Process::probe(&db.url("DATABASE_URL"), &[]);
    let ok = call(&control.base, Method::GET, LOOKUP, 200).await;
    ok.check(&control.finish(), PATTERN, None);
    for mechanism in [1, 2, 7] {
        let socket = tokio::net::TcpSocket::new_v4().unwrap();
        socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let addr = socket.local_addr().unwrap();
        let url = db.url("DATABASE_URL");
        let (prefix, rest) = url.split_once('@').unwrap();
        let url = format!("{prefix}@{addr}/{}", rest.split_once('/').unwrap().1);
        let mut held = Some(socket);
        let task = if mechanism != 1 {
            let listener = held.take().unwrap().listen(8).unwrap();
            Some(tokio::spawn(async move {
                while let Ok((stream, _)) = listener.accept().await {
                    if mechanism == 2 {
                        std::future::pending::<()>().await
                    }
                    drop(stream)
                }
            }))
        } else {
            None
        };
        let short = [("DB_ACQUIRE_TIMEOUT_MS", "300")];
        let p = Process::probe(&url, if mechanism == 7 { &[] } else { &short });
        println!("mechanism {mechanism}");
        let a = call(&p.base, Method::GET, LOOKUP, 503).await;
        if mechanism == 7 {
            assert!(a.elapsed < Duration::from_millis(1500))
        }
        let lines = p.finish();
        count_events(&lines, 1, 1, 0);
        a.check(
            &lines,
            PATTERN,
            Some((
                "unavailable",
                if mechanism == 7 { "io" } else { "pool_timeout" },
            )),
        );
        if let Some(t) = task {
            t.abort()
        }
        drop(held);
    }
}

#[tokio::test]
async fn outage_recovery_and_privilege() {
    let db = populated().await;
    let p = Process::probe(&db.url("DATABASE_URL"), &[("DB_POOL_MAX", "1")]);
    let health = call(&p.base, Method::GET, "/health", 200).await;
    let bad = call(&p.base, Method::GET, "/probe/%FF", 404).await;
    let ok = call(&p.base, Method::GET, LOOKUP, 200).await;
    let sessions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_stat_activity WHERE datname=current_database()
         AND usename=current_user AND pid<>pg_backend_pid()",
    )
    .fetch_one(&mut db.app().await)
    .await
    .unwrap();
    assert_eq!(sessions, 1);
    db.control("disable");
    let down = call(&p.base, Method::GET, LOOKUP, 503).await;
    assert!(down.elapsed < Duration::from_millis(1500));
    db.control("enable");
    let recovered = call(&p.base, Method::GET, LOOKUP, 200).await;
    db.fixture("REVOKE SELECT ON restaurant FROM ls_app").await;
    let denied = call(&p.base, Method::GET, LOOKUP, 500).await;
    let lines = p.finish();
    count_events(&lines, 6, 2, 0);
    health.check(&lines, "/health", None);
    for a in [bad, ok, recovered] {
        a.check(&lines, PATTERN, None)
    }
    down.check(&lines, PATTERN, Some(("unavailable", "55000")));
    denied.check(&lines, PATTERN, Some(("database", "42501")));
}

#[tokio::test]
async fn panic_private() {
    let db = CopyDb::new();
    let p = Process::probe(&db.url("DATABASE_URL"), &[]);
    let a = call(&p.base, Method::GET, PANIC, 500).await;
    let h = call(&p.base, Method::GET, "/health", 200).await;
    let lines = p.finish();
    count_events(&lines, 2, 1, 0);
    a.check(&lines, PANIC, Some(("panic", &location("single"))));
    h.check(&lines, "/health", None);
}

#[tokio::test]
async fn background_panic() {
    let db = CopyDb::new();
    let p = Process::probe(&db.url("DATABASE_URL"), &[]);
    let path = "/probe/panic/background";
    let a = call(&p.base, Method::GET, path, 200).await;
    let h = call(&p.base, Method::GET, "/health", 200).await;
    let lines = p.finish();
    count_events(&lines, 2, 0, 0);
    a.check(&lines, path, None);
    h.check(&lines, "/health", None);
}

#[tokio::test]
async fn overlapping_panics() {
    let db = CopyDb::new();
    let p = Process::probe(&db.url("DATABASE_URL"), &[]);
    let first = "/probe/panic/first";
    let second = "/probe/panic/second";
    let (a, b) = tokio::join!(
        call(&p.base, Method::GET, first, 500),
        call(&p.base, Method::GET, second, 500)
    );
    let lines = p.finish();
    count_events(&lines, 2, 2, 0);
    assert_ne!(a.id, b.id);
    let cleanups: Vec<_> = lines
        .iter()
        .filter(|l| l.get("cleanup").is_some())
        .collect();
    assert_eq!(cleanups.len(), 2);
    for name in ["first", "second"] {
        assert!(
            cleanups
                .iter()
                .any(|l| l["cleanup"] == name && l["overlap"] == true)
        );
    }
    let mut correct = true;
    for (answer, name, path) in [(a, "first", first), (b, "second", second)] {
        assert!(answer.elapsed < Duration::from_secs(1));
        let detail = lines
            .iter()
            .find(|l| l["request_id"] == answer.id && l["event"] == "request_failed")
            .unwrap()["detail"]
            .as_str()
            .unwrap();
        assert!(
            [location("first"), location("second")]
                .iter()
                .any(|s| s == detail)
        );
        answer.check(&lines, path, Some(("panic", detail)));
        println!(
            "cleanup {name} overlap=true id={} elapsed={:?} location={detail}",
            answer.id, answer.elapsed
        );
        correct &= detail == location(name);
    }
    assert!(correct, "wrong panic location");
}

#[tokio::test]
async fn concurrent_failures() {
    let db = CopyDb::new();
    let p = Process::probe(&db.url("DATABASE_URL"), &[("TOKIO_WORKER_THREADS", "2")]);
    let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(20));
    let mut jobs = tokio::task::JoinSet::new();
    for i in 0..20 {
        let base = p.base.clone();
        let gate = barrier.clone();
        jobs.spawn(async move {
            let path = if i % 2 == 0 {
                PANIC
            } else {
                "/probe/status/502"
            };
            gate.wait().await;
            (call(&base, Method::GET, path, 500).await, path)
        });
    }
    let answers = jobs.join_all().await;
    let lines = p.finish();
    count_events(&lines, 20, 20, 0);
    let mut ids = std::collections::HashSet::new();
    let detail = location("single");
    for (a, path) in answers {
        assert!(ids.insert(a.id.clone()));
        a.check(
            &lines,
            path,
            Some(if path == PANIC {
                ("panic", &detail)
            } else {
                ("status", "502")
            }),
        );
    }
}

fn counted(
    hits: &std::sync::Arc<std::sync::atomic::AtomicUsize>,
) -> Router<logicshades::db::Database> {
    let hits = hits.clone();
    routes::routes().route(
        "/counted",
        http::get(move || async move {
            hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            axum::Json(json!({"ok":true}))
        }),
    )
}

#[tokio::test]
async fn limited_methods() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
    };
    let db = populated().await;
    let logs = Logs::default();
    let _guard = logs.capture();
    let hits = Arc::new(AtomicUsize::new(0));
    for method in [Method::GET, Method::HEAD, Method::POST] {
        let mut cfg = db.config();
        cfg.public_rate_limit_requests = 2;
        let s = Server::serve(cfg, MIGRATIONS, Router::new(), counted(&hits), true).await;
        let before = hits.load(SeqCst);
        call(&s.base, Method::GET, "/missing", 404).await;
        s.health(200).await;
        for _ in 0..2 {
            let a = call(
                &s.base,
                method.clone(),
                "/counted",
                if method == Method::GET { 200 } else { 404 },
            )
            .await;
            a.check(&events(&logs.text()), "/counted", None);
        }
        for m in [Method::GET, Method::POST, Method::HEAD] {
            call(&s.base, m, "/counted", 429)
                .await
                .check(&events(&logs.text()), "/counted", None);
        }
        assert_eq!(
            hits.load(SeqCst) - before,
            if method == Method::GET { 2 } else { 0 }
        );
        s.expect(Method::GET, LOOKUP, 429).await;
        call(&s.base, Method::GET, "/missing", 404).await;
        s.health(200).await;
    }
    let mut cfg = db.config();
    cfg.public_rate_limit_requests = 1;
    let s = Server::serve(cfg, MIGRATIONS, Router::new(), routes::routes(), true).await;
    call(&s.base, Method::GET, "/probe/%FF", 404).await;
    call(&s.base, Method::GET, LOOKUP, 429).await;
    count_events(&events(&logs.text()), 32, 0, 0);
}

#[tokio::test]
async fn missing_address() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
    };
    let hits = Arc::new(AtomicUsize::new(0));
    let db = CopyDb::new();
    let logs = Logs::default();
    let _guard = logs.capture();
    let mut cfg = db.config();
    cfg.public_rate_limit_requests = 1;
    let s = Server::serve(cfg, MIGRATIONS, Router::new(), counted(&hits), false).await;
    for _ in 0..3 {
        call(&s.base, Method::GET, "/counted", 500).await.check(
            &events(&logs.text()),
            "/counted",
            Some(("status", "500")),
        );
    }
    s.health(200).await;
    assert_eq!(hits.load(SeqCst), 0);
    let other = Server::serve(db.config(), MIGRATIONS, Router::new(), counted(&hits), true).await;
    call(&other.base, Method::GET, "/counted", 200).await;
    assert_eq!(hits.load(SeqCst), 1);
    count_events(&events(&logs.text()), 5, 3, 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_http_limit() {
    let db = CopyDb::new();
    let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let c = client();
    for _ in 0..10 {
        let mut cfg = db.config();
        cfg.public_rate_limit_requests = 4;
        let s = Server::serve(cfg, MIGRATIONS, Router::new(), counted(&hits), true).await;
        let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(16));
        let mut jobs = tokio::task::JoinSet::new();
        for _ in 0..16 {
            let gate = barrier.clone();
            let r = c.get(format!("{}/counted", s.base));
            jobs.spawn(async move {
                gate.wait().await;
                r.send().await.unwrap().status().as_u16()
            });
        }
        let answers = jobs.join_all().await;
        assert_eq!(answers.iter().filter(|&&s| s == 200).count(), 4);
        assert_eq!(answers.iter().filter(|&&s| s == 429).count(), 12);
    }
}

#[tokio::test]
async fn configured_limit() {
    let db = populated().await;
    let p = Process::probe(
        &db.url("DATABASE_URL"),
        &[("PUBLIC_RATE_LIMIT_REQUESTS", "1")],
    );
    let ok = call(&p.base, Method::GET, LOOKUP, 200).await;
    let mut limited = vec![];
    for method in [Method::GET, Method::POST, Method::HEAD] {
        limited.push(call(&p.base, method, LOOKUP, 429).await);
    }
    let lines = p.finish();
    count_events(&lines, 4, 0, 0);
    ok.check(&lines, PATTERN, None);
    for a in limited {
        a.check(&lines, PATTERN, None)
    }
}

#[test]
fn rejected_limits() {
    let db = CopyDb::new();
    for (key, above) in [
        ("PUBLIC_RATE_LIMIT_REQUESTS", "100001"),
        ("PUBLIC_RATE_LIMIT_WINDOW_MS", "3600001"),
        ("RATE_LIMIT_MAX_ADDRESSES", "1000001"),
    ] {
        for value in ["0", above] {
            let result = binary()
                .env("APP_ENV", "local")
                .env("DATABASE_URL", db.url("DATABASE_URL"))
                .env(key, value)
                .output()
                .unwrap();
            assert!(!result.status.success());
            assert!(result.stdout.is_empty());
            assert!(result.stderr == format!("Missing or invalid setting: {key}\n").as_bytes());
        }
    }
}

#[tokio::test]
async fn backend_operational_events() {
    operational_events(
        binary,
        "/health",
        "/health",
        ("health", "database_unreachable"),
    )
    .await;
}

#[tokio::test]
async fn probe_operational_events() {
    operational_events(example, LOOKUP, PATTERN, ("unavailable", "55000")).await;
}

async fn operational_events(
    program: fn() -> std::process::Command,
    path: &str,
    route: &str,
    failure: (&str, &str),
) {
    let db = populated().await;
    for level in ["info", "warn", "error"] {
        println!("checking operational events at {level}");
        let started = start_program(program(), &db.url("DATABASE_URL"), &[("LOG_LEVEL", level)]);
        let port = started.1;
        let mut p = Process::new(started);
        let served = call(&p.base, Method::GET, path, 200).await;
        db.control("disable");
        let refused = call(&p.base, Method::GET, path, 503).await;
        db.control("enable");
        assert_ne!(served.id, refused.id);

        // Exercise the real Ctrl-C shutdown path before draining both streams.
        let child = &mut p.child.0;
        assert!(
            std::process::Command::new("kill")
                .arg("-INT")
                .arg(child.id().to_string())
                .status()
                .unwrap()
                .success()
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "shutdown timed out");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(child.wait().unwrap().success());
        let lines = p.collect_events();
        assert_eq!(lines.len(), 5);
        for (line, event) in [(&lines[0], "started"), (&lines[4], "stopped")] {
            assert!(line["time"].as_str().is_some_and(|s| s.ends_with('Z')));
            assert!(
                *line
                    == json!({
                        "time": line["time"], "event": event, "level": "info", "port": port
                    })
            );
        }
        served.check(&lines[1..2], route, None);
        refused.check(&lines[2..4], route, Some(failure));
    }
}

#[test]
fn diagnostic_filter_excludes_library_events() {
    use tracing::Level;
    for level in [
        Level::ERROR,
        Level::WARN,
        Level::INFO,
        Level::DEBUG,
        Level::TRACE,
    ] {
        let logs = Logs::default();
        let writer = logs.clone();
        let subscriber = http::log_subscriber(move || writer.clone(), level);
        tracing::subscriber::with_default(subscriber, || {
            tracing::error!(target: "sqlx::query", event = "excluded");
            tracing::error!(target: "other", event = "excluded");
            tracing::error!(target: "logicshades", event = "error");
            tracing::warn!(target: "logicshades", event = "warn");
            tracing::info!(target: "logicshades", event = "info");
        });
        let mut expected = vec![json!({"event":"error"})];
        if level >= Level::WARN {
            expected.push(json!({"event":"warn"}));
        }
        if level >= Level::INFO {
            expected.push(json!({"event":"info"}));
        }
        assert_eq!(events(&logs.text()), expected);
    }
}

#[path = "support/menu.rs"]
mod menu_fixture;
#[path = "menu/http.rs"]
mod public_ordering;

#[path = "foundation/files.rs"]
mod files;

#[path = "foundation/cors.rs"]
mod cors;

#[path = "foundation/carts.rs"]
mod carts;
#[path = "foundation/durable.rs"]
mod durable;
#[path = "foundation/sessions.rs"]
mod sessions;
