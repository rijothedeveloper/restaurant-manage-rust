use super::*;

#[tokio::test]
async fn own_origin_and_cookie_parity() {
    let db = CopyDb::new();
    db.fixture(include_str!("../../../dev/restaurants.sql"))
        .await;
    db.fixture(include_str!("../../../dev/locations.sql")).await;
    let files = Certificates::new();
    let (_secure, port, _logs) = start(&mut development(&files), &db);
    let (_plain, plain, _output) = start(Command::new(BINARY).env_clear(), &db);
    let client = files.client(port);
    let https = format!("https://{API}:{port}");
    let http = format!("http://127.0.0.1:{plain}");
    let mut cookies = vec![];
    for base in [&https, &http] {
        let post = || {
            client
                .post(format!("{base}/api/v1/o/all-hours/sessions"))
                .header("x-ls-request", "1")
        };
        for other in [
            format!("http://127.0.0.1:{port}"),
            format!("https://{ORDER}:{port}"),
        ] {
            if &other != base {
                let r = post()
                    .header("origin", &other)
                    .header("host", other.split_once("//").unwrap().1)
                    .send()
                    .await
                    .unwrap();
                assert_eq!(r.status(), 403);
            }
        }
        let r = post().header("origin", base).send().await.unwrap();
        assert_eq!(r.status(), 201);
        let text = r.headers()["set-cookie"].to_str().unwrap();
        let secret = text
            .strip_prefix("__Host-ls-o-all-hours=all-hours.")
            .unwrap()
            .split_once(';')
            .unwrap()
            .0;
        assert_eq!(secret.len(), 43);
        cookies.push(text.replace(secret, "[secret]"));
    }
    assert!(cookies[0] == cookies[1]);
}

#[test]
fn invalid_link_key() {
    for key in [
        None,
        Some("0".repeat(63)),
        Some("a".repeat(65)),
        Some("B".repeat(64)),
        Some("g".repeat(64)),
    ] {
        let mut cmd = Command::new(BINARY);
        cmd.env_clear()
            .env("APP_ENV", "local")
            .env("DATABASE_URL", "postgres://ls_app@127.0.0.1/example");
        if let Some(value) = key {
            cmd.env("PRIVATE_LINK_KEY", value);
        }
        let r = cmd.output().unwrap();
        assert!(
            !r.status.success()
                && r.stdout.is_empty()
                && r.stderr == b"Missing or invalid setting: PRIVATE_LINK_KEY\n"
        );
    }
}
