use super::menu_fixture::{BIRYANI, CAFE, with_menu};
use super::*;
use chrono::{DateTime, SecondsFormat, Utc};
use sqlx::Connection;

const PROFILE: &str = "/api/v1/o/all-hours";
const MENU: &str = "/api/v1/o/all-hours/menu";
const C1: &str = "/api/v1/o/{code}";
const C2: &str = "/api/v1/o/{code}/menu";

fn timestamp(v: &Value) -> DateTime<Utc> {
    let t = v.as_str().unwrap().parse::<DateTime<Utc>>().unwrap();
    assert_eq!(
        t.to_rfc3339_opts(SecondsFormat::Secs, true),
        v.as_str().unwrap()
    );
    t
}

async fn page(base: &str, path: &str) -> (Answer, Value) {
    let start = Instant::now();
    let (status, headers, body) = support::send(&client(), base, Method::GET, path).await;
    assert_eq!(status, 200);
    let id = headers["x-request-id"].to_str().unwrap().to_owned();
    let mut data: Value = serde_json::from_slice(&body).unwrap();
    let at = timestamp(&data["as_of"]);
    if path.ends_with("/menu") {
        assert!(data["categories"].is_array());
    } else {
        let o = &data["ordering"];
        assert!(data["restaurant"]["name"].is_string());
        if o["reason"] == "outside_hours" {
            assert!(timestamp(&o["next_opening_at"]) > at);
        } else {
            assert_eq!(o["next_opening_at"], Value::Null);
        }
    }
    println!("HTTP 200 X-Request-Id {id} {data}");
    data.as_object_mut().unwrap().remove("as_of");
    (
        Answer {
            id,
            method: Method::GET,
            status,
            elapsed: start.elapsed(),
        },
        data,
    )
}

#[tokio::test]
async fn pages_and_concurrent_requests() {
    let db = with_menu().await;
    let s = Server::start(db.config(), MIGRATIONS, Router::new()).await;
    for path in [PROFILE, MENU] {
        let ((a, x), (b, y)) = tokio::join!(page(&s.base, path), page(&s.base, path));
        assert_ne!(a.id, b.id);
        assert_eq!(x, y);
        if path == PROFILE {
            assert_eq!(x["ordering"]["is_available"], true);
        }
    }
    let (_, closed) = page(&s.base, "/api/v1/o/closed-cafe").await;
    assert_eq!(closed["hours"], json!([]));
    assert_eq!(closed["ordering"]["reason"], "no_hours");
    let mut examples: Vec<Value> =
        serde_json::from_str(include_str!("../support/examples.json")).unwrap();
    let mut expected = examples.pop().unwrap();
    expected.as_object_mut().unwrap().remove("as_of");
    assert_eq!(
        page(&s.base, "/api/v1/o/closed-cafe/menu").await.1,
        expected
    );
    let (_, owl) = page(&s.base, "/api/v1/o/night-owl/menu").await;
    assert_eq!(owl["categories"][0]["items"][0]["id"], BIRYANI.to_string());
}

