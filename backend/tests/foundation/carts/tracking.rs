use super::*;
const PATH: &str = "/api/v1/o/all-hours/tracking";
fn link(v: &Value) -> &str {
    v["private_link"]
        .as_str()
        .unwrap()
        .split_once('#')
        .unwrap()
        .1
}
fn forged_link(key: &str) -> String {
    let (id, hash) = key.split_once('.').unwrap();
    format!(
        "{id}.{}{}",
        if hash.starts_with('A') { "B" } else { "A" },
        &hash[1..]
    )
}
fn track(p: &Process, key: &str) -> RequestBuilder {
    client()
        .get(format!("{}{PATH}", p.base))
        .header("origin", ORIGIN)
        .header("x-ls-link", key)
}
async fn answer(req: RequestBuilder, status: u16) -> Value {
    let res = req.send().await.unwrap();
    assert_eq!(res.status(), status);
    let h = res.headers();
    assert_eq!(h["cache-control"], "no-store");
    assert_eq!(h["access-control-allow-origin"], ORIGIN);
    assert!(!h.contains_key("access-control-allow-credentials"));
    assert!(!h.contains_key("www-authenticate") && !h.contains_key("set-cookie"));
    assert!(h.get_all("vary").iter().any(|v| v == "Origin"));
    let request_id = h["x-request-id"].to_str().unwrap().to_owned();
    let raw = res.text().await.unwrap();
    let mut data: Value = serde_json::from_str(&raw).unwrap();
    if status >= 400 {
        assert!(uuid::Uuid::parse_str(data["error"]["request_id"].as_str().unwrap()).is_ok());
        data["error"]["request_id"] = json!("01900000-0000-7000-8000-000000000001");
        let (code, message) = match status {
            404 => ("not_found", "Not found."),
            429 => ("rate_limited", "Too many requests."),
            500 => ("internal", "Internal error."),
            503 => ("unavailable", "Service unavailable."),
            _ => panic!(),
        };
        let expected =
            json!({"error":{"code":code,"message":message,"fields":[],"request_id":request_id}});
        assert_eq!(raw, expected.to_string());
    } else {
        assert!(chrono::DateTime::parse_from_rfc3339(data["as_of"].as_str().unwrap()).is_ok());
        data["as_of"] = json!("2027-01-01T12:00:00Z");
    }
    data
}
async fn lab() -> (CopyDb, Process, PgConnection) {
    let a = setup(&[]).await;
    a.0.fixture(include_str!("../../../../dev/hours.sql")).await;
    a
}
fn send(p: &Process, t: &str) -> RequestBuilder {
    trusted(request(Method::POST, url(p, ALL) + "/confirmation", t))
        .json(&json!({"revision":1,"details_version":1}))
}
fn details(answer: &str) -> Value {
    json!({"pickup_name":"TrackingFixture","contact_number":"4159952671","details_version":0,"allergy_answer":answer})
}
async fn ready(p: &Process) -> (String, Value) {
    let (t, v) = start(p, ALL, "").await;
    ok(put(p, CART, &t).json(&one(0, 105))).await;
    ok(put(p, DETAILS, &t).json(&details("no"))).await;
    (t, v)
}
#[tokio::test]
async fn tracking_age_and_committed_read() {
    let (_db, p, mut c) = lab().await;
    let (t, v) = ready(&p).await;
    let key = link(&v);
    ok(get_session(&p, &t)).await;
    exec(
        &mut c,
        "update ordering_session set created_at=now()-interval '167 hours'",
    )
    .await;
    answer(track(&p, key), 200).await;
    exec(
        &mut c,
        "update ordering_session set created_at=now()-interval '169 hours'",
    )
    .await;
    let unchanged = snapshot(&mut c, false).await;
    answer(track(&p, key), 404).await;
    assert!(unchanged == snapshot(&mut c, false).await);
    exec(
        &mut c,
        "update ordering_session set created_at=last_used_at",
    )
    .await;
    assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted");
    let expected = answer(track(&p, key), 200).await;
    assert_eq!(expected["last_outcome"], json!({"outcome":"accepted"}));
    exec(&mut c, "begin").await;
    for q in [
        "select * from ordering_session for update",
        "select * from quote for update",
        "select * from customer_order for update",
        "update customer_order set business_date=business_date-80",
    ] {
        exec(&mut c, q).await;
    }
    let seen = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        answer(track(&p, key), 200),
    )
    .await
    .expect("tracking blocked on a row");
    assert_eq!(seen, expected);
    exec(&mut c, "rollback").await;
    exec(
        &mut c,
        "update ordering_session set created_at=now()-interval '168 hours'",
    )
    .await;
    assert_eq!(answer(track(&p, key), 200).await, expected);
    exec(
        &mut c,
        "update ordering_session set created_at=now()-interval '169 hours'",
    )
    .await;
    exec(&mut c,"update customer_order o set business_date=(now() at time zone l.time_zone)::date-59 from location l where l.id=o.location_id").await;
    assert_eq!(answer(track(&p, key), 200).await, expected);
    exec(&mut c,"update customer_order o set business_date=(now() at time zone l.time_zone)::date-61 from location l where l.id=o.location_id").await;
    let unchanged = snapshot(&mut c, false).await;
    answer(track(&p, key), 404).await;
    assert!(unchanged == snapshot(&mut c, false).await);
}

