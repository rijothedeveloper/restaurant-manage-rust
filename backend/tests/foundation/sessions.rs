use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use chrono::{DateTime, SecondsFormat, Utc};
use reqwest::{RequestBuilder, header::HeaderMap};
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection};
const O: &str = "http://127.0.0.1:5173";
const POST: &str = "/api/v1/o/all-hours/sessions";
const GET: &str = "/api/v1/o/all-hours/session";
const NAME: &str = "__Host-ls-o-all-hours";
const ATTR: &str = "; Secure; HttpOnly; SameSite=Strict";
const CRED: &str = "access-control-allow-credentials";
const ORIGIN: &str = "access-control-allow-origin";

fn launch(db: &CopyDb, settings: &[(&str, &str)]) -> Process {
    let mut cmd = binary();
    cmd.env("CORS_ALLOWED_ORIGINS", O);
    Process::new(start_program(cmd, &db.url("DATABASE_URL"), settings))
}
fn change(p: &Process) -> RequestBuilder {
    client()
        .post(format!("{}{POST}", p.base))
        .header("origin", O)
        .header("x-ls-request", "1")
}
fn read(p: &Process, cookie: &str) -> RequestBuilder {
    client()
        .get(format!("{}{GET}", p.base))
        .header("origin", O)
        .header("cookie", cookie)
}
async fn answer(req: RequestBuilder, status: u16, cors: bool) -> (HeaderMap, Value) {
    let res = req.send().await.unwrap();
    assert_eq!(res.status(), status);
    let h = res.headers().clone();
    assert_eq!(
        h.get(ORIGIN).map(|v| v.to_str().unwrap()),
        cors.then_some(O)
    );
    assert_eq!(
        h.get(CRED).map(|v| v.to_str().unwrap()),
        cors.then_some("true")
    );
    assert!(!h.contains_key("access-control-expose-headers") && !h.contains_key("allow"));
    assert_eq!(
        h.get("www-authenticate").map(|v| v.to_str().unwrap()),
        (status == 401).then_some(r#"LS-Session realm="ordering""#)
    );
    if status != 201 && status != 401 {
        assert!(!h.contains_key("set-cookie"));
    }
    if status == 204 {
        assert!(!h.contains_key("cache-control"));
        assert!(res.bytes().await.unwrap().is_empty());
        return (h, Value::Null);
    }
    assert_eq!(h["cache-control"], "no-store");
    let v = res.json::<Value>().await.unwrap();
    if status < 300 {
        assert!(v["private_link"].as_str().is_some());
        let t = v["session"]["expires_at"].as_str().unwrap();
        assert_eq!(
            t.parse::<DateTime<Utc>>()
                .unwrap()
                .to_rfc3339_opts(SecondsFormat::Secs, true),
            t
        );
        assert!(
            v == json!({"session":{"expires_at":t},"private_link":v["private_link"],"details":{"details_version":0,"pickup_name":null,"contact_number_last_four":null,"allergy_answer":"not_answered","wants_texts":null},"quote":null,"problems":[],"notices":[],"pending_confirmation":null,"last_outcome":null})
        );
    } else {
        let (code, message) = match status {
            400 => ("validation_failed", "The request could not be read."),
            401 => ("unauthorized", "Authentication is required."),
            403 => ("forbidden", "This request is not allowed."),
            404 => ("not_found", "Not found."),
            429 => ("rate_limited", "Too many requests."),
            _ => panic!(),
        };
        let fields = if status == 400 {
            json!([{"field":"body","problem":"too_large"}])
        } else {
            json!([])
        };
        assert!(
            v == json!({"error":{"code":code,"message":message,"fields":fields,"request_id":h["x-request-id"].to_str().unwrap()}})
        );
    }
    (h, v)
}
fn issued(h: &HeaderMap) -> String {
    assert_eq!(h.get_all("set-cookie").iter().count(), 1);
    let cookie = h["set-cookie"]
        .to_str()
        .unwrap()
        .strip_suffix(&format!("; Path=/; Max-Age=86400{ATTR}"))
        .expect("cookie attributes");
    let text = cookie
        .strip_prefix(&format!("{NAME}=all-hours."))
        .expect("cookie name");
    assert_eq!(text.len(), 43);
    assert_eq!(B64.decode(text).unwrap().len(), 32);
    cookie.into()
}
fn cleared(h: &HeaderMap) {
    assert_eq!(h.get_all("set-cookie").iter().count(), 1);
    assert!(h["set-cookie"] == format!("{NAME}=; Path=/; Max-Age=0{ATTR}"));
}
async fn owner(db: &CopyDb) -> PgConnection {
    PgConnection::connect(&db.url("MIGRATION_DATABASE_URL"))
        .await
        .unwrap()
}
async fn times(c: &mut PgConnection) -> (DateTime<Utc>, DateTime<Utc>) {
    sqlx::query_as(
        "SELECT created_at,last_used_at FROM ordering_session ORDER BY created_at LIMIT 1",
    )
    .fetch_one(c)
    .await
    .unwrap()
}
async fn count(c: &mut PgConnection) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM ordering_session")
        .fetch_one(c)
        .await
        .unwrap()
}

