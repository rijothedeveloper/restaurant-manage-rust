use super::*;
use axum::{
    Router,
    body::Body,
    http::{Method, Request},
};
use tower::ServiceExt;

#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);
impl std::io::Write for Logs {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl Logs {
    fn capture(&self) -> tracing::subscriber::DefaultGuard {
        let sink = self.clone();
        tracing::subscriber::set_default(http::log_subscriber(
            move || sink.clone(),
            tracing::Level::ERROR,
        ))
    }
    fn events(&self, name: &str) -> Vec<Value> {
        let data = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        assert!(!data.contains("invalid marker"));
        data.lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .filter(|v| v["event"] == name)
            .collect()
    }
}

fn configured(copy: &CopyDb) -> Config {
    let mut cfg = copy.config();
    cfg.tick_secret = Some([b'a'; 64]);
    cfg.jobs.wake = MS(15);
    cfg.cors_allowed_origins
        .push("http://127.0.0.1:5173".into());
    cfg
}
fn router(cfg: &Config, r: &Arc<Runner>) -> Router {
    http::router(r.db.clone(), r.clone(), Router::new(), Router::new(), cfg)
}
async fn request(app: &Router, method: Method, path: &str, secrets: &[&str], expected: u16) {
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .header("origin", "http://127.0.0.1:5173");
    for s in secrets {
        req = req.header("x-ls-tick-secret", *s);
    }
    let res = timeout(BOUND, app.clone().oneshot(req.body(Body::empty()).unwrap()))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(res.status(), expected);
    assert!(!res.headers().contains_key("access-control-allow-origin"));
    let id = res.headers()["x-request-id"].to_str().unwrap().to_owned();
    assert!(Uuid::parse_str(&id).is_ok());
    if expected == 401 {
        assert_eq!(
            res.headers()["www-authenticate"],
            "LS-Tick realm=\"internal\""
        );
    }
    let body = axum::body::to_bytes(res.into_body(), 4096).await.unwrap();
    if expected == 204 {
        assert!(body.is_empty());
    }
    if expected == 401 {
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap(),
            serde_json::json!({"error":{"code":"unauthorized","message":"Authentication is required.","fields":[],"request_id":id}})
        );
    }
}
const PATH: &str = "/internal/tick";
async fn tick(app: &Router, expected: u16) {
    request(app, Method::POST, PATH, &[&"a".repeat(64)], expected).await
}
async fn health(app: &Router, expected: u16) {
    request(app, Method::GET, "/health", &[], expected).await
}
async fn done(r: &Runner, id: Uuid) {
    timeout(BOUND, async {
        while row(r, id).await.get::<&str, _>("status") != "done" {
            sleep(MS(10)).await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn refusals_do_not_open_a_window() {
    let copy = seeded().await;
    let mut cfg = configured(&copy);
    let r = one(&cfg, |_| async { Ok(()) });
    let id = add(&r, "known").await;
    let background = r.start();
    let app = router(&cfg, &r);
    let good = "a".repeat(64);
    for values in [
        vec![],
        vec![""],
        vec![good.as_str(), &good],
        vec![&good[..63]],
        vec![&"b".repeat(65)],
        vec![&"b".repeat(64)],
        vec![&"A".repeat(64)],
    ] {
        request(&app, Method::POST, PATH, &values, 401).await;
    }
    for m in [Method::GET, Method::PUT, Method::OPTIONS, Method::HEAD] {
        request(&app, m, PATH, &[&good], 404).await;
    }
    cfg.tick_secret = None;
    tick(&router(&cfg, &r), 401).await;
    sleep(MS(100)).await;
    assert!(r.call.lock().unwrap().is_none());
    state(&r, id, "pending", 0, None).await;
    background.abort();
    tick(&app, 204).await;
    state(&r, id, "done", 1, None).await;
}

#[tokio::test]
async fn loop_sleeps_without_a_window_and_resumes_after_a_call() {
    let copy = seeded().await;
    let mut cfg = configured(&copy);
    cfg.jobs.window = MS(180);
    cfg.jobs.stalled = MS(125);
    let r = one(&cfg, |_| async { Ok(()) });
    let app = router(&cfg, &r);
    let logs = Logs::default();
    let _capture = logs.capture();
    let background = r.start();
    sleep(MS(220)).await;
    let mut observer = copy.app().await;
    let peers:i64=sqlx::query_scalar("SELECT count(*) FROM pg_stat_activity WHERE datname=current_database() AND usename=current_user AND pid<>pg_backend_pid()").fetch_one(&mut observer).await.unwrap();
    assert_eq!(peers, 0);
    assert!(logs.0.lock().unwrap().is_empty());
    health(&app, 200).await;
    tick(&app, 204).await;
    let mut t = tx(&r).await;
    let id = enqueue(&mut t, "known", "subject", A, MS(35))
        .await
        .unwrap();
    t.commit().await.unwrap();
    done(&r, id).await;
    sleep(MS(210)).await;
    let later = add(&r, "known").await;
    sleep(MS(75)).await;
    state(&r, later, "pending", 0, None).await;
    health(&app, 200).await;
    tick(&app, 204).await;
    state(&r, later, "done", 1, None).await;
    background.abort();
}

#[tokio::test]
async fn overlapping_tick_does_not_wait_or_run_in_parallel() {
    let copy = seeded().await;
    let cfg = configured(&copy);
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let (start, end) = (entered.clone(), release.clone());
    let r = one(&cfg, move |_| {
        let end = end.clone();
        start.notify_one();
        async move {
            end.notified().await;
            Ok(())
        }
    });
    let first = add(&r, "known").await;
    let app = router(&cfg, &r);
    let other = app.clone();
    let call = tokio::spawn(async move { tick(&other, 204).await });
    timeout(BOUND, entered.notified()).await.unwrap();
    let next = add(&r, "known").await;
    tick(&app, 204).await;
    state(&r, next, "pending", 0, None).await;
    assert!(!call.is_finished());
    release.notify_one();
    call.await.unwrap();
    state(&r, first, "done", 1, None).await;
}

#[tokio::test]
async fn health_prioritizes_database_over_stalled_runner() {
    let copy = seeded().await;
    let mut cfg = configured(&copy);
    cfg.jobs.stalled = MS(90);
    let r = one(&cfg, |_| async { Ok(()) });
    let app = router(&cfg, &r);
    let logs = Logs::default();
    let _capture = logs.capture();
    health(&app, 200).await;
    sleep(MS(120)).await;
    health(&app, 503).await;
    let failures = logs.events("health_failed");
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0]["reason"], "runner_stalled");
    copy.control("disable");
    health(&app, 503).await;
    copy.control("enable");
    assert_eq!(
        logs.events("health_failed")[1]["reason"],
        "database_unreachable"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn non_yielding_handler_prevents_false_healthy_wakes() {
    let copy = seeded().await;
    let mut cfg = configured(&copy);
    cfg.jobs.stalled = MS(100);
    cfg.jobs.run_limit = MS(40);
    let entered = Arc::new(Notify::new());
    let start = entered.clone();
    let (release, rx) = std::sync::mpsc::channel::<()>();
    let rx = Arc::new(Mutex::new(rx));
    let r = one(&cfg, move |_| {
        let rx = rx.clone();
        let start = start.clone();
        async move {
            start.notify_one();
            let _ = rx.lock().unwrap().recv_timeout(BOUND * 2);
            Ok(())
        }
    });
    let app = router(&cfg, &r);
    add(&r, "known").await;
    let background = r.start();
    let task = tokio::spawn(async move { r.tick().await.unwrap() });
    timeout(BOUND, entered.notified()).await.unwrap();
    sleep(MS(180)).await;
    health(&app, 503).await;
    release.send(()).unwrap();
    timeout(BOUND, task).await.unwrap().unwrap();
    background.abort();
}

#[tokio::test]
async fn outage_reports_once_then_loop_recovers() {
    let copy = seeded().await;
    let mut cfg = configured(&copy);
    cfg.acquire_timeout = MS(150);
    let r = one(&cfg, |_| async { Ok(()) });
    let app = router(&cfg, &r);
    let id = add(&r, "known").await;
    let logs = Logs::default();
    let _capture = logs.capture();
    copy.control("disable");
    // The shipped registry has no kinds and must not need a connection.
    tick(&router(&cfg, &runner(&cfg, Registry::default())), 204).await;
    let background = r.start();
    tick(&app, 503).await;
    sleep(MS(210)).await;
    let events = logs.events("request_failed");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["kind"], "unavailable");
    assert_eq!(logs.events("request").len(), 2);
    assert!(logs.events("job_failed").is_empty());
    copy.control("enable");
    done(&r, id).await;
    background.abort();
}

#[tokio::test]
async fn notes_and_events_are_sanitized_and_final_only_at_limit() {
    let copy = seeded().await;
    let mut cfg = configured(&copy);
    cfg.jobs.max_attempts = 2;
    let mut kinds = Registry::default();
    kinds
        .register("good_code", |_| async { Err(Failure::Code("retry_me")) })
        .unwrap();
    kinds
        .register("bad_code", |_| async {
            Err(Failure::Code("invalid marker"))
        })
        .unwrap();
    kinds
        .register("database", |_| async {
            Err(DbFailure::from(sqlx::Error::Protocol("invalid marker".into())).into())
        })
        .unwrap();
    kinds
        .register("outage", |_| async {
            Err(DbFailure::from(sqlx::Error::Io(std::io::Error::other("invalid marker"))).into())
        })
        .unwrap();
    let r = runner(&cfg, kinds);
    let logs = Logs::default();
    let _capture = logs.capture();
    let cases = [
        ("good_code", "error", "retry_me", "error"),
        ("bad_code", "error", "none", "error"),
        ("database", "database", "none", "error"),
        ("outage", "unavailable", "io", "warn"),
    ];
    for (i, (name, kind, detail, level)) in cases.into_iter().enumerate() {
        let id = add(&r, name).await;
        tick(&router(&cfg, &r), 204).await;
        state(&r, id, "pending", 1, Some(&format!("{kind}:{detail}"))).await;
        let events = logs.events("job_failed");
        assert_eq!(events.len(), i + 1);
        let e = &events[i];
        assert_eq!(e["job_id"], id.to_string());
        assert_eq!(e["job_kind"], name);
        assert_eq!(e["kind"], kind);
        assert_eq!(e["detail"], detail);
        assert_eq!(e["level"], level);
        assert_eq!(e["attempt"], 1);
        assert_eq!(e["final"], false);
    }
    copy.fixture("UPDATE job SET due_at=now();UPDATE job SET attempts=2 WHERE kind='outage'")
        .await;
    r.tick().await.unwrap();
    r.tick().await.unwrap();
    let events = logs.events("job_failed");
    assert_eq!(events.len(), 8);
    for e in &events[4..] {
        assert_eq!(e["final"], true);
        assert_eq!(e["attempt"], 2);
    }
    assert_eq!(
        events.iter().filter(|e| e["kind"] == "abandoned").count(),
        1
    );
}

#[tokio::test]
async fn success_clears_previous_failure() {
    let copy = seeded().await;
    let cfg = configured(&copy);
    let first = one(&cfg, |_| async { Err(Failure::Code("retry")) });
    let id = add(&first, "known").await;
    first.tick().await.unwrap();
    state(&first, id, "pending", 1, Some("error:retry")).await;
    copy.fixture("UPDATE job SET due_at=now()").await;
    let next = one(&cfg, |_| async { Ok(()) });
    next.tick().await.unwrap();
    state(&next, id, "done", 2, None).await;
}

#[tokio::test]
async fn missing_secret_always_refuses_ticks() {
    let db = seeded().await;
    let cfg = db.config();
    assert!(cfg.tick_secret.is_none());
    let r = one(&cfg, |_| async { Ok(()) });
    let app = router(&cfg, &r);
    let secret = "a".repeat(64);
    for values in [
        vec![],
        vec![secret.as_str()],
        vec![secret.as_str(), secret.as_str()],
    ] {
        request(&app, Method::POST, PATH, &values, 401).await;
    }
    assert!(r.call.lock().unwrap().is_none());
}