#[tokio::test]
async fn tracking_uses_the_locations_offset_at_read_after_spring_forward() {
    let (db, p, mut c) = lab().await;
    let (t, v) = ready(&p).await;
    assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted");
    p.finish();

    // Only this clone's second process resolves the fixture clock. Exercise
    // the actual tracking query without adding a clock input to the API.
    db.fixture(
        "update customer_order set business_date='2027-01-13',
            accepted_at='2027-01-13 18:00Z', pickup_at='2027-01-13 18:15Z';
         create function public.statement_timestamp() returns timestamptz
            language sql stable as $$select timestamptz '2027-03-14 07:59:59Z'$$",
    )
    .await;
    let url = db.url("DATABASE_URL") + "&options=-csearch_path%3Dpublic%2Cpg_catalog";
    let p = Process::new(start_program(
        binary(),
        &url,
        &[("CORS_ALLOWED_ORIGINS", ORIGIN)],
    ));
    let read = || track(&p, link(&v));
    exec(
        &mut c,
        "update location set time_zone='America/Chicago' where public_code='all-hours'",
    )
    .await;
    // 01:59:59 CST, just before day 60 skips an hour.
    let order = answer(read(), 200).await;
    assert_eq!(order["order"]["status"], "accepted");

    // 00:30 CDT on day 61. Reusing January's offset would give 23:30 on day 60.
    db.fixture(
        "create or replace function public.statement_timestamp() returns timestamptz
            language sql stable as $$select timestamptz '2027-03-15 05:30:00Z'$$",
    )
    .await;
    answer(read(), 404).await;
    // At the same instant Los Angeles is still on day 60 (22:30 PDT).
    exec(
        &mut c,
        "update location set time_zone='America/Los_Angeles' where public_code='all-hours'",
    )
    .await;
    assert_eq!(answer(read(), 200).await, order);
}

fn resume(p: &Process, t: &str) -> RequestBuilder {
    trusted(request(Method::POST, url(p, ALL) + "s", t))
}