#[tokio::test]
async fn lifecycle_and_secrecy() {
    let db = populated().await;
    let p = launch(&db, &[]);
    let mut c = owner(&db).await;
    let (h, first) = answer(change(&p), 201, true).await;
    let cookie = issued(&h);
    let secret = cookie.split_once('.').unwrap().1;
    let bytes = B64.decode(secret).unwrap();
    let hash = Sha256::digest(&bytes);
    let stored: Vec<u8> = sqlx::query_scalar("SELECT credential_hash FROM ordering_session")
        .fetch_one(&mut c)
        .await
        .unwrap();
    assert!(stored == hash[..] && stored != bytes);
    let (created, used) = times(&mut c).await;
    assert_eq!(created, used);
    let link = first["private_link"].as_str().unwrap();
    let token = link.strip_prefix("/o/all-hours/order#").unwrap();
    let (id, sig) = token.split_once('.').unwrap();
    assert!(uuid::Uuid::parse_str(id).is_ok() && B64.decode(sig).unwrap().len() == 32);
    let mut previous = used;
    for req in [change(&p).header("cookie", &cookie), read(&p, &cookie)] {
        let (_, body) = answer(req, 200, true).await;
        assert!(body["private_link"] == link);
        let (made, now) = times(&mut c).await;
        assert_eq!(made, created);
        assert!(now > previous);
        assert_eq!(
            body["session"]["expires_at"],
            (now + chrono::TimeDelta::hours(2)).to_rfc3339_opts(SecondsFormat::Secs, true)
        );
        previous = now;
    }
    assert_eq!(count(&mut c).await, 1);
    let (h, _) = answer(
        client()
            .get(format!("{}{GET}", p.base))
            .header("x-ls-link", token),
        401,
        false,
    )
    .await;
    assert!(!h.contains_key("set-cookie"));
    let (_, other) = answer(change(&p).header("x-ls-link", token), 201, true).await;
    assert!(other["private_link"] != link);
    let logs = json!(p.finish()).to_string();
    for s in [
        &cookie[..],
        NAME,
        secret,
        &B64.encode(hash),
        &hash.iter().map(|b| format!("{b:02x}")).collect::<String>(),
        sig,
        link,
        &"0".repeat(64),
        "all-hours",
    ] {
        assert!(!logs.contains(s), "session material in logs");
    }
}

#[tokio::test]
async fn refused_and_planted() {
    let db = populated().await;
    let p = launch(&db, &[]);
    let (h, _) = answer(change(&p), 201, true).await;
    let cookie = issued(&h);
    let other = cookie.replace("=all-hours.", "=night-owl.");
    let planted = format!("{NAME}=all-hours.{}", B64.encode([7; 32]));
    for bad in [
        format!("{cookie}; {cookie}"),
        other,
        format!("{NAME}=all-hours.short"),
        format!("{NAME}=all-hours.{}", "!".repeat(43)),
        planted,
    ] {
        cleared(&answer(read(&p, &bad), 401, true).await.0);
        let fresh = issued(&answer(change(&p).header("cookie", &bad), 201, true).await.0);
        assert!(fresh != bad && fresh != cookie);
        cleared(&answer(read(&p, &bad), 401, true).await.0);
    }
    let missing = client().get(format!("{}{GET}", p.base)).header("origin", O);
    assert!(
        !answer(missing, 401, true)
            .await
            .0
            .contains_key("set-cookie")
    );
    answer(read(&p, &cookie), 200, true).await;
    p.finish();
}

