use logicshades::config::Config;
use serde_json::Value;
use std::{
    fs::{self, Permissions},
    io::{BufRead, BufReader, Read},
    net::{TcpListener, TcpStream},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
#[path = "support/copy.rs"]
mod copy;
use copy::CopyDb;
#[path = "support/tls.rs"]
mod tls;
use tls::{API, Certificates, ORDER};

const BINARY: &str = env!("CARGO_BIN_EXE_logicshades");
const CERT: &str = "TLS_CERT_FILE";
const KEY: &str = "TLS_KEY_FILE";

fn development(files: &Certificates) -> Command {
    let mut cmd = Command::new(Path::new(BINARY).with_file_name("examples/development"));
    cmd.env_clear()
        .env(CERT, files.dir.join(API))
        .env(KEY, files.dir.join(format!("{API}.key")));
    cmd
}

fn refused(cmd: &mut Command, reason: &str) {
    let output = cmd
        .env("PRIVATE_LINK_KEY", "0".repeat(64))
        .env("APP_ENV", "local")
        .env("DATABASE_URL", "postgres://ls_app@127.0.0.1/example")
        .env("PORT", "0")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim(),
        format!("Missing or invalid setting: {reason}")
    );
}

#[test]
fn refuses_invalid_files_without_disclosure() {
    let files = Certificates::new();
    let invalid = files.dir.join("invalid");
    fs::write(&invalid, "private marker").unwrap();
    fs::set_permissions(&invalid, Permissions::from_mode(0o600)).unwrap();
    for (setting, file) in [(CERT, API.to_string()), (KEY, format!("{API}.key"))] {
        refused(development(&files).env_remove(setting), setting);
        refused(
            development(&files).env(setting, files.dir.join("absent")),
            setting,
        );
        refused(development(&files).env(setting, &invalid), setting);
        let path = files.dir.join(file);
        fs::set_permissions(&path, Permissions::from_mode(0o000)).unwrap();
        refused(&mut development(&files), setting);
        fs::set_permissions(path, Permissions::from_mode(0o600)).unwrap();
    }
    refused(
        development(&files).env(KEY, files.dir.join(format!("{ORDER}.key"))),
        "TLS_CERT_FILE TLS_KEY_FILE",
    );
    for mode in [0o640, 0o604] {
        fs::set_permissions(
            files.dir.join(format!("{API}.key")),
            Permissions::from_mode(mode),
        )
        .unwrap();
        refused(&mut development(&files), KEY);
    }
}

#[test]
fn origin_rules_follow_the_program() {
    let files = Certificates::new();
    let name = "CORS_ALLOWED_ORIGINS";
    for bad in [
        "http://127.0.0.1:5173",
        "https://order.logicshades.test",
        "https://order.logicshades.test:443",
        "https://order.logicshades.test:05173",
        "https://order.logicshades.test:5173/",
        "https://Order.logicshades.test:5173",
        "https://logicshades.test:5173",
        "https://x.order.logicshades.test:5173",
        "https://example.org:5173",
        "https://order.logicshades.test:5173,http://127.0.0.1:5173",
        "https://order.logicshades.test:0",
        "https://order.logicshades.test:65536",
        "https://order.logicshades.test:+5173",
        "*",
        "null",
    ] {
        refused(development(&files).env(name, bad), name);
    }
    refused(
        Command::new(BINARY)
            .env_clear()
            .env(name, "https://order.logicshades.test:5173"),
        name,
    );
}