// Include even tables outside the ordering module. Compare rows as multisets.
async fn snapshot(c: &mut PgConnection, allow_use: bool) -> String {
    sqlx::query_scalar("select jsonb_build_array(
        (select jsonb_agg(t order by to_jsonb(t)) from admin_account t),
        (select jsonb_agg(t order by to_jsonb(t)) from customer_order t),
        (select jsonb_agg(t order by to_jsonb(t)) from item_modifier_group t),
        (select jsonb_agg(t order by to_jsonb(t)) from job t),
        (select jsonb_agg(t order by to_jsonb(t)) from location t),
        (select jsonb_agg(t order by to_jsonb(t)) from location_ordering_state t),
        (select jsonb_agg(t order by to_jsonb(t)) from menu_category t),
        (select jsonb_agg(t order by to_jsonb(t)) from menu_item t),
        (select jsonb_agg(t order by to_jsonb(t)) from modifier_group t),
        (select jsonb_agg(t order by to_jsonb(t)) from modifier_option t),
        (select jsonb_agg(t order by to_jsonb(t)) from order_event t),
        (select jsonb_agg(t order by to_jsonb(t)) from order_line t),
        (select jsonb_agg(case when $1 then to_jsonb(t)-'last_used_at' else to_jsonb(t) end order by to_jsonb(t)) from ordering_session t),
        (select jsonb_agg(t order by to_jsonb(t)) from owner_account t),
        (select jsonb_agg(t order by to_jsonb(t)) from quote t),
        (select jsonb_agg(t order by to_jsonb(t)) from quote_line t),
        (select jsonb_agg(t order by to_jsonb(t)) from restaurant t),
        (select jsonb_agg(t order by to_jsonb(t)) from schema_migrations t),
        (select jsonb_agg(t order by to_jsonb(t)) from service_period t)
    )::text").bind(allow_use).fetch_one(c).await.unwrap()
}

#[tokio::test]
async fn tracking_authority_and_uniform_refusals() {
    let (db, p, mut c) = lab().await;
    let (t, v) = ready(&p).await;
    assert_eq!(ok(send(&p, &t)).await["outcome"], "accepted");
    let key = link(&v);
    let (other, second) = start(&p, ALL, "").await;
    let unknown = link(&second);
    let before = snapshot(&mut c, false).await;
    let no_header = || {
        client()
            .get(format!("{}{PATH}", p.base))
            .header("origin", ORIGIN)
    };
    let missing = answer(no_header(), 404).await;
    let accepted = answer(track(&p, key).header("cookie", &other), 200).await;
    assert_eq!(accepted["order"]["status"], "accepted");
    assert!(answer(track(&p, unknown).header("cookie", &t), 200).await["order"].is_null());
    let (id, hash) = key.split_once('.').unwrap();
    let forged = forged_link(key);
    for req in [
        no_header().header("cookie", &t),
        track(&p, ""),
        track(&p, key).header("x-ls-link", key),
        track(&p, &key[..79]),
        track(&p, &format!("{key}x")),
        track(&p, &format!("{}.{hash}", id.to_uppercase())),
        track(&p, &forged),
        track(&p, &format!("{}.{hash}", &unknown[..36])),
    ] {
        assert_eq!(answer(req, 404).await, missing);
    }
    assert!(before == snapshot(&mut c, false).await);
    sqlx::query("delete from ordering_session where id=$1")
        .bind(uuid::Uuid::parse_str(&unknown[..36]).unwrap())
        .execute(&mut c)
        .await
        .unwrap();
    assert_eq!(answer(track(&p, unknown), 404).await, missing);
    let at = |code: &str| {
        client()
            .get(format!("{}/api/v1/o/{code}/tracking", p.base))
            .header("origin", ORIGIN)
            .header("x-ls-link", key)
    };
    for code in ["night-owl", "annex", "unknown", "INVALID"] {
        assert_eq!(answer(at(code), 404).await, missing);
    }
    db.fixture("update location set status='inactive' where public_code='all-hours'; update location set status='active' where public_code='annex'").await;
    for code in [ALL, "annex"] {
        assert_eq!(answer(at(code), 404).await, missing);
    }
}