#[tokio::test]
async fn location_isolation() {
    let db = populated().await;
    let p = launch(&db, &[]);
    let cookie = issued(&answer(change(&p), 201, true).await.0);
    let database = logicshades::db::Database::new(&db.config(), logicshades::db::MIGRATIONS);
    let secret = B64.decode(cookie.split_once('.').unwrap().1).unwrap();
    let hash = Sha256::digest(secret).into();
    for code in ["all-hours", "night-owl", "annex"] {
        if code == "annex" {
            db.fixture("UPDATE location SET status='inactive' WHERE public_code='all-hours'; UPDATE location SET status='active' WHERE public_code='annex';").await;
            answer(read(&p, &cookie), 404, true).await;
            answer(change(&p).header("cookie", &cookie), 404, true).await;
        }
        let ids = database.location_by_code(code).await.unwrap().unwrap();
        let mut tx = database
            .begin(ids.restaurant_id, Some(ids.location_id))
            .await
            .unwrap();
        let found = db
            .config()
            .sessions
            .session(&mut tx, code, Some(hash), false)
            .await
            .unwrap();
        assert_eq!(found.is_some(), code == "all-hours");
        tx.rollback().await.unwrap();
        if code != "all-hours" {
            let req = client()
                .get(format!("{}/api/v1/o/{code}/session", p.base))
                .header("cookie", cookie.replace("all-hours", code));
            answer(req, 401, false).await;
        }
    }
    p.finish();
}

#[tokio::test]
async fn both_deadlines_and_replacement() {
    for idle in [true, false] {
        let db = populated().await;
        let p = launch(&db, &[]);
        let mut c = owner(&db).await;
        let (h, first) = answer(change(&p), 201, true).await;
        let cookie = issued(&h);
        if idle {
            db.fixture("UPDATE ordering_session SET created_at=now()-interval '3 hours',last_used_at=now()-interval '2 hours'").await;
        } else {
            db.fixture(
                "UPDATE ordering_session SET created_at=now()-interval '23 hours 59 minutes'",
            )
            .await;
            let made = times(&mut c).await.0;
            for _ in 0..2 {
                let (_, v) = answer(read(&p, &cookie), 200, true).await;
                assert_eq!(
                    v["session"]["expires_at"],
                    (made + chrono::TimeDelta::hours(24))
                        .to_rfc3339_opts(SecondsFormat::Secs, true)
                );
            }
            db.fixture("UPDATE ordering_session SET created_at=created_at-interval '1 minute'")
                .await;
        }
        let before = times(&mut c).await;
        cleared(&answer(read(&p, &cookie), 401, true).await.0);
        let (h, second) = answer(change(&p).header("cookie", &cookie), 201, true).await;
        assert!(issued(&h) != cookie && first["private_link"] != second["private_link"]);
        cleared(&answer(read(&p, &cookie), 401, true).await.0);
        assert_eq!(times(&mut c).await, before);
        assert_eq!(count(&mut c).await, 2);
        p.finish();
    }
}

#[tokio::test]
async fn forged_and_own_origin() {
    let db = populated().await;
    let mut c = owner(&db).await;
    let p = launch(&db, &[]);
    let post = || client().post(format!("{}{POST}", p.base));
    for origin in [
        "",
        "null",
        "bad",
        "http://localhost:5173",
        "http://127.0.0.1:5174",
        "HTTP://127.0.0.1:5173",
    ] {
        let mut req = post().header("x-ls-request", "1");
        if !origin.is_empty() {
            req = req.header("origin", origin)
        }
        answer(req, 403, false).await;
    }
    answer(change(&p).header("origin", O), 403, false).await;
    answer(post().header("origin", O), 403, true).await;
    answer(
        post().header("origin", O).header("x-ls-request", "2"),
        403,
        true,
    )
    .await;
    answer(change(&p).header("x-ls-request", "1"), 403, true).await;
    for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
        let req = || client().request(method.clone(), format!("{}{GET}", p.base));
        answer(req(), 403, false).await;
        answer(
            req().header("origin", O).header("x-ls-request", "1"),
            404,
            true,
        )
        .await;
    }
    assert_eq!(count(&mut c).await, 0);
    let logs = p.finish();
    assert_eq!(
        logs.iter()
            .filter(|l| l["event"] == "request" && l["status"] == 403)
            .count(),
        14
    );
    let p = launch(&db, &[("CORS_ALLOWED_ORIGINS", "")]);
    answer(change(&p), 403, false).await;
    answer(change(&p).header("host", "127.0.0.1:5173"), 403, false).await;
    let own = || {
        client()
            .post(format!("{}{POST}", p.base))
            .header("origin", &p.base)
    };
    answer(own(), 403, false).await;
    answer(own().header("x-ls-request", "1"), 201, false).await;
    p.finish();
}