#[tokio::test]
async fn outside_hours_relative_to_database_time() {
    let db = with_menu().await;
    let s = Server::start(db.config(), MIGRATIONS, Router::new()).await;
    let mut c = sqlx::PgConnection::connect(&db.url("MIGRATION_DATABASE_URL"))
        .await
        .unwrap();
    let start:DateTime<Utc>=sqlx::query_scalar(
        "WITH target AS (SELECT restaurant_id,id,time_zone,(clock_timestamp() AT TIME ZONE time_zone)::date + 3 AS day FROM location WHERE id=$1),
         added AS (INSERT INTO service_period(restaurant_id,location_id,weekday,opens_minute,closes_minute,ordering_starts_minute,ordering_stops_minute)
          SELECT restaurant_id,id,extract(isodow FROM day),600,780,660,720 FROM target)
         SELECT (day + time '11:00') AT TIME ZONE time_zone FROM target")
        .bind(CAFE).fetch_one(&mut c).await.unwrap();
    let (_, cafe) = page(&s.base, "/api/v1/o/closed-cafe").await;
    assert_eq!(cafe["is_business_open"], false);
    assert_eq!(cafe["ordering"]["reason"], "outside_hours");
    assert_eq!(timestamp(&cafe["ordering"]["next_opening_at"]), start);
    db.fixture("WITH local AS (SELECT id,clock_timestamp() AT TIME ZONE time_zone AS t FROM location WHERE public_code='all-hours'),
        shift AS (SELECT id, (extract(hour FROM t)::int*60 + extract(minute FROM t)::int+720)%1440 AS m FROM local)
        UPDATE service_period SET ordering_starts_minute=m,ordering_stops_minute=m+1 FROM shift WHERE location_id=shift.id").await;
    let (_, open) = page(&s.base, PROFILE).await;
    assert_eq!(open["is_business_open"], true);
    assert_eq!(open["ordering"]["is_available"], false);
    assert_eq!(open["ordering"]["reason"], "outside_hours");
}

fn backend(db: &CopyDb, settings: &[(&str, &str)]) -> Process {
    Process::new(start_program(binary(), &db.url("DATABASE_URL"), settings))
}

#[tokio::test]
async fn uniform_not_found() {
    let db = with_menu().await;
    let p = backend(&db, &[]);
    let mut answers = Vec::new();
    for (path, route) in [(PROFILE, C1), (MENU, C2)] {
        answers.push((page(&p.base, path).await.0, route));
        for code in ["%00", "unknown-marker", "Bad-code", "-abc", "%FF", "annex"] {
            println!("expected 404 for {code} on {route}");
            answers.push((
                call(&p.base, Method::GET, &path.replace("all-hours", code), 404).await,
                route,
            ));
        }
    }
    db.fixture("UPDATE restaurant SET status=CASE name WHEN 'Night Owl' THEN 'suspended' ELSE 'offboarded' END WHERE name IN ('Night Owl','Closed Cafe')").await;
    for (path, route) in [(PROFILE, C1), (MENU, C2)] {
        for code in ["night-owl", "closed-cafe"] {
            answers.push((
                call(&p.base, Method::GET, &path.replace("all-hours", code), 404).await,
                route,
            ));
        }
    }
    let lines = p.finish();
    count_events(&lines, answers.len(), 0, 0);
    for (a, route) in answers {
        a.check(&lines, route, None);
    }
}

#[tokio::test]
async fn malformed_before_lookup_during_outage() {
    let db = with_menu().await;
    let p = backend(&db, &[]);
    let mut answers = vec![
        (page(&p.base, PROFILE).await.0, C1),
        (page(&p.base, MENU).await.0, C2),
    ];
    db.control("disable");
    let mut refused = Vec::new();
    for (path, route) in [(PROFILE, C1), (MENU, C2)] {
        for code in ["Bad-code", "%00"] {
            println!("expected 404 for {code} during outage on {route}");
            answers.push((
                call(&p.base, Method::GET, &path.replace("all-hours", code), 404).await,
                route,
            ));
        }
        refused.push((call(&p.base, Method::GET, path, 503).await, route));
    }
    db.control("enable");
    let lines = p.finish();
    count_events(&lines, answers.len() + 2, 2, 0);
    for (a, route) in answers {
        a.check(&lines, route, None);
    }
    for (a, route) in refused {
        a.check(&lines, route, Some(("unavailable", "55000")));
    }
}

#[tokio::test]
async fn one_counter_for_all_public_methods() {
    let db = with_menu().await;
    let p = backend(&db, &[("PUBLIC_RATE_LIMIT_REQUESTS", "6")]);
    let mut answers = Vec::new();
    for (path, route) in [(PROFILE, C1), (MENU, C2)] {
        answers.push((page(&p.base, path).await.0, route));
        for method in [Method::POST, Method::HEAD] {
            answers.push((call(&p.base, method, path, 404).await, route));
        }
    }
    for (path, route) in [(PROFILE, C1), (MENU, C2)] {
        for method in [Method::GET, Method::POST, Method::HEAD] {
            answers.push((call(&p.base, method, path, 429).await, route));
        }
    }
    answers.push((call(&p.base, Method::GET, "/health", 200).await, "/health"));
    let lines = p.finish();
    count_events(&lines, 13, 0, 0);
    for (a, route) in answers {
        a.check(&lines, route, None);
    }
}

#[tokio::test]
async fn public_route_failures_and_recovery() {
    let db = with_menu().await;
    let p = backend(&db, &[("DB_POOL_MAX", "1")]);
    let profile = page(&p.base, PROFILE).await.0;
    let menu = page(&p.base, MENU).await.0;
    db.control("disable");
    let down = call(&p.base, Method::GET, MENU, 503).await;
    db.control("enable");
    let recovered = page(&p.base, MENU).await.0;
    db.fixture("REVOKE SELECT ON menu_item FROM ls_app").await;
    let denied = call(&p.base, Method::GET, MENU, 500).await;
    let events = p.finish();
    count_events(&events, 5, 2, 0);
    profile.check(&events, C1, None);
    menu.check(&events, C2, None);
    down.check(&events, C2, Some(("unavailable", "55000")));
    recovered.check(&events, C2, None);
    denied.check(&events, C2, Some(("database", "42501")));

    let socket = tokio::net::TcpSocket::new_v4().unwrap();
    socket.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let url = db.url("DATABASE_URL");
    let (prefix, rest) = url.split_once('@').unwrap();
    let url = format!(
        "{prefix}@{}/{}",
        socket.local_addr().unwrap(),
        rest.split_once('/').unwrap().1
    );
    let p = Process::new(start_program(
        binary(),
        &url,
        &[("DB_ACQUIRE_TIMEOUT_MS", "300")],
    ));
    let timed_out = call(&p.base, Method::GET, PROFILE, 503).await;
    let lines = p.finish();
    count_events(&lines, 1, 1, 0);
    timed_out.check(&lines, C1, Some(("unavailable", "pool_timeout")));
}