#[tokio::test]
async fn tracking_key_rotation_and_operational_errors() {
    let (db, p, c) = lab().await;
    let (t, v) = start(&p, ALL, "").await;
    let old = link(&v);
    answer(track(&p, old), 200).await;
    p.finish();
    let p = Process::new(start_program(
        binary(),
        &db.url("DATABASE_URL"),
        &[
            ("PRIVATE_LINK_KEY", &"1".repeat(64)),
            ("CORS_ALLOWED_ORIGINS", ORIGIN),
        ],
    ));
    let resumed = ok(resume(&p, &t)).await;
    let key = link(&resumed);
    assert!(key != old && key[..36] == old[..36]);
    answer(track(&p, old), 404).await;
    answer(track(&p, key), 200).await;
    drop(c);
    db.control("disable");
    answer(track(&p, "invalid"), 404).await;
    let forged = forged_link(key);
    answer(track(&p, &forged), 404).await;
    answer(
        client()
            .get(format!("{}/api/v1/o/INVALID/tracking", p.base))
            .header("origin", ORIGIN)
            .header("x-ls-link", key),
        404,
    )
    .await;
    answer(track(&p, key), 503).await;
    db.control("enable");
    db.fixture("revoke select on order_line from ls_app").await;
    answer(track(&p, key), 500).await;
    let events = p.finish();
    let statuses: Vec<_> = events
        .iter()
        .filter(|e| e["event"] == "request" && e["route"] == "/api/v1/o/{code}/tracking")
        .map(|e| e["status"].as_u64().unwrap())
        .collect();
    assert_eq!(statuses, [404, 200, 404, 404, 404, 503, 500]);
    let logs = json!(events).to_string();
    for private in [
        old,
        key,
        &key[..36],
        &key[37..],
        &old[37..],
        &forged[37..],
        &"1".repeat(64),
    ] {
        assert!(!logs.contains(private));
    }
}

#[tokio::test]
async fn tracking_link_grants_no_session_rights() {
    let (_db, p, _c) = lab().await;
    let (_, v) = start(&p, ALL, "").await;
    for include in [false, true] {
        let with = |req: RequestBuilder| {
            if include {
                req.header("x-ls-link", link(&v))
            } else {
                req
            }
        };
        let (headers, fresh) = check(with(resume(&p, "")), 201, true).await;
        assert!(headers.contains_key("set-cookie") && link(&fresh) != link(&v));
        assert!(fresh["quote"].is_null());
        for req in [
            put(&p, CART, "").json(&one(0, 105)),
            put(&p, DETAILS, "").json(&details("no")),
            send(&p, ""),
            get_session(&p, ""),
        ] {
            check(with(req), 401, true).await;
        }
    }
}

fn preflight(p: &Process, origin: &str, method: &str, headers: &str) -> RequestBuilder {
    client()
        .request(Method::OPTIONS, format!("{}{PATH}", p.base))
        .header("origin", origin)
        .header("access-control-request-method", method)
        .header("access-control-request-headers", headers)
}

#[tokio::test]
async fn tracking_preflight_and_public_budget() {
    let (_db, p, _c) = setup(&[
        ("PUBLIC_RATE_LIMIT_REQUESTS", "2"),
        ("SESSION_RATE_LIMIT_REQUESTS", "2"),
    ])
    .await;
    let (t, v) = start(&p, ALL, "").await;
    let res = preflight(&p, ORIGIN, "GET", "X-LS-Link")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 204);
    let h = res.headers();
    for (k, value) in [
        ("access-control-allow-origin", ORIGIN),
        ("access-control-allow-methods", "GET"),
        ("access-control-allow-headers", "x-ls-link"),
        ("access-control-max-age", "600"),
    ] {
        assert!(h.get_all(k).iter().eq([value]), "{k}");
    }
    assert!(!h.contains_key("cache-control"));
    assert!(!h.contains_key("access-control-allow-credentials"));
    let mut vary: Vec<_> = h
        .get_all("vary")
        .iter()
        .map(|v| v.to_str().unwrap())
        .collect();
    vary.sort();
    assert_eq!(
        vary,
        [
            "Access-Control-Request-Headers",
            "Access-Control-Request-Method",
            "Origin"
        ]
    );
    assert!(res.bytes().await.unwrap().is_empty());
    answer(track(&p, link(&v)), 200).await;
    for key in [link(&v), "bad"] {
        answer(track(&p, key), 429).await;
    }
    assert_eq!(
        client()
            .get(format!("{}/api/v1/o/all-hours", p.base))
            .send()
            .await
            .unwrap()
            .status(),
        429
    );
    // C3 spent one session request. Exactly one must remain after all C8 traffic.
    ok(get_session(&p, &t)).await;
    check(get_session(&p, &t), 429, true).await;
}