fn preflight(p: &Process, path: &str, m: &str) -> RequestBuilder {
    client()
        .request(Method::OPTIONS, format!("{}{path}", p.base))
        .header("origin", O)
        .header("access-control-request-method", m)
}
#[tokio::test]
async fn cross_origin_contract() {
    let db = populated().await;
    let p = launch(&db, &[]);
    for (path, m, ask, n) in [
        (POST, "POST", "X-LS-Request", 204),
        (POST, "POST", "x-ls-request, X-Ls-Request", 204),
        (POST, "POST", "x-ls-request, extra", 404),
        (POST, "GET", "", 404),
        (POST, "PUT", "", 404),
        (GET, "POST", "", 404),
        (GET, "GET", "x-ls-request", 404),
        (GET, "GET", "", 204),
    ] {
        let mut req = preflight(&p, path, m);
        if !ask.is_empty() {
            req = req.header("access-control-request-headers", ask);
        }
        let (h, _) = answer(req, n, true).await;
        if n == 204 {
            assert_eq!(h["access-control-allow-methods"], m);
            assert_eq!(h["access-control-max-age"], "600");
            assert_eq!(
                h.get("access-control-allow-headers")
                    .map(|v| v.to_str().unwrap()),
                (!ask.is_empty()).then_some("x-ls-request")
            );
            for name in [
                "Origin",
                "Access-Control-Request-Method",
                "Access-Control-Request-Headers",
            ] {
                assert!(h.get_all("vary").iter().any(|v| v == name))
            }
        }
    }
    for path in ["/api/v1/o/all-hours", "/api/v1/o/all-hours/menu"] {
        let url = format!("{}{path}", p.base);
        for r in [
            client().get(&url).header("origin", O),
            client().post(&url),
            client()
                .post(&url)
                .header("origin", O)
                .header("x-ls-request", "1"),
            preflight(&p, path, "POST"),
        ] {
            let req = r.build().unwrap();
            let get = req.method() == Method::GET;
            let res = client().execute(req).await.unwrap();
            assert_eq!(res.status(), if get { 200 } else { 404 });
            assert!(!res.headers().contains_key(CRED));
        }
    }
    answer(
        client()
            .get(format!("{}{GET}", p.base))
            .header("origin", "http://127.0.0.1:5174"),
        401,
        false,
    )
    .await;
    p.finish();
}

