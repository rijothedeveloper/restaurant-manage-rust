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
    cmd.env_clear();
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
                binary()
                    .env("APP_ENV", "local")
                    .env("DATABASE_URL", url)
                    .env("PORT", port.to_string())
                    .env("TOKIO_WORKER_THREADS", "1")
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