#[test]
fn shipped_graph_has_no_tls() {
    let output = Command::new(env!("CARGO"))
        .args([
            "tree",
            "--offline",
            "--locked",
            "-e",
            "normal,build",
            "--prefix",
            "none",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    for line in String::from_utf8(output.stdout).unwrap().lines() {
        let name = line.split_whitespace().next().unwrap();
        assert!(
            name != "ring"
                && !["tls", "openssl", "aws-lc", "rcgen", "axum-server"]
                    .iter()
                    .any(|part| name.contains(part)),
            "{name}"
        );
    }
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

type Started = (Server, u16, BufReader<std::process::ChildStdout>);

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn start(cmd: &mut Command, db: &CopyDb) -> Started {
    cmd.env("PRIVATE_LINK_KEY", "0".repeat(64))
        .env("APP_ENV", "local")
        .env("DATABASE_URL", db.url("DATABASE_URL"));
    start_on(
        cmd,
        std::iter::repeat_with(free_port),
        Duration::from_secs(5),
    )
}

fn start_on(cmd: &mut Command, ports: impl Iterator<Item = u16>, timeout: Duration) -> Started {
    // The port can be claimed between dropping the listener and the child's bind.
    ports
        .take(5)
        .find_map(|port| {
            std::thread::scope(|scope| {
                // Keep the guard inside the scope so a timeout kills and reaps the
                // child before the scope joins the blocked reader.
                let mut server = Server(
                    cmd.env("PORT", port.to_string())
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                        .unwrap(),
                );
                let mut logs = BufReader::new(server.0.stdout.take().unwrap());
                let mut stderr = server.0.stderr.take().unwrap();
                let (send, ready) = std::sync::mpsc::channel();
                scope.spawn(move || {
                    let mut line = String::new();
                    let started = logs.read_line(&mut line).unwrap() != 0;
                    let retry = !started
                        && std::io::read_to_string(&mut stderr).unwrap().trim()
                            == "Cannot listen on PORT";
                    let _ = send.send((line, logs, stderr, retry));
                });
                let (line, logs, stderr, retry) = ready
                    .recv_timeout(timeout)
                    .expect("backend startup timed out");
                if retry {
                    return None;
                }
                assert!(!line.is_empty(), "backend startup failed");
                let event: Value = serde_json::from_str(&line).unwrap();
                assert_eq!(event["event"], "started");
                assert_eq!(event["port"], port);
                server.0.stderr = Some(stderr);
                Some((server, port, logs))
            })
        })
        .expect("no available loopback port")
}

#[test]
fn retries_an_occupied_startup_port() {
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let occupied = held.local_addr().unwrap().port();
    let mut cmd = Command::new(BINARY);
    cmd.env_clear()
        .env("PRIVATE_LINK_KEY", "0".repeat(64))
        .env("APP_ENV", "local")
        .env("DATABASE_URL", "postgres://ls_app@127.0.0.1/example");
    let ports = std::iter::once(occupied).chain(std::iter::repeat_with(free_port));
    let (_server, port, _logs) = start_on(&mut cmd, ports, Duration::from_secs(5));
    assert_ne!(port, occupied);
}

#[test]
#[should_panic(expected = "backend startup timed out")]
fn bounds_silent_child_startup() {
    start_on(
        Command::new("/bin/sleep").arg("30"),
        std::iter::once(free_port()),
        Duration::from_millis(100),
    );
}

#[tokio::test]
async fn verified_router_and_graceful_shutdown() {
    let db = CopyDb::new();
    for sql in [
        include_str!("../../dev/restaurants.sql"),
        include_str!("../../dev/locations.sql"),
        include_str!("../../dev/menu.sql"),
        include_str!("../../dev/hours.sql"),
    ] {
        db.fixture(sql).await;
    }
    let files = Certificates::new();
    let (_plain, http, _plain_logs) = start(Command::new(BINARY).env_clear(), &db);
    let origins = "https://order.logicshades.test:1,https://order.logicshades.test:5173,https://order.logicshades.test:65535";
    let (mut server, port, logs) = start(
        development(&files)
            .env("CORS_ALLOWED_ORIGINS", origins)
            .env("PUBLIC_RATE_LIMIT_REQUESTS", "2")
            .env("FRONTEND_DIR", &files.dir),
        &db,
    );
    let client = files.client(port);
    let base = format!("https://{API}:{port}");
    for (caller, host, reason) in [
        (&client, ORDER, "NotValidForName"),
        (&Certificates::new().client(port), API, "UnknownIssuer"),
    ] {
        let error = caller
            .get(format!("https://{host}:{port}/health"))
            .send()
            .await
            .unwrap_err();
        assert!(
            error.is_connect() && format!("{error:?}").contains(reason),
            "{error:?}"
        );
    }
    let mut ids = Vec::new();
    let mut observer = db.app().await;
    for path in ["/health", "/api/v1/o/all-hours", "/api/v1/o/all-hours/menu"] {
        let r = client
            .get(format!("{base}{path}"))
            .header("Origin", "https://order.logicshades.test:5173")
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        assert_eq!(r.version(), reqwest::Version::HTTP_11);
        if path == "/health" {
            let role: String = sqlx::query_scalar(
                "SELECT usename::text FROM pg_stat_activity WHERE datname=current_database()
                 AND pid <> pg_backend_pid() AND backend_type='client backend' LIMIT 1",
            )
            .fetch_one(&mut observer)
            .await
            .unwrap();
            assert_eq!(role, "ls_app");
        } else {
            assert_eq!(
                r.headers()["access-control-allow-origin"],
                "https://order.logicshades.test:5173"
            );
        }
        ids.push(r.headers()["x-request-id"].to_str().unwrap().to_owned());
        let mut actual = r.json::<Value>().await.unwrap();
        let mut expected = client
            .get(format!("http://127.0.0.1:{http}{path}"))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json::<Value>()
            .await
            .unwrap();
        for body in [&mut actual, &mut expected] {
            body.as_object_mut().unwrap().remove("as_of");
        }
        assert_eq!(actual, expected);
    }
    let limited = client
        .get(format!("{base}/api/v1/o/all-hours"))
        .header("X-Forwarded-For", "192.0.2.1")
        .send()
        .await
        .unwrap();
    assert_eq!(limited.status(), 429);
    ids.push(
        limited.headers()["x-request-id"]
            .to_str()
            .unwrap()
            .to_owned(),
    );
    limited.bytes().await.unwrap();
    // Keep one connection idle and hold a second response open with backpressure.
    let mut idle = idle_connection(&files, port);
    let bytes = 16 * 1024 * 1024;
    fs::write(files.dir.join("index.html"), vec![42; bytes]).unwrap();
    let response = files
        .client(port)
        .get(format!("{base}/o/all-hours"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    ids.push(
        response.headers()["x-request-id"]
            .to_str()
            .unwrap()
            .to_owned(),
    );
    assert!(
        Command::new("kill")
            .args(["-INT", &server.0.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    let mut buf = [0; 256];
    while idle.read(&mut buf).unwrap() != 0 {}
    assert!(server.0.try_wait().unwrap().is_none());
    assert_eq!(response.bytes().await.unwrap().len(), bytes);
    let deadline = Instant::now() + Duration::from_secs(5);
    while server.0.try_wait().unwrap().is_none() {
        assert!(Instant::now() < deadline);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(server.0.wait().unwrap().success());
    let events: Vec<Value> = logs
        .lines()
        .map(|line| serde_json::from_str(&line.unwrap()).unwrap())
        .collect();
    assert_eq!(events.len(), ids.len() + 1);
    for (event, id) in events.iter().zip(ids) {
        assert_eq!(event["event"], "request");
        assert_eq!(event["request_id"], id);
    }
    assert_eq!(events.last().unwrap()["event"], "stopped");
    assert_eq!(events.last().unwrap()["port"], port);
    sqlx::Connection::close(observer).await.unwrap();
}

fn idle_connection(files: &Certificates, port: u16) -> TcpStream {
    let mut roots = rustls::RootCertStore::empty();
    roots.add(files.root.der().clone()).unwrap();
    let cfg = rustls::ClientConfig::builder_with_provider(
        rustls::crypto::aws_lc_rs::default_provider().into(),
    )
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_root_certificates(roots)
    .with_no_client_auth();
    let mut conn = rustls::ClientConnection::new(cfg.into(), API.try_into().unwrap()).unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    conn.complete_io(&mut stream).unwrap();
    stream
}

#[path = "development/sessions.rs"]
mod sessions;