#[tokio::test]
async fn limits_and_activity() {
    let db = populated().await;
    let mut c = owner(&db).await;
    let p = launch(&db, &[("DB_POOL_MAX", "1")]);
    let cookie = issued(&answer(change(&p).body(vec![0; 16384]), 201, true).await.0);
    let before = times(&mut c).await;
    answer(
        change(&p).header("cookie", &cookie).body(vec![0; 16385]),
        400,
        true,
    )
    .await;
    answer(
        client()
            .post(format!("{}{POST}", p.base))
            .header("cookie", &cookie)
            .body(vec![0; 16385]),
        403,
        false,
    )
    .await;
    answer(
        client()
            .post(format!("{}/api/v1/o/annex/sessions", p.base))
            .header("origin", O)
            .header("x-ls-request", "1")
            .body(vec![0; 16385]),
        404,
        true,
    )
    .await;
    answer(read(&p, &format!("{cookie}; {cookie}")), 401, true).await;
    answer(
        client()
            .put(format!("{}{GET}", p.base))
            .header("cookie", &cookie)
            .header("origin", O)
            .header("x-ls-request", "1"),
        404,
        true,
    )
    .await;
    for _ in 6..60 {
        answer(
            preflight(&p, POST, "POST").header("cookie", &cookie),
            204,
            true,
        )
        .await;
    }
    answer(read(&p, &cookie), 429, true).await;
    answer(change(&p).header("cookie", &cookie), 429, true).await;
    assert_eq!(
        client()
            .get(format!("{}/api/v1/o/all-hours/menu", p.base))
            .header("cookie", &cookie)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(times(&mut c).await, before);
    let logs = p.finish();
    assert_eq!(logs.iter().filter(|l| l["event"] == "request").count(), 63);
    assert!(
        logs.iter()
            .all(|l| l["event"] == "started" || l["event"] == "request")
    );
}

#[tokio::test]
async fn slow_and_oversized_streams() {
    use std::io::{Read, Write};
    let db = populated().await;
    let p = launch(
        &db,
        &[
            ("DB_POOL_MAX", "1"),
            ("DB_ACQUIRE_TIMEOUT_MS", "500"),
            ("REQUEST_BODY_MAX_BYTES", "1024"),
        ],
    );
    let mut stream = std::net::TcpStream::connect(p.base.strip_prefix("http://").unwrap()).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(stream,"POST {POST} HTTP/1.1\r\nHost: localhost\r\nOrigin: {O}\r\nX-LS-Request: 1\r\nTransfer-Encoding: chunked\r\n\r\n1\r\na\r\n").unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(
        client()
            .get(format!("{}/api/v1/o/all-hours/menu", p.base))
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    // No terminal chunk. A reader that waits for the whole upload stalls here.
    write!(stream, "400\r\n{}\r\n", "b".repeat(1024)).unwrap();
    let mut buf = [0; 512];
    let n = stream.read(&mut buf).unwrap();
    assert!(buf[..n].starts_with(b"HTTP/1.1 400"));
    p.finish();
}

#[tokio::test]
async fn grants_and_tenant_filter() {
    let db = populated().await;
    let p = launch(&db, &[]);
    answer(change(&p), 201, true).await;
    let mut c = db.app().await;
    let sql = "SELECT count(*) FROM ordering_session";
    assert_eq!(
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(&mut c)
            .await
            .unwrap(),
        0
    );
    sqlx::query("SET app.restaurant_id='01900000-0000-7000-8000-000000000001'")
        .execute(&mut c)
        .await
        .unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(&mut c)
            .await
            .unwrap(),
        1
    );
    for stmt in [
        "UPDATE ordering_session SET id=id",
        "UPDATE ordering_session SET restaurant_id=restaurant_id",
        "UPDATE ordering_session SET location_id=location_id",
        "UPDATE ordering_session SET credential_hash=credential_hash",
        "UPDATE ordering_session SET created_at=created_at",
        "DELETE FROM ordering_session",
        "TRUNCATE ordering_session",
    ] {
        let err = sqlx::query(stmt).execute(&mut c).await.unwrap_err();
        assert_eq!(
            err.as_database_error().unwrap().code().as_deref(),
            Some("42501")
        );
    }
    p.finish();
}

#[tokio::test]
async fn simultaneous_creation_and_suspension() {
    let db = populated().await;
    let mut c = owner(&db).await;
    let p = launch(&db, &[]);
    let ((h1, first), (h2, second)) =
        tokio::join!(answer(change(&p), 201, true), answer(change(&p), 201, true));
    let a = issued(&h1);
    let b = issued(&h2);
    assert!(a != b && first["private_link"] != second["private_link"]);
    assert_eq!(count(&mut c).await, 2);
    for (cookie, expected) in [(&a, &first), (&b, &second)] {
        assert!(
            answer(read(&p, cookie), 200, true).await.1["private_link"] == expected["private_link"]
        );
    }
    let before = times(&mut c).await;
    db.fixture(
        "UPDATE restaurant SET status='suspended' WHERE id='01900000-0000-7000-8000-000000000001'",
    )
    .await;
    for cookie in [&a, &b] {
        answer(read(&p, cookie), 404, true).await;
        answer(change(&p).header("cookie", cookie), 404, true).await;
    }
    assert_eq!(times(&mut c).await, before);
    assert_eq!(count(&mut c).await, 2);
    p.finish();
}

#[tokio::test]
async fn independent_location_cookies() {
    let db = populated().await;
    let p = launch(&db, &[]);
    let (h1, _) = answer(change(&p), 201, true).await;
    let url = format!("{}/api/v1/o/night-owl/session", p.base);
    let (h2, night) = answer(
        client()
            .post(format!("{url}s"))
            .header("origin", O)
            .header("x-ls-request", "1"),
        201,
        true,
    )
    .await;
    let second = h2["set-cookie"]
        .to_str()
        .unwrap()
        .split_once(';')
        .unwrap()
        .0;
    let a = issued(&h1);
    let both = format!("{second}; {a}");
    answer(read(&p, &both), 200, true).await;
    let bad = format!("{second}; {NAME}=bad");
    cleared(&answer(read(&p, &bad), 401, true).await.0);
    let replacement = issued(
        &answer(change(&p).header("cookie", second), 201, true)
            .await
            .0,
    );
    assert!(a != replacement);
    for cookies in [&both, second, &format!("{replacement}; {second}")] {
        let (_, v) = answer(client().get(&url).header("cookie", cookies), 200, false).await;
        assert!(v["private_link"] == night["private_link"]);
    }
    p.finish();
}
