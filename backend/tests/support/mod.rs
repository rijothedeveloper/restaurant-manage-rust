use axum::Router;
use logicshades::{config::Config, db::Database, http};
use reqwest::{Client, Method};
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection};
use std::{env, process::Command, time::Duration};

use uuid::Uuid;

pub struct CopyDb(String);

impl CopyDb {
    pub fn new() -> Self {
        let db = Self(format!("ls_test_{}", Uuid::now_v7().simple()));
        db.control("copy");
        db
    }
    pub fn control(&self, action: &str) {
        let out = Command::new("sh")
            .args(["../dev/local.sh", action, &self.0])
            .output()
            .unwrap();
        assert!(out.status.success(), "test database {action} failed");
        if action == "disable" {
            assert!(
                out.stdout
                    .split(|&b| b == b'\n')
                    .all(|v| v.is_empty() || v == b"t"),
                "session termination failed"
            );
        }
    }
    pub fn url(&self, key: &str) -> String {
        let base = env::var(key).expect("run make check");
        format!(
            "{}/{}?sslmode=disable",
            base.rsplit_once('/').unwrap().0,
            self.0
        )
    }
    pub fn config(&self) -> Config {
        Config::parse(|name| {
            Ok(match name {
                "APP_ENV" => Some("local".into()),
                "DATABASE_URL" => Some(self.url(name)),
                _ => None,
            })
        })
        .unwrap()
    }
    pub async fn app(&self) -> PgConnection {
        PgConnection::connect_with(&self.config().database)
            .await
            .expect("application connection")
    }
    pub async fn fixture(&self, sql: &'static str) {
        let mut conn = PgConnection::connect(&self.url("MIGRATION_DATABASE_URL"))
            .await
            .expect("fixture connection");
        sqlx::raw_sql(sql).execute(&mut conn).await.unwrap();
        conn.close().await.unwrap();
    }
}
impl Drop for CopyDb {
    fn drop(&mut self) {
        self.control("drop");
    }
}

pub struct Server {
    pub base: String,
    client: Client,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}
impl Server {
    pub async fn start(mut config: Config, known: &'static [&'static str], extra: Router) -> Self {
        config.port = 0;
        let listener = http::listen(&config).await.unwrap();
        let addr = listener.local_addr().unwrap();
        assert!(addr.ip().is_loopback());
        let router = http::router(Database::new(&config, known), extra);
        let task = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        Self {
            base: format!("http://{addr}"),
            client: Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(5))
                .build()
                .unwrap(),
            task,
        }
    }
    pub async fn expect(&self, method: Method, path: &str, status: u16) -> Uuid {
        let caller = Uuid::now_v7();
        let r = self
            .client
            .request(method, format!("{}{path}", self.base))
            .header("X-Request-Id", caller.to_string())
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), status);
        let id = Uuid::parse_str(r.headers()["X-Request-Id"].to_str().unwrap()).unwrap();
        assert_eq!(id.get_version_num(), 7);
        assert_ne!(id, caller);
        let value = r.json::<Value>().await.unwrap();
        if status == 200 {
            assert_eq!(value, json!({"status":"ok"}));
        } else {
            let (code, message) = match status {
                404 => ("not_found", "Not found."),
                500 => ("internal", "Internal error."),
                503 => ("unavailable", "Service unavailable."),
                _ => panic!("unexpected test status"),
            };
            assert_eq!(
                value,
                json!({"error":{"code":code,"message":message,"fields":[],"request_id":id.to_string()}})
            );
        }
        id
    }
    pub async fn health(&self, status: u16) -> Uuid {
        self.expect(Method::GET, "/health", status).await
    }
}

// Each tokio test runs on its own current-thread runtime. Scope the real JSON
// subscriber to that thread so concurrent requests in other tests stay separate.
#[derive(Clone, Default)]
pub struct Logs(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Logs {
    pub fn capture(&self) -> tracing::subscriber::DefaultGuard {
        let logs = self.clone();
        tracing::subscriber::set_default(http::log_subscriber(
            move || logs.clone(),
            tracing::Level::INFO,
        ))
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    pub fn assert_reason(&self, id: Uuid, reason: &str) {
        let events: Vec<Value> = self
            .text()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|event| {
                event["event"] == "health_failed" && event["request_id"] == id.to_string()
            })
            .collect();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["reason"], reason);
    }
}