#[tokio::test]
async fn tracking_refuses_other_preflights() {
    for allow in [ORIGIN, ""] {
        let (_db, p, _c) = setup(&[("CORS_ALLOWED_ORIGINS", allow)]).await;
        for (origin, method, headers) in [
            (ORIGIN, "GET", "x-ls-link,x-ls-request"),
            (ORIGIN, "GET", "x-ls-link,content-type"),
            (ORIGIN, "POST", "x-ls-link"),
            (OTHER, "GET", "x-ls-link"),
            (ORIGIN, "GET", "x-ls-link"),
        ] {
            if allow == origin && method == "GET" && headers == "x-ls-link" {
                continue;
            }
            let r = preflight(&p, origin, method, headers).send().await.unwrap();
            assert_eq!(r.status(), 404);
            assert!(!r.headers().contains_key("access-control-allow-methods"));
            assert!(!r.headers().contains_key("access-control-allow-credentials"));
            assert_eq!(
                r.headers().contains_key("access-control-allow-origin"),
                origin == allow
            );
        }
    }
}

#[tokio::test]
async fn tracking_option_ids_round_trip_in_menu_order() {
    let (_db, p, _c) = lab().await;
    let code = "closed-cafe";
    let (t, _) = start(&p, code, "").await;
    let input = cart(
        0,
        vec![line(301, 1, &[307, 304, 314, 302]), line(306, 1, &[])],
    );
    let priced = ok(put_at(&p, code, CART, &t).json(&input)).await;
    let c3 = ok(trusted(request(Method::POST, url(&p, code) + "s", &t))).await;
    let c7 = ok(request(Method::GET, url(&p, code), &t).header("origin", ORIGIN)).await;
    let c6 = ok(
        trusted(request(Method::POST, url(&p, code) + "/confirmation", &t))
            .json(&json!({"revision":2,"details_version":0})),
    )
    .await;
    assert_eq!(c6["outcome"], "reconfirm");
    for body in [priced, c3, c7, c6] {
        let lines = &body["quote"]["lines"];
        assert_eq!(
            lines[0]["options"],
            json!(["Large", "Potato", "Mild", "Extra sambar"])
        );
        assert_eq!(
            lines[0]["option_ids"],
            json!([option(302), option(314), option(304), option(307)])
        );
        assert_eq!(lines[1]["option_ids"], json!([]));
        let rebuilt=cart(1,lines.as_array().unwrap().iter().map(|l|json!({"quantity":l["quantity"],"item_id":l["item_id"],"option_ids":l["option_ids"]})).collect());
        let again = ok(put_at(&p, code, CART, &t).json(&rebuilt)).await;
        assert_eq!(again["outcome"], "priced");
        assert_eq!(again["quote"]["revision"], 1);
    }
}

#[tokio::test]
async fn tracking_reads_a_consistent_commit() {
    let (_db, p, mut c) = lab().await;
    let (t, v) = ready(&p).await;
    exec(&mut c, "begin").await;
    exec(&mut c, "lock table customer_order in share mode").await;
    let pending = tokio::spawn(ok(send(&p, &t)));
    tokio::time::timeout(Duration::from_secs(5),async {
        while !scalar::<bool>(&mut c,"select exists(select from pg_locks where relation='customer_order'::regclass and database=(select oid from pg_database where datname=current_database()) and not granted)").await{
            tokio::task::yield_now().await;
        }
    }).await.unwrap();
    for i in 0..12 {
        if i == 3 {
            exec(&mut c, "commit").await;
        }
        let body = tokio::time::timeout(Duration::from_secs(1), answer(track(&p, link(&v)), 200))
            .await
            .unwrap();
        assert_eq!(
            body["last_outcome"] == json!({"outcome":"accepted"}),
            !body["order"].is_null()
        );
        if i < 3 {
            assert!(body["last_outcome"].is_null());
        }
    }
    assert_eq!(pending.await.unwrap()["outcome"], "accepted");
    assert_eq!(
        answer(track(&p, link(&v)), 200).await["order"]["status"],
        "accepted"
    );
}

#[path = "tracking_examples.rs"]
mod examples;
