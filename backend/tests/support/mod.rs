use axum::Router;
use logicshades::{config::Config, db::Database, http};
use reqwest::{Client, Method};
use serde_json::{Value, json};
use std::time::Duration;

use uuid::Uuid;

mod copy;
pub use copy::CopyDb;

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
    pub async fn start(config: Config, known: &'static [&'static str], extra: Router) -> Self {
        Self::serve(config, known, extra, Router::new(), true).await
    }
    pub async fn serve(
        mut config: Config,
        known: &'static [&'static str],
        extra: Router,
        limited: Router<Database>,
        addresses: bool,
    ) -> Self {
        config.port = 0;
        let listener = http::listen(&config).await.unwrap();
        let addr = listener.local_addr().unwrap();
        assert!(addr.ip().is_loopback());
        let db = Database::new(&config, known);
        let runner =
            logicshades::jobs::Runner::new(db.clone(), config.jobs, Default::default()).unwrap();
        let router = http::router(db, runner, extra, limited, &config);
        let task = tokio::spawn(async move {
            if addresses {
                axum::serve(
                    listener,
                    router.into_make_service_with_connect_info::<std::net::SocketAddr>(),
                )
                .await
                .unwrap()
            } else {
                axum::serve(listener, router).await.unwrap()
            }
        });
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
                429 => ("rate_limited", "Too many requests."),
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

#[path = "../../examples/probe/routes.rs"]
pub mod routes;

pub async fn send(
    client: &Client,
    base: &str,
    method: Method,
    path: &str,
) -> (u16, reqwest::header::HeaderMap, Vec<u8>) {
    let caller = Uuid::now_v7();
    static NEXT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
    let ip = format!(
        "192.0.2.{}",
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let r = client
        .request(method, format!("{base}{path}"))
        .header("X-Request-Id", caller.to_string())
        .header("X-Forwarded-For", &ip)
        .header("Forwarded", format!("for={ip}"))
        .send()
        .await
        .map_err(|_| ())
        .expect("local request");
    let id = Uuid::parse_str(r.headers()["x-request-id"].to_str().unwrap()).unwrap();
    assert_eq!(id.get_version_num(), 7);
    assert_ne!(id, caller);
    assert!(!r.headers().contains_key("allow"), "unexpected Allow");
    (
        r.status().as_u16(),
        r.headers().clone(),
        r.bytes().await.unwrap().to_vec(),
    )
}
